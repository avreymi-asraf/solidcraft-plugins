---
type: comparison
status: developing
updated: 2026-12-17
aliases: [which method, build routes compared, language choice, Rust vs JavaScript, runtimeless plugins]
---
# Build methods compared

## In short
At SolidCraft v0.66.0 (commit 7830a1cc) the cortex knows four ways to make a plugin. **None has been run by us**: every row below rests on vendor docs and on community code read, not built. The Rust route is the only one with shipped plugins behind it; the JavaScript route is two sentences of the vendor's; shader and theme plugins need no component at all, and the cortex holds nothing on how they are made.

| | Rust + wit-bindgen + wasm-tools | Community template | JavaScript/TypeScript + jco | Shader or theme (no runtime) |
|---|---|---|---|---|
| Page | [[pages/method-rust-wit-bindgen-wasm-tools]] | [[pages/method-community-template]] | [[pages/method-typescript-jco]] | none yet |
| Basis | vendor tutorial and reference; three community plugins ship it | the template's own files at 8eda628; endorsed by the book | two sentences in vendor docs | one sentence per kind in the vendor reference |
| Run by us | no | no | no | no |
| Tools | Rust + `wasm32-unknown-unknown`, wasm-tools, solidcraft-cli | same, pinned in CI (wasm-tools 1.263.0, CLI 0.55.0) | jco (`componentize`, `types`), version unnamed | unknown |
| Main known risk | WIT copied from the wrong release | WIT from 0.55.0 vs `min_host_version` 0.50.0; `build.sh` id parsing | WASI imports left in the component; size and fuel | unknown |
| Kinds with examples | command, importer and panel in the book ([[claims/build-methods#official-examples-in-source-tree]]); commands in the community | command (`command-plugin` world) | a command (`entry`, `commands@0.1`) | shader, theme |

## How to choose, on what is known
- **Rust directly** when the plugin is not a plain command, or when the build should not depend on a third party's scripts. Every failure the docs describe has a known message and fix ([[claims/build-methods#wasm-tools-component-new-required]], [[claims/build-methods#build-wasm32-unknown-unknown-not-wasi]], [[claims/build-methods#wit-version-mismatch-refused]]).
- **The template** for a command plugin released on GitHub: it adds CI that checks, tests and publishes ([[claims/community-patterns#template-ci-check-test-release]]). Its WIT must be upgraded for anything newer than 0.55.0 ([[claims/build-methods#template-upgrade-to-newer-host]]).
- **JavaScript** only after an experiment: the vendor says it works ([[claims/build-methods#js-jco-with-wasi-features-off]]); nothing shows it.
- **Shader or theme**: these kinds need no WebAssembly component ([[claims/plugin-contract#runtimeless-kinds]]), so none of the three routes above applies. How they are written and packaged is in vendor docs not yet added to the cortex ([[questions/how-are-shader-and-theme-plugins-built]]).

The reasoning: the Rust route's advantage is not that Rust is better suited, but that it is the only route where docs, working code and error messages meet. A skill written today can tell an agent the Rust steps with confidence that they match what shipped plugins did; it can tell the JavaScript steps only as the vendor's untested statement.

## What an experiment must settle first
1. [[questions/rust-route-end-to-end-experiment]] — one Rust build on v0.66.0, end to end, with tool versions. Everything else is compared against it.
2. [[questions/does-jco-component-load-without-wasi]] — whether the JS route exists in practice.
3. [[questions/build-wit-version-mismatch]] and [[questions/template-host-version-span]] — how far WIT and host may drift.
4. [[questions/how-are-shader-and-theme-plugins-built]] — a source to add before an experiment.

## Related
- [[pages/build-wit-copy-and-versions]] — the version questions every route shares.
- [[pages/plugin-kinds-and-worlds]] — which kind needs a component at all; theme and shader plugins do not.
- [[pages/pattern-testable-layout-and-ci]] — how the community arranges a Rust build for tests and CI, which any method will need beside it.
