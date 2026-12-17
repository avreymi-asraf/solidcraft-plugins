---
type: concept
status: developing
updated: 2026-12-17
aliases: [vendored WIT, plugin.wit copy, WIT version mismatch, which WIT to build against, world to target]
---
# Building against the WIT: which copy, which world, which version

## In short
Every Rust build the cortex knows (the vendor's tutorial, the template, Teardrop Holes) generates its bindings from a copy of SolidCraft's `plugin.wit` kept in the plugin's source ([[claims/build-methods#wit-bindgen-generate-and-export]], [[claims/build-methods#rust-bindings-from-vendored-wit]], [[claims/build-methods#vendored-wit-generate]]). The JavaScript route generates TypeScript bindings with `jco types` from the current WIT; whether from a copy is not said ([[claims/build-methods#guest-binding-generators]]). Which SolidCraft release the copy comes from decides which hosts accept the component, and the docs say less about that than a builder needs. The vendor's rule is that a component built from another version's WIT is refused ([[claims/build-methods#wit-version-mismatch-refused]]); the vendor's other statements suggest the rule is narrower than it sounds, since the host still runs 0.1 components ([[claims/plugin-contract#wit-version-read-from-component]]). The community's practice settles nothing about its width: the template declares a span of host versions it does not show working, and Gridfinity releases per host version instead. All of this is read from docs and code at SolidCraft v0.66.0 (commit 7830a1cc) and three community repositories; no experiment exists.

## Where the WIT is
At 7830a1cc, SolidCraft's source holds three WIT files: `craft:plugin@0.2.0` with its worlds in `crates/craft-plugin/wit/plugin.wit`, the frozen 0.1 in `crates/craft-plugin/wit-0.1/plugin.wit`, and the additive `craft:host@0.1.0` in `crates/craft-plugin/wit-host/plugin.wit` ([[claims/build-methods#wit-locations]], [[claims/plugin-contract#wit-package-and-location]]). The vendor's tutorial and the template both say to copy the first into the crate's `wit/` folder.

## Which world
Each plugin kind and option has its own world: `command-plugin`, `importer-plugin` (or `importer-plugin-with-storage`), `exporter-plugin`, `panel-plugin`, `screen-plugin`, and additive ones such as `command-dialog-plugin` or `command-with-folders` ([[claims/build-methods#worlds-by-kind]]); the manifest capability selects it ([[claims/plugin-contract#capability-to-world-map]]). The book's own list of worlds is incomplete ([[claims/plugin-contract#book-world-list-incomplete]]), so the world list should be read from the WIT file itself, not from the book. How to compose a world for a plugin that needs several additive interfaces is mentioned and not shown ([[claims/build-methods#worlds-by-kind]]).

## Vendoring, as practised
Both community plugins whose WIT handling was read keep a copy in their repository and generate bindings from it at build time: the template from SolidCraft 0.55.0 ("Don't edit it") ([[claims/build-methods#rust-bindings-from-vendored-wit]]), Teardrop Holes from 0.53.0, `craft:plugin@0.2.0` ([[claims/build-methods#vendored-wit-generate]]). A vendored copy makes the build independent of the host's source, and ties the plugin to the release it was copied from. Upgrading means copying the newer file and raising `min_host_version` ([[claims/build-methods#template-upgrade-to-newer-host]]).

## What a version mismatch does
Three things the vendor says, which have to be read together:
- A component built from another SolidCraft version's WIT gets "built against craft:plugin@..." from `plugin check`; fix by copying this version's `plugin.wit` ([[claims/build-methods#wit-version-mismatch-refused]]).
- The host reads the WIT version from the component's imports and exports, still runs 0.1 components, and refuses a component that names a version it does not run, or two versions at once ([[claims/plugin-contract#wit-version-read-from-component]]). Whether it refuses anything else is not said.
- While the version is 0.x a minor may break the one before ([[claims/plugin-contract#zero-x-minors-may-break]]), and a static import of an interface the host lacks fails to load even if the capability is listed as optional ([[claims/plugin-contract#optional-capability-not-optional-import]]).

Our reading: what matters is the WIT *package* version (`craft:plugin@0.2.0`) and the interfaces imported, not the SolidCraft release number. Teardrop's 0.53.0 copy and the 7830a1cc copy are both `craft:plugin@0.2.0`. If the interfaces a plugin imports are unchanged between those releases, a component from either copy should load on both; if 0.66.0 added an interface to a world and the plugin imports it, an older host would refuse it. None of this is tested, and the troubleshooting row suggests the check may be stricter ([[questions/build-wit-version-mismatch]]).

One community plugin answers the uncertainty by releasing per host version: Gridfinity raises `min_host_version` to the newest SolidCraft it relies on and keeps older releases for older hosts ([[claims/package-publish#one-release-per-host-version]]). The template, by contrast, declares a span from 0.50.0 while building from 0.55.0's WIT ([[claims/build-methods#template-host-version-span]]). The two practices cannot both be the safe default; [[questions/template-host-version-span]] holds that.

## Open
- [[questions/build-wit-version-mismatch]] — what exactly `plugin check` refuses.
- [[questions/template-host-version-span]] — does a span of host versions hold?
- [[questions/which-commands-capability-to-declare]] — 0.1 or 0.2 for a new plugin.

## Related
- [[pages/method-rust-wit-bindgen-wasm-tools]] — step 3 binds to this copy.
- [[pages/method-community-template]] — ships a 0.55.0 copy.
- [[pages/capabilities-and-wit-versions]] — the host's side of the same check: how it reads the capability and the component's WIT version. The two pages overlap on what a mismatch does; this one is the builder's view, that one the contract's.
- [[pages/publish-host-version-gates]] — copying a newer WIT and raising `min_host_version` is one step seen from two ends: the build decides which interfaces are imported, the manifest floor decides which hosts are told to refuse. A skill should teach them together.
- [[pages/plugin-kinds-and-worlds]] — the kinds the worlds in this WIT belong to, and when to compose a world of one's own.
