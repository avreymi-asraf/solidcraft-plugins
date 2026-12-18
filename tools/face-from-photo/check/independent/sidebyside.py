#!/usr/bin/env python3
"""Each photo next to the head the plugin built from its face code, front and three-quarter.

    python sidebyside.py RENDER_DIR [--per 8] [--prefix side-by-side]

One row per photo (photo | front | three-quarter), two rows across, PER photos to a sheet, in
sheets/PREFIX-1.jpg, -2.jpg ...; a person's photos stay together. The caption gives the photo,
the face code and the guessed skin, hair, hair colour and eye colour (results/tool-answers.json).
"""
import argparse
import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw

sys.path.insert(0, str(Path(__file__).resolve().parent))
from blind import HERE, font, head_tile, photo_tile  # noqa: E402

H = 300


def row(render_dir, stem, answer):
    p = photo_tile(stem, H)
    h = head_tile(render_dir, stem, H)
    t = Image.new("RGB", (p.width + h.width + 10, H + 46), "white")
    t.paste(p, (0, 46))
    t.paste(h, (p.width + 10, 46))
    d = ImageDraw.Draw(t)
    f = answer["fields"]
    d.text((4, 2), f"{stem}  {answer['face_code']}", fill="black", font=font(17))
    d.text((4, 23), f"skin {f.get('skin')}, hair {f.get('hair')}, {f.get('hair_color', '-')}, eyes {f.get('eye_color')}", fill="#333", font=font(15))
    return t


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("render_dir")
    ap.add_argument("--per", type=int, default=8)
    ap.add_argument("--prefix", default="side-by-side")
    a = ap.parse_args()
    answers = json.loads((HERE / "results" / "tool-answers.json").read_text())
    src = json.loads((HERE / "photos" / "SOURCES.json").read_text())["photos"]
    stems = [p["file"][:-4] for p in src if (Path(a.render_dir) / (p["file"][:-4] + "-front.png")).exists()]
    rows = [row(a.render_dir, s, answers[s + ".jpg"]) for s in stems]
    w = max(r.width for r in rows)
    for n, i in enumerate(range(0, len(rows), a.per)):
        chunk = rows[i:i + a.per]
        lines = (len(chunk) + 1) // 2
        sheet = Image.new("RGB", (2 * w + 30, lines * (H + 60)), "white")
        for j, r in enumerate(chunk):
            sheet.paste(r, ((j % 2) * (w + 30), (j // 2) * (H + 60)))
        out = HERE / "sheets" / f"{a.prefix}-{n + 1}.jpg"
        sheet.save(out, quality=82)
        print(out.name, ", ".join(stems[i:i + a.per]))


if __name__ == "__main__":
    main()
