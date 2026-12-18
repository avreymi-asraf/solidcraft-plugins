#!/usr/bin/env python3
"""Runs the repo's e2e harness (tools/e2e/e2e.py) by MCP against `solidcraft-cli mcp --headless`.

    HOME=/tmp/mcphome solidcraft-cli exec plugin.install '{"path": "dist/lettering.zip", "replace": true}'
    HOME=/tmp/mcphome SCCLI=solidcraft-cli python3 e2e/e2e-headless.py dist/lettering e2e/cases.json \
      --plugin-path /tmp/mcphome/.local/share/solidcraft/plugins/lettering --out mcp.json \
      -- --headless --allow-path "$PWD" --allow-path /tmp

The harness opens each case's design in a new tab, which only the desktop app has: headless
SolidCraft holds one design and refuses `new_tab`. Here opening replaces the design that is
open, which isolates the cases just the same (each case closes its design at the end).
`--plugin-path` runs each entry with `plugin.run`: headless 0.67's `call_command
lettering.add` wants the fields nested in `params`, and refuses the harness's flat ones
("Lettering: is required"). The MCP tools themselves (`lettering.add` called as a tool, with
no `edge`) are what `standard-tools.py` calls.
"""
import os, runpy, sys

e2e = runpy.run_path(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "tools", "e2e", "e2e.py"), run_name="e2e")
tool = e2e["Mcp"].tool


def one_design(self, name, args):
    if name in ("open", "new_design"):
        args = {k: v for k, v in args.items() if k != "new_tab"}
    return tool(self, name, args)


e2e["Mcp"].tool = one_design
sys.argv = [sys.argv[0], "mcp", *sys.argv[1:]]
e2e["main"]()
