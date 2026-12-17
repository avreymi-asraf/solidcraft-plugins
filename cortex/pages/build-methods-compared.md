---
type: comparison
status: developing
updated: 2026-12-17
aliases: [which method, build routes compared, language choice, Rust vs JavaScript, runtimeless plugins]
---
# Build methods compared

## In short
At SolidCraft v0.66.0 (commit 7830a1cc) the cortex knows four ways to make a plugin. **None has been run by us**: every row below rests on vendor docs and on community code read, not built. The Rust route is the only one with community code behind it: three community plugins build with it, two of them with released packages ([[claims/build-methods#rust-core-module-then-wasm-tools-component]], [[claims/build-methods#cargo-crate-shape]]); the JavaScript route is two sentences of the vendor's; shader and theme plugins need no component at all, and the cortex holds nothing on how they are made.

| | Rust + wit-bindgen + wasm-tools | Community template | JavaScript/TypeScript + jco | Shader or theme (no runtime) |
|---|---|---|---|---|
| Page | [[pages/method-rust-wit-bindgen-wasm-tools]] | [[pages/method-community-template]] | [[pages/method-typescript-jco]] | none yet |
| Basis | vendor tutorial and reference; three community plugins build with it ([[claims/build-methods#rust-core-module-then-wasm-tools-component]]) | the template's own files at 8eda628; recommended by the book ([[claims/community-patterns#community-template-endorsed-by-book]]) | two sentences in vendor docs ([[claims/build-methods#js-jco-with-wasi-features-off]], [[claims/build-methods#guest-binding-generators]]) | one sentence per kind in the vendor reference ([[claims/plugin-contract#runtimeless-kinds]]) |
| Run by us | no | no | no | no |
| Tools | Rust + `wasm32-unknown-unknown`, wasm-tools, solidcraft-cli ([[claims/build-methods#rust-toolchain-three-tools]]) | same, pinned in CI (wasm-tools 1.263.0, CLI 0.55.0) ([[claims/build-methods#template-ci-pins-cli-and-wasm-tools]]) | jco (`componentize`; `types` for TypeScript bindings), version unnamed ([[claims/build-methods#js-jco-with-wasi-features-off]], [[claims/build-methods#guest-binding-generators]]) | unknown |
| Main known risk | WIT copied from the wrong release ([[claims/build-methods#wit-version-mismatch-refused]]) | WIT from 0.55.0 vs `min_host_version` 0.50.0 ([[claims/build-methods#template-host-version-span]]); `build.sh` id parsing ([[claims/build-methods#build-reads-id-from-manifest-line]]) | WASI imports left in the component unless five features are off ([[claims/build-methods#js-jco-with-wasi-features-off]]); whether it fits the default budget is untested ([[questions/does-jco-component-load-without-wasi]]) | unknown |
| Kinds with examples | command and importer in SolidCraft's source tree ([[claims/build-methods#official-examples-in-source-tree]]; the book's panel example, Job List, may or may not be there); commands in the community | command (`command-plugin` world, [[claims/build-methods#rust-bindings-from-vendored-wit]]) | a command (`entry`, `commands@0.1`, [[claims/build-methods#guest-imports-run-exports-entry]]) | shader, theme |

## How to choose, on what is known
- **Rust directly** when the plugin is not a plain command, or when the build should not depend on a third party's scripts. The three build failures the tutorial names each come with their message and fix ([[claims/build-methods#wasm-tools-component-new-required]], [[claims/build-methods#build-wasm32-unknown-unknown-not-wasi]], [[claims/build-methods#wit-version-mismatch-refused]]).
- **The template** for a command plugin released on GitHub: it adds CI that checks, tests and publishes ([[claims/community-patterns#template-ci-check-test-release]]). To use what a release after 0.55.0 adds, its WIT has to be copied anew ([[claims/build-methods#template-upgrade-to-newer-host]]); whether the plugin runs unchanged on a newer host is [[questions/template-host-version-span]].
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
