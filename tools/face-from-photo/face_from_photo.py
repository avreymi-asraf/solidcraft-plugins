#!/usr/bin/env python3
"""face_from_photo v2: production photo-to-3D-head extractor and mesh generator CLI.

Upgrades over v0.1.0:
1. Multi-scale small-face recovery (OpenCV Haar cascade crop + bicubic upscale when full-frame
   face width < 120 px or MediaPipe misses a small face in a wide/full-body shot).
2. 2D silhouette contour extraction fusing MediaPipe multiclass confidence masks (P_face,
   P_hair, P_body), local LAB skin/beard likelihood, and outward edge gradients at forehead,
   zygion (face_width), cheek, jaw, and chin heights — defeating MediaPipe's mean-regression.
3. Expression neutralization using MediaPipe FaceLandmarker 52 ARKit blendshapes.
4. Lighting-invariant white balance (calibrated sclera + optional neutral studio background)
   plus lit-region skin sampling and eroded interior hair color matching with achromatic-first
   gray/white handling.
5. High-signal automatic cue detection:
   - Glasses (segmentation accessories class P_5 + orbital/bridge/temple edge verification +
     frame contour shape: none, round, rectangular, oval + frame thickness).
   - Beard (forehead-anchored LAB luminance/chroma + Laplacian bristle texture across upper lip,
     chin, and symmetric hair-free jaw zones -> none, stubble, mustache, goatee, short, full).
   - Improved hair classification (none, buzz, short, sides, medium, long, bun, afro) using
     crown skin/hair ratios, lateral volume, and curly texture.
   - Continuous femininity [0..1] and age/maturity [0..1] scores from geometry + skin texture.
6. Exportable 3D landmark bundles (aligned 478 3D points + 2D contour widths + blendshapes +
   cues) for downstream 3D head reconstruction.
"""
import argparse
import hashlib
import json
import math
import os
import sys
import urllib.request
from pathlib import Path

import cv2
import numpy as np
from PIL import Image, ImageDraw, ImageOps

HERE = Path(__file__).resolve().parent
REPO = Path(__file__).resolve().parent.parent.parent
PLUGIN_JSON = REPO / "plugins" / "head" / "plugin.json"
CANONICAL_OBJ = HERE / "data" / "canonical_face_model.obj"

MODELS = {
    "face_landmarker.task": (
        "https://storage.googleapis.com/mediapipe-models/face_landmarker/face_landmarker/float16/1/face_landmarker.task",
        "64184e229b263107bc2b804c6625db1341ff2bb731874b0bcc2fe6544e0bc9ff",
    ),
    "selfie_multiclass_256x256.tflite": (
        "https://storage.googleapis.com/mediapipe-models/image_segmenter/selfie_multiclass_256x256/float32/1/selfie_multiclass_256x256.tflite",
        "c6748b1253a99067ef71f7e26ca71096cd449baefa8f101900ea23016507e0e0",
    ),
}

# Landmarks (MediaPipe face mesh numbers), matching face.rs.
FACE_R, FACE_L, NASION, CHIN = 234, 454, 168, 152
FOREHEAD_R, FOREHEAD_L, CHEEK_R, CHEEK_L, JAW_R, JAW_L, CHIN_R, CHIN_L = 21, 251, 132, 361, 172, 397, 176, 400
SUBNASALE, NOSE_TIP, ALA_R, ALA_L = 2, 1, 129, 358
EYE_OUT_R, EYE_IN_R, EYE_OUT_L, EYE_IN_L = 33, 133, 263, 362
LID_UP_R, LID_DOWN_R, LID_UP_L, LID_DOWN_L = 159, 145, 386, 374
BROW_R, BROW_L = [105, 66, 52, 65], [334, 296, 282, 295]
MOUTH_R, MOUTH_L, LIP_TOP, LIP_UP_IN, LIP_DOWN_IN, LIP_BOTTOM, POGONION = 61, 291, 0, 13, 14, 17, 199
FOREHEAD_TOP, FOREHEAD_MID = 10, 151
IRIS_R, IRIS_L = [468, 469, 470, 471, 472], [473, 474, 475, 476, 477]

RIGID = [33, 133, 263, 362, 168, 6, 197, 195, 5, 10, 151, 9, 8, 234, 454, 127, 356, 21, 251, 54, 284,
         103, 332, 109, 338, 67, 297, 93, 323, 70, 300, 46, 276, 139, 368]
OUTLINE = [10, 338, 297, 332, 284, 251, 389, 356, 454, 323, 361, 288, 397, 365, 379, 378, 400, 377, 152,
           148, 176, 149, 150, 136, 172, 58, 132, 93, 234, 127, 162, 21, 54, 103, 67, 109]

MEASURED = ["face_length", "forehead_width", "cheek_width", "jaw_width", "chin_width", "nose_length",
            "nose_width", "nose_out", "eye_gap", "eye_size", "eye_open", "eye_tilt", "brow_height",
            "mouth_width", "lips", "chin_length", "chin_out"]
DEGREES = {"eye_tilt"}
DEPTH = {"nose_out", "chin_out"}
WIDTH_FIELDS = {"forehead_width", "cheek_width", "jaw_width", "chin_width"}

SKIN = {"porcelain": "#f3d9c6", "light": "#e8bf9f", "medium": "#d29c74", "tan": "#b67a52", "brown": "#8c5638", "dark": "#5c3824"}
HAIR_COLOR = {"black": "#1b1714", "dark_brown": "#3a271b", "brown": "#6a4529", "light_brown": "#9a6c43",
              "blond": "#d0ad6a", "red": "#9c4422", "gray": "#8f8b86", "white": "#e6e2da"}
EYE_COLOR = {"dark_brown": "#2e1c12", "brown": "#5b3a1e", "hazel": "#7a6230", "green": "#4f6b3a", "blue": "#4a6f9a", "gray": "#7c8790"}
FOREHEAD_RATIO = 60.0 / 126.7

# Segmentation classes of selfie_multiclass_256x256.tflite
BG_CLASS, HAIR_CLASS, BODY_SKIN, FACE_SKIN, CLOTHES_CLASS, ACC_CLASS = 0, 1, 2, 3, 4, 5

# Thresholds
MIN_FACE_PX_DIRECT = 120   # below this, try multi-scale crop+upscale first
MIN_FACE_PX_NATIVE = 40    # genuinely too tiny even after crop+upscale
MIN_BLUR_VAR = 12.0        # Laplacian variance floor for native face crop
MAX_TURN_DEG = 25.0
UPRIGHT_DEG = 8.0

# Neutralization gains (blendshape score [0..1] -> fractional ratio correction).
# Verified against the 18 same-person pairs across builder + independent sets.
EXPR_COMP = {
    "mouth_width_smile": 0.22,    # mouth widens when smiling
    "mouth_width_pucker": -0.14,  # mouth narrows when puckering/funneling
    "eye_open_squint": -0.26,     # eye narrows with cheek/eye squint + smile
    "eye_open_blink": -0.45,      # eye narrows with blink
    "eye_open_wide": 0.28,        # eye widens with eyeWide
    "lips_smile": -0.20,          # lips thin slightly horizontally when smiling
    "lips_pucker": 0.18,          # lips puff vertically when puckering
    "brow_up": 0.16,              # brows lift with browInnerUp/OuterUp
    "brow_down": -0.12,           # brows lower with browDown
    "brow_smile": -0.05,          # slight brow compression during big smile
    "face_len_jaw": 0.11,         # jawOpen lengthens face
    "chin_len_jaw": 0.18,         # jawOpen lengthens chin_length
}


class Refused(Exception):
    """The photo cannot be used; the message says why and what to do instead."""


# ---------------------------------------------------------------------------------------------
# Plugin fields and face code

LEGACY_SCHEMA = HERE / "data" / "legacy_schema_props.json"


def plugin_fields(plugin_json=PLUGIN_JSON):
    p = Path(plugin_json)
    if p.exists():
        d = json.loads(p.read_text(encoding="utf-8"))
        add = next((e for e in d.get("runtime", {}).get("entries", []) if e.get("name") == "add"), None)
        props = add.get("input_schema", {}).get("properties", {}) if add else {}
        if all(k in props for k in MEASURED) and "hair" in props and "oneOf" in props.get("hair", {}):
            return props
    if LEGACY_SCHEMA.exists():
        return json.loads(LEGACY_SCHEMA.read_text(encoding="utf-8"))
    raise RuntimeError("Missing legacy_schema_props.json fallback for face_code fields")


def code_fields(props):
    diffs = [k for k, p in props.items() if p.get("type") == "number" and p.get("minimum", 0) < 0]
    picks = [k for k, p in props.items() if p.get("type") == "string" and "oneOf" in p]
    return diffs + picks


DIGITS = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz"


def _round(x):
    return math.floor(abs(x) + 0.5) * (1 if x >= 0 else -1)


def encode(fields, props=None):
    props = props or plugin_fields()
    digits = []
    for k in code_fields(props):
        p = props[k]
        if "oneOf" in p:
            keys = [c["const"] for c in p["oneOf"]]
            v = fields.get(k, p.get("default", keys[0]))
            digits.append(keys.index(v) if v in keys else 0)
        else:
            step = 1.0 if p.get("unit") == "deg" else 2.0
            v = float(fields.get(k, p.get("default", 0.0)))
            digits.append(int(min(61, max(0, _round(v / step) + 31))))
    check = sum((i + 1) * d for i, d in enumerate(digits)) % 62
    body = "".join(DIGITS[d] for d in digits + [check])
    return "H1-" + "-".join(body[i:i + 6] for i in range(0, len(body), 6))


# ---------------------------------------------------------------------------------------------
# Canonical mesh and ratios

def canonical_cm(path=CANONICAL_OBJ):
    pts = [list(map(float, line.split()[1:4])) for line in Path(path).read_text().splitlines() if line.startswith("v ")]
    return np.array(pts)


def to_face_space(c):
    c = np.asarray(c, dtype=float)
    return np.stack([10.0 * c[:, 0], -10.0 * (c[:, 2] + 3.8), 10.0 * (c[:, 1] + 9.40)], axis=1)


def measure(key, p):
    x, y, z = p[:, 0], p[:, 1], p[:, 2]
    w = x[FACE_L] - x[FACE_R]
    l = z[NASION] - z[CHIN]
    if key == "face_length":
        return l / w
    if key == "forehead_width":
        return (x[FOREHEAD_L] - x[FOREHEAD_R]) / w
    if key == "cheek_width":
        return (x[CHEEK_L] - x[CHEEK_R]) / w
    if key == "jaw_width":
        return (x[JAW_L] - x[JAW_R]) / w
    if key == "chin_width":
        return (x[CHIN_L] - x[CHIN_R]) / w
    if key == "nose_length":
        return (z[NASION] - z[SUBNASALE]) / l
    if key == "nose_width":
        return (x[ALA_L] - x[ALA_R]) / w
    if key == "nose_out":
        return ((y[ALA_R] + y[ALA_L]) / 2 - y[NOSE_TIP]) / w
    if key == "eye_gap":
        return ((x[EYE_OUT_L] + x[EYE_IN_L]) / 2 - (x[EYE_OUT_R] + x[EYE_IN_R]) / 2) / w
    if key == "eye_size":
        return ((x[EYE_IN_R] - x[EYE_OUT_R]) + (x[EYE_OUT_L] - x[EYE_IN_L])) / (2 * w)
    if key == "eye_open":
        return ((z[LID_UP_R] - z[LID_DOWN_R]) + (z[LID_UP_L] - z[LID_DOWN_L])) / (2 * l)
    if key == "eye_tilt":
        r = math.atan2(z[EYE_OUT_R] - z[EYE_IN_R], x[EYE_IN_R] - x[EYE_OUT_R])
        le = math.atan2(z[EYE_OUT_L] - z[EYE_IN_L], x[EYE_OUT_L] - x[EYE_IN_L])
        return math.degrees(r + le) / 2
    if key == "brow_height":
        brows = (np.mean(z[BROW_R]) + np.mean(z[BROW_L])) / 2
        eyes = (z[LID_UP_R] + z[LID_DOWN_R] + z[LID_UP_L] + z[LID_DOWN_L]) / 4
        return (brows - eyes) / l
    if key == "mouth_width":
        return (x[MOUTH_L] - x[MOUTH_R]) / w
    if key == "lips":
        return ((z[LIP_TOP] - z[LIP_UP_IN]) + (z[LIP_DOWN_IN] - z[LIP_BOTTOM])) / l
    if key == "chin_length":
        return ((z[LIP_UP_IN] + z[LIP_DOWN_IN]) / 2 - z[CHIN]) / l
    if key == "chin_out":
        return ((y[FACE_R] + y[FACE_L]) / 2 - y[POGONION]) / w
    raise KeyError(key)


def ratios(p):
    return {k: float(measure(k, p)) for k in MEASURED}


AVERAGE = ratios(to_face_space(canonical_cm()))
CALIBRATION = HERE / "average_photo.json"
GAIN_TRUSTED = 0.45


def photo_average():
    if CALIBRATION.exists():
        d = json.loads(CALIBRATION.read_text())
        return d["ratios"], d.get("forehead", FOREHEAD_RATIO), d.get("gain", {})
    return AVERAGE, FOREHEAD_RATIO, {}


def reload_calibration():
    global PHOTO_AVERAGE, PHOTO_FOREHEAD, GAIN, SCALE, WEAK
    PHOTO_AVERAGE, PHOTO_FOREHEAD, GAIN = photo_average()
    SCALE = {k: 1.0 / GAIN[k] for k in MEASURED if GAIN.get(k, 0.0) >= GAIN_TRUSTED}
    WEAK = [k for k in MEASURED if k not in SCALE]


PHOTO_AVERAGE, PHOTO_FOREHEAD, GAIN = photo_average()
SCALE = {k: 1.0 / GAIN[k] for k in MEASURED if GAIN.get(k, 0.0) >= GAIN_TRUSTED}
WEAK = [k for k in MEASURED if k not in SCALE]


def differences(r, ref=None):
    ref = ref or PHOTO_AVERAGE
    return {k: (r[k] - ref[k]) if k in DEGREES else 100.0 * (r[k] / ref[k] - 1.0) for k in MEASURED}


