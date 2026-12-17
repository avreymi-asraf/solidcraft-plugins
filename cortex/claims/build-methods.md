---
type: claims
---
# Build methods and toolchains

How a plugin component is built: target, component wrapping, WIT files and binding generators.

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
