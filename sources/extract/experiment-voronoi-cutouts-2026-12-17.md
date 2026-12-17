---
type: source
kind: experiment
origin: "this project (thread: Build an interesting first plugin)"
published: 2026-12-17
captured: 2026-12-17
location: "plugins/voronoi-cutouts/ and tools/mock-host/ on branch claude/project-thread-p1eb9j, commit 71a8ed1"
version: "Linux x86_64 sandbox; rustc 1.97.0; wasm-tools 1.264.0; wit-bindgen 0.63.0; wasmtime 48.0.11 (mock host); plugin.wit craft:plugin@0.2.0 (identical at SolidCraft 7830a1cc v0.66.0 and 641e72b7 v0.67.0)"
read: full
route: experiment
licence: MIT OR Apache-2.0
---
# Experiment: building Voronoi Cutouts and running it in a mock host (2026-12-17)

## Notes
**What it is and what it can establish:** Our own build of a two-entry command plugin with a dialog hook (`command-dialog-plugin` world), from scratch in Rust, and its runs in a mock host we wrote with wasmtime 48 (the version SolidCraft's `craft-plugin-wasm` pins). It establishes what the toolchain does on Linux (builds, component imports, sizes), what the plugin's own code does (commands sent, fuel burned), and how a mock host can test plugin logic without SolidCraft. It does **not** establish how SolidCraft answers those commands: no run in SolidCraft or `solidcraft-cli` yet (the CLI could not be downloaded in the sandbox; a parallel thread is building it). Fuel counts are wasmtime's `consume_fuel` units in our host; that SolidCraft counts the same units is an assumption.

**Where it got its information:** First-hand: commands run and their output, copied from the terminal. Command parameter names used by the plugin were read from SolidCraft's source at 641e72b7 (`crates/engine/src/schema/*.rs`) and from the teardrop-holes plugin; those are not confirmed by a run.

**Limits:** One OS, one plugin, mock replies only.

## Text
1. Toolchain. `rustup target add wasm32-unknown-unknown` (rustc 1.97.0) and `cargo install wasm-tools --locked` (1.264.0, 1m43s) succeeded. The official plate-maker example built with `cargo build --release --target wasm32-unknown-unknown` in 12.5 s and `wasm-tools component new` gave a 70,561-byte component. `wasm-tools component wit plate-maker.wasm` showed only the interfaces it uses:
   ```
   world root {
     import craft:plugin/types@0.2.0;
     import craft:plugin/commands@0.2.0;
     export craft:plugin/entry@0.2.0;
   }
   ```
2. `diff reference/solidcraft-docs/plugin.wit /tmp/sc-upstream/crates/craft-plugin/wit/plugin.wit` printed nothing ("same"): the WIT did not change between 7830a1cc (v0.66.0) and 641e72b7 (v0.67.0).
3. Voronoi Cutouts, world `command-dialog-plugin`, crate-type `["cdylib", "rlib"]`: `cargo test --lib` builds and runs natively on x86_64 with the `wit_bindgen::generate!` bindings in the crate (5 tests pass); the wasm build gives a component whose WIT is
   ```
   import craft:plugin/types@0.2.0;  import craft:plugin/commands@0.2.0;
   export craft:plugin/dialog-provider@0.2.0;  export craft:plugin/entry@0.2.0;
   ```
   Size 163,029 bytes at `opt-level = "s"`, 200,000 bytes at `opt-level = 3`.
4. Mock host (tools/mock-host): wasmtime 48.0.11 with features component-model, cranelift, runtime, std; `bindgen!` against two small worlds (`commands` + `log` imported; `entry` or `dialog-provider` exported) added in a second WIT file in the same package folder as the unchanged `plugin.wit`. wasmtime 48's `bindgen!`/`Engine` return `wasmtime::Error`, which is not `std::error::Error`, so `anyhow::Result` with `?` failed to compile (E0277); `wasmtime::{Result, bail, format_err}` and `wasmtime::error::Context` work. Release build 35 s.
5. Panel with defaults (40 cells), mock run:
   ```
   "commands": {"sketch.create": 2, "sketch.fillet": 1, "sketch.finish": 2, "sketch.line": 41, "solid.extrude": 2},
   "fuel_used": 6096887, "host_calls": 48
   ```
   200 cells, relax 20: `"fuel_used": 131613259, "host_calls": 114` (before optimisation).
6. Dialog hook fuel (`update-fields`, no commands), before and after optimisation:
   | params | first build | grid + no-alloc clip + skip far bisectors + opt-level 3 + no trig in fitting |
   |---|---|---|
   | `{}` (40 cells, relax 3) | 4,396,233 | 2,247,333 |
   | `{"cells":200}` | 28,933,545 | 13,261,680 |
   | `{"cells":200,"relax":20}` | 127,332,180 | (capped, see 7) |
   The documented hook budget is 10,000,000 fuel. The hook was then capped to cells × (relax+1) ≤ 300 and labels the hint "about" past that: `{"cells":200,"relax":20}` → 4,866,181 fuel, `about 71 holes`.
7. A bug the mock host's SVG preview showed and unit tests did not: with 60 cells, evenness 12, rounding 2.5 mm, holes were missing. Cause: corner-trimming dropped cells whose fillets did not fit (e.g. a 6-corner cell 6.7 mm tall). Replaced by the exact construction (shrink by r, keep sides that survive, intersect them); the same settings then gave 60 holes of 60.
8. `mock-host test dist/voronoi-cutouts/plugin.wasm tests --replies mock/box-faces.json`:
   ```
   pass  cut-off-the-face (cut), 92106 fuel
   pass  cut-top-face (cut), 2898478 fuel; expect.model not checked
   pass  panel-border-too-wide (panel), 4919 fuel
   pass  panel-default (panel), 4029238 fuel; expect.model not checked
   pass  panel-sharp-corners (panel), 2087392 fuel; expect.model not checked
   5 passed, 0 failed
   ```
9. Icon `icons/voronoi.svg` checked with `design-language/check_icons.py --strict` (PR 2): first draft `ok` with a style finding "stroke-width 1.6 is a hairline at 16-24 px"; redrawn at 2.55: `ok`, 0 findings.
10. First run against SolidCraft itself (2026-12-17, solidcraft-cli 0.67.0 built from upstream 641e72b7 by the "Get SolidCraft app and CLI running" thread; Linux x86_64). `plugin check dist/voronoi-cutouts` failed with one error, reported by that thread:
    ```
    runtime.entries.panel.extensions: only an import or export slot claims file extensions and has a label
    ```
    The cause was an entry-level `"label"` on the two command entries. Moving each label to its ribbon slot (`"slots": [{"kind": "ribbon", "name": "Model", "label": "Voronoi Panel"}]`) fixed it; run by us:
    ```
    voronoi-cutouts 0.1.0 (command plugin): no problems
    entry   voronoi-cutouts.panel (command; fields: border, cells, height, relax, rounding, seed, thickness, wall, width)
    entry   voronoi-cutouts.cut (command; fields: cells, depth, extent, face, height, relax, rounding, seed, wall, width)
    pass  cut-off-the-face (cut), 246 ms
    pass  cut-top-face (cut), 1320 ms
    pass  panel-border-too-wide (panel), 247 ms
    pass  panel-default (panel), 2035 ms
    pass  panel-sharp-corners (panel), 640 ms
    voronoi-cutouts 0.1.0: 5 passed, 0 failed, 0 skipped
    ```
    The cases' `expect.model` volumes (computed by the plugin's own arithmetic for exact fillets, tolerance 1e-4) matched SolidCraft's measured volumes, and the 40-hole panel with one `sketch.fillet` call over 240 corners and a `cut-top-face` design written as `"format": "solidcraft/57"` both worked.
