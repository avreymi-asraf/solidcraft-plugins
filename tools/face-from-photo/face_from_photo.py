#!/usr/bin/env python3
"""face_from_photo: the Head plugin's face fields, measured on a photo of a face, on this machine.

    python face_from_photo.py FRONT.jpg [--side SIDE.jpg] [--json] [--debug OUT.png]

Prints the fields (each face field a difference from the average face, as Add Head takes it) and
a face code: paste the code into Add Head's Face code field, or pass {"face_code": CODE} to
head.add / head.edit. Exit status 2 and a message when the photo cannot be used (no face, two
faces, a face too small, a head turned away).

Nothing leaves the machine. MediaPipe's face landmarker and hair/skin segmenter run here; their
two model files are downloaded once from Google's MediaPipe model storage, checked against the
SHA-256 sums pinned below, and kept in ~/.cache/face-from-photo/ (or $FACE_FROM_PHOTO_MODELS).
The photo itself is never sent anywhere.

How the face is measured:
1. MediaPipe finds 478 landmarks (x, y in the image, z its depth estimate).
2. The upper face's landmarks (eye corners, nose bridge, forehead, temples; not the mouth or
   jaw, which differ from face to face) are fitted to MediaPipe's canonical face mesh with a
   similarity transform. That turns the face to look straight at the camera and gives its pose.
   A face leaning in the picture by more than UPRIGHT_DEG is turned upright and found again first.
3. Each field is one ratio of landmarks, the same ratio the plugin solves its face for
   (plugins/head/src/face.rs, `measure`), as a percent above the average portrait's ratio
   (degrees for eye tilt): average_photo.json, made by check.py calibrate from the test
   portraits (the canonical mesh's ratios without it). The plugin's average face is the
   canonical mesh, so a field of 12 here builds a head 12% above the average head there.
4. Hair, hairline and the colors are guesses from a segmentation of the photo into hair, face
   skin and the rest; they are listed under "guessed" for a person to check. The beard is not
   read (the segmenter counts a beard as skin): it is listed under "not_read", to choose by eye.
5. MediaPipe gives back only part of a face's difference from the average (its face model pulls
   every face toward its own mean). Where check.py measured that share (the gain) as at least
   GAIN_TRUSTED, the field is divided by it; the other fields are listed under "weak": they stay
   near the average, and a person sets them by eye if they matter.

A side photo (--side) is optional: when it shows the head turned at least 20 degrees, the two
fields a front photo sees only roughly (how far the nose and the chin stick out) come from it.

Use it as a module too: `measure_photo(path)` returns the landmarks in the face's frame and the
pose; `fields_from_photos(front, side)` the whole answer; `encode(fields)` a face code.
"""
import argparse
import hashlib
import json
import math
import os
import sys
import urllib.request
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent
PLUGIN_JSON = REPO / "plugins" / "head" / "plugin.json"
CANONICAL_OBJ = REPO / "plugins" / "head" / "data" / "canonical_face_model.obj"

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

# The landmarks the ratios are made of (MediaPipe face mesh numbers), as in face.rs.
FACE_R, FACE_L, NASION, CHIN = 234, 454, 168, 152
FOREHEAD_R, FOREHEAD_L, CHEEK_R, CHEEK_L, JAW_R, JAW_L, CHIN_R, CHIN_L = 21, 251, 132, 361, 172, 397, 176, 400
SUBNASALE, NOSE_TIP, ALA_R, ALA_L = 2, 1, 129, 358
EYE_OUT_R, EYE_IN_R, EYE_OUT_L, EYE_IN_L = 33, 133, 263, 362
LID_UP_R, LID_DOWN_R, LID_UP_L, LID_DOWN_L = 159, 145, 386, 374
BROW_R, BROW_L = [105, 66, 52, 65], [334, 296, 282, 295]
MOUTH_R, MOUTH_L, LIP_TOP, LIP_UP_IN, LIP_DOWN_IN, LIP_BOTTOM, POGONION = 61, 291, 0, 13, 14, 17, 199
FOREHEAD_TOP, FOREHEAD_MID = 10, 151
IRIS_R, IRIS_L = [468, 469, 470, 471, 472], [473, 474, 475, 476, 477]
# The upper face, which the fit to the canonical mesh uses: it moves little from face to face.
RIGID = [33, 133, 263, 362, 168, 6, 197, 195, 5, 10, 151, 9, 8, 234, 454, 127, 356, 21, 251, 54, 284,
         103, 332, 109, 338, 67, 297, 93, 323, 70, 300, 46, 276, 139, 368]
