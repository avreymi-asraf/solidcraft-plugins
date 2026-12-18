#!/usr/bin/env python3
"""Makes the designs in e2e/designs/ that the e2e cases start from, with solidcraft-cli.

    HOME=/tmp/some-home SCCLI=solidcraft-cli python3 e2e/make-designs.py <lettering-0.2.zip> <lettering-0.1.1.zip>

- lettered-0.2.sc: the test block with one lettering made by 0.2 ("Move me", centred on X 50,
  Y 30 of the top face), for cases that change it with SolidCraft's own tools before Edit.
- old-straight-moved.sc, old-arc-moved.sc: a lettering made by 0.1.1 whose guide line (arc) was
  then moved in its sketch with sketch.move, as a person dragging it would: by (-20, 10) mm and
  (15, -5) mm. 0.1.1 had no place parameters; its Edit put the words back where they were first
  clicked.

Each version is installed into its own folder under $HOME, so run it with a HOME of its own.
"""
import json, os, subprocess, sys, tempfile

CLI = os.environ.get("SCCLI", "solidcraft-cli")
HERE = os.path.dirname(os.path.abspath(__file__))
BLOCK = os.path.join(HERE, "..", "tests", "block.json")
OUT = os.path.join(HERE, "designs")
TOP = [{"type": "face", "body": "Body1", "point": [50, 30, 10]}]


def install(zip_path, home):
    env = dict(os.environ, HOME=home)
    dry = json.loads(subprocess.run([CLI, "exec", "plugin.install", json.dumps({"path": zip_path, "dry_run": True})],
                                    capture_output=True, text=True, check=True, env=env).stdout)
    subprocess.run([CLI, "exec", "plugin.install", json.dumps({"path": zip_path, "replace": True})],
                   capture_output=True, text=True, check=True, env=env)
    return dry["approval"], dry["folder"], env


def make(name, plugin, steps):
    approval, folder, env = plugin
    script = [{"command": "plugin.run", "params": {"path": folder, "entry": s["entry"], "approval": approval, "params": s["params"]}}
              if "entry" in s else s for s in steps]
    with tempfile.TemporaryDirectory() as tmp:
        path = os.path.join(tmp, "s.json")
        json.dump(script, open(path, "w"))
        out = os.path.join(OUT, name)
        subprocess.run([CLI, "run", path, "--in", BLOCK, "--save", out, "--quiet"], check=True, env=env)
        print("made", out)


def moved(guide, by):
    return [{"command": "sketch.edit", "params": {"sketch": "Lettering 1 sketch"}},
            {"command": "sketch.move", "params": {"entities": [guide], "translate": by}},
            {"command": "sketch.finish", "params": {}}]


def main():
    new_zip, old_zip = map(os.path.abspath, sys.argv[1:3])
    os.makedirs(OUT, exist_ok=True)
    home = os.environ.get("HOME", "/tmp")
    new = install(new_zip, os.path.join(home, "v0.2"))
    old = install(old_zip, os.path.join(home, "v0.1.1"))
    make("lettered-0.2.sc", new, [{"entry": "add", "params": {"text": "Move me", "place": TOP}}])
    make("old-straight-moved.sc", old, [{"entry": "add", "params": {"text": "Old words", "place": TOP, "edge": []}}] + moved("l1", [-20, 10]))
    make("old-arc-moved.sc", old, [{"entry": "add", "params": {"text": "OLD ARC", "line": "arc", "radius": 30, "place": TOP, "edge": []}}]
         + moved("a1", [15, -5]))


if __name__ == "__main__":
    main()
