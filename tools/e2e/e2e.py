#!/usr/bin/env python3
"""End-to-end runs of a SolidCraft plugin's entries, as an agent would make them.

    e2e.py cli <package-dir> <cases.json> [--only ID,...] [--profile] [--out report.json]
    e2e.py mcp <package-dir> <cases.json> [--only ID,...] [--out report.json] [--plugin-path DIR] -- <solidcraft-cli mcp args>

Two drivers, the two ways an agent reaches SolidCraft, which offer different tools:
- cli: `solidcraft-cli run` with a command script. The plugin is installed into $HOME's plugins
  folder first; each run is `plugin.run {path, entry, approval, params}` (the CLI has no
  `<plugin>.<entry>` command), on the case's design, then `inspect.measure`.
- mcp: `solidcraft-cli mcp` (headless, or bridged to a running app with `--connect HOST:PORT
  --token T`); each run is `call_command <plugin>.<entry>` with the approval hash from
  `plugin.tools`, then `measure`. The plugin must already be installed there (GUI or
  plugin.install). Where that command is unknown (0.67 bridged through `--connect` has no
  plugin commands), `--plugin-path <installed folder>` runs `plugin.run` instead; the folder
  must be allowed (`--allow-path`). Use it headless too (`-- --headless --allow-path ...`):
  headless 0.67 wants an entry's fields nested in `params` and drops the flat ones this
  harness sends to `<plugin>.<entry>`, so the run would use the defaults.

cases.json: {"plugin": id, "cases": [{id, entry, params, class, design?, setup?, repeat?, note?}]}
- design: a .sc/.json design file relative to cases.json, opened first (else an empty design);
- setup: [{command, params}] run before the entry;
- pre: [{entry, params}] runs of the plugin before the measured design state;
- after_pre: [{command, params}] run after `pre`, before the measured state: what a person did
  to the plugin's work since (renamed its parameter, built on it, deleted it);
- repeat: run the entry that many times in one design;
- bodies_added: how many bodies a must-work run should add (a panel 1, a cut 0), so a part
  that falls apart into pieces or vanishes fails;
- volume: "up" or "down", which way a must-work run should change the volume, so a run that
  reports success and changes nothing fails;
- reply: values the last run's reply must hold (a subset, numbers within 1e-6), such as the
  settings an edit kept and changed;
- class: must-work | must-refuse-clearly | out-of-scope.

Verdict per case:
- must-work: every run succeeds and every body is closed (encloses a volume).
- must-refuse-clearly: the entry is refused with a message, and the design is unchanged.
- out-of-scope: anything but a hang, a crash or a broken design.
Each run's `usage` (fuel, host calls, memory, ms) is kept for profiling.
"""
import json, os, subprocess, sys, tempfile, time
from collections import defaultdict

CLI = os.environ.get("SCCLI", "solidcraft-cli")


def load(path):
    with open(path) as f:
        return json.load(f)


def cli_install(pkg_zip):
    dry = json.loads(subprocess.run([CLI, "exec", "plugin.install", json.dumps({"path": pkg_zip, "dry_run": True})],
                                    capture_output=True, text=True, check=True).stdout)
    subprocess.run([CLI, "exec", "plugin.install", json.dumps({"path": pkg_zip, "replace": True})],
                   capture_output=True, text=True, check=True)
    return dry["approval"], dry["folder"]


def cli_case(case, base, approval, folder, profile):
    # One package approval covers every entry; a dict gives one per entry.
    approvals = defaultdict(lambda: approval) if isinstance(approval, str) else approval
    approval = approvals[case["entry"]]
    steps = list(case.get("setup", []))
    for pre in case.get("pre", []):
        steps.append({"command": "plugin.run", "params": {"path": folder, "entry": pre["entry"],
                                                          "approval": approvals[pre["entry"]], "params": pre["params"]}})
    steps.extend(case.get("after_pre", []))
    steps.append({"command": "inspect.measure", "params": {}})
    for _ in range(case.get("repeat", 1)):
        steps.append({"command": "plugin.run", "params": {"path": folder, "entry": case["entry"],
                                                          "approval": approval, "params": case["params"]}})
    steps.append({"command": "inspect.measure", "params": {}})
    with tempfile.TemporaryDirectory() as tmp:
        script, out = os.path.join(tmp, "s.json"), os.path.join(tmp, "o.json")
        json.dump(steps, open(script, "w"))
        cmd = [CLI, "run", script, "--results", "--timings", "--json-out", out]
        if case.get("design"):
            cmd += ["--in", os.path.join(base, case["design"])]
        if profile:
            cmd += ["--profile"]
        t = time.time()
        try:
            p = subprocess.run(cmd, capture_output=True, text=True, timeout=180)
        except subprocess.TimeoutExpired:
            return {"outcome": "hang", "ms": 180000}
        ms = round((time.time() - t) * 1000)
        data = load(out) if os.path.exists(out) else {}
    n_setup = len(case.get("setup", [])) + len(case.get("pre", [])) + len(case.get("after_pre", []))
    results = data.get("results", [])
    runs = [r for r in results[n_setup + 1:] if isinstance(r, dict) and "usage" in r]
    err = data.get("error")
    before = results[n_setup] if len(results) > n_setup else None
    after = results[-1] if results and err is None and "bodies" in results[-1] else None
    rec = {"ms": ms, "exit": p.returncode, "runs": [{"result": r.get("result"), "usage": r.get("usage")} for r in runs],
           "timings": data.get("timings"), "before": summary(before), "after": summary(after)}
    if err:
        rec["outcome"] = "refused" if err.get("command") == "plugin.run" else "error"
        rec["message"] = str(err.get("error"))[:400]
        rec["after"] = rec["before"]  # a failed step leaves nothing written: the design is the one before
    elif p.returncode != 0:
        rec["outcome"] = "error"
        rec["message"] = (p.stderr or p.stdout)[-400:]
    else:
        rec["outcome"] = "ok"
    if profile:
        rec["profile"] = p.stderr[-20000:]
    return rec


