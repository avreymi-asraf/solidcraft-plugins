---
type: claims
---
# Plugin kinds and contract

What a SolidCraft plugin is, its kinds, and what the host's contract allows and refuses: manifest, WIT worlds, permissions, limits, errors.

## plugin-package-is-manifest-plus-one-component
A SolidCraft plugin package is a folder, shipped as a `.zip`, that holds a manifest `plugin.json` and one WebAssembly component.
- status: draft
- basis: The vendor's own tutorial, first-hand. One document; nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "What a plugin is"
    > A plugin is a folder (shipped as a `.zip`) holding a manifest, `plugin.json`, and one WebAssembly component.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## book-names-three-plugin-kinds
The book chapter "Writing a plugin" names three plugin kinds: a command plugin that runs SolidCraft's own commands on the open design, an importer that turns a foreign file into a new design, and an exporter that writes the open design as a foreign file.
- status: draft
- basis: The vendor's own tutorial, first-hand. It does not say the list is complete; other upstream docs may name more kinds (shaders, themes), and the chapter mentions neither.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "What a plugin is"
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. A docked panel is presented as an addition to a command plugin, not as a fourth kind (see panel claims).

## command-run-is-one-undo-step
One run of a command plugin is one undo step on the open design.
- status: draft
- basis: The vendor's own tutorial, stated twice (overview and Limits). First-hand; nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "What a plugin is"
    > One run is one undo step, and a failure changes nothing.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Limits", last paragraph before the `host_calls` example
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## failed-run-keeps-nothing-even-if-caught
When a command plugin's run fails (a command error, a refusal, an exhausted budget or a trap), nothing the run did is kept, even if the guest code caught the error and carried on.
- status: draft
- basis: The vendor's own tutorial, first-hand, in four places that agree. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 4: write the component", paragraph after the code
    > An error from a command (or `?` on it) ends the run, and SolidCraft undoes everything the run did.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Limits"
    > The whole command plugin run remains one undo step; any refusal discards it, even when guest code catches the error.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "When something goes wrong", row `trap`
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## importer-output-opens-as-new-unsaved-design
An importer's result opens as a new, unsaved design, together with a loss report of what could not be carried over.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "What a plugin is"
    > The design opens as a new, unsaved design, with a report of what could not be carried over.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## exporter-reads-via-readonly-commands-returns-bytes
An exporter reads the open design only through read-only commands its manifest lists and returns the file's bytes from `export-file(slot, options)`; SolidCraft, not the plugin, writes them where the user chose.
- status: draft
- basis: The vendor's own tutorial, first-hand, but only a few sentences: the chapter gives no exporter example and defers to the Exporters section of `docs/plugins.md`.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "What a plugin is", bullet "An exporter"
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 3: the interface", bullet `exporter-plugin`
    > `exporter-plugin` imports `commands` (only the read-only commands its manifest lists)
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## no-network-access-ever
A SolidCraft plugin never gets network access: `net` in `runtime.permissions` is refused, and a component that imports a socket or HTTP interface is refused too.
- status: draft
- basis: The vendor's own tutorial, first-hand, stated in three sections, including the error `plugin check` prints. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "What a plugin is"
    > A plugin has no network access, ever.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Permissions", bullet `net`
    > `net` is refused. SolidCraft gives plugins no network access, and a component that imports a socket or HTTP interface is refused too.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 6: check it", the example error
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## plugin-ships-no-ui-code
A plugin ships no UI code: SolidCraft draws an entry's dialog from the `input_schema` in the manifest, and a panel from data the plugin sends.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "What a plugin is", last paragraph
    > It ships no UI code: SolidCraft draws its dialog from the input schema in the manifest.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "A plugin with a panel", first paragraph
    > The plugin sends data, never pixels or UI code.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## manifest-id-format
A plugin's `id` is 1 to 64 lowercase letters, digits and dashes, and the package folder carries the same name.
- status: draft
- basis: The vendor's own tutorial, first-hand (manifest field table). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 1: the manifest", table row `id`
    > 1 to 64 lowercase letters, digits and dashes. The package folder has this name.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## manifest-text-length-limits
