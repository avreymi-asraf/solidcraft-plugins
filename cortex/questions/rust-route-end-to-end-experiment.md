---
type: question
status: open
created: 2026-12-17
asked_by: a consolidate
description: experiment rust wit-bindgen wasm-tools wasm32-unknown-unknown build plugin check test v0.66.0 toolchain versions
---
# Does the Rust route build a plugin that passes `plugin check` and `plugin test` on SolidCraft v0.66.0, and with which tool versions?

Every method page rests on docs and code read; the cortex holds no experiment. Before a skill tells an agent the Rust steps, one build should be run and recorded: it turns "the vendor and three authors describe it" into "we saw it", and gives the tool versions and failures a skill must name.

## What we have
- [[claims/build-methods#rust-toolchain-three-tools]] — the three tools, no versions.
- [[claims/build-methods#rust-crate-setup]], [[claims/build-methods#wit-bindgen-generate-and-export]] — crate and bindings, per the tutorial.
- [[claims/build-methods#build-wasm32-unknown-unknown-not-wasi]], [[claims/build-methods#wasm-tools-component-new-required]], [[claims/build-methods#rust-component-without-wasi-adapter]] — build target and wrapping.
- [[claims/build-methods#rust-core-module-then-wasm-tools-component]] — three community plugins build this way at 0.53.0 to 0.55.0 WIT.
- [[claims/build-methods#template-crate-pins]], [[claims/build-methods#template-ci-pins-cli-and-wasm-tools]] — the only pinned versions known (wit-bindgen 0.63, wasm-tools 1.263.0).
- [[claims/build-methods#wit-bindgen-without-default-features]] — one author turns wit-bindgen's default features off; nobody says why.

## What would answer it
An experiment: on a recorded OS, install Rust stable with `wasm32-unknown-unknown`, wasm-tools and `solidcraft-cli` v0.66.0; build the book's Plate Maker (or a minimal command) against the 7830a1cc WIT; run `plugin check` and `plugin test --require-cases`; record versions, commands, output, build time and component size. Variants worth one run each: wit-bindgen with default features on and off; deliberately skip `component new` and build for `wasm32-wasip1` to confirm the two documented error messages.

## Searched
Nothing outside the cortex; this is a question for an experiment (2026-12-17).
