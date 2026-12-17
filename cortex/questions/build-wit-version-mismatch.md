---
type: question
status: open
created: 2026-12-17
asked_by: a consolidate
description: WIT version mismatch built against craft:plugin plugin check refused older newer host release craft:plugin@0.2.0 same package different release
---
# Which WIT differences does the host refuse: another `craft:plugin` package version only, or also a copy of the same package version from another SolidCraft release?

The tutorial's troubleshooting row says a component "built against craft:plugin@..." means the WIT came from another SolidCraft version, and to copy this version's. The reference says the host reads the WIT version from the component, still runs 0.1, and refuses only a version it does not run. Teardrop's WIT from 0.53.0 and the 7830a1cc WIT are both `craft:plugin@0.2.0`. A skill must tell an agent whether copying the WIT of the exact host release matters, or only the package version and the interfaces imported.

## What we have
- [[claims/build-methods#wit-version-mismatch-refused]] — the troubleshooting row; how far apart versions may be is not said.
- [[claims/plugin-contract#wit-version-read-from-component]], [[claims/plugin-contract#wit-version-read-from-component]] — the host reads the package version from the component.
- [[claims/plugin-contract#zero-x-minors-may-break]] — 0.x minors may break.
- [[claims/plugin-contract#optional-capability-not-optional-import]] — an import the host lacks fails to load.
- [[claims/build-methods#vendored-wit-generate]], [[claims/build-methods#rust-bindings-from-vendored-wit]] — community copies from 0.53.0 and 0.55.0.
- [[claims/plugin-contract#old-preview-kits-need-rebuild]] — the older `solidcraft:plugin@1.0.0` preview WIT is refused outright.

## What would answer it
An experiment: build one command plugin three times, from the `plugin.wit` of SolidCraft 0.53.0, 0.55.0 and 7830a1cc, and run `plugin check` and `plugin test` of each on v0.66.0 (and, if obtainable, the 0.53.0 build on a 0.53.0 host). A diff of the three WIT files would say first whether the worlds changed at all. The vendor's changelog for the WIT, if any, is a source to add.

## Searched
Nothing outside the cortex (2026-12-17).
