---
type: claims
---
# Package, install and publish

How a built plugin becomes a package, is installed, and is published and updated.

## package-folder-and-zip
The template's build makes two things: the package folder `dist/<id>/` with `plugin.json`, `plugin.wasm`, `tests/` (and `assets/` when present), which `plugin check` and `plugin test` read, and `dist/<id>.zip`, the same without `tests/`, which is what is installed and released.
- status: draft
- basis: The template's build script and README, first-hand for what it builds; that the installed zip must lack `tests/` is not said, only that the template leaves them out.
  - [[sources/alpdmr-plugin-template-8eda628]], scripts/build.sh, header comment and zip line
    > The zip holds the package without its tests.
    > [...] (cd "dist/$id" && zip -qr "../$id.zip" . -x 'tests/*')
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Build"
    > `dist/<id>.zip`: the same without `tests/`, the file you install and release.
- conditions: Template at 8eda628.

## assets-folder-ships-in-zip
Files that `plugin.json` refers to, such as icons, go in an `assets/` folder, which the template's build copies into the package and the zip.
- status: draft
- basis: The template's build script and README, first-hand for the template's convention; whether the host requires the folder name `assets/` is not said.
  - [[sources/alpdmr-plugin-template-8eda628]], scripts/build.sh
    > # Files plugin.json refers to, such as icons, go in assets/ and ship in the zip.
- conditions: Template at 8eda628.

## zip-paths-need-forward-slash
SolidCraft requires the paths inside a plugin zip to use `/`; Windows PowerShell 5.1's `Compress-Archive` writes `\` for files in folders, so the template's `build.ps1` writes the zip with .NET's ZipFile instead.
- status: draft
- basis: The template author's comment, second-hand on the host's requirement; first-hand for the workaround.
  - [[sources/alpdmr-plugin-template-8eda628]], scripts/build.ps1, comment before the zip
    > The zip's paths use `/`, which SolidCraft requires. Compress-Archive in Windows PowerShell 5.1
    > # writes `\` for files in folders, such as assets\icon.svg, so the zip is written here instead.
- conditions: Template at 8eda628; Windows PowerShell 5.1.

## install-from-preferences
A plugin zip is installed in SolidCraft from Preferences › Plugins › Install plugin…; the confirmation shows what the plugin asks for, Install approves it, and its command appears in the Model tab at once.
- status: draft
- basis: The template author's README, second-hand on the app's behaviour.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Install it"
    > In SolidCraft, open **Preferences › Plugins**, choose **Install plugin…** and pick `dist/<id>.zip`.
    > The confirmation shows what the plugin asks for, and **Install** approves it.
- conditions: As the README states it at 8eda628 (SolidCraft 0.50.0-0.55.0).

## github-release-updates-need-matching-tag-and-repo
SolidCraft offers a GitHub release as an update to a plugin only when the release's tag is the plugin's `version` (as `v<version>`) and it comes from the repository named in `plugin.json`'s `updates.github`.
- status: draft
- basis: The template author's CI comment and README, second-hand on the app's behaviour; the `v` prefix is the template's convention, which its CI enforces, and may not be the host's rule.
  - [[sources/alpdmr-plugin-template-8eda628]], .github/workflows/ci.yml, comment in the release job
    > SolidCraft offers a release as an update only when its tag is the plugin's version and it
    > # comes from the repository plugin.json names
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Start your plugin", step 2
    > `updates.github`: your repository, as `owner/name`. SolidCraft looks for new releases there.
- conditions: As the template states it at 8eda628 (SolidCraft 0.50.0-0.55.0).

## updates-stable-only-sha256-checked
SolidCraft offers only stable GitHub releases as plugin updates, and checks the downloaded zip against the sha256 digest GitHub lists for it.
- status: draft
- basis: The template author's README, second-hand on the app's behaviour; not observed.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Release a new version"
    > SolidCraft offers stable releases only, and checks the download against the sha256 digest GitHub
    > lists for it.
- conditions: As the README states it at 8eda628.