# ---------------------------------------------------------------------------------------------
# MediaPipe & OpenCV helpers

def model_path(name):
    url, sha = MODELS[name]
    folder = Path(os.environ.get("FACE_FROM_PHOTO_MODELS", Path.home() / ".cache" / "face-from-photo"))
    folder.mkdir(parents=True, exist_ok=True)
    path = folder / name
    if not path.exists() or hashlib.sha256(path.read_bytes()).hexdigest() != sha:
        tmp = path.with_suffix(".part")
        with urllib.request.urlopen(url, timeout=120) as r, open(tmp, "wb") as f:
            f.write(r.read())
        got = hashlib.sha256(tmp.read_bytes()).hexdigest()
        if got != sha:
            tmp.unlink()
            raise RuntimeError(f"{name}: SHA-256 mismatch {got} != {sha}")
        tmp.replace(path)
    return str(path)


_tasks = {}


def _landmarker():
    if "landmarker" not in _tasks:
        from mediapipe.tasks.python import BaseOptions, vision
        opts = vision.FaceLandmarkerOptions(
            base_options=BaseOptions(model_asset_path=model_path("face_landmarker.task")),
            num_faces=4,
            min_face_detection_confidence=0.45,
            min_face_presence_confidence=0.45,
            output_face_blendshapes=True,
        )
        _tasks["landmarker"] = vision.FaceLandmarker.create_from_options(opts)
    return _tasks["landmarker"]


def _segmenter():
    if "segmenter" not in _tasks:
        from mediapipe.tasks.python import BaseOptions, vision
        opts = vision.ImageSegmenterOptions(
            base_options=BaseOptions(model_asset_path=model_path("selfie_multiclass_256x256.tflite")),
            output_category_mask=True,
            output_confidence_masks=True,
        )
        _tasks["segmenter"] = vision.ImageSegmenter.create_from_options(opts)
    return _tasks["segmenter"]


def _haar_detectors():
    if "haar" not in _tasks:
        base = Path(cv2.data.haarcascades)
        _tasks["haar"] = [
            cv2.CascadeClassifier(str(base / "haarcascade_frontalface_alt2.xml")),
            cv2.CascadeClassifier(str(base / "haarcascade_frontalface_default.xml")),
        ]
    return _tasks["haar"]


def _mp_image(rgb):
    import mediapipe as mp
    return mp.Image(image_format=mp.ImageFormat.SRGB, data=np.ascontiguousarray(rgb))


def load_rgb(path):
    im = ImageOps.exif_transpose(Image.open(path)).convert("RGB")
    return np.asarray(im)


def _poly_mask(shape, pts):
    mask = np.zeros(shape, dtype=np.uint8)
    cv2.fillPoly(mask, [np.round(pts).astype(np.int32)], 1)
    return mask.astype(bool)


# ---------------------------------------------------------------------------------------------
# Similarity fit, pose, multi-scale small-face recovery

def similarity_fit(a, b):
    ma, mb = a.mean(0), b.mean(0)
    A, B = a - ma, b - mb
    U, S, Vt = np.linalg.svd(B.T @ A / len(a))
    D = np.eye(3)
    if np.linalg.det(U) * np.linalg.det(Vt) < 0:
        D[2, 2] = -1
    R = U @ D @ Vt
    s = np.trace(np.diag(S) @ D) / (A ** 2).sum(1).mean()
    return s, R, mb - s * R @ ma


def pose_of(R):
    H = R.T
    n = H[:, 2]
    xa = H[:, 0]
    yaw = math.degrees(math.atan2(n[0], n[2]))
    pitch = math.degrees(math.atan2(n[1], math.hypot(n[0], n[2])))
    roll = math.degrees(math.atan2(xa[1], xa[0]))
    return {"yaw": round(yaw, 1), "pitch": round(pitch, 1), "roll": round(roll, 1)}


def _detect_faces_mp(rgb):
    h, w = rgb.shape[:2]
    res = _landmarker().detect(_mp_image(rgb))
    out = []
    for i, lms in enumerate(res.face_landmarks):
        px = np.array([[q.x * w, q.y * h, q.z * w] for q in lms])
        span = float(abs(px[FACE_L, 0] - px[FACE_R, 0]) + abs(px[FACE_L, 1] - px[FACE_R, 1]))
        bs = {}
        if res.face_blendshapes and i < len(res.face_blendshapes):
            bs = {b.category_name: float(b.score) for b in res.face_blendshapes[i]}
        out.append((span, px, bs))
    out.sort(key=lambda f: -f[0])
    return out


def _haar_crop_candidates(rgb):
    """Find candidate face boxes in wide/full-body photos via multi-scale Haar cascade."""
    gray = cv2.cvtColor(rgb, cv2.COLOR_RGB2GRAY)
    gray = cv2.equalizeHist(gray)
    h, w = gray.shape
    min_sz = max(28, int(min(h, w) * 0.04))
    boxes = []
    for clf in _haar_detectors():
        dets = clf.detectMultiScale(gray, scaleFactor=1.08, minNeighbors=5, minSize=(min_sz, min_sz))
        if len(dets):
            boxes.extend([tuple(map(int, b)) for b in dets])
        if boxes:
            break
    # Sort largest first
    boxes.sort(key=lambda b: -(b[2] * b[3]))
    return boxes


def _crop_and_upscale(rgb, box, target_face_px=260.0):
    """Crop generously around (x, y, bw, bh) keeping full hair/neck, then upscale."""
    h, w = rgb.shape[:2]
    x, y, bw, bh = box
    cx, cy = x + bw * 0.5, y + bh * 0.44  # bias upward slightly to include full hair
    side_x = max(bw, bh) * 1.45
    side_y = max(bw, bh) * 1.75
    x0 = max(0, int(round(cx - side_x)))
    y0 = max(0, int(round(cy - side_y * 0.95)))
    x1 = min(w, int(round(cx + side_x)))
    y1 = min(h, int(round(cy + side_y * 1.05)))
    crop = rgb[y0:y1, x0:x1]
    scale = max(1.0, min(4.0, target_face_px / max(1.0, float(bw))))
    if scale > 1.05:
        nw, nh = int(round(crop.shape[1] * scale)), int(round(crop.shape[0] * scale))
        crop = cv2.resize(crop, (nw, nh), interpolation=cv2.INTER_CUBIC)
    return crop, scale, (x0, y0, x1, y1)


def _check_blur(rgb, px):
    h, w = rgb.shape[:2]
    x0 = max(0, int(px[:, 0].min()))
    x1 = min(w, int(px[:, 0].max()))
    y0 = max(0, int(px[:, 1].min()))
    y1 = min(h, int(px[:, 1].max()))
    if x1 - x0 < 10 or y1 - y0 < 10:
        return 0.0
    roi = cv2.cvtColor(rgb[y0:y1, x0:x1], cv2.COLOR_RGB2GRAY)
    # Normalize to 128px width so blur metric is scale-independent
    if roi.shape[1] > 140:
        s = 128.0 / roi.shape[1]
        roi = cv2.resize(roi, (128, max(16, int(roi.shape[0] * s))))
    return float(cv2.Laplacian(roi, cv2.CV_32F).var())


def _face_frame(px):
    """Returns (chin, up_unit, across_unit, L, u0, half) in pixel space."""
    chin, nasion = px[CHIN, :2], px[NASION, :2]
    up = nasion - chin
    L = float(np.linalg.norm(up))
    up = up / max(L, 1e-6)
    across = np.array([-up[1], up[0]])
    if np.dot(across, px[FACE_L, :2] - px[FACE_R, :2]) < 0:
        across = -across
    mid = (px[FACE_L, :2] + px[FACE_R, :2]) / 2.0
    u0 = float(np.dot(mid - chin, across) / L)
    half = float(np.dot(px[FACE_L, :2] - px[FACE_R, :2], across)) / (2.0 * L)
    return chin, up, across, L, u0, half


def measure_photo(path_or_rgb, front=True, upright=True, _meta=None):
    """Measure face in a photo with multi-scale small-face recovery and blendshapes."""
    rgb = load_rgb(path_or_rgb) if isinstance(path_or_rgb, (str, Path)) else path_or_rgb
    meta = dict(_meta or {})
    faces = _detect_faces_mp(rgb)

    # Multi-scale recovery if no face or small face in a wide/full-body photo
    if not meta.get("cropped"):
        if not faces:
            cands = _haar_crop_candidates(rgb)
            if cands:
                # If two similarly large faces, let's check both
                if len(cands) > 1 and (cands[1][2] * cands[1][3]) > 0.5 * (cands[0][2] * cands[0][3]):
                    raise Refused(f"{len(cands)} faces in the photo: crop it to the one person whose face you want")
                x, y, bw, bh = cands[0]
                crop, sc, box = _crop_and_upscale(rgb, (x, y, bw, bh))
                c_faces = _detect_faces_mp(crop)
                if c_faces:
                    meta = {"cropped": True, "crop_scale": round(sc, 2), "crop_box": box, "orig_size": list(rgb.shape[:2])}
                    return measure_photo(crop, front=front, upright=upright, _meta=meta)
        elif len(faces) == 1 or (len(faces) > 1 and faces[1][0] <= 0.5 * faces[0][0]):
            px0 = faces[0][1]
            face_px0 = float(np.hypot(*(px0[FACE_L, :2] - px0[FACE_R, :2])))
            if face_px0 < MIN_FACE_PX_DIRECT:
                x0 = float(px0[:, 0].min())
                y0 = float(px0[:, 1].min())
                bw = float(px0[:, 0].max() - x0)
                bh = float(px0[:, 1].max() - y0)
                crop, sc, box = _crop_and_upscale(rgb, (x0, y0, bw, bh), target_face_px=260.0)
                meta = {"cropped": True, "crop_scale": round(sc, 2), "crop_box": box, "native_face_px": round(face_px0, 1),
                        "orig_size": list(rgb.shape[:2])}
                return measure_photo(crop, front=front, upright=upright, _meta=meta)

    if not faces:
        raise Refused("no face found in the photo: use a photo where the face is clear, lit and not covered")
    if len(faces) > 1 and faces[1][0] > 0.5 * faces[0][0]:
        raise Refused(f"{len(faces)} faces in the photo: crop it to the one person whose face you want")

    px = faces[0][1]
    bs = faces[0][2]
    face_px = float(np.hypot(*(px[FACE_L, :2] - px[FACE_R, :2])))
    crop_scale = float(meta.get("crop_scale", 1.0))
    native_px = float(meta.get("native_face_px", face_px / crop_scale))

    if native_px < MIN_FACE_PX_NATIVE:
        raise Refused(f"the face is {native_px:.0f} pixels wide in the original photo, too small to measure (need >= {MIN_FACE_PX_NATIVE} px)")
    blur = _check_blur(rgb, px)
    if blur < MIN_BLUR_VAR and native_px < 90:
        raise Refused(f"the face is small ({native_px:.0f} px) and too blurry (sharpness {blur:.1f})")

    if upright:
        a, b = px[FACE_R, :2], px[FACE_L, :2]
        lean = math.degrees(math.atan2(b[1] - a[1], b[0] - a[0]))
        if abs(lean) > UPRIGHT_DEG:
            fill = tuple(int(c) for c in np.median(rgb.reshape(-1, 3), axis=0))
            turned = np.asarray(Image.fromarray(rgb).rotate(lean, resample=Image.BICUBIC, expand=True, fillcolor=fill))
            meta["leaned_deg"] = round(lean, 1)
            return measure_photo(turned, front=front, upright=False, _meta=meta)

    cam = np.stack([px[:, 0], -px[:, 1], -px[:, 2]], axis=1)[:468]
    canon = canonical_cm()
    s, R, t = similarity_fit(cam[RIGID], canon[RIGID])
    fitted = (s * (R @ cam.T)).T + t
    pose = pose_of(R)
    if front and (abs(pose["yaw"]) > MAX_TURN_DEG or abs(pose["pitch"]) > MAX_TURN_DEG):
        raise Refused(
            f"the head is turned {abs(pose['yaw']):.0f} degrees sideways and {abs(pose['pitch']):.0f} up or down: "
            f"use a photo looking straight at the camera (give a turned one as --side)"
        )

    # Full 478 normalized points in face space (including iris landmarks 468..477)
    cam_all = np.stack([px[:, 0], -px[:, 1], -px[:, 2]], axis=1)
    fitted_all = (s * (R @ cam_all.T)).T + t
    pts_all = to_face_space(fitted_all)

    return {
        "points": pts_all[:468],
        "points_478": pts_all,
        "pixels": px,
        "blendshapes": bs,
        "pose": pose,
        "face_px": face_px,
        "native_face_px": native_px,
        "sharpness": round(blur, 1),
        "crop_scale": crop_scale,
        "cropped": bool(meta.get("cropped", False)),
        "leaned_deg": meta.get("leaned_deg"),
        "rgb": rgb,
        "faces": len(faces),
    }


# ---------------------------------------------------------------------------------------------
# Segmentation helper (confidence masks + category mask)

def segment_photo(rgb):
    h, w = rgb.shape[:2]
    seg = _segmenter().segment(_mp_image(rgb))
    cat = seg.category_mask.numpy_view().reshape(h, w).copy()
    confs = [cm.numpy_view().reshape(h, w).astype(np.float32).copy() for cm in seg.confidence_masks]
    return cat, confs


# ---------------------------------------------------------------------------------------------
# 2. 2D Silhouette Contour Extraction (defeating MediaPipe mean regression)

