#!/usr/bin/env python3
"""check.py: does face_from_photo measure a face well enough to make a head that resembles it?

    python check.py all [--jobs 2]                 # every check below, then the summary
    python check.py calibrate|synthetic|warp|photos|repeat|robust|summary

Results go to check/results/ (report-*.json, summary.md, side-by-side/*.jpg); the photos it uses
are in check/photos/ (sources and licences in check/photos/SOURCES.md). Needs solidcraft-cli
($SCCLI or on the PATH), the Head plugin's head-tool (built here if missing) and MediaPipe, as
face_from_photo.py does. Scratch files go to $TMPDIR/face-check/.

The checks:
- calibrate: the average of the portraits' ratios, one value per person. A field of 0 from a
  photo means "as this average"; the plugin's average face is MediaPipe's canonical mesh.
- synthetic (a): heads built from known fields, rendered from the front (and turned 45 degrees
  for the depth fields), measured by the same code as a photo: does each field come back, and
  does it leave the others alone? Fields are read against the render of the average head, the
  way a photo's are read against the average of the portraits.
- photos (b): each portrait to fields, the head built from them and rendered, the render
  measured: do the render's differences from the average head match the photo's differences
  from the average portrait? One side-by-side picture per photo.
- warp (a, on photos): each portrait warped as the plugin moves the landmarks for one field
  (the photo's own skin and features, moved): how much of that change does a real photo give
  back? The renders of (a) are flat-shaded and smooth, which MediaPipe reads less well than a
  photo, so this is the gain to expect from photos.
- repeat (c): two portraits of the same person, years apart: is a field's spread within a
  person smaller than its spread between people?
- robust (d): a tilted photo, small photos, a turned head, a photo with no face, two faces.
"""
import argparse
import hashlib
import json
import math
import os
import random
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import face_from_photo as ffp  # noqa: E402

REPO = HERE.parent.parent
PHOTOS = HERE / "check" / "photos"
RESULTS = HERE / "check" / "results"
WORK = Path(tempfile.gettempdir()) / "face-check"
SCCLI = os.environ.get("SCCLI") or shutil.which("solidcraft-cli") or "solidcraft-cli"
HEAD_TOOL = REPO / "plugins" / "head" / "target" / "release" / "head-tool"
# Heads for measuring: life size, whites and irises (eyes a landmarker knows), short hair, no beard.
BASE = {"size": 230, "eyes": "whites", "eye_color": "brown", "hair": "short", "beard": "none"}
FOV = 0.2  # radians: a long lens, so the render has almost no perspective
JOBS = 2


def run(cmd, **kw):
    return subprocess.run(cmd, capture_output=True, text=True, **kw)


def head_tool():
    if not HEAD_TOOL.exists():
        run(["cargo", "build", "--release", "--bin", "head-tool", "-j3"], cwd=REPO / "plugins" / "head", check=True)
    return str(HEAD_TOOL)


def crossing(settings):
    """Why the plugin would refuse these settings (folds, crossing landmarks), or None."""
    WORK.mkdir(parents=True, exist_ok=True)
    f = WORK / f"lm-{hashlib.md5(json.dumps(settings, sort_keys=True).encode()).hexdigest()[:10]}.json"
    f.write_text(json.dumps(settings))
    p = run([head_tool(), "landmarks", str(f)])
    if p.returncode:
        return p.stderr.strip()
    d = json.loads(p.stdout)
    if d["folds"]:
        return f"folds {d['folds']}"
    return d["crossing"]["what"] if d["crossing"] else None


def build(settings):
    """The head's design (.sc), built once per settings by the plugin's own plan."""
    s = {**BASE, **settings}
    key = hashlib.md5(json.dumps(s, sort_keys=True).encode()).hexdigest()[:12]
    d = WORK / "heads" / key
    sc = d / "head.sc"
    if sc.exists():
        return sc, s
    d.mkdir(parents=True, exist_ok=True)
    (d / "settings.json").write_text(json.dumps(s))
    p = run([head_tool(), "script", str(d / "settings.json"), str(d / "script.json")])
    if p.returncode:
        raise RuntimeError(f"head-tool refused {s}: {p.stderr}")
    p = run([SCCLI, "run", str(d / "script.json"), "--save", str(sc), "--quiet"], timeout=900)
    if p.returncode or not sc.exists():
        raise RuntimeError(f"solidcraft-cli failed on {s}: {(p.stderr or p.stdout)[-600:]}")
    return sc, s


