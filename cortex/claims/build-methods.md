---
type: claims
---
# Build methods and toolchains

How a plugin's component is built: languages, toolchains, crate setup, templates, and the build failures they cause.

## any-language-to-wasm-component
A SolidCraft plugin can be written in any language that compiles to a WebAssembly component; the official guide and its examples use Rust.
- status: checked
- basis: The vendor's own tutorial, first-hand. It gives only Rust; no other language is shown working.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "What a plugin is", last paragraph
    > Plugins can be written in any language that compiles to a WebAssembly component. This guide uses Rust.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## rust-toolchain-three-tools
The official Rust route needs three tools: Rust with the `wasm32-unknown-unknown` target, `wasm-tools` (`cargo install wasm-tools`) to wrap the module as a component, and `solidcraft-cli`, which ships with SolidCraft and checks and tests plugins.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us; no tool versions are given.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "What you need"
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## build-wasm32-unknown-unknown-not-wasi
A plugin must be built for `wasm32-unknown-unknown`, not a WASI target, because SolidCraft links no WASI and refuses a component that imports any WASI interface, including one pulled in by a `std` feature that needs it.
- status: checked
- basis: The vendor's own tutorial, first-hand, in the build step and the troubleshooting table, which quotes the `plugin check` error. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 5: build it"
    > Build for `wasm32-unknown-unknown`, not a WASI target: SolidCraft links no WASI, so a component that imports any is refused.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "When something goes wrong", row "component imports instance `wasi:...`"
    > The crate was built for a WASI target, or uses something in `std` that needs it.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## wasm-tools-component-new-required
The `cargo build` output is a core WebAssembly module, which must be turned into a component with `wasm-tools component new <module> -o <package>/<id>.wasm`; without that step `plugin check` reports "this is a core WebAssembly module, not a component".
- status: checked
- basis: The vendor's own tutorial, first-hand: build step and troubleshooting row. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 5: build it"
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "When something goes wrong", first row
    > "this is a core WebAssembly module, not a component"
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## rust-crate-setup
The official Rust crate depends on `wit-bindgen` and `serde_json`, sets `crate-type = ["cdylib"]`, and uses a release profile with `opt-level = "s"`, `lto = true` and `strip = true` to keep the component small.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us; no crate versions are pinned in the text.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 2: the crate"
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## wit-bindgen-generate-and-export
In Rust, a plugin binds the contract with `wit_bindgen::generate!({ path: "wit", world: "<world>" })`, implements the world's exported `Guest` trait (for a command plugin, `exports::craft::plugin::entry::Guest`), and registers it with `export!(<type>)`.
- status: checked
- basis: The vendor's own example code, which the chapter says is built in SolidCraft's CI against the current WIT. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 4: write the component", code
    > wit_bindgen::generate!({ path: "wit", world: "command-plugin" });
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "What a plugin is", last paragraph (examples built with `cargo xtask plugin-examples`)
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), `craft:plugin@0.2.0`, captured 2026-12-17.

## wit-version-mismatch-refused
A component built from the WIT of another SolidCraft version is reported by `plugin check` as "built against craft:plugin@...", and the fix is to copy the target version's `plugin.wit` and rebuild.
- status: checked
- basis: The vendor's own tutorial, first-hand (troubleshooting table; `plugin check` also lists the WIT version among what it checks). Nothing run by us; how far apart versions may be is not said.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "When something goes wrong", row "built against craft:plugin@..."
    > The WIT came from another SolidCraft version. Copy this version's `plugin.wit` and rebuild.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. The manifest table says plugins built for the 0.1 capabilities still run, so not every older WIT is refused.

## package-folder-apart-from-source
The official layout keeps the package folder (`<id>/` with `plugin.json`, the built `<id>.wasm` and `tests/`) apart from the source crate (`<id>-src/` with `Cargo.toml`, `src/lib.rs` and `wit/plugin.wit`).
- status: checked
- basis: The vendor's own tutorial, first-hand; a recommendation, not a requirement the host enforces.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Lay out the folders"
    > Keep the package (what ships) apart from the source (what builds it)
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## official-examples-in-source-tree
The book's first two example plugins, Plate Maker (a command) and Box Importer (an importer), live in SolidCraft's source under `docs/book/plugin-examples` and are rebuilt against the current WIT with every change to it (`cargo xtask plugin-examples`).
- status: checked
- basis: The vendor's own statement about its own CI. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "What a plugin is", last paragraph
    > Both examples are in SolidCraft's source, in `docs/book/plugin-examples`, and are built against
    > the current WIT with every change to it (`cargo xtask plugin-examples`)
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. "Both examples" is written before the third, Job List (a panel), is introduced; the book does not say whether it is in that folder too.

