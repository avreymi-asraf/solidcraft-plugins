---
type: claims
---
# Build methods and toolchains

How a plugin is built: languages, toolchains, bindings, templates, and what each pins.

## rust-core-module-then-wasm-tools-component
The community Rust template builds a plugin in two steps: `cargo build --release --target wasm32-unknown-unknown` makes a core WebAssembly module, and `wasm-tools component new` turns it into the component `plugin.wasm` that ships.
- status: draft
- basis: The template's own build scripts, first-hand for what it does; we have not run them.
  - [[sources/alpdmr-plugin-template-8eda628]], scripts/build.sh
    > cargo build --release --target wasm32-unknown-unknown
    > [...] wasm-tools component new target/wasm32-unknown-unknown/release/plugin.wasm -o "dist/$id/plugin.wasm"
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "What you need"
    > `wasm-tools`, which turns the built WebAssembly module into a component
- conditions: Template at 8eda628: Rust stable, wit-bindgen 0.63, wasm-tools 1.263.0 in CI; no `cargo component`, no WASI target.

## rust-bindings-from-vendored-wit
The template generates its Rust bindings with `wit_bindgen::generate!` from a copy of SolidCraft's `plugin.wit` kept in the repository's `wit/` folder, for the world `command-plugin`, and that copy is not to be edited.
- status: draft
- basis: The template's code and README, first-hand for its own set-up.
  - [[sources/alpdmr-plugin-template-8eda628]], src/lib.rs
    > wit_bindgen::generate!({ path: "wit", world: "command-plugin" });
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Make it yours" table
    > The interface between SolidCraft and plugins, copied from SolidCraft 0.55.0. Don't edit it.
- conditions: Template at 8eda628, WIT from SolidCraft 0.55.0, wit-bindgen 0.63.

## crate-name-sets-module-file
In the Rust template the crate is named `plugin` with `crate-type = ["cdylib"]`, so the built file is `plugin.wasm`, the name `plugin.json` gives as `runtime.module`.
- status: draft
- basis: The template's own Cargo.toml and manifest, first-hand.
  - [[sources/alpdmr-plugin-template-8eda628]], Cargo.toml
    > # The crate name sets the built file's name, `plugin.wasm`; plugin.json names it as the module.
    > [...] crate-type = ["cdylib"]
  - [[sources/alpdmr-plugin-template-8eda628]], plugin.json
    > "module": "plugin.wasm",
- conditions: Template at 8eda628.

## template-rust-toolchain-floats
The template's `rust-toolchain.toml` asks for the `stable` channel, not a fixed Rust version, with the `wasm32-unknown-unknown` target and the `minimal` profile, so rustup installs them on the first build and the Rust version moves with stable.
- status: draft
- basis: The template's own toolchain file and README, first-hand.
  - [[sources/alpdmr-plugin-template-8eda628]], rust-toolchain.toml
    > channel = "stable"
    > targets = ["wasm32-unknown-unknown"]
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "What you need"
    > `rust-toolchain.toml` asks rustup for the
    > stable toolchain and the WebAssembly target, so the first build installs them.
- conditions: Template at 8eda628.

## template-crate-pins
The template's Rust dependencies are `wit-bindgen = "0.63"` and `serde_json = "1"`, with `edition = "2024"`; its Cargo.lock resolves them to wit-bindgen 0.63.0 and serde_json 1.0.154.
- status: draft
- basis: The template's own Cargo.toml (stored) and Cargo.lock (read in the snapshot, not stored), first-hand.
  - [[sources/alpdmr-plugin-template-8eda628]], Cargo.toml, [package] and [dependencies]
    > edition = "2024"
    > [...] serde_json = "1"
    > wit-bindgen = "0.63"
- conditions: Template at 8eda628; Cargo.lock in examples/community/template/source/Cargo.lock.

## template-ci-pins-cli-and-wasm-tools
The template's CI pins `wasm-tools` 1.263.0 and `solidcraft-cli` from SolidCraft 0.55.0, on `ubuntu-24.04`.
- status: draft
- basis: The template's own workflow, first-hand.
  - [[sources/alpdmr-plugin-template-8eda628]], .github/workflows/ci.yml, env and build job
    > SOLIDCRAFT_VERSION: "0.55.0"
    > [...] tool: wasm-tools@1.263.0
    > [...] runs-on: ubuntu-24.04
- conditions: Template at 8eda628, GitHub Actions.

## template-host-version-span
The template targets two SolidCraft versions at once: its WIT and its CI's `solidcraft-cli` come from 0.55.0, while `plugin.json` declares `min_host_version` 0.50.0 and the README asks for SolidCraft 0.50.0 or later.
- status: draft
- basis: The template's own files, first-hand for what it declares; whether a 0.50.0 host runs a component built against the 0.55.0 WIT is not shown anywhere in it.
  - [[sources/alpdmr-plugin-template-8eda628]], plugin.json
    > "min_host_version": "0.50.0",
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Newer SolidCraft versions"
    > `wit/plugin.wit` and the `solidcraft-cli` the workflow uses come from SolidCraft 0.55.0.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "What you need"
    > SolidCraft 0.50.0 or later.
- conditions: Template at 8eda628.

## template-upgrade-to-newer-host
To use what a later SolidCraft release adds, the template says to copy `crates/craft-plugin/wit/plugin.wit` from that release's source into `wit/`, raise `min_host_version`, and raise `SOLIDCRAFT_VERSION` in the CI workflow.
- status: draft
- basis: The template author's README, first-hand for the template's procedure; the WIT's path in SolidCraft's source is the author's statement.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Newer SolidCraft versions"
    > Copy `crates/craft-plugin/wit/plugin.wit` from that release's source into `wit/`.
- conditions: Template at 8eda628, written against SolidCraft 0.55.0.

## build-reads-id-from-manifest-line
The template's `build.sh` takes the plugin id from `plugin.json` with a `sed` pattern that matches only an `"id"` line indented by exactly two spaces, so reformatting `plugin.json` (minified, or another indent) stops the build with "plugin.json has no \"id\" line"; `build.ps1` parses the JSON instead.
- status: draft
- basis: Read from the template's two build scripts; an inference from the sed pattern, not observed in a run.
  - [[sources/alpdmr-plugin-template-8eda628]], scripts/build.sh
    > id=$(sed -n 's/^  "id": *"\([^"]*\)".*/\1/p' plugin.json)
  - [[sources/alpdmr-plugin-template-8eda628]], scripts/build.ps1
    > $id = (Get-Content plugin.json -Raw | ConvertFrom-Json).id
- conditions: Template at 8eda628.

## build-sh-loses-exec-bit-on-windows
A copy of the template made on Windows into a new Git repository loses `scripts/build.sh`'s executable bit, and the CI workflow then fails with "Permission denied" until `git update-index --chmod=+x scripts/build.sh` is run.
- status: draft
- basis: The template author's README, reporting a failure and its fix; not observed by us.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Start your plugin", step 1
    > A copy
    >    made on Windows into a new Git repository loses `scripts/build.sh`'s executable bit, and the
    >    workflow then fails with "Permission denied": run `git update-index --chmod=+x scripts/build.sh`
- conditions: Template at 8eda628, GitHub Actions running `scripts/build.sh` directly.