def render(sc, settings, name, yaw=0.0, pitch=0.0, px=800):
    """A picture of a built head, from the front turned by yaw (radians), almost orthographic."""
    out = sc.parent / f"{name}.png"
    if out.exists():
        return out
    neck = 70.0 * (1 + settings.get("neck_length", 0) / 100.0)
    cam = {"target": [0, 0, neck + 112], "yaw": yaw, "pitch": pitch, "distance": 160.0 / math.tan(FOV / 2), "fov": FOV}
    p = run([SCCLI, "snapshot", str(sc), "--out", str(out), "--no-grid", "--no-axes", "--width", str(px), "--height", str(px),
             "--camera", json.dumps(cam)], timeout=600)
    if p.returncode or not out.exists():
        raise RuntimeError(f"snapshot failed: {(p.stderr or p.stdout)[-400:]}")
    return out


def measured(path_or_rgb, front=True, upright=True):
    """The fields' raw ratios on a picture, or the refusal's text."""
    try:
        m = ffp.measure_photo(path_or_rgb, front=front, upright=upright)
    except ffp.Refused as e:
        return None, str(e)
    return ffp.ratios(m["points"]), m


def rel(r, ref):
    """Ratios as field values against a reference's ratios (percent; degrees for tilt)."""
    return {k: (r[k] - ref[k]) if k in ffp.DEGREES else 100.0 * (r[k] / ref[k] - 1.0) for k in ffp.MEASURED}


def pmap(fn, items):
    with ThreadPoolExecutor(JOBS) as ex:
        return list(ex.map(fn, items))


def save(name, data):
    RESULTS.mkdir(parents=True, exist_ok=True)
    (RESULTS / f"report-{name}.json").write_text(json.dumps(data, indent=1))


def load(name):
    p = RESULTS / f"report-{name}.json"
    return json.loads(p.read_text()) if p.exists() else None


def photo_list(crops=False):
    """The portraits: {person: [photo paths]}, from SOURCES.json. A second crop of a photograph
    already listed (`same_photo_as`) only with `crops`."""
    src = json.loads((PHOTOS / "SOURCES.json").read_text())
    people = {}
    for f in src["photos"]:
        if f.get("use", "face") == "face" and (crops or not f.get("same_photo_as")):
            people.setdefault(f["person"], []).append(PHOTOS / f["file"])
    return people


def same_photo_pairs():
    """(crop, original) file names of photographs listed twice."""
    src = json.loads((PHOTOS / "SOURCES.json").read_text())
    return [(f["file"], f["same_photo_as"]) for f in src["photos"] if f.get("same_photo_as")]


def reference():
    """The average head's render, front and turned, measured: what synthetic and photos read
    the renders against."""
    sc, s = build({})
    front, _ = measured(render(sc, s, "front"))
    side, _ = measured(render(sc, s, "side", yaw=0.8), front=False)
    return front, side


# ---------------------------------------------------------------------------------------------


def calibrate():
    """The average portrait: per field the mean over people of each person's mean ratio."""
    people = photo_list()
    per = {}
    for person, files in people.items():
        rs = [measured(str(f))[0] for f in files]
        rs = [r for r in rs if r]
        if rs:
            per[person] = {k: float(np.mean([r[k] for r in rs])) for k in ffp.MEASURED}
    avg = {k: float(np.mean([p[k] for p in per.values()])) for k in ffp.MEASURED}
    # The forehead: how high the hairline is above the top of the nose, against the face's length.
    foreheads = []
    for person, files in people.items():
        vals = []
        for f in files:
            try:
                ans, _, _ = ffp.fields_from_photos(str(f))
                if "forehead_over_face_length" in ans["measurements"]:
                    vals.append(ans["measurements"]["forehead_over_face_length"])
            except ffp.Refused:
                pass
        if vals:
            foreheads.append(float(np.mean(vals)))
    warp_report = load("warp")
    gain = {k: v["gain_median"] for k, v in warp_report["fields"].items() if v.get("gain_median")} if warp_report else {}
    out = {"note": "The average of the portraits in check/photos (one value per person, the mean of their photos), and the share of a difference "
                   "a photo gives back for each front field (median over the portraits, from check.py warp), made by check.py calibrate. "
                   "face_from_photo reads a photo's ratios against the average, and divides a field by its gain where the gain is at least GAIN_TRUSTED.",
           "people": len(per), "ratios": avg, "forehead": float(np.mean(foreheads)) if foreheads else ffp.FOREHEAD_RATIO,
           "gain": gain, "canonical": ffp.AVERAGE}
    (HERE / "average_photo.json").write_text(json.dumps(out, indent=1))
    ffp.reload_calibration()
    print(f"calibrated on {len(per)} people")
    return out