## design-json-from-cli-script
To see the JSON an importer must write for a design, build that design with a command script and save it as JSON: `solidcraft-cli run box.json --save design.json`, where the script is `{"commands": [{"command": ..., "params": {...}}]}`.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "An importer", paragraph before the code
    > `solidcraft-cli run box.json --save design.json`
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## wasm32-unknown-unknown-no-wasi
A plugin component is built for `wasm32-unknown-unknown` and wrapped with `wasm-tools component new`, because the host links no WASI and refuses a component that imports any.
- status: checked
- basis: Vendor reference, first-hand; stated in the importer section, and `plugin check` checks every kind for "no WASI or network import".
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Importers", "Limits"
    > Build it for `wasm32-unknown-unknown` and wrap it with `wasm-tools component new`: the host links no WASI, so a component that imports any is refused.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Checking and testing a plugin", first bullet
    > with no WASI or network import
- conditions: Docs at 7830a1cc (v0.66.0). The build instruction is written in the importer section; that it applies to every kind is supported by `plugin check`'s rule, not said outright.

## wit-locations
The plugin WIT lives in the SolidCraft repository: `craft:plugin@0.2.0` with its worlds in `crates/craft-plugin/wit/plugin.wit`, the frozen 0.1 in `crates/craft-plugin/wit-0.1/plugin.wit`, and the additive `craft:host@0.1.0` (capabilities, limits) in `crates/craft-plugin/wit-host/plugin.wit`.
- status: checked
- basis: Vendor reference, first-hand; paths named in several sections.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Docked panels"
    > target `panel-plugin` in `crates/craft-plugin/wit/plugin.wit`
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Versions"
    > serves the frozen 0.1 WIT (`crates/craft-plugin/wit-0.1/plugin.wit`) to those
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Versions"
    > The small read-only query is a separate additive WIT package, `craft:host@0.1.0` (`crates/craft-plugin/wit-host/plugin.wit`):
- conditions: Repository tangency-labs/solidcraft at 7830a1cc (v0.66.0).

## worlds-by-kind
Each plugin kind and option targets its own WIT world: `command-plugin`, `importer-plugin` (or `importer-plugin-with-storage`), `exporter-plugin`, `panel-plugin`, `screen-plugin`, and additive variants such as `command-dialog-plugin`, `importer-dialog-plugin`, `panel-dialog-plugin`, `command-with-folders` and `importer-with-folders`.
- status: checked
- basis: Vendor reference, first-hand; each world is named in the section of its feature, and `plugin check` names the four base worlds it checks against.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Checking and testing a plugin", first bullet
    > the component against its world (`command-plugin`, `importer-plugin`, `importer-plugin-with-storage` or `exporter-plugin`)
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Docked panels"
    > Plugins that also provide a dialog field hook can target `panel-dialog-plugin`, which adds `export dialog-provider`.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Computed fields with an optional dialog hook"
    > use the `command-dialog-plugin` world when building a command plugin with the hook.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "File-aware importer forms" (`importer-dialog-plugin`), "Folder fields and read access for one run" (`command-with-folders`, `importer-with-folders`), "Live screens on a face" (`screen-plugin`)
- conditions: `craft:plugin@0.2.0`, docs at 7830a1cc (v0.66.0). The doc says a plugin needing several additive interfaces "can compose an additional world"; it does not show how.

## guest-binding-generators
The doc names `wit_bindgen::generate!` for Rust guests and `jco types` for TypeScript guests as the way to generate bindings from the current WIT.
- status: checked
- basis: Vendor reference, first-hand; one sentence, in the context of `control.usage()`.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Reading usage during a command"
    > Regenerate Rust guest bindings with `wit_bindgen::generate!` against the current WIT (or TypeScript bindings with `jco types`) to call it.
