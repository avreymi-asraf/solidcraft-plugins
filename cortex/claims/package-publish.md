---
type: claims
---
# Package, install and publish

How a plugin is packaged, installed, approved, updated and released: the zip, the install review and its hashes, grants, GitHub updates, host-version gates.

## zip-layout-and-limits
A plugin package is a `.zip` holding one plugin, with `plugin.json` and its component at the top or inside one top-level folder, limited to 256 entries, 16 MiB per file (64 MiB for an importer component), 64 MiB in all and 128 KiB for the manifest.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Installing", paragraph beginning "A zip holds one plugin"
    > A zip holds one plugin, with `plugin.json` and its component at the top or inside one top-level folder.
  - [[sources/solidcraft-plugins-md-7830a1cc]], same paragraph
    > The installer limits the archive to 256 entries, each file to 16 MiB (an importer component may be up to 64 MiB), and input and unpacked content to 64 MiB. The manifest has a separate 128 KiB cap.
- conditions: Docs at 7830a1cc (v0.66.0). Absolute paths, `..`, symlinks and device entries are refused.

## install-runs-no-code
Installing, enabling, reviewing or opening a plugin's dialog never runs plugin code, so a plugin's first code runs on its first call.
- status: draft
- basis: Vendor reference, first-hand; stated in several sections.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Installing"
    > Installation never runs plugin code.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Integration APIs"
    > Installing, enabling or discovering a plugin never runs an entry.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Grouping ribbon buttons", closing paragraph
    > Opening a command dialog executes no plugin code
- conditions: Docs at 7830a1cc (v0.66.0). Exceptions the doc names: a dialog hook runs while a dialog is open, and an entry with `x-solidcraft-dialog: false` runs on the click.

## grants-need-explicit-approve
A plugin gets no command groups, folders, extra fuel or extra memory unless `approve` is given at install (or Install is pressed in the review dialog); a package copied into the plugins folder by hand starts with no grants.
- status: draft
- basis: Vendor reference, first-hand; repeated in "Headless use".
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Installing"
    > Omitting `approve` grants no groups, folders, fuel or memory, including when replacing a plugin.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Installing"
    > A package copied into the plugin directory by hand also starts with no grants.
- conditions: Docs at 7830a1cc (v0.66.0).

## changed-package-must-be-reinstalled
Grants are bound to a hash of the exact manifest and component, so a package whose files were edited in place is refused until it is installed again with `"replace": true` and `approve`.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Headless use", "What a record allows"
    > A changed package, even one whose files were edited in place, runs only after it is installed and approved again (`plugin.install` with `replace: true` and `approve`); until then its import or run is refused.
- conditions: Docs at 7830a1cc (v0.66.0). Matters for a rebuild-and-run development loop. Icons are not part of the approval hash ("Icons and pictures").

## approve-must-match-manifest
In `plugin.install`'s `approve` object, `memory_mib` and `fuel` must each be omitted or exactly equal the manifest's `runtime.limits` value, and any group, folder or access mode the manifest does not request is refused.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Installing", paragraph after the `plugin.install` example
    > Approvals may only narrow the manifest's requests. An unrequested group, folder name or access mode returns a typed refusal. `memory_mib` is either omitted (the plugin runs under the app's ceiling) or exactly the manifest's `runtime.limits.memory_mib`. Likewise, `fuel` is omitted (Max plugin fuel applies) or exactly `runtime.limits.fuel`, up to the hard host ceiling.
- conditions: Docs at 7830a1cc (v0.66.0).

## dry-run-review-hashes
`plugin.install` with `"dry_run": true` validates and describes a package without installing it and returns an `approval` hash (manifest and component) and an `archive` hash (whole zip) to pass back when installing the reviewed package.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Installing"
    > Set `"dry_run": true` to check and describe the zip, including approval validation, without writing files or grants. The response includes an `approval` hash of the exact manifest and component.
- conditions: Docs at 7830a1cc (v0.66.0). Local-path installs may omit the hashes; URL installs require both; replacing the same id requires `"replace": true`.