def synthetic():
    """(a) Known fields in, a render measured, the fields out."""
    random.seed(7)
    props = ffp.plugin_fields()
    cases = []
    for k in ffp.MEASURED:
        lo, hi = props[k]["minimum"], props[k]["maximum"]
        for v in (round(0.6 * lo, 1), round(0.6 * hi, 1)):
            cases.append({"name": f"{k} {v:+g}", "fields": {k: v}})
    for i in range(6):
        f = {}
        for k in ffp.MEASURED:
            lo, hi = props[k]["minimum"], props[k]["maximum"]
            f[k] = round(random.uniform(0.4 * lo, 0.4 * hi), 1)
        if crossing(f) is None:
            cases.append({"name": f"mix {i + 1}", "fields": f})
    ref_front, ref_side = reference()

    def one(c):
        sc, s = build(c["fields"])
        rf, mf = measured(render(sc, s, "front"))
        rs, ms = measured(render(sc, s, "side", yaw=0.8), front=False)
        out = {"name": c["name"], "in": {k: c["fields"].get(k, 0.0) for k in ffp.MEASURED}}
        out["front"] = rel(rf, ref_front) if rf else None
        out["side"] = rel(rs, ref_side) if rs else None
        out["refused"] = None if rf else mf
        return out

    rows = pmap(one, cases)
    # Per field: what came back of the asked difference, and how much leaked into the others.
    fields = {}
    for k in ffp.MEASURED:
        singles = [r for r in rows if r["name"].startswith(k + " ") and r["front"]]
        src = "side" if k in ffp.DEPTH else "front"
        got = [(r["in"][k], (r[src] or r["front"])[k]) for r in singles]
        gain = float(np.mean([o / i for i, o in got if abs(i) > 1e-9])) if got else None
        err = float(np.mean([abs(o - i) for i, o in got])) if got else None
        mixes = [r for r in rows if r["name"].startswith("mix") and r["front"]]
        mix_err = float(np.mean([abs((r[src] or r["front"])[k] - r["in"][k]) for r in mixes])) if mixes else None
        leak = []
        for r in rows:
            if r["front"] and not r["name"].startswith("mix") and not r["name"].startswith(k + " "):
                leak.append(abs((r[src] or r["front"])[k]))
        fields[k] = {"asked_and_got": got, "gain": gain, "mean_abs_error": err, "mix_mean_abs_error": mix_err,
                     "leak_median": float(np.median(leak)) if leak else None, "from": src}
    out = {"cases": rows, "fields": fields}
    save("synthetic", out)
    return out


def landmarks(fields):
    """The plugin's 468 landmarks (face space, mm) for these fields, as it builds them."""
    d = WORK / "landmarks"
    d.mkdir(parents=True, exist_ok=True)
    f = d / (hashlib.md5(json.dumps(fields, sort_keys=True).encode()).hexdigest()[:12] + ".json")
    f.write_text(json.dumps(fields))
    p = run([head_tool(), "landmarks", str(f)])
    if p.returncode:
        raise RuntimeError(p.stderr)
    return np.array(json.loads(p.stdout)["points"])