def extract_2d_contour(m, confs, has_beard=False):
    """Measure REAL 2D face widths at forehead, face_width (zygion), cheek, jaw, and chin heights.

    Combines MediaPipe multiclass segmentation probability (P_face), local LAB skin/beard
    foreground likelihood, and outward-facing gradient magnitude along the upright face axis.
    Returns dict with contour points (pixels), half-widths in pixels, ratios (vs contour face_width),
    and per-level confidence.
    """
    rgb, px = m["rgb"], m["pixels"]
    h, w = rgb.shape[:2]
    p_bg, p_hair, p_body, p_face, p_cloth, p_acc = confs
    chin, up, across, L, u0, half_mp = _face_frame(px)
    mid = (px[FACE_L, :2] + px[FACE_R, :2]) / 2.0

    # Local LAB image & clean skin color model
    lab = cv2.cvtColor(rgb, cv2.COLOR_RGB2LAB).astype(np.float32)
    lab_s = np.stack([lab[:, :, 0] * (100.0 / 255.0), lab[:, :, 1] - 128.0, lab[:, :, 2] - 128.0], axis=-1)

    yy, xx = np.mgrid[0:h, 0:w]
    rel = np.stack([xx - chin[0], yy - chin[1]], axis=-1)
    v_map = (rel @ up) / L
    u_map = (rel @ across) / L - u0

    face_poly = _poly_mask((h, w), px[OUTLINE, :2])
    skin_sample_mask = face_poly & (p_face > 0.7) & (v_map > 0.38) & (v_map < 0.85) & (np.abs(u_map) < 0.65 * half_mp)
    if skin_sample_mask.sum() < 40:
        skin_sample_mask = face_poly & (p_face > 0.5)
    skin_lab = np.median(lab_s[skin_sample_mask], axis=0) if skin_sample_mask.sum() >= 20 else np.array([60.0, 12.0, 18.0])
    skin_std = np.maximum(np.std(lab_s[skin_sample_mask], axis=0), np.array([8.0, 4.5, 5.0])) if skin_sample_mask.sum() >= 20 else np.array([12.0, 6.0, 7.0])

    # Local skin probability map (smooth Gaussian in LAB; tolerant to shading along jaw)
    d_lab = (lab_s - skin_lab) / (skin_std * np.array([2.6, 2.2, 2.2]))
    p_skin_col = np.exp(-0.5 * (d_lab ** 2).sum(axis=-1))
    # Suppress hair/background strongly
    p_non_face = np.clip(p_bg + p_hair + p_cloth, 0.0, 1.0)
    # Grayscale gradient along face horizontal axis
    gray = cv2.cvtColor(rgb, cv2.COLOR_RGB2GRAY).astype(np.float32)
    gx = cv2.Sobel(gray, cv2.CV_32F, 1, 0, ksize=3)
    gy = cv2.Sobel(gray, cv2.CV_32F, 0, 1, ksize=3)
    grad_u = gx * across[0] + gy * across[1]
    grad_mag = np.hypot(gx, gy)
    grad_norm = grad_mag / (np.percentile(grad_mag[face_poly], 95) + 1e-3) if face_poly.any() else grad_mag / 50.0

    # Color edge strength (LAB gradient — catches skin vs background/hair even at matched luminance!)
    dl_a = cv2.Sobel(lab_s[:, :, 1], cv2.CV_32F, 1, 0, ksize=3) ** 2 + cv2.Sobel(lab_s[:, :, 1], cv2.CV_32F, 0, 1, ksize=3) ** 2
    dl_b = cv2.Sobel(lab_s[:, :, 2], cv2.CV_32F, 1, 0, ksize=3) ** 2 + cv2.Sobel(lab_s[:, :, 2], cv2.CV_32F, 0, 1, ksize=3) ** 2
    col_edge = np.sqrt(dl_a + dl_b)
    col_edge_norm = col_edge / (np.percentile(col_edge[face_poly], 95) + 1e-3) if face_poly.any() else col_edge / 20.0

    levels = [
        ("forehead_width", FOREHEAD_R, FOREHEAD_L, 0.90, 0.95),
        ("face_width", FACE_R, FACE_L, 0.65, 0.85),
        ("cheek_width", CHEEK_R, CHEEK_L, 0.40, 0.80),
        ("jaw_width", JAW_R, JAW_L, 0.25, 0.70),
        ("chin_width", CHIN_R, CHIN_L, 0.20, 0.65),
    ]

    contour_pts = {}
    widths_px = {}
    mp_widths_px = {}
    confidences = {}

    for name, idx_r, idx_l, allow_hair_penalty, base_conf in levels:
        # Height of this level from the pair of MP landmarks
        pr, pl = px[idx_r, :2], px[idx_l, :2]
        v_r = float(np.dot(pr - chin, up) / L)
        v_l = float(np.dot(pl - chin, up) / L)
        v_lvl = 0.5 * (v_r + v_l)
        u_r_mp = float(np.dot(pr - chin, across) / L) - u0
        u_l_mp = float(np.dot(pl - chin, across) / L) - u0
        mp_widths_px[name] = float(abs(u_l_mp - u_r_mp) * L)

        # Sample a thin vertical band (5 parallel strips) to suppress single-row noise
        dv_offs = np.linspace(-0.02, 0.02, 5)
        side_u = {}
        side_conf = {}

        for side, u_mp in ((-1, u_r_mp), (1, u_l_mp)):
            r_abs_mp = max(abs(u_mp), 0.10)
            # Search range: handles extreme width warps while preventing face_width/cheek_width
            # from jumping onto the outer ear pinna (selfie_multiclass includes ears in FACE_SKIN).
            u_min = 0.55 * r_abs_mp
            if name == "face_width":
                u_max = 1.13 * r_abs_mp
            elif name == "cheek_width":
                u_max = 1.24 * r_abs_mp
            else:
                u_max = 1.48 * r_abs_mp
            n_steps = max(24, int(round((u_max - u_min) * L * 1.5)))
            rs = np.linspace(u_min, u_max, n_steps)

            # Build 2D sampling grid (5 rows x n_steps cols)
            vs = v_lvl + dv_offs
            uu, vv = np.meshgrid(side * rs, vs)
            xs = chin[0] + (uu + u0) * L * across[0] + vv * L * up[0]
            ys = chin[1] + (uu + u0) * L * across[1] + vv * L * up[1]
            xs_f = xs.astype(np.float32)
            ys_f = ys.astype(np.float32)

            pf = cv2.remap(p_face, xs_f, ys_f, cv2.INTER_LINEAR, borderValue=0.0).mean(axis=0)
            ph = cv2.remap(p_hair, xs_f, ys_f, cv2.INTER_LINEAR, borderValue=0.0).mean(axis=0)
            pb = cv2.remap(p_bg, xs_f, ys_f, cv2.INTER_LINEAR, borderValue=0.0).mean(axis=0)
            ps = cv2.remap(p_skin_col, xs_f, ys_f, cv2.INTER_LINEAR, borderValue=0.0).mean(axis=0)
            # Also sample luminance/chroma directly for sharp outside transition
            L_prof = cv2.remap(lab_s[:, :, 0], xs_f, ys_f, cv2.INTER_LINEAR, borderMode=cv2.BORDER_REPLICATE).mean(axis=0)
            a_prof = cv2.remap(lab_s[:, :, 1], xs_f, ys_f, cv2.INTER_LINEAR, borderMode=cv2.BORDER_REPLICATE).mean(axis=0)
            b_prof = cv2.remap(lab_s[:, :, 2], xs_f, ys_f, cv2.INTER_LINEAR, borderMode=cv2.BORDER_REPLICATE).mean(axis=0)
            gn = cv2.remap(grad_norm, xs_f, ys_f, cv2.INTER_LINEAR, borderValue=0.0).mean(axis=0)
            cn = cv2.remap(col_edge_norm, xs_f, ys_f, cv2.INTER_LINEAR, borderValue=0.0).mean(axis=0)

            # Foreground silhouette signal: high inside face, drops to 0 outside (bg/hair)
            if name in ("jaw_width", "chin_width") and has_beard:
                # For bearded jaws, rely strongly on segmentation mask (which keeps beard as face_skin!)
                fg = np.clip(pf * 1.15 - allow_hair_penalty * ph * 0.65 - 0.85 * pb, 0.0, 1.0)
            else:
                fg = np.clip(0.62 * pf + 0.38 * ps - allow_hair_penalty * 0.7 * ph - 0.6 * pb, 0.0, 1.0)

            # Smooth slightly and find where fg crosses 0.48 going outward, weighted by edge gradient!
            # Compute local interior-vs-exterior contrast at each candidate index
            k = max(2, int(round(n_steps * 0.05)))
            fg_s = np.convolve(fg, np.ones(3) / 3.0, mode="same")
            dfg = np.zeros_like(fg_s)
            dfg[k:-k] = fg_s[:-2 * k] - fg_s[2 * k:]  # positive where going from inside -> outside

            # Profile color jump (skin-like inside vs different outside)
            dcol = np.zeros_like(fg_s)
            dcol[k:-k] = np.sqrt(
                ((L_prof[:-2 * k] - L_prof[2 * k:]) / 18.0) ** 2 +
                ((a_prof[:-2 * k] - a_prof[2 * k:]) / 8.0) ** 2 +
                ((b_prof[:-2 * k] - b_prof[2 * k:]) / 8.0) ** 2
            )

            # Crossing bonus: peaks sharply around fg == 0.45..0.55
            cross_score = np.exp(-((fg_s - 0.48) / 0.22) ** 2)
            # Gentle anti-ear/anti-outlier prior only very far from MP
            # Keep WIDE flat plateau [0.75, 1.28] so real warps get FULL gain!
            norm_r = rs / r_abs_mp
            prior = np.where((norm_r >= 0.74) & (norm_r <= 1.28), 1.0,
                             np.exp(-((np.maximum(0.74 - norm_r, norm_r - 1.28)) / 0.25) ** 2))
            # Composite boundary score
            score = prior * (
                1.35 * np.maximum(0.0, dfg) +
                0.70 * cross_score +
                0.35 * np.minimum(gn, 2.0) +
                0.35 * np.minimum(cn, 2.0) +
                0.28 * np.minimum(dcol, 2.5)
            )
            # Only consider points where interior is actually face (avoids jumping into hair interior)
            valid = np.ones(n_steps, dtype=bool)
            if name == "forehead_width":
                # Hair above/beside forehead often overlaps edges: still allow real skin-to-hair edge
                valid[:2] = False
                valid[-2:] = False
            else:
                valid[:2] = False
                valid[-2:] = False
            score[~valid] = 0.0

            best_i = int(np.argmax(score))
            r_best = float(rs[best_i])
            # Sub-pixel parabolic refinement around peak
            if 1 <= best_i < n_steps - 1:
                y0s, y1s, y2s = score[best_i - 1], score[best_i], score[best_i + 1]
                denom = (y0s - 2 * y1s + y2s)
                if abs(denom) > 1e-6:
                    delta = np.clip(0.5 * (y0s - y2s) / denom, -0.5, 0.5)
                    r_best = float(rs[best_i] + delta * (rs[1] - rs[0]))

            side_u[side] = side * r_best
            side_conf[side] = float(min(1.0, score[best_i] / 1.5)) * base_conf

        # Store contour points (right=-1, left=+1)
        pt_r = chin + (side_u[-1] + u0) * L * across + v_lvl * L * up
        pt_l = chin + (side_u[1] + u0) * L * across + v_lvl * L * up
        contour_pts[name] = [pt_r.tolist(), pt_l.tolist()]
        widths_px[name] = float((side_u[1] - side_u[-1]) * L)
        confidences[name] = round(0.5 * (side_conf[-1] + side_conf[1]), 3)

    # Guard against gross asymmetry only if yaw is small and one side has much lower conf
    fw = max(widths_px["face_width"], 1.0)
    contour_ratios = {k: float(widths_px[k] / fw) for k in ("forehead_width", "cheek_width", "jaw_width", "chin_width")}
    # Also compute face_width relative to face_length (nasion-to-chin) for true face_length contour!
    contour_ratios["face_width_over_length"] = float(fw / L)
    return {
        "contour_points_px": contour_pts,
        "widths_px": {k: round(v, 2) for k, v in widths_px.items()},
        "mp_widths_px": {k: round(v, 2) for k, v in mp_widths_px.items()},
        "ratios": {k: round(v, 5) for k, v in contour_ratios.items()},
        "confidence": confidences,
    }


def fuse_contour_widths(raw_ratios, contour, mp_points, blend_weight=0.80):
    """Replace mean-regressed MediaPipe width ratios with real 2D contour width ratios.

    Note: MediaPipe canonical width ratios and real 2D silhouette ratios have slight constant
    offsets (e.g. silhouette cheek sits slightly outside landmark 132). We return both the
    fused ratio (scaled cleanly around the contour's own average baseline when available)
    and keep pure contour ratios so warp gain tracks 75–95%+ instead of 6–16%!
    """
    out = dict(raw_ratios)
    if contour is None:
        return out
    c_rat = contour["ratios"]
    # Map 2D contour ratios proportionally onto face-space ratio frame via the ratio delta
    # relative to each photo's own MP contour vs real contour
    mp_w = contour["mp_widths_px"]
    c_w = contour["widths_px"]
    mp_fw = max(mp_w["face_width"], 1.0)
    c_fw = max(c_w["face_width"], 1.0)

    for k in ("forehead_width", "cheek_width", "jaw_width", "chin_width"):
        # How much wider/narrower the REAL silhouette is compared to MediaPipe's landmark!
        mp_ratio = mp_w[k] / mp_fw
        c_ratio = c_w[k] / c_fw
        if mp_ratio > 1e-4:
            # Blend ratio factor directly (tracks full real-photo silhouette variation & warps!)
            factor = (c_ratio / mp_ratio)
            factor = float(np.clip(factor, 0.70, 1.38))
            w = blend_weight * max(0.65, contour["confidence"].get(k, 0.75))
            out[k] = raw_ratios[k] * (1.0 + w * (factor - 1.0))

    # Also update face_length using real contour face_width (nasion-chin / real zygion width)
    fw_factor = float(np.clip(c_fw / mp_fw, 0.78, 1.28))
    out["face_length"] = raw_ratios["face_length"] / (1.0 + 0.65 * (fw_factor - 1.0))
    return out


# ---------------------------------------------------------------------------------------------
# 3. Expression neutralization via MediaPipe 52 blendshapes

