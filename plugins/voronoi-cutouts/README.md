# Voronoi Cutouts

Organic lightening holes for SolidCraft: a Voronoi pattern with even walls and rounded corners,
either as a new panel or cut into a flat face you pick. The first plugin of this project, built to
learn the plugin toolchain end to end.

![Three panels from the mock host's preview](docs/preview.png)

| Entry | Ribbon label | What it does |
|---|---|---|
| `panel` | Voronoi Panel | A new plate (`width` × `height` × `thickness`, centred on the XY origin) with the pattern cut through it inside a solid `border`. |
| `cut` | Voronoi Cutout | Pick a flat face: a `width` × `height` window of the pattern, centred where you clicked, is cut through the body (or to a `depth`). |

Both share the pattern fields: **Cells** (1 to 200), **Wall** (between holes), **Corner rounding**
(fillet radius; 0 leaves sharp corners), **Evenness** (Lloyd relaxation passes: 0 is wild, 5+ is
near a honeycomb) and **Seed**. While the dialog is open, a dialog hook shows under Cells how many
holes the settings give and how much of the area they open.

## How it works

- `src/voronoi.rs` is pure geometry, tested natively with `cargo test`: seeds from a deterministic
  generator, Lloyd relaxation, each cell clipped by its neighbours' bisectors moved back half a
  wall, then the rounded hole that fits the cell (the cell shrunk by the radius and grown back;
  sides that vanish are dropped so every fillet fits). A grid keeps it linear in the cell count,
  because the dialog hook may use only 10 million instructions.
- `src/lib.rs` turns holes into SolidCraft commands: one sketch, one `sketch.line` (closed) per
  hole, one `sketch.fillet` call per 500 corners, then `solid.extrude` with `operation: cut`.
  A 200-cell pattern stays under the default ceiling of 256 host calls.
- The `cut` entry reads the face with `model.faces` (its `plane_normal` and `centroid`), puts the
  pick point back on the plane, and sketches facing out of the face; the cut runs
  `direction: negative`.

## Build and test

```sh
./scripts/build.sh                      # dist/voronoi-cutouts/ and dist/voronoi-cutouts.zip
cargo test --lib                        # geometry
../../tools/mock-host/target/release/mock-host test dist/voronoi-cutouts/plugin.wasm tests \
    --replies mock/box-faces.json       # replies and errors, without SolidCraft
solidcraft-cli plugin check dist/voronoi-cutouts
solidcraft-cli plugin test dist/voronoi-cutouts --require-cases   # the real geometry
```

Needs Rust with `wasm32-unknown-unknown` and `wasm-tools` (built with Rust 1.97, wasm-tools
1.264, wit-bindgen 0.63, against `plugin.wit` `craft:plugin@0.2.0` from SolidCraft v0.66/v0.67).
The mock host (`../../tools/mock-host`) runs the component with wasmtime, answers its commands with
made-up replies and draws what it sketched; see its source header.

Status (0.1.3, 2026-12-17): `plugin check` passes and `plugin test --require-cases` passes 6 of 6
on solidcraft-cli 0.67.0. Tested by hand in SolidCraft v0.66.0 on Windows: both ribbon buttons open
their dialogs, the live preview and hint work, and three panels and a cutout in one design all
finish. Two bugs only the UI showed are fixed: a `ribbon_groups` button that opened nothing (0.1.1),
and fixed feature names that broke a second run in one design (0.1.2; `tests/panel-second-in-design.json`
now guards it).

0.1.3 fixes what the e2e cases (`e2e/cases.json`, run with `../../tools/e2e/e2e.py`) found; all 40
pass through the CLI:
- Holes keep half a wall clear of the window's edge, so a panel with no border stays in one piece.
- A panel or cut where no hole fits is refused ("no hole fits: ..."), and the dialog's hint says so,
  instead of making a plain plate and reporting success.
- The cut checks the window against the face's outer edge (from `model.edges`): a point off the
  face, or a window that reaches past the edge, is refused. Curved edges are checked as two chords;
  holes already in the face are not checked.
- A face picked with an index and no point gets the pattern at the face's centre.
- The grid search visits only squares inside the grid, so a long thin window stays inside the
  dialog hook's 10M fuel budget.