def warp_image(rgb, src, dst):
    """The picture with the points `src` (pixels) moved to `dst`, the skin round them following
    smoothly (Gaussian radial basis functions) and the background staying put."""
    import cv2
    width = float(np.ptp(src[:, 0]))
    sigma = 0.08 * width
    d2 = ((dst[:, None, :] - dst[None, :, :]) ** 2).sum(-1)
    K = np.exp(-d2 / (2 * sigma ** 2))
    W = np.linalg.solve(K + 1e-3 * np.eye(len(dst)), src - dst)  # from each moved point back to its source
    h, w = rgb.shape[:2]
    mx, my = np.meshgrid(np.arange(w, dtype=np.float32), np.arange(h, dtype=np.float32))
    # The field is all but zero more than 4 sigma from every point: work out only the box round them.
    x0, y0 = np.maximum(0, np.floor(np.minimum(src.min(0), dst.min(0)) - 4 * sigma)).astype(int)
    x1, y1 = np.ceil(np.maximum(src.max(0), dst.max(0)) + 4 * sigma).astype(int)
    x1, y1 = min(w, x1), min(h, y1)
    ys, xs = np.mgrid[y0:y1, x0:x1]
    grid = np.stack([xs.ravel(), ys.ravel()], 1).astype(np.float64)
    off = np.zeros_like(grid)
    for i in range(0, len(grid), 8000):
        g = grid[i:i + 8000]
        k = np.exp(-((g ** 2).sum(1)[:, None] + (dst ** 2).sum(1)[None, :] - 2 * g @ dst.T) / (2 * sigma ** 2))
        off[i:i + 8000] = k @ W
    mx[y0:y1, x0:x1] += off[:, 0].reshape(y1 - y0, x1 - x0).astype(np.float32)
    my[y0:y1, x0:x1] += off[:, 1].reshape(y1 - y0, x1 - x0).astype(np.float32)
    return cv2.remap(rgb, mx, my, cv2.INTER_LINEAR, borderMode=cv2.BORDER_REFLECT)


def warp():
    """(a, on photos) Each portrait warped the way the plugin moves the landmarks for one field,
    measured again: the share of the change the photo gives back (gain), field by field."""
    props = ffp.plugin_fields()
    front_fields = [k for k in ffp.MEASURED if k not in ffp.DEPTH]
    avg = landmarks({})
    moves = {}
    for k in front_fields:
        lo, hi = props[k]["minimum"], props[k]["maximum"]
        for v in (round(0.6 * lo, 1), round(0.6 * hi, 1)):
            moves[(k, v)] = landmarks({k: v}) - avg
    items = [f for fs in photo_list().values() for f in fs]
    rows = []
    pictures = RESULTS / "warp"
    pictures.mkdir(parents=True, exist_ok=True)
    for f in items:
        try:
            m = ffp.measure_photo(str(f))
        except ffp.Refused as e:
            rows.append({"photo": f.name, "refused": str(e)})
            continue
        base_pts = m["points"]
        base = ffp.differences(ffp.ratios(base_pts))
        px = m["pixels"][:468]
        cam = np.stack([px[:, 0], -px[:, 1], -px[:, 2]], axis=1)
        s, R, t = ffp.similarity_fit(cam[ffp.RIGID], ffp.canonical_cm()[ffp.RIGID])
        for (k, v), d in moves.items():
            # Face space (mm) to the canonical mesh (cm) to the camera (pixels): to_face_space backwards.
            dc = np.stack([d[:, 0] / 10.0, d[:, 2] / 10.0, -d[:, 1] / 10.0], axis=1)
            dcam = (R.T @ dc.T).T / s
            dst = px[:, :2] + np.stack([dcam[:, 0], -dcam[:, 1]], axis=1)
            asked = ffp.differences(ffp.ratios(base_pts + d))[k] - base[k]
            img = warp_image(m["rgb"], px[:, :2], dst)
            try:
                got_pts = ffp.measure_photo(img)["points"]
            except ffp.Refused as e:
                rows.append({"photo": f.name, "field": k, "value": v, "refused": str(e)})
                continue
            got = ffp.differences(ffp.ratios(got_pts))[k] - base[k]
            rows.append({"photo": f.name, "field": k, "value": v, "asked": asked, "got": got})
            if f == items[0] and v > 0:
                Image.fromarray(np.concatenate([m["rgb"], img], axis=1)).save(pictures / f"{f.stem}-{k}+{v:g}.jpg", quality=80)
    fields = {}
    for k in front_fields:
        rs = [r for r in rows if r.get("field") == k and "got" in r and abs(r["asked"]) > 1e-6]
        gains = [r["got"] / r["asked"] for r in rs]
        fields[k] = {"cases": len(rs), "asked_mean_abs": float(np.mean([abs(r["asked"]) for r in rs])) if rs else None,
                     "gain_median": float(np.median(gains)) if gains else None,
                     "gain_q25_q75": [float(np.percentile(gains, 25)), float(np.percentile(gains, 75))] if gains else None,
                     "error_mean_abs": float(np.mean([abs(r["got"] - r["asked"]) for r in rs])) if rs else None}
    # The gain is used to scale fields: does one half of the people predict the other half's?
    people = sorted({f.name.rsplit("-", 1)[0] for f in items})
    half = {p: i % 2 for i, p in enumerate(people)}
    for k in front_fields:
        for h in (0, 1):
            g = [r["got"] / r["asked"] for r in rows if r.get("field") == k and "got" in r and abs(r["asked"]) > 1e-6
                 and half[r["photo"].rsplit("-", 1)[0]] == h]
            fields[k][f"gain_half_{'ab'[h]}"] = float(np.median(g)) if g else None
    out = {"photos": len(items), "cases": rows, "fields": fields}
    save("warp", out)
    for k, v in fields.items():
        print(f"{k:15s} gain {v['gain_median']:.2f} [{v['gain_q25_q75'][0]:.2f}, {v['gain_q25_q75'][1]:.2f}] asked {v['asked_mean_abs']:.1f} error {v['error_mean_abs']:.1f}")
    return out


