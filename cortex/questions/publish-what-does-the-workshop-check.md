---
type: question
status: open
created: 2026-12-17
asked_by: a consolidate
description: SolidCraft Workshop solidcraft-workshop.json required fields schema validation permissions commands namespace min_app_version listing review
---
# What does the SolidCraft Workshop require of `solidcraft-workshop.json`, what does it check, and what do its `permissions` mean?

A skill that tells an agent how to publish a plugin needs the Workshop's own rules. The cortex has only two community listing files (Teardrop 1.1.0, Gridfinity 1.7.6), which agree on a shape but cannot say which fields are required, whether the Workshop checks the listing against the release's `plugin.json`, or what `permissions` stand for. The two disagree on the last point: Teardrop lists every namespace of its `runtime.commands`, Gridfinity 8 of 14.

## What we have
- [[claims/package-publish#workshop-json-fields]] — Teardrop's listing: fields and file roles.
- [[claims/package-publish#workshop-listing-file]] — Gridfinity's listing: same shape; 8 of 14 namespaces as permissions, none of its capabilities.
- [[claims/package-publish#workshop-permissions-are-namespaces]] — Teardrop: one `commands:<namespace>` per namespace, while it asks for no command groups.
- [[claims/package-publish#two-version-field-names]] — `min_app_version` in the listing, `min_host_version` in the manifest.
- [[claims/package-publish#manifest-version-is-the-only-version]] — the listing's version and asset name are written by hand.

## What would answer it
Vendor documentation of the Workshop (a schema for `schema: 1`, a submission guide, or the Workshop's source), or an experiment: submit a listing whose `permissions`, `version` or `min_app_version` disagree with the package, and record what is refused.

## Searched
Nothing searched yet (2026-12-17). The sources in the cortex (SolidCraft docs at 7830a1cc, the template at 8eda628, Teardrop at 314b7d0, Gridfinity at 658edf9) hold no Workshop documentation in what was drawn into claims.