# The face mesh's outer edge, round from the top of the forehead (face.rs OUTLINE).
OUTLINE = [10, 338, 297, 332, 284, 251, 389, 356, 454, 323, 361, 288, 397, 365, 379, 378, 400, 377, 152,
           148, 176, 149, 150, 136, 172, 58, 132, 93, 234, 127, 162, 21, 54, 103, 67, 109]

# The fields measured on landmarks, and how each reads: percent above the average, or degrees.
MEASURED = ["face_length", "forehead_width", "cheek_width", "jaw_width", "chin_width", "nose_length",
            "nose_width", "nose_out", "eye_gap", "eye_size", "eye_open", "eye_tilt", "brow_height",
            "mouth_width", "lips", "chin_length", "chin_out"]
DEGREES = {"eye_tilt"}
# What a front photo shows only roughly: taken from the side photo when there is one.
DEPTH = {"nose_out", "chin_out"}

# The plugin's colors (plugins/head/src/settings.rs), to match a photo's colors to a choice.
SKIN = {"porcelain": "#f3d9c6", "light": "#e8bf9f", "medium": "#d29c74", "tan": "#b67a52", "brown": "#8c5638", "dark": "#5c3824"}
HAIR_COLOR = {"black": "#1b1714", "dark_brown": "#3a271b", "brown": "#6a4529", "light_brown": "#9a6c43",
              "blond": "#d0ad6a", "red": "#9c4422", "gray": "#8f8b86", "white": "#e6e2da"}
EYE_COLOR = {"dark_brown": "#2e1c12", "brown": "#5b3a1e", "hazel": "#7a6230", "green": "#4f6b3a", "blue": "#4a6f9a", "gray": "#7c8790"}
# The average forehead (top of the nose to the hairline) against the face's length: 60 mm over
# the canonical mesh's 126.7 (plugins/head/src/shape.rs, FOREHEAD).
FOREHEAD_RATIO = 60.0 / 126.7

# Segmentation classes of the selfie multiclass model.
HAIR_CLASS, BODY_SKIN, FACE_SKIN = 1, 2, 3

# A face narrower than this (pixels, side to side at the cheekbones) is refused: below it the
# landmarks wander more than the differences being measured (see tools/face-from-photo/check).
MIN_FACE_PX = 90
# A front photo with the head turned or tipped further than this is refused.
MAX_TURN_DEG = 25.0


class Refused(Exception):
    """The photo cannot be used; the message says why and what to do instead."""


# ---------------------------------------------------------------------------------------------
# The plugin's fields and face code


def plugin_fields(plugin_json=PLUGIN_JSON):
    """The Add Head form's fields, in order: {key: schema}."""
    d = json.loads(Path(plugin_json).read_text(encoding="utf-8"))
    add = next(e for e in d["runtime"]["entries"] if e["name"] == "add")
    return add["input_schema"]["properties"]


def code_fields(props):
    """The fields a face code holds, in its order (as settings.rs code_fields): the differences,
    then the choices."""
    diffs = [k for k, p in props.items() if p.get("type") == "number" and p.get("minimum", 0) < 0]
    picks = [k for k, p in props.items() if p.get("type") == "string" and "oneOf" in p]
    return diffs + picks


DIGITS = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz"


def _round(x):
    """Rounds half away from zero, as Rust's f64::round."""
    return math.floor(abs(x) + 0.5) * (1 if x >= 0 else -1)


def encode(fields, props=None):
    """The face code for these fields (settings.rs `encode`); fields left out take their defaults."""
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
# The canonical mesh and the ratios


def canonical_cm(path=CANONICAL_OBJ):
    """MediaPipe's canonical face mesh as published (cm, x to the face's left, y up, z out)."""
    pts = [list(map(float, line.split()[1:4])) for line in Path(path).read_text().splitlines() if line.startswith("v ")]
    return np.array(pts)


