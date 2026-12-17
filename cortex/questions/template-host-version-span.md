---
type: question
status: open
created: 2026-12-17
asked_by: a consolidate
description: template min_host_version 0.50.0 WIT 0.55.0 host span older hosts refuse per-version releases gridfinity
---
# Does a plugin built from the community template (WIT from 0.55.0) run on SolidCraft 0.50.0, as its `min_host_version` says, and on 0.66.0?

The template declares `min_host_version` 0.50.0 and asks for 0.50.0 or later, but its WIT and CI's `solidcraft-cli` come from 0.55.0. Gridfinity, by contrast, keeps one release per host version because, in its author's words, other host versions may refuse the package. A skill must say whether one build can span host versions, or whether plugins should be released per host version.

## What we have
- [[claims/build-methods#template-host-version-span]] — the two versions the template targets at once.
- [[claims/build-methods#template-upgrade-to-newer-host]] — the template's upgrade procedure.
- [[claims/package-publish#one-release-per-host-version]] — Gridfinity's per-version releases.
- [[claims/package-publish#new-fields-break-older-hosts]] — newer manifest fields are refused by older hosts.
- [[claims/plugin-contract#min-host-version-refuses-older-hosts]] — raising `min_host_version` makes older hosts refuse cleanly (template README, second-hand).
- [[claims/community-patterns#community-template-endorsed-by-book]] — the book warns to check the template's versions against the target.

## What would answer it
An experiment: build the template unchanged at 8eda628 and install and run it on SolidCraft 0.50.0, 0.55.0 and v0.66.0 (`plugin check`, `plugin test`, and an install). Then the same after the template's upgrade procedure to the 7830a1cc WIT, on v0.66.0 and on 0.55.0. Depends on [[questions/build-wit-version-mismatch]].

## Searched
Nothing outside the cortex (2026-12-17).
