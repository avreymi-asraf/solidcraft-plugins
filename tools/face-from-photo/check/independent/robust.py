#!/usr/bin/env python3
"""What face_from_photo does with photos that are not clean portraits, on the independent set.

    python robust.py      # prints; writes results/robust.json and the test pictures to $TMPDIR/indep-robust/

Every case goes through fields_from_photos (what the command line runs). Changes are in field
units against the same photo as it is; for scale, the same person's two photos differ by 0.6 to 16
per field (field_stats.py, "within").
"""
import io
import json
import sys
import tempfile
from pathlib import Path

import numpy as np
from PIL import Image, ImageOps

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent.parent))
import face_from_photo as ffp  # noqa: E402

OUT = Path(tempfile.gettempdir()) / "indep-robust"
GUESSES = ("skin", "hair", "hair_color", "eye_color")


def run(img, name):
    """The tool's answer for a picture (saved as a file first, as a person would give it)."""
    OUT.mkdir(parents=True, exist_ok=True)
    path = OUT / f"{name}.png"
    Image.fromarray(img).save(path) if isinstance(img, np.ndarray) else img.save(path)
    try:
        ans, m = ffp.fields_from_photos(str(path))
        return {"fields": ans["fields"], "pose": ans["pose"], "face_px": ans["face_width_px"], "warnings": ans["warnings"]}
    except ffp.Refused as e:
        return {"refused": str(e)}


def change(a, b):
    if "fields" not in a or "fields" not in b:
        return None
    d = {k: abs(a["fields"][k] - b["fields"][k]) for k in ffp.MEASURED}
    worst = max(d, key=d.get)
    guesses = {k: (a["fields"].get(k), b["fields"].get(k)) for k in GUESSES if a["fields"].get(k) != b["fields"].get(k)}
    return {"mean": round(float(np.mean(list(d.values()))), 2), "max": round(d[worst], 1), "max_field": worst, "guesses_changed": guesses}


def main():
    rows = []
    photos = HERE / "photos"

    def case(name, base_name, base, img, note=""):
        r = run(img, name)
        c = change(base, r)
        row = {"case": name, "photo": base_name, "note": note}
        if "refused" in r:
            row["result"] = "refused: " + r["refused"]
        else:
            row["result"] = "measured"
            row["pose"] = r["pose"]
            row["face_px"] = r["face_px"]
            row["warnings"] = r["warnings"]
            row["change"] = c
        rows.append(row)
        print(f"{name:55s} {row['result'][:120]} {json.dumps(c) if c else ''}")

    for stem in ("hirono-1", "pettit-1", "epps-1"):
        im = Image.open(photos / f"{stem}.jpg").convert("RGB")
        base = run(im, f"{stem}-as-is")
        print(f"== {stem}: {base.get('refused') or 'measured, face ' + str(base.get('face_px')) + ' px'}")
        case(f"{stem} mirrored left-right", stem, base, ImageOps.mirror(im), "every measure is a left/right mean: should not change")
        for deg in (15, 30, 45, 90):
            case(f"{stem} tilted {deg} degrees", stem, base, im.rotate(deg, expand=True, fillcolor=(128, 128, 128)))
        W = base.get("face_px", 200)
        for want in (150, 120, 100, 90, 85, 70):
            s = want / W
            case(f"{stem} scaled, face {want} px", stem, base, im.resize((max(8, round(im.width * s)), max(8, round(im.height * s))), Image.LANCZOS))
        for side in (1200, 1600, 2400, 3200):
            canvas = Image.new("RGB", (side, side), tuple(int(c) for c in np.median(np.asarray(im).reshape(-1, 3), 0)))
            canvas.paste(im, ((side - im.width) // 2, (side - im.height) // 2))
            case(f"{stem} at its size in a {side} px square picture", stem, base, canvas,
                 f"the face stays {W:.0f} px wide, {100 * W / side:.0f}% of the picture's width")
        buf = io.BytesIO()
        im.save(buf, "JPEG", quality=8)
        case(f"{stem} saved as JPEG quality 8", stem, base, Image.open(io.BytesIO(buf.getvalue())).convert("RGB"))
        case(f"{stem} in black and white", stem, base, ImageOps.grayscale(im).convert("RGB"), "skin/hair colors cannot be read from gray")
        dark = Image.fromarray((np.asarray(im).astype(float) * 0.35).astype(np.uint8))
        case(f"{stem} underexposed (35% brightness)", stem, base, dark)
        warm = Image.fromarray(np.clip(np.asarray(im).astype(float) * np.array([1.15, 1.0, 0.8]), 0, 255).astype(np.uint8))
        case(f"{stem} warm white balance (R x1.15, B x0.8)", stem, base, warm, "a common indoor colour cast")
    # Two faces side by side; one large face with a small one beside it.
    a = Image.open(photos / "hirono-1.jpg").convert("RGB")
    b = Image.open(photos / "pettit-1.jpg").convert("RGB").resize((round(a.height * 596 / 600), a.height))
    two = Image.new("RGB", (a.width + b.width, a.height))
    two.paste(a, (0, 0))
    two.paste(b, (a.width, 0))
    base_a = run(a, "hirono-1-again")
    case("two portraits side by side", "hirono-1", base_a, two)
    small_b = b.resize((b.width * 2 // 5, b.height * 2 // 5))
    two2 = two.copy()
    two2.paste(Image.new("RGB", b.size, (128, 128, 128)), (a.width, 0))
    two2.paste(small_b, (a.width + 20, a.height - small_b.height))
    case("a large face with a small second face (40%) beside it", "hirono-1", base_a, two2, "measures the larger one, says nothing")
    # No face: a flag-and-background crop, a plain gray picture, noise.
    flag = Image.open(photos / "aoc-2.jpg").convert("RGB").crop((0, 0, 150, 300))
    case("no face: a crop of the flag behind a portrait", "-", {}, flag)
    case("no face: plain gray", "-", {}, Image.new("RGB", (600, 600), (128, 128, 128)))
    case("no face: noise", "-", {}, Image.fromarray(np.random.default_rng(0).integers(0, 255, (600, 600, 3), dtype=np.uint8)))
    # Glasses: the same person without and with glasses (frost-1, frost-2): the change, against the other pairs' changes.
    f1, f2 = run(Image.open(photos / "frost-1.jpg").convert("RGB"), "frost-1"), run(Image.open(photos / "frost-2.jpg").convert("RGB"), "frost-2")
    rows.append({"case": "glasses: frost-1 (none) against frost-2 (glasses)", "change": change(f1, f2)})
    print("glasses frost-1 vs frost-2", change(f1, f2))
    (HERE / "results").mkdir(exist_ok=True)
    (HERE / "results" / "robust.json").write_text(json.dumps(rows, indent=1))


if __name__ == "__main__":
    main()
