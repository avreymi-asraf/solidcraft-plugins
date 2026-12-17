---
type: claims
---
# Package, install and publish

How a plugin is packaged, installed (by a person or a program), checked in CI and released with updates.

## zip-holds-manifest-and-component-not-tests
A plugin's release `.zip` holds `plugin.json`, the component and any required assets at its top level, and leaves the `tests` folder out.
- status: checked
- basis: The vendor's own tutorial, first-hand: the zip command in Step 8 and the CI section. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 8: install it"
    > zip -r ../plate-maker.zip plugin.json plate-maker.wasm
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Check every push and publish releases"
    > Package the manifest, component and required assets, leaving tests in the source repository.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## install-ui-shows-requests
A person installs a plugin in **Preferences › Plugins › Install plugin…** by picking the `.zip`; a confirmation screen shows what the plugin asks for, **Install** approves it, and its entries appear at once.
- status: checked
- basis: The vendor's own tutorial, first-hand; the community template's README says the same, second-hand on the app's behaviour. Neither was run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 8: install it"
    > The confirmation screen shows what the plugin asks for; **Install** approves it.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Install it"
    > In SolidCraft, open **Preferences › Plugins**, choose **Install plugin…** and pick `dist/<id>.zip`.
    > The confirmation shows what the plugin asks for, and **Install** approves it.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17; the template README at 8eda628, written for SolidCraft 0.50.0-0.55.0, says the template's command then appears in the Model tab.

## plugin-install-command-dry-run
A program installs a plugin with the `plugin.install` command, which never opens a dialog, and can send `"dry_run": true` first to review what the plugin asks for.
- status: checked
- basis: The vendor's own tutorial, first-hand, pointing to the Installing section of `docs/plugins.md` for details. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 8: install it"
    > A program installs it with `plugin.install`, which never opens a dialog: send `"dry_run": true` first to review what it asks for
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## ci-check-and-test-require-cases
The recommended CI builds the component against the WIT of the supported SolidCraft version, with a matching `solidcraft-cli` release, and runs `plugin check` and `plugin test --require-cases` on the built package folder before making the archive.
- status: checked
- basis: The vendor's own tutorial, first-hand; a recommendation. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Check every push and publish releases"
    > Use a CLI release matching the WIT you build against.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## github-release-update-flow
For updates through GitHub, the manifest sets `updates.github` to `owner/name`, each release bumps `version` to a new `major.minor.patch` with a matching tag (e.g. `v0.2.0`), and a stable GitHub release carries the checked archive named `<id>.zip` or `<id>-<version>.zip`.
- status: checked
- basis: The vendor's own tutorial, first-hand, as a numbered procedure; details are deferred to the Updates section of `docs/plugins.md`. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Check every push and publish releases", steps 1 to 3
    > publish a stable GitHub release with the checked archive attached as `<id>.zip` or `<id>-<version>.zip`
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## release-asset-sha256-digest
SolidCraft verifies a plugin update download with the SHA-256 digest GitHub lists for the release asset, so the asset must have one.
- status: checked
- basis: The vendor's own tutorial, first-hand, one step; the community template's README says the same, second-hand on the app's behaviour, and adds that only stable releases are offered. Nothing run by us; when GitHub lists such a digest is not explained.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Check every push and publish releases", step 4
    > Verify the release asset has a SHA-256 digest listed by GitHub. SolidCraft uses this digest to verify downloads.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Release a new version"
    > SolidCraft offers stable releases only, and checks the download against the sha256 digest GitHub
    > lists for it.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17; template README at 8eda628.

## host-ceilings-raised-by-user-or-cli-file
The host's ceilings are raised by the user in **Preferences › Plugins** (e.g. **Max plugin host calls**, **Max plugin guest time (ms)**) or, for `solidcraft-cli`, by `max_host_calls` / `max_deadline_ms` in a file passed with `--plugin-limits`.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Limits", paragraph on 300 commands
    > or set `"max_host_calls": 300` in the file passed to `solidcraft-cli --plugin-limits`.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## zip-layout-and-limits