def side_by_side(photo, renders, out, caption):
    """The photo next to the renders of its head, each 360 pixels high."""
    ims = [Image.open(photo).convert("RGB")] + [Image.open(r).convert("RGB") for r in renders]
    h = 360
    ims = [im.resize((max(1, round(im.width * h / im.height)), h)) for im in ims]
    # The renders: their middle part, where the head is.
    for i in range(1, len(ims)):
        im = ims[i]
        cut = round(im.width * 0.2)
        ims[i] = im.crop((cut, 0, im.width - cut, h))
    w = sum(im.width for im in ims) + 8 * (len(ims) - 1)
    sheet = Image.new("RGB", (w, h + 22), "white")
    x = 0
    for im in ims:
        sheet.paste(im, (x, 22))
        x += im.width + 8
    ImageDraw.Draw(sheet).text((6, 4), caption, fill="black")
    out.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(out, quality=82)


def photos():
    """(b) Each portrait: fields, the head, its render measured against the average head's."""
    ref_front, ref_side = reference()
    items = [(person, f) for person, fs in photo_list().items() for f in fs]

    def one(item):
        person, f = item
        try:
            ans, m, _ = ffp.fields_from_photos(str(f))
        except ffp.Refused as e:
            return {"person": person, "photo": f.name, "refused": str(e)}
        fields = dict(ans["fields"])
        build_fields = {k: v for k, v in fields.items() if k != "eye_color"}
        why = crossing({k: v for k, v in build_fields.items() if k in ffp.MEASURED})
        row = {"person": person, "photo": f.name, "fields": fields, "clamped": ans["clamped"], "pose": ans["pose"],
               "face_px": ans["face_width_px"], "guessed": {k: fields[k] for k in ans["guessed"]}, "measurements": ans["measurements"]}
        if why:
            row["plugin_refuses"] = why
            return row
        sc, s = build(build_fields)
        rf, _ = measured(render(sc, s, "front"))
        r34 = render(sc, s, "threequarter", yaw=0.6, pitch=0.1)
        row["render"] = rel(rf, ref_front) if rf else None
        row["error"] = {k: abs(row["render"][k] - fields[k]) for k in ffp.MEASURED} if rf else None
        side_by_side(f, [render(sc, s, "front"), r34], RESULTS / "side-by-side" / (f.stem + ".jpg"),
                     f"{f.name}: photo | head built from it, front | three-quarter   face code {ans['face_code']}")
        return row

    rows = pmap(one, items)
    built = [r for r in rows if r.get("error")]
    per_field = {k: {"mean_abs_error": float(np.mean([r["error"][k] for r in built])),
                     "photo_spread": float(np.std([r["fields"][k] for r in built])),
                     "clamped_in": sum(1 for r in built if k in r["clamped"])} for k in ffp.MEASURED} if built else {}
    out = {"photos": rows, "fields": per_field}
    save("photos", out)
    return out


