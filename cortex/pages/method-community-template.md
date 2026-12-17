---
type: method
status: developing
updated: 2026-12-17
aliases: [template route, AlpDmr template, solidcraft-plugin-template, start from a template]
---
# Method: start from the community template

## In short
The official book recommends starting from the community template `AlpDmr/solidcraft-plugin-template`, and warns to check its SolidCraft and WIT versions against the target ([[claims/community-patterns#community-template-endorsed-by-book]]). The template is the Rust route of [[pages/method-rust-wit-bindgen-wasm-tools]] with the decisions already made: a crate, a vendored WIT, build scripts for Linux/macOS and Windows, and a CI workflow that builds, checks, tests and releases ([[claims/community-patterns#template-ci-check-test-release]]).

What we know of it comes from reading its files at commit 8eda628. **Nobody here has built from it**, and the one thing a user most needs to know, which SolidCraft versions a plugin built from it runs on, is not settled by anything it contains ([[questions/template-host-version-span]]).

## What it fixes for you
- **Build**: two steps, `cargo build --release --target wasm32-unknown-unknown` then `wasm-tools component new`, giving `plugin.wasm` ([[claims/build-methods#rust-core-module-then-wasm-tools-component]]). The crate is named `plugin` with `crate-type = ["cdylib"]` so the output is `plugin.wasm`, the file `plugin.json` names as `runtime.module`; renaming the crate breaks that link ([[claims/build-methods#crate-name-sets-module-file]]).
- **Bindings**: `wit_bindgen::generate!` from the copy of `plugin.wit` in `wit/`, world `command-plugin`; the README says not to edit the copy ([[claims/build-methods#rust-bindings-from-vendored-wit]]).
- **Toolchain**: `rust-toolchain.toml` asks for `stable` with the `wasm32-unknown-unknown` target and the `minimal` profile, so rustup installs them on first build, and the Rust version moves with stable ([[claims/build-methods#template-rust-toolchain-floats]]). Crates: `wit-bindgen = "0.63"`, `serde_json = "1"`, edition 2024, locked to wit-bindgen 0.63.0 ([[claims/build-methods#template-crate-pins]]). CI pins wasm-tools 1.263.0 and `solidcraft-cli` from SolidCraft 0.55.0 on ubuntu-24.04 ([[claims/build-methods#template-ci-pins-cli-and-wasm-tools]]), fetched from the SolidCraft GitHub release ([[claims/check-test-debug#solidcraft-cli-linux-release-tarball]]).
- **Package**: `dist/<id>/` for check and test, and `dist/<id>.zip` without `tests/` for install and release ([[claims/package-publish#package-folder-and-zip]]).

A floating Rust toolchain under a pinned wasm-tools and wit-bindgen is a mixed position: the build is reproducible in everything but the compiler. Whether a future stable Rust breaks it is not known; nothing suggests it would.

## Versions: the gap to watch
The template targets two SolidCraft versions at once: its WIT and CI's `solidcraft-cli` are from 0.55.0, while `plugin.json` declares `min_host_version` 0.50.0 and the README asks for 0.50.0 or later ([[claims/build-methods#template-host-version-span]]). Nothing in the template shows a 0.50.0 host running a component built from 0.55.0's WIT. Against that, the vendor says a component built from another version's WIT is refused with "built against craft:plugin@..." ([[claims/build-methods#wit-version-mismatch-refused]]), but also that the host reads the version from the component and still runs older WIT versions ([[claims/plugin-contract#wit-version-read-from-component]]). If the WIT package version did not change between 0.50.0 and 0.55.0, the span may well hold; nothing here says whether it changed. That reasoning is ours.

To move to a newer SolidCraft, the README's procedure is: copy `crates/craft-plugin/wit/plugin.wit` from that release into `wit/`, raise `min_host_version`, raise `SOLIDCRAFT_VERSION` in CI ([[claims/build-methods#template-upgrade-to-newer-host]]). For a plugin meant to run on v0.66.0 (commit 7830a1cc, where the WIT is `craft:plugin@0.2.0`), that upgrade is likely the first step after copying; see [[pages/build-wit-copy-and-versions]].

## Pitfalls it has
- `build.sh` reads the plugin id from `plugin.json` with a `sed` pattern that matches only an `"id"` line indented by exactly two spaces, so reformatting the manifest stops the build with "plugin.json has no \"id\" line"; `build.ps1` parses JSON and does not have this. Inferred from the script, not observed ([[claims/build-methods#build-reads-id-from-manifest-line]]). An agent that rewrites `plugin.json` with a JSON library may trip it.
- A copy made on Windows into a new Git repository loses `build.sh`'s executable bit, and CI fails with "Permission denied" until `git update-index --chmod=+x scripts/build.sh` is run. The author reports it; not observed here ([[claims/build-methods#build-sh-loses-exec-bit-on-windows]]).

## When to choose it
For a command plugin that will be released on GitHub, the template saves writing the scripts and CI. It is set up for one world, `command-plugin`; an importer, exporter or panel needs the world and entry code changed ([[claims/build-methods#worlds-by-kind]]). This is our reading of its files; the template's support for other kinds was not looked at.

## Open
- [[questions/template-host-version-span]] — does a plugin built from it run on 0.50.0, and on 0.66.0?
- [[questions/rust-route-end-to-end-experiment]] — the first real build.

## Related
- [[pages/method-rust-wit-bindgen-wasm-tools]] — the route the template packages.
- [[pages/build-wit-copy-and-versions]] — vendored WIT and host versions.
- [[pages/build-methods-compared]]
- [[pages/pattern-testable-layout-and-ci]] — the template's CI (check, test, release from a tag) as one of three community routines.
- [[pages/publish-host-version-gates]] — the template's `min_host_version` 0.50.0 beside its 0.55.0 WIT, against Gridfinity's one release per host range.
- [[pages/publish-github-releases-and-updates]] — the release its CI publishes on a `v*` tag.
