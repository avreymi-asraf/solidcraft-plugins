---
type: claims
---
# Package, install and publish

How a plugin is packaged, installed, updated and published to the Workshop.

## zip-with-top-folder-named-by-id
Gridfinity's release zip holds one top folder named by the plugin id (`gridfinity/`) with `plugin.json`, `plugin.wasm` and its icon SVGs under `i/`, and is named `<id>-<version>.zip` from the manifest's version.
- status: draft
- basis: One community plugin's build script, first-hand; the released package snapshot has the same files.
  - [[sources/gridfinity-658edf9]], `build.sh` lines 10-11
    > VERSION=$(python3 -c "import json;print(json.load(open('gridfinity/plugin.json'))['version'])")
- conditions: Gridfinity 1.7.6, 2026-12-17. The icons are named in the manifest by `x-solidcraft-icon` (e.g. `i/bin.svg`). The host tests in `package/gridfinity/tests/` are left out of the zip on purpose (README, "Build": "The tests are left out of the zip.").

## manifest-version-is-the-only-version
Only `plugin.json`'s `version` reaches the release (the zip name and the Workshop listing): Gridfinity's `Cargo.toml` says 1.7.1 while its manifest and listing say 1.7.6.
- status: draft
- basis: One community plugin's files, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/Cargo.toml` `[package]`; `plugin.json`; `solidcraft-workshop.json`
    > version = "1.7.1"
- conditions: Gridfinity 1.7.6 (commit 658edf9), 2026-12-17.

## workshop-listing-file
Gridfinity publishes to the Workshop with a `solidcraft-workshop.json` at the repo root: `schema` 1, id, `kind` "plugin", version, licence, `min_app_version`, a summary, a description taken from a Markdown file, category, tags, permissions as `commands:<namespace>`, and files (the release zip as an `asset` with role `package`, screenshots as `path` with role `image`).
- status: draft
- basis: One community plugin's listing file, first-hand for what it holds; that the Workshop reads every field this way is not shown by it.
  - [[sources/gridfinity-658edf9]], `solidcraft-workshop.json`
    > "description": "WORKSHOP.md",
- conditions: Gridfinity 1.7.6, 2026-12-17. The eight permissions listed (`commands:drawing`, `commands:inspect`, `commands:model`, `commands:parameters`, `commands:sketch`, `commands:solid`, `commands:storage`, `commands:timeline`) name 8 of the 14 command namespaces in `runtime.commands` (not `plugin`, `appearance`, `select`, `body`, `component`, `joint`), and none of the manifest's `capabilities`; whether the listing is stale or the field means something narrower is not shown.

## manifest-updates-from-github
Gridfinity's manifest names where updates come from with `"updates": {"github": "<owner>/<repo>"}`.
- status: draft
- basis: One community plugin's manifest, first-hand; what the host does with the field is not shown.
  - [[sources/gridfinity-658edf9]], `plugin.json`, top level
    > "updates": {"github": "tharje/gridfinity-solidcraft"},
- conditions: Gridfinity 1.7.6, min_host_version 0.53.0, 2026-12-17.

## one-release-per-host-version
Gridfinity raises `min_host_version` to the newest SolidCraft it relies on and points users of older hosts to older releases, because, in the author's words, the experimental plugin runtime may make other host versions refuse the package.
- status: draft
- basis: The author's README status note, first-hand for their practice.
  - [[sources/gridfinity-658edf9]], README.md, status note
    > SolidCraft's plugin runtime is itself experimental, so other versions may refuse the
- conditions: Gridfinity 1.7.6 requires 0.53.0; the note lists separate releases for 0.43-0.44, 0.45, 0.46.2-0.47, 0.49.1, 0.50-0.51 and 0.52 (2026-12-17).

## install-routes
A plugin zip installs from the Plugins menu, from a script with `plugin.install` (`"replace": true` to update), or by unpacking it into the per-OS plugins folder.
- status: draft
- basis: The author's README; their instructions, not tried by us.
  - [[sources/gridfinity-658edf9]], README.md, "Install"
    > `~/.local/share/solidcraft/plugins/` (Linux), `%LOCALAPPDATA%/SolidCraft/plugins` (Windows) or
- conditions: SolidCraft 0.53.0 era, 2026-12-17.