## github-release-install
Installing from a GitHub URL requires a stable, versioned release whose assets contain exactly one plugin `.zip`, with the SHA-256 digest GitHub lists; source archives are not installed.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Installing", first paragraph
    > The repository must have exactly one plugin `.zip` among the release's files, in a stable, versioned release, served from the repository's own release downloads. Missing or ambiguous packages are refused; source archives are not installed.
- conditions: Docs at 7830a1cc (v0.66.0). Accepted forms: `owner/repo`, `owner/repo@<tag>`, GitHub URLs; other hosts refused.

## updates-from-github
A plugin that sets `"updates": {"github": "owner/repo"}` is offered a new version when the repository's latest stable release has a version tag newer than the installed `version` and an asset named `<id>.zip` or `<id>-<version>.zip`.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Updates"
    > The release is offered when it is a stable release, its tag is a version (`v1.1.0` or `1.1.0`) newer than the installed `version`, and it has an asset named `<id>.zip` or `<id>-<version>.zip` under that repository's releases, for which GitHub lists a sha256 digest. Both versions must be `major.minor.patch` versions.
- conditions: SolidCraft 0.49 and later; older versions refuse a manifest with this field. Docs at 7830a1cc (v0.66.0).

## new-fields-break-older-hosts
A manifest that sets an entry or top-level field an older SolidCraft release does not know is refused there, so a plugin using newer fields should set `min_host_version` (itself understood only from 0.45.0).
- status: draft
- basis: Vendor reference, first-hand; the rule recurs for `host_ui`, `file_first`, `updates` and the 0.45.0 fields.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Entries for agents and scripts"
    > Releases before this field existed refuse a manifest that sets it, like any unknown entry field, so the plugin does not load there; set `min_host_version` to match.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Versions"
    > Releases before 0.45.0 cannot understand these new top-level fields, including `min_host_version`: their existing unknown-field refusal still applies.
- conditions: Docs at 7830a1cc (v0.66.0). The doc rarely says which release introduced each field.

## extensions-for-free-metadata
Arbitrary plugin metadata belongs in the top-level `extensions` object, whose unknown keys the host ignores, while any other unknown top-level field is an error.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Versions", `extensions` bullet
    > Unknown keys and their JSON values inside this object are accepted and ignored by the host. It grants no capability or permission and changes no plugin behaviour. Unknown top-level fields remain errors.
- conditions: From SolidCraft 0.45.0; docs at 7830a1cc (v0.66.0). Distinct from an importer entry's `extensions` list of file suffixes.

## headless-approvals-per-run
By default, approvals given to `solidcraft-cli` or headless MCP last only for that run; `--keep-plugin-approvals` makes them shared with the desktop app, and `--plugins-dir DIR` gives a CI job its own plugins and approvals.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Headless use"
    > By default the approvals given in a run last for that run only. With `--keep-plugin-approvals` they use the same approvals as the desktop app
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Headless use", "Where they are kept"
    > `--plugins-dir DIR` points a run at another folder: a CI job or a script can keep its own plugins, and with `--keep-plugin-approvals` its own approvals, there, apart from the user's.
- conditions: Docs at 7830a1cc (v0.66.0). With `mcp`, both need `--headless`.

## install-not-in-batch
`plugin.install` and `plugin.remove` must be sent as separate `engine.execute` requests: `engine.batch` and `engine.script` refuse them before any earlier step runs.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Removing", after the command table
    > On desktop, send `plugin.install` and `plugin.remove` as separate `engine.execute` requests. `engine.batch` and `engine.script` refuse these external file operations before any earlier step runs.
- conditions: Docs at 7830a1cc (v0.66.0).

## workspace-update-needs-restart
Updating a plugin that has registered workspace panels requires restarting SolidCraft before re-entering its workspace, while other installs and updates take effect with no restart.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Plugin workspaces"
    > Updating a plugin with registered workspace panels requires restarting SolidCraft before re-entry.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Installing", end
    > The entries resolve immediately, with no restart.
- conditions: Docs at 7830a1cc (v0.66.0).