def summary(measure):
    if not measure or "bodies" not in measure:
        return None
    return {"bodies": measure.get("body_count"), "volume": round(measure["total"].get("volume_mm3", 0), 3),
            "open_bodies": [b["name"] for b in measure["bodies"] if not b.get("closed", True)]}


class Mcp:
    def __init__(self, extra):
        self.p = subprocess.Popen([CLI, "mcp", "--structured", *extra], stdin=subprocess.PIPE,
                                  stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        self.n = 0
        # The app opens each case in a tab of its own. Headless SolidCraft holds one design and
        # refuses `new_tab`; there, opening replaces the design, which isolates cases as well.
        self.tab = {} if "--headless" in extra else {"new_tab": True}
        self.rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                                "clientInfo": {"name": "e2e", "version": "0"}})
        self.send({"jsonrpc": "2.0", "method": "notifications/initialized", "params": {}})

    def send(self, msg):
        self.p.stdin.write(json.dumps(msg) + "\n"); self.p.stdin.flush()

    def rpc(self, method, params):
        self.n += 1
        self.send({"jsonrpc": "2.0", "id": self.n, "method": method, "params": params})
        while True:
            line = self.p.stdout.readline()
            if not line:
                raise SystemExit("MCP server closed")
            r = json.loads(line)
            if r.get("id") == self.n:
                return r

    def tool(self, name, args):
        r = self.rpc("tools/call", {"name": name, "arguments": args}).get("result", {})
        text = "".join(c.get("text", "") for c in r.get("content", []) if c.get("type") == "text")
        try:
            data = json.loads(text)
        except ValueError:
            data = r.get("structuredContent", text)
        return (not r.get("isError", False)), data, text


def mcp_case(case, base, mcp, plugin, approvals):
    approval = approvals[case["entry"]]
    if case.get("design"):
        ok, data, text = mcp.tool("open", {"path": os.path.abspath(os.path.join(base, case["design"])), **mcp.tab})
    else:
        ok, data, text = mcp.tool("new_design", mcp.tab)
    if not ok:
        return {"outcome": "error", "message": "open: " + text[:300]}  # e.g. at most 32 designs open
    for s in case.get("setup", []):
        ok, _, text = mcp.tool("call_command", {"id": s["command"], "params": s.get("params", {})})
        if not ok:
            return {"outcome": "error", "message": "setup: " + text[:300]}
    for pre in case.get("pre", []):
        ok, _, text = mcp_run(mcp, plugin, pre["entry"], approvals[pre["entry"]], pre["params"])
        if not ok:
            return {"outcome": "error", "message": "pre: " + text[:300]}
    for s in case.get("after_pre", []):
        ok, _, text = mcp.tool("call_command", {"id": s["command"], "params": s.get("params", {})})
        if not ok:
            return {"outcome": "error", "message": "after_pre: " + text[:300]}
    before = mcp_measure(mcp)
    rec = {"runs": [], "before": before}
    t = time.time()
    for _ in range(case.get("repeat", 1)):
        ok, data, text = mcp_run(mcp, plugin, case["entry"], approval, case["params"])
        if not ok:
            rec["outcome"] = "error" if text.startswith("unknown command") else "refused"
            rec["message"] = text[:400]
            break
        rec["runs"].append({"result": data.get("result") if isinstance(data, dict) else data,
                            "usage": data.get("usage") if isinstance(data, dict) else None})
    else:
        rec["outcome"] = "ok"
    rec["ms"] = round((time.time() - t) * 1000)
    rec["after"] = mcp_measure(mcp)
    mcp.tool("call_command", {"id": "document.close", "params": {"discard": True}})  # the app keeps at most 32 tabs
    return rec


PLUGIN_PATH = None  # --plugin-path: the installed package folder, for hosts without `<plugin>.<entry>`


def mcp_run(mcp, plugin, entry, approval, params):
    """Run one entry: `<plugin>.<entry>` where the host has it, else `plugin.run` on the installed folder."""
    if PLUGIN_PATH:
        return mcp.tool("call_command", {"id": "plugin.run", "params": {"path": PLUGIN_PATH, "entry": entry,
                                                                         "approval": approval, "params": params}})
    return mcp.tool("call_command", {"id": f"{plugin}.{entry}", "params": {"approval": approval, **params}})


