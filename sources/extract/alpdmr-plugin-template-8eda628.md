---
type: source
kind: code
origin: "AlpDmr (GitHub), the community SolidCraft plugin template; copyright line: The SolidCraft plugin template authors"
published: unknown
captured: 2026-12-17
location: "AlpDmr/solidcraft-plugin-template@8eda628; snapshot in examples/community/template/source/"
version: 8eda628
read: full
route: file
---
# SolidCraft plugin template (AlpDmr/solidcraft-plugin-template, 8eda628)

## Notes
**What it is and what it can establish:** A GitHub template repository for a Rust SolidCraft plugin: one command entry (`block`, which runs `solid.box`), a manifest, two test cases, build scripts for sh and PowerShell, a GitHub Actions workflow that builds, runs `solidcraft-cli plugin check` and `plugin test`, and publishes a release on a `v*` tag, and a README that explains each step. It establishes what one community author set up and pinned as a starting point, and what their README says about the CLI, installing and updates. It does not show that the template builds or passes today: we have not run it, and the snapshot holds no CI log. What it says of SolidCraft's behaviour (update rules, test semantics, zip paths) is the author's account, not the vendor's.

**Where it got its information:** First-hand for its own files and choices (what it pins, how it builds). For SolidCraft's behaviour it is second-hand: the author's reading of SolidCraft 0.50.0-0.55.0 and its docs (the README points to the upstream plugin guide and docs/plugins.md). `wit/plugin.wit` is a copy of SolidCraft 0.55.0's `crates/craft-plugin/wit/plugin.wit`, by its own README.

**Limits:** One community author, a template with one trivial entry; no packaged release; versions as of commit 8eda628 (SolidCraft 0.55.0 for WIT and CLI, `min_host_version` 0.50.0).

**Left out:** Every file was read. Stored below, each after a line `=== <path> ===` (stored as its own passage), in this order: plugin.json, src/lib.rs, Cargo.toml, rust-toolchain.toml, scripts/build.sh, .github/workflows/ci.yml, tests/default-block.json, tests/negative-length.json, README.md, and scripts/build.ps1 (added beyond the brief's list because a claim rests on its comment about zip paths). Not stored: Cargo.lock (the resolved versions it gives, wit-bindgen 0.63.0 and serde_json 1.0.154, are named in a claim's conditions from reading it; see the snapshot), wit/plugin.wit (a copy of the vendor's WIT, which belongs to the vendor's own source; read in full: it lacks the `control.usage` function and `run-usage` record that `reference/solidcraft-docs/plugin.wit` has, so the two are different 0.2.0 revisions), LICENSE-MIT, LICENSE-APACHE, .gitignore (`/target/`, `/dist/`), .gitattributes (LF line endings, `*.wasm` and `*.zip` binary). Not drawn into claims: the WIT's contract (to come from the vendor source), the `[profile.release]` size settings (generic Rust).

## Text
=== plugin.json ===

{
  "id": "my-plugin",
  "name": "My Plugin",
  "version": "0.1.0",
  "description": "Adds a block of the size you enter.",
  "min_host_version": "0.50.0",
  "updates": {"github": "your-name/my-plugin"},
  "capabilities": ["commands@0.2"],
  "runtime": {
    "module": "plugin.wasm",
    "commands": ["solid.box"],
    "entries": [{
      "name": "block",
      "effect": "edit",
      "input_schema": {"type": "object", "properties": {
        "length": {"type": "number", "title": "Length", "default": 40, "minimum": 0.1, "unit": "mm"},
        "width": {"type": "number", "title": "Width", "default": 20, "minimum": 0.1, "unit": "mm"},
        "height": {"type": "number", "title": "Height", "default": 10, "minimum": 0.1, "unit": "mm"}
      }}
    }],
    "limits": {"fuel": 1000000000, "memory_mib": 32, "deadline_ms": 5000}
  }
}

=== src/lib.rs ===

//! The plugin's code. SolidCraft calls `execute` with an entry's name, from plugin.json, and the
//! values of its form as JSON. Each entry is one arm of the `match`.

wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

use craft::plugin::commands;
use craft::plugin::types::{FieldFailure, PluginError};
use exports::craft::plugin::entry::Guest;
use serde_json::{Value, json};

struct Plugin;

impl Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let params: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        match entry.as_str() {
            "block" => {
                let length = number(&params, "length", 40.0)?;
                let width = number(&params, "width", 20.0)?;
                let height = number(&params, "height", 10.0)?;
                // Runs a SolidCraft command, as `solidcraft-cli exec solid.box` would. Every command
                // a plugin runs must be listed in plugin.json under `runtime.commands`.
                let args = json!({"length": length, "width": width, "height": height});
                commands::run("solid.box", &args.to_string())?;
                Ok(json!({"block": [length, width, height]}).to_string())
            }
            _ => Err(invalid("entry", format!("no entry `{entry}`"))),
        }
    }
}

