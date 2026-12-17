---
type: question
status: open
created: 2026-12-17
asked_by: a consolidate
description: plugin test guide branch build older lagging installer grant UI command groups panels storage plugin data automatic updates not implemented 7830a1cc v0.66.0 example-box commands@0.1
---
# Does the plugin test guide at 7830a1cc describe an older build than the rest of the docs, and which of its statements still hold for v0.66.0?

`docs/plugin-test-guide.md` at commit 7830a1cc (v0.66.0) documents a Windows test distribution "built from this branch", not a release. Several of its statements about "this version" are contradicted by the other vendor docs at the same commit and by community plugins on earlier releases. A skill must not tell an agent that SolidCraft has no installer or no panels; it may still want the guide's CLI and approval details, most of which the runtime reference repeats.

## What we have
Where the guide is contradicted:
- [[claims/check-test-debug#listing-never-executes]] — the guide: Preferences > Plugins lists packages, and "this version has no dedicated plugin action panel or installer"; it also says its build has no grant UI and that custom panels and persistent guest storage are not implemented (same source, sections "GUI behavior and current boundaries" and "Troubleshooting").
- Against it, at the same commit: an install screen in Preferences > Plugins and the `plugin.install` command ([[claims/package-publish#install-ui-shows-requests]], [[claims/package-publish#plugin-install-command-dry-run]]), install-time grants ([[claims/package-publish#grants-need-explicit-approve]]), docked panels ([[claims/plugin-contract#panel-is-command-plugin-with-ui]]) and design storage ([[claims/plugin-contract#design-storage-setup]], [[claims/plugin-contract#design-storage-setup]]).
- Against it, on earlier releases: the template's README installs from Preferences > Plugins on 0.50–0.55 ([[claims/package-publish#install-ui-shows-requests]]); Gridfinity has a working panel on 0.53.0 and keeps per-part settings in design storage since 0.45 ([[claims/community-patterns#panel-actions-as-entries]], [[claims/community-patterns#per-part-settings-kept-in-design-storage]]).
- [[claims/plugin-contract#plugin-data-kept-in-design]] — the guide: "nothing in this version writes" plugin data in a design; the storage claims above say plugins do.
- [[claims/plugin-contract#command-groups-need-user-grant]] — the guide: no grant UI in this test build, so grouped commands are refused; against it, [[claims/plugin-contract#sensitive-command-groups]] (runtime reference, plugin reference, book: groups are granted by the user).
- [[claims/plugin-contract#not-implemented-at-7830a1cc]] — the guide: browser execution, automatic updates, custom panels, persistent guest storage and custom feature types not implemented; against it on updates, [[claims/package-publish#updates-from-github]] (automatic update offers from GitHub releases), and on storage, [[claims/plugin-contract#storage-used-through-commands]] (Gridfinity used design storage and a panel on 0.53.0, before 0.66.0).
- The guide's example needs `commands@0.1` while the runtime's WIT is 0.2 ([[questions/which-commands-capability-to-declare]]); it tests by inspect-and-run scripts ([[claims/check-test-debug#cli-script-runs-plugin]], [[claims/check-test-debug#vendor-acceptance-test-shape]]) and never mentions `plugin check` or `plugin test`, which plugins used from 0.46–0.53 on ([[claims/check-test-debug#check-then-test-require-cases]], [[claims/check-test-debug#host-tests-as-json-cases-in-package]]).

Where the guide is repeated by the runtime reference, and so is not in doubt on this account: [[claims/check-test-debug#inspect-before-run]], [[claims/check-test-debug#inspect-reports-limit-fit]], [[claims/check-test-debug#cli-plugin-limits-file]].

Resting on the guide alone, and so in doubt until confirmed: [[claims/check-test-debug#approval-hash-covers-exact-content]], [[claims/check-test-debug#desktop-needs-standalone-plugin-run]], [[claims/check-test-debug#cli-ignores-gui-plugin-settings]], [[claims/check-test-debug#newer-capability-error]].

The reading the evidence favours: the guide was written for an early experimental host (before installer, grants UI, panels and storage) and was not updated as those landed; its "this version" is older than v0.66.0. The other docs at the same commit and three community plugins on releases from 0.45 to 0.55 agree against it. Nothing yet says which commit the guide was last revised at.

## What would answer it
The git history of `docs/plugin-test-guide.md` (when it was last changed, against when `plugin.install`, panels and `plugin test` arrived), and an experiment on released v0.66.0: install a plugin from Preferences, open a panel, and run the guide's four guide-only statements (whitespace change and old hash; `plugin.run` inside `engine.batch`; CLI ceilings without `--plugin-limits`; a `commands@0.2` plugin on an older host).

## Searched
Only the stored extracts at 7830a1cc and the three community plugins' snapshots (2026-12-17). The doc's history was not looked at. Merged at consolidate (2026-12-17) with a duplicate question, `does-the-test-guide-describe-an-older-host`, written by another area; its claims are folded in above.
