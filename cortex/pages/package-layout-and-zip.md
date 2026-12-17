---
type: concept
status: developing
updated: 2026-12-17
aliases: [plugin package, plugin zip, release archive, package folder, dist folder]
---
# The plugin package: folder and zip

## In short
A plugin exists in two shapes. The **package folder** holds `plugin.json`, the component and the `tests/` folder, and is what `plugin check` and `plugin test` read. The **zip** is the same folder without `tests/`, and is what a person installs and what a release carries. The vendor docs at 7830a1cc (v0.66.0) set the zip's layout and limits; the template, Teardrop and Gridfinity all follow them, in two different layouts. Everything here rests on vendor documents and on what community authors shipped; none of it has been run by us.

## What the host accepts
The book describes a plugin as a folder, shipped as a `.zip`, that holds a manifest `plugin.json` and one WebAssembly component ([[claims/plugin-contract#plugin-package-is-manifest-plus-one-component]]). The reference is stricter about the zip ([[claims/package-publish#zip-layout-and-limits]]):

- one plugin per zip, with `plugin.json` and the component **either at the top level or inside one top-level folder**;
- at most 256 entries, 16 MiB per file (64 MiB for an importer's component), 64 MiB in all, and 128 KiB for the manifest;
- absolute paths, `..`, symlinks and device entries are refused.

The template's author adds a requirement the reference does not state in our claims: the paths inside the zip must use `/`. Windows PowerShell 5.1's `Compress-Archive` writes `\` for files in subfolders, so the template's `build.ps1` writes the zip through .NET's ZipFile instead ([[claims/package-publish#zip-paths-need-forward-slash]]). This rests on the author's comment alone, but it costs nothing to follow, and a plugin with icons in a subfolder is exactly the case it bites.

In the experimental test distribution the vendor's test guide describes, `plugin.inspect` and `plugin.run` take the package **folder** path (e.g. `plugins/example-box`), not a zip ([[claims/package-publish#package-is-folder-with-plugin-json]]).

## Tests stay out of the zip
Every source leaves `tests/` out of the release zip: the book's zip command and CI advice ([[claims/package-publish#zip-holds-manifest-and-component-not-tests]]), the template's build ([[claims/package-publish#package-folder-and-zip]]), Teardrop ([[claims/package-publish#release-zip-top-level]]) and Gridfinity ([[claims/package-publish#zip-with-top-folder-named-by-id]]). None of them says the host refuses a zip that holds tests; it is a convention. Its consequence is in the check-and-test area: `plugin test` given a zip runs only the cases inside it, so tests run on the folder ([[claims/check-test-debug#test-the-folder-not-the-zip]], [[claims/check-test-debug#test-the-folder-not-the-zip]]).

## Two layouts in use
| | Layout inside the zip | Component name | Zip name | Extra files |
|---|---|---|---|---|
| Book (v0.66.0) | top level | `<id>.wasm` (`plate-maker.wasm`) | `<id>.zip` | none in the example |
| Template (8eda628) | top level (zipped from inside `dist/<id>/`) | `plugin.wasm` | `dist/<id>.zip` | `assets/` |
| Teardrop 1.1.0 | top level | `<id>.wasm` | `<id>-<version>.zip` | none |
| Gridfinity 1.7.6 | one folder named by the id (`gridfinity/`) | `plugin.wasm` | `<id>-<version>.zip` | icon SVGs under `i/` |

Sources: [[claims/package-publish#zip-holds-manifest-and-component-not-tests]], [[claims/package-publish#package-folder-and-zip]], [[claims/package-publish#release-zip-top-level]], [[claims/package-publish#zip-with-top-folder-named-by-id]].

Both layouts are inside what the reference allows. The component's file name varies freely between `<id>.wasm` and `plugin.wasm`, which suggests (reasoning, not a claim) that the host finds the component through the manifest rather than by a fixed name. The book also keeps the package folder apart from the source crate ([[claims/build-methods#package-folder-apart-from-source]]).

Extra files: the template puts the files `plugin.json` refers to, such as icons, in `assets/` and ships them ([[claims/package-publish#assets-folder-ships-in-zip]]); Gridfinity uses `i/`. So the folder name looks like the author's choice; no claim says whether the host requires one. What the cortex holds on such files is the icon rule: an entry or option icon must be an SVG inside the package that passes SolidCraft's icon subset ([[claims/dialogs-and-inputs#icon-svg-subset]]).

## The zip's name and the version
The zip name matters for updates: an update asset must be named `<id>.zip` or `<id>-<version>.zip` ([[claims/package-publish#updates-from-github]]); see [[pages/publish-github-releases-and-updates]]. Gridfinity takes the version for the name from `plugin.json` alone; its `Cargo.toml` version (1.7.1) is used nowhere in packaging, while its Workshop file repeats the version by hand ([[claims/package-publish#manifest-version-is-the-only-version]]). In Gridfinity's build, then, the manifest's `version` is the one that counts, and any other copy has to be kept in step by the author. The host's update check compares a release tag with the installed `version` ([[claims/package-publish#updates-from-github]]); which other version fields the host reads, if any, no claim says.

## Open
- [[questions/publish-install-zip-top-folder]] — our Workshop survey says `plugin.install` over MCP (0.67.0) needed `plugin.json` at the zip's root, against the reference's "or inside one top-level folder"; not shown by a refused install ([[claims/package-publish#mcp-install-zip-root-reported]]).

## Where it stops holding
The limits and layout rules are from the docs at 7830a1cc (v0.66.0). The community plugins were built for SolidCraft 0.53 and the template for 0.50-0.55. Whether older hosts accepted both layouts is not recorded.

## Related
- [[pages/install-approval-and-grants]] — what happens to the zip once it is installed.
- [[pages/publish-github-releases-and-updates]] — the zip as a release asset.
- [[pages/publish-solidcraft-workshop]] — the zip as the Workshop's `package` file.
- [[pages/test-plugin-test]] — what reads the folder with its `tests/`.
- [[pages/plugin-manifest]] — the `plugin.json` at the package root.
