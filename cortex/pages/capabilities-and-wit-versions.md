---
type: concept
status: developing
updated: 2026-12-17
aliases: [capabilities, WIT version, craft:plugin@0.2.0, commands@0.2, commands@0.1, versioning]
---
# Capabilities and WIT versions

## In short
A plugin names its version of the contract twice: in the manifest's `capabilities` (e.g. `commands@0.2`) and in the WIT package its component was built against (`craft:plugin@0.2.0` at commit 7830a1cc) ([[claims/plugin-contract#wit-package-and-location]], [[claims/plugin-contract#capabilities-select-interfaces]]). The host checks both before any plugin code runs ([[claims/plugin-contract#capabilities-checked-before-code]], [[claims/plugin-contract#wit-version-read-from-component]]). At 7830a1cc (v0.66.0) the host serves 0.2 and still runs 0.1 components ([[claims/plugin-contract#wit-0-2-and-0-1-both-served]]). This is the vendor docs' account at 7830a1cc, some points from one document (the runtime reference) and some from two; nothing was run by us. Where the docs disagree is which one a new plugin should name, and the weight of the docs is for 0.2 ([[questions/which-commands-capability-to-declare]]).

## How the host decides
- The manifest's capabilities are read first: an unknown or newer one is refused with a typed `unsupported_capability` error, before any code runs ([[claims/plugin-contract#capabilities-checked-before-code]]); the message has the form "needs commands 0.2; update SolidCraft or the plugin" ([[claims/check-test-debug#newer-capability-error]]).
- The component's version is read from its own imports and exports. A component naming a version the host does not run, or two versions at once, is refused ([[claims/plugin-contract#wit-version-read-from-component]]). `plugin check` reports a component built from another version's WIT as "built against craft:plugin@..." ([[claims/build-methods#wit-version-mismatch-refused]]).
- While a version is 0.x, a minor version may break the one before it, so major and minor must match a version the host serves ([[claims/plugin-contract#zero-x-minors-may-break]]).
- An `optional_capabilities` entry does not make a static WIT import optional: a component that imports an interface the host lacks fails to load there ([[claims/plugin-contract#optional-capability-not-optional-import]]). The practical reading: a plugin that wants to run on older hosts must keep newer interfaces out of its imports, or require them and raise `min_host_version` ([[claims/plugin-contract#min-host-version-refuses-older-hosts]]).
- Kits from the earlier `solidcraft:plugin@1.0.0` preview are refused at inspection, and only a rebuild against the new WIT fixes them ([[claims/plugin-contract#old-preview-kits-need-rebuild]]).
- The code must be a WebAssembly component, not a core module ([[claims/plugin-contract#component-not-core-module]]).

## What 0.2 changed
0.2 added one error, `plugin-error.unsupported`, for valid input the plugin does not handle; `invalid-input` is for broken input, and the user sees "does not support" instead of an invalid-file message. A 0.1 component keeps getting `invalid-input` ([[claims/plugin-contract#unsupported-vs-invalid-input]], [[claims/plugin-contract#zero-x-minors-may-break]]). Separately, the WIT at 7830a1cc carries `control.usage()`; the claims do not date its addition to 0.2, only that a component built before it was added may import a `control` with only progress and cancel ([[claims/plugin-contract#control-usage-free-observation]]).

## Which version to name
Every document at 7830a1cc that states the current version says 0.2: the book's manifest table (`commands@0.2`, `formats@0.2`, `evaluate@0.2`; [[claims/plugin-contract#manifest-capabilities-by-kind]]), the plugin reference ([[claims/plugin-contract#capabilities-select-interfaces]]), the runtime reference's version section ([[claims/plugin-contract#wit-0-2-and-0-1-both-served]]) and the test guide ([[claims/plugin-contract#host-accepts-craft-plugin-0-2-and-0-1]]). The three community plugins declare `commands@0.2` too ([[claims/plugin-contract#command-plugin-manifest-shape]], [[claims/plugin-contract#command-dialog-world-one-struct]], [[claims/plugin-contract#storage-used-through-commands]]). Against this stand the runtime reference's manifest paragraph, which says a runtime "needs `commands@0.1`" ([[claims/plugin-contract#capabilities-checked-before-code]]), its authoring example ([[claims/build-methods#guest-imports-run-exports-entry]]), and the test guide's bundled `example-box`, said to need `commands@0.1` ([[claims/plugin-contract#host-accepts-craft-plugin-0-2-and-0-1]]). Our reading: those are passages left from 0.1, and a new plugin for v0.66.0 should name `commands@0.2` and build against `craft:plugin@0.2.0`. That is a reading of documents, not an observation; the question stays open until a build of each is run.

## Version spans and community practice
The capability version and the host version are different numbers: the template builds against SolidCraft 0.55.0's WIT and declares `min_host_version` 0.50.0 ([[claims/build-methods#template-host-version-span]]), while Gridfinity raises `min_host_version` to the newest host it relies on and points older hosts to older releases ([[claims/package-publish#one-release-per-host-version]]). Several behaviours a plugin depends on are dated to host versions, not capability versions by Gridfinity's account: rows sent to panel buttons from 0.53 ([[claims/plugin-contract#panel-buttons-get-picked-row-from-0-53]]), previews told from 0.52 ([[claims/plugin-contract#plugin-preview-command]]), jobs from 0.48 ([[claims/plugin-contract#long-command-as-job]]); see [[pages/panels-and-workspaces]], [[pages/budgets-and-limits]].

## Open
- [[questions/which-commands-capability-to-declare]]: `commands@0.1` or `commands@0.2` for a new plugin.

## Related
- [[pages/plugin-kinds-and-worlds]]: the map from capability to world ([[claims/plugin-contract#capability-to-world-map]]).
- [[pages/build-wit-copy-and-versions]] — the builder's side: which WIT file to copy and what `plugin check` says about a copy from another release.
- [[pages/publish-host-version-gates]] — the manifest's other version gate, `min_host_version`, and one release per host range.
- [[pages/method-typescript-jco]] — the only shown JavaScript guest imports the 0.1 interfaces, one of the passages this page reads as left over from 0.1; a JS build would have to choose 0.2 on this page's reading.