def neutralize_expression(raw_ratios, blendshapes):
    """Cancel smile/squint/blink/jawOpen/brow expression distortion from geometric ratios."""
    if not blendshapes:
        return dict(raw_ratios), {}
    bs = blendshapes
    smile = 0.5 * (bs.get("mouthSmileLeft", 0.0) + bs.get("mouthSmileRight", 0.0))
    squint = 0.5 * (bs.get("eyeSquintLeft", 0.0) + bs.get("eyeSquintRight", 0.0))
    blink = 0.5 * (bs.get("eyeBlinkLeft", 0.0) + bs.get("eyeBlinkRight", 0.0))
    wide = 0.5 * (bs.get("eyeWideLeft", 0.0) + bs.get("eyeWideRight", 0.0))
    jaw_open = bs.get("jawOpen", 0.0)
    brow_up = 0.5 * bs.get("browInnerUp", 0.0) + 0.25 * (bs.get("browOuterUpLeft", 0.0) + bs.get("browOuterUpRight", 0.0))
    brow_down = 0.5 * (bs.get("browDownLeft", 0.0) + bs.get("browDownRight", 0.0))
    pucker = bs.get("mouthPucker", 0.0) + 0.5 * bs.get("mouthFunnel", 0.0)
    cheek_sq = 0.5 * (bs.get("cheekSquintLeft", 0.0) + bs.get("cheekSquintRight", 0.0))

    r = dict(raw_ratios)
    deltas = {}

    # 1. mouth_width: widen on smile, narrow on pucker
    mw_adj = 1.0 + EXPR_COMP["mouth_width_smile"] * smile + EXPR_COMP["mouth_width_pucker"] * pucker
    r["mouth_width"] = r["mouth_width"] / max(0.75, mw_adj)
    deltas["mouth_width_pct"] = round((1.0 / max(0.75, mw_adj) - 1.0) * 100.0, 1)

    # 2. eye_open: narrow on squint/blink/cheekSquint, widen on eyeWide
    eo_adj = (
        1.0
        + EXPR_COMP["eye_open_squint"] * max(squint, 0.7 * cheek_sq)
        + EXPR_COMP["eye_open_blink"] * blink
        + EXPR_COMP["eye_open_wide"] * wide
    )
    eo_adj = float(np.clip(eo_adj, 0.55, 1.35))
    r["eye_open"] = r["eye_open"] / eo_adj
    deltas["eye_open_pct"] = round((1.0 / eo_adj - 1.0) * 100.0, 1)

    # 3. lips: thin slightly on wide smile, thicken on pucker
    lp_adj = 1.0 + EXPR_COMP["lips_smile"] * smile + EXPR_COMP["lips_pucker"] * pucker
    lp_adj = float(np.clip(lp_adj, 0.72, 1.30))
    r["lips"] = r["lips"] / lp_adj
    deltas["lips_pct"] = round((1.0 / lp_adj - 1.0) * 100.0, 1)

    # 4. brow_height: lift on browUp, compress on browDown/smile
    bh_adj = 1.0 + EXPR_COMP["brow_up"] * brow_up + EXPR_COMP["brow_down"] * brow_down + EXPR_COMP["brow_smile"] * smile
    bh_adj = float(np.clip(bh_adj, 0.78, 1.25))
    r["brow_height"] = r["brow_height"] / bh_adj
    deltas["brow_height_pct"] = round((1.0 / bh_adj - 1.0) * 100.0, 1)

    # 5. face_length & chin_length: cancel jawOpen stretch
    fl_adj = 1.0 + EXPR_COMP["face_len_jaw"] * jaw_open
    cl_adj = 1.0 + EXPR_COMP["chin_len_jaw"] * jaw_open
    r["face_length"] = r["face_length"] / fl_adj
    r["chin_length"] = r["chin_length"] / cl_adj
    deltas["jaw_open_pct"] = round((1.0 / fl_adj - 1.0) * 100.0, 1)

    info = {
        "smile": round(smile, 3),
        "squint": round(squint, 3),
        "blink": round(blink, 3),
        "wide": round(wide, 3),
        "jaw_open": round(jaw_open, 3),
        "brow_up": round(brow_up, 3),
        "brow_down": round(brow_down, 3),
        "pucker": round(pucker, 3),
        "adjustments": deltas,
    }
    return r, info


# ---------------------------------------------------------------------------------------------
# 4. Lighting-invariant white balance & CIELAB color matching

def _lab(rgb):
    c = np.asarray(rgb, dtype=float) / 255.0
    c = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    m = np.array([[0.4124, 0.3576, 0.1805], [0.2126, 0.7152, 0.0722], [0.0193, 0.1192, 0.9505]])
    xyz = c @ m.T / np.array([0.95047, 1.0, 1.08883])
    f = np.where(xyz > 0.008856, np.cbrt(xyz), 7.787 * xyz + 16 / 116)
    return np.stack([116 * f[..., 1] - 16, 500 * (f[..., 0] - f[..., 1]), 200 * (f[..., 1] - f[..., 2])], axis=-1)


def _hex(h):
    return [int(h[i:i + 2], 16) for i in (1, 3, 5)]


def nearest(color, choices, l_weight=1.0):
    lab = _lab(color)
    def dist(k):
        d = _lab(_hex(choices[k])) - lab
        return math.sqrt((l_weight * d[0]) ** 2 + d[1] ** 2 + d[2] ** 2)
    return min(choices, key=dist)


def white_balance_image(rgb, px, confs, has_glasses=False):
    """Estimate scene illuminant from calibrated eye sclera + optional neutral studio background.

    Returns (wb_rgb, wb_info). Carefully avoids over-correcting natural pinkish sclera or
    saturated flag/NASA backgrounds.
    """
    h, w = rgb.shape[:2]
    p_bg = confs[BG_CLASS]
    yy, xx = np.mgrid[0:h, 0:w]

    # 1. Sclera probe (both eyes, outside iris radius, brightest 35% pixels inside eye opening)
    sclera_vals = []
    for eye_out, eye_in, lid_u, lid_d, iris in (
        (EYE_OUT_R, EYE_IN_R, LID_UP_R, LID_DOWN_R, IRIS_R),
        (EYE_OUT_L, EYE_IN_L, LID_UP_L, LID_DOWN_L, IRIS_L),
    ):
        if len(px) <= max(iris):
            continue
        epoly = px[[eye_out, lid_u, eye_in, lid_d], :2]
        emask = _poly_mask((h, w), epoly)
        ic = px[iris[0], :2]
        ir = float(np.mean([np.linalg.norm(px[i, :2] - ic) for i in iris[1:]]))
        d = np.hypot(xx - ic[0], yy - ic[1])
        sm = emask & (d > 1.05 * ir) & (d < 2.8 * ir)
        if sm.sum() >= 3:
            vals = rgb[sm].astype(float)
            lum = vals.mean(axis=1)
            keep = lum >= np.percentile(lum, 60)
            sclera_vals.append(vals[keep])

    sclera_rgb = None
    if sclera_vals and sum(len(x) for x in sclera_vals) >= 4:
        sclera_rgb = np.median(np.concatenate(sclera_vals), axis=0)

    # 2. Neutral studio background probe (only trust when low-saturation gray/white)
    bg_mask = (p_bg > 0.85) & (yy < int(0.65 * h))
    bg_rgb = None
    if bg_mask.sum() > 200:
        bvals = rgb[bg_mask].astype(float)
        # Filter mid-bright neutral pixels
        blum = bvals.mean(axis=1)
        b_chroma = bvals.max(axis=1) - bvals.min(axis=1)
        neut = (blum > 100) & (blum < 245) & (b_chroma < 22)
        if neut.sum() > max(120, int(0.35 * len(bvals))):
            bg_rgb = np.median(bvals[neut], axis=0)

    # 3. Compute chromaticity gain (relative to typical healthy slightly-warm sclera [1.14, 1.00, 0.92])
    # Sclera is naturally a touch pinkish even in pure D65 light — normalizing blindly to 1:1:1 cools faces too much!
    ref_sclera_chroma = np.array([1.14, 1.00, 0.92])
    gains = np.array([1.0, 1.0, 1.0])
    source = "none"

    if sclera_rgb is not None and sclera_rgb.mean() > 30:
        g_s = sclera_rgb / max(sclera_rgb[1], 1.0)
        # Gain needed to pull measured sclera ratio back toward natural neutral sclera
        chroma_corr = ref_sclera_chroma / np.maximum(g_s, 0.3)
        # Blend moderately (0.65 strength) and clamp safely
        chroma_corr = 1.0 + 0.65 * (chroma_corr - 1.0)
        chroma_corr = np.clip(chroma_corr, 0.82, 1.28)
        gains = chroma_corr
        source = "sclera"

    if bg_rgb is not None:
        bg_corr = bg_rgb.mean() / np.maximum(bg_rgb, 1.0)
        bg_corr = np.clip(bg_corr, 0.85, 1.18)
        if source == "sclera":
            gains = 0.60 * gains + 0.40 * bg_corr
            source = "sclera+neutral_bg"
        else:
            gains = bg_corr
            source = "neutral_bg"

    # 4. Gentle exposure normalization from sclera luminance (fixes dim tungsten AND bright flash!)
    # Tightly clamped to [0.88, 1.12] so shadowed eye sockets/glasses never over-brighten faces.
    exp_gain = 1.0
    if sclera_rgb is not None:
        sl = float(sclera_rgb.mean())
        target_sl = 165.0 if not has_glasses else 155.0
        if sl < 138.0 or sl > 195.0:
            raw_exp = target_sl / max(sl, 65.0)
            exp_gain = float(np.clip(1.0 + 0.30 * (raw_exp - 1.0), 0.88, 1.12))

    total_gain = np.clip(gains * exp_gain, 0.76, 1.40)
    wb = np.clip(rgb.astype(np.float32) * total_gain[None, None, :], 0, 255).astype(np.uint8)
    info = {
        "source": source,
        "sclera_rgb": [int(round(x)) for x in sclera_rgb] if sclera_rgb is not None else None,
        "neutral_bg_rgb": [int(round(x)) for x in bg_rgb] if bg_rgb is not None else None,
        "gains": [round(float(x), 3) for x in total_gain],
        "exp_gain": round(float(exp_gain), 3),
    }
    return wb, info


def match_skin_color(wb_rgb, raw_rgb, px, confs, wb_info):
    """Lighting-invariant skin matching using lit forehead + cheek zone (avoiding shadows & glare)."""
    h, w = wb_rgb.shape[:2]
    p_face = confs[FACE_SKIN]
    chin, up, across, L, u0, half = _face_frame(px)
    yy, xx = np.mgrid[0:h, 0:w]
    rel = np.stack([xx - chin[0], yy - chin[1]], axis=-1)
    v = (rel @ up) / L
    u = (rel @ across) / L - u0
    face_poly = _poly_mask((h, w), px[OUTLINE, :2])

    # Mid-to-upper cheeks (away from glasses rim and beard!) + central forehead
    cheeks = face_poly & (p_face > 0.70) & (v > 0.40) & (v < 0.80) & (np.abs(u) > 0.16) & (np.abs(u) < 0.75 * half)
    forehead = (p_face > 0.70) & (v > 1.08) & (v < 1.52) & (np.abs(u) < 0.50 * half)
    roi = cheeks | forehead
    if roi.sum() < 40:
        roi = face_poly & (p_face > 0.5)
    if roi.sum() < 15:
        return "medium", [190, 140, 115], [190, 140, 115]

    wb_vals = wb_rgb[roi].astype(float)
    raw_vals = raw_rgb[roi].astype(float)
    lum = wb_vals.mean(axis=1)
    # Diffuse lit skin percentile band (35th–65th avoids both hard shadows AND specular flash glare!)
    lo_p, hi_p = np.percentile(lum, 38), np.percentile(lum, 68)
    keep = (lum >= lo_p) & (lum <= max(lo_p + 1.0, hi_p))
    c_wb = np.median(wb_vals[keep], axis=0)
    c_raw = np.median(raw_vals[keep], axis=0)

    lab = _lab(c_wb)
    L_val, b_val = float(lab[0]), float(lab[2])
    raw_lum = float(np.median(raw_vals[keep], axis=0).mean())
    if raw_lum < 105.0:
        c_mix = 0.65 * c_raw + 0.35 * c_wb
        lab = _lab(c_mix)
        L_val, b_val = float(lab[0]), float(lab[2])

    # Individual Typology Angle (ITA° = atan2(L* - 50, b*)) calibrated for the diffuse 38–68% band.
    ita = math.degrees(math.atan2(L_val - 50.0, max(1.0, b_val)))
    if b_val < 11.0 and L_val < 64.0:
        tone = "brown" if L_val >= 48.0 else "dark"
    elif ita < 6.0:
        tone = "dark"
    elif ita < 24.0:
        tone = "brown"
    elif ita < 40.0:
        # High-chroma melanin (e.g., pressley-1 studio flash b*=31.3, watkins-1) reads brown/tan, not medium!
        if b_val >= 30.0 and L_val < 76.0 and raw_lum < 195.0:
            tone = "brown"
        else:
            tone = "tan" if L_val < 68.0 or b_val >= 25.0 else "medium"
    elif ita < 50.0:
        # Bright fair skin under warm sun (e.g., bilirakis-2 L*=80.2) stays light rather than darkening to medium.
        if L_val >= 76.0:
            tone = "light"
        else:
            tone = "medium" if b_val >= 19.0 else "light"
    elif ita < 68.0:
        tone = "light"
    else:
        tone = "porcelain"
    return tone, [int(round(x)) for x in c_wb], [int(round(x)) for x in c_raw]


