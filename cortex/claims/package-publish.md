---
type: claims
---
# Package, install and publish

How a plugin is packaged, installed (by a person or a program), checked in CI and released with updates.

## zip-holds-manifest-and-component-not-tests
A plugin's release `.zip` holds `plugin.json`, the component and any required assets at its top level, and leaves the `tests` folder out.
- status: draft
- basis: The vendor's own tutorial, first-hand: the zip command in Step 8 and the CI section. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 8: install it"
    > zip -r ../plate-maker.zip plugin.json plate-maker.wasm
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Check every push and publish releases"
    > Package the manifest, component and required assets, leaving tests in the source repository.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## install-ui-shows-requests
A person installs a plugin in **Preferences › Plugins › Install plugin…** by picking the `.zip`; a confirmation screen shows what the plugin asks for, **Install** approves it, and its entries appear at once.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 8: install it"
    > The confirmation screen shows what the plugin asks for; **Install** approves it.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## plugin-install-command-dry-run
A program installs a plugin with the `plugin.install` command, which never opens a dialog, and can send `"dry_run": true` first to review what the plugin asks for.
- status: draft
- basis: The vendor's own tutorial, first-hand, pointing to the Installing section of `docs/plugins.md` for details. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 8: install it"
    > A program installs it with `plugin.install`, which never opens a dialog: send `"dry_run": true` first to review what it asks for
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## ci-check-and-test-require-cases
The recommended CI builds the component against the WIT of the supported SolidCraft version, with a matching `solidcraft-cli` release, and runs `plugin check` and `plugin test --require-cases` on the built package folder before making the archive.
- status: draft
- basis: The vendor's own tutorial, first-hand; a recommendation. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Check every push and publish releases"
    > Use a CLI release matching the WIT you build against.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## github-release-update-flow
For updates through GitHub, the manifest sets `updates.github` to `owner/name`, each release bumps `version` to a new `major.minor.patch` with a matching tag (e.g. `v0.2.0`), and a stable GitHub release carries the checked archive named `<id>.zip` or `<id>-<version>.zip`.
- status: draft
- basis: The vendor's own tutorial, first-hand, as a numbered procedure; details are deferred to the Updates section of `docs/plugins.md`. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Check every push and publish releases", steps 1 to 3
    > publish a stable GitHub release with the checked archive attached as `<id>.zip` or `<id>-<version>.zip`
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## release-asset-sha256-digest
SolidCraft verifies a plugin update download with the SHA-256 digest GitHub lists for the release asset, so the asset must have one.
- status: draft
- basis: The vendor's own tutorial, first-hand, one step. Nothing run by us; when GitHub lists such a digest is not explained.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Check every push and publish releases", step 4
    > Verify the release asset has a SHA-256 digest listed by GitHub. SolidCraft uses this digest to verify downloads.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## host-ceilings-raised-by-user-or-cli-file
The host's ceilings are raised by the user in **Preferences › Plugins** (e.g. **Max plugin host calls**, **Max plugin guest time (ms)**) or, for `solidcraft-cli`, by `max_host_calls` / `max_deadline_ms` in a file passed with `--plugin-limits`.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Limits", paragraph on 300 commands
    > or set `"max_host_calls": 300` in the file passed to `solidcraft-cli --plugin-limits`.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.
