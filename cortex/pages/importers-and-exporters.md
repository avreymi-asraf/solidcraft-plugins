---
type: concept
status: developing
updated: 2026-12-17
aliases: [importer, exporter, formats@0.2, file formats, loss report, importer-plugin, exporter-plugin]
---
# Importers and exporters

## In short
File-format plugins are a different kind from command plugins, with different worlds and different freedoms. An importer never sees the open design: it reads one file and writes a new SolidCraft design, which opens unsaved with a report of what was lost ([[claims/plugin-contract#importer-world-has-no-commands]], [[claims/plugin-contract#importer-output-opens-as-new-unsaved-design]]). An exporter never sees a file: it reads the open design through read-only commands and returns bytes, which SolidCraft writes ([[claims/plugin-contract#exporter-returns-bytes-only]]). A format that goes both ways is two plugins ([[claims/plugin-contract#one-kind-per-plugin]]). All of this is the vendor's account at 7830a1cc (v0.66.0), mostly agreed by the book, the plugin reference and the WIT; no community importer or exporter is in the cortex yet, and we have built none.

## Importers
- **Declaration.** `formats@0.2` (plus `evaluate@0.2` to check the result; [[claims/plugin-contract#manifest-capabilities-by-kind]]); entries with `"kind": "importer"` and the `extensions` they open, lowercase without the dot, options in `input_schema`, and an empty `runtime.commands` ([[claims/plugin-contract#importer-entry-kind-and-extensions]]).
- **Input.** The file comes through `source.read("", offset, len)` in chunks of at most 1 MiB ([[claims/plugin-contract#importer-reads-source-in-1mib-chunks]]). Other files beside it, such as an assembly's parts, need `input_folder` approved for that package ([[claims/plugin-contract#importer-sibling-files-need-input-folder]]).
- **Output.** The design goes out through `design.write`, in chunks, as a SolidCraft design file: a `.sc` or the same design as plain JSON, whose `format` string (`"solidcraft/57"` in the book) should be copied from a design the target SolidCraft saves ([[claims/plugin-contract#importer-reads-source-in-1mib-chunks]], [[claims/plugin-contract#importer-writes-saved-design-format]]). No schema of that JSON is given; the book's route is to save a design built by a CLI script and copy it ([[claims/build-methods#design-json-from-cli-script]]). The book notes that the format number changes with SolidCraft versions ([[claims/plugin-contract#importer-writes-saved-design-format]]). Our reasoning is that this may tie an importer to the host whose format it copied; whether a host refuses or converts another format number is not stated.
- **Return value.** Not the design but a loss report, `{"summary", "items"}`, each item with a `severity` of `info`, `degraded` or `dropped` and a stable `code`; the user sees one line per title, worst first ([[claims/plugin-contract#importer-loss-report-shape]]).
- **Refusing a file.** `unsupported` for a valid file the importer does not handle (no solids, a newer version of the format), `invalid-input` only for a broken one ([[claims/plugin-contract#unsupported-vs-invalid-input]]).
- **Checking itself.** With `evaluate@0.2` an importer can open its own staged result in the app before returning ([[claims/check-test-debug#importer-self-check-evaluate]], [[claims/check-test-debug#evaluate-failure-is-json-not-error]]).
- **Limits.** A user-started import has no fuel, time or host-call limit and 4 GiB of memory; `runtime.limits` governs only its dialog hook ([[claims/plugin-contract#user-import-ignores-limits]]). The component may be 64 MiB ([[claims/plugin-contract#limits-sizes-command-vs-importer]]).
- **Dialog.** A file-aware importer's dialog hook gets `{values, file}` and returns per-field titles, defaults and choices, a reply shape different from a command's hook ([[claims/plugin-contract#dialog-provider-two-reply-shapes]]).

## Exporters
- **World.** `exporter-plugin`: imports `commands`, `log`, `control`, `clock`; exports `formats-provider.export-file(slot, options)`, which returns the whole file, at most 256 MiB ([[claims/plugin-contract#exporter-returns-bytes-only]]).
- **What it may reach.** Only commands that read the design and reach no file; a manifest that lists another is refused when read. No folders, command groups or `input_folder`. SolidCraft writes the bytes where the user chose, and only if the whole call succeeds ([[claims/plugin-contract#exporter-returns-bytes-only]]).
- **Plugin data.** A slot may declare `"needs_plugin_data": true`, but at 7830a1cc exporters do not yet receive it: the export runs without it and the reply carries a warning ([[claims/plugin-contract#exporter-gets-no-plugin-data]]). So at 7830a1cc the slot flag does not bring a plugin's stored data to its exporter; whether an exporter could read that data another way, through a read-only command, is not stated.
- **Several files.** With `"output": "files"` the bytes are a zip the host unpacks ([[claims/plugin-contract#exporter-returns-bytes-only]]).

## Why the asymmetry
The two worlds are built so that neither kind can touch what it does not need: the importer has no `commands` import and so cannot change the open design, the exporter has no `files` import and so cannot write anywhere the user did not choose. Read this way, the asymmetry is the permission model expressed in WIT imports, not a list of missing features; that is our reading of the worlds, not a statement of the docs. Slots are declared in the manifest, so the install review shows the formats a plugin claims before any of its code runs ([[claims/package-publish#install-review-before-code-runs]]).

## Related
- [[pages/plugin-kinds-and-worlds]]: the kinds side by side.
- [[pages/budgets-and-limits]]: why importers escape the usual budgets.
- [[pages/test-case-format]] — an importer's cases give a `file` instead of a `design` and expect `file.import`'s reply.