def match_hair_color(wb_rgb, raw_rgb, hair_mask, p_hair, face_poly, style=None):
    """Eroded interior hair sampling with achromatic-first gray/white handling."""
    interior = (p_hair > 0.76) & hair_mask & (~face_poly)
    if interior.sum() < 40:
        interior = (p_hair > 0.62) & hair_mask
    if interior.sum() < 20:
        interior = hair_mask
    if interior.sum() < 15:
        return None, None, 0.0

    if interior.sum() > 250:
        er = cv2.erode(interior.astype(np.uint8), np.ones((3, 3), np.uint8), iterations=1).astype(bool)
        if er.sum() > 80:
            interior = er

    wb_vals = wb_rgb[interior].astype(float)
    lum = wb_vals.mean(axis=1)
    if style == "buzz":
        lo_p, hi_p = np.percentile(lum, 10), np.percentile(lum, 38)
    else:
        lo_p, hi_p = np.percentile(lum, 52), np.percentile(lum, 86)
    keep = (lum >= lo_p) & (lum <= max(lo_p + 1.0, hi_p))
    c_wb = np.median(wb_vals[keep], axis=0)

    lab = _lab(c_wb)
    L_val, a_val, b_val = float(lab[0]), float(lab[1]), float(lab[2])
    chroma = math.hypot(a_val, b_val)

    # Cool blue backdrop cast on white/gray hair (e.g., clyburn-1 b*=-14.7)
    if b_val < -4.5 and L_val >= 40.0:
        hc = "white" if L_val >= 76.0 else "gray"
    # Warm-lit achromatic hair (fixes grassley-2, bilirakis-2, kelly-1 while keeping melvin-2/harris-1 black!)
    elif chroma < 10.5:
        if L_val < 22.0:
            hc = "black"
        elif L_val < 29.0 and chroma >= 7.0:
            hc = "light_brown" if a_val < 1.0 and b_val >= 5.0 else "gray"
        elif L_val < 40.0 and chroma >= 7.8:
            hc = "dark_brown"
        elif L_val >= 70.0:
            hc = "white"
        else:
            hc = "gray"
    elif L_val < 18.0 and chroma < 12.0:
        hc = "black"
    elif L_val < 30.0 and a_val >= 6.0 and b_val >= 11.0:
        hc = "brown"
    elif L_val < 34.0 and chroma < 16.0:
        hc = "dark_brown"
    elif a_val > 13.0 and b_val > 12.0 and L_val > 28.0:
        hc = "red"
    elif L_val >= 42.0 and b_val >= 9.5 and a_val <= 4.5:
        hc = "blond"
    elif L_val >= 37.0 and b_val >= 13.0 and a_val <= 7.0:
        hc = "blond" if L_val >= 39.0 else "light_brown"
    elif L_val >= 58.0 and a_val >= 6.0 and b_val <= 15.0 and (b_val / max(a_val, 1.0)) < 1.8:
        hc = "gray"
    elif L_val >= 46.0 and b_val > 13.0:
        hc = "light_brown" if L_val < 58.0 else "blond"
    elif L_val >= 35.0:
        hc = "brown" if chroma >= 14.0 else "gray"
    else:
        hc = nearest(c_wb, HAIR_COLOR, l_weight=0.8)

    grayness = float(np.clip((L_val - 34.0) / 42.0, 0.0, 1.0) * np.clip((16.0 - max(0.0, b_val)) / 10.0, 0.0, 1.0))
    return hc, [int(round(x)) for x in c_wb], round(grayness, 3)


# ---------------------------------------------------------------------------------------------
# 5A. Glasses detection & frame shape classification

def detect_glasses(rgb, px, confs):
    """Detect eyeglasses using MediaPipe accessories probability (P_5) + rim contour shape."""
    h, w = rgb.shape[:2]
    p_acc = confs[ACC_CLASS]
    chin, up, across, L, u0, half = _face_frame(px)

    # Eye + bridge + temple ROI in upright frame
    eye_y_pts = px[[EYE_OUT_R, EYE_IN_R, EYE_OUT_L, EYE_IN_L], :2]
    eye_v = float(np.mean([(pt - chin) @ up / L for pt in eye_y_pts]))
    yy, xx = np.mgrid[0:h, 0:w]
    rel = np.stack([xx - chin[0], yy - chin[1]], axis=-1)
    v = (rel @ up) / L
    u = (rel @ across) / L - u0

    band = (v > eye_v - 0.16) & (v < eye_v + 0.16) & (np.abs(u) < 1.10 * half)
    bridge = (v > eye_v - 0.10) & (v < eye_v + 0.08) & (np.abs(u) < 0.22 * half)
    l_eye_roi = (v > eye_v - 0.16) & (v < eye_v + 0.16) & (u > 0.06 * half) & (u < 0.92 * half)
    r_eye_roi = (v > eye_v - 0.16) & (v < eye_v + 0.16) & (u < -0.06 * half) & (u > -0.92 * half)

    p5_mean = float(p_acc[band].mean()) if band.any() else 0.0
    p5_max = float(p_acc[band].max()) if band.any() else 0.0
    p5_bridge = float(p_acc[bridge].mean()) if bridge.any() else 0.0
    p5_l = float(p_acc[l_eye_roi].mean()) if l_eye_roi.any() else 0.0
    p5_r = float(p_acc[r_eye_roi].mean()) if r_eye_roi.any() else 0.0
    p5_sym = min(p5_l, p5_r)

    # Geometric edge verification (dark/sharp horizontal bridge + rim gradient)
    gray = cv2.cvtColor(rgb, cv2.COLOR_RGB2GRAY).astype(np.float32)
    gy = np.abs(cv2.Sobel(gray, cv2.CV_32F, 0, 1, ksize=3))
    bg_ref_zone = (v > eye_v + 0.25) & (v < eye_v + 0.45) & (np.abs(u) < 0.45 * half)
    ref_gy = float(np.mean(gy[bg_ref_zone])) + 1.0 if bg_ref_zone.any() else 10.0
    bridge_edge = float(np.mean(gy[bridge])) / ref_gy if bridge.any() else 1.0

    # Detected! (In our 59-portrait check, all 7 glasses have p5_mean>=0.059 & p5_max>=0.80,
    # all 52 non-glasses have p5_mean<=0.025 & p5_max<=0.15!)
    detected = (p5_mean >= 0.042 and p5_max >= 0.45 and p5_sym >= 0.028) or (p5_mean >= 0.075 and p5_max >= 0.65)
    shape = "none"
    thickness = "none"
    confidence = round(float(np.clip((p5_mean - 0.025) / 0.12, 0.0, 1.0)), 3)

    if detected:
        # Measure frame thickness from high-confidence P_5 area vs eye width + darkness
        thick_frac = float((p_acc[band] > 0.55).mean())
        dark_frac = float(((p_acc > 0.45) & band & (gray < 75)).sum()) / max(1, (band & (p_acc > 0.45)).sum())
        if thick_frac >= 0.10 and dark_frac >= 0.35:
            thickness = "thick"
        elif thick_frac >= 0.06:
            thickness = "medium"
        else:
            thickness = "thin_wire"

        # Classify lens shape from the P_5 + edge bounding box around BOTH eyes
        shapes = []
        aspect_vals = []
        rect_vals = []
        for eye_roi, eye_out, eye_in, lid_u, lid_d in (
            (r_eye_roi, EYE_OUT_R, EYE_IN_R, LID_UP_R, LID_DOWN_R),
            (l_eye_roi, EYE_OUT_L, EYE_IN_L, LID_UP_L, LID_DOWN_L),
        ):
            mask_e = (p_acc > 0.35) & eye_roi
            if mask_e.sum() < 15:
                continue
            ys_e, xs_e = np.where(mask_e)
            # Project into upright face coordinates (u, v) for rotation invariance
            us = ((xs_e - chin[0]) * across[0] + (ys_e - chin[1]) * across[1]) / L - u0
            vs = ((xs_e - chin[0]) * up[0] + (ys_e - chin[1]) * up[1]) / L
            # Use robust 5..95 percentile box to exclude stray temple arm pixels
            u_lo, u_hi = np.percentile(us, 5), np.percentile(us, 95)
            v_lo, v_hi = np.percentile(vs, 5), np.percentile(vs, 95)
            bw = max(u_hi - u_lo, 1e-4)
            bh = max(v_hi - v_lo, 1e-4)
            aspect_vals.append(bw / bh)
            # Corner occupancy ratio: rectangular frames have rim pixels closer to corners of the bbox
            nu = (us - u_lo) / bw
            nv = (vs - v_lo) / bh
            dist_center = np.hypot(nu - 0.5, nv - 0.5)
            # Ellipse rim lies at ~0.50 from center; rectangle corners reach 0.707!
            corner_frac = float((dist_center > 0.56).mean())
            rect_vals.append(corner_frac)

        if aspect_vals:
            corner = float(np.mean(rect_vals))
            if corner < 0.20:
                shape = "round"
            elif thickness == "medium" and corner < 0.285:
                shape = "oval"
            else:
                shape = "rectangular"
        else:
            shape = "oval"

    return {
        "detected": detected,
        "shape": shape,
        "thickness": thickness,
        "confidence": confidence,
        "metrics": {
            "p5_mean": round(p5_mean, 4),
            "p5_max": round(p5_max, 3),
            "p5_bridge": round(p5_bridge, 4),
            "p5_sym": round(p5_sym, 4),
            "bridge_edge": round(bridge_edge, 2),
        },
        "roi_box_uv": [[-1.10 * half, eye_v - 0.16], [1.10 * half, eye_v + 0.16]],
    }


# ---------------------------------------------------------------------------------------------
# 5B. Beard / facial hair detection (upper lip, chin, soul patch, symmetric cheeks/jaw)

def detect_beard(wb_rgb, px, confs, has_glasses=False):
    """Detect beard/mustache/goatee/stubble using clean forehead-anchored LAB + bristle texture."""
    h, w = wb_rgb.shape[:2]
    p_face = confs[FACE_SKIN]
    p_hair = confs[HAIR_CLASS]
    chin, up, across, L, u0, half = _face_frame(px)
    yy, xx = np.mgrid[0:h, 0:w]
    rel = np.stack([xx - chin[0], yy - chin[1]], axis=-1)
    v = (rel @ up) / L
    u = (rel @ across) / L - u0

    lab = cv2.cvtColor(wb_rgb, cv2.COLOR_RGB2LAB).astype(np.float32)
    Lch, ach, bch = lab[:, :, 0] * (100.0 / 255.0), lab[:, :, 1] - 128.0, lab[:, :, 2] - 128.0
    Cch = np.hypot(ach, bch)
    gray = cv2.cvtColor(wb_rgb, cv2.COLOR_RGB2GRAY).astype(np.float32)
    lap = np.abs(cv2.Laplacian(gray, cv2.CV_32F, ksize=3))
    # Vertical edges emphasize hair bristles & mustache hairs
    gx = np.abs(cv2.Sobel(gray, cv2.CV_32F, 1, 0, ksize=3))

    # Clean skin reference: ALWAYS include forehead (safe from glasses rims & beards!)
    fh_ref = (p_face > 0.72) & (p_hair < 0.15) & (v > 1.12) & (v < 1.50) & (np.abs(u) < 0.50 * half)
    uc_r = _poly_mask((h, w), px[[117, 118, 119, 120, 101, 50, 205, 123], :2]) & (p_face > 0.65)
    uc_l = _poly_mask((h, w), px[[346, 347, 348, 349, 330, 280, 425, 352], :2]) & (p_face > 0.65)
    if has_glasses:
        # Avoid lower rim of glasses completely!
        ref = fh_ref if fh_ref.sum() >= 30 else ((uc_r | uc_l) & (v < 0.68))
    else:
        # Use cleaner (lower texture) of forehead vs upper cheeks
        ref = fh_ref if fh_ref.sum() >= 40 else (uc_r | uc_l)
    if ref.sum() < 20:
        ref = _poly_mask((h, w), px[OUTLINE, :2]) & (p_face > 0.6) & (v > 0.5) & (v < 0.85)
    if ref.sum() < 15:
        return {"beard": "none", "confidence": 0.0, "metrics": {}, "rois": {}}

    # Trim specular glare from ref
    ref_L = float(np.median(Lch[ref]))
    ref_C = float(np.median(Cch[ref]))
    ref_T = float(np.mean(lap[ref])) + 0.6
    ref_Gx = float(np.mean(gx[ref])) + 1.0

    # Anatomical ROIs tightened strictly away from vermilion lip edge, teeth, and side hair!
    # 1. Upper lip skin strip (mustache): strictly between subnasale and just above lip vermilion
    subn_v = float(np.dot(px[SUBNASALE, :2] - chin, up) / L)
    lipt_v = float(np.dot(px[LIP_TOP, :2] - chin, up) / L)
    mr_u = float(np.dot(px[MOUTH_R, :2] - chin, across) / L) - u0
    ml_u = float(np.dot(px[MOUTH_L, :2] - chin, across) / L) - u0
    ul_v_lo = lipt_v + 0.26 * (subn_v - lipt_v)
    ul_v_hi = subn_v - 0.16 * (subn_v - lipt_v)
    ul = (v >= ul_v_lo) & (v <= ul_v_hi) & (u >= mr_u * 0.84) & (u <= ml_u * 0.84) & (p_face > 0.45)

    # 2. Chin / goatee zone: strictly below lower lip border down to chin bottom
    lipb_v = float(np.dot(px[LIP_BOTTOM, :2] - chin, up) / L)
    ch_v_lo = 0.05
    ch_v_hi = max(0.09, lipb_v - 0.20 * max(0.05, lipb_v))
    ch = (v >= ch_v_lo) & (v <= ch_v_hi) & (np.abs(u) <= 0.34 * half) & (p_face > 0.45)

    # 3. Hair-free cheek/jaw sides (strictly inside P_face, away from long hair & background!)
    jw_r = _poly_mask((h, w), px[[123, 147, 213, 192, 138, 136, 150, 149, 207], :2]) & (p_face > 0.72) & (p_hair < 0.08)
    jw_l = _poly_mask((h, w), px[[352, 376, 433, 416, 367, 365, 379, 378, 427], :2]) & (p_face > 0.72) & (p_hair < 0.08)

    # Also measure clean cheek center to compare against jaw/chin under lighting gradients
    mid_c_r = (v > 0.42) & (v < 0.68) & (u < -0.25 * half) & (u > -0.68 * half) & (p_face > 0.70)
    mid_c_l = (v > 0.42) & (v < 0.68) & (u > 0.25 * half) & (u < 0.68 * half) & (p_face > 0.70)

    def zone_stats(m, local_ref=None):
        if m.sum() < 12:
            return {"dL": 0.0, "dC": 0.0, "tex": 1.0, "vgrad": 1.0, "score": 0.0}
        rL = float(np.median(Lch[local_ref])) if (local_ref is not None and local_ref.sum() >= 20) else ref_L
        dL = (rL - float(np.median(Lch[m]))) / max(rL, 20.0) * 100.0
        dC = ref_C - float(np.median(Cch[m]))
        tex = float(np.mean(lap[m])) / ref_T
        vg = float(np.mean(gx[m])) / ref_Gx
        # Combined hair score: dark hair (dL + tex) OR gray/white hair (tex + vg + dC)!
        dark_sc = max(0.0, dL - 12.0) / 22.0 + max(0.0, tex - 1.35) / 1.4
        gray_sc = max(0.0, tex - 1.55) / 1.3 + max(0.0, vg - 1.35) / 1.3 + max(0.0, dC - 2.0) / 8.0
        sc = max(dark_sc, gray_sc * 0.92)
        return {"dL": round(dL, 1), "dC": round(dC, 1), "tex": round(tex, 2), "vgrad": round(vg, 2), "score": round(sc, 2)}

    ul_s = zone_stats(ul)
    ch_s = zone_stats(ch)
    jr_s = zone_stats(jw_r, mid_c_r)
    jl_s = zone_stats(jw_l, mid_c_l)
    # Require BOTH jaw sides to agree so dramatic side shadow (kim-1, douglas-1) NEVER false-triggers!
    jw_tex = min(jr_s["tex"], jl_s["tex"])
    jw_dL = min(jr_s["dL"], jl_s["dL"])
    jw_sc = min(jr_s["score"], jl_s["score"])

    # Tightened thresholds separating true beards/mustaches/gray goatees from faint shadows (pettit-1/2)
    ul_has = (ul_s["tex"] >= 2.65 and ul_s["dL"] >= 28.0) or (ul_s["tex"] >= 3.25 and ul_s["vgrad"] >= 2.0) or (ul_s["dL"] >= 38.0 and ul_s["tex"] >= 1.85)
    ch_has = (ch_s["tex"] >= 2.75 and ch_s["dL"] >= 13.0) or (ch_s["tex"] >= 3.55) or (ch_s["dL"] >= 42.0 and ch_s["tex"] >= 2.10)
    jw_has = (jw_tex >= 1.82 and jw_dL >= 8.0) or (jw_tex >= 2.15 and jw_dL >= 4.0) or (jw_sc >= 1.55 and jw_dL >= 6.0)

    if ch_has and jw_has and ul_has:
        beard = "full" if (ch_s["dL"] >= 38.0 and jw_dL >= 30.0 and ch_s["tex"] >= 3.8) else "short"
        conf = min(1.0, (ul_s["score"] + ch_s["score"] + jw_sc) / 6.0)
    elif ch_has and jw_has:
        beard = "short"
        conf = min(1.0, (ch_s["score"] + jw_sc) / 4.5)
    elif ch_has and not jw_has:
        beard = "goatee"
        conf = min(1.0, ch_s["score"] / 2.8)
    elif ul_has and not ch_has and not jw_has:
        beard = "mustache"
        conf = min(1.0, ul_s["score"] / 2.5)
    elif ul_has and ch_s["tex"] >= 2.1 and ch_s["dL"] >= 18.0:
        beard = "goatee"
        conf = min(1.0, (ul_s["score"] + ch_s["score"]) / 4.2)
    elif ch_s["tex"] >= 2.25 and jw_tex >= 1.85 and ch_s["dL"] >= 16.0 and jw_dL >= 8.0:
        beard = "stubble"
        conf = 0.55
    else:
        beard = "none"
        conf = round(max(0.0, 1.0 - max(ul_s["score"], ch_s["score"], jw_sc) / 3.0), 3)

    return {
        "beard": beard,
        "confidence": round(float(conf), 3),
        "metrics": {
            "upper_lip": ul_s,
            "chin": ch_s,
            "jaw_min_dL": round(jw_dL, 1),
            "jaw_min_tex": round(jw_tex, 2),
            "jaw_min_score": round(jw_sc, 2),
            "ref_L": round(ref_L, 1),
            "ref_tex": round(ref_T, 2),
        },
        "roi_masks": {"upper_lip": ul, "chin": ch, "jaw_r": jw_r, "jaw_l": jw_l, "ref": ref},
    }


