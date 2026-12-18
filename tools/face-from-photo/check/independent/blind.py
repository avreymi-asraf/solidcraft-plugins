#!/usr/bin/env python3
"""Blind matching of heads to photos.

    python blind.py make COND RENDER_DIR STEM...   # shuffled sheets + a sealed key, before anyone looks
    python blind.py score COND                     # after answers/blind-COND.json is written

make: the photos (photos/STEM.jpg) in one random order, numbered 1..N, and the heads
(RENDER_DIR/STEM-front.png and -tq.png) in another, lettered A.., on two sheets in sheets/; the key
goes to results/blind-COND-key.json (with the random seed), not to be opened before scoring.
The judge writes answers/blind-COND.json: {"1": "C", "2": "F", ...} (photo number -> head letter),
one letter per photo; a letter may be used more than once (the judge need not force a one-to-one
assignment) and "?" means no guess.
score: correct matches against the key, with what chance would give.
"""
import json
import os
import random
import string
import sys
from math import comb
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
LETTERS = string.ascii_uppercase


def font(size):
    for f in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", "/usr/share/fonts/dejavu/DejaVuSans-Bold.ttf"):
        if os.path.exists(f):
            return ImageFont.truetype(f, size)
    return ImageFont.load_default()


def head_tile(render_dir, stem, h=260):
    ims = []
    for view in ("front", "tq"):
        im = Image.open(Path(render_dir) / f"{stem}-{view}.png").convert("RGB")
        w = im.width
        im = im.crop((int(0.2 * w), int(0.04 * w), int(0.8 * w), int(0.84 * w)))  # the head, not the empty sides
        ims.append(im.resize((round(im.width * h / im.height), h)))
    tile = Image.new("RGB", (ims[0].width + ims[1].width + 4, h), "white")
    tile.paste(ims[0], (0, 0))
    tile.paste(ims[1], (ims[0].width + 4, 0))
    return tile


def photo_tile(stem, h=260):
    im = Image.open(HERE / "photos" / f"{stem}.jpg").convert("RGB")
    return im.resize((round(im.width * h / im.height), h))


def sheet(tiles, labels, cols, out):
    w = max(t.width for t in tiles)
    h = max(t.height for t in tiles)
    rows = (len(tiles) + cols - 1) // cols
    s = Image.new("RGB", (cols * (w + 10), rows * (h + 40)), "white")
    d = ImageDraw.Draw(s)
    f = font(28)
    for i, (t, lab) in enumerate(zip(tiles, labels)):
        x, y = (i % cols) * (w + 10), (i // cols) * (h + 40)
        s.paste(t, (x + (w - t.width) // 2, y + 36))
        d.text((x + 6, y + 2), lab, fill="black", font=f)
    s.save(out, quality=85)


def make(cond, render_dir, stems):
    seed = int.from_bytes(os.urandom(4), "little")
    rng = random.Random(seed)
    photos = stems[:]
    rng.shuffle(photos)
    heads = stems[:]
    rng.shuffle(heads)
    cols = 7 if len(stems) > 12 else 4
    (HERE / "sheets").mkdir(exist_ok=True)
    sheet([photo_tile(s) for s in photos], [str(i + 1) for i in range(len(photos))], cols, HERE / "sheets" / f"blind-{cond}-photos.jpg")
    sheet([head_tile(render_dir, s) for s in heads], [LETTERS[i] for i in range(len(heads))], cols, HERE / "sheets" / f"blind-{cond}-heads.jpg")
    key = {"seed": seed, "photo_numbers": {str(i + 1): s for i, s in enumerate(photos)}, "head_letters": {LETTERS[i]: s for i, s in enumerate(heads)}}
    (HERE / "results").mkdir(exist_ok=True)
    (HERE / "results" / f"blind-{cond}-key.json").write_text(json.dumps(key, indent=1))
    print(f"sheets/blind-{cond}-photos.jpg and sheets/blind-{cond}-heads.jpg: {len(stems)} each; key sealed in results/blind-{cond}-key.json")


def chance_at_least(k, n):
    """P(at least k correct) when each of n photos gets an independent uniform guess among n heads."""
    p = 1.0 / n
    return sum(comb(n, j) * p ** j * (1 - p) ** (n - j) for j in range(k, n + 1))


def score(cond):
    key = json.loads((HERE / "results" / f"blind-{cond}-key.json").read_text())
    ans = json.loads((HERE / "answers" / f"blind-{cond}.json").read_text())
    n = len(key["photo_numbers"])
    rows, correct = [], 0
    for num, stem in key["photo_numbers"].items():
        guess = ans.get(num, "?")
        got = key["head_letters"].get(guess)
        ok = got == stem
        correct += ok
        rows.append({"photo": num, "person": stem, "guess": guess, "guessed_head_of": got, "correct": ok})
    res = {"condition": cond, "n": n, "correct": correct, "expected_by_chance": 1.0,
           "p_at_least_this_many_by_chance": round(chance_at_least(correct, n), 5), "rows": rows}
    (HERE / "results" / f"blind-{cond}-score.json").write_text(json.dumps(res, indent=1))
    print(f"{cond}: {correct}/{n} correct (chance expects 1; P(>= {correct} by chance) = {res['p_at_least_this_many_by_chance']})")
    for r in rows:
        print(f"  photo {r['photo']:>2s} {r['person']:14s} guessed {r['guess']} ({r['guessed_head_of']}) {'OK' if r['correct'] else ''}")


if __name__ == "__main__":
    if sys.argv[1] == "make":
        make(sys.argv[2], sys.argv[3], sys.argv[4:])
    else:
        score(sys.argv[2])