- conditions: Docs at 7830a1cc (v0.66.0). It does not say that a TypeScript (jco) component loads under the host's no-WASI rule; that is untested here.

## rust-component-without-wasi-adapter
A Rust plugin is built as a core module with WIT metadata and then wrapped as a component with `wasm-tools component new` without a WASI adapter.
- status: checked
- basis: The vendor's runtime reference, first-hand on what the host expects; one source, a description of the method, not a recorded build.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Author an original plugin"
    > Rust first builds a core module with WIT metadata; `wasm-tools component new`
    > wraps it as a component without a WASI adapter.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. No Rust or wasm-tools version is named.

## js-jco-with-wasi-features-off
A JavaScript plugin can be built with `jco componentize` provided its WASI features `stdio`, `random`, `clocks`, `http` and `fetch-event` are turned off.
- status: checked
- basis: The vendor's runtime reference, first-hand on what the host accepts; one source. It says the method "works" but records no build.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Author an original plugin"
    > JavaScript works with `jco componentize` with its WASI features turned off (`stdio`, `random`,
    > `clocks`, `http`, `fetch-event`).
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. No jco version is named.

## guest-imports-run-exports-entry
A guest calls host commands through the `run` function of the `craft:plugin` `commands` interface and exports the `entry` interface: in Rust `craft::plugin::commands::run` and `exports::craft::plugin::entry::Guest`, in JavaScript `run` imported from `craft:plugin/commands@0.1.0` and an exported `entry`.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source. Its example names the 0.1 interfaces, while the same document makes 0.2.0 the current WIT; the host serves both.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Author an original plugin"
    > A Rust guest calls `craft::plugin::commands::run` and implements
    > `exports::craft::plugin::entry::Guest`; a JavaScript guest imports `run` from
    > `craft:plugin/commands@0.1.0` and exports `entry`. Its manifest says `"capabilities": ["commands@0.1"]`.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## any-language-producing-clean-components
Languages other than Rust and JavaScript may be used against the published WIT if they produce components with no imports the host does not publish; the host repository itself ships no plugin examples or converters.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source. It names no third language that has been shown to work.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Author an original plugin"
    > Plugin packages, examples and converters live outside this repository
    > [...]
    > Other languages may use the same published
    > [WIT](../crates/craft-plugin/wit/plugin.wit) if they produce compatible components without unsupported imports
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## repo-gives-wit-not-guest-source
According to the test guide at 7830a1cc, the SolidCraft repository supplies the host WIT and synthetic host-test fixtures but neither the `example-box` guest source nor guest build instructions, which live in independently distributed packages.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us. The project's examples/SOURCES.md lists official examples from docs/book/plugin-examples at the same commit, so this statement may be stale or limited to example-box.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Build from source"
    > This checkout supplies the [host WIT](../crates/craft-plugin/wit/plugin.wit) and synthetic
    > host-test fixtures; it does not supply the guest source or build instructions.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "What you need", second paragraph
    > The independent guest
    > source, package instructions and test-distribution launchers live outside this repository;
- conditions: SolidCraft commit 7830a1cc (v0.66.0), as stated in this guide.

## rust-core-module-then-wasm-tools-component
The community Rust template builds a plugin in two steps: `cargo build --release --target wasm32-unknown-unknown` makes a core WebAssembly module, and `wasm-tools component new` turns it into the component `plugin.wasm` that ships.
- status: checked
- basis: The template's own build scripts, first-hand for what it does; we have not run them.
  - [[sources/alpdmr-plugin-template-8eda628]], scripts/build.sh
    > cargo build --release --target wasm32-unknown-unknown
    > [...] wasm-tools component new target/wasm32-unknown-unknown/release/plugin.wasm -o "dist/$id/plugin.wasm"
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "What you need"
    > `wasm-tools`, which turns the built WebAssembly module into a component
- conditions: Template at 8eda628: Rust stable, wit-bindgen 0.63, wasm-tools 1.263.0 in CI; no `cargo component`, no WASI target.

## rust-bindings-from-vendored-wit
The template generates its Rust bindings with `wit_bindgen::generate!` from a copy of SolidCraft's `plugin.wit` kept in the repository's `wit/` folder, for the world `command-plugin`, and that copy is not to be edited.
- status: checked
- basis: The template's code and README, first-hand for its own set-up.
  - [[sources/alpdmr-plugin-template-8eda628]], src/lib.rs
    > wit_bindgen::generate!({ path: "wit", world: "command-plugin" });
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Make it yours" table
    > The interface between SolidCraft and plugins, copied from SolidCraft 0.55.0. Don't edit it.
