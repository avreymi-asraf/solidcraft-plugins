---
type: claims
---
# Build methods and toolchains

How a plugin's component is built: languages, toolchains, crate setup, templates, and the build failures they cause.

## any-language-to-wasm-component
A SolidCraft plugin can be written in any language that compiles to a WebAssembly component; the official guide and its examples use Rust.
- status: draft
- basis: The vendor's own tutorial, first-hand. It gives only Rust; no other language is shown working.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "What a plugin is", last paragraph
    > Plugins can be written in any language that compiles to a WebAssembly component. This guide uses Rust.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## rust-toolchain-three-tools
The official Rust route needs three tools: Rust with the `wasm32-unknown-unknown` target, `wasm-tools` (`cargo install wasm-tools`) to wrap the module as a component, and `solidcraft-cli`, which ships with SolidCraft and checks and tests plugins.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us; no tool versions are given.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "What you need"
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## build-wasm32-unknown-unknown-not-wasi
A plugin must be built for `wasm32-unknown-unknown`, not a WASI target, because SolidCraft links no WASI and refuses a component that imports any WASI interface, including one pulled in by a `std` feature that needs it.
- status: draft
- basis: The vendor's own tutorial, first-hand, in the build step and the troubleshooting table, which quotes the `plugin check` error. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 5: build it"
    > Build for `wasm32-unknown-unknown`, not a WASI target: SolidCraft links no WASI, so a component that imports any is refused.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "When something goes wrong", row "component imports instance `wasi:...`"
    > The crate was built for a WASI target, or uses something in `std` that needs it.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## wasm-tools-component-new-required
The `cargo build` output is a core WebAssembly module, which must be turned into a component with `wasm-tools component new <module> -o <package>/<id>.wasm`; without that step `plugin check` reports "this is a core WebAssembly module, not a component".
- status: draft
- basis: The vendor's own tutorial, first-hand: build step and troubleshooting row. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 5: build it"
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "When something goes wrong", first row
    > "this is a core WebAssembly module, not a component"
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## rust-crate-setup
The official Rust crate depends on `wit-bindgen` and `serde_json`, sets `crate-type = ["cdylib"]`, and uses a release profile with `opt-level = "s"`, `lto = true` and `strip = true` to keep the component small.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us; no crate versions are pinned in the text.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 2: the crate"
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## wit-bindgen-generate-and-export
In Rust, a plugin binds the contract with `wit_bindgen::generate!({ path: "wit", world: "<world>" })`, implements the world's exported `Guest` trait (for a command plugin, `exports::craft::plugin::entry::Guest`), and registers it with `export!(<type>)`.
- status: draft
- basis: The vendor's own example code, which the chapter says is built in SolidCraft's CI against the current WIT. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 4: write the component", code
    > wit_bindgen::generate!({ path: "wit", world: "command-plugin" });
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "What a plugin is", last paragraph (examples built with `cargo xtask plugin-examples`)
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), `craft:plugin@0.2.0`, captured 2026-12-17.

## wit-version-mismatch-refused
A component built from the WIT of another SolidCraft version is reported by `plugin check` as "built against craft:plugin@...", and the fix is to copy the target version's `plugin.wit` and rebuild.
- status: draft
- basis: The vendor's own tutorial, first-hand (troubleshooting table; `plugin check` also lists the WIT version among what it checks). Nothing run by us; how far apart versions may be is not said.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "When something goes wrong", row "built against craft:plugin@..."
    > The WIT came from another SolidCraft version. Copy this version's `plugin.wit` and rebuild.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. The manifest table says plugins built for the 0.1 capabilities still run, so not every older WIT is refused.

## package-folder-apart-from-source
The official layout keeps the package folder (`<id>/` with `plugin.json`, the built `<id>.wasm` and `tests/`) apart from the source crate (`<id>-src/` with `Cargo.toml`, `src/lib.rs` and `wit/plugin.wit`).
- status: draft
- basis: The vendor's own tutorial, first-hand; a recommendation, not a requirement the host enforces.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Lay out the folders"
    > Keep the package (what ships) apart from the source (what builds it)
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## official-examples-in-source-tree
The book's example plugins live in SolidCraft's source under `docs/book/plugin-examples` and are rebuilt against the current WIT with every change to it (`cargo xtask plugin-examples`).
- status: draft
- basis: The vendor's own statement about its own CI. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "What a plugin is", last paragraph
    > are built against the current WIT with every change to it (`cargo xtask plugin-examples`)
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## design-json-from-cli-script
To see the JSON an importer must write for a design, build that design with a command script and save it as JSON: `solidcraft-cli run box.json --save design.json`, where the script is `{"commands": [{"command": ..., "params": {...}}]}`.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "An importer", paragraph before the code
    > `solidcraft-cli run box.json --save design.json`
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## wasm32-unknown-unknown-no-wasi
A plugin component is built for `wasm32-unknown-unknown` and wrapped with `wasm-tools component new`, because the host links no WASI and refuses a component that imports any.
- status: draft
- basis: Vendor reference, first-hand; stated in the importer section, and `plugin check` checks every kind for "no WASI or network import".
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Importers", "Limits"
    > Build it for `wasm32-unknown-unknown` and wrap it with `wasm-tools component new`: the host links no WASI, so a component that imports any is refused.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Checking and testing a plugin", first bullet
    > with no WASI or network import