In `plugin.json`, `name`, `version` and `description` may be at most 80, 32 and 240 characters long.
- status: draft
- basis: The vendor's own tutorial, first-hand (manifest field table). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 1: the manifest", table row `name`, `version`, `description`
    > What the user sees: at most 80, 32 and 240 characters.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## manifest-capabilities-by-kind
The manifest's `capabilities` name the host interfaces used: `commands@0.2` for a command plugin, `formats@0.2` for an importer or exporter, and also `evaluate@0.2` for an importer that checks its result; plugins built for the 0.1 capabilities still run.
- status: draft
- basis: The vendor's own tutorial, first-hand (manifest field table). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 1: the manifest", table row `capabilities`
    > `commands@0.2` for a command plugin, `formats@0.2` for an importer or exporter, plus `evaluate@0.2` for an importer that checks its result. Plugins built for 0.1 still run.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. The panel example adds `ui@0.1`, `storage@0.1` and `forms@0.1`.

## runtime-commands-is-an-allowlist
Every SolidCraft command a plugin calls must be listed by exact id in `runtime.commands`; a call to any other command is refused at run time with `permission_denied: command ... is not granted`.
- status: draft
- basis: The vendor's own tutorial, first-hand: the field table and the troubleshooting table agree. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 1: the manifest", table row `runtime.commands`
    > Every SolidCraft command the plugin calls, by exact id. Anything else is refused.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "When something goes wrong", row `permission_denied`
    > A run fails with `permission_denied: command ... is not granted`
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## entry-fields-name-effect-schema-slots
Each `runtime.entries` item of a command plugin has a `name`, an `effect` (`edit`, or `read` for an entry that only reads), an `input_schema` that is a JSON schema of an object, and optional `slots`.
- status: draft
- basis: The vendor's own tutorial, first-hand (manifest field table). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 1: the manifest", table row `runtime.entries`
    > Each entry has a `name`, an `effect` (`edit`, or `read` for one that only reads), an `input_schema` (a JSON schema of an object) and optional `slots`.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. Importer entries differ (see `importer-entry-kind-and-extensions`).

## input-schema-is-the-dialog
An entry's `input_schema` is its dialog: SolidCraft draws one field per property using its `title`, `default`, limits and `unit`, and passes the values to the plugin as a JSON string.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us. Richer fields (viewport-picked geometry, dropdowns, a picture per option) are only pointed to, in `docs/plugins.md`.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 1: the manifest", paragraph after the table
    > The input schema is the entry's dialog: SolidCraft draws a field per property, with the `title`, `default`, limits and `unit`, and passes the values to the plugin as JSON.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## slots-place-entries-plugins-menu-always
An entry's `slots` can place it in a ribbon tab or in the File or Help menu, and every entry appears in the Plugins menu regardless of its slots.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 1: the manifest", last paragraph
    > `slots` place the entry in a ribbon tab or the File or Help menu; every entry is in the Plugins menu anyway.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. Example slot: `{"kind": "ribbon", "name": "Model"}`.

## wit-package-and-location
The plugin contract is the WIT package `craft:plugin@0.2.0`, kept in SolidCraft's source at `crates/craft-plugin/wit/plugin.wit`, which a plugin crate copies into its own `wit` folder.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 3: the interface"
    > Its package is `craft:plugin@0.2.0`
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. The version changes with SolidCraft releases.

## command-plugin-world
The `command-plugin` world imports `commands`, `log`, `control` (progress and cancel), `files` (granted folders) and `clock`, and exports `entry`, whose `execute(entry, params)` receives the entry's name and its parameters as JSON.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 3: the interface", bullet `command-plugin`
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), `craft:plugin@0.2.0`, captured 2026-12-17.

## importer-plugin-world
The `importer-plugin` world imports `source` (the file being opened), `design` (where the new design is written), `evaluate`, `log`, `control` and `clock`, and exports `importer`; it does not import `commands`.
- status: draft
- basis: The vendor's own tutorial, first-hand; that an importer calls no commands is also stated in the importer section. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 3: the interface", bullet `importer-plugin`
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "An importer", paragraph after the manifest
    > It calls no commands
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), `craft:plugin@0.2.0`, captured 2026-12-17.

