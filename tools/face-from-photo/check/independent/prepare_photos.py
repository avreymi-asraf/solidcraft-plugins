#!/usr/bin/env python3
"""Crops the downloaded portraits round the face and writes them to photos/ (the independent check's set).

    python -I prepare_photos.py RAW_DIR

RAW_DIR holds the files named in photos/manifest.json ("raw"), as downloaded (kept outside the repo:
downloads are untrusted data). Each photo is cropped to the face with room for the hair (1.8 face
widths each side, 1.6 above the top of the nose, 1.1 below the chin), scaled to at most 600 px high and
saved without metadata. The crop only frames the face: face_from_photo is scale invariant, and the
hair and colours it reads lie inside the crop.
"""
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent.parent))  # tools/face-from-photo
import face_from_photo as ffp  # noqa: E402


def crop_box(px, w, h):
    W = float(np.hypot(*(px[ffp.FACE_L, :2] - px[ffp.FACE_R, :2])))
    cx = float((px[ffp.FACE_L, 0] + px[ffp.FACE_R, 0]) / 2)
    top = float(px[ffp.NASION, 1]) - 1.6 * W
    bottom = float(px[ffp.CHIN, 1]) + 1.1 * W
    box = [cx - 1.8 * W, top, cx + 1.8 * W, bottom]
    return [int(max(0, box[0])), int(max(0, box[1])), int(min(w, box[2])), int(min(h, box[3]))], W


def main(raw_dir):
    raw_dir = Path(raw_dir)
    man = json.loads((HERE / "photos" / "manifest.json").read_text())
    out = []
    for p in man["photos"]:
        rgb = ffp.load_rgb(str(raw_dir / p["raw"]))
        if p.get("precrop"):  # a hand crop first, where MediaPipe finds no face in the whole picture
            fx0, fy0, fx1, fy1 = p["precrop"]
            h0, w0 = rgb.shape[:2]
            rgb = rgb[int(fy0 * h0):int(fy1 * h0), int(fx0 * w0):int(fx1 * w0)]
        m = ffp.measure_photo(rgb, front=False)
        box, W = crop_box(m["pixels"], rgb.shape[1], rgb.shape[0])
        im = Image.fromarray(rgb).crop(box)
        scale = min(1.0, 600.0 / im.height)
        if scale < 1.0:
            im = im.resize((round(im.width * scale), round(im.height * scale)), Image.LANCZOS)
        im.save(HERE / "photos" / p["file"], quality=88)
        rec = {k: v for k, v in p.items() if k != "raw"}
        rec.update({"original_px": [rgb.shape[1], rgb.shape[0]], "crop_box": box, "face_px_original": round(W, 1),
                    "face_px_saved": round(W * scale, 1), "saved_px": [im.width, im.height]})
        out.append(rec)
        print(f"{p['file']:16s} original {rgb.shape[1]}x{rgb.shape[0]} face {W:.0f}px -> saved {im.width}x{im.height}, face {W * scale:.0f}px")
    (HERE / "photos" / "SOURCES.json").write_text(json.dumps({"note": man["note"], "photos": out}, indent=1))


if __name__ == "__main__":
    main(sys.argv[1])