def to_face_space(c):
    """Canonical-mesh coordinates to the plugin's face space (face.rs `canonical`)."""
    c = np.asarray(c, dtype=float)
    return np.stack([10.0 * c[:, 0], -10.0 * (c[:, 2] + 3.8), 10.0 * (c[:, 1] + 9.40)], axis=1)


def measure(key, p):
    """The ratio (or angle, degrees) a field is about, on face-space landmarks (face.rs `measure`)."""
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


# What a photo's ratios are read against: the average of a set of portraits (average_photo.json,
# made by check.py calibrate), not the canonical mesh itself. MediaPipe places some landmarks on
# photos a little apart from where the canonical mesh has them (the nostrils' edges, the mouth's
# corners), so against the mesh every face would read, say, 30% wider of nose. Read against
# photos, a field is how this face differs from other faces, which is what Emphasis multiplies.
#
# MediaPipe also gives back only part of a difference: warp a photo so its nose is 20% wider and
# the landmarks say about 4% (check.py warp). Its face mesh holds to an average shape. So each
# field is divided by its gain, the share a photo gives back, where that share is large enough to
# trust (GAIN_TRUSTED); a field whose gain is smaller is left as measured, which keeps it near the
# average, and listed as weak: set it by eye.
CALIBRATION = HERE / "average_photo.json"
GAIN_TRUSTED = 0.45


def photo_average():
    if CALIBRATION.exists():
        d = json.loads(CALIBRATION.read_text())
        return d["ratios"], d.get("forehead", FOREHEAD_RATIO), d.get("gain", {})
    return AVERAGE, FOREHEAD_RATIO, {}


PHOTO_AVERAGE, PHOTO_FOREHEAD, GAIN = photo_average()
# Front fields with a trusted gain are scaled up by it; the rest are weak. The depth fields come
# from a turned photo, which the gain check does not cover: weak too.
SCALE = {k: 1.0 / GAIN[k] for k in MEASURED if GAIN.get(k, 0.0) >= GAIN_TRUSTED}
WEAK = [k for k in MEASURED if k not in SCALE]


def differences(r, ref=None):
    """Ratios to field values: percent above the average's ratio, or degrees beyond it."""
    ref = ref or PHOTO_AVERAGE
    return {k: (r[k] - ref[k]) if k in DEGREES else 100.0 * (r[k] / ref[k] - 1.0) for k in MEASURED}


# ---------------------------------------------------------------------------------------------
# MediaPipe, run here


def model_path(name):
    """A model file, downloaded once and checked against its pinned SHA-256."""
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
            raise RuntimeError(f"{name}: the download's SHA-256 is {got}, not the pinned {sha}; not used")
        tmp.replace(path)
    return str(path)


_tasks = {}


def _landmarker():
    if "landmarker" not in _tasks:
        from mediapipe.tasks.python import BaseOptions, vision
        opts = vision.FaceLandmarkerOptions(base_options=BaseOptions(model_asset_path=model_path("face_landmarker.task")),
                                            num_faces=4, min_face_detection_confidence=0.5)
        _tasks["landmarker"] = vision.FaceLandmarker.create_from_options(opts)
    return _tasks["landmarker"]


def _segmenter():
    if "segmenter" not in _tasks:
        from mediapipe.tasks.python import BaseOptions, vision
        opts = vision.ImageSegmenterOptions(base_options=BaseOptions(model_asset_path=model_path("selfie_multiclass_256x256.tflite")),
                                            output_category_mask=True, output_confidence_masks=False)
        _tasks["segmenter"] = vision.ImageSegmenter.create_from_options(opts)
    return _tasks["segmenter"]


def _mp_image(rgb):
    import mediapipe as mp
    return mp.Image(image_format=mp.ImageFormat.SRGB, data=np.ascontiguousarray(rgb))


def load_rgb(path):
    """A photo as an RGB array, turned upright by its EXIF orientation."""
    from PIL import ImageOps
    im = ImageOps.exif_transpose(Image.open(path)).convert("RGB")
    return np.asarray(im)


