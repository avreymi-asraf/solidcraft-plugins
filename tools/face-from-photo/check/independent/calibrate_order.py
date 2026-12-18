#!/usr/bin/env python3
"""Shows that `check.py all` measures photos with the calibration it had before its own
calibrate step, not the one that step writes.

    python calibrate_order.py SCRATCH_CLONE     # a throw-away clone of the repo, never the working one

In SCRATCH_CLONE/tools/face-from-photo it sets average_photo.json aside (a fresh start, or any
change of photos), imports check.py as `check.py all` does, runs check.calibrate(), and compares the
gains and average face_from_photo holds in memory (which the later steps of `all` use) with the file
calibrate just wrote; then measures one photo both ways. The file is put back at the end.
Writes results/calibrate-order.json.
"""
import importlib
import json
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
clone = Path(sys.argv[1]).resolve()
tool = clone / "tools" / "face-from-photo"
cal = tool / "average_photo.json"
backup = cal.with_suffix(".json.bak")
shutil.move(cal, backup)
try:
    sys.path.insert(0, str(tool))
    import check  # noqa: E402  (imports face_from_photo with no calibration file: no gains)
    ffp = check.ffp
    before = {"gain": dict(ffp.GAIN), "scaled": sorted(ffp.SCALE), "weak": len(ffp.WEAK)}
    check.calibrate()  # writes average_photo.json from check/photos and report-warp.json
    written = json.loads(cal.read_text())
    after_in_memory = {"gain": dict(ffp.GAIN), "scaled": sorted(ffp.SCALE), "weak": len(ffp.WEAK)}
    photo = sorted((tool / "check" / "photos").glob("*.jpg"))[0]
    stale, _ = ffp.fields_from_photos(str(photo))
    importlib.reload(ffp)  # what a second run of check.py would see
    fresh, _ = ffp.fields_from_photos(str(photo))
    diff = {k: [stale["fields"][k], fresh["fields"][k]] for k in ffp.MEASURED if abs(stale["fields"][k] - fresh["fields"][k]) > 0.05}
    res = {"in_memory_before_calibrate": before, "file_written_by_calibrate": {"gains": len(written["gain"]), "people": written["people"]},
           "in_memory_after_calibrate": after_in_memory,
           "photo": photo.name, "fields_that_differ_[as_all_would_measure, after_reload]": diff}
    (HERE / "results" / "calibrate-order.json").write_text(json.dumps(res, indent=1))
    print(json.dumps({k: v for k, v in res.items() if k != "in_memory_before_calibrate"}, indent=1))
finally:
    shutil.move(backup, cal)
