#!/usr/bin/env python3
"""How much the head can change, and how much of that the photos use.

    python extremes.py EXTREMES_DIR SHAPE_DIR EMPH_DIR

EXTREMES_DIR: renders of the average head (avg-front/-tq.png) and of one field at a time at its
form minimum and maximum (FIELD-30-front.png ...), plus all fields at 80% of their ends
(all-min80, all-max80), all without hair and in one skin colour. SHAPE_DIR: the heads from the
photos' face codes, the same way. EMPH_DIR: the same heads at Emphasis 2 and 3 (STEM-e2, STEM-e3).

Writes sheets/extremes.jpg (each field at its two ends, front and three-quarter), sheets/emphasis.jpg
(photo, Emphasis 1, 2, 3 for some people) and results/extremes.json: the grey-level RMS difference
between each render pair and the average head's (front and three-quarter crops, 0-1), so the change a
field can make is set beside the change real photos make.
"""
import json
import re
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

sys.path.insert(0, str(Path(__file__).resolve().parent))
from blind import HERE, font, photo_tile  # noqa: E402

CROP = (0.2, 0.04, 0.8, 0.84)


def crop(path, h):
    im = Image.open(path).convert("RGB")
    w = im.width
    im = im.crop((int(CROP[0] * w), int(CROP[1] * w), int(CROP[2] * w), int(CROP[3] * w)))
    return im.resize((round(im.width * h / im.height), h))


def grey(d, stem):
    out = []
    for view in ("front", "tq"):
        im = crop(Path(d) / f"{stem}-{view}.png", 170).convert("L")
        out.append(np.asarray(im, dtype=float).ravel() / 255.0)
    return np.concatenate(out)


def rms(a, b):
    return float(np.sqrt(((a - b) ** 2).mean()))