A plugin package is a `.zip` holding one plugin, with `plugin.json` and its component at the top or inside one top-level folder, limited to 256 entries, 16 MiB per file (64 MiB for an importer component), 64 MiB in all and 128 KiB for the manifest.
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Installing", paragraph beginning "A zip holds one plugin"
    > A zip holds one plugin, with `plugin.json` and its component at the top or inside one top-level folder.
  - [[sources/solidcraft-plugins-md-7830a1cc]], same paragraph
    > The installer limits the archive to 256 entries, each file to 16 MiB (an importer component may be up to 64 MiB), and input and unpacked content to 64 MiB. The manifest has a separate 128 KiB cap.
- conditions: Docs at 7830a1cc (v0.66.0). Absolute paths, `..`, symlinks and device entries are refused.

## install-runs-no-code
Installing, reviewing, enabling or discovering a plugin never runs plugin code, and opening a command dialog runs none unless the entry has a dialog hook, which runs while its dialog is open and as fields change; so a plugin without dialog hooks first runs code on its first call.
- status: checked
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
- status: checked
- basis: Two vendor references at one commit, first-hand: `docs/plugins.md` (in "Installing", repeated in "Headless use") and the runtime reference (two sections). Nothing run by us.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Installing"
    > Omitting `approve` grants no groups, folders, fuel or memory, including when replacing a plugin.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Installing"
    > A package copied into the plugin directory by hand also starts with no grants.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Boundary and lifecycle", step 1
    > `plugin.install` stores only the supplied
    > `approve` grants; omitting `approve` grants nothing. A manually installed package also receives no
    > stored grants.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Command and data surface", paragraph on `plugin.install`
    > Omitting `approve` leaves no grants, including after replacement. Explicit approvals
    > replace the stored set, so stale grants cannot survive an update.
- conditions: Docs at 7830a1cc (v0.66.0). Each folder approval has `name`, an absolute local `path`, `read` and `write` (runtime reference).

## changed-package-must-be-reinstalled
Grants are bound to a hash of the exact manifest and component, so a package whose files were edited in place is refused until it is installed again with `"replace": true` and `approve`.
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Headless use", "What a record allows"
    > A changed package, even one whose files were edited in place, runs only after it is installed and approved again (`plugin.install` with `replace: true` and `approve`); until then its import or run is refused.
- conditions: Docs at 7830a1cc (v0.66.0). Matters for a rebuild-and-run development loop. Icons are not part of the approval hash ("Icons and pictures").

## approve-must-match-manifest
In `plugin.install`'s `approve` object, `memory_mib` and `fuel` must each be omitted or exactly equal the manifest's `runtime.limits` value, and any group, folder or access mode the manifest does not request is refused.
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Installing", paragraph after the `plugin.install` example
    > Approvals may only narrow the manifest's requests. An unrequested group, folder name or access mode returns a typed refusal. `memory_mib` is either omitted (the plugin runs under the app's ceiling) or exactly the manifest's `runtime.limits.memory_mib`. Likewise, `fuel` is omitted (Max plugin fuel applies) or exactly `runtime.limits.fuel`, up to the hard host ceiling.
- conditions: Docs at 7830a1cc (v0.66.0).

## dry-run-review-hashes
`plugin.install` with `"dry_run": true` validates and describes a package without installing it and returns an `approval` hash (manifest and component) and an `archive` hash (whole zip) to pass back when installing the reviewed package.
- status: checked
- basis: Two vendor references at one commit, first-hand: `docs/plugins.md` names both hashes; the runtime reference says the same of the dry run's validation and of writing nothing, without naming the hashes.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Installing"
    > Set `"dry_run": true` to check and describe the zip, including approval validation, without writing files or grants. The response includes an `approval` hash of the exact manifest and component.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Boundary and lifecycle", step 1
    > Install a plugin zip through **Preferences > Plugins** or `plugin.install`. Its `dry_run: true`
    > mode describes the package without writing files or grants.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Consent and identity", second paragraph
    > `plugin.install` with `dry_run: true`
    > validates and describes the archive,
    > including supplied approvals, without writing anything.
- conditions: Docs at 7830a1cc (v0.66.0). Local-path installs may omit the hashes; URL installs require both; replacing the same id requires `"replace": true`. The runtime reference adds that the dry run also validates supplied approvals.

