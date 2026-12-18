#!/usr/bin/env python3
"""The builder's photo set (check/photos), measured afresh: within/between per field on its five
pairs and the same identification test as field_stats.py, for comparison with the new set.

    python builder_set_stats.py   # prints; writes results/builder-set-stats.json
"""
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent.parent))
sys.path.insert(0, str(HERE))
import face_from_photo as ffp  # noqa: E402
from field_stats import GOOD, ROUGH  # noqa: E402

PHOTOS = HERE.parent / "photos"


def main():
    src = json.loads((PHOTOS / "SOURCES.json").read_text())
    rows = []
    for f in src["photos"]:
        if f.get("same_photo_as") or f.get("use", "face") != "face":
            continue
        try:
            ans, _ = ffp.fields_from_photos(str(PHOTOS / f["file"]))
        except ffp.Refused as e:
            print("refused", f["file"], e)
            continue
        n = int(f["file"].rsplit("-", 1)[1][:-4])
        rows.append({"person": f["person"], "n": n, "out": {k: ans["fields"][k] for k in ffp.MEASURED}})
    by = {}
    for r in rows:
        by.setdefault(r["person"], {})[r["n"]] = r
    pairs = [p for p in by if 1 in by[p] and 2 in by[p]]
    firsts = [by[p][min(by[p])] for p in sorted(by)]
    res = {"people": len(by), "pairs": pairs, "fields": {}}
    for k in ffp.MEASURED:
        w = float(np.mean([abs(by[p][1]["out"][k] - by[p][2]["out"][k]) for p in pairs]))
        xs = [r["out"][k] for r in firsts]
        b = float(np.mean([abs(a - c) for i, a in enumerate(xs) for c in xs[i + 1:]]))
        res["fields"][k] = {"within": round(w, 2), "between_single_photos": round(b, 2), "ratio": round(w / b, 2)}
    ident = {}
    for name, fields in (("all 17", ffp.MEASURED), ("good 7", GOOD), ("rough 6", ROUGH)):
        gallery = [by[p][1] for p in sorted(by) if 1 in by[p]]
        X = np.array([[g["out"][k] for k in fields] for g in gallery])
        sd = X.std(0)
        sd[sd < 1e-9] = 1
        ranks = []
        for p in pairs:
            q = np.array([by[p][2]["out"][k] for k in fields])
            d = np.sqrt((((X - q) / sd) ** 2).sum(1))
            ranks.append([gallery[i]["person"] for i in np.argsort(d)].index(p) + 1)
        ident[name] = {"ranks": ranks, "gallery": len(gallery)}
    res["identification"] = ident
    (HERE / "results" / "builder-set-stats.json").write_text(json.dumps(res, indent=1))
    print(f"{res['people']} people, pairs {pairs}")
    for k, v in res["fields"].items():
        print(f"{k:15s} within {v['within']:6.2f} between {v['between_single_photos']:6.2f} ratio {v['ratio']:.2f}")
    print(ident)


if __name__ == "__main__":
    main()