# ---------------------------------------------------------------------------------------------
# One photo: landmarks, the fit to the canonical mesh, the pose


def similarity_fit(a, b):
    """Scale s, rotation R and shift t with s R a + t closest to b (Umeyama)."""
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
    """Yaw (turn left/right), pitch (nod) and roll (tilt in the picture), degrees, of a head whose
    camera-to-canonical rotation is R."""
    H = R.T  # canonical to camera
    n = H[:, 2]  # where the face looks
    xa = H[:, 0]  # the face's own left-right axis
    yaw = math.degrees(math.atan2(n[0], n[2]))
    pitch = math.degrees(math.atan2(n[1], math.hypot(n[0], n[2])))
    roll = math.degrees(math.atan2(xa[1], xa[0]))
    return {"yaw": round(yaw, 1), "pitch": round(pitch, 1), "roll": round(roll, 1)}


UPRIGHT_DEG = 8.0  # a face leaning more than this in the picture is turned upright, then measured


def _lean(rgb):
    """How many degrees the largest face leans in the picture (clockwise as seen), or None."""
    h, w = rgb.shape[:2]
    res = _landmarker().detect(_mp_image(rgb))
    best = None
    for lms in res.face_landmarks:
        a, b = lms[FACE_R], lms[FACE_L]
        dx, dy = (b.x - a.x) * w, (b.y - a.y) * h
        if best is None or math.hypot(dx, dy) > best[0]:
            best = (math.hypot(dx, dy), math.degrees(math.atan2(dy, dx)))
    return None if best is None else best[1]


def measure_photo(path_or_rgb, front=True, upright=True):
    """The face in a photo: its 468 landmarks in the plugin's face space (turned to look at the
    camera), the raw image landmarks (pixels), the pose and the face's width in pixels.
    Raises Refused when the photo cannot be used."""
    rgb = load_rgb(path_or_rgb) if isinstance(path_or_rgb, (str, Path)) else path_or_rgb
    if upright:
        # MediaPipe reads a face that leans in the picture less well (in the check, a photo
        # turned 30 degrees moved the fields by 5 on average, 24 at most): turn it upright first.
        lean = _lean(rgb)
        if lean is not None and abs(lean) > UPRIGHT_DEG:
            fill = tuple(int(c) for c in np.median(rgb.reshape(-1, 3), axis=0))
            turned = np.asarray(Image.fromarray(rgb).rotate(lean, resample=Image.BICUBIC, expand=True, fillcolor=fill))
            m = measure_photo(turned, front, upright=False)
            m["leaned_deg"] = round(lean, 1)
            return m
    h, w = rgb.shape[:2]
    res = _landmarker().detect(_mp_image(rgb))
    faces = []
    for lms in res.face_landmarks:
        px = np.array([[q.x * w, q.y * h, q.z * w] for q in lms])
        faces.append((abs(px[FACE_L, 0] - px[FACE_R, 0]) + abs(px[FACE_L, 1] - px[FACE_R, 1]), px))
    if not faces:
        raise Refused("no face found in the photo: use a photo where the face is clear, lit and not covered")
    faces.sort(key=lambda f: -f[0])
    if len(faces) > 1 and faces[1][0] > 0.5 * faces[0][0]:
        raise Refused(f"{len(faces)} faces in the photo: crop it to the one person whose face you want")
    px = faces[0][1]
    face_px = float(np.hypot(*(px[FACE_L, :2] - px[FACE_R, :2])))
    if face_px < MIN_FACE_PX:
        raise Refused(f"the face is {face_px:.0f} pixels wide, too small to measure: use a photo where it is at least {MIN_FACE_PX} pixels wide (a closer or larger photo)")
    cam = np.stack([px[:, 0], -px[:, 1], -px[:, 2]], axis=1)[:468]
    canon = canonical_cm()
    s, R, t = similarity_fit(cam[RIGID], canon[RIGID])
    fitted = (s * (R @ cam.T)).T + t
    pose = pose_of(R)
    if front and (abs(pose["yaw"]) > MAX_TURN_DEG or abs(pose["pitch"]) > MAX_TURN_DEG):
        raise Refused(f"the head is turned {abs(pose['yaw']):.0f} degrees sideways and {abs(pose['pitch']):.0f} up or down: use a photo looking straight at the camera (give a turned one as --side)")
    return {"points": to_face_space(fitted), "pixels": px, "pose": pose, "face_px": face_px, "rgb": rgb,
            "faces": len(faces)}


