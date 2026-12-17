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

Status: `plugin check` passes and `plugin test --require-cases` passes 5 of 5 cases on solidcraft-cli 0.67.0 (2026-12-17). Not yet installed in the desktop app. The volumes in `tests/` are the plugin's own exact
arithmetic, and SolidCraft's measured volumes match them.