## github-release-install
Installing from a GitHub URL requires a stable, versioned release whose assets contain exactly one plugin `.zip`, with the SHA-256 digest GitHub lists; source archives are not installed.
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Installing", first paragraph
    > The repository must have exactly one plugin `.zip` among the release's files, in a stable, versioned release, served from the repository's own release downloads. Missing or ambiguous packages are refused; source archives are not installed.
- conditions: Docs at 7830a1cc (v0.66.0). Accepted forms: `owner/repo`, `owner/repo@<tag>`, GitHub URLs; other hosts refused.

## updates-from-github
A plugin that sets `"updates": {"github": "owner/repo"}` is offered a new version when the repository's latest stable release has a version tag newer than the installed `version` and an asset named `<id>.zip` or `<id>-<version>.zip`.
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Updates"
    > The release is offered when it is a stable release, its tag is a version (`v1.1.0` or `1.1.0`) newer than the installed `version`, and it has an asset named `<id>.zip` or `<id>-<version>.zip` under that repository's releases, for which GitHub lists a sha256 digest. Both versions must be `major.minor.patch` versions.
- conditions: SolidCraft 0.49 and later; older versions refuse a manifest with this field. Docs at 7830a1cc (v0.66.0).

## new-fields-break-older-hosts
A manifest that sets an entry or top-level field an older SolidCraft release does not know is refused there, so a plugin using newer fields should set `min_host_version` (itself understood only from 0.45.0).
- status: checked
- basis: Vendor reference, first-hand; the rule recurs for `host_ui`, `file_first`, `updates` and the 0.45.0 fields.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Entries for agents and scripts"
    > Releases before this field existed refuse a manifest that sets it, like any unknown entry field, so the plugin does not load there; set `min_host_version` to match.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Versions"
    > Releases before 0.45.0 cannot understand these new top-level fields, including `min_host_version`: their existing unknown-field refusal still applies.
- conditions: Docs at 7830a1cc (v0.66.0). The doc rarely says which release introduced each field.

## extensions-for-free-metadata
Arbitrary plugin metadata belongs in the top-level `extensions` object, whose unknown keys the host ignores, while any other unknown top-level field is an error.
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Versions", `extensions` bullet
    > Unknown keys and their JSON values inside this object are accepted and ignored by the host. It grants no capability or permission and changes no plugin behaviour. Unknown top-level fields remain errors.
- conditions: From SolidCraft 0.45.0; docs at 7830a1cc (v0.66.0). Distinct from an importer entry's `extensions` list of file suffixes.

## headless-approvals-per-run
By default, approvals given to `solidcraft-cli` or headless MCP last only for that run; `--keep-plugin-approvals` makes them shared with the desktop app, and `--plugins-dir DIR` gives a CI job its own plugins and approvals.
- status: checked
- basis: Two vendor references at one commit, first-hand: `docs/plugins.md` and the runtime reference.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Headless use"
    > By default the approvals given in a run last for that run only. With `--keep-plugin-approvals` they use the same approvals as the desktop app
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Headless use", "Where they are kept"
    > `--plugins-dir DIR` points a run at another folder: a CI job or a script can keep its own plugins, and with `--keep-plugin-approvals` its own approvals, there, apart from the user's.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Change the host ceilings without rebuilding", last paragraph
    > Approvals given at install last for the run; with `--keep-plugin-approvals` these processes read
    > and write the same grant store as the desktop app, or the one in `--plugins-dir DIR`
- conditions: Docs at 7830a1cc (v0.66.0). With `mcp`, both need `--headless`.

## install-not-in-batch
On desktop, `plugin.install` and `plugin.remove` must be sent as separate `engine.execute` requests: `engine.batch` and `engine.script` refuse them before any earlier step runs.
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Removing", after the command table
    > On desktop, send `plugin.install` and `plugin.remove` as separate `engine.execute` requests. `engine.batch` and `engine.script` refuse these external file operations before any earlier step runs.
- conditions: Docs at 7830a1cc (v0.66.0).