def repeat():
    """(c) Within a person against between people, per field (from the photos check)."""
    data = load("photos") or photos()
    by = {}
    for r in data["photos"]:
        if r.get("fields"):
            by.setdefault(r["person"], []).append(r["fields"])
    twice = {p: v for p, v in by.items() if len(v) >= 2}
    # The same photograph cropped twice: how much the reading moves with the crop and scale alone.
    crops = []
    for crop, orig in same_photo_pairs():
        try:
            a = ffp.differences(ffp.ratios(ffp.measure_photo(str(PHOTOS / crop))["points"]))
            b = ffp.differences(ffp.ratios(ffp.measure_photo(str(PHOTOS / orig))["points"]))
            crops.append((a, b))
        except ffp.Refused:
            pass
    fields = {}
    for k in ffp.MEASURED:
        within = [abs(v[0][k] - v[1][k]) for v in twice.values()]
        means = [float(np.mean([x[k] for x in v])) for v in by.values()]
        # Two photos of one person differ by |a-b|; two people's photos differ, on average, by
        # the mean |a-b| over pairs of people.
        pairs = [abs(a - b) for i, a in enumerate(means) for b in means[i + 1:]]
        w, b = (float(np.mean(within)) if within else None), (float(np.mean(pairs)) if pairs else None)
        fields[k] = {"within_person": w, "between_people": b, "ratio": (w / b) if w is not None and b else None,
                     "same_photo_cropped": float(np.mean([abs(a[k] - c[k]) for a, c in crops])) if crops else None}
    out = {"people_with_two_photos": sorted(twice), "people": len(by), "same_photo_pairs": len(crops), "fields": fields}
    save("repeat", out)
    return out


def robust():
    """(d) What a photo that is not a clean portrait gives."""
    people = photo_list()
    first = next(iter(people.values()))[0]
    base, _ = measured(str(first))
    base_f = ffp.differences(base)
    rgb = ffp.load_rgb(str(first))
    rows = []

    def compare(name, img, front=True, against=None, upright=True):
        """Measure img; the change is against `against` (the same face as it should read), else the photo."""
        r, m = measured(img, front, upright)
        if r is None:
            rows.append({"case": name, "refused": m})
            return
        f, b = ffp.differences(r), against or base_f
        ch = {k: abs(f[k] - b[k]) for k in ffp.MEASURED}
        worst = max(ch, key=ch.get)
        rows.append({"case": name, "max_change": round(ch[worst], 1), "max_change_field": worst,
                     "mean_change": round(float(np.mean(list(ch.values()))), 1),
                     "face_px": round(m["face_px"], 1), "pose": m["pose"], "turned_upright_deg": m.get("leaned_deg")})

    im = Image.fromarray(rgb)
    for deg in (15, 30, 45):
        compare(f"photo tilted {deg} degrees in the picture", np.asarray(im.rotate(deg, expand=True, fillcolor=(128, 128, 128))))
    compare("photo tilted 30 degrees, measured without turning it upright first",
            np.asarray(im.rotate(30, expand=True, fillcolor=(128, 128, 128))), upright=False)
    face_px = measured(str(first))[1]["face_px"]
    for want in (160, 120, 100, 90, 80, 60):
        s = want / face_px
        small = im.resize((max(8, round(im.width * s)), max(8, round(im.height * s))), Image.LANCZOS)
        compare(f"photo scaled so the face is {want} px wide", np.asarray(small))
    # A turned head: the average head rendered turned, read as a front photo, against its own
    # render from the front.
    sc, s = build({})
    straight = ffp.differences(measured(str(render(sc, s, "front")))[0])
    for deg in (10, 20, 30, 45):
        compare(f"head turned {deg} degrees (render, against its front render)",
                str(render(sc, s, f"yaw{deg}", yaw=math.radians(deg))), against=straight)
    # No face: a plain block rendered by SolidCraft.
    WORK.mkdir(parents=True, exist_ok=True)
    block = WORK / "block.json"
    block.write_text(json.dumps([{"command": "solid.box", "params": {"length": 40, "width": 30, "height": 20, "operation": "new", "name": "Block"}}]))
    noface = WORK / "noface.png"
    if not noface.exists():
        run([SCCLI, "snapshot", str(block), "--out", str(noface), "--no-grid", "--no-axes", "--width", "500", "--height", "500"], timeout=300)
    compare("a picture with no face (a block)", str(noface))
    # Two faces: two portraits side by side.
    files = [fs[0] for fs in people.values()][:2]
    a, b = [Image.open(f).convert("RGB") for f in files]
    b = b.resize((round(b.width * a.height / b.height), a.height))
    two = Image.new("RGB", (a.width + b.width, a.height))
    two.paste(a, (0, 0))
    two.paste(b, (a.width, 0))
    compare("two portraits side by side", np.asarray(two))
    # Glasses: the portraits marked as wearing glasses, against the same person without (if any).
    src = json.loads((PHOTOS / "SOURCES.json").read_text())
    for f in src["photos"]:
        if f.get("glasses"):
            r, m = measured(str(PHOTOS / f["file"]))
            rows.append({"case": f"glasses: {f['file']}", "refused": None if r else m, "pose": m["pose"] if r else None})
    out = {"base_photo": first.name, "cases": rows}
    save("robust", out)
    return out