def mcp_measure(mcp):
    ok, data, _ = mcp.tool("measure", {})
    if not ok or not isinstance(data, dict):
        return None
    return summary(data) or {"bodies": data.get("body_count"), "volume": None, "open_bodies": []}


def contains(have, want):
    """Whether `have` holds every key and value of `want`: objects key by key, lists item by item
    (same length), numbers within 1e-6."""
    if isinstance(want, dict):
        return isinstance(have, dict) and all(k in have and contains(have[k], v) for k, v in want.items())
    if isinstance(want, list):
        return isinstance(have, list) and len(have) == len(want) and all(contains(h, w) for h, w in zip(have, want))
    if isinstance(want, (int, float)) and not isinstance(want, bool) and isinstance(have, (int, float)):
        return abs(have - want) <= 1e-6
    return have == want


def verdict(case, rec):
    o, cls = rec.get("outcome"), case["class"]
    broken = bool(rec.get("after") and rec["after"].get("open_bodies"))
    if o in ("hang", "crash") or broken:
        return "FAIL"
    if cls == "must-work":
        want = case.get("bodies_added")
        if want is not None and o == "ok" and rec.get("before") and rec.get("after"):
            if rec["after"]["bodies"] - rec["before"]["bodies"] != want:
                rec["why"] = f"bodies added {rec['after']['bodies'] - rec['before']['bodies']}, expected {want}"
                return "FAIL"
        way = case.get("volume")
        if way and o == "ok" and rec.get("before") and rec.get("after") and None not in (rec["before"]["volume"], rec["after"]["volume"]):
            change = rec["after"]["volume"] - rec["before"]["volume"]
            if (way == "up" and change <= 1e-6) or (way == "down" and change >= -1e-6):
                rec["why"] = f"volume changed by {change:.3f} mm³, expected it to go {way}"
                return "FAIL"
        want_reply = case.get("reply")
        if want_reply and o == "ok" and not contains((rec.get("runs") or [{}])[-1].get("result"), want_reply):
            rec["why"] = f"the reply does not hold {json.dumps(want_reply, ensure_ascii=False)}"
            return "FAIL"
        return "pass" if o == "ok" else "FAIL"
    if cls == "must-refuse-clearly":
        unchanged = rec.get("before") == rec.get("after")
        return "pass" if o == "refused" and rec.get("message") and unchanged else "FAIL"
    return "pass"  # out-of-scope: anything that leaves a sound design


def main():
    argv = sys.argv[1:]
    extra = argv[argv.index("--") + 1:] if "--" in argv else []
    argv = argv[:argv.index("--")] if "--" in argv else argv
    driver, pkg, cases_path = argv[0], os.path.abspath(argv[1]), os.path.abspath(argv[2])
    only = argv[argv.index("--only") + 1].split(",") if "--only" in argv else None
    out = argv[argv.index("--out") + 1] if "--out" in argv else None
    global PLUGIN_PATH
    PLUGIN_PATH = argv[argv.index("--plugin-path") + 1] if "--plugin-path" in argv else None
    spec, base = load(cases_path), os.path.dirname(cases_path)
    cases = [c for c in spec["cases"] if not only or c["id"] in only]
    report = []
    if driver == "cli":
        approval, folder = cli_install(pkg + ".zip" if os.path.isdir(pkg) else pkg)
        run = lambda c: cli_case(c, base, approval, folder, "--profile" in argv)
    else:
        mcp = Mcp(extra)
        for _ in range(40):  # start from one tab: close what earlier runs left open
            if not mcp.tool("call_command", {"id": "document.close", "params": {"discard": True}})[0]:
                break
        ok, data, text = mcp.tool("call_command", {"id": "plugin.tools", "params": {}})
        names = {t["entry"] for t in data["tools"] if t["plugin"] == spec["plugin"]}
        approvals = {}
        for e in names:
            _, d, _ = mcp.tool("call_command", {"id": "plugin.tools", "params": {"name": f"{spec['plugin']}.{e}"}})
            approvals[e] = d["tools"][0]["approval"]
        run = lambda c: mcp_case(c, base, mcp, spec["plugin"], approvals)
    for c in cases:
        rec = run(c)
        rec.update(id=c["id"], entry=c["entry"], cls=c["class"], verdict=verdict(c, rec))
        report.append(rec)
        u = (rec.get("runs") or [{}])[-1].get("usage") or {}
        print(f"{rec['verdict']:5} {c['id']:44} {c['class']:20} {rec.get('outcome'):8} {rec.get('ms', 0):>6} ms "
              f"fuel {u.get('fuel_consumed', '-'):>11} calls {u.get('host_calls', '-'):>4}  "
              f"{(rec.get('why') or rec.get('message') or '')[:90]}", flush=True)
    if out:
        json.dump(report, open(out, "w"), indent=1)
    fails = [r["id"] for r in report if r["verdict"] == "FAIL"]
    print(f"\n{len(report) - len(fails)} passed, {len(fails)} failed" + (f": {', '.join(fails)}" if fails else ""))
    sys.exit(1 if fails else 0)


if __name__ == "__main__":
    main()
