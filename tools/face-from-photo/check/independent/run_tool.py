#!/usr/bin/env python3
"""Runs face_from_photo.py exactly as a person would (its command line, --json) on every photo of
photos/SOURCES.json and keeps the answers: results/tool-answers.json.

    python run_tool.py [--python PY]

PY is the interpreter with the tool's requirements (default: the one running this script).
"""
import argparse
import json
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
TOOL = HERE.parent.parent / "face_from_photo.py"


def answer(py, photo):
    p = subprocess.run([py, str(TOOL), str(photo), "--json"], capture_output=True, text=True, timeout=300)
    try:
        out = json.loads(p.stdout)
    except ValueError:
        out = {"error": (p.stderr or p.stdout)[-800:]}
    out["exit"] = p.returncode
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--python", default=sys.executable)
    a = ap.parse_args()
    src = json.loads((HERE / "photos" / "SOURCES.json").read_text())
    res = {}
    for f in src["photos"]:
        r = answer(a.python, HERE / "photos" / f["file"])
        res[f["file"]] = r
        if "fields" in r:
            print(f"{f['file']:16s} exit {r['exit']} pose {r['pose']} code {r['face_code']} hair {r['fields'].get('hair')} "
                  f"{r['fields'].get('hair_color')} skin {r['fields'].get('skin')} eyes {r['fields'].get('eye_color')} clamped {r['clamped']}")
        else:
            print(f"{f['file']:16s} exit {r['exit']} {r.get('refused') or r.get('error')}")
    (HERE / "results").mkdir(exist_ok=True)
    (HERE / "results" / "tool-answers.json").write_text(json.dumps(res, indent=1))


if __name__ == "__main__":
    main()