- conditions: Template at 8eda628, WIT from SolidCraft 0.55.0, wit-bindgen 0.63.

## crate-name-sets-module-file
In the Rust template the crate is named `plugin` with `crate-type = ["cdylib"]`, so the built file is `plugin.wasm`, the name `plugin.json` gives as `runtime.module`.
- status: checked
- basis: The template's own Cargo.toml and manifest, first-hand.
  - [[sources/alpdmr-plugin-template-8eda628]], Cargo.toml
    > # The crate name sets the built file's name, `plugin.wasm`; plugin.json names it as the module.
    > [...] crate-type = ["cdylib"]
  - [[sources/alpdmr-plugin-template-8eda628]], plugin.json
    > "module": "plugin.wasm",
- conditions: Template at 8eda628.

## template-rust-toolchain-floats
The template's `rust-toolchain.toml` asks for the `stable` channel, not a fixed Rust version, with the `wasm32-unknown-unknown` target and the `minimal` profile, so rustup installs them on the first build and the Rust version moves with stable.
- status: checked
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
- status: checked
- basis: The template's own Cargo.toml (stored) and Cargo.lock (read in the snapshot, not stored), first-hand.
  - [[sources/alpdmr-plugin-template-8eda628]], Cargo.toml, [package] and [dependencies]
    > edition = "2024"
    > [...] serde_json = "1"
    > wit-bindgen = "0.63"
- conditions: Template at 8eda628; Cargo.lock in examples/community/template/source/Cargo.lock.

## template-ci-pins-cli-and-wasm-tools
The template's CI pins `wasm-tools` 1.263.0 and `solidcraft-cli` from SolidCraft 0.55.0, on `ubuntu-24.04`.
- status: checked
- basis: The template's own workflow, first-hand.
  - [[sources/alpdmr-plugin-template-8eda628]], .github/workflows/ci.yml, env and build job
    > SOLIDCRAFT_VERSION: "0.55.0"
    > [...] tool: wasm-tools@1.263.0
    > [...] runs-on: ubuntu-24.04
- conditions: Template at 8eda628, GitHub Actions.

## template-host-version-span
The template targets two SolidCraft versions at once: its WIT and its CI's `solidcraft-cli` come from 0.55.0, while `plugin.json` declares `min_host_version` 0.50.0 and the README asks for SolidCraft 0.50.0 or later.
- status: checked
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
- status: checked
- basis: The template author's README, first-hand for the template's procedure; the WIT's path in SolidCraft's source is the author's statement.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Newer SolidCraft versions"
    > Copy `crates/craft-plugin/wit/plugin.wit` from that release's source into `wit/`.
- conditions: Template at 8eda628, written against SolidCraft 0.55.0.

## build-reads-id-from-manifest-line
The template's `build.sh` takes the plugin id from `plugin.json` with a `sed` pattern that matches only an `"id"` line indented by exactly two spaces, so reformatting `plugin.json` (minified, or another indent) stops the build with "plugin.json has no \"id\" line"; `build.ps1` parses the JSON instead.
- status: checked
- basis: Read from the template's two build scripts; an inference from the sed pattern, not observed in a run.
  - [[sources/alpdmr-plugin-template-8eda628]], scripts/build.sh
    > id=$(sed -n 's/^  "id": *"\([^"]*\)".*/\1/p' plugin.json)
  - [[sources/alpdmr-plugin-template-8eda628]], scripts/build.ps1
    > $id = (Get-Content plugin.json -Raw | ConvertFrom-Json).id
- conditions: Template at 8eda628.

## build-sh-loses-exec-bit-on-windows
A copy of the template made on Windows into a new Git repository loses `scripts/build.sh`'s executable bit, and the CI workflow then fails with "Permission denied" until `git update-index --chmod=+x scripts/build.sh` is run.
- status: checked
- basis: The template author's README, reporting a failure and its fix; not observed by us.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Start your plugin", step 1
    > A copy
    >    made on Windows into a new Git repository loses `scripts/build.sh`'s executable bit, and the
    >    workflow then fails with "Permission denied": run `git update-index --chmod=+x scripts/build.sh`
