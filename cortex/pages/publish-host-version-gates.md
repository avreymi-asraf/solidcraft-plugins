---
type: concept
status: developing
updated: 2026-12-17
aliases: [min_host_version, min_app_version, host version, older SolidCraft versions, unknown field refusal, extensions]
---
# Host-version gates: which SolidCraft versions a release runs on

## In short
An older SolidCraft refuses a manifest that sets an entry or top-level field it does not know, so every newer such field a plugin uses is a version floor; unknown keys inside the top-level `extensions` object are the exception, ignored by hosts that have it. `min_host_version` turns that silent incompatibility into a stated one, but it is itself understood only from 0.45.0. Free metadata belongs in `extensions`. Of the community authors, Gridfinity publishes one release line per host range; the template does the opposite, one release declared for 0.50.0 and built against 0.55.0. The rule rests on the vendor reference at 7830a1cc (v0.66.0), stated for several fields; the community practice on two authors' own files.

## The unknown-field rule
A manifest that sets an entry or top-level field an older release does not know is refused there, and the docs tell the author to set `min_host_version` to match; releases before 0.45.0 do not understand `min_host_version` either ([[claims/package-publish#new-fields-break-older-hosts]]). The doc rarely says which release introduced a field. One it does date is `updates`: hosts before 0.49 refuse it ([[claims/package-publish#updates-from-github]]). So a plugin that only adds an update channel already excludes hosts before 0.49 (reasoning from those two claims).

The way out for data the host need not understand is the top-level `extensions` object: its unknown keys are accepted and ignored, it grants nothing, and any other unknown top-level field is still an error ([[claims/package-publish#extensions-for-free-metadata]]). It exists from 0.45.0, so it is itself a floor.

The template's author describes the effect of raising `min_host_version` as making older versions refuse the plugin instead of failing on it ([[claims/plugin-contract#min-host-version-refuses-older-hosts]]); that is second-hand on host behaviour, and agrees with the vendor rule.

## What authors do
- **Gridfinity** raises `min_host_version` to the newest SolidCraft it relies on (0.53.0 for 1.7.6) and points users of older hosts to older releases, one per host range from 0.43 on, because the experimental runtime may make other versions refuse the package ([[claims/package-publish#one-release-per-host-version]]).
- **The template** declares `min_host_version` 0.50.0 while its WIT and CI's `solidcraft-cli` come from 0.55.0 ([[claims/build-methods#template-host-version-span]]). Whether a 0.50.0 host runs a component built against the 0.55.0 WIT is not shown anywhere in the cortex. Its upgrade procedure raises the WIT, `min_host_version` and the CI's SolidCraft version together ([[claims/build-methods#template-upgrade-to-newer-host]]).
- **Teardrop** sets `min_host_version` 0.53.0 ([[claims/package-publish#two-version-field-names]]).

Weighing these (reasoning): Gridfinity's practice is the safer of the two on the floor side, because its declared floor is the newest SolidCraft it relies on, so no host older than what it relies on is admitted; which version it was built and tested against is not in the cortex, and nothing says how newer hosts fare. The template's span saves users an upgrade but rests on an untested assumption about WIT compatibility, and while a capability or the WIT is 0.x a minor version may break the one before ([[claims/plugin-contract#zero-x-minors-may-break]]; see [[questions/which-commands-capability-to-declare]]).

## `min_host_version` and `min_app_version`
The same floor goes by two names. In `plugin.json` it is `min_host_version`; in the Workshop's `solidcraft-workshop.json` Teardrop writes it as `min_app_version`, with the same value 0.53.0 ([[claims/package-publish#two-version-field-names]]), and Gridfinity's Workshop file uses `min_app_version` as well ([[claims/package-publish#workshop-listing-file]]). Neither file is generated from the other in what the cortex holds, so an author keeps them equal by hand; writing `min_app_version` into `plugin.json` would be an unknown top-level field and be refused (reasoning from [[claims/package-publish#new-fields-break-older-hosts]] and [[claims/package-publish#extensions-for-free-metadata]]). See [[pages/publish-solidcraft-workshop]].

## Where it stops holding
The rule is from the docs at 7830a1cc (v0.66.0). Gridfinity's release list and the template's span are as of 2026-12-17. No experiment of ours has loaded a plugin on an older host.

## Open
- [[questions/which-commands-capability-to-declare]] — which WIT version to target, which bears on the floor.

## Related
- [[pages/publish-github-releases-and-updates]] — `updates` is one of the fields with a floor.
- [[pages/publish-solidcraft-workshop]] — the Workshop's own name for the floor.
- [[pages/capabilities-and-wit-versions]] — the capability and WIT versions, the other numbers that decide which hosts run a plugin.
- [[pages/build-wit-copy-and-versions]] — copying a newer WIT goes with raising `min_host_version`.
- [[pages/plugin-manifest]] — the strict parsing that makes every new field a floor.
- [[pages/method-community-template]] — a template that spans 0.50.0 to 0.55.0, the opposite practice to one release per host range.
