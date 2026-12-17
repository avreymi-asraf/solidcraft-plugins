# SolidCraft plugin examples

Example plugins collected to learn how SolidCraft plugins are built. Every example has its
**package** (what ships in the `.zip`: `plugin.json` + a WebAssembly component + icons) and, where
available, its **source** (the crate that builds the component). Large binaries in the community
sources (images, demo files, corpora, prebuilt zips) were left out; the built `.wasm` lives only in
`package/`.

Snapshot taken 2026-12-17. SolidCraft upstream was at `7830a1cc` (latest release `v0.66.0`).

## What is here

### `official/` (from `tangency-labs/solidcraft`, MIT / Apache-2.0)

| Example | Kind | What it shows |
|---|---|---|
| `plate-maker` | command plugin | The minimal case: one entry, one command (`solid.box`), a two-field dialog, a ribbon slot, a test case. |
| `box-importer` | importer | `formats@0.2`, `importer-plugin` world: read the source file in chunks, write a design JSON, return a loss report. |
| `job-list` | command plugin + panel | `ui@0.1` docked panel (toolbar + table), `storage@0.1` data saved in the design, `forms@0.1` edit-via-form. |
| `shaders/` (dusk, frost, panorama, plasma, trails, accent-sweep) | shader plugins | No WebAssembly at all: `plugin.json` + a `.wgsl` file for view backgrounds, tints, panel effects. |

The official `package/` folders have no `.wasm`; upstream builds them with `cargo xtask plugin-examples`.

### `community/` (from the SolidCraft Workshop, all MIT or Apache-2.0)

| Plugin | Workshop | Kind | Capabilities | Entries / commands | Notable |
|---|---|---|---|---|---|
| `teardrop-holes` | markusreichart/teardrop-holes | command | commands, dialog | 1 / 13 | Smallest real plugin. Face selection input, `x-solidcraft-visible-when`, `oneOf` choices, dialog hook. Good first read. |
| `code-maker` | mmmatth/code-maker | command | commands | 1 / 9 | QR/barcode/ArUco generation done in-guest, then sketched + extruded. Raised fuel (5e9). |
| `airfoil-sketch` | dduniverse/airfoil-sketch | command + panel | commands, dialog, ui, forms | 5 / 14 | Panel + edit-through-form; asks `host_calls: 64`. |
| `gridfinity` | tharje/gridfinity | command + panel + workspace | commands, dialog, storage, ui | 17 / 39 | A large, polished generator: own ribbon workspace, panel, live preview, design storage. Clear `build.sh`. |
| `fdm-toolkit` | hainlein/fdm-toolkit | command + panel | commands, user-storage, dialog, ui, design | 30 / 29 | Many entries in one plugin; per-user saved settings; design revisions. |
| `studio-showcase` | 3forzing/studio-showcase | command | commands, host | 1 / 9 | Uses permissions: `file` command group, a write-granted `exports` folder, `clock`. Renders images. |
| `autodesk-import` | patrickiel/autodesk-import | importer | formats, evaluate | 2 importers | Big importer (.ipt/.iam): `input_folder` permission, 600 s deadline, 128 MiB, larger stack. Multi-crate workspace. |
| `template` | (GitHub only) AlpDmr/solidcraft-plugin-template | command | commands | 1 | The community starter: build scripts for Linux/macOS/Windows, test cases, a CI workflow that downloads `solidcraft-cli` and runs `plugin check` / `plugin test`, tag-driven releases. |

All seven Workshop packages were downloaded from the Workshop API and their SHA-256 matched the
value the Workshop lists. Exact upstream commits are in [`SOURCES.md`](SOURCES.md).

## How a SolidCraft plugin is structured

**A plugin is a folder (shipped as a `.zip`) named after its `id`, holding `plugin.json` and one
WebAssembly component.** SolidCraft runs that component in a sandbox (wasmtime) with no network,
no WASI, and fuel/memory/time limits. Plugins ship no UI code: SolidCraft draws dialogs from JSON
schemas and panels from declarative layouts.

```text
my-plugin/              package (zipped, without tests/)
  plugin.json           manifest
  my-plugin.wasm        component built from the source
  i/ or icons/          optional SVG icons
  tests/*.json          test cases for `solidcraft-cli plugin test`
my-plugin-src/          Rust crate (cdylib) + wit/plugin.wit copied from SolidCraft
solidcraft-workshop.json  (repo root) Workshop listing: licence, category, permissions, release asset
```