# ---------------------------------------------------------------------------------------------
# Colors and hair: guesses from the segmentation. The beard is not read: the segmenter counts a
# beard as face skin (on the check's four bearded portraits it found no hair below the nose), and
# its color alone does not tell a beard from the shadow under a jaw.
NOT_READ = ["beard"]


def _lab(rgb):
    """sRGB (0-255) to CIELAB."""
    c = np.asarray(rgb, dtype=float) / 255.0
    c = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    m = np.array([[0.4124, 0.3576, 0.1805], [0.2126, 0.7152, 0.0722], [0.0193, 0.1192, 0.9505]])
    xyz = c @ m.T / np.array([0.95047, 1.0, 1.08883])
    f = np.where(xyz > 0.008856, np.cbrt(xyz), 7.787 * xyz + 16 / 116)
    return np.stack([116 * f[..., 1] - 16, 500 * (f[..., 0] - f[..., 1]), 200 * (f[..., 1] - f[..., 2])], axis=-1)


def _hex(h):
    return [int(h[i:i + 2], 16) for i in (1, 3, 5)]


def nearest(color, choices):
    """The choice whose color is closest (CIELAB) to an sRGB color."""
    lab = _lab(color)
    return min(choices, key=lambda k: float(np.linalg.norm(_lab(_hex(choices[k])) - lab)))


def _polygon_mask(shape, pts):
    im = Image.new("L", (shape[1], shape[0]), 0)
    ImageDraw.Draw(im).polygon([tuple(map(float, q)) for q in pts], fill=1)
    return np.asarray(im, dtype=bool)


