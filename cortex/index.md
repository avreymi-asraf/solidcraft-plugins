# Cortex index

> The map: one line per page, claims file and open question, under the area it belongs to. Updated in the same commit as the change.

## Plugin kinds and contract
- Claims: [[claims/plugin-contract]]: plugin kinds, capabilities and WIT worlds, manifest fields, entry effects, permissions, limits, storage, importers and exporters, panels
- Claims: [[claims/dialogs-and-inputs]]: input schemas and dialogs, `x-solidcraft-*` annotations, conditions, dialog hooks, selection and folder fields, preview, placement, entries as agent tools

## Build methods and toolchains
- Claims: [[claims/build-methods]]: languages, toolchains, build target, component wrapping, crate setup, WIT files and binding generators
- [[pages/build-methods-compared]]: which method to choose, what each rests on, and that none has been run by us yet
- [[pages/method-rust-wit-bindgen-wasm-tools]]: the Rust route end to end (crate, wit-bindgen, `wasm32-unknown-unknown`, `wasm-tools component new`), its failure messages and community practices
- [[pages/method-community-template]]: starting from `AlpDmr/solidcraft-plugin-template`: what it fixes, its version gap and its pitfalls
- [[pages/method-typescript-jco]]: the JavaScript/TypeScript route with jco: the vendor's two sentences, and what is unknown
- [[pages/build-wit-copy-and-versions]]: which WIT to copy, which world to target, and what a version mismatch does
- Open: [[questions/rust-route-end-to-end-experiment]]: the first recorded Rust build on v0.66.0
- Open: [[questions/does-jco-component-load-without-wasi]]: does the jco route pass `plugin check` and fit the budget?
- Open: [[questions/build-wit-version-mismatch]]: package version only, or exact host release?
- Open: [[questions/template-host-version-span]]: does the template's 0.50.0-to-0.55.0 span hold?
- Open: [[questions/are-guest-examples-in-solidcraft-source]]: the book and the test guide disagree on official examples
- Open: [[questions/how-are-shader-and-theme-plugins-built]]: no-runtime kinds; sources not yet added

## Check, test and debug
- Claims: [[claims/check-test-debug]]: `plugin check`, `plugin test`, test cases, error kinds, budgets, diagnosing failures

## Package, install and publish
- Claims: [[claims/package-publish]]: the zip, install review and hashes, grants, GitHub releases and updates, host-version gates, Workshop publishing

## Patterns from community plugins
- Claims: [[claims/community-patterns]]: what working community plugins and the template do that the docs do not say

## Open questions
- [[questions/which-commands-capability-to-declare]]: target `commands@0.1` or `commands@0.2` in a new plugin?