### Three plugin families

1. **Command plugins** (`commands@0.2`, WIT world `command-plugin`). Export `entry.execute(entry, params_json)`
   and call SolidCraft's own commands through `commands::run("solid.box", json)`: the same commands
   the CLI and MCP use. One run is one undo step; any error rolls the whole run back.
   Add-ons on top: `dialog@0.1` (dialog hook / computed fields), `ui@0.1` (docked panels and
   workspaces, world `panel-plugin`), `storage@0.1` (data in the design), `user-storage@0.1`
   (per-user settings), `forms@0.1` (reopen an entry's form with values), `design@0.1` (revisions).
2. **Importers / exporters** (`formats@0.2`, worlds `importer-plugin` / `exporter-plugin`). An importer
   reads the opened file via `source::read` in ≤1 MiB chunks and writes a SolidCraft design JSON via
   `design::write`, returning a loss report. An exporter reads via read-only commands and returns bytes.
3. **Shader / theme plugins** (`shaders@0.x`, `themes@0.1`). Pure data: a manifest plus WGSL or theme
   files. No component, no Rust.

### The manifest in one glance

- `id`, `name`, `version`, `description`, `min_host_version`, `updates.github` (for auto-updates).
- `capabilities`: which host interfaces it uses.
- `runtime.module`: the `.wasm` file.
- `runtime.commands`: **every** SolidCraft command it may call, by exact id; anything else is refused.
- `runtime.entries`: each with `name`, `effect` (`edit`/`read`), `input_schema` (JSON Schema, becomes
  the dialog; SolidCraft extensions like `unit`, `x-solidcraft-selection`, `x-solidcraft-visible-when`),
  and `slots` (ribbon tab / menu). Importers use `kind: "importer"` + `extensions`.
- `runtime.limits`: `fuel`, `memory_mib`, `deadline_ms`, `host_calls`, `stack_kib`.
- `runtime.permissions`: `command_groups` (`file`, `doc`, `app`, `plugin`), named `files` folders,
  `clock`, `input_folder` (importers). `net` is always refused.
- `runtime.ui`: panels/workspaces (must match what the component's `ui-provider.describe` returns).

### Toolchain and workflow (what every example repo does)

1. `rustup target add wasm32-unknown-unknown`; `cargo install wasm-tools`.
2. Crate: `crate-type = ["cdylib"]`, deps `wit-bindgen` + `serde_json`, release profile `opt-level="s"`, `lto`, `strip`.
3. `wit_bindgen::generate!({ path: "wit", world: "command-plugin" })`, implement the `Guest` trait, `export!`.
4. `cargo build --release --target wasm32-unknown-unknown` then
   `wasm-tools component new <core>.wasm -o <pkg>/<id>.wasm`. (Not a WASI target: WASI imports are refused.)
5. `solidcraft-cli plugin check <pkg>` (static checks) and `solidcraft-cli plugin test <pkg> --require-cases`
   (runs `tests/*.json` cases in a scratch install, asserting reply, model volume/body count, files, or error kind).
6. Zip the package without `tests/`, install via Preferences › Plugins › Install plugin…
7. Publish: tag `vX.Y.Z`, attach `<id>-<version>.zip` to a GitHub release, add `solidcraft-workshop.json`,
   submit on workshop.solidcraft.io (it checks licence, tag, asset SHA-256, permissions).

All seven community plugins are written in **Rust**. The docs also give a TypeScript path
(`jco componentize` against the same WIT), but no example here uses it yet.

## Things worth testing hands-on next

- Getting `solidcraft-cli` here: it ships as a GitHub release asset of `tangency-labs/solidcraft`
  (`solidcraft-cli-<ver>-linux-x86_64.tar.gz`, used by the template's CI). This sandbox couldn't
  download release assets, so `plugin check`/`plugin test` haven't been run yet.
- Build `plate-maker` from source end to end, then the template.
- Try the TypeScript (`jco`) route to see whether it's a viable second method.
- Try a shader-only plugin (no compile step) as the simplest possible method.

## Reference copies

`../reference/solidcraft-docs/` holds the upstream docs at the same commit: `plugins.md`
(the big reference), `book-writing-a-plugin.md` (the step-by-step walkthrough), `plugin-runtime.md`,
`plugin-test-guide.md`, shader/panel/theme docs, RFC 0002, the current `plugin.wit`, and the upstream
`solidcraft-plugins` agent skill.
