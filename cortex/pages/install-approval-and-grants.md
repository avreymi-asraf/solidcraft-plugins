---
type: concept
status: developing
updated: 2026-12-17
aliases: [installing a plugin, plugin.install, approve, grants, approval hash, content hash, dry run, plugin.revoke]
---
# Installing a plugin: approval, content hash and grants

## In short
Installing a plugin is a review, not a run: the host reads the manifest (and a panel plugin's static declarations), shows what the plugin asks for, and stores only the **grants** the user or the calling program approves. Grants are bound to a hash of the exact manifest and component, so any rebuild must be installed and approved again. Grants cover command groups, folders, fuel and memory only; running an entry is a separate consent, checked against the content hash each time. Almost all of this rests on the vendor's own reference documents at 7830a1cc (v0.66.0), several sections agreeing; the community plugins' READMEs repeat the routes. None of it was run by us.

## Routes in
- **By hand in the app**: Preferences › Plugins › Install plugin…, pick the zip, read the confirmation, press Install ([[claims/package-publish#install-ui-shows-requests]]). The book and the template's README say this, and on 0.66.0 we saw the Preferences search show "Install plugin…" and "Install from URL…", but no install through them was completed. "Install Plugin" from command search is not the same: it ran `plugin.install` with no path and showed an error ([[claims/package-publish#install-from-command-search-has-no-picker]]).
- **From a program**: the `plugin.install` command, which never opens a dialog ([[claims/package-publish#plugin-install-command-dry-run]]). On desktop it must go alone in an `engine.execute` request; `engine.batch` and `engine.script` refuse it, and `plugin.remove`, before any earlier step runs ([[claims/package-publish#install-not-in-batch]]).
- **From a GitHub release**: `owner/repo`, `owner/repo@<tag>` or a GitHub URL, when the release is stable and versioned and holds exactly one plugin zip with a SHA-256 digest; source archives are not installed and other hosts are refused ([[claims/package-publish#github-release-install]]). Teardrop's README tells users to paste `owner/repo` into **File › Plugins… › Install from URL…** ([[claims/package-publish#install-from-github-url]]).
- **By copying** the unpacked package into the per-OS plugins folder, which Gridfinity's README lists beside the menu and `plugin.install` ([[claims/package-publish#install-routes]]). The vendor reference adds what that README does not: such a package starts with **no grants** ([[claims/package-publish#grants-need-explicit-approve]]).

The menu path differs between sources: the book (v0.66.0) and the template (written for 0.50-0.55) say Preferences › Plugins, Teardrop's README (for 0.53) says File › Plugins…. Both may have been true of their versions; the cortex has nothing that dates a change, so a skill should name the Plugins settings without relying on one menu path.

## Review before any code runs
The vendor reference says installing, reviewing, enabling or discovering a plugin never runs its code; a command dialog runs none either unless its entry has a dialog hook ([[claims/package-publish#install-runs-no-code]]). The WIT contract says the same of what the review shows: file-format slots come from the manifest, and a panel plugin's static `describe()` declarations are read at install time so the approval screen can list them, although `describe()` is itself guest code and how the host reads it without running an entry is not said ([[claims/package-publish#install-review-before-code-runs]]). Read together (reasoning): the first code a plugin without dialog hooks runs is its first call, so a broken component is discovered then, not at install. `plugin check` finds earlier only what can be seen without running: the manifest, permissions, limits and whether the component links against its world ([[claims/check-test-debug#plugin-check-static]]); a component that fails only when its code runs shows up first at a run, which `plugin test` makes before release ([[pages/test-plugin-test]]).

## The dry run and the two hashes
`plugin.install` with `"dry_run": true` validates and describes the zip, including any approvals passed, and writes no files and no grants. It returns an **approval** hash (exact manifest and component) and an **archive** hash (the whole zip); a URL install must pass both back, a local-path install may omit them, and replacing an installed id needs `"replace": true` ([[claims/package-publish#dry-run-review-hashes]]). The pattern for an agent: dry-run, show the request to the user, install with the same hashes so that what is installed is what was reviewed.

The approval hash is an identity, not a signature: it says the content is exactly what was reviewed, not who published it or that it is safe ([[claims/package-publish#approval-hash-is-not-a-signature]]). The cortex holds no claim about publisher signing.

## What `approve` may contain
Approvals may only narrow the manifest's requests. `memory_mib` and `fuel` are either omitted (the app's ceiling applies) or exactly the manifest's `runtime.limits` value; an unrequested group, folder or access mode is refused with a typed error ([[claims/package-publish#approve-must-match-manifest]]). Without `approve`, the plugin gets no command groups, no folders, no extra fuel and no extra memory, also when it replaces an earlier install ([[claims/package-publish#grants-need-explicit-approve]]). The grants given replace the stored set, so an update cannot inherit grants its predecessor had ([[claims/package-publish#approvals-replace-stored-grants]]).

The ceilings that `approve` cannot exceed are the user's, not the plugin's: raised in Preferences › Plugins (Max plugin host calls, Max plugin guest time), or for `solidcraft-cli` with `max_host_calls` / `max_deadline_ms` in a `--plugin-limits` file ([[claims/package-publish#host-ceilings-raised-by-user-or-cli-file]]).

## Grants are not consent to run
Stored grants authorize groups and folders only. Every run still needs the content hash `plugin.inspect` returned, and agent chat asks again before running external code ([[claims/package-publish#grants-are-not-run-consent]]). That hash covers the exact manifest and component bytes, even manifest whitespace and declared budgets ([[claims/plugin-contract#consent-hash-covers-exact-bytes]]); Gridfinity's scripts follow the same inspect-then-run sequence ([[claims/plugin-contract#consent-hash-covers-exact-bytes]]).

The same binding applies to the install: a package whose files were edited in place is refused until it is installed again with `"replace": true` and `approve` ([[claims/package-publish#changed-package-must-be-reinstalled]]). For a rebuild-and-run loop this is the cost to plan for: each build means a new install with approvals, or a run under `solidcraft-cli`, whose approvals by default last only for that run ([[claims/package-publish#headless-approvals-per-run]]). `--keep-plugin-approvals` shares the desktop app's approvals; `--plugins-dir DIR` gives a CI job its own plugins and approvals.

## After install
Entries resolve at once, with no restart, except that updating a plugin with registered workspace panels requires restarting SolidCraft before re-entering the workspace ([[claims/package-publish#workspace-update-needs-restart]]). Gridfinity's README asks for a restart after installing as well as after updating ([[claims/plugin-contract#workspace-needs-restart-after-install]]); the vendor doc names only updating. The safe instruction for a workspace plugin is to restart after both.

To take a plugin away, `plugin.remove` deletes the package and its grant record; `plugin.revoke` deletes only the grant record and keeps the package ([[claims/package-publish#remove-vs-revoke]]).

## Where it stops holding
Everything above is from the docs at 7830a1cc (v0.66.0), unless a community plugin's README is named. The test guide's statements describe an experimental test build. Nothing here was observed in our own runs; an experiment that installs, edits and re-installs a plugin would turn most of it from "documented" into "seen".

## Related
- [[pages/package-layout-and-zip]] — what the zip must hold to pass review.
- [[pages/publish-github-releases-and-updates]] — updates install a new zip, with its own approval.
- [[pages/publish-solidcraft-workshop]] — the Workshop's `permissions` list, which does not name the same things as `approve`.
- [[pages/permissions-and-grants]] — what can be asked for, and what no plugin gets. The two overlap on grants against consent to run.
- [[pages/check-package-before-running]] — `plugin.inspect` and the approval hash a run needs.
- [[pages/budgets-and-limits]] — fuel and memory above the host ceiling are among what an install approves.