## workspace-update-needs-restart
Updating a plugin that has registered workspace panels requires restarting SolidCraft before re-entering its workspace, while other installs and updates take effect with no restart.
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Plugin workspaces"
    > Updating a plugin with registered workspace panels requires restarting SolidCraft before re-entry.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Installing", end
    > The entries resolve immediately, with no restart.
- conditions: Docs at 7830a1cc (v0.66.0).

## grants-are-not-run-consent
Install-time grants authorize only command groups and folders; every run still needs the inspected content hash, and agent chat asks separately before running external code.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Consent and identity", second paragraph
    > Stored installation grants authorize only the listed groups and folders; they do not approve
    > running external code.
    > [...]
    > Each execution still requires the
    > reviewed manifest-and-component identity
    > from `plugin.inspect`. Agent chat separately asks before running external code
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## remove-vs-revoke
`plugin.remove` deletes a package and its grant record, while `plugin.revoke` deletes only the grant record and keeps the package.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Command and data surface", paragraph on `plugin.install`
    > Removing a package
    > through `plugin.remove` deletes its grant record; `plugin.revoke` deletes the record and keeps the
    > package.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## package-is-folder-with-plugin-json
In the test distribution a plugin package is a folder (e.g. `plugins/example-box`) holding a `plugin.json` manifest and the compiled component, and `plugin.inspect` and `plugin.run` take that folder's path.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us. The component's file name inside the folder is not given.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Run the Windows test distribution", step 2
    > Open `plugins/example-box/plugin.json` in a text editor.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Inspect and run another package", the inspect script
    > [{"command":"plugin.inspect","params":{"path":"plugins/example-box"}}]
- conditions: SolidCraft commit 7830a1cc (v0.66.0), Windows test distribution.

## approval-hash-is-not-a-signature
The approval hash identifies a package's exact content only; it is not a publisher signature and does not show that a package is safe.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Inspect and run another package", first paragraph
    > The hash identifies exact content; it is
    > not a publisher signature or proof that a package is safe.
- conditions: SolidCraft commit 7830a1cc (v0.66.0).

## install-review-before-code-runs
A plugin's file-format slots are declared in the manifest (kind, extensions, label, options, needs_plugin_data), so the install review shows them before any of its code runs; a panel plugin's static `ui-provider.describe()` declarations are read at install time so the approval screen can list them without running any entry, though `describe()` is itself guest code.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc. How the host reads `describe()` without running an entry is not said.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], header comment (lines 8-10) and `ui-provider` (lines 405-406)
    > A plugin [...]
    > declares its slots in its manifest (kind, extensions, label, options, needs_plugin_data), so [...]
    > the install review shows them before any of its code runs [...]
    > Static declarations are read at install time, [...]
    > so the approval screen can list them without running any entry.
- conditions: commit 7830a1cc.

## package-folder-and-zip
The template's build makes two things: the package folder `dist/<id>/` with `plugin.json`, `plugin.wasm`, `tests/` (and `assets/` when present), which `plugin check` and `plugin test` read, and `dist/<id>.zip`, the same without `tests/`, which is what is installed and released.
- status: checked
- basis: The template's build script and README, first-hand for what it builds; that the installed zip must lack `tests/` is not said, only that the template leaves them out.
  - [[sources/alpdmr-plugin-template-8eda628]], scripts/build.sh, header comment and zip line
    > The zip holds the package without its tests.
    > [...] (cd "dist/$id" && zip -qr "../$id.zip" . -x 'tests/*')
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Build"
    > `dist/<id>.zip`: the same without `tests/`, the file you install and release.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Check and test"
    > solidcraft-cli plugin check dist/<id>
    > solidcraft-cli plugin test dist/<id> --require-cases
- conditions: Template at 8eda628.

## assets-folder-ships-in-zip
Files that `plugin.json` refers to, such as icons, go in an `assets/` folder, which the template's build copies into the package and the zip.
- status: checked
- basis: The template's build script and README, first-hand for the template's convention; whether the host requires the folder name `assets/` is not said.
  - [[sources/alpdmr-plugin-template-8eda628]], scripts/build.sh
    > # Files plugin.json refers to, such as icons, go in assets/ and ship in the zip.