def main():
    ext, shape, emph = (Path(p) for p in sys.argv[1:4])
    avg = grey(ext, "avg")
    res = {"field_ends": {}, "photo_heads": {}, "emphasis": {}}
    names = sorted({p.name[:-10] for p in ext.glob("*-front.png")} - {"avg"})
    fields = []
    for n in names:
        m = re.match(r"(.+?)([+-]\d+(\.\d+)?|-min80|-max80)$", n)
        key = m.group(1) if m and not n.startswith("all") else n
        res["field_ends"][n] = round(rms(grey(ext, n), avg), 4)
        if key not in fields and not n.startswith("all"):
            fields.append(key)
    stems = sorted(p.name[:-10] for p in shape.glob("*-front.png"))
    for s in stems:
        res["photo_heads"][s] = round(rms(grey(shape, s), avg), 4)
    for s in sorted(p.name[:-10] for p in emph.glob("*-front.png")):
        res["emphasis"][s] = round(rms(grey(emph, s), avg), 4)
    ph = np.array(list(res["photo_heads"].values()))
    fe = np.array([v for k, v in res["field_ends"].items() if not k.startswith("all")])
    e2 = np.array([v for k, v in res["emphasis"].items() if k.endswith("-e2")])
    e3 = np.array([v for k, v in res["emphasis"].items() if k.endswith("-e3")])
    res["summary"] = {
        "one_field_at_an_end_median": round(float(np.median(fe)), 4), "one_field_at_an_end_max": round(float(fe.max()), 4),
        "all_fields_80pct": {k: v for k, v in res["field_ends"].items() if k.startswith("all")},
        "photo_heads_median": round(float(np.median(ph)), 4), "photo_heads_max": round(float(ph.max()), 4),
        "emphasis2_median": round(float(np.median(e2)), 4) if len(e2) else None,
        "emphasis3_median": round(float(np.median(e3)), 4) if len(e3) else None,
        "two_photo_heads_median": round(float(np.median([rms(grey(shape, a), grey(shape, b)) for i, a in enumerate(stems) for b in stems[i + 1:]])), 4),
    }
    (HERE / "results" / "extremes.json").write_text(json.dumps(res, indent=1))
    print(json.dumps(res["summary"], indent=1))

    # The sheet: per field, minimum (front, three-quarter) | maximum (front, three-quarter).
    h = 170
    rows = []
    for key in fields + ["all"]:
        if key == "all":  # every field at once, at the largest share of its end that built
            lo = sorted((n for n in names if n.startswith("all-min")), key=lambda n: -int(n[7:]))
            hi = sorted((n for n in names if n.startswith("all-max")), key=lambda n: -int(n[7:]))
        else:
            lo = [n for n in names if n.startswith(key + "-")]
            hi = [n for n in names if n.startswith(key + "+")]
        if not lo or not hi:
            continue
        tiles = [crop(ext / f"{lo[0]}-front.png", h), crop(ext / f"{lo[0]}-tq.png", h), crop(ext / f"{hi[0]}-front.png", h), crop(ext / f"{hi[0]}-tq.png", h)]
        r = Image.new("RGB", (sum(t.width for t in tiles) + 30, h + 26), "white")
        x = 0
        for i, t in enumerate(tiles):
            r.paste(t, (x, 26))
            x += t.width + (20 if i == 1 else 3)
        ImageDraw.Draw(r).text((4, 2), f"{lo[0]}  |  {hi[0]}", fill="black", font=font(18))
        rows.append(r)
    a = Image.new("RGB", rows[0].size, "white")
    a.paste(crop(ext / "avg-front.png", h), (0, 26))
    a.paste(crop(ext / "avg-tq.png", h), (crop(ext / "avg-front.png", h).width + 3, 26))
    ImageDraw.Draw(a).text((4, 2), "average head (all fields 0)", fill="black", font=font(18))
    rows.insert(0, a)
    w = max(r.width for r in rows)
    per = (len(rows) + 1) // 2
    sheet = Image.new("RGB", (2 * w + 30, per * (h + 36)), "white")
    for i, r in enumerate(rows):
        sheet.paste(r, ((i // per) * (w + 30), (i % per) * (h + 36)))
    sheet.save(HERE / "sheets" / "extremes.jpg", quality=82)

    # Emphasis 1, 2, 3 beside the photo, for everyone the emphasis runs tried; a refused build is a blank.
    refused = json.loads((emph / "replies.json").read_text()) if (emph / "replies.json").exists() else {}
    people = sorted({n.rsplit("-e", 1)[0] for n in refused} | {p.name.rsplit("-e", 1)[0] for p in emph.glob("*-e[23]-front.png")})
    rows = []
    for s in people:
        tiles = [photo_tile(s, h), crop(shape / f"{s}-front.png", h)]
        for e in ("e2", "e3"):
            f = emph / f"{s}-{e}-front.png"
            if f.exists():
                tiles.append(crop(f, h))
            else:
                t = Image.new("RGB", tiles[1].size, "#eeeeee")
                why = refused.get(f"{s}-{e}", {}).get("refused", "not built")
                ImageDraw.Draw(t).text((6, h // 2 - 20), "refused:\nthe face folds" if "folds" in why else "not built", fill="#aa0000", font=font(15))
                tiles.append(t)
        r = Image.new("RGB", (sum(t.width + 6 for t in tiles), h + 26), "white")
        x = 0
        for t in tiles:
            r.paste(t, (x, 26))
            x += t.width + 6
        ImageDraw.Draw(r).text((4, 2), f"{s}: photo, Emphasis 1, 2, 3", fill="black", font=font(18))
        rows.append(r)
    if rows:
        w = max(r.width for r in rows)
        per = (len(rows) + 1) // 2
        sheet = Image.new("RGB", (2 * w + 30, per * (h + 36)), "white")
        for i, r in enumerate(rows):
            sheet.paste(r, ((i // per) * (w + 30), (i % per) * (h + 36)))
        sheet.save(HERE / "sheets" / "emphasis.jpg", quality=82)


if __name__ == "__main__":
    main()