## book-world-list-incomplete
The chapter says the WIT has three worlds (`command-plugin`, `importer-plugin`, `exporter-plugin`), yet its own panel example builds against a fourth, `panel-plugin`, so the chapter's list of worlds is not complete.
- status: draft
- basis: Drawn by us from two places of the same first-hand document that do not agree.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 3: the interface"
    > it has three worlds
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "A plugin with a panel", paragraph before the Job List code
    > The component implements the `panel-plugin` world
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## plugin-error-unsupported-vs-invalid-input
A plugin reports failure with the `plugin-error` variant (`permission-denied`, `command-failed`, `limit-exceeded`, `invalid-input`, `unsupported` and others), and should return `unsupported` for a valid file or option it does not handle and `invalid-input` only for broken input.
- status: draft
- basis: The vendor's own tutorial, first-hand; the importer section repeats the distinction with the message the user sees. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 3: the interface", last paragraph
    > Return `unsupported` for a valid file or option your plugin does not handle ("the model has no solids"); `invalid-input` is for input that is broken.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "An importer", paragraph after the test case
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. The user sees the error after the plugin's name, e.g. "Box Importer does not support part.box: ...".

## commands-run-mirrors-cli-exec
`commands::run` takes a command id and its parameters as a JSON string and returns the command's reply as JSON, the same command, parameters and reply as `solidcraft-cli exec <id> '{...}'`.
- status: draft
- basis: The vendor's own tutorial, first-hand (code comment and the paragraph after it). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 4: write the component"
    > The same command, parameters and reply as `solidcraft-cli exec solid.box`.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## command-groups-gate-commands-beyond-design
Commands that reach past the open design are grouped as `file` (save, export, import, libraries), `doc` (open, create or switch designs), `app` (settings, the window) and `plugin` (other plugins), and a plugin that lists such a command needs its group in `runtime.permissions.command_groups` and the user's grant.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Permissions", bullet `command_groups`
    > A listed command of a group needs the group here, and the user's grant.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## grant-path-needs-read-and-write
A `file` or `doc` command may name a file in a granted folder as `grant:<name>/<path>`, and for any command except a known input reader such as `file.insert_step` that folder must be granted with both `read` and `write`.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us; which commands count as "known input readers" is not listed here.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Permissions", bullet `command_groups`
    > any command but a known input reader (such as `file.insert_step`) needs that folder with both `read` and `write`.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## files-permission-named-folders
`runtime.permissions.files` declares named folders that the plugin reads or writes through the `files` interface by name and relative path; the user picks each folder at install, and the interface never tells the plugin where the folder is.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Permissions", bullet `files`
    > The user picks each folder at install; the `files` interface never shows the plugin where it is, but a `file` or `doc` command's reply or error can name the full path.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. A `file` or `doc` command's reply or error can still reveal the full path.

## file-writes-appear-only-on-success
Files a plugin writes through the `files` interface appear only when the run succeeds.
- status: draft
- basis: The vendor's own tutorial, first-hand, one sentence. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Permissions", bullet `files`
    > Writes appear only when the run succeeds.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## clock-without-permission-returns-zero
Without `"clock": true` in its permissions, a plugin's `clock` interface still links but tells the time as 0.
- status: draft
- basis: The vendor's own tutorial, first-hand, one sentence. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Permissions", bullet `clock`
    > the `clock` interface tells the time; without it, it says 0.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## input-folder-permission-importers-only
The `input_folder` permission, for importers only, lets the plugin read the other files in the folder of the file being opened, such as an assembly's parts.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Permissions", bullet `input_folder`
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## limits-fuel-and-memory
A run's `fuel` may go up to the user's ceiling (100,000,000,000 by default), and `memory_mib` may be 1 to 4096, with a request above the user's ceiling (128 MiB by default) needing the user's approval at install; both hold for command plugins and importers alike.
- status: draft
- basis: The vendor's own tutorial, first-hand (limits table). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Limits", table rows `fuel` and `memory_mib`
    > 1 to 4096; above the user's ceiling (128 by default) the user approves it at install
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), default host policy, captured 2026-12-17.