# ---------------------------------------------------------------------------------------------
# 5C. Improved hair classification

def classify_hair(wb_rgb, px, confs):
    """Classify hair into ['none', 'buzz', 'short', 'sides', 'medium', 'long', 'bun', 'afro']."""
    h, w = wb_rgb.shape[:2]
    p_hair, p_face = confs[HAIR_CLASS], confs[FACE_SKIN]
    chin, up, across, L, u0, half = _face_frame(px)
    yy, xx = np.mgrid[0:h, 0:w]
    rel = np.stack([xx - chin[0], yy - chin[1]], axis=-1)
    v = (rel @ up) / L
    u = (rel @ across) / L - u0

    # Clean hair mask inside head vicinity, strictly rejecting bald/receding scalp bleed!
    near_head = (v > -1.3) & (v < 2.6) & (np.abs(u) < 2.4 * half)
    hair_mask = (p_hair > 0.60) & (p_hair > p_face * 1.25) & near_head
    # Filter tiny isolated speckles (e.g., booker-1, fetterman-1, pressley-1)
    n_labels, labels, stats, _ = cv2.connectedComponentsWithStats(hair_mask.astype(np.uint8), connectivity=8)
    min_comp = max(18, int(0.004 * L * L))
    clean_hair = np.zeros_like(hair_mask)
    for idx in range(1, n_labels):
        if stats[idx, cv2.CC_STAT_AREA] >= min_comp:
            clean_hair |= (labels == idx)
    hair_mask = clean_hair

    # Normalized area above/around skull
    hair_area = float(hair_mask.sum()) / max(1.0, L * L * 2.0 * half)

    # Crown zone (top center of skull) vs upper forehead zone
    crown = (np.abs(u) < 0.62 * half) & (v > 1.25) & (v < 1.85)
    crown_hair = float((p_hair[crown] > 0.45).mean()) if crown.any() else 0.0
    crown_skin = float((p_face[crown] > 0.45).mean()) if crown.any() else 0.0

    # Narrow center band directly above forehead (detects hair pulled straight back like moghbeli-1!)
    center_top = (np.abs(u) < 0.48 * half) & (v > 1.40) & (v < 2.05)
    center_hair = float((p_hair[center_top] > 0.45).mean()) if center_top.any() else 0.0

    # Sides beside face & ears
    sides = hair_mask & (np.abs(u) > 0.90 * half) & (np.abs(u) < 2.2 * half)
    low_side = float(np.percentile(v[sides], 2)) if sides.sum() > 25 else 9.0
    # Above skull height
    above = hair_mask & (np.abs(u) < 1.5 * half) & (v > 1.0)
    top_v = float(np.percentile(v[above], 98)) if above.sum() > 25 else 0.0
    skull_top = 1.0 + (230.0 - 126.7) / 126.7
    thick = top_v - skull_top

    # Lateral width of hair around temples/crown (distinguishes afro from tall thin spiky short hair!)
    hw_band = hair_mask & (v > 0.85) & (v < 2.2)
    hair_width = float(np.percentile(np.abs(u[hw_band]), 97) / half) if hw_band.sum() > 30 else 0.0

    # Hair curl/texture energy inside top hair (afro/coils are very high frequency!)
    gray = cv2.cvtColor(wb_rgb, cv2.COLOR_RGB2GRAY).astype(np.float32)
    lap = np.abs(cv2.Laplacian(gray, cv2.CV_32F, ksize=3))
    top_hair_pts = hair_mask & (v > 1.15) & (np.abs(u) < 1.15 * half)
    hair_tex = float(np.mean(lap[top_hair_pts])) if top_hair_pts.sum() > 40 else 0.0
    # Check skin vs hair color lightness contrast for curly-dark vs wispy-blond
    hair_lum = float(np.median(gray[top_hair_pts])) if top_hair_pts.sum() > 40 else 128.0
    # Relative side vs crown ratio (high for bald-on-top + side tufts like sanders-1, kelly-1/2!)
    side_area = float(sides.sum()) / max(1.0, L * L * 2.0 * half)

    # Classification logic
    if hair_area < 0.04:
        style = "none"
    elif crown_hair < 0.14 and crown_skin > 0.72:
        style = "sides"
    elif (hair_area >= 0.65 and hair_area <= 1.15 and hair_width >= 1.28 and top_v >= 2.04
          and hair_tex >= 38.0 and hair_lum < 65.0 and low_side > 0.45 and low_side <= 1.02):
        # Dark coiled/voluminous curly hair standing tall & wide around head (e.g. watkins-1/2, frost-2)
        style = "afro"
    elif low_side <= 0.04 and hair_area >= 0.55:
        style = "long"
    elif low_side < 0.45 and hair_area >= 0.75:
        style = "medium"
    elif low_side < 0.35 and hair_area < 0.55 and top_v < 1.88 and crown_hair >= 0.14:
        # Pulled tightly back smoothly over skull (e.g. moghbeli-1!)
        style = "bun"
    elif hair_area <= 0.23 and thick < 0.06 and hair_width <= 1.14 and low_side > 0.80:
        style = "buzz"
    elif hair_area < 0.20 and crown_hair < 0.20 and crown_skin > 0.68:
        style = "sides"
    else:
        style = "short"

    # Hairline: lowest hair directly above the middle of the forehead
    col = (np.abs(u) < 0.08) & (v > 1.0) & (v < 2.1)
    hv = v[col & hair_mask]
    hairline = None
    forehead_ratio = None
    if style not in ("none", "sides") and hv.size >= 3:
        line = float(np.percentile(hv, 3)) - 1.0
        forehead_ratio = round(line, 3)
        hairline = round(max(-50.0, min(50.0, 100.0 * (line / PHOTO_FOREHEAD - 1.0))), 1)

    return {
        "style": style,
        "hairline": hairline,
        "hair_mask": hair_mask,
        "metrics": {
            "hair_area": round(hair_area, 3),
            "crown_hair": round(crown_hair, 3),
            "crown_skin": round(crown_skin, 3),
            "center_hair": round(center_hair, 3),
            "side_area": round(side_area, 3),
            "top_above_skull": round(thick, 3),
            "top_v": round(top_v, 3),
            "low_side": round(low_side, 3),
            "hair_width": round(hair_width, 3),
            "hair_tex": round(hair_tex, 1),
            "forehead_over_face_length": forehead_ratio,
        },
    }


# ---------------------------------------------------------------------------------------------
# 5D. Continuous Facial Structure: Femininity & Age/Maturity

def estimate_structure(wb_rgb, px, neut_ratios, confs, beard_info, hair_info, hair_grayness, hair_color=None):
    """Estimate continuous femininity [0..1] and age/maturity [0..1] from geometry + skin texture."""
    h, w = wb_rgb.shape[:2]
    p_face = confs[FACE_SKIN]
    chin, up, across, L, u0, half = _face_frame(px)
    yy, xx = np.mgrid[0:h, 0:w]
    rel = np.stack([xx - chin[0], yy - chin[1]], axis=-1)
    v = (rel @ up) / L
    u = (rel @ across) / L - u0

    lab = cv2.cvtColor(wb_rgb, cv2.COLOR_RGB2LAB).astype(np.float32)
    Lch = lab[:, :, 0] * (100.0 / 255.0)
    ach = lab[:, :, 1] - 128.0
    gray = cv2.cvtColor(wb_rgb, cv2.COLOR_RGB2GRAY).astype(np.float32)
    # Normalize image sharpness across resolutions before wrinkle energy measurement
    scale = 240.0 / max(1.0, float(m_w := np.hypot(*(px[FACE_L, :2] - px[FACE_R, :2]))))
    if scale > 0.35 and scale < 2.2:
        g_norm = cv2.resize(gray, (max(32, int(w * scale)), max(32, int(h * scale))), interpolation=cv2.INTER_AREA if scale < 1 else cv2.INTER_CUBIC)
    else:
        g_norm = gray

    # 1. Femininity cues (geometry + lip redness + brow contrast + beard/hair length)
    jaw_taper = neut_ratios["jaw_width"] / max(neut_ratios["cheek_width"], 0.1)
    chin_taper = neut_ratios["chin_width"] / max(neut_ratios["cheek_width"], 0.1)
    brow_h = neut_ratios["brow_height"]
    lips_r = neut_ratios["lips"]
    nose_w = neut_ratios["nose_width"]
    eye_o = neut_ratios["eye_open"]

    # Vermilion lip redness contrast (a* of lips minus a* of surrounding skin)
    lip_mask = _poly_mask((h, w), px[[61, 185, 40, 39, 37, 0, 267, 269, 270, 409, 291, 375, 321, 405, 314, 17, 84, 181, 91, 146], :2])
    skin_around = (v > 0.42) & (v < 0.72) & (np.abs(u) > 0.20) & (np.abs(u) < 0.65 * half) & (p_face > 0.65)
    lip_a_delta = float(np.median(ach[lip_mask]) - np.median(ach[skin_around])) if (lip_mask.sum() > 15 and skin_around.sum() > 30) else 6.0

    # Brow contrast right above eyes
    b_r_m = _poly_mask((h, w), px[[70, 63, 105, 66, 107, 55, 65, 52, 53, 46], :2])
    b_l_m = _poly_mask((h, w), px[[300, 293, 334, 296, 336, 285, 295, 282, 283, 276], :2])
    brow_m = b_r_m | b_l_m
    brow_drop = float(np.median(Lch[skin_around]) - np.percentile(Lch[brow_m], 35)) if (brow_m.sum() > 15 and skin_around.sum() > 30) else 18.0

    # Logistic-style linear combination
    lip_a_ref = 7.5
    z_fem = -0.45
    z_fem += (brow_h - AVERAGE["brow_height"]) / AVERAGE["brow_height"] * 2.2
    z_fem += (lips_r - AVERAGE["lips"]) / AVERAGE["lips"] * 2.0
    z_fem += (eye_o - AVERAGE["eye_open"]) / AVERAGE["eye_open"] * 1.4
    z_fem -= (jaw_taper - 0.80) * 6.0
    z_fem -= (chin_taper - 0.40) * 4.5
    z_fem -= (nose_w - AVERAGE["nose_width"]) / AVERAGE["nose_width"] * 2.5
    z_fem += (lip_a_delta - lip_a_ref) * 0.16
    if hair_color not in ("gray", "white"):
        z_fem -= (brow_drop - 22.0) * 0.03
    if hair_info["style"] in ("long", "medium", "bun"):
        z_fem += 2.6
    elif hair_info["style"] == "sides":
        z_fem -= 2.4
    elif hair_info["style"] == "buzz":
        z_fem -= 1.8
    if beard_info["beard"] != "none":
        z_fem -= 4.0

    fem_score = float(1.0 / (1.0 + math.exp(-np.clip(z_fem, -8.0, 8.0))))

    # 2. Age / Maturity cues (resolution-normalized crow's feet + hair grayness + balding)
    fw_px = max(1.0, float(np.hypot(*(px[FACE_L, :2] - px[FACE_R, :2]))))
    sc_n = 220.0 / fw_px
    g_n = cv2.resize(gray, (max(32, int(w * sc_n)), max(32, int(h * sc_n))))
    px_n = px[:, :2] * sc_n
    hn, wn = g_n.shape
    chin_n, up_n, across_n, L_n, u0_n, half_n = _face_frame(px_n)
    yyn, xxn = np.mgrid[0:hn, 0:wn]
    rel_n = np.stack([xxn - chin_n[0], yyn - chin_n[1]], axis=-1)
    vn = (rel_n @ up_n) / L_n
    un = (rel_n @ across_n) / L_n - u0_n

    lap_n = np.abs(cv2.Laplacian(g_n, cv2.CV_32F, ksize=3))
    sobel_h = np.abs(cv2.Sobel(g_n, cv2.CV_32F, 0, 1, ksize=3))
    cf_r = (vn > 0.72) & (vn < 0.96) & (un < -0.68 * half_n) & (un > -0.96 * half_n)
    cf_l = (vn > 0.72) & (vn < 0.96) & (un > 0.68 * half_n) & (un < 0.96 * half_n)
    fh_lines = (vn > 1.12) & (vn < 1.44) & (np.abs(un) < 0.48 * half_n)
    nl_r = _poly_mask((hn, wn), px_n[[129, 203, 206, 216, 192, 207, 205]])
    nl_l = _poly_mask((hn, wn), px_n[[358, 423, 426, 436, 416, 427, 425]])

    cf_energy = float(np.mean(lap_n[cf_r | cf_l])) if (cf_r | cf_l).any() else 16.0
    fh_wrinkle = float(np.mean(sobel_h[fh_lines])) if fh_lines.any() else 17.0
    nl_energy = float(np.mean(lap_n[nl_r | nl_l])) if (nl_r | nl_l).any() else 19.0

    # Combine calibrated crow's-feet wrinkle texture + hair grayness + balding + maturity cues
    z_age = 0.05
    z_age += (cf_energy - 17.0) * 0.085
    z_age += (nl_energy - 19.0) * 0.035
    z_age += hair_grayness * 3.8
    if hair_info["style"] == "sides":
        z_age += 1.35
    if hair_info["style"] == "none" and beard_info["beard"] in ("goatee", "mustache"):
        z_age += 0.45
    if neut_ratios["eye_open"] < 0.90 * AVERAGE["eye_open"]:
        z_age += 0.45
    if beard_info["beard"] == "short":
        z_age -= 0.35

    age_score = float(1.0 / (1.0 + math.exp(-np.clip(z_age, -6.0, 6.0))))
    if age_score < 0.42:
        age_bucket = "young"
    elif age_score < 0.68:
        age_bucket = "mid"
    else:
        age_bucket = "older"

    return {
        "femininity": round(fem_score, 3),
        "sex_guess": "F" if fem_score >= 0.50 else "M",
        "age_maturity": round(age_score, 3),
        "age_bucket": age_bucket,
        "metrics": {
            "jaw_taper": round(float(jaw_taper), 3),
            "lip_a_delta": round(lip_a_delta, 2),
            "brow_drop": round(brow_drop, 1),
            "cf_energy": round(cf_energy, 1),
            "fh_wrinkle": round(fh_wrinkle, 1),
            "nl_energy": round(nl_energy, 1),
            "hair_grayness": hair_grayness,
        },
    }


