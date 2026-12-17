---
type: question
status: open
created: 2026-12-17
asked_by: a consolidate
description: plugin-test-guide test build grant UI installer custom panels persistent storage not implemented v0.66.0 7830a1cc
---
# Does the plugin test guide at 7830a1cc describe an older or narrower host than the other docs of the same commit?

The test guide says its build has no grant UI, so grouped commands are refused; that custom panels, persistent guest storage and automatic updates are not implemented; and that nothing writes a design's plugin data yet. The book, the plugin reference, the runtime reference and the WIT at the same commit describe install-time grants, docked panels, design storage and GitHub updates. A skill has to know which to believe for v0.66.0. The guide's own Notes say it is about a branch test distribution and may lag the rest of the docs.

## What we have
- [[claims/plugin-contract#command-groups-need-user-grant]] — test guide: no grant UI in this test build, so grouped commands are refused.
- [[claims/plugin-contract#not-implemented-at-7830a1cc]] — test guide: browser execution, automatic updates, custom panels, persistent guest storage and custom feature types not implemented.
- [[claims/plugin-contract#plugin-data-kept-in-design]] — test guide: nothing in this version writes plugin data yet.
- [[claims/plugin-contract#sensitive-command-groups]] — runtime reference, plugin reference, book: groups are granted by the user.
- [[claims/package-publish#grants-need-explicit-approve]], [[claims/package-publish#install-ui-shows-requests]] — an install review grants groups and folders.
- [[claims/plugin-contract#panel-is-command-plugin-with-ui]] — book, plugin reference, WIT: docked panels.
- [[claims/plugin-contract#design-storage-setup]] — plugin reference, book: design storage written by `storage.*`.
- [[claims/package-publish#updates-from-github]] — automatic update offers from GitHub releases.
- [[claims/plugin-contract#storage-used-through-commands]] — Gridfinity used design storage and a panel on 0.53.0, before 0.66.0.

## What would answer it
Running v0.66.0: install a plugin that asks for a command group and a folder and see whether the review grants them; build a panel and a storage write. The git history of `docs/plugin-test-guide.md` (when it was last revised against the other docs) would explain the difference without settling the behaviour.

## Searched
Only the claims in the cortex (2026-12-17, consolidate). No source read for this question.
