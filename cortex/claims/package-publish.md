---
type: claims
---
# Package, install and publish

How a plugin is packaged, installed, updated and published to the Workshop.

## release-zip-top-level
Teardrop's release package is a zip with `plugin.json` and the component `.wasm` at its top level (no folder), named `<id>-<version>.zip`; test cases are not in it.
- status: draft
- basis: The author's README, first-hand; the released package in our snapshot (`package/`, unpacked) holds exactly those two files.
  - [[sources/teardrop-holes-314b7d0]], `README.md`, end of "Build and test"
    > The package for a release is a zip of `teardrop-holes/plugin.json` and `teardrop-holes/teardrop-holes.wasm` at its top level, named `teardrop-holes-<version>.zip`.
- conditions: Teardrop 1.1.0, SolidCraft 0.53. Captured 2026-12-17.

## install-from-github-url
Teardrop's manifest names its GitHub repo under `updates`, and its README tells users to install by pasting `owner/repo` into File › Plugins… › Install from URL…, after which SolidCraft offers new releases on the plugin's card.
- status: draft
- basis: The plugin's manifest and README, first-hand for the declaration; the install and update behaviour is the author's statement.
  - [[sources/teardrop-holes-314b7d0]], `package/plugin.json`, `updates`; `README.md`, "Install"
    > "updates": {"github": "MarkusReichart/solidcraft-teardrop-holes"}, [...] SolidCraft offers new releases on the plugin's card.
- conditions: SolidCraft 0.53 or later. Captured 2026-12-17.

## workshop-json-fields
Teardrop publishes to the Workshop with a `solidcraft-workshop.json` at its repo root (`"schema": 1`) holding `id`, `name`, `kind: "plugin"`, `version`, `licence`, `min_app_version`, `summary`, `description` (a path, `README.md`), `category`, `tags`, `permissions` and `files`, where the package is a release asset with `"role": "package"` and images are repo paths with `"role": "image"`.
- status: draft
- basis: One community plugin's Workshop file, first-hand for what it holds; which fields the Workshop requires is not shown.
  - [[sources/teardrop-holes-314b7d0]], `source/solidcraft-workshop.json`
    > {"asset": "teardrop-holes-1.1.0.zip", "role": "package"},
- conditions: Teardrop 1.1.0. Captured 2026-12-17.

## workshop-permissions-are-namespaces
Teardrop's Workshop file lists as `permissions` one `commands:<namespace>` per namespace of its manifest's `runtime.commands` (`inspect`, `model`, `sketch`, `solid`), while its README says it asks for no folders, no network and no command groups.
- status: draft
- basis: One community plugin's Workshop file compared by us with its manifest and README; first-hand. How the Workshop derives or checks this list is not shown.
  - [[sources/teardrop-holes-314b7d0]], `source/solidcraft-workshop.json`, `permissions`; `README.md`, "Install"
    > "commands:inspect", "commands:model", "commands:sketch", "commands:solid" [...] The plugin asks for no folders, no network and no command groups.
- conditions: Teardrop 1.1.0. Captured 2026-12-17.

## two-version-field-names
Teardrop names its minimum SolidCraft version `min_host_version` in `plugin.json` and `min_app_version` in `solidcraft-workshop.json`, both `"0.53.0"`.
- status: draft
- basis: The plugin's two files, first-hand.
  - [[sources/teardrop-holes-314b7d0]], `package/plugin.json`; `source/solidcraft-workshop.json`
    > "min_host_version": "0.53.0", [...] "min_app_version": "0.53.0",
- conditions: Teardrop 1.1.0. Captured 2026-12-17.