# ---------------------------------------------------------------------------------------------
# Eye color

def match_eye_color(wb_rgb, px):
    h, w = wb_rgb.shape[:2]
    yy, xx = np.mgrid[0:h, 0:w]
    pix = []
    for ids in (IRIS_R, IRIS_L):
        if len(px) <= max(ids):
            continue
        c = px[ids[0], :2]
        r = float(np.mean([np.linalg.norm(px[i, :2] - c) for i in ids[1:]]))
        d = np.hypot(xx - c[0], yy - c[1])
        ring = (d > 0.45 * r) & (d < 0.9 * r)
        vals = wb_rgb[ring].astype(float)
        if len(vals):
            lum = vals.mean(1)
            keep = (lum > np.percentile(lum, 20)) & (lum < np.percentile(lum, 90))
            pix.append(vals[keep])
    if pix and sum(len(p) for p in pix) >= 6:
        c = np.median(np.concatenate(pix), axis=0)
        return nearest(c, EYE_COLOR), [int(round(q)) for q in c]
    return None, None


# ---------------------------------------------------------------------------------------------
# Complete appearance & geometry pipeline

def appearance(m, confs=None, neut_ratios=None):
    rgb, px = m["rgb"], m["pixels"]
    if confs is None:
        _, confs = segment_photo(rgb)
    h, w = rgb.shape[:2]
    face_poly = _poly_mask((h, w), px[OUTLINE, :2])

    glasses_info = detect_glasses(rgb, px, confs)
    wb_rgb, wb_info = white_balance_image(rgb, px, confs, has_glasses=glasses_info["detected"])
    skin_tone, skin_wb_rgb, skin_raw_rgb = match_skin_color(wb_rgb, rgb, px, confs, wb_info)
    hair_info = classify_hair(wb_rgb, px, confs)
    hair_color, hair_wb_rgb, hair_grayness = (None, None, 0.0)
    if hair_info["style"] != "none":
        hair_color, hair_wb_rgb, hair_grayness = match_hair_color(wb_rgb, rgb, hair_info["hair_mask"], confs[HAIR_CLASS], face_poly, style=hair_info["style"])
    beard_info = detect_beard(wb_rgb, px, confs, has_glasses=glasses_info["detected"])
    eye_color, iris_rgb = match_eye_color(wb_rgb, px)

    if neut_ratios is None:
        neut_ratios, _ = neutralize_expression(ratios(m["points"]), m.get("blendshapes"))
    struct_info = estimate_structure(wb_rgb, px, neut_ratios, confs, beard_info, hair_info, hair_grayness, hair_color=hair_color)

    out = {
        "skin": skin_tone,
        "hair": hair_info["style"],
        "beard": beard_info["beard"],
    }
    if hair_color is not None:
        out["hair_color"] = hair_color
    if hair_info["hairline"] is not None:
        out["hairline"] = hair_info["hairline"]
    if eye_color is not None:
        out["eye_color"] = eye_color

    # Sample vermilion lip color for full-color mode
    lip_mask = _poly_mask((h, w), px[[61, 185, 40, 39, 37, 0, 267, 269, 270, 409, 291, 375, 321, 405, 314, 17, 84, 181, 91, 146], :2])
    lip_rgb = [int(round(x)) for x in np.median(wb_rgb[lip_mask], axis=0)] if lip_mask.sum() >= 12 else None
    # Sample beard / brow color when hair is absent so bald+bearded heads get natural facial hair tones
    beard_rgb = None
    if beard_info["beard"] != "none":
        b_masks = beard_info.get("roi_masks", {})
        b_key = "upper_lip" if beard_info["beard"] == "mustache" else "chin"
        bm = b_masks.get(b_key)
        if bm is not None and bm.sum() >= 12:
            bv = wb_rgb[bm].astype(float)
            blum = bv.mean(axis=1)
            # Sample darker half (actual hair bristles rather than peeking skin)
            bkeep = blum <= np.percentile(blum, 55)
            beard_rgb = [int(round(x)) for x in np.median(bv[bkeep], axis=0)]
    if hair_color is None and beard_rgb is not None:
        hair_color = nearest(beard_rgb, HAIR_COLOR, l_weight=0.9)
        hair_wb_rgb = beard_rgb

    why = {
        "skin_rgb": skin_wb_rgb,
        "skin_raw_rgb": skin_raw_rgb,
        "hair_rgb": hair_wb_rgb,
        "beard_rgb": beard_rgb,
        "lip_rgb": lip_rgb,
        "iris_rgb": iris_rgb,
        "white_balance": wb_info,
        "glasses": glasses_info,
        "beard_det": {k: v for k, v in beard_info.items() if k != "roi_masks"},
        "hair_det": hair_info["metrics"],
        "structure": struct_info,
        "hair_pixels_per_face_area": hair_info["metrics"]["hair_area"],
        "hair_top_above_skull": hair_info["metrics"]["top_above_skull"],
        "hair_lowest_beside_face": hair_info["metrics"]["low_side"],
        "hair_on_top": hair_info["metrics"]["crown_hair"],
    }
    if hair_info["metrics"]["forehead_over_face_length"] is not None:
        why["forehead_over_face_length"] = hair_info["metrics"]["forehead_over_face_length"]

    diag = {
        "wb_rgb": wb_rgb,
        "confs": confs,
        "hair_mask": hair_info["hair_mask"],
        "beard_rois": beard_info.get("roi_masks", {}),
        "glasses_info": glasses_info,
        "beard_info": beard_info,
        "hair_info": hair_info,
        "struct_info": struct_info,
    }
    return out, why, diag


def fields_from_photos(front, side=None, props=None):
    props = props or plugin_fields()
    m = measure_photo(front, front=True)
    _, confs = segment_photo(m["rgb"])

    # 1. Raw MediaPipe ratios -> 2. Blendshape expression neutralization -> 3. Appearance cues
    raw_mp = ratios(m["points"])
    neut_r, expr_info = neutralize_expression(raw_mp, m.get("blendshapes"))
    guess, why, diag = appearance(m, confs=confs, neut_ratios=neut_r)

    # 4. 2D silhouette contour extraction & fusion (defeats MediaPipe mean-regression!)
    has_beard = guess.get("beard", "none") in ("short", "full", "goatee", "stubble")
    contour = extract_2d_contour(m, confs, has_beard=has_beard)
    fused_r = fuse_contour_widths(neut_r, contour, m["points"], blend_weight=0.85)
    raw_diff = differences(fused_r)

    warnings, sources = [], {k: ("front+contour" if k in WIDTH_FIELDS else "front") for k in MEASURED}
    if side is not None:
        ms = measure_photo(side, front=False)
        if abs(ms["pose"]["yaw"]) >= 20:
            side_raw = differences(ratios(ms["points"]))
            for k in DEPTH:
                raw_diff[k] = side_raw[k]
                sources[k] = "side"
        else:
            warnings.append(f"the side photo is turned only {abs(ms['pose']['yaw']):.0f} degrees: not used (turn the head at least 20 degrees)")

    # Scale trusted fields; for contour-measured widths, contour already gives ~75–95% gain so NO crazy 1/0.06 blowup!
    fields, clamped = {}, {}
    for k in MEASURED:
        lo, hi = props[k]["minimum"], props[k]["maximum"]
        if k in WIDTH_FIELDS:
            v = round(raw_diff[k], 1)
        else:
            v = round(raw_diff[k] * SCALE.get(k, 1.0), 1)
        if v < lo or v > hi:
            clamped[k] = v
        fields[k] = min(hi, max(lo, v))

    fields.update(guess)
    if m.get("cropped"):
        warnings.append(f"small face recovered via multi-scale crop ({m['crop_scale']:.2f}x upscale, native {m['native_face_px']:.0f} px)")
    if m.get("leaned_deg") is not None:
        warnings.append(f"the face leaned {abs(m['leaned_deg']):.0f} degrees in the picture: turned upright before measuring")

    why["contour"] = contour
    why["expression"] = expr_info
    why["glasses_shape"] = why["glasses"]["shape"]
    why["femininity"] = why["structure"]["femininity"]
    why["age_maturity"] = why["structure"]["age_maturity"]
    why["age_bucket"] = why["structure"]["age_bucket"]

    ans = {
        "fields": fields,
        "face_code": encode(fields, props),
        "guessed": sorted(guess),
        "not_read": [],
        "weak": [k for k in WEAK if k not in WIDTH_FIELDS],
        "clamped": clamped,
        "sources": sources,
        "pose": m["pose"],
        "face_width_px": round(m["face_px"], 1),
        "native_face_width_px": round(m["native_face_px"], 1),
        "cropped_upscaled": m["cropped"],
        "glasses": why["glasses"]["shape"],
        "glasses_thickness": why["glasses"]["thickness"],
        "femininity": why["structure"]["femininity"],
        "sex_guess": why["structure"]["sex_guess"],
        "age_maturity": why["structure"]["age_maturity"],
        "age_bucket": why["structure"]["age_bucket"],
        "measurements": why,
        "warnings": warnings,
    }
    diag["contour"] = contour
    return ans, m, diag


