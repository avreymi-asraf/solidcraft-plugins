#!/usr/bin/env python3
"""Which fields tell people apart, on the independent photo set: within one person against between
people, field by field (with a bootstrap over people), and identification: does photo 2 of a person
find photo 1 of the same person among everyone's photo 1?

    python field_stats.py                # reads results/tool-answers.json, writes results/field-stats.json

Two versions of each field: the tool's output (gain-scaled, clamped to the plugin's range, as a person
gets it) and the raw difference MediaPipe measures (no gain, no clamp), re-measured here.
"""
import json
import random
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent.parent))
import face_from_photo as ffp  # noqa: E402

GOOD = ["face_length", "eye_gap", "eye_open", "eye_tilt", "brow_height", "mouth_width", "chin_length"]
ROUGH = ["cheek_width", "jaw_width", "chin_width", "nose_width", "eye_size", "lips"]


def load():
    ans = json.loads((HERE / "results" / "tool-answers.json").read_text())
    rows = []
    for f, a in sorted(ans.items()):
        if "fields" not in a:
            continue
        stem = f[:-4]
        person, n = stem.rsplit("-", 1)
        m = ffp.measure_photo(str(HERE / "photos" / f))
        raw = ffp.differences(ffp.ratios(m["points"]))
        rows.append({"file": f, "person": person, "n": int(n), "out": {k: a["fields"][k] for k in ffp.MEASURED}, "raw": raw,
                     "guess": {k: a["fields"].get(k) for k in ("skin", "hair", "hair_color", "eye_color")}})
    return rows


def within_between(rows, key, people_sample=None):
    by = {}
    for r in rows:
        by.setdefault(r["person"], []).append(r)
    people = people_sample or sorted(by)
    pairs = [p for p in people if len(by[p]) >= 2]
    firsts = [min(by[p], key=lambda r: r["n"]) for p in people]
    out = {}
    for k in ffp.MEASURED:
        within = [abs(by[p][0][key][k] - by[p][1][key][k]) for p in pairs]
        xs = [r[key][k] for r in firsts]
        between = [abs(a - b) for i, a in enumerate(xs) for j, b in enumerate(xs) if j > i and people[i] != people[j]]
        out[k] = (float(np.mean(within)) if within else None, float(np.mean(between)) if between else None)
    return out


def identify(rows, key, fields):
    """Photo 2 of each person with two, against photo 1 of everyone: rank of the right one."""
    by = {}
    for r in rows:
        by.setdefault(r["person"], {})[r["n"]] = r
    gallery = [by[p][1] for p in sorted(by) if 1 in by[p]]
    X = np.array([[g[key][k] for k in fields] for g in gallery])
    sd = X.std(0)
    sd[sd < 1e-9] = 1.0
    ranks = []
    for p in sorted(by):
        if 2 not in by[p] or 1 not in by[p]:
            continue
        q = np.array([by[p][2][key][k] for k in fields])
        d = np.sqrt((((X - q) / sd) ** 2).sum(1))
        order = [gallery[i]["person"] for i in np.argsort(d)]
        ranks.append(order.index(p) + 1)
    return ranks, len(gallery)


def main():
    rows = load()
    people = sorted({r["person"] for r in rows})
    res = {"photos": len(rows), "people": len(people), "pairs": sorted({r["person"] for r in rows if r["n"] == 2}), "fields": {}}
    for key in ("out", "raw"):
        wb = within_between(rows, key)
        rng = random.Random(1)
        boots = {k: [] for k in ffp.MEASURED}
        for _ in range(1000):
            sample = [rng.choice(people) for _ in people]
            # keep the bootstrap's people distinct for pairs of people; repeats count as they come
            b = within_between(rows, key, sample)
            for k in ffp.MEASURED:
                w, bt = b[k]
                if w is not None and bt:
                    boots[k].append(w / bt)
        for k in ffp.MEASURED:
            w, b = wb[k]
            ci = [float(np.percentile(boots[k], 5)), float(np.percentile(boots[k], 95))] if boots[k] else None
            res["fields"].setdefault(k, {})[key] = {"within": round(w, 2), "between": round(b, 2), "ratio": round(w / b, 2), "ratio_90ci": [round(c, 2) for c in ci]}
    ident = {}
    for name, fields in (("all 17", ffp.MEASURED), ("good 7", GOOD), ("rough 6", ROUGH)):
        for key in ("out", "raw"):
            ranks, n = identify(rows, key, fields)
            ident[f"{name} {key}"] = {"ranks": ranks, "rank1": sum(1 for r in ranks if r == 1), "queries": len(ranks), "gallery": n,
                                     "mean_rank": round(float(np.mean(ranks)), 2), "chance_mean_rank": (n + 1) / 2}
    # Appearance guesses: agreement between the two photos of one person, and identification by them.
    by = {}
    for r in rows:
        by.setdefault(r["person"], {})[r["n"]] = r
    agree = {k: [by[p][1]["guess"][k] == by[p][2]["guess"][k] for p in by if 1 in by[p] and 2 in by[p]] for k in ("skin", "hair", "hair_color", "eye_color")}
    res["appearance_same_person_agreement"] = {k: f"{sum(v)}/{len(v)}" for k, v in agree.items()}
    res["identification"] = ident
    (HERE / "results" / "field-stats.json").write_text(json.dumps(res, indent=1))
    print(f"{res['photos']} photos, {res['people']} people, pairs: {res['pairs']}")
    print(f"{'field':15s} {'out w/b':>8s} {'90% CI':>14s} {'raw w/b':>8s} {'90% CI':>14s}")
    for k, v in res["fields"].items():
        o, r = v["out"], v["raw"]
        print(f"{k:15s} {o['ratio']:8.2f} {str(o['ratio_90ci']):>14s} {r['ratio']:8.2f} {str(r['ratio_90ci']):>14s}   within {o['within']:.1f} between {o['between']:.1f}")
    for k, v in ident.items():
        print(f"identify {k:14s}: rank-1 {v['rank1']}/{v['queries']} (chance {v['queries'] / v['gallery']:.2f}), mean rank {v['mean_rank']} (chance {v['chance_mean_rank']}) ranks {v['ranks']}")
    print("appearance agreement within a person:", res["appearance_same_person_agreement"])


if __name__ == "__main__":
    main()