## limits-deadline-command-vs-importer
`deadline_ms` defaults to 5,000 and may go up to `max_deadline_ms` (30,000 by default) for a command plugin, while an importer may ask for up to the greater of `max_deadline_ms` and 600,000.
- status: draft
- basis: The vendor's own tutorial, first-hand (limits table, repeated in the importer section). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Limits", table row `deadline_ms`
    > default 5,000; up to `max_deadline_ms` (30,000 by default)
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "An importer", last paragraph
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), default host policy, captured 2026-12-17.

## deadline-counts-guest-compute-only
The deadline counts only guest compute time, including instantiation, and pauses while native host work such as a SolidCraft command runs.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Limits", paragraph after the table
    > The deadline counts guest compute, including instantiation, and pauses during native host work.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. Native commands keep their own limits and cancellation.

## host-calls-default-cap-256
A command plugin may make at most 256 command host calls per run by default, and the default host ceiling is also 256, so a plugin that runs more commands must request more in `runtime.limits.host_calls` and the user must raise the host's **Max plugin host calls** ceiling.
- status: draft
- basis: The vendor's own tutorial, first-hand (limits table and its worked example). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Limits", table row `host_calls`
    > default 256; up to `max_host_calls` (256 by default)
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Limits", paragraph on 300 commands
    > A plugin that runs 300 commands must request at least `"host_calls": 300` in `runtime.limits`.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), default host policy, captured 2026-12-17. Importers do not use `host_calls`; their host calls have a separate fixed limit.

## limits-sizes-command-vs-importer
The component may be at most 16 MiB for a command plugin and 64 MiB for an importer, `plugin.json` at most 16 KiB, and a command's parameters and replies at most 1 MiB of JSON each.
- status: draft
- basis: The vendor's own tutorial, first-hand (limits table). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Limits", table rows "Component size", `plugin.json`, "Parameters and replies"
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. Importer I/O: 1 MiB per read or write, 1 GiB read in total, a 256 MiB design. `stack_kib`: 64 to 1024 (command), 64 to 65,536 (importer).

## raising-ceiling-does-not-change-request
Raising a host ceiling does not raise a package's own request, and changing a budget in the manifest needs a fresh inspected content hash and the user's approval again.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Limits", paragraph on host ceilings
    > Changing either manifest budget requires a fresh inspected content hash and approval. Raising a host ceiling does not increase the package's request or run it automatically.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## importer-entry-kind-and-extensions
An importer's entry has `"kind": "importer"` and the `extensions` it opens, lowercase without the dot; its `input_schema`, if any, holds its options, and its `runtime.commands` is empty.
- status: draft
- basis: The vendor's own tutorial, first-hand (Box Importer manifest and the paragraph after it). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "An importer", paragraph after the manifest
    > An importer's entries have `"kind": "importer"` and the extensions they open, lowercase without the dot.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## importer-reads-source-in-1mib-chunks
An importer reads the opened file through `source::read` at path `""` in chunks of at most 1 MiB, and writes the new design as JSON bytes through `design::write`, also in chunks.
- status: draft
- basis: The vendor's own tutorial, first-hand, prose and example code. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "An importer", paragraph before the code and the code
    > It reads the file through `source`, in chunks of at most 1 MiB, and writes a SolidCraft design through `design`.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## importer-writes-saved-design-format
What an importer writes is a SolidCraft design file as SolidCraft saves it (`.sc`, or the same design as plain JSON), whose `format` string (`"solidcraft/57"` in the example) should be copied from a design the target SolidCraft saves.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us. The chapter gives no schema for the design JSON; it says to produce one with `solidcraft-cli run ... --save design.json` and copy it.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "An importer", paragraph before the code
    > Copy its `format` from a design your SolidCraft saves.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), design format `solidcraft/57`, captured 2026-12-17. The format number changes with SolidCraft versions.

