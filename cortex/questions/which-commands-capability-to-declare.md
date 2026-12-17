---
type: question
status: narrowed
created: 2026-12-17
asked_by: an add
description: capabilities commands@0.1 commands@0.2 craft:plugin@0.2.0 WIT version manifest new plugin
---
# Which commands capability and WIT version should a new plugin declare: `commands@0.1` or `commands@0.2`?

The runtime reference at 7830a1cc makes `craft:plugin@0.2.0` (capability `commands@0.2`) the current WIT and says the host still serves 0.1, but its manifest section and its authoring example still name `commands@0.1` and `craft:plugin/commands@0.1.0`. A skill has to tell an agent which one to target, and while versions are 0.x a minor version may break the previous one.

## What we have
- [[claims/plugin-contract#wit-0-2-and-0-1-both-served]] — 0.2.0 is current; 0.1 plugins run unchanged and see `invalid-input` where 0.2 has `unsupported`.
- [[claims/plugin-contract#capabilities-checked-before-code]] — the manifest capability is checked before code runs; the paragraph names `commands@0.1`.
- [[claims/build-methods#guest-imports-run-exports-entry]] — the authoring example imports the 0.1 interfaces.
- [[claims/plugin-contract#manifest-capabilities-by-kind]] — the book's manifest table says `commands@0.2`, and that 0.1 plugins still run.
- [[claims/plugin-contract#capabilities-select-interfaces]] — the plugin reference's example is `"capabilities": ["commands@0.2"]`.
- [[claims/plugin-contract#host-accepts-craft-plugin-0-2-and-0-1]] — the test guide: manifests say `commands@0.2` (or `commands@0.1`); its bundled example-box needs `commands@0.1`.
- [[claims/plugin-contract#zero-x-minors-may-break]] — 0.x minors may break; the minor must match a served version.
- [[claims/plugin-contract#command-plugin-manifest-shape]], [[claims/plugin-contract#command-dialog-world-one-struct]], [[claims/plugin-contract#storage-used-through-commands]] — the template, Teardrop and Gridfinity all declare `commands@0.2` (hosts 0.53.0 to 0.55.0).

## Narrowed (2026-12-17, consolidate)
Every document at 7830a1cc that states the current version says 0.2, and every community plugin in the cortex declares it; the passages naming 0.1 read as left over from 0.1 or tied to the older `example-box`. The documents point to `commands@0.2` with `craft:plugin@0.2.0` for a new plugin, and say a 0.1 plugin still runs. What remains open is only what no document can settle: that v0.66.0 really accepts both as stated. Folded into [[pages/capabilities-and-wit-versions]].

## What would answer it
An experiment: build one plugin against each WIT version, with the matching capability, and run both with `plugin check` and `plugin test` on v0.66.0; and one with a mismatched pair (0.2 component, `commands@0.1` manifest) to see what is refused.

## Searched
docs/plugin-runtime.md @ 7830a1cc (2026-12-17). At consolidate (2026-12-17): the claims from the book, plugins.md, plugin.wit and the test guide at 7830a1cc, and the template, Teardrop and Gridfinity.
