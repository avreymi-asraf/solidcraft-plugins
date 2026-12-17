#!/usr/bin/env python3
"""Check plugin icon SVGs against SolidCraft's icon rules, before `solidcraft-cli plugin check` does.

usage: python3 check_icons.py [--palette PATH] [--strict] FILE_OR_DIR...

Two kinds of finding:

  error   the host refuses the image (the plugin then shows the generic plugin icon or no icon).
          These mirror `crates/icon-svg/src/lib.rs` and `crates/craft-plugin/src/images.rs`
          in tangency-labs/solidcraft at 641e72b7.
  style   the host draws it, but it will not look like the app's own icons
          (`crates/look/icons/STYLE_GUIDE.md` and `lint_icons.py` at the same commit).

Exit status 1 when any file has an error (or, with --strict, a style finding). Standard library only.
"""
import argparse
import re
import sys
import tomllib
from pathlib import Path

# Role -> stable source hex, from crates/color/inputs/palette.toml at 641e72b7. Order matters:
# `ink` and `line` share #34465b and the host takes the first, so that hex always means `ink`.
ROLES = {
    "ink": "#34465b", "line": "#34465b", "passive-1": "#e2e8ef", "passive-2": "#b8c3cf",
    "passive-3": "#8e9faf", "gap": "#ffffff", "guide": "#6f879c", "active-1": "#b9ddf8",
    "active-2": "#328bd3", "active-3": "#236ead", "component-orange-1": "#f1d2af",
    "component-orange-2": "#c06f00", "component-orange-3": "#a45000", "component-yellow-1": "#e5d99b",
    "component-yellow-2": "#a28200", "component-yellow-3": "#826700",
}
STROKES = {"geometry": 2.55, "action": 4.25, "navigation": 5.6, "parameters": 4.2}
ELEMENTS = {"svg", "title", "defs", "mask", "clipPath", "g", "path", "circle"}
MAX_BYTES = 64 * 1024
PATH_NAME = re.compile(r"[A-Za-z0-9._-]+")


def load_palette(path):
    pal = tomllib.loads(Path(path).read_text(encoding="utf-8"))
    roles = {name: (r.get("source") or r["light"]).lower() for name, r in pal["roles"].items()}
    return roles, pal.get("strokes", STROKES)


def tags(src):
    """The same tokenizer the host uses: comments, <?...?> and <!...> are skipped."""
    out, rest = [], src
    while (i := rest.find("<")) >= 0:
        after = rest[i + 1:]
        if after.startswith("!--"):
            end = after.find("-->", 3)
            if end < 0:
                raise ValueError("unterminated comment")
            rest = after[end + 3:]
            continue
        j = after.find(">")
        if j < 0:
            raise ValueError("unterminated tag")
        body, rest = after[:j], after[j + 1:]
        if body.startswith(("?", "!")):
            continue
        close = body.startswith("/")
        body = body[1:] if close else body
        selfclose = body.endswith("/")
        body = (body[:-1] if selfclose else body).strip()
        name, _, a = body.partition(" ") if " " in body else (body, "", "")
        name = re.split(r"\s", body, maxsplit=1)[0]
        a = body[len(name):]
        attrs = {}
        while "=" in a:
            key, _, v = a.partition("=")
            v = v.lstrip()
            if not v or v[0] not in "\"'":
                raise ValueError(f"unquoted attribute {key.strip()}")
            end = v.find(v[0], 1)
            if end < 0:
                raise ValueError("unterminated attribute")
            attrs[key.strip()] = v[1:end]
            a = v[end + 1:]
        out.append((name, attrs, close, selfclose))
    return out