/// A positive number from the form, or its default when the field is left out.
fn number(params: &Value, field: &str, default: f64) -> Result<f64, PluginError> {
    match params.get(field) {
        None | Some(Value::Null) => Ok(default),
        Some(value) => match value.as_f64() {
            Some(n) if n.is_finite() && n > 0.0 => Ok(n),
            _ => Err(invalid(field, "must be a number above 0")),
        },
    }
}

fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() })
}

export!(Plugin);

=== Cargo.toml ===

[package]
# The crate name sets the built file's name, `plugin.wasm`; plugin.json names it as the module.
name = "plugin"
version = "0.0.0"
edition = "2024"
publish = false

[dependencies]
serde_json = "1"
wit-bindgen = "0.63"

[lib]
crate-type = ["cdylib"]

[profile.release]
opt-level = "s"
lto = true
strip = true

=== rust-toolchain.toml ===

[toolchain]
channel = "stable"
targets = ["wasm32-unknown-unknown"]
profile = "minimal"

=== scripts/build.sh ===

#!/usr/bin/env sh
# Builds the plugin into dist/<id>/, the package folder, and dist/<id>.zip, the file you install
# and release. The zip holds the package without its tests. <id> is plugin.json's "id".
set -eu
cd "$(dirname "$0")/.."

id=$(sed -n 's/^  "id": *"\([^"]*\)".*/\1/p' plugin.json)
if [ -z "$id" ]; then
  echo 'plugin.json has no "id" line' >&2
  exit 1
fi

cargo build --release --target wasm32-unknown-unknown
rm -rf "dist/$id" "dist/$id.zip"
mkdir -p "dist/$id"
wasm-tools component new target/wasm32-unknown-unknown/release/plugin.wasm -o "dist/$id/plugin.wasm"
cp plugin.json "dist/$id/"
cp -R tests "dist/$id/"
# Files plugin.json refers to, such as icons, go in assets/ and ship in the zip.
if [ -d assets ]; then cp -R assets "dist/$id/"; fi
(cd "dist/$id" && zip -qr "../$id.zip" . -x 'tests/*')

# In GitHub Actions, later steps read the id from PLUGIN_ID.
if [ -n "${GITHUB_ENV:-}" ]; then echo "PLUGIN_ID=$id" >> "$GITHUB_ENV"; fi
echo "Built dist/$id/ and dist/$id.zip"

=== .github/workflows/ci.yml ===

# Builds, checks and tests the plugin on every push and pull request. A pushed tag such as v0.2.0
# also publishes a GitHub release with dist/<id>.zip, which SolidCraft offers as an update to
# everyone who installed the plugin (plugin.json's "updates").
name: CI

on:
  push:
    branches: [main]
    tags: ['v*']
  pull_request:

permissions:
  contents: read

env:
  # The SolidCraft release whose solidcraft-cli checks and tests the plugin.
  SOLIDCRAFT_VERSION: "0.55.0"

jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@v4

      # rustup reads rust-toolchain.toml and installs the toolchain and the WebAssembly target.
      - run: rustup toolchain install

      - uses: taiki-e/install-action@v2
        with:
          tool: wasm-tools@1.263.0

      - name: Build
        run: scripts/build.sh

      - name: Cache solidcraft-cli
        id: cli
        uses: actions/cache@v4
        with:
          path: solidcraft-cli
          key: solidcraft-cli-${{ env.SOLIDCRAFT_VERSION }}-linux-x86_64

      - name: Get solidcraft-cli
        if: steps.cli.outputs.cache-hit != 'true'
        env:
          GH_TOKEN: ${{ github.token }}
        run: |
          name="solidcraft-cli-$SOLIDCRAFT_VERSION-linux-x86_64"
          gh release download "v$SOLIDCRAFT_VERSION" --repo tangency-labs/solidcraft --pattern "$name.tar.gz"
          tar -xzf "$name.tar.gz" --strip-components=1 "$name/solidcraft-cli"
          rm "$name.tar.gz"

      - name: Check
        run: ./solidcraft-cli plugin check "dist/$PLUGIN_ID"

      # Runs every case in tests/. An entry without a case runs with its defaults; one whose
      # defaults are not enough fails the run.
      - name: Test
        run: ./solidcraft-cli plugin test "dist/$PLUGIN_ID" --require-cases

      - uses: actions/upload-artifact@v4
        with:
          name: package
          path: dist/${{ env.PLUGIN_ID }}.zip
          if-no-files-found: error

  release:
    if: startsWith(github.ref, 'refs/tags/v')
    needs: build
    runs-on: ubuntu-24.04
    permissions:
      contents: write
    steps:
      - uses: actions/checkout@v4

      - uses: actions/download-artifact@v4
        with:
          name: package
          path: dist

      # SolidCraft offers a release as an update only when its tag is the plugin's version and it
      # comes from the repository plugin.json names, so a mismatch stops here instead.
      - name: Check the tag and plugin.json agree
        run: |
          id=$(jq -r .id plugin.json)
          version=$(jq -r .version plugin.json)
          repo=$(jq -r '.updates.github // empty' plugin.json)
          if [ "$GITHUB_REF_NAME" != "v$version" ]; then
            echo "::error::The tag is $GITHUB_REF_NAME but plugin.json's version is $version: tag v$version instead."
            exit 1
          fi
          if [ "$repo" != "$GITHUB_REPOSITORY" ]; then
            echo "::error::plugin.json's updates.github is '$repo'; set it to $GITHUB_REPOSITORY so SolidCraft finds this release."
            exit 1
          fi
          if [ ! -f "dist/$id.zip" ]; then
            echo "::error::dist/$id.zip was not built."
            exit 1
          fi
          echo "PLUGIN_ID=$id" >> "$GITHUB_ENV"

      - name: Publish the release
        env:
          GH_TOKEN: ${{ github.token }}
        run: gh release create "$GITHUB_REF_NAME" "dist/$PLUGIN_ID.zip" --verify-tag --title "$GITHUB_REF_NAME" --generate-notes

