# Head (0.2.0)

Imports a realistic, watertight multi-body figurine head generated from a portrait photo by
[`tools/face-from-photo`](../../tools/face-from-photo/) into SolidCraft as ordinary named mesh
bodies, scaled live by `HeadN_size` and ready for multi-color printing on a **Snapmaker U1**.

## Two-step workflow

1. **Generate the head mesh** into your chosen `heads` folder:
   ```sh
   python3 tools/face-from-photo/face_from_photo.py portrait.jpg --out-dir /path/to/heads
   ```
   This writes `<stem>.obj` (canonical 10 mm chin-to-crown height, facing `-Y`, chin at `Z=0`) and
   an optional `<stem>.head.json` sidecar containing detected palette colors, traits, and warnings.

2. **Add it in SolidCraft** via the **Head** ribbon button (**Model** tab):
   - Install **Head** and grant read-only access to your `heads` folder (`file` command group +
     read-only `heads` folder grant).
   - Click **Add Head**, enter `head_file` (e.g. `harris-1` or `harris-1.obj`), choose height and
     color mode, and click **Add head**.

| Entry | Ribbon button | What it does |
|---|---|---|
| `add` | Add Head | Imports `<stem>.obj` (+ optional `<stem>.head.json`), renames bodies to `Head N <part>`, scales with `HeadN_size`, places `Head 2+` beside earlier heads, assigns colors, hides mesh edge lines, and groups features in History folder `Head N`. |
| `edit` | Edit Head | Updates an existing head's size, colors, or `head_file` in place. Resizing/recoloring updates parameters and appearances with zero timeline churn; swapping `head_file` rebuilds in place while keeping downstream `Move/Copy` features intact. |

> Desktop dialog live previews are disabled (`"x-solidcraft-preview": false`) because SolidCraft
> runs dialog previews without folder grants.

## Dialog fields

| Field | Default | Description |
|---|---|---|
| `head_file` | *(required on Add)* | Stem or `.obj` filename inside the granted `heads` folder (no folders, `..`, or other extensions). |
| `size` | `10 mm` (`2..300 mm`) | Chin-to-crown height without hair. Creates or updates the live `HeadN_size` parameter. |
| `color_mode` | `u1_4color` | `u1_4color` (4-color Snapmaker U1) or `full` (separate lip & iris colors). |
| `skin` | `auto` | Auto from `.head.json` or swatch (`porcelain`, `light`, `medium`, `tan`, `brown`, `dark`). |
| `hair_color` | `auto` | Auto from `.head.json` or swatch (`black`, `dark_brown`, `brown`, `light_brown`, `blond`, `red`, `gray`, `white`). |
| `glasses_color` | `auto` | Auto from `.head.json` or swatch (`black`, `tortoise`, `brown`, `silver`, `gold`, `blue`, `red`). |
| `eye_color` | `auto` *(full mode only)* | Auto from `.head.json` or swatch (`dark_brown`, `brown`, `hazel`, `green`, `blue`, `gray`). |

## Snapmaker U1 4-color mapping

In `u1_4color` mode (default), Head maps every body to at most **4 unique spool colors**:

| Spool | Bodies assigned |
|---|---|
| `skin` | `Head N skin` (and `Head N lips` if present in the `.obj`) |
| `white` | `Head N eye whites` |
| `dark` | `Head N eyes dark`, `Head N glasses` (and `Head N brows` when hair is white/gray) |
| `hair` | `Head N hair`, `Head N beard`, and `Head N brows` (otherwise) |

Switching `color_mode` to `full` unlocks separate `lips` and iris (`eye_color`) colors. If an
explicit `glasses_color` override adds a 5th distinct color while in `u1_4color` mode, Head still
applies your choice and returns a clear warning.

## What Head leaves in the design

- **Named bodies**: `Head N skin`, `Head N eye whites`, `Head N eyes dark`, `Head N brows`,
  `Head N hair`, plus `Head N beard`, `Head N glasses`, and `Head N lips` when present.
- **One History folder**: `Head N` holding `Head N mesh`, `Head N size` (and `Head N place` for
  `Head 2+`).
- **Live parameter**: `HeadN_size` (with comment `"Height of Head N, chin to the top of the head"`).
  Change it in the Parameters table without the plugin and the head scales live.
- **Edge lines hidden** (`body.edge_lines(show: false)`) for clean visual inspection and rendering.
- **Persisted record** in `storage@0.1` so `Edit Head` remembers your settings even after you
  rename `HeadN_size`, edit its value in Parameters, or move bodies with `Move/Copy`.

## Building and testing

```sh
./scripts/build.sh                                          # plugin.json + plugin.wasm + dist/head.zip
solidcraft-cli plugin check dist/head                       # 0 errors, 0 warnings
solidcraft-cli plugin test dist/head --require-cases        # tests/*.json (uses seeded mini fixture)
python3 scripts/pictures.py glasses_color                   # render SolidCraft swatch spheres
```
