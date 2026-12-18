#!/usr/bin/env python3
"""The builder's warp check (check.py warp, unchanged) run on the independent photo set: do the
gains it measured on its 22 portraits hold on other faces?

    python warp_new.py     # writes results/warp-new-photos.json; scratch in $TMPDIR/indep-warp/

Imports check.py and points its photo list, results and scratch folders elsewhere; the code that
warps and measures is the builder's own.
"""
import json
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent.parent))
import check  # noqa: E402

scratch = Path(tempfile.gettempdir()) / "indep-warp"
check.RESULTS = scratch / "results"
check.WORK = scratch / "work"


def photo_list(crops=False):
    src = json.loads((HERE / "photos" / "SOURCES.json").read_text())
    people = {}
    for f in src["photos"]:
        people.setdefault(f["person"], []).append(HERE / "photos" / f["file"])
    return people


check.photo_list = photo_list
out = check.warp()
old = json.loads((HERE.parent / "results" / "report-warp.json").read_text())
rows = {k: {"gain_new_photos": v["gain_median"], "middle_half": v["gain_q25_q75"], "gain_builder_photos": old["fields"][k]["gain_median"]}
        for k, v in out["fields"].items()}
(HERE / "results" / "warp-new-photos.json").write_text(json.dumps({"photos": out["photos"], "fields": rows}, indent=1))
for k, v in rows.items():
    print(f"{k:15s} new photos {v['gain_new_photos']:.2f} (middle half {v['middle_half'][0]:.2f}-{v['middle_half'][1]:.2f})  builder's photos {v['gain_builder_photos']:.2f}")
