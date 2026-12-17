---
type: claims
---
# Build methods and toolchains

How a plugin component is built: languages, toolchains, and what each must leave out.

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
