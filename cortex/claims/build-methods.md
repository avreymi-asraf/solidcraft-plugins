---
type: claims
---
# Build methods and toolchains

How plugins are built: languages, crates, targets, component tooling and build scripts.

## rust-core-module-wrapped-with-wasm-tools
Gridfinity builds its component by compiling a core module for `wasm32-unknown-unknown` with cargo and then wrapping it with `wasm-tools component new`, with no cargo-component and no WASI target.
- status: draft
- basis: One community plugin's build script and README, first-hand for its own build; not built by us.
  - [[sources/gridfinity-658edf9]], `build.sh` lines 6-7; README.md, "Build"
    > ~/.cargo/bin/wasm-tools component new target/wasm32-unknown-unknown/release/gridfinity.wasm -o ../package/gridfinity/plugin.wasm
- conditions: Gridfinity 1.7.6 (commit 658edf9), host 0.53.0, captured 2026-12-17. Toolchain versions are not stated. The resulting `plugin.wasm` in the released package is 785,789 bytes.

## wit-bindgen-without-default-features
Gridfinity binds the host with `wit-bindgen` 0.63 with default features off and only `macros` and `realloc` on, with `serde_json` as its only other dependency.
- status: draft
- basis: One community plugin's Cargo.toml, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/Cargo.toml`, `[dependencies]`
    > wit-bindgen = { version = "0.63", default-features = false, features = ["macros", "realloc"] }
- conditions: Gridfinity 1.7.6, 2026-12-17. Release profile `opt-level = "s"`, `lto = true`, `strip = true`.

## cdylib-plus-rlib-for-native-tests
Gridfinity's crate is both `cdylib` and `rlib`, and the WIT bindings and guest exports compile only for `wasm32`, so all planning code builds and is unit-tested natively and is also callable from cargo examples.
- status: draft
- basis: One community plugin's Cargo.toml and source, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/Cargo.toml` `[lib]`; `plugin/src/lib.rs` lines 15-18 (`#[cfg(target_arch = "wasm32")] mod bindings`); `plugin/examples/plan.rs`, `plugin/examples/panel_ui.rs`
    > crate-type = ["cdylib", "rlib"]
- conditions: Gridfinity 1.7.6, 2026-12-17. The guest module (`mod guest`, lib.rs line 1433) uses the bindings, so it too exists only on wasm32; the native tests do not reach it.

## build-script-tests-before-building
Gridfinity's `build.sh` runs `cargo test` first and stops on a failure (`set -e`) before it builds, componentizes and zips.
- status: draft
- basis: One community plugin's build script, first-hand.
  - [[sources/gridfinity-658edf9]], `build.sh` lines 2-5
    > # Build the plugin package: tests, wasm32 core module, component, zip.
- conditions: Gridfinity 1.7.6, 2026-12-17. The host-side tests (`solidcraft-cli plugin test`) are not part of the script.

## remap-path-prefix-in-release-build
Gridfinity's release build sets `RUSTFLAGS="--remap-path-prefix=$HOME=~"`, so the builder's home path is not embedded in the shipped wasm.
- status: draft
- basis: One community plugin's build script, first-hand for the flag; the reason is our reading, the script gives none.
  - [[sources/gridfinity-658edf9]], `build.sh` line 6
    > RUSTFLAGS="--remap-path-prefix=$HOME=~" ~/.cargo/bin/cargo build --release --target wasm32-unknown-unknown
- conditions: Gridfinity 1.7.6, 2026-12-17.