- conditions: Docs at 7830a1cc (v0.66.0). The build instruction is written in the importer section; that it applies to every kind is supported by `plugin check`'s rule, not said outright.

## wit-locations
The plugin WIT lives in the SolidCraft repository: `craft:plugin@0.2.0` with its worlds in `crates/craft-plugin/wit/plugin.wit`, the frozen 0.1 in `crates/craft-plugin/wit-0.1/plugin.wit`, and the additive `craft:host@0.1.0` (capabilities, limits) in `crates/craft-plugin/wit-host/plugin.wit`.
- status: draft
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
- status: draft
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
- status: draft
- basis: Vendor reference, first-hand; one sentence, in the context of `control.usage()`.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Reading usage during a command"
    > Regenerate Rust guest bindings with `wit_bindgen::generate!` against the current WIT (or TypeScript bindings with `jco types`) to call it.
- conditions: Docs at 7830a1cc (v0.66.0). It does not say that a TypeScript (jco) component loads under the host's no-WASI rule; that is untested here.

## rust-component-without-wasi-adapter
A Rust plugin is built as a core module with WIT metadata and then wrapped as a component with `wasm-tools component new` without a WASI adapter.
- status: draft
- basis: The vendor's runtime reference, first-hand on what the host expects; one source, a description of the method, not a recorded build.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Author an original plugin"
    > Rust first builds a core module with WIT metadata; `wasm-tools component new`
    > wraps it as a component without a WASI adapter.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. No Rust or wasm-tools version is named.

## js-jco-with-wasi-features-off
A JavaScript plugin can be built with `jco componentize` provided its WASI features `stdio`, `random`, `clocks`, `http` and `fetch-event` are turned off.
- status: draft
- basis: The vendor's runtime reference, first-hand on what the host accepts; one source. It says the method "works" but records no build.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Author an original plugin"
    > JavaScript works with `jco componentize` with its WASI features turned off (`stdio`, `random`,
    > `clocks`, `http`, `fetch-event`).
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. No jco version is named.

## guest-imports-run-exports-entry
A guest calls host commands through the `run` function of the `craft:plugin` `commands` interface and exports the `entry` interface: in Rust `craft::plugin::commands::run` and `exports::craft::plugin::entry::Guest`, in JavaScript `run` imported from `craft:plugin/commands@0.1.0` and an exported `entry`.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source. Its example names the 0.1 interfaces, while the same document makes 0.2.0 the current WIT; the host serves both.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Author an original plugin"
    > A Rust guest calls `craft::plugin::commands::run` and implements
    > `exports::craft::plugin::entry::Guest`; a JavaScript guest imports `run` from
    > `craft:plugin/commands@0.1.0` and exports `entry`. Its manifest says `"capabilities": ["commands@0.1"]`.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## any-language-producing-clean-components
Languages other than Rust and JavaScript may be used against the published WIT if they produce components with no imports the host does not publish; the host repository itself ships no plugin examples or converters.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source. It names no third language that has been shown to work.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Author an original plugin"
    > Plugin packages, examples and converters live outside this repository
    > [...]
    > Other languages may use the same published
    > [WIT](../crates/craft-plugin/wit/plugin.wit) if they produce compatible components without unsupported imports
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## repo-gives-wit-not-guest-source
According to the test guide at 7830a1cc, the SolidCraft repository supplies the host WIT and synthetic host-test fixtures but neither the `example-box` guest source nor guest build instructions, which live in independently distributed packages.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us. The project's examples/SOURCES.md lists official examples from docs/book/plugin-examples at the same commit, so this statement may be stale or limited to example-box.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Build from source"
    > This checkout supplies the [host WIT](../crates/craft-plugin/wit/plugin.wit) and synthetic
    > host-test fixtures; it does not supply the guest source or build instructions.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "What you need", second paragraph
    > The independent guest
    > source, package instructions and test-distribution launchers live outside this repository;
- conditions: SolidCraft commit 7830a1cc (v0.66.0), as stated in this guide.
