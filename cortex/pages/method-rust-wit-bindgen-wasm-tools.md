---
type: method
status: developing
updated: 2026-12-17
aliases: [rust route, official rust method, cargo + wasm-tools, wasm32-unknown-unknown build, two-step build]
---
# Method: Rust with wit-bindgen and wasm-tools

## In short
The one route every source here agrees on: write the plugin as a Rust `cdylib`, bind the host's contract with `wit-bindgen` from a copy of SolidCraft's `plugin.wit`, build a core module for `wasm32-unknown-unknown`, and wrap it into a component with `wasm-tools component new`. The vendor's tutorial and runtime reference describe it ([[claims/build-methods#rust-toolchain-three-tools]], [[claims/build-methods#rust-component-without-wasi-adapter]]), and three separate community authors build exactly this way ([[claims/build-methods#rust-core-module-then-wasm-tools-component]]).

**Nobody here has run it.** Every claim below comes from reading docs and code at SolidCraft v0.66.0 (commit 7830a1cc) and community repositories; no experiment exists in this cortex yet. The vendor and three separate community authors describe the same steps. The authors may well have followed the vendor's tutorial, so this is not four independent discoveries, but two of them (Teardrop Holes and Gridfinity) have released packages built this way ([[claims/build-methods#cargo-crate-shape]]), which is reason to expect the route works at their version (SolidCraft 0.53.0 WIT). The template's 0.55.0 WIT has no released package behind it among the sources read. Even so, toolchain versions, the time a first build takes, and what fails on a fresh machine are unknown ([[questions/rust-route-end-to-end-experiment]]).