## importer-loss-report-shape
An importer returns a loss report, `{"summary": ..., "items": [...]}`, whose items each have `severity` (`info`, `degraded` or `dropped`), `title` (the kind of loss in the user's words), `subject`, `message` and a stable `code`; SolidCraft shows one line per title, worst first.
- status: draft
- basis: The vendor's own tutorial, first-hand (code and the paragraph after it). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "An importer", paragraph after the code
    > `{"severity": "info|degraded|dropped", "title": "...", "subject": "...", "message": "...", "code": "..."}`
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. A design with an empty name is named after the file.

## panel-is-command-plugin-with-ui
A docked panel is part of a command plugin: it adds `ui@0.1` to `capabilities` and a `runtime.ui` block declaring panels (`id`, `title`, dock `zones`, `layout`), and the component implements the `panel-plugin` world, exporting `ui-provider` beside `entry`.
- status: draft
- basis: The vendor's own tutorial, first-hand (Job List example). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "A plugin with a panel", list "What is new beside a command plugin" and the paragraph before the code
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), `ui_version` 1, captured 2026-12-17.

## panel-describe-must-match-manifest
A panel plugin's `ui-provider.describe` must return the same panels as `runtime.ui` in `plugin.json`, and every run checks that the two agree.
- status: draft
- basis: The vendor's own tutorial, first-hand, one parenthesis. Nothing run by us; what happens on disagreement is not said.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "A plugin with a panel", paragraph before the code
    > whose `describe` returns the same panels as `runtime.ui` (every run checks that the two agree)
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## panel-layout-flat-node-list
A panel's `layout` is a flat list of widget `nodes` with children named by index and a `root` index, and every `entry` a widget names must be one of `runtime.entries`.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "A plugin with a panel", first bullet of "What is new"
    > A layout is a flat list of widgets (`nodes`) with children named by index
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), `ui_version` 1, captured 2026-12-17.

## panel-data-not-persisted
Data a plugin puts in a panel with `ui::set-data` is not kept: it is cleared when the design closes, so a panel needs a way, such as a Refresh entry, to show it again from the design.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "A plugin with a panel", paragraph after the code
    > Panel data is not kept: it is cleared when the design closes
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. Cells are typed values at paths like `/jobs/0/name`, lengths in mm.

## panel-button-runs-entry-without-dialog
A panel button press runs its entry at once with the press as `params` (`panel`, `event`, `path`, `row`, `value`) and never opens the entry's dialog, so an entry that needs user input must be started from the Plugins menu or a ribbon slot instead.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "A plugin with a panel", paragraph on button presses
    > A button does not open the entry's dialog
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. With a table row selected, `row` carries that row's id; otherwise it is null.

## plugin-storage-in-design
With the `storage@0.1` capability and a `data_format`, a plugin keeps its own data in the design through the `storage.set` and `storage.get` commands, so each change is one undo step and is saved with the design.
- status: draft
- basis: The vendor's own tutorial, first-hand (Job List example). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "A plugin with a panel", bullet `"storage@0.1"`
    > so each change is one undo step and a saved design keeps them
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. `storage.get` and `storage.set` must be in `runtime.commands`.

## forms-open-another-entry-form
With the `forms@0.1` capability, an entry can call `forms::open(<entry>, <values>)` to open another of the plugin's entries' forms filled with values; the form opens only after the current run finishes, and an `"additionalProperties": true` schema lets hidden values such as an id come back on apply.
- status: draft
- basis: The vendor's own tutorial, first-hand (Job List `edit` and `update`). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "A plugin with a panel", bullets `"forms@0.1"` and `update`'s schema, and the paragraph on `on_edit`
    > the host opens `update`'s form once the run has finished
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## panel-limits
A plugin may declare at most eight panels, with at most 512 widgets per layout.
- status: draft
- basis: The vendor's own tutorial, first-hand, in a pointer to `docs/plugins.md`. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "A plugin with a panel", last paragraph
    > eight panels per plugin, 512 widgets per layout
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## panel-actions-reachable-over-mcp
Because a panel click runs one of the plugin's entries as an ordinary command, an agent over MCP can do everything a person does in the panel.
- status: draft
- basis: The vendor's own tutorial, first-hand, stated as a design intent. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "A plugin with a panel", first paragraph
    > A click in the panel runs one of the plugin's entries as an ordinary command, so an agent can do over MCP everything a person does in the panel.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.
