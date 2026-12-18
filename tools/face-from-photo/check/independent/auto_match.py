#!/usr/bin/env python3
"""Automatic matching of heads to photos, the blind test without a judge.

    python auto_match.py SHAPE_DIR AVG_FRONT_PNG [--tag NAME] [--suffix S]

SHAPE_DIR holds STEM-front.png and STEM-tq.png for every photo (heads built from each photo's face
code, no hair, one skin colour: face shape only); AVG_FRONT_PNG is the average head rendered the same
way. --suffix picks renders named STEM{S}-front.png (say -e2 for Emphasis 2). Three tests:

1. render-to-render (identity at the head level): the head built from a person's photo 2 against the
   heads built from everyone's photo 1, by the pixel distance of their renders (front and
   three-quarter, grey levels). Is the nearest head the same person's?
2. landmarks on the render: MediaPipe reads each head's front render the way it reads a photo
   (face_from_photo's own measure), as differences from the average head's render. Per field: does
   what the render shows follow what the photo asked (correlation over the heads)?
3. photo-to-head matching: each photo's fields against each head's render reading (fields z-scored
   over the set, cosine similarity); rank of the right head, for the same photo and across photos.
Writes results/auto-match[-NAME].json and prints a summary. Chance: rank 1 with probability 1/N.
"""
import argparse
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent.parent))
import face_from_photo as ffp  # noqa: E402


def grey(path, size=128):
    im = Image.open(path).convert("L")
    w = im.width
    im = im.crop((int(0.2 * w), int(0.04 * w), int(0.8 * w), int(0.84 * w))).resize((size, round(size * 0.8 / 0.6)))
    return np.asarray(im, dtype=float) / 255.0


def render_fields(png, ref):
    try:
        m = ffp.measure_photo(str(png))
    except ffp.Refused as e:
        return None
    r = ffp.ratios(m["points"])
    return {k: (r[k] - ref[k]) if k in ffp.DEGREES else 100.0 * (r[k] / ref[k] - 1.0) for k in ffp.MEASURED}


def ranks_by(sim, q_ids, g_ids, higher_is_closer):
    out = []
    for i, q in enumerate(q_ids):
        order = np.argsort(-sim[i] if higher_is_closer else sim[i])
        out.append([g_ids[j] for j in order].index(q) + 1)
    return out