def check(path, roles, strokes):
    errors, style = [], []
    raw = path.read_bytes()
    if len(raw) > MAX_BYTES:
        return [f"larger than {MAX_BYTES // 1024} KiB"], style
    try:
        src = raw.decode("utf-8")
    except UnicodeDecodeError:
        return ["not UTF-8 text"], style
    start = src.find("<svg")
    head = src[start:].split(">", 1)[0] if start >= 0 else ""
    if 'viewBox="0 0 64 64"' not in head and "viewBox='0 0 64 64'" not in head:
        errors.append('the <svg> tag needs viewBox="0 0 64 64"')
    if not PATH_NAME.fullmatch(path.name) or len(path.name) > 128:
        errors.append("file name may use only letters, digits, '.', '_' and '-'")
    hexes = {}
    for name, hexv in roles.items():
        hexes.setdefault(hexv, name)  # first role wins, as in the host
    try:
        items = tags(src)
    except ValueError as e:
        return errors + [str(e)], style
    stack, ids, weights = [], set(), set()
    for name, attrs, close, selfclose in items:
        if name not in ELEMENTS:
            errors.append(f"element <{name}> is not supported")
            continue
        if name == "svg":
            if not close and ("width" in attrs or "height" in attrs):
                style.append("width/height on <svg>: the app's masters have only the viewBox")
            continue
        if name in ("defs", "mask", "clipPath", "g"):
            if close:
                if not stack or stack[-1] != name:
                    errors.append(f"mismatched closing tag </{name}>")
                else:
                    stack.pop()
                continue
            if name in ("mask", "clipPath"):
                if "id" not in attrs:
                    errors.append(f"<{name}> without id")
                ids.add(attrs.get("id"))
            if name == "g":
                for k in ("fill", "stroke", "stroke-width", "stroke-linecap", "stroke-linejoin"):
                    if k in attrs:
                        style.append(f"<g {k}=...> is not inherited by the host: put paint on each path/circle")
            if not selfclose:
                stack.append(name)
        for k in ("transform", "style", "class"):
            if k in attrs:
                errors.append(f"{k}= on <{name}> is ignored by the host (draws wrong): bake it into the coordinates")
        if name not in ("path", "circle"):
            continue
        in_mask = "mask" in stack
        in_clip = "clipPath" in stack
        if name == "path":
            d = attrs.get("d")
            if d is None:
                errors.append("path without d")
            else:
                bad = set(re.findall(r"[A-Za-z]", re.sub(r"[eE][-+]?\d", "", d))) - set("MLCQAZ")
                if bad:
                    errors.append(f"path command(s) {''.join(sorted(bad))} not supported: use absolute M L C Q A Z only")
        else:
            for k in ("cx", "cy", "r"):
                if k not in attrs:
                    errors.append(f"circle without {k}")
        for k in ("fill", "stroke"):
            v = attrs.get(k)
            if v is None or v in ("none", "currentColor") or (in_mask and v in ("white", "black")):
                continue
            role = hexes.get(v.lower())
            if role is None:
                errors.append(f'{k}="{v}" is not an icon palette colour')
        if "fill" not in attrs and "stroke" not in attrs and not (in_mask or in_clip):
            style.append(f"<{name}> without fill or stroke draws nothing (the host's default fill is none)")
        if attrs.get("stroke") not in (None, "none") and not in_mask:
            if attrs.get("stroke-linecap") != "round" or attrs.get("stroke-linejoin") != "round":
                style.append("strokes need round caps and joins")
            w = attrs.get("stroke-width")
            if w is None:
                style.append("stroke without stroke-width (the host uses 1, thinner than any app icon)")
            else:
                weights.add(float(w))
    if stack:
        errors.append("unbalanced tags")
    thin = [w for w in sorted(weights) if w < 2.0]
    if thin:
        known = ", ".join(f"{v:g}" for v in sorted(strokes.values()))
        style.append(f"stroke-width {thin[0]:g} is a hairline at 16-24 px: the app draws {known} (guides 2.0-2.55)")
    return list(dict.fromkeys(errors)), sorted(set(style))


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("paths", nargs="+", type=Path)
    ap.add_argument("--palette", help="a palette.toml to read the roles from, instead of the built-in copy")
    ap.add_argument("--strict", action="store_true", help="fail on style findings too")
    ap.add_argument("--quiet", action="store_true", help="print only files with findings and the summary")
    args = ap.parse_args(argv)
    roles, strokes = load_palette(args.palette) if args.palette else (ROLES, STROKES)
    files = [f for p in args.paths for f in (sorted(p.rglob("*.svg")) if p.is_dir() else [p])]
    n_err = n_style = 0
    for f in files:
        errors, style = check(f, roles, strokes)
        n_err += bool(errors)
        n_style += bool(style)
        if errors or style or not args.quiet:
            print(f"{f}: {'refused' if errors else 'ok'}")
        for m in errors:
            print(f"  error: {m}")
        for m in style:
            print(f"  style: {m}")
    print(f"{len(files)} files, {n_err} refused, {n_style} with style findings")
    return 1 if n_err or (args.strict and n_style) else 0


if __name__ == "__main__":
    sys.exit(main())
