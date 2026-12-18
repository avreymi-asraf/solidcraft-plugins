#!/usr/bin/env python3
"""What a lettering leaves, changed with SolidCraft's own tools: the checks `e2e.py` can't make,
because they measure a design after a step that isn't the plugin's (a parameter change, a move
in the sketch, an undo) or read the sketch and the Parameters table themselves.

    SCCLI=solidcraft-cli python3 e2e/standard-tools.py <dist/lettering.zip> [--plugins-dir DIR]

Runs `solidcraft-cli mcp --headless` with its own plugins folder, installs the zip there, and
calls the entries as MCP tools (`lettering.add`, `lettering.edit`), the way an agent does. Where
the words are is read from the part's volume and centre of mass: the letters' own centre is
(V·c − V₀·c₀) / (V − V₀) for a part of volume V₀ and centre c₀ before them.
"""
import json, os, subprocess, sys, tempfile

CLI = os.environ.get("SCCLI", "solidcraft-cli")
HERE = os.path.dirname(os.path.abspath(__file__))
TOP = [{"type": "face", "body": "Body1", "point": [50, 30, 10]}]
BOX = (60000.0, [50.0, 30.0, 5.0])  # the 100 x 60 x 10 mm block: volume, centre
results = []


class Mcp:
    def __init__(self, plugins, allow):
        args = [CLI, "--plugins-dir", plugins, "--keep-plugin-approvals", "mcp", "--headless", "--structured"]
        for a in allow:
            args += ["--allow-path", a]
        self.p = subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        self.n = 0
        self.rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "standard-tools", "version": "0"}})
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized", "params": {}}) + "\n")
        self.p.stdin.flush()

    def rpc(self, method, params):
        self.n += 1
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": method, "params": params}) + "\n")
        self.p.stdin.flush()
        while True:
            r = json.loads(self.p.stdout.readline())
            if r.get("id") == self.n:
                return r.get("result", r)

    def tool(self, name, args):
        r = self.rpc("tools/call", {"name": name, "arguments": args})
        sc = r.get("structuredContent")
        text = "".join(c.get("text", "") for c in r.get("content", []) if c.get("type") == "text")
        return (not r.get("isError")), (sc if sc is not None else text)

    def cmd(self, cid, params=None):
        ok, data = self.tool("call_command", {"id": cid, "params": params or {}})
        if not ok:
            raise RuntimeError(f"{cid}: {data}")
        return data["result"] if isinstance(data, dict) and "result" in data else data

    def entry(self, entry, params):
        ok, data = self.tool(f"lettering.{entry}", params)
        if ok and isinstance(data, dict):
            data = data.get("result", data)
            data = data.get("result", data)
        return ok, data

    def fresh(self, design=None, setup=()):
        """A design of its own: headless SolidCraft holds one design, which this replaces."""
        self.tool("call_command", {"id": "document.close", "params": {"discard": True}})
        ok, data = self.tool("open", {"path": os.path.join(HERE, design)}) if design else self.tool("new_design", {})
        if not ok:
            raise RuntimeError(f"open {design}: {data}")
        for c, p in setup:
            self.cmd(c, p)

    def letters(self, base=BOX):
        """The volume and centre of what was added to (or cut from) the part, and its body count."""
        _, d = self.tool("inspect_design", {})
        bodies = d["result"]["bodies"]
        v = sum(b["volume_mm3"] for b in bodies)
        c = [sum(b["volume_mm3"] * b["center_of_mass"][i] for b in bodies) / v for i in range(3)]
        dv = v - base[0]
        return round(dv, 3), [round((v * c[i] - base[0] * base[1][i]) / dv, 3) for i in range(3)], len(bodies)

    def params(self):
        return {p["name"]: p for p in self.cmd("parameters.list")["parameters"] if p["source"] == "user"}

    def sketches(self):
        return {s["name"]: s for s in self.cmd("document.inspect", {"sketch_counts": True})["sketches"]}


def check(name, ok, seen):
    results.append((name, bool(ok)))
    print(f"{'pass' if ok else 'FAIL'}  {name}: {seen}", flush=True)


def near(a, b, tol=0.002):
    return all(abs(x - y) <= tol for x, y in zip(a, b))