def summary():
    """check/results/summary.md: the numbers of every check, in tables."""
    syn, pho, rep, rob, wrp = load("synthetic"), load("photos"), load("repeat"), load("robust"), load("warp")
    L = ["# face-from-photo check: results", "",
         "Made by `python tools/face-from-photo/check.py all`. Numbers are field values: percent differences from the average face (degrees for eye tilt).", ""]
    if wrp and rep:
        # Per field: does a photo carry it? Two tests: the warp gain (how much of a known change
        # MediaPipe reads back off a real photo) and within/between (two photos of one person
        # agree better than two people's).
        L += ["## Which fields a photo determines", "",
              f"*Gain*: the median share of a change the plugin would make that MediaPipe reads back off a real portrait warped by that change (from the warp check; 1 is all). "
              f"face_from_photo divides a field by its gain where the gain is at least {ffp.GAIN_TRUSTED}; the others are listed as weak. "
              "*Within / between*: from (c). *Verdict*: **good** when the gain is at least the threshold and within / between is at most 0.5; "
              "**rough** when one of them holds; **weak** when neither does. Depth fields have no warp gain (a front photo cannot be warped in depth).", "",
              "| field | gain | within / between | verdict |", "|---|---|---|---|"]
        for k in ffp.MEASURED:
            g = (wrp["fields"].get(k) or {}).get("gain_median")
            r = (rep["fields"].get(k) or {}).get("ratio")
            ok_g = g is not None and g >= ffp.GAIN_TRUSTED
            ok_r = r is not None and r <= 0.5
            verdict = "good" if ok_g and ok_r else "rough" if ok_g or ok_r else "weak"
            L.append(f"| {k} | {'-' if g is None else f'{g:.2f}'} | {'-' if r is None else f'{r:.2f}'} | {verdict} |")
        L.append("")
    if wrp:
        L += ["## (a, on photos) Warp: each portrait warped as the plugin moves its landmarks for one field", "",
              f"{wrp['photos']} portraits, each field set to 60% of its range end both ways. *Asked*: the change the warp makes (field units). "
              "*Gain*: median got / asked, with the middle half of the portraits. *Halves*: the median gain on two halves of the people "
              "(does one half predict the other?). *Error*: mean |got - asked|. Example pictures (photo, warped): `check/results/warp/`.", "",
              "| field | asked | gain | middle half | halves | error |", "|---|---|---|---|---|---|"]
        for k, v in wrp["fields"].items():
            if v.get("gain_median") is None:
                continue
            q = v["gain_q25_q75"]
            L.append(f"| {k} | {v['asked_mean_abs']:.1f} | {v['gain_median']:.2f} | {q[0]:.2f} to {q[1]:.2f} | "
                     f"{v['gain_half_a']:.2f} / {v['gain_half_b']:.2f} | {v['error_mean_abs']:.1f} |")
        L.append("")
    if syn:
        L += ["## (a) Synthetic round trip: fields in, head built and rendered, fields measured", "",
              "Each field set alone to 60% of its range end (both ways), plus random mixes of every field at up to 40%. "
              "*Gain*: how much of the asked difference the render gives back (1 is all). *Error*: mean |measured - asked|. "
              "*Leak*: median |measured| of this field on heads where only another field was set.", "",
              "| field | from | asked → measured | gain | error | error in mixes | leak |", "|---|---|---|---|---|---|---|"]
        for k, v in syn["fields"].items():
            pairs = ", ".join(f"{i:+g}→{o:+.1f}" for i, o in v["asked_and_got"])
            fmt = lambda x: "-" if x is None else f"{x:.2f}"
            L.append(f"| {k} | {v['from']} | {pairs} | {fmt(v['gain'])} | {fmt(v['mean_abs_error'])} | {fmt(v['mix_mean_abs_error'])} | {fmt(v['leak_median'])} |")
        L.append("")
    if pho:
        built = [r for r in pho["photos"] if r.get("error")]
        L += ["## (b) Real portraits: photo → fields → head → render → fields", "",
              f"{len(pho['photos'])} portraits, {len(built)} built and measured. *Error*: mean |render's difference from the average head - photo's difference from the average portrait|. "
              "*Photo spread*: standard deviation of the field over the portraits (how much faces differ). A field whose error is well below its spread is carried over; one whose error is near it is not. "
              "The render is read by MediaPipe as well, and on these flat-shaded renders it gives back only the gains of (a), "
              "so this error counts the render's reading too: it is an upper bound on what the head loses.", "",
              "| field | error | photo spread | error / spread | photos at the range's end |", "|---|---|---|---|---|"]
        for k, v in pho["fields"].items():
            ratio = v["mean_abs_error"] / v["photo_spread"] if v["photo_spread"] else float("nan")
            L.append(f"| {k} | {v['mean_abs_error']:.1f} | {v['photo_spread']:.1f} | {ratio:.2f} | {v['clamped_in']} |")
        L += ["", "Side-by-side pictures: `check/results/side-by-side/`.", ""]
        refused = [r for r in pho["photos"] if r.get("refused") or r.get("plugin_refuses")]
        for r in refused:
            L.append(f"- {r['photo']}: {r.get('refused') or 'the plugin refuses its fields: ' + r['plugin_refuses']}")
        L.append("")
    if rep:
        L += ["## (c) Repeatability: two portraits of one person against two people", "",
              f"{len(rep['people_with_two_photos'])} people with two different portraits, {rep['people']} people in all, "
              f"{rep.get('same_photo_pairs', 0)} photographs listed twice in different crops. "
              "*Within*: mean |photo 1 - photo 2| of one person. *Between*: mean |difference| between two people. Below 1, the photos tell people apart on this field. "
              "*Same photo*: mean |difference| between two crops of one photograph (the reading's own noise).", "",
              "| field | within | between | within / between | same photo, other crop |", "|---|---|---|---|---|"]
        for k, v in rep["fields"].items():
            fmt = lambda x: "-" if x is None else f"{x:.1f}"
            ratio = "-" if v["ratio"] is None else f"{v['ratio']:.2f}"
            L.append(f"| {k} | {fmt(v['within_person'])} | {fmt(v['between_people'])} | {ratio} | {fmt(v.get('same_photo_cropped'))} |")
        L.append("")
    if rob:
        L += ["## (d) Robustness", "",
              f"Changes are field values against `{rob['base_photo']}` as it is; the turned heads against the same head's render from the front. "
              "For scale: two crops of one photograph differ by about 1 on average (c).", "", "| case | result |", "|---|---|"]
        for r in rob["cases"]:
            if r.get("refused"):
                res = f"refused: {r['refused']}"
            elif "max_change" in r:
                res = (f"measured; fields change by {r['mean_change']} on average, {r['max_change']} at most ({r.get('max_change_field')}); "
                       f"pose yaw {r['pose']['yaw']}, pitch {r['pose']['pitch']}, roll {r['pose']['roll']}"
                       + (f"; turned upright by {abs(r['turned_upright_deg'])} degrees first" if r.get("turned_upright_deg") is not None else ""))
            else:
                res = f"measured; pose {r.get('pose')}"
            L.append(f"| {r['case']} | {res} |")
        L.append("")
    RESULTS.mkdir(parents=True, exist_ok=True)
    (RESULTS / "summary.md").write_text("\n".join(L))
    print("\n".join(L))


def main():
    global JOBS
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["all", "calibrate", "synthetic", "warp", "photos", "repeat", "robust", "summary"])
    ap.add_argument("--jobs", type=int, default=2)
    a = ap.parse_args()
    JOBS = a.jobs
    steps = ["warp", "calibrate", "synthetic", "photos", "repeat", "robust", "summary"] if a.what == "all" else [a.what]
    for s in steps:
        print(f"== {s}", flush=True)
        globals()[s]()


if __name__ == "__main__":
    main()
