---
type: concept
status: developing
updated: 2026-12-17
aliases: [plugin.json, manifest, runtime block, entries, slots]
---
# The manifest, `plugin.json`

## In short
`plugin.json` is the plugin's whole declaration to the host: who it is, which host interfaces it uses, which commands it may call, what it asks of the user, and the entries a person or an agent can run. The host reads it strictly and before any code runs ([[claims/plugin-contract#manifest-strict-fields]], [[claims/plugin-contract#capabilities-checked-before-code]]), so most mistakes in it are refusals at inspection, not failures at run time. The statements below are the vendor docs at 7830a1cc (v0.66.0), where several documents agree, plus three community manifests; none was run by us.

## Identity
- `id`: 1 to 64 lowercase letters, digits and hyphens, no leading or trailing hyphen, and equal to the package folder's name; `plugin.check` accepts another folder name but says so ([[claims/plugin-contract#manifest-id-equals-folder]]).
- `name`, `version`, `description`: at most 80, 32 and 240 characters; the whole file at most 16 KiB; unknown fields and control characters are refused ([[claims/plugin-contract#manifest-strict-fields]]). Arbitrary metadata belongs in `extensions` ([[claims/package-publish#extensions-for-free-metadata]]).
- `min_host_version`: raising it makes older hosts refuse the plugin instead of failing on it ([[claims/plugin-contract#min-host-version-refuses-older-hosts]]); a manifest that uses fields an older host does not know is refused there, which is why the two go together ([[claims/package-publish#new-fields-break-older-hosts]]).

## Capabilities
`capabilities` lists every host API the plugin uses, as `name@major.minor`, and an unknown or incompatible one is refused when the manifest is read ([[claims/plugin-contract#capabilities-select-interfaces]], [[claims/plugin-contract#capabilities-checked-before-code]]). Which version to write is the subject of [[pages/capabilities-and-wit-versions]].

## The `runtime` block
A package that runs code has a `runtime` block; one without it is metadata only ([[claims/plugin-contract#runtime-block-fields]]):
- `module`: one lowercase `.wasm` file at the package root ([[claims/plugin-contract#runtime-block-fields]]); it must be a component, not a core module ([[claims/plugin-contract#component-not-core-module]]).
- `entries`: 1 to 32, each with `name`, `effect` (`read` or `edit`), `input_schema` and optional `slots` ([[claims/plugin-contract#runtime-block-fields]]). An importer's entries instead carry `"kind": "importer"` and `extensions` ([[claims/plugin-contract#importer-entry-kind-and-extensions]]). The `input_schema` is the entry's dialog: one field per property, drawn by the host ([[claims/plugin-contract#input-schema-is-the-dialog]], [[claims/plugin-contract#plugin-ships-no-ui-code]]); its annotations are the subject of the dialogs area ([[claims/dialogs-and-inputs]]). Teardrop relies on `x-solidcraft-field-order`, `x-solidcraft-selection`, `x-solidcraft-visible-when`, `unit` and `oneOf` choices ([[claims/plugin-contract#input-schema-extensions-used]]).
- `commands`: the exact allow-list of command ids, at most 128 ([[claims/plugin-contract#commands-listed-exactly]]). Teardrop lists exactly the 13 its code calls, read commands included ([[claims/plugin-contract#runtime-commands-lists-every-call]]).
- `permissions`: command groups, named folders, `clock`, `input_folder` ([[pages/permissions-and-grants]]).
- `limits`: optional; when present it must give `fuel`, `memory_mib` and `deadline_ms` ([[claims/plugin-contract#default-invocation-budget]]); see [[pages/budgets-and-limits]].
- Kind-specific blocks: `ui` for panels ([[claims/plugin-contract#panel-is-command-plugin-with-ui]]), `data_format` for design storage ([[claims/plugin-contract#design-storage-setup]]), `screen` for screens ([[claims/plugin-contract#screen-tick-rate-and-escape]]), and `"job": true` on a long entry ([[claims/plugin-contract#long-command-as-job]]).

A minimal working example is the community template's manifest: `commands@0.2`, a module, its commands, entries with `effect` and `input_schema`, and limits of fuel, memory and deadline ([[claims/plugin-contract#command-plugin-manifest-shape]]).

## Where entries appear
Every installed entry appears in the Model tab's Plugins group and Plugins menu whatever its slots. A slot adds a place only under the File or Help menu or an existing Design ribbon tab; other names draw nothing ([[claims/plugin-contract#slots-where-entries-appear]], [[claims/dialogs-and-inputs#menu-slots-limited]]). So Teardrop's `{"kind": "ribbon", "name": "Model"}` slot ([[claims/plugin-contract#ribbon-slot-model]]) adds nothing beyond the Plugins group by the runtime reference's rule at 7830a1cc; on 0.53, the version Teardrop targets, the claims say nothing either way. Each entry is also a tool for agents (see [[pages/commands-effects-and-transactions]]).

## Where it stops holding
Limits on counts (32 entries, 128 commands, 16 KiB) are from 7830a1cc. The manifest is bound to the consent hash byte for byte: even whitespace changes need a fresh inspect ([[claims/plugin-contract#consent-hash-covers-exact-bytes]]).

## Related
- [[pages/plugin-kinds-and-worlds]]: which capabilities make which kind.
- [[pages/permissions-and-grants]], [[pages/budgets-and-limits]]: the `permissions` and `limits` fields in detail.
- [[pages/package-layout-and-zip]] — where `plugin.json` sits in the folder and the zip.
- [[pages/publish-host-version-gates]] — every manifest field newer than a host is a version floor; the strict parsing on this page is the reason.
- [[pages/entry-placement-and-agent-use]] — slots and agent use in more detail; this page's "Where entries appear" overlaps it.
- [[pages/check-package-before-running]] — `plugin check` is where a manifest mistake shows up first.
