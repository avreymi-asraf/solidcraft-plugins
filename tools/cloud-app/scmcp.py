#!/usr/bin/env python3
"""Minimal stdio MCP client for solidcraft-cli.

Usage: scmcp.py '<json list of [tool, args]>' [-- extra solidcraft-cli mcp args]
Each call's text result is printed. Env SCCLI = path to solidcraft-cli.
"""
import json, os, subprocess, sys

def main():
    calls = json.loads(sys.argv[1])
    extra = sys.argv[3:] if len(sys.argv) > 2 and sys.argv[2] == "--" else []
    cli = os.environ.get("SCCLI", "solidcraft-cli")
    p = subprocess.Popen([cli, "mcp", "--structured", *extra], stdin=subprocess.PIPE,
                         stdout=subprocess.PIPE, text=True)
    n = 0
    def rpc(method, params, notify=False):
        nonlocal n
        msg = {"jsonrpc": "2.0", "method": method, "params": params}
        if not notify:
            n += 1; msg["id"] = n
        p.stdin.write(json.dumps(msg) + "\n"); p.stdin.flush()
        if notify:
            return None
        while True:
            line = p.stdout.readline()
            if not line:
                raise SystemExit("server closed")
            r = json.loads(line)
            if r.get("id") == n:
                return r
    rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                       "clientInfo": {"name": "scmcp", "version": "0"}})
    rpc("notifications/initialized", {}, notify=True)
    for tool, args in calls:
        r = rpc("tools/call", {"name": tool, "arguments": args})
        res = r.get("result") or r
        for c in res.get("content", []) if isinstance(res, dict) else []:
            if c.get("type") == "text":
                print(c["text"])
            else:
                print(f"[{c.get('type')} content]")
        if "error" in r:
            print(json.dumps(r["error"]))
        print("----")
    p.stdin.close(); p.wait(timeout=30)

if __name__ == "__main__":
    main()
