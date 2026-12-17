---
type: concept
status: stub
updated: 2026-12-17
aliases: [Workshop, solidcraft-workshop.json, Workshop listing, publishing a plugin]
---
# Publishing on the SolidCraft Workshop

## In short
Two community plugins, Teardrop 1.1.0 and Gridfinity 1.7.6, publish to the Workshop with a `solidcraft-workshop.json` at the root of their repository. The two files have the same shape, which is the best evidence the cortex has of what a listing looks like as of 2026-12-17; it shows what two authors wrote, not which fields the Workshop requires or accepts. The cortex holds **no vendor document on the Workshop**: which fields it requires, what it checks, and what its `permissions` mean are unknown ([[questions/publish-what-does-the-workshop-check]]). Everything here is what two authors wrote, read by us; neither listing was seen being accepted or refused.

## What the Workshop serves
The other side of a listing is what the Workshop gives out. On 2026-12-17 it had a JSON API that listed its 78 plugins in pages and gave each version's package download URL and SHA-256; all 78 packages we downloaded matched their hash ([[claims/package-publish#workshop-api-gives-packages-and-hashes]], our own run). So an agent can fetch and check a Workshop plugin without the app. The cortex has no vendor document on this API either, so it may change.

## The listing file
Both files carry ([[claims/package-publish#workshop-json-fields]], [[claims/package-publish#workshop-listing-file]]):

| Field | Teardrop 1.1.0 | Gridfinity 1.7.6 |
|---|---|---|
| `schema` | 1 | 1 |
| `id`, `kind` | id, `"plugin"` | id, `"plugin"` |
| `version` | 1.1.0 | 1.7.6 |
| `licence` | yes | yes |
| `min_app_version` | 0.53.0 | yes |
| `summary` | yes | yes |
| `description` | a path: `README.md` | a path: `WORKSHOP.md` |
| `category`, `tags` | yes | yes |
| `permissions` | `commands:<namespace>` | `commands:<namespace>` |
| `files` | release asset with `"role": "package"`; repo paths with `"role": "image"` | the same |

Teardrop lists `name` as well; Gridfinity's claim does not mention it. The package is named by its **release asset** (`teardrop-holes-1.1.0.zip`, `gridfinity-1.7.6.zip`), so a Workshop listing points at a GitHub release that has to exist (reasoning); the release itself is made as in [[pages/publish-github-releases-and-updates]]. `description` is a Markdown file in the repository, and Gridfinity keeps a separate `WORKSHOP.md` for it while Teardrop reuses its README.

## Where it does not match the manifest
- **Version floor.** `plugin.json` says `min_host_version`, the Workshop file `min_app_version`, same value ([[claims/package-publish#two-version-field-names]]). See [[pages/publish-host-version-gates]].
- **Version and asset name.** Gridfinity writes the Workshop file's version and asset name by hand; they match the manifest but are not taken from it ([[claims/package-publish#manifest-version-is-the-only-version]]). A release script that bumps `plugin.json` alone leaves the listing behind (reasoning).
- **Permissions.** The Workshop's `permissions` are not the manifest's names. Teardrop lists one `commands:<namespace>` for each namespace of its `runtime.commands` (`inspect`, `model`, `sketch`, `solid`), while its README says the plugin asks for no folders, no network and no command groups ([[claims/package-publish#workshop-permissions-are-namespaces]]). So `commands:` here does not mean the manifest's `command_groups`, the user-granted groups that install approval covers ([[claims/package-publish#grants-need-explicit-approve]]). Gridfinity lists 8 of the 14 namespaces its manifest's `runtime.commands` uses, and none of its `capabilities` ([[claims/package-publish#workshop-listing-file]]). Either Gridfinity's list is stale, or the field means something narrower than "every namespace called"; nothing in the cortex says which.

What a skill can say today (reasoning): write the listing in the shape both plugins use; derive `permissions` as one `commands:<namespace>` per namespace in `runtime.commands`, as Teardrop does completely; keep `version`, the asset name and `min_app_version` equal to the manifest's `version`, the release asset and `min_host_version`; and say that the Workshop's own rules are not documented here.

## Open
- [[questions/publish-what-does-the-workshop-check]] — required fields, checks, and the meaning of `permissions`.

## Related
- [[pages/install-approval-and-grants]] — what a user actually approves, which the Workshop's `permissions` do not mirror.
- [[pages/package-layout-and-zip]] — the asset the listing points at.
- [[pages/permissions-and-grants]] — what the manifest's permissions are, which the Workshop's `permissions` list does not mirror.
