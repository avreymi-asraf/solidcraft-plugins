# face-from-photo

Local photo-to-3D-head generator for the [Head plugin](../../plugins/head/).
A portrait goes in; a watertight, smooth-normal, multi-body `.obj` (canonical **10 mm chin-to-crown**, bare chin at `Z=0`, facing `-Y`, `+Z` up) and a `.head.json` sidecar come out.

By default it emits a **strict ≤4-color Snapmaker U1** configuration (`skin`, `white`, `dark`, `hair`, with sculpted lips merged into `head_skin`). Pass `--full-color` to emit a separate `lips` body and distinct iris/frame colors, or `--clay` for bare neutral shape-only geometry.

```sh
python3 -m venv .venv && .venv/bin/pip install -r requirements.txt
.venv/bin/python face_from_photo.py photo.jpg --out-dir ./heads
.venv/bin/python face_from_photo.py photo.jpg --out-dir ./heads --name alice --size 10 --json
.venv/bin/python face_from_photo.py photo.jpg --out-dir ./heads --full-color
.venv/bin/python face_from_photo.py photo.jpg --out-dir ./heads --clay
.venv/bin/python face_from_photo.py photo.jpg --out-dir ./heads --hair long --beard none --glasses oval_wire
```

## CLI Contract

```text
python3 tools/face-from-photo/face_from_photo.py <photo> --out-dir <dir>
  [--name <stem>] [--size 10] [--clay] [--full-color]
  [--hair auto|none|buzz|short|short_curly|receding|sides|curly|afro|medium|bob|long|bun]
  [--beard auto|none|stubble|mustache|goatee|short|full]
  [--glasses auto|none|round|oval|rectangular|rect_thick|rect_wire|oval_wire|round_wire]
  [--skin auto|<name>|#rrggbb] [--hair-color auto|<name>|#rrggbb] [--eye-color auto|<name>|#rrggbb]
  [--side <side.jpg>] [--debug <out.png>] [--no-mesh] [--json]
```

Writes `<stem>.obj` (always at **10 mm** canonical chin-to-crown height so SolidCraft scales it via `Head1_size / 10 mm`) and `<stem>.head.json`:

```json
{
  "version": 2,
  "name": "<stem>",
  "obj": "<stem>.obj",
  "size_mm": 10.0,
  "color_mode": "u1_4color",
  "bodies": ["head_skin", "eye_white", "eye_dark", "brows", "hair"],
  "u1_colors": {"skin": "#...", "white": "#f3f1ec", "dark": "#1d1a18", "hair": "#..."},
  "body_colors": {
    "u1_4color": {"head_skin": "#...", "eye_white": "#f3f1ec", "eye_dark": "#1d1a18", "brows": "#...", "hair": "#...", "beard": "#...", "glasses": "#1d1a18"},
    "full": {"head_skin": "#...", "eye_white": "#f3f1ec", "eye_dark": "#1d1a18", "brows": "#...", "hair": "#...", "beard": "#...", "glasses": "#1d1a18", "lips": "#..."}
  },
  "traits": {"hair": "...", "beard": "...", "glasses": "...", "skin": "...", "hair_color": "...", "eye_color": "...", "gender": "...", "femininity": 0.0},
  "metrics": {"tris": 0, "face_px": 0, "yaw_deg": 0.0, "smile_score": 0.0, "jaw_open": 0.0, "bounds_z_mm": [-3.2, 10.0], "chin_z_mm": 0.0, "crown_z_mm": 10.0},
  "warnings": []
}
```

## Nothing leaves the machine

MediaPipe's face landmarker (478 3D landmarks + 52 ARKit blendshapes) and multiclass selfie segmenter run locally; model files are downloaded once, verified against pinned SHA-256 digests, and cached in `~/.cache/face-from-photo/` (override with `$FACE_FROM_PHOTO_MODELS`).

## Modules

- `face_from_photo.py` — Multi-scale small-face recovery (down to ~40 px), 2D silhouette contour extraction, blendshape expression neutralization, white-balanced color matching, automatic hair/glasses/beard cue detection, CLI, and `.head.json` sidecar export.
- `head_mesh.py` — Watertight multi-body 3D head mesh builder with smooth `vn` normals, outward-verified winding, blendshape-driven smile mouth closure, calm eyelids/irises, nose-tip relaxation, polished parametric hair silhouettes, toy-safe `>=0.50 mm` glasses/ear durability floor at 10 mm head height, and strict ≤4-color Snapmaker U1 consolidation.
- `check.py` — Legacy regression check harness against `check/photos/`.

## Limitations & Refusals

Exits with status `2` (and JSON `{"refused": "..."}` with `--json`) for: no face found, multiple comparably sized faces, native face width under `40 px`, small blurry faces, or head turn/pitch over `25°`. `age_maturity` is logged for diagnostics only and does **not** drive 3D geometry (the real 3D landmarks already encode age structure).
