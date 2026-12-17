---
type: question
status: open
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

## What would answer it
The other docs at the same commit (plugins.md, the plugin RFC, plugin.wit, the book), the official and community examples' manifests, and an experiment: build one plugin against each WIT version and run both on v0.66.0.

## Searched
Only docs/plugin-runtime.md @ 7830a1cc so far (2026-12-17).