- conditions: Template at 8eda628.

## zip-paths-need-forward-slash
SolidCraft requires the paths inside a plugin zip to use `/`; Windows PowerShell 5.1's `Compress-Archive` writes `\` for files in folders, so the template's `build.ps1` writes the zip with .NET's ZipFile instead.
- status: checked
- basis: The template author's comment, second-hand on the host's requirement; first-hand for the workaround.
  - [[sources/alpdmr-plugin-template-8eda628]], scripts/build.ps1, comment before the zip
    > The zip's paths use `/`, which SolidCraft requires. Compress-Archive in Windows PowerShell 5.1
    > # writes `\` for files in folders, such as assets\icon.svg, so the zip is written here instead.
- conditions: Template at 8eda628; Windows PowerShell 5.1.

## github-release-updates-need-matching-tag-and-repo
SolidCraft offers a GitHub release as an update to a plugin only when the release's tag is the plugin's `version` (as `v<version>`) and it comes from the repository named in `plugin.json`'s `updates.github`.
- status: checked
- basis: The template author's CI comment and README, second-hand on the app's behaviour; the `v` prefix is the template's convention, which its CI enforces, and may not be the host's rule.
  - [[sources/alpdmr-plugin-template-8eda628]], .github/workflows/ci.yml, comment in the release job
    > SolidCraft offers a release as an update only when its tag is the plugin's version and it
    > # comes from the repository plugin.json names
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Start your plugin", step 2
    > `updates.github`: your repository, as `owner/name`. SolidCraft looks for new releases there.
- conditions: As the template states it at 8eda628 (SolidCraft 0.50.0-0.55.0).

## release-zip-top-level
Teardrop's release package is a zip with `plugin.json` and the component `.wasm` at its top level (no folder), named `<id>-<version>.zip`; test cases are not in it.
- status: checked
- basis: The author's README, first-hand; the released package in our snapshot (`package/`, unpacked) holds exactly those two files.
  - [[sources/teardrop-holes-314b7d0]], `README.md`, end of "Build and test"
    > The package for a release is a zip of `teardrop-holes/plugin.json` and `teardrop-holes/teardrop-holes.wasm` at its top level, named `teardrop-holes-<version>.zip`.
- conditions: Teardrop 1.1.0, SolidCraft 0.53. Captured 2026-12-17.

## install-from-github-url
Teardrop's manifest names its GitHub repo under `updates`, and its README tells users to install by pasting `owner/repo` into File › Plugins… › Install from URL…, after which SolidCraft offers new releases on the plugin's card.
- status: checked
- basis: The plugin's manifest and README, first-hand for the declaration; the install and update behaviour is the author's statement.
  - [[sources/teardrop-holes-314b7d0]], `package/plugin.json`, `updates`; `README.md`, "Install"
    > "updates": {"github": "MarkusReichart/solidcraft-teardrop-holes"}, [...] SolidCraft offers new releases on the plugin's card.
- conditions: SolidCraft 0.53 or later. Captured 2026-12-17.

## workshop-json-fields
Teardrop publishes to the Workshop with a `solidcraft-workshop.json` at its repo root (`"schema": 1`) holding `id`, `name`, `kind: "plugin"`, `version`, `licence`, `min_app_version`, `summary`, `description` (a path, `README.md`), `category`, `tags`, `permissions` and `files`, where the package is a release asset with `"role": "package"` and images are repo paths with `"role": "image"`.
- status: checked
- basis: One community plugin's Workshop file, first-hand for what it holds; which fields the Workshop requires is not shown.
  - [[sources/teardrop-holes-314b7d0]], `source/solidcraft-workshop.json`
    > {"asset": "teardrop-holes-1.1.0.zip", "role": "package"},
- conditions: Teardrop 1.1.0. Captured 2026-12-17.

## workshop-permissions-are-namespaces
Teardrop's Workshop file lists as `permissions` one `commands:<namespace>` per namespace of its manifest's `runtime.commands` (`inspect`, `model`, `sketch`, `solid`), while its README says it asks for no folders, no network and no command groups.
- status: checked
- basis: One community plugin's Workshop file compared by us with its manifest and README; first-hand. How the Workshop derives or checks this list is not shown.
  - [[sources/teardrop-holes-314b7d0]], `source/solidcraft-workshop.json`, `permissions`; `README.md`, "Install"
    > "commands:inspect", "commands:model", "commands:sketch", "commands:solid" [...] The plugin asks for no folders, no network and no command groups.