=== tests/default-block.json ===

{
  "entry": "block",
  "description": "The form's defaults make one 40 x 20 x 10 mm block.",
  "params": {"length": 40, "width": 20, "height": 10},
  "expect": {
    "reply": {"result": {"block": [40, 20, 10]}},
    "model": {"body_count": 1, "total": {"volume_mm3": 8000}}
  }
}

=== tests/negative-length.json ===

{
  "entry": "block",
  "description": "A length below zero is refused with the field's message, and nothing is added.",
  "params": {"length": -5, "width": 20, "height": 10},
  "expect": {
    "error": "invalid_input",
    "message": "must be a number above 0"
  }
}

=== README.md ===

# SolidCraft plugin template

A starting point for a [SolidCraft](https://github.com/tangency-labs/solidcraft) plugin: a small
Rust plugin that builds as is, its tests, build scripts for Linux, macOS and Windows, and a GitHub
workflow that checks and tests every push and publishes your releases, so SolidCraft can offer
them as updates.

The plugin adds one command, `block`, to the Model tab: a form asks for a length,
width and height, and the plugin adds a block of that size by running SolidCraft's `solid.box`
command. Replace it with your own.

New to SolidCraft plugins? The [plugin guide](https://github.com/tangency-labs/solidcraft/blob/main/docs/book/src/dev/plugins.md)
walks through a plugin step by step, and [docs/plugins.md](https://github.com/tangency-labs/solidcraft/blob/main/docs/plugins.md)
is the full reference.

## Start your plugin

1. Choose **Use this template › Create a new repository** on GitHub, or copy this folder. A copy
   made on Windows into a new Git repository loses `scripts/build.sh`'s executable bit, and the
   workflow then fails with "Permission denied": run `git update-index --chmod=+x scripts/build.sh`
   before your first commit.
2. In `plugin.json`, change:
   - `id`: your plugin's id, up to 64 lowercase letters, digits and `-`, not starting or ending
     with `-`, such as `gear-maker`;
   - `name` and `description`: what people see in SolidCraft;
   - `updates.github`: your repository, as `owner/name`. SolidCraft looks for new releases there.
3. Build, check and test it (below), then install it in SolidCraft.

Nothing else carries the id: the build reads it from `plugin.json`.

## What you need

- Rust through [rustup](https://rustup.rs). `rust-toolchain.toml` asks rustup for the stable
  toolchain and the WebAssembly target, so the first build installs them.
- `wasm-tools`, which turns the built WebAssembly module into a component: `cargo install wasm-tools`.
- SolidCraft 0.50.0 or later. It comes with `solidcraft-cli`, which checks and tests plugins.

## Build

Linux and macOS (needs `zip`):

```sh
scripts/build.sh
```

Windows:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build.ps1
```

Either one makes:

- `dist/<id>/`: the package folder, with `plugin.json`, `plugin.wasm` and `tests/`;
- `dist/<id>.zip`: the same without `tests/`, the file you install and release.

## Check and test

```sh
solidcraft-cli plugin check dist/<id>
solidcraft-cli plugin test dist/<id> --require-cases
```

`plugin check` reports problems in the package, each with how to fix it. `plugin test` runs every
case in `tests/` against a real SolidCraft design. An entry with no case runs once with its form's
defaults, when they are enough; `--require-cases` fails an entry that has neither, so a new entry
cannot go untested. A run with the defaults only shows the entry does not fail, so add cases for
what it should do. The workflow runs both on every push.

## Install it

In SolidCraft, open **Preferences › Plugins**, choose **Install plugin…** and pick `dist/<id>.zip`.
The confirmation shows what the plugin asks for, and **Install** approves it. Its command appears
in the Model tab at once.

## Make it yours

| File | What it is |
|---|---|
| `plugin.json` | The manifest: id, name, version, the commands the plugin may run, and its entries with their forms. |
| `src/lib.rs` | The code. SolidCraft calls `execute` with an entry's name and its form's values; each entry is one arm of the `match`. |
| `tests/*.json` | One file per test case: an entry, its parameters, and the reply, error or model it should give. |
| `wit/plugin.wit` | The interface between SolidCraft and plugins, copied from SolidCraft 0.55.0. Don't edit it. |
| `scripts/` | The build scripts. |
| `.github/workflows/ci.yml` | Build, check and test on every push; publish a release for a version tag. |

To add an entry:
1. Add it to `runtime.entries` in `plugin.json`.
2. List every SolidCraft command it runs in `runtime.commands`.
3. Add its arm in `src/lib.rs`.
4. Give it a test case in `tests/`.

Every entry gets a button in the Model tab's **Plugins** group. To give it a button in another
tab too, such as Surface, add `"slots": [{"kind": "ribbon", "name": "Surface"}]` to the entry.

The guide covers panels, importers, settings and the other kinds of entries. If your plugin needs
files such as icons, put them in `assets/`: the build ships that folder in the zip.

## Release a new version

1. Raise `version` in `plugin.json`, such as `0.2.0`, and commit.
2. Tag that commit with the same version and push the tag:

   ```sh
   git tag v0.2.0
   git push origin v0.2.0
   ```

The workflow builds, checks and tests the plugin, makes sure the tag matches `version` and that
`updates.github` names this repository, and publishes a release with `<id>.zip`. Anyone who
installed the plugin then sees **Update to 0.2.0** on its card in **Preferences › Plugins**.
SolidCraft offers stable releases only, and checks the download against the sha256 digest GitHub
lists for it.

## Newer SolidCraft versions

`wit/plugin.wit` and the `solidcraft-cli` the workflow uses come from SolidCraft 0.55.0. To use
what a later release adds to plugins:
1. Copy `crates/craft-plugin/wit/plugin.wit` from that release's source into `wit/`.
2. Raise `min_host_version` in `plugin.json`, so older SolidCraft versions refuse the plugin
   instead of failing on it.
3. Raise `SOLIDCRAFT_VERSION` in `.github/workflows/ci.yml`.

## License

This template is licensed under either of [Apache License 2.0](LICENSE-APACHE) or
[MIT](LICENSE-MIT), at your option, like SolidCraft. `wit/plugin.wit` comes from SolidCraft under
the same terms. A plugin you make from it is yours: replace these files with your own license.

=== scripts/build.ps1 ===

# Builds the plugin into dist\<id>\, the package folder, and dist\<id>.zip, the file you install
# and release. The zip holds the package without its tests. <id> is plugin.json's "id".
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')

$id = (Get-Content plugin.json -Raw | ConvertFrom-Json).id
if (-not $id) { throw 'plugin.json has no "id"' }

cargo build --release --target wasm32-unknown-unknown
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$package = Join-Path dist $id
Remove-Item -Recurse -Force $package, "$package.zip" -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $package | Out-Null
wasm-tools component new target/wasm32-unknown-unknown/release/plugin.wasm -o (Join-Path $package plugin.wasm)
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Copy-Item plugin.json $package
Copy-Item -Recurse tests $package
# Files plugin.json refers to, such as icons, go in assets\ and ship in the zip.
if (Test-Path assets) { Copy-Item -Recurse assets $package }

# The zip's paths use `/`, which SolidCraft requires. Compress-Archive in Windows PowerShell 5.1
# writes `\` for files in folders, such as assets\icon.svg, so the zip is written here instead.
Add-Type -AssemblyName System.IO.Compression, System.IO.Compression.FileSystem
$root = (Resolve-Path $package).Path
$zip = [System.IO.Compression.ZipFile]::Open((Join-Path (Resolve-Path dist).Path "$id.zip"), 'Create')
try {
    Get-ChildItem $root -Recurse -File | ForEach-Object {
        $name = $_.FullName.Substring($root.Length + 1).Replace('\', '/')
        if (-not $name.StartsWith('tests/')) {
            [void][System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, $_.FullName, $name, 'Optimal')
        }
    }
} finally {
    $zip.Dispose()
}

Write-Output "Built $package\ and $package.zip"