def appearance(m):
    """Skin, hair color, hair style, hairline and eye color, guessed from the photo of
    `measure_photo` m; and the measurements behind each guess."""
    rgb, px = m["rgb"], m["pixels"]
    h, w = rgb.shape[:2]
    seg = _segmenter().segment(_mp_image(rgb))
    cat = seg.category_mask.numpy_view().reshape(h, w)
    hair = cat == HAIR_CLASS
    out, why = {}, {}

    # The face's own frame in the picture: up (chin to the top of the nose) and across.
    chin, nasion = px[CHIN, :2], px[NASION, :2]
    up = nasion - chin
    L = float(np.linalg.norm(up))
    up /= L
    across = np.array([-up[1], up[0]])
    if np.dot(across, px[FACE_L, :2] - px[FACE_R, :2]) < 0:
        across = -across
    yy, xx = np.mgrid[0:h, 0:w]
    rel = np.stack([xx - chin[0], yy - chin[1]], axis=-1)
    v = rel @ up / L  # height above the chin, in face lengths
    u = (rel @ across) / L  # across from the chin, in face lengths
    u0 = float(np.dot(((px[FACE_L, :2] + px[FACE_R, :2]) / 2) - chin, across) / L)
    u = u - u0
    half = float(np.dot(px[FACE_L, :2] - px[FACE_R, :2], across)) / (2 * L)
    face = _polygon_mask(cat.shape, px[OUTLINE, :2])

    # Skin: the face's skin pixels between the brows and the mouth, away from eyes and nose.
    cheeks = face & (cat == FACE_SKIN) & (v > 0.35) & (v < 0.8) & (np.abs(u) > 0.18) & (np.abs(u) < 0.8 * half)
    if cheeks.sum() < 30:
        cheeks = face & (cat == FACE_SKIN)
    if cheeks.sum() >= 30:
        c = np.median(rgb[cheeks], axis=0)
        out["skin"] = nearest(c, SKIN)
        why["skin_rgb"] = [int(q) for q in c]

    # Hair above and beside the face.
    top_band = hair & (np.abs(u) < 0.5 * half) & (v > 1.0) & (v < 2.2)
    above = hair & (np.abs(u) < 1.6 * half) & (v > 1.0)
    sides = hair & (np.abs(u) > 1.0 * half) & (np.abs(u) < 2.2 * half)
    hair_px = int(hair.sum())
    why["hair_pixels_per_face_area"] = round(hair_px / (L * L * 2 * half), 3)
    if hair_px > 0.02 * L * L:
        c = np.median(rgb[hair & ~face], axis=0) if (hair & ~face).sum() > 30 else np.median(rgb[hair], axis=0)
        out["hair_color"] = nearest(c, HAIR_COLOR)
        why["hair_rgb"] = [int(q) for q in c]
    # How high the hair reaches above the top of the face, and how low beside it.
    top_v = float(v[above].max()) if above.any() else 0.0
    low_v = float(v[sides].min()) if sides.any() else 9.0
    # The skull's top lies about 0.85 face lengths above the nose's top on the canonical head
    # (230 mm high, nasion at 126.7 of it): hair above that is the hair's height.
    skull_top = 1.0 + (230.0 - 126.7) / 126.7
    thick = top_v - skull_top
    covered_top = top_band.sum() / max(1, ((np.abs(u) < 0.5 * half) & (v > 1.2) & (v < min(top_v, 1.8) if top_v > 1.2 else 1.8)).sum())
    why.update({"hair_top_above_skull": round(thick, 3), "hair_lowest_beside_face": round(low_v, 3), "hair_on_top": round(float(covered_top), 3)})
    if hair_px <= 0.02 * L * L:
        style = "none"
    elif covered_top < 0.25 and sides.any():
        style = "sides"
    elif thick > 0.45:
        # Full, short hair stands 0.25 to 0.4 face lengths above the skull in the check's
        # portraits; an afro stands higher. (No afro among them: this end is not checked.)
        style = "afro"
    elif low_v < -0.15:
        style = "long"
    elif low_v < 0.35:
        style = "medium"
    elif thick < 0.05:
        style = "buzz"
    else:
        style = "short"
    out["hair"] = style

    # The hairline: the first hair straight above the middle of the forehead.
    col = (np.abs(u) < 0.06) & (v > 1.0) & (v < 2.0)
    hv = v[col & hair]
    if style not in ("none", "sides") and hv.size:
        line = float(hv.min()) - 1.0  # above the nasion, in face lengths
        out["hairline"] = round(max(-50.0, min(50.0, 100.0 * (line / PHOTO_FOREHEAD - 1.0))), 1)
        why["forehead_over_face_length"] = round(line, 3)

    # The beard is not guessed (NOT_READ): a person chooses it.

    # The eyes' color: the irises, without the pupil, the lids and the highlights.
    pix = []
    for ids in (IRIS_R, IRIS_L):
        if len(px) <= max(ids):
            continue
        c = px[ids[0], :2]
        r = float(np.mean([np.linalg.norm(px[i, :2] - c) for i in ids[1:]]))
        d = np.hypot(xx - c[0], yy - c[1])
        ring = (d > 0.45 * r) & (d < 0.9 * r)
        vals = rgb[ring].astype(float)
        if len(vals):
            lum = vals.mean(1)
            keep = (lum > np.percentile(lum, 20)) & (lum < np.percentile(lum, 90))
            pix.append(vals[keep])
    if pix and sum(len(p) for p in pix) >= 6:
        c = np.median(np.concatenate(pix), axis=0)
        out["eye_color"] = nearest(c, EYE_COLOR)
        why["iris_rgb"] = [int(q) for q in c]
    return out, why


# ---------------------------------------------------------------------------------------------
# The answer


