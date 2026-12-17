---
type: claims
---
# Build methods and toolchains

Ways to build a working plugin: languages, toolchains, templates, and what each costs to set up.

## rust-core-wasm-then-component-new
Teardrop is built as a core module for `wasm32-unknown-unknown` with `cargo build --release`, then wrapped into a component with `wasm-tools component new`; its README names no WASI target and no adapter.
- status: draft
- basis: The plugin author's build instructions in the README, first-hand for this author's method; we have not run the build.
  - [[sources/teardrop-holes-314b7d0]], `README.md`, section "Build and test"
    > cargo build --release --target wasm32-unknown-unknown
    > wasm-tools component new target/wasm32-unknown-unknown/release/teardrop_holes_src.wasm -o ../teardrop-holes/teardrop-holes.wasm
- conditions: wit-bindgen 0.63, Rust edition 2024, craft:plugin@0.2.0 from SolidCraft 0.53.0. Captured 2026-12-17.

## cargo-crate-shape
Teardrop's crate is a `cdylib` with only `wit-bindgen` and `serde_json` as dependencies, an empty `[workspace]` table so it builds apart from any workspace around it, and a release profile tuned for size (`opt-level = "s"`, `lto`, `strip`); the shipped component is 155,990 bytes.
- status: draft
- basis: The plugin's `Cargo.toml`, first-hand; the size is of the `.wasm` in the released package as we found it in the snapshot (not stored as text).
  - [[sources/teardrop-holes-314b7d0]], `source/src/Cargo.toml`
    > # A crate of its own, not part of any workspace around it. [...] crate-type = ["cdylib"]
- conditions: wit-bindgen 0.63, serde_json 1. Size measured from `package/teardrop-holes.wasm` on 2026-12-17.

## vendored-wit-generate
Teardrop keeps a copy of the host's WIT in its own repo (`src/wit/plugin.wit`, `craft:plugin@0.2.0` from SolidCraft 0.53.0) and generates its bindings from that copy at build time, so it builds without fetching the host's interface.
- status: draft
- basis: The plugin's code and README, first-hand.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, first line of code; `README.md`, "Build and test"
    > The plugin is a Rust WebAssembly component built against SolidCraft's plugin interface (`src/wit/plugin.wit`, `craft:plugin@0.2.0` from SolidCraft 0.53.0).
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## json-in-json-out-serde
Teardrop treats params, dialog values and every host command's arguments and replies as JSON text parsed with `serde_json::Value`, through one helper that calls `commands::run` and turns a reply that is not JSON into a `trap`.
- status: draft
- basis: One community plugin's code, first-hand.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `run`
    > let reply = commands::run(command, &args.to_string())?;
- conditions: craft:plugin@0.2.0 (`run: func(command: string, args: json)`, json being a string). Captured 2026-12-17.