def main():
    zip_path = os.path.abspath(sys.argv[1])
    plugins = sys.argv[sys.argv.index("--plugins-dir") + 1] if "--plugins-dir" in sys.argv else tempfile.mkdtemp(prefix="lettering-plugins-")
    m = Mcp(plugins, [os.path.dirname(zip_path), HERE, tempfile.gettempdir()])
    dry = m.cmd("plugin.install", {"path": zip_path, "dry_run": True})
    m.cmd("plugin.install", {"path": zip_path, "approval": dry["approval"], "archive": dry["archive"], "replace": True})

    # 1. What an add leaves: a tidy sketch with no guide line, parameters with comments.
    m.fresh(setup=[("solid.box", {"length": 100, "width": 60, "height": 10})])
    ok, r = m.entry("add", {"text": "Hello", "place": TOP})
    check("add over MCP with no `edge`", ok, r if not ok else r["message"])
    s = m.sketches()["Lettering 1 sketch"]
    check("the sketch is fully defined (dof 0) and holds only the words", s["dof"] == 0 and s["status"] == "solved", {k: s[k] for k in ("dof", "curves", "constraints", "status")})
    p = m.params()
    comments = {n: p[n]["comment"] for n in ("Lettering1_x", "Lettering1_y", "Lettering1_direction") if n in p}
    check("place parameters with comments", len(comments) == 3 and all(comments.values()), comments)
    v0, c0, n0 = m.letters()

    # 2. Move by a parameter, no plugin involved.
    m.cmd("parameters.change", {"name": "Lettering1_x", "expression": "55 mm"})
    v1, c1, n1 = m.letters()
    check("Lettering1_x + 5 moves the words 5 mm in X, nothing else", near([c1[0] - c0[0], c1[1] - c0[1]], [5, 0]) and abs(v1 - v0) < 1e-3 and n1 == 1, (c0, c1, n1))
    m.cmd("parameters.change", {"name": "Lettering1_y", "expression": "25 mm"})
    v2, c2, n2 = m.letters()
    check("Lettering1_y - 5 moves them 5 mm in -Y", near([c2[0] - c1[0], c2[1] - c1[1]], [0, -5]) and n2 == 1, c2)

    # 3. Turn by a parameter, then Edit only the size: place and turn kept.
    m.cmd("parameters.change", {"name": "Lettering1_direction", "expression": "90 deg"})
    ok, r = m.entry("edit", {"lettering": "Lettering 1", "size": 8})
    check("Edit of the size keeps a move and a turn made in Parameters", ok and r["at"] == {"x": 55.0, "y": 25.0, "direction": 90.0}, r.get("at") if ok else r)
    v3, c3, n3 = m.letters()
    check("... and the words are still there", near(c3[:2], [55, 25], 1.0) and n3 == 1, c3)

    # 4. A stray drag in the sketch: the points are fixed by the parameters.
    m.cmd("sketch.edit", {"sketch": "Lettering 1 sketch"})
    before = m.cmd("sketch.inspect")["links"][0]["source"]
    drag = m.tool("call_command", {"id": "sketch.drag", "params": {"entity": "p1", "to": [0, 0]}})
    after = m.cmd("sketch.inspect")["links"][0]["source"]
    m.cmd("sketch.finish")
    check("dragging a point of the words doesn't move them", before["at"] == after["at"] and after["exprs"].get("x"), {"drag": str(drag[1])[:120], "at": after["at"], "exprs": after["exprs"]})

    # 5. Move with SolidCraft's Move in the sketch, then Edit: kept, parameters follow, warned.
    m.cmd("sketch.edit", {"sketch": "Lettering 1 sketch"})
    m.cmd("sketch.move", {"entities": ["l1"], "translate": [-10, 4]})
    m.cmd("sketch.finish")
    _, c5, _ = m.letters()
    ok, r = m.entry("edit", {"lettering": "Lettering 1", "letter_spacing": 0.5})
    _, c6, _ = m.letters()
    p = m.params()
    check("Edit keeps a move made with Move in the sketch, and says so",
          ok and r["at"]["x"] == 45 and r["at"]["y"] == 29 and r["warnings"] and near(c5[:2], c6[:2], 0.5) and p["Lettering1_x"]["value"] == 45,
          {"at": r.get("at"), "warnings": r.get("warnings"), "before": c5, "after": c6})

    # 6. One undo takes the whole run back.
    m.fresh(setup=[("solid.box", {"length": 100, "width": 60, "height": 10})])
    m.entry("add", {"text": "Undo me", "place": TOP})
    m.cmd("edit.undo")
    d = m.cmd("document.inspect", {"timeline": "summary"})
    left = [f["name"] for f in d["timeline"]] + [x["name"] for x in d.get("timeline_folders", [])] + list(m.params())
    check("one undo removes the whole run: features, folder, parameters", left == ["Box1"], left)

    # 7. A second run has names of its own; moving one leaves the other.
    m.entry("add", {"text": "One", "size": 5, "place": [{"type": "face", "body": "Body1", "point": [30, 20, 10]}]})
    ok, r = m.entry("add", {"text": "Two", "size": 5, "place": [{"type": "face", "body": "Body1", "point": [70, 40, 10]}]})
    check("a second run is Lettering 2 with its own parameters", ok and r["parameters"]["x"] == "Lettering2_x" and r["folder"] == "Lettering 2", r.get("parameters") if ok else r)

    # 8. Arc and circle: their place parameters move them, the sketch stays fully defined.
    for line, extra in (("arc", {"radius": 30}), ("circle", {"radius": 15, "show_line": True})):
        m.fresh(setup=[("solid.box", {"length": 100, "width": 60, "height": 10})])
        ok, r = m.entry("add", {"text": "ROUND WORDS", "line": line, "size": 4, "place": TOP, **extra})
        _, a, _ = m.letters()
        m.cmd("parameters.change", {"name": "Lettering1_x", "expression": "45 mm"})
        _, b, n = m.letters()
        s = m.sketches()["Lettering 1 sketch"]
        check(f"{line}: Lettering1_x - 5 moves it 5 mm, sketch fully defined", ok and near([b[0] - a[0], b[1] - a[1]], [-5, 0]) and n == 1 and s["dof"] == 0, (a, b, s["dof"]))

    # 9. Along a straight edge: a move away from the edge is kept by Edit as the Gap.
    m.fresh(setup=[("solid.box", {"length": 100, "width": 60, "height": 10})])
    m.entry("add", {"text": "Along the edge", "line": "edge", "edge": [{"type": "edge", "body": "Body1", "point": [50, 0, 10]}], "place": [{"type": "face", "body": "Body1", "point": [50, 10, 10]}]})
    m.cmd("parameters.change", {"name": "Lettering1_y", "expression": "4 mm"})
    ok, r = m.entry("edit", {"lettering": "Lettering 1", "size": 5})
    check("edge: a move away from the edge becomes the Gap", ok and r["settings"]["gap"] == 4 and r["at"]["y"] == 4, r.get("settings", {}).get("gap") if ok else r)

    # 10. A round face: the place is measured round it.
    base = (3.141592653589793 * 400 * 60, [0.0, 0.0, 30.0])
    m.fresh(setup=[("solid.cylinder", {"radius": 20, "height": 60})])
    m.entry("add", {"text": "Round", "size": 7, "place": [{"type": "face", "body": "Body1", "point": [0, -20, 30]}]})
    _, a, _ = m.letters(base)
    m.cmd("parameters.change", {"name": "Lettering1_up", "expression": "10 mm"})
    _, b, n = m.letters(base)
    check("cylinder: Lettering1_up + 10 moves the words 10 mm up it", near([b[2] - a[2]], [10]) and n == 1, (a, b))

    # 11. Moved off the face in Parameters: what SolidCraft does, and Edit's refusal.
    m.fresh(setup=[("solid.box", {"length": 100, "width": 60, "height": 10})])
    m.entry("add", {"text": "Hello", "place": TOP})
    m.cmd("parameters.change", {"name": "Lettering1_x", "expression": "98 mm"})
    _, d = m.tool("inspect_design", {})
    b = d["result"]["bodies"]
    ok, r = m.entry("edit", {"lettering": "Lettering 1", "size": 6})
    check("off the face after a move in Parameters: Edit refuses, naming the parameters", not ok and "Lettering1_x 98 mm" in str(r),
          {"bodies": [(x["name"], x["bbox"]["max"]) for x in b], "edit": str(r)[:300]})

    # 12. Along an edge with no edge: the plugin's own words.
    m.fresh(setup=[("solid.box", {"length": 100, "width": 60, "height": 10})])
    ok, r = m.entry("add", {"text": "Hi", "line": "edge", "place": TOP})
    check("Along an edge with no edge is refused in plain words", not ok and "Along an edge needs the edge" in str(r), str(r)[:200])

    # 13. A lettering made by 0.1.1 whose guide line was moved in its sketch.
    m.fresh(design="designs/old-straight-moved.sc")
    _, a, _ = m.letters()
    ok, r = m.entry("edit", {"lettering": "Lettering 1", "size": 6})
    _, b, _ = m.letters()
    check("0.1.1 lettering moved in its sketch: Edit keeps the move and adds the parameters",
          ok and near(a, b, 0.01) and r["at"] == {"x": 30.0, "y": 40.0, "direction": 0.0} and "Lettering1_x" in m.params(), {"before": a, "after": b, "notes": r.get("notes")})
    m.p.kill()

    fails = [n for n, ok in results if not ok]
    print(f"\n{len(results) - len(fails)} of {len(results)} checks passed" + (f"; failed: {', '.join(fails)}" if fails else ""))
    sys.exit(1 if fails else 0)


if __name__ == "__main__":
    main()