- conditions: Teardrop 1.1.0. Captured 2026-12-17.

## two-version-field-names
Teardrop names its minimum SolidCraft version `min_host_version` in `plugin.json` and `min_app_version` in `solidcraft-workshop.json`, both `"0.53.0"`.
- status: checked
- basis: The plugin's two files, first-hand.
  - [[sources/teardrop-holes-314b7d0]], `package/plugin.json`; `source/solidcraft-workshop.json`
    > "min_host_version": "0.53.0", [...] "min_app_version": "0.53.0",
- conditions: Teardrop 1.1.0. Captured 2026-12-17.

## zip-with-top-folder-named-by-id
Gridfinity's release zip holds one top folder named by the plugin id (`gridfinity/`) with `plugin.json`, `plugin.wasm` and its icon SVGs under `i/`, and is named `<id>-<version>.zip` from the manifest's version.
- status: checked
- basis: One community plugin's build script, first-hand; the released package snapshot has the same files.
  - [[sources/gridfinity-658edf9]], `build.sh` lines 10-11
    > VERSION=$(python3 -c "import json;print(json.load(open('gridfinity/plugin.json'))['version'])")
- conditions: Gridfinity 1.7.6, 2026-12-17. The icons are named in the manifest by `x-solidcraft-icon` (e.g. `i/bin.svg`). The host tests in `package/gridfinity/tests/` are left out of the zip on purpose (README, "Build": "The tests are left out of the zip.").

## manifest-version-is-the-only-version
Gridfinity's `build.sh` names the release zip from `plugin.json`'s `version` alone, and `Cargo.toml`'s version (1.7.1) is used nowhere in packaging; `solidcraft-workshop.json` carries its own hand-written version and asset name (1.7.6, `gridfinity-1.7.6.zip`), which match the manifest but are not taken from it.
- status: checked
- basis: One community plugin's files, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/Cargo.toml` `[package]`; `plugin.json`; `solidcraft-workshop.json`
    > version = "1.7.1"
  - [[sources/gridfinity-658edf9]], `build.sh`
    > VERSION=$(python3 -c "import json;print(json.load(open('gridfinity/plugin.json'))['version'])")
- conditions: Gridfinity 1.7.6 (commit 658edf9), 2026-12-17.

## workshop-listing-file
Gridfinity publishes to the Workshop with a `solidcraft-workshop.json` at the repo root: `schema` 1, id, `kind` "plugin", version, licence, `min_app_version`, a summary, a description taken from a Markdown file, category, tags, permissions as `commands:<namespace>`, and files (the release zip as an `asset` with role `package`, screenshots as `path` with role `image`).
- status: checked
- basis: One community plugin's listing file, first-hand for what it holds; that the Workshop reads every field this way is not shown by it.
  - [[sources/gridfinity-658edf9]], `solidcraft-workshop.json`
    > "description": "WORKSHOP.md",
- conditions: Gridfinity 1.7.6, 2026-12-17. The eight permissions listed (`commands:drawing`, `commands:inspect`, `commands:model`, `commands:parameters`, `commands:sketch`, `commands:solid`, `commands:storage`, `commands:timeline`) name 8 of the 14 command namespaces in `runtime.commands` (not `plugin`, `appearance`, `select`, `body`, `component`, `joint`), and none of the manifest's `capabilities`; whether the listing is stale or the field means something narrower is not shown.

## manifest-updates-from-github
Gridfinity's manifest names where updates come from with `"updates": {"github": "<owner>/<repo>"}`.
- status: checked
- basis: One community plugin's manifest, first-hand; what the host does with the field is not shown.
  - [[sources/gridfinity-658edf9]], `plugin.json`, top level
    > "updates": {"github": "tharje/gridfinity-solidcraft"},
- conditions: Gridfinity 1.7.6, min_host_version 0.53.0, 2026-12-17.

