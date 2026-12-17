---
type: question
status: open
created: 2026-12-17
asked_by: an add
description: plugin.install zip layout plugin.json root top-level folder nested MCP headless 0.67 refused re-zip Gridfinity Teardrop
---
# Does `plugin.install` accept a zip whose `plugin.json` sits inside one top-level folder?

The vendor reference at v0.66.0 says a zip may hold `plugin.json` and its component at the top or inside one top-level folder. Our survey of the Workshop (solidcraft-cli 0.67.0, headless MCP) states that `plugin.install` needed `plugin.json` at the zip's root, but its script re-zipped every package before installing, so no refusal was recorded. Community plugins ship both layouts: Gridfinity with a top folder named by its id, Teardrop with the files at the top. A skill has to tell an author which layout to release.

## What we have
- [[claims/package-publish#zip-layout-and-limits]] — the vendor reference: at the top or inside one top-level folder (v0.66.0 docs).
- [[claims/package-publish#mcp-install-zip-root-reported]] — the survey's account for `plugin.install` over MCP on 0.67.0; stated, not shown.
- [[claims/package-publish#zip-with-top-folder-named-by-id]] — Gridfinity's release zip has a top folder.
- [[claims/package-publish#release-zip-top-level]] — Teardrop's has the files at the top.

## What would answer it
One run: `plugin.install` with `"dry_run": true` on Gridfinity's released zip as published, over MCP and from the CLI, on 0.66.0 and 0.67.0, keeping the reply. Or the installer's source at those versions.

## Searched
Only the stored extracts (2026-12-17).