11. In SolidCraft v0.66.0 on the owner's Windows PC (2026-12-17, reported by the CLI thread and confirmed by the owner): with `runtime.ribbon_groups` (one "Voronoi" group holding both entries), the Model tab showed one "Voro..." button with a dropdown; clicking it opened no menu and no dialog, for computer use and for the owner. Running `voronoi-cutouts.panel` through the app's MCP worked. Version 0.1.1 drops `ribbon_groups`, so each entry gets its own button; `plugin check` passes and `plugin test --require-cases` passes 5 of 5 on solidcraft-cli 0.67.0.
12. Same PC, SolidCraft v0.66.0, driven by us through computer use (2026-12-17 11:08-11:11 local). With 0.1.1 installed and a panel already in the design, the Voronoi Panel dialog opened from the Plugins menu, but its preview showed: "Preview: Voronoi Cutouts: command sketch.create failed: another feature is called `Voronoi panel outline`". The owner reported the same: the plugin fails when used twice in one design. Cause: fixed `name`s on `sketch.create` and `solid.extrude`; SolidCraft refuses a feature name the design already has. 0.1.2 passes no names (bodies, sketches and features get SolidCraft's own names: Body1, Sketch3, Extrude2). After installing 0.1.2 (Preferences > Plugins > Install plugin..., review showed "Use of 6 SolidCraft commands", Update), the ribbon showed two buttons, "Voronoi Panel" and "Voronoi Cutout"; each opened its dialog at once; the hook hint showed "40 holes, 54 % of the plate open"; the live preview drew the new pattern in yellow; a second and a third panel and a cutout on a picked top face all finished ("Voronoi Panel finished.", "Voronoi Cutout finished."). Screenshots: /mnt/project-files/screenshots/voronoi-0.1.2-*.jpg.
