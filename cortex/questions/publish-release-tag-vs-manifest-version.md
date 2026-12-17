---
type: question
status: open
created: 2026-12-17
asked_by: a consolidate
description: GitHub release tag v prefix plugin.json version update offered match installed version template CI
---
# Must a GitHub release's tag equal the `version` in the packaged `plugin.json` for SolidCraft to offer it as an update, and is the `v` prefix optional?

The vendor reference states the update rule as a comparison between the tag and the installed version, accepting `v1.1.0` or `1.1.0`. The template's author states that a release is offered only when its tag is the plugin's version, and the template's CI enforces `v<version>`. The two can both hold, but a skill has to say whether a mismatched tag and manifest version is refused, offered, or offered and then refused at install.

## What we have
- [[claims/package-publish#updates-from-github]] — vendor: stable, tag a version newer than the installed one, asset `<id>.zip` or `<id>-<version>.zip`, digest listed.
- [[claims/package-publish#github-release-update-flow]] — vendor book: bump `version`, tag to match.
- [[claims/package-publish#github-release-updates-need-matching-tag-and-repo]] — template author: tag must be the plugin's version, from the named repository.
- [[claims/community-patterns#template-ci-check-test-release]] — the template's CI refuses a tag other than `v` + version.

## What would answer it
The Updates section of `docs/plugins.md` read in full for a sentence on the packaged version, or the host's update code; or an experiment: publish a release whose tag differs from its manifest's version and watch what the app offers and installs.

## Searched
Nothing beyond the claims above (2026-12-17).