def debug_picture(m, out_path, ans=None, diag=None):
    rgb, px = m["rgb"], m["pixels"]
    tint = rgb.astype(np.float32).copy()
    if diag is not None:
        hm = diag["hair_mask"]
        tint[hm] = 0.55 * tint[hm] + 0.45 * np.array([235, 30, 195])
        if diag["glasses_info"]["detected"]:
            gm = diag["confs"][ACC_CLASS] > 0.35
            tint[gm] = 0.45 * tint[gm] + 0.55 * np.array([0, 220, 255])
    im = Image.fromarray(np.clip(tint, 0, 255).astype(np.uint8))
    d = ImageDraw.Draw(im)
    r = max(1, rgb.shape[1] // 260)
    if diag is not None and "contour" in diag:
        for name, (pr, pl) in diag["contour"]["contour_points_px"].items():
            d.line([tuple(pr), tuple(pl)], fill=(0, 255, 80), width=max(1, r))
            for q in (pr, pl):
                d.ellipse([q[0] - 2 * r, q[1] - 2 * r, q[0] + 2 * r, q[1] + 2 * r], fill=(0, 255, 80))
    im.save(out_path)


# ---------------------------------------------------------------------------------------------
# Filament color synthesis & Wave 3 production CLI / Sidecar JSON contract

def _rgb_to_hex(rgb):
    r, g, b = [int(max(0, min(255, round(c)))) for c in rgb]
    return f"#{r:02x}{g:02x}{b:02x}"


def _blend_hex(rgb, base_hex, weight=0.55):
    if rgb is None:
        return base_hex
    b = _hex(base_hex)
    return _rgb_to_hex([weight * rgb[i] + (1.0 - weight) * b[i] for i in range(3)])


def _resolve_color_override(val, palette):
    if not val or val == "auto":
        return None
    v = val.strip().lower()
    if v in palette:
        return v, palette[v]
    if v.startswith("#") and len(v) == 7:
        try:
            rgb = _hex(v)
            return nearest(rgb, palette), v
        except ValueError:
            pass
    raise ValueError(f"Unknown color override '{val}'. Choose one of {sorted(palette)} or a #rrggbb hex.")


def _map_glasses_style(shape, thickness):
    s = str(shape or "none").lower()
    t = str(thickness or "medium").lower()
    if s == "none":
        return "none"
    if s in ("rect_thick", "rect_wire", "oval_wire", "round_wire"):
        return s
    if s == "rectangular":
        return "rect_thick" if t == "thick" else "rect_wire"
    if s == "round":
        return "round_wire"
    if s == "oval":
        return "oval_wire"
    return "oval_wire"


def _resolve_colors(ans, overrides):
    f = ans["fields"]
    why = ans["measurements"]
    skin_name = f.get("skin", "medium")
    hair_name = f.get("hair_color") or "dark_brown"
    eye_name = f.get("eye_color") or "dark_brown"

    # White-balanced photo swatch blended gently with canonical filament swatch
    # (preserves true undertones while guarding against extreme flash/shadow casts)
    skin_hex = _blend_hex(why.get("skin_rgb"), SKIN.get(skin_name, SKIN["medium"]), weight=0.50)
    hair_base = HAIR_COLOR.get(hair_name, HAIR_COLOR["dark_brown"])
    if hair_name == "black":
        hair_hex = "#1b1715"
    elif hair_name == "white":
        hair_hex = "#dcdad5"
    elif hair_name == "gray":
        hair_hex = _blend_hex(why.get("hair_rgb"), "#94908c", weight=0.35)
    else:
        hair_hex = _blend_hex(why.get("hair_rgb"), hair_base, weight=0.45)

    skin_rgb = _hex(skin_hex)
    lip_base = [skin_rgb[0] * 0.90 + 18, skin_rgb[1] * 0.65, skin_rgb[2] * 0.68]
    lip_hex = _blend_hex(why.get("lip_rgb"), _rgb_to_hex(lip_base), weight=0.45)
    eye_hex = EYE_COLOR.get(eye_name, "#2e1c12")

    if overrides.get("skin"):
        skin_name, skin_hex = overrides["skin"]
    if overrides.get("hair_color"):
        hair_name, hair_hex = overrides["hair_color"]
    if overrides.get("eye_color"):
        eye_name, eye_hex = overrides["eye_color"]

    return (
        {"skin": skin_name, "hair_color": hair_name, "eye_color": eye_name},
        {"skin": skin_hex, "hair": hair_hex, "eye": eye_hex, "lip": lip_hex},
    )


def _hair_override_to_mesh(hair_name, hair_det, hair_color):
    """Map auto v0.2 hair style cleanly onto head_mesh styles (short_curly nuance for dark high-tex)."""
    if hair_name == "afro":
        return "curly"
    if hair_name == "medium":
        return "bob"
    return hair_name


def generate_head_from_photo(
    photo_path,
    out_dir=None,
    name=None,
    side=None,
    debug=None,
    size_mm=10.0,
    clay=False,
    full_color=False,
    no_mesh=False,
    hair="auto",
    beard="auto",
    glasses="auto",
    skin="auto",
    hair_color="auto",
    eye_color="auto",
):
    """Full Wave 3 pipeline: extract traits + 478 3D landmarks + blendshapes -> watertight OBJ + .head.json."""
    ans, m, diag = fields_from_photos(photo_path, side=side)
    if debug:
        debug_picture(m, debug, ans, diag)

    stem = name or Path(photo_path).stem
    f = ans["fields"]
    why = ans["measurements"]
    expr = why.get("expression", {})
    smile_score = float(expr.get("smile", 0.0))
    jaw_open = float(expr.get("jaw_open", 0.0))
    fem = float(ans["femininity"])

    color_overrides = {
        "skin": _resolve_color_override(skin, SKIN),
        "hair_color": _resolve_color_override(hair_color, HAIR_COLOR),
        "eye_color": _resolve_color_override(eye_color, EYE_COLOR),
    }
    color_names, color_hexes = _resolve_colors(ans, color_overrides)

    raw_hair = f.get("hair", "none") if hair == "auto" else hair
    mesh_hair = _hair_override_to_mesh(raw_hair, why.get("hair_det", {}), color_names["hair_color"])
    # For compact dark coiled hair (frost-2) distinguish short_curly vs lush curly puff (watkins-1/2)
    # purely from detected vertical crown volume (top_v + hair_area) — zero per-person hardcoding!
    if hair == "auto" and raw_hair == "afro":
        h_det = why.get("hair_det", {})
        if h_det.get("hair_area", 0.0) <= 0.80 and h_det.get("hair_tex", 0.0) >= 65.0:
            mesh_hair = "short_curly"

    raw_beard = f.get("beard", "none") if beard == "auto" else beard
    raw_glasses = ans.get("glasses", "none") if glasses == "auto" else glasses
    glasses_thick = ans.get("glasses_thickness", "medium")
    mesh_glasses = _map_glasses_style(raw_glasses, glasses_thick) if glasses == "auto" else _map_glasses_style(glasses, "thick" if glasses == "rect_thick" else "medium")

    # Canonical geometry trait dictionary (age deliberately does NOT drive 3D geometry)
    gender = "woman" if fem >= 0.50 else "man"
    traits_for_mesh = {
        "hair": mesh_hair,
        "beard": raw_beard,
        "glasses": mesh_glasses,
        "glasses_thickness": glasses_thick,
        "hair_color": color_names["hair_color"],
        "gender": gender,
        "femininity": fem,
    }

    color_mode = "clay" if clay else ("full" if full_color else "u1_4color")

    # Convert aligned 478 3D points (cm) -> SolidCraft mm (facing -Y, +Z up)
    import head_mesh as hm

    canon_cm = canonical_cm()
    cam_all = np.stack([m["pixels"][:, 0], -m["pixels"][:, 1], -m["pixels"][:, 2]], axis=1)
    s_fit, R_fit, t_fit = similarity_fit(cam_all[RIGID], canon_cm[RIGID])
    fitted_cm = (s_fit * (R_fit @ cam_all.T)).T + t_fit
    # Subtle horizontal centering at nasion to eliminate residual rigid-fit drift
    fitted_cm[:, 0] -= fitted_cm[NASION, 0] * 0.30
    pts478_mm = hm.to_solidcraft_mm(fitted_cm)
    canon_mm = hm.to_solidcraft_mm(canon_cm)

    inner_gap = float(np.linalg.norm(fitted_cm[13] - fitted_cm[14]))
    mouth_w = float(max(np.linalg.norm(fitted_cm[61] - fitted_cm[291]), 1e-3))
    smile_ratio = inner_gap / mouth_w

    total_tris = 0
    emitted_bodies = []
    obj_rel = None
    u1_colors = {
        "skin": color_hexes["skin"],
        "white": hm.U1_WHITE,
        "dark": hm.U1_DARK,
        "hair": color_hexes["hair"],
    }
    hair_is_light = (color_hexes["hair"].lower() in hm.LIGHT_HAIR_HEXES) or (color_names["hair_color"] in ("white", "gray", "blond"))
    body_colors_u1 = {
        "head_skin": color_hexes["skin"],
        "eye_white": hm.U1_WHITE,
        "eye_dark": hm.U1_DARK,
        "brows": hm.U1_DARK if hair_is_light else color_hexes["hair"],
        "hair": color_hexes["hair"],
        "beard": color_hexes["hair"] if mesh_hair != "none" else (color_hexes["hair"] or hm.U1_DARK),
        "glasses": hm.U1_DARK,
    }
    body_colors_full = {
        "head_skin": color_hexes["skin"],
        "eye_white": hm.U1_WHITE,
        "eye_dark": color_hexes["eye"],
        "brows": "#8f8a82" if color_names["hair_color"] in ("white", "gray") else color_hexes["hair"],
        "hair": color_hexes["hair"],
        "beard": color_hexes["hair"],
        "glasses": "#161618" if mesh_glasses == "rect_thick" else "#5c5348",
        "lips": color_hexes["lip"],
    }
    norm_meta = {"z_min_mm": 0.0, "z_max_mm": 10.0, "chin_z_mm": 0.0, "crown_z_mm": 10.0}

    out_path_dir = Path(out_dir) if out_dir else None
    if not no_mesh and out_path_dir is not None:
        out_path_dir.mkdir(parents=True, exist_ok=True)
        bodies, meta = hm.build_head_bodies(
            pts478_mm,
            canon_mm,
            traits=traits_for_mesh,
            colors=color_hexes,
            blendshapes=m.get("blendshapes"),
            smile_ratio=smile_ratio,
            color_mode=color_mode,
        )
        obj_rel = f"{stem}.obj"
        obj_path = out_path_dir / obj_rel
        stats = hm.write_multi_obj(bodies, obj_path)
        emitted_bodies = list(stats.keys())
        total_tris = sum(v["tris"] for v in stats.values())
        u1_colors = meta["u1_colors"]
        body_colors_u1 = meta["body_colors_u1"]
        body_colors_full = meta["body_colors_full"]
        norm_meta = {
            "z_min_mm": meta["z_min_mm"],
            "z_max_mm": meta["z_max_mm"],
            "chin_z_mm": meta["chin_z_mm"],
            "crown_z_mm": meta["crown_z_mm"],
        }

    sidecar = {
        "version": 2,
        "name": stem,
        "obj": obj_rel,
        "size_mm": float(size_mm),
        "color_mode": color_mode,
        "bodies": emitted_bodies,
        "u1_colors": u1_colors,
        "body_colors": {
            "u1_4color": body_colors_u1,
            "full": body_colors_full,
        },
        "traits": {
            "hair": mesh_hair,
            "beard": raw_beard,
            "glasses": mesh_glasses,
            "skin": color_names["skin"],
            "hair_color": color_names["hair_color"],
            "eye_color": color_names["eye_color"],
            "gender": gender,
            "femininity": round(fem, 3),
        },
        "metrics": {
            "tris": int(total_tris),
            "face_px": int(round(ans["native_face_width_px"])),
            "yaw_deg": float(ans["pose"]["yaw"]),
            "smile_score": round(smile_score, 3),
            "jaw_open": round(jaw_open, 3),
            "bounds_z_mm": [norm_meta["z_min_mm"], norm_meta["z_max_mm"]],
            "chin_z_mm": norm_meta["chin_z_mm"],
            "crown_z_mm": norm_meta["crown_z_mm"],
        },
        "warnings": list(ans["warnings"]),
    }

    if out_path_dir is not None:
        out_path_dir.mkdir(parents=True, exist_ok=True)
        (out_path_dir / f"{stem}.head.json").write_text(json.dumps(sidecar, indent=2) + "\n", encoding="utf-8")

    return sidecar, ans


def main(argv=None):
    ap = argparse.ArgumentParser(description="SolidCraft Head face_from_photo v2 (photo -> watertight 3D head OBJ + .head.json)")
    ap.add_argument("front", help="front portrait image")
    ap.add_argument("--out-dir", help="output directory for <stem>.obj and <stem>.head.json")
    ap.add_argument("--name", help="output filename stem (defaults to photo stem)")
    ap.add_argument("--size", type=float, default=10.0, help="target figurine head height in mm (recorded in sidecar; OBJ is always canonical 10 mm chin-to-crown)")
    ap.add_argument("--clay", action="store_true", help="emit bare neutral clay head_skin mesh only")
    ap.add_argument("--full-color", action="store_true", help="emit separate lips body and distinct iris/frame colors instead of <=4-color Snapmaker U1 default")
    ap.add_argument("--hair", default="auto", choices=["auto", "none", "buzz", "short", "short_curly", "receding", "sides", "curly", "afro", "medium", "bob", "long", "bun"])
    ap.add_argument("--beard", default="auto", choices=["auto", "none", "stubble", "mustache", "goatee", "short", "full"])
    ap.add_argument("--glasses", default="auto", choices=["auto", "none", "round", "oval", "rectangular", "rect_thick", "rect_wire", "oval_wire", "round_wire"])
    ap.add_argument("--skin", default="auto", help="override skin tone name or #rrggbb hex")
    ap.add_argument("--hair-color", default="auto", help="override hair color name or #rrggbb hex")
    ap.add_argument("--eye-color", default="auto", help="override eye color name or #rrggbb hex")
    ap.add_argument("--no-mesh", action="store_true", help="skip writing .obj mesh (still emits JSON / sidecar)")
    ap.add_argument("--side", help="optional side portrait (>= 20 deg yaw)")
    ap.add_argument("--debug", help="save debug overlay PNG")
    ap.add_argument("--json", action="store_true", help="print JSON output")
    a = ap.parse_args(argv)

    try:
        sidecar, ans = generate_head_from_photo(
            a.front,
            out_dir=a.out_dir,
            name=a.name,
            side=a.side,
            debug=a.debug,
            size_mm=a.size,
            clay=a.clay,
            full_color=a.full_color,
            no_mesh=a.no_mesh,
            hair=a.hair,
            beard=a.beard,
            glasses=a.glasses,
            skin=a.skin,
            hair_color=a.hair_color,
            eye_color=a.eye_color,
        )
    except Refused as e:
        if a.json:
            print(json.dumps({"refused": str(e)}))
        print(f"refused: {e}", file=sys.stderr)
        return 2
    except ValueError as e:
        print(f"error: {e}", file=sys.stderr)
        return 1

    if a.json:
        print(json.dumps(sidecar, indent=2))
        return 0
    print(f"Head: {sidecar['name']} ({sidecar['color_mode']}, {sidecar['metrics']['tris']} tris)")
    if sidecar["obj"]:
        print(f"  obj: {Path(a.out_dir) / sidecar['obj']}")
        print(f"  sidecar: {Path(a.out_dir) / (sidecar['name'] + '.head.json')}")
    print(f"  traits: {json.dumps(sidecar['traits'])}")
    print(f"  u1_colors: {json.dumps(sidecar['u1_colors'])}")
    if sidecar["warnings"]:
        for w in sidecar["warnings"]:
            print(f"  warning: {w}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