## one-release-per-host-version
Gridfinity raises `min_host_version` to the newest SolidCraft it relies on and points users of older hosts to older releases, because, in the author's words, the experimental plugin runtime may make other host versions refuse the package.
- status: checked
- basis: The author's README status note, first-hand for their practice.
  - [[sources/gridfinity-658edf9]], README.md, status note
    > SolidCraft's plugin runtime is itself experimental, so other versions may refuse the
- conditions: Gridfinity 1.7.6 requires 0.53.0; the note lists separate releases for 0.43-0.44, 0.45, 0.46.2-0.47, 0.49.1, 0.50-0.51 and 0.52 (2026-12-17).

## install-routes
A plugin zip installs from the Plugins menu, from a script with `plugin.install` (`"replace": true` to update), or by unpacking it into the per-OS plugins folder.
- status: checked
- basis: The author's README; their instructions, not tried by us.
  - [[sources/gridfinity-658edf9]], README.md, "Install"
    > `~/.local/share/solidcraft/plugins/` (Linux), `%LOCALAPPDATA%/SolidCraft/plugins` (Windows) or
- conditions: SolidCraft 0.53.0 era, 2026-12-17.

## approvals-replace-stored-grants
The grants given in a `plugin.install` replace the plugin's stored set of grants, so grants of an earlier version do not survive an update.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source. (Split from a claim merged into `grants-need-explicit-approve`.)
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Command and data surface", paragraph on `plugin.install`
    > Explicit approvals
    > replace the stored set, so stale grants cannot survive an update.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## install-from-command-search-has-no-picker
In SolidCraft 0.66.0, running "Install Plugin" from command search runs `plugin.install` with no parameters and shows the error "provide exactly one of path or url" instead of asking for a file; the Preferences search for "plugin" shows the buttons "Install plugin…" and "Install from URL…".
- status: checked
- basis: Our own experiment, first-hand, by keyboard in the app.
  - [[sources/exp-plugin-ui-agent-survey-2026-12-17]], Text item 9
    > Running "Install Plugin" from command search ran `plugin.install` with no parameters and showed the error toast "provide exactly one of path or url".
- conditions: SolidCraft 0.66.0, Windows, 2026-12-17. Whether the Preferences buttons open a file picker was not seen (no click reached the app).

## mcp-install-zip-root-reported
Our survey's record states that `plugin.install` over headless MCP needed a `.zip` with `plugin.json` at the zip's root and at most 256 entries, and so re-zipped the Workshop packages that nest `plugin.json` in a folder.
- status: checked
- basis: The experimenter's account in our own record. The install script re-zipped every package before installing it, and the record quotes no refusal of a nested zip, so the need was stated, not shown by a refused install. It goes against the vendor reference's "at the top or inside one top-level folder" ([[claims/package-publish#zip-layout-and-limits]]).
  - [[sources/exp-plugin-ui-agent-survey-2026-12-17]], Text item 1
    > `plugin.install` over MCP needed a `.zip` with `plugin.json` at the zip root and at most 256 entries, so packages that nest plugin.json in a folder were re-zipped
- conditions: solidcraft-cli 0.67.0, `mcp --headless`, Linux, 2026-12-17. SolidParts installed from its original zip of 256 files.

## workshop-api-gives-packages-and-hashes
The SolidCraft Workshop has a JSON API: `https://workshop.solidcraft.io/api/items?kind=plugin` lists plugins in pages (`limit`, then `cursor=nextCursor`), and `/api/items/at/plugin/<owner>/<slug>` gives each version with its package download URL and SHA-256; all 78 packages downloaded on 2026-12-17 matched their SHA-256.
- status: checked
- basis: Our own experiment, first-hand; the API is not documented in any source the cortex holds.
  - [[sources/exp-plugin-ui-agent-survey-2026-12-17]], Text item 1
    > For each item, `/api/items/at/plugin/<owner>/<slug>` gave versions with the package download URL and SHA-256; all 78 packages downloaded and their SHA-256 matched.
- conditions: 2026-12-17, 78 plugins listed. Python's urllib got HTTP 403 where curl worked.