- conditions: Template at 8eda628, GitHub Actions running `scripts/build.sh` directly.

## rust-core-wasm-then-component-new
Teardrop is built as a core module for `wasm32-unknown-unknown` with `cargo build --release`, then wrapped into a component with `wasm-tools component new`; its README names no WASI target and no adapter.
- status: checked
- basis: The plugin author's build instructions in the README, first-hand for this author's method; we have not run the build.
  - [[sources/teardrop-holes-314b7d0]], `README.md`, section "Build and test"
    > cargo build --release --target wasm32-unknown-unknown
    > wasm-tools component new target/wasm32-unknown-unknown/release/teardrop_holes_src.wasm -o ../teardrop-holes/teardrop-holes.wasm
- conditions: wit-bindgen 0.63, Rust edition 2024, craft:plugin@0.2.0 from SolidCraft 0.53.0. Captured 2026-12-17.

## cargo-crate-shape
Teardrop's crate is a `cdylib` with only `wit-bindgen` and `serde_json` as dependencies, an empty `[workspace]` table so it builds apart from any workspace around it, and a release profile tuned for size (`opt-level = "s"`, `lto`, `strip`); the shipped component is 155,990 bytes.
- status: checked
- basis: The plugin's `Cargo.toml`, first-hand; the size is of the `.wasm` in the released package as we found it in the snapshot (not stored as text).
  - [[sources/teardrop-holes-314b7d0]], `source/src/Cargo.toml`
    > # A crate of its own, not part of any workspace around it. [...] crate-type = ["cdylib"]
- conditions: wit-bindgen 0.63, serde_json 1. Size measured from `package/teardrop-holes.wasm` on 2026-12-17.

## vendored-wit-generate
Teardrop keeps a copy of the host's WIT in its own repo (`src/wit/plugin.wit`, `craft:plugin@0.2.0` from SolidCraft 0.53.0) and generates its bindings from that copy at build time, so it builds without fetching the host's interface.
- status: checked
- basis: The plugin's code and README, first-hand.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, first line of code; `README.md`, "Build and test"
    > The plugin is a Rust WebAssembly component built against SolidCraft's plugin interface (`src/wit/plugin.wit`, `craft:plugin@0.2.0` from SolidCraft 0.53.0).
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## json-in-json-out-serde
Teardrop treats params, dialog values and every host command's arguments and replies as JSON text parsed with `serde_json::Value`, through one helper that calls `commands::run` and turns a reply that is not JSON into a `trap`.
- status: checked
- basis: One community plugin's code, first-hand.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `run`
    > let reply = commands::run(command, &args.to_string())?;
- conditions: craft:plugin@0.2.0 (`run: func(command: string, args: json)`, json being a string). Captured 2026-12-17.

## rust-core-module-wrapped-with-wasm-tools
Gridfinity builds its component by compiling a core module for `wasm32-unknown-unknown` with cargo and then wrapping it with `wasm-tools component new`, with no cargo-component and no WASI target.
- status: checked
- basis: One community plugin's build script and README, first-hand for its own build; not built by us.
  - [[sources/gridfinity-658edf9]], `build.sh` lines 6-7; README.md, "Build"
    > ~/.cargo/bin/wasm-tools component new target/wasm32-unknown-unknown/release/gridfinity.wasm -o ../package/gridfinity/plugin.wasm
- conditions: Gridfinity 1.7.6 (commit 658edf9), host 0.53.0, captured 2026-12-17. Toolchain versions are not stated. The resulting `plugin.wasm` in the released package is 785,789 bytes.

## wit-bindgen-without-default-features
Gridfinity binds the host with `wit-bindgen` 0.63 with default features off and only `macros` and `realloc` on, with `serde_json` as its only other dependency.
- status: checked
- basis: One community plugin's Cargo.toml, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/Cargo.toml`, `[dependencies]`
    > wit-bindgen = { version = "0.63", default-features = false, features = ["macros", "realloc"] }
- conditions: Gridfinity 1.7.6, 2026-12-17. Release profile `opt-level = "s"`, `lto = true`, `strip = true`.