def fields_from_photos(front, side=None, props=None):
    """Every field a photo tells, the face code, and what is a guess. Raises Refused."""
    props = props or plugin_fields()
    m = measure_photo(front, front=True)
    raw = differences(ratios(m["points"]))
    warnings, sources = [], {k: "front" for k in MEASURED}
    if side is not None:
        ms = measure_photo(side, front=False)
        if abs(ms["pose"]["yaw"]) >= 20:
            side_raw = differences(ratios(ms["points"]))
            for k in DEPTH:
                raw[k] = side_raw[k]
                sources[k] = "side"
        else:
            warnings.append(f"the side photo is turned only {abs(ms['pose']['yaw']):.0f} degrees: not used (turn the head at least 20 degrees)")
    fields, clamped = {}, {}
    for k in MEASURED:
        lo, hi = props[k]["minimum"], props[k]["maximum"]
        v = round(raw[k] * SCALE.get(k, 1.0), 1)
        if v < lo or v > hi:
            clamped[k] = v
        fields[k] = min(hi, max(lo, v))
    guess, why = appearance(m)
    fields.update(guess)
    if m.get("leaned_deg") is not None:
        warnings.append(f"the face leaned {abs(m['leaned_deg']):.0f} degrees in the picture: turned upright before measuring")
    return {
        "fields": fields,
        "face_code": encode(fields, props),
        "guessed": sorted(guess),
        "not_read": NOT_READ,
        "weak": WEAK,
        "clamped": clamped,
        "sources": sources,
        "pose": m["pose"],
        "face_width_px": round(m["face_px"], 1),
        "measurements": why,
        "warnings": warnings,
    }, m


def debug_picture(m, out_path, answer=None):
    """The photo with its landmarks and the hair the segmentation found, for checking by eye."""
    rgb, px = m["rgb"], m["pixels"]
    im = Image.fromarray(rgb).convert("RGB")
    seg = _segmenter().segment(_mp_image(rgb))
    cat = seg.category_mask.numpy_view().reshape(rgb.shape[:2])
    tint = np.asarray(im).copy()
    tint[cat == HAIR_CLASS] = (0.5 * tint[cat == HAIR_CLASS] + 0.5 * np.array([255, 0, 200])).astype(np.uint8)
    im = Image.fromarray(tint)
    d = ImageDraw.Draw(im)
    r = max(1, rgb.shape[1] // 300)
    for q in px[:468]:
        d.ellipse([q[0] - r, q[1] - r, q[0] + r, q[1] + r], fill=(0, 255, 120))
    for i in (FACE_R, FACE_L, NASION, CHIN, SUBNASALE, MOUTH_R, MOUTH_L, EYE_OUT_R, EYE_IN_R, EYE_OUT_L, EYE_IN_L):
        q = px[i]
        d.ellipse([q[0] - 3 * r, q[1] - 3 * r, q[0] + 3 * r, q[1] + 3 * r], outline=(255, 40, 40), width=r)
    im.save(out_path)


def main(argv=None):
    ap = argparse.ArgumentParser(description="The Head plugin's face fields and face code, from a photo. Runs locally.")
    ap.add_argument("front", help="a photo of the face, looking at the camera")
    ap.add_argument("--side", help="optional: a photo with the head turned (20 degrees or more)")
    ap.add_argument("--json", action="store_true", help="print the whole answer as JSON")
    ap.add_argument("--debug", help="write the photo with its landmarks and hair to this PNG")
    a = ap.parse_args(argv)
    try:
        ans, m = fields_from_photos(a.front, a.side)
    except Refused as e:
        if a.json:
            print(json.dumps({"refused": str(e)}))
        print(f"refused: {e}", file=sys.stderr)
        return 2
    if a.debug:
        debug_picture(m, a.debug, ans)
    if a.json:
        print(json.dumps(ans, indent=1))
        return 0
    print(f"Face code: {ans['face_code']}\n")
    print("Fields (differences from the average face; paste the code, or pass these to head.add):")
    print(json.dumps(ans["fields"], indent=1))
    if ans["guessed"]:
        print(f"\nGuessed from the colors and the hair in the photo, check them: {', '.join(ans['guessed'])}")
    print(f"\nNot read from a photo, choose by eye: {', '.join(ans['not_read'])}")
    if ans["weak"]:
        print(f"\nA photo shows these only weakly (they stay near the average): {', '.join(ans['weak'])}. Set them by eye if they matter.")
    if ans["clamped"]:
        print("\nBeyond what the plugin takes, set to its end: " + ", ".join(f"{k} {v}" for k, v in ans["clamped"].items()))
    for w in ans["warnings"]:
        print(f"\nNote: {w}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
