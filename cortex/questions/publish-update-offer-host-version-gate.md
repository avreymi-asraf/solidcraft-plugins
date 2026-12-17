---
type: question
status: open
created: 2026-12-17
asked_by: a consolidate (page check of the publish area)
description: update offer min_host_version older host GitHub release offered refused updates.github version gate
---
# Is an installed plugin offered an update whose `min_host_version` the running host does not meet?

The vendor reference lists what makes a GitHub release offered as an update (a stable release, a version tag newer than the installed `version`, an asset named `<id>.zip` or `<id>-<version>.zip` with a SHA-256 digest). It does not say, in what the cortex holds, whether the host also compares the new release's `min_host_version` with its own version before offering it. A page said a host-version gate decides which hosts are offered a release; no claim carries that. A skill needs to know whether raising `min_host_version` in a new release strands users of older hosts with an offer they cannot install, or quietly stops offering it to them.

## What we have
- [[claims/package-publish#updates-from-github]] — the offer conditions; no host-version condition among them.
- [[claims/package-publish#new-fields-break-older-hosts]], [[claims/plugin-contract#min-host-version-refuses-older-hosts]] — an older host refuses a manifest whose floor it does not meet, at load or install; nothing about update offers.
- [[claims/package-publish#one-release-per-host-version]] — Gridfinity points users of older hosts to older releases by hand, which suggests (reasoning) that the author does not rely on the host to filter offers.

## What would answer it
The "Updates" section of a later plugins reference, or the host's update code; or an experiment: install a plugin on an older host, publish a release that raises `min_host_version` above it, and see whether it is offered and what installing it does.

## Searched
Only the claims already in the cortex (2026-12-17). The vendor reference's "Updates" section was read through its claim, not reread for this question.