## cdylib-plus-rlib-for-native-tests
Gridfinity's crate is both `cdylib` and `rlib`, and the WIT bindings and guest exports compile only for `wasm32`, so all planning code builds and is unit-tested natively and is also callable from cargo examples.
- status: checked
- basis: One community plugin's Cargo.toml and source, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/Cargo.toml` `[lib]`; `plugin/src/lib.rs` lines 15-18 (`#[cfg(target_arch = "wasm32")] mod bindings`); `plugin/examples/plan.rs`, `plugin/examples/panel_ui.rs`
    > crate-type = ["cdylib", "rlib"]
- conditions: Gridfinity 1.7.6, 2026-12-17. The guest module (`mod guest`, lib.rs line 1433) uses the bindings, so it too exists only on wasm32; the native tests do not reach it.

## build-script-tests-before-building
Gridfinity's `build.sh` runs `cargo test` first and stops on a failure (`set -e`) before it builds, componentizes and zips.
- status: checked
- basis: One community plugin's build script, first-hand.
  - [[sources/gridfinity-658edf9]], `build.sh` lines 2-5
    > # Build the plugin package: tests, wasm32 core module, component, zip.
- conditions: Gridfinity 1.7.6, 2026-12-17. The host-side tests (`solidcraft-cli plugin test`) are not part of the script.

## remap-path-prefix-in-release-build
Gridfinity's release build sets `RUSTFLAGS="--remap-path-prefix=$HOME=~"`, so the builder's home path is not embedded in the shipped wasm.
- status: checked
- basis: One community plugin's build script, first-hand for the flag; the reason is our reading, the script gives none.
  - [[sources/gridfinity-658edf9]], `build.sh` line 6
    > RUSTFLAGS="--remap-path-prefix=$HOME=~" ~/.cargo/bin/cargo build --release --target wasm32-unknown-unknown
- conditions: Gridfinity 1.7.6, 2026-12-17.

## component-imports-only-used-interfaces
A Rust component built with wit-bindgen 0.63 against a full world (`command-plugin`, `command-dialog-plugin`) imports only the interfaces the code calls: two built plugins that call only `commands::run` (one with a dialog hook) import just `types` and `commands`. Whether SolidCraft then asks for fewer grants is not tested.
- status: draft
- basis: Our own experiment, first-hand: `wasm-tools component wit` on two built components. Whether SolidCraft relies on this is not tested.
  - [[sources/experiment-voronoi-cutouts-2026-12-17]], Text items 1 and 3
- conditions: wit-bindgen 0.63.0, wasm-tools 1.264.0, rustc 1.97.0, Linux x86_64, 2026-12-17.

## native-cargo-test-with-wit-bindgen
With `crate-type = ["cdylib", "rlib"]`, `cargo test --lib` builds and runs a plugin crate's tests natively (x86_64) with the `wit_bindgen::generate!` bindings in the same crate.
- status: draft
- basis: Our own experiment, first-hand.
  - [[sources/experiment-voronoi-cutouts-2026-12-17]], Text item 3
- conditions: wit-bindgen 0.63.0, rustc 1.97.0, Linux x86_64, 2026-12-17.

## wit-unchanged-066-to-067
`plugin.wit` (`craft:plugin@0.2.0`) is identical (empty `diff`) at SolidCraft 7830a1cc (v0.66.0) and 641e72b7 (v0.67.0); that a plugin built against one links against the other is expected but not run.
- status: draft
- basis: Our own diff of the two files, first-hand. "Links against both" is inferred from the identical WIT, not run.
  - [[sources/experiment-voronoi-cutouts-2026-12-17]], Text item 2
- conditions: 2026-12-17.

## build-times-and-sizes
On a Linux x86_64 sandbox a first `cargo install wasm-tools` takes about 2 minutes; a small plugin's release build about 13 s; components measured 70,561 bytes (plate-maker) and 163,029 bytes (Voronoi Cutouts at `opt-level = "s"`; 200,000 bytes, about 23 % larger, at `opt-level = 3`). One machine, one build each.
- status: draft
- basis: Our own experiment, first-hand, one machine.
  - [[sources/experiment-voronoi-cutouts-2026-12-17]], Text items 1 and 3
- conditions: rustc 1.97.0, wasm-tools 1.264.0, 2026-12-17.