## Preconditions
- Rust with the `wasm32-unknown-unknown` target, `wasm-tools` (`cargo install wasm-tools`), and `solidcraft-cli`, which checks and tests plugins ([[claims/build-methods#rust-toolchain-three-tools]]). The tutorial names no tool versions; the community template pins wasm-tools 1.263.0 in CI ([[claims/build-methods#template-ci-pins-cli-and-wasm-tools]]), and `solidcraft-cli` is said to ship with the app ([[claims/check-test-debug#solidcraft-cli-ships-with-app]]).
- A copy of the WIT for the target SolidCraft version, from `crates/craft-plugin/wit/plugin.wit` in SolidCraft's source ([[claims/build-methods#wit-locations]]). Which world to target depends on the plugin kind ([[claims/build-methods#worlds-by-kind]]); see [[pages/build-wit-copy-and-versions]].
- The book's guide and examples use only Rust ([[claims/build-methods#any-language-to-wasm-component]]); the runtime reference also names a JavaScript guest ([[claims/build-methods#guest-imports-run-exports-entry]]). The docs say any language that yields a component without unsupported imports may work ([[claims/build-methods#any-language-to-wasm-component]], [[claims/build-methods#any-language-producing-clean-components]]). For JavaScript see [[pages/method-typescript-jco]].

## Procedure
1. **Lay out two folders**: the package (`<id>/` with `plugin.json`, the built `.wasm` and `tests/`) apart from the source crate (`<id>-src/` with `Cargo.toml`, `src/lib.rs`, `wit/plugin.wit`). This is the tutorial's recommendation, not a host rule ([[claims/build-methods#package-folder-apart-from-source]]).
2. **Set up the crate**: `crate-type = ["cdylib"]`, dependencies `wit-bindgen` and `serde_json`, release profile `opt-level = "s"`, `lto = true`, `strip = true` ([[claims/build-methods#rust-crate-setup]]). Teardrop Holes has the same shape plus an empty `[workspace]` table so it builds outside any surrounding workspace ([[claims/build-methods#cargo-crate-shape]]); Gridfinity turns off wit-bindgen's default features and keeps only `macros` and `realloc` ([[claims/build-methods#wit-bindgen-without-default-features]]). Whether the default features cause any trouble is not said by anyone; Gridfinity's choice may be about size only.
3. **Bind and implement**: `wit_bindgen::generate!({ path: "wit", world: "<world>" })`, implement the exported `Guest` trait (for a command, `exports::craft::plugin::entry::Guest`), register it with `export!(<type>)` ([[claims/build-methods#wit-bindgen-generate-and-export]]). The guest calls host commands through `craft::plugin::commands::run` ([[claims/build-methods#guest-imports-run-exports-entry]]); Teardrop passes everything through `serde_json::Value` and one helper around `run` ([[claims/build-methods#json-in-json-out-serde]]). To learn the JSON an importer must produce, build the design with a CLI script and save it (`solidcraft-cli run box.json --save design.json`) ([[claims/build-methods#design-json-from-cli-script]]).
4. **Build** for `wasm32-unknown-unknown`, never a WASI target ([[claims/build-methods#build-wasm32-unknown-unknown-not-wasi]]).
5. **Wrap** the core module: `wasm-tools component new <module> -o <package>/<id>.wasm`, with no WASI adapter ([[claims/build-methods#wasm-tools-component-new-required]], [[claims/build-methods#rust-component-without-wasi-adapter]]). The host accepts only a component ([[claims/plugin-contract#component-not-core-module]]).
6. **Check and test** the package folder with `solidcraft-cli plugin check` and `plugin test --require-cases`, as Teardrop's README does ([[claims/check-test-debug#check-then-test-require-cases]]); that belongs to the check-and-test area.

The two-step build itself is what three community plugins do, under different SolidCraft versions (0.53.0 and 0.55.0 WIT) ([[claims/build-methods#rust-core-module-then-wasm-tools-component]]). None of them uses `cargo component`. That nobody does is no evidence that `cargo component` fails; it is untried here.

## Practices worth copying
The first three come from one community plugin, Gridfinity, and are its author's choices, not requirements; the fourth is the vendor tutorial's pattern:
- **Native unit tests**: make the crate `cdylib` and `rlib` and compile the bindings and guest exports only on `wasm32`, so the plugin's logic builds and is tested natively; the guest glue itself is then not reached by those tests (Gridfinity, [[claims/build-methods#cdylib-plus-rlib-for-native-tests]]).
- **Test before build**: the build script runs `cargo test` first and stops on failure (Gridfinity, [[claims/build-methods#build-script-tests-before-building]]).
- **No home path in the binary**: `RUSTFLAGS="--remap-path-prefix=$HOME=~"` on the release build (Gridfinity, [[claims/build-methods#remap-path-prefix-in-release-build]]). The script gives no reason; ours is that it keeps the builder's path out of the shipped wasm.
- **Show a panic's message**: install a panic hook that logs, or a panic is only a `trap` (the book, [[claims/check-test-debug#panic-hook-surfaces-panic-message]]).

## Failure modes named by the sources
| Symptom | Cause | Source |
|---|---|---|
| "this is a core WebAssembly module, not a component" | the `wasm-tools component new` step was skipped | [[claims/build-methods#wasm-tools-component-new-required]] |
| "component imports instance `wasi:...`" | built for a WASI target, or a `std` feature needs WASI | [[claims/build-methods#build-wasm32-unknown-unknown-not-wasi]] |
| "built against craft:plugin@..." | WIT copied from another SolidCraft version | [[claims/build-methods#wit-version-mismatch-refused]] |
| a plugin fails only as `trap` | a panic with no hook | [[claims/check-test-debug#panic-hook-surfaces-panic-message]] |

All four are the vendor's descriptions; none has been reproduced here.

## Size
Two shipped components give a scale: Teardrop's is 155,990 bytes ([[claims/build-methods#cargo-crate-shape]]) and Gridfinity's 785,789 bytes ([[claims/build-methods#rust-core-module-then-wasm-tools-component]]), both with the size-tuned profile. Two plugins of very different scope; no rule follows from them.

## Where to find working code
The book says its Plate Maker and Box Importer examples live in SolidCraft's source under `docs/book/plugin-examples` and are rebuilt in CI against the current WIT ([[claims/build-methods#official-examples-in-source-tree]]). The plugin test guide at the same commit says the repository supplies the WIT but no guest source or build instructions ([[claims/build-methods#repo-gives-wit-not-guest-source]]). The two cannot both be true of the same examples; [[questions/are-guest-examples-in-solidcraft-source]] holds it. The community template is the other starting point: [[pages/method-community-template]].

## Open
- [[questions/rust-route-end-to-end-experiment]] — run this route once on v0.66.0 and record versions and output.
- [[questions/are-guest-examples-in-solidcraft-source]] — the book and the test guide disagree.
- [[questions/build-wit-version-mismatch]] — how far the WIT and the host may differ.

## Related
- [[pages/method-community-template]] — this route, packaged with scripts and CI.
- [[pages/build-wit-copy-and-versions]] — which WIT to copy, and what a mismatch does.
- [[pages/build-methods-compared]] — this route against the others.
- [[pages/permissions-and-grants]] — the no-WASI rule behind the build target.
- [[pages/debug-errors-budgets-and-failures]] — the panic hook the tutorial installs, and what a trap looks like without it.
- [[pages/pattern-testable-layout-and-ci]] — a `cdylib` + `rlib` crate whose planning code is tested natively.
