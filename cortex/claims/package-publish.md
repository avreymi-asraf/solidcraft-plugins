---
type: claims
---
# Package, install and publish

How a plugin is packaged and installed, and how its grants are stored.

## install-from-zip-dry-run
A plugin installs from a `.zip` through Preferences > Plugins or `plugin.install`, whose `dry_run: true` validates and describes the package, including supplied approvals, without writing files or grants.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source, two sections.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Boundary and lifecycle", step 1
    > Install a plugin zip through **Preferences > Plugins** or `plugin.install`. Its `dry_run: true`
    > mode describes the package without writing files or grants.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Consent and identity", second paragraph
    > `plugin.install` with `dry_run: true`
    > validates and describes the archive,
    > including supplied approvals, without writing anything.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## install-grants-only-what-approved
`plugin.install` stores only the grants passed in its `approve` object, and replaces the stored set; omitting `approve`, or installing a package by hand, leaves the plugin with no command groups and no folders.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source, two sections.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Boundary and lifecycle", step 1
    > `plugin.install` stores only the supplied
    > `approve` grants; omitting `approve` grants nothing. A manually installed package also receives no
    > stored grants.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Command and data surface", paragraph on `plugin.install`
    > Omitting `approve` leaves no grants, including after replacement. Explicit approvals
    > replace the stored set, so stale grants cannot survive an update.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. Each folder approval has `name`, an absolute local `path`, `read` and `write`.

## grants-are-not-run-consent
Install-time grants authorize only command groups and folders; every run still needs the inspected content hash, and agent chat asks separately before running external code.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Consent and identity", second paragraph
    > Stored installation grants authorize only the listed groups and folders; they do not approve
    > running external code.
    > [...]
    > Each execution still requires the
    > reviewed manifest-and-component identity
    > from `plugin.inspect`. Agent chat separately asks before running external code
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## headless-grants-need-flag
A CLI or headless MCP process keeps install approvals only for that run unless started with `--keep-plugin-approvals`, which makes it share the desktop app's grant store (or the one in `--plugins-dir DIR`).
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Change the host ceilings without rebuilding", last paragraph
    > Approvals given at install last for the run; with `--keep-plugin-approvals` these processes read
    > and write the same grant store as the desktop app, or the one in `--plugins-dir DIR`
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## remove-vs-revoke
`plugin.remove` deletes a package and its grant record, while `plugin.revoke` deletes only the grant record and keeps the package.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Command and data surface", paragraph on `plugin.install`
    > Removing a package
    > through `plugin.remove` deletes its grant record; `plugin.revoke` deletes the record and keeps the
    > package.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.