def summary(name, ranks, n):
    r1 = sum(1 for r in ranks if r == 1)
    print(f"{name:62s} rank-1 {r1}/{len(ranks)} (chance {len(ranks) / n:.1f}), mean rank {np.mean(ranks):.1f} (chance {(n + 1) / 2:.1f})")
    return {"ranks": ranks, "rank1": r1, "queries": len(ranks), "gallery": n, "mean_rank": round(float(np.mean(ranks)), 2), "chance_mean_rank": (n + 1) / 2}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("shape_dir")
    ap.add_argument("avg_front")
    ap.add_argument("--tag", default="")
    ap.add_argument("--suffix", default="")
    ap.add_argument("--stems", default="", help="comma-separated photo stems to keep (default: every head found)")
    a = ap.parse_args()
    d = Path(a.shape_dir)
    ans = json.loads((HERE / "results" / "tool-answers.json").read_text())
    stems = sorted(f[:-4] for f, v in ans.items() if "fields" in v and (d / f"{f[:-4]}{a.suffix}-front.png").exists())
    if a.stems:
        stems = [s for s in stems if s in a.stems.split(",")]
    person = {s: s.rsplit("-", 1)[0] for s in stems}
    firsts = {}
    for s in stems:
        firsts.setdefault(person[s], s)
    gallery = sorted(firsts.values())
    pairs = [s for s in stems if s.endswith("-2") and person[s] in firsts and firsts[person[s]] != s]
    res = {"heads": len(stems), "gallery": len(gallery), "pair_queries": len(pairs)}

    # 1. render to render
    vec = {s: np.concatenate([grey(d / f"{s}{a.suffix}-front.png").ravel(), grey(d / f"{s}{a.suffix}-tq.png").ravel()]) for s in stems}
    G = np.array([vec[g] for g in gallery])
    dist = np.array([np.sqrt(((G - vec[q]) ** 2).sum(1)) for q in pairs])
    if pairs:
        res["render_to_render"] = summary("1. head(photo 2) -> heads(photo 1), render pixels", ranks_by(dist, [person[q] for q in pairs], [person[g] for g in gallery], False), len(gallery))
    # how far apart heads are: two people's heads, one person's two heads, a head and the average
    avg_vec = np.concatenate([grey(a.avg_front).ravel(), grey(str(a.avg_front).replace("-front", "-tq")).ravel()])
    betw = [np.sqrt(((vec[x] - vec[y]) ** 2).mean()) for i, x in enumerate(gallery) for y in gallery[i + 1:]]
    within = [np.sqrt(((vec[q] - vec[firsts[person[q]]]) ** 2).mean()) for q in pairs]
    to_avg = [np.sqrt(((vec[g] - avg_vec) ** 2).mean()) for g in gallery]
    res["pixel_rms"] = {"between_people": round(float(np.mean(betw)), 4), "within_person": round(float(np.mean(within)), 4) if within else None, "head_to_average": round(float(np.mean(to_avg)), 4)}
    print("   pixel RMS difference (grey 0-1): between people", res["pixel_rms"]["between_people"], "within a person", res["pixel_rms"]["within_person"], "head to the average head", res["pixel_rms"]["head_to_average"])

    # 2. MediaPipe on the renders
    ref_m = ffp.measure_photo(str(a.avg_front))
    ref = ffp.ratios(ref_m["points"])
    rf = {s: render_fields(d / f"{s}{a.suffix}-front.png", ref) for s in stems}
    read = [s for s in stems if rf[s]]
    res["renders_read"] = len(read)
    corr = {}
    for k in ffp.MEASURED:
        x = np.array([ans[s + ".jpg"]["fields"][k] for s in read])
        y = np.array([rf[s][k] for s in read])
        corr[k] = round(float(np.corrcoef(x, y)[0, 1]), 2) if x.std() > 1e-9 and y.std() > 1e-9 else None
        slope = float(np.polyfit(x, y, 1)[0]) if x.std() > 1e-9 else None
        corr[k] = {"r": corr[k], "slope": round(slope, 3) if slope is not None else None}
    res["field_readback"] = corr
    print("2. per field, photo's field against the head render's reading: r (slope)")
    print("   " + ", ".join(f"{k} {v['r']} ({v['slope']})" for k, v in corr.items()))

    # 3. photo fields against head render readings
    def z(rows):
        M = np.array(rows, dtype=float)
        sd = M.std(0)
        sd[sd < 1e-9] = 1.0
        return (M - M.mean(0)) / sd
    g_read = [g for g in gallery if rf[g]]
    q2 = [q for q in pairs if firsts[person[q]] in g_read]
    H = z([[rf[g][k] for k in ffp.MEASURED] for g in g_read])
    # photo fields z-scored once over every photo used (gallery photos and the second photos)
    allP = z([[ans[s + ".jpg"]["fields"][k] for k in ffp.MEASURED] for s in g_read + q2])
    P, Q = allP[:len(g_read)], allP[len(g_read):]
    Hn = H / np.linalg.norm(H, axis=1, keepdims=True)
    Pn = P / np.linalg.norm(P, axis=1, keepdims=True)
    sim = Pn @ Hn.T
    res["photo_to_head_same_photo"] = summary("3a. photo -> head built from it, landmark reading of the render", ranks_by(sim, [person[g] for g in g_read], [person[g] for g in g_read], True), len(g_read))
    # across photos: photo 2's fields against heads built from photo 1
    if q2:
        Qn = Q / np.linalg.norm(Q, axis=1, keepdims=True)
        sim2 = Qn @ Hn.T
        res["photo2_to_head1"] = summary("3b. photo 2 -> heads built from photo 1, landmark reading", ranks_by(sim2, [person[q] for q in q2], [person[g] for g in g_read], True), len(g_read))
        # the same with the photo fields themselves (no head): the ceiling a head could reach
        sim3 = Qn @ Pn.T
        res["photo2_to_photo1_fields"] = summary("3c. photo 2 -> photo 1 fields directly (no head; the ceiling)", ranks_by(sim3, [person[q] for q in q2], [person[g] for g in g_read], True), len(g_read))
    res["render_fields"] = rf
    (HERE / "results" / f"auto-match{('-' + a.tag) if a.tag else ''}.json").write_text(json.dumps(res, indent=1))


if __name__ == "__main__":
    main()
