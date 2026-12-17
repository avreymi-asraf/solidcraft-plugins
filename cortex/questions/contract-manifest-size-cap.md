---
type: question
status: open
created: 2026-12-17
asked_by: a consolidate (page check of plugin-manifest)
description: plugin.json manifest size cap 16 KiB 128 KiB installer limits
---
# Is `plugin.json` capped at 16 KiB or at 128 KiB?

The vendor documents at commit 7830a1cc (v0.66.0) give two different caps for the manifest. A skill that tells an author how large a manifest may grow (long `input_schema`s, many entries, `$defs`, panel layouts) needs one number.

## What we have
- [[claims/plugin-contract#manifest-strict-fields]]: the runtime reference says "The manifest has a 16 KiB byte cap."
- [[claims/plugin-contract#limits-sizes-command-vs-importer]]: the book's limits table gives `plugin.json` 16 KiB for commands and importers.
- [[claims/package-publish#zip-layout-and-limits]]: the plugin reference ("Installing") says "The manifest has a separate 128 KiB cap."
- [[claims/dialogs-and-inputs#shared-defs]]: the plugin reference again, in its `$defs` section: the 128 KiB cap applies to `plugin.json` as written.

The plugin reference names 128 KiB in three places (installing, `$defs`, panel layout files); the runtime reference and the book name 16 KiB. They may describe different checks (the installer's archive reader against the manifest parser), different moments of the host, or one may be stale.

## What would answer it
An experiment on v0.66.0: a valid manifest padded to about 20 KiB (for example with long `description`s inside `input_schema`, or `extensions`), then to about 130 KiB, each through `plugin check`, `plugin.inspect` and an install; record which is refused and by what message. The git history of `docs/plugin-runtime.md` and `docs/plugins.md` would show which figure is newer.

## Searched
The claims and stored extracts of the runtime reference, the book and the plugin reference at 7830a1cc (2026-12-17, consolidate).
