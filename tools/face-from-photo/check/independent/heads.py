#!/usr/bin/env python3
"""Builds heads with the Head plugin through solidcraft-cli, as an agent would (plugin.inspect, then
plugin.run add), and renders each from the front and three-quarter.

    python heads.py JOBS.json OUTDIR [--jobs 3]

JOBS.json: [{"name": ..., "params": {...Add Head fields...}}]. For each job OUTDIR gets NAME.sc,
NAME-front.png, NAME-tq.png, and OUTDIR/replies.json gets the plugin's reply (settings, bodies, usage)
or its refusal. Needs $SCCLI (solidcraft-cli) and $HEAD_PKG (the built package folder, dist/head).
Every head is the default 7 mm high; all renders use one camera, so sizes compare.
"""
import argparse
import json
import os
import subprocess
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

CLI = os.environ.get("SCCLI", "solidcraft-cli")
PKG = os.environ.get("HEAD_PKG", str(Path(__file__).resolve().parents[4] / "plugins" / "head" / "dist" / "head"))
ENV = {**os.environ, "HOME": os.environ.get("SC_HOME", "/tmp/indep/clihome")}
# A long lens (fov 0.2 rad) so the render has little perspective; framed on a 7 mm head and its neck.
CAMERAS = {"front": {"target": [0, 0, 5.4], "yaw": 0.0, "pitch": 0.05, "distance": 52, "fov": 0.2},
           "tq": {"target": [0, 0, 5.4], "yaw": 0.6, "pitch": 0.1, "distance": 52, "fov": 0.2}}


def run_script(steps, save=None, timeout=900):
    with tempfile.TemporaryDirectory() as tmp:
        script, out = os.path.join(tmp, "s.json"), os.path.join(tmp, "o.json")
        Path(script).write_text(json.dumps(steps))
        cmd = [CLI, "run", script, "--results", "--json-out", out]
        if save:
            cmd += ["--save", save]
        p = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout, env=ENV)
        data = json.loads(Path(out).read_text()) if os.path.exists(out) else None
        return p, data


def approval():
    p, data = run_script([{"command": "plugin.inspect", "params": {"path": PKG}}])
    return data[0]["approval"]


def snapshot(sc, png, cam, px=640):
    p = subprocess.run([CLI, "snapshot", str(sc), "--out", str(png), "--no-grid", "--no-axes", "--width", str(px), "--height", str(px),
                        "--camera", json.dumps(cam)], capture_output=True, text=True, timeout=600, env=ENV)
    return p.returncode == 0 and Path(png).exists()


def build(job, outdir, appr):
    sc = outdir / f"{job['name']}.sc"
    rec = {"name": job["name"], "params": job["params"]}
    t = time.time()
    if not sc.exists():
        p, data = run_script([{"command": "plugin.run", "params": {"path": PKG, "approval": appr, "entry": "add", "params": job["params"]}}], save=str(sc))
        rec["ms"] = round((time.time() - t) * 1000)
        if isinstance(data, list) and data and isinstance(data[0], dict) and "result" in data[0]:
            r = data[0]["result"]
            rec.update({"settings": r.get("settings"), "bodies": r.get("bodies"), "warnings": r.get("warnings"), "size": r.get("size"),
                        "usage": data[0].get("usage")})
        else:
            err = data.get("error") if isinstance(data, dict) else None
            rec["refused"] = str(err.get("error") if err else (p.stderr or p.stdout)[-600:])
            return rec
    for view, cam in CAMERAS.items():
        png = outdir / f"{job['name']}-{view}.png"
        if not png.exists():
            snapshot(sc, png, cam)
    return rec


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("jobs")
    ap.add_argument("outdir")
    ap.add_argument("--jobs", dest="n", type=int, default=3)
    a = ap.parse_args()
    jobs = json.loads(Path(a.jobs).read_text())
    outdir = Path(a.outdir)
    outdir.mkdir(parents=True, exist_ok=True)
    appr = approval()
    old = json.loads((outdir / "replies.json").read_text()) if (outdir / "replies.json").exists() else {}
    with ThreadPoolExecutor(a.n) as ex:
        recs = list(ex.map(lambda j: build(j, outdir, appr), jobs))
    for r in recs:
        if "settings" in r or "refused" in r or r["name"] not in old:
            old[r["name"]] = r
        print(r["name"], "refused: " + r["refused"][:200] if "refused" in r else f"ok {r.get('ms', 'cached')} ms")
    (outdir / "replies.json").write_text(json.dumps(old, indent=1))


if __name__ == "__main__":
    main()
