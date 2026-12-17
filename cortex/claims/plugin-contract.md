---
type: claims
---
# Plugin kinds and contract

What a SolidCraft plugin is, its kinds, and what the host's contract allows and refuses: manifest, WIT worlds, permissions, limits, errors.

## plugin-package-is-manifest-plus-one-component
A SolidCraft plugin package is a folder, shipped as a `.zip`, that holds a manifest `plugin.json` and one WebAssembly component.
- status: checked
- basis: The vendor's own tutorial, first-hand. One document; nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "What a plugin is"
    > A plugin is a folder (shipped as a `.zip`) holding a manifest, `plugin.json`, and one WebAssembly component.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## book-names-three-plugin-kinds
The book chapter "Writing a plugin" names three plugin kinds: a command plugin that runs SolidCraft's own commands on the open design, an importer that turns a foreign file into a new design, and an exporter that writes the open design as a foreign file.
- status: checked
- basis: The vendor's own tutorial, first-hand. It does not say the list is complete; other upstream docs may name more kinds (shaders, themes), and the chapter mentions neither.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "What a plugin is"
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. A docked panel is presented as an addition to a command plugin, not as a fourth kind (see panel claims).

## command-run-is-one-undo-step
One run of a command plugin is one undo step on the open design.
- status: checked
- basis: The vendor's own tutorial, stated twice (overview and Limits). First-hand; nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "What a plugin is"
    > One run is one undo step, and a failure changes nothing.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Limits", last paragraph before the `host_calls` example
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## failed-run-keeps-nothing-even-if-caught
When a command plugin's run fails (a command error, a refusal, an exhausted budget or a trap), nothing the run did is kept, even if the guest code caught the error and carried on.
- status: checked
- basis: The vendor's own tutorial, first-hand, in four places that agree. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 4: write the component", paragraph after the code
    > An error from a command (or `?` on it) ends the run, and SolidCraft undoes everything the run did.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Limits"
    > The whole command plugin run remains one undo step; any refusal discards it, even when guest code catches the error.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "When something goes wrong", row `trap`
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## importer-output-opens-as-new-unsaved-design
An importer's result opens as a new, unsaved design, together with a loss report of what could not be carried over.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "What a plugin is"
    > The design opens as a new, unsaved design, with a report of what could not be carried over.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## exporter-reads-via-readonly-commands-returns-bytes
An exporter reads the open design only through read-only commands its manifest lists and returns the file's bytes from `export-file(slot, options)`; SolidCraft, not the plugin, writes them where the user chose.
- status: checked
- basis: The vendor's own tutorial, first-hand, but only a few sentences: the chapter gives no exporter example and defers to the Exporters section of `docs/plugins.md`.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "What a plugin is", bullet "An exporter"
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 3: the interface", bullet `exporter-plugin`
    > `exporter-plugin` imports `commands` (only the read-only commands its manifest lists)
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## no-network-access-ever
A SolidCraft plugin never gets network access: `net` in `runtime.permissions` is refused, and a component that imports a socket or HTTP interface is refused too.
- status: checked
- basis: The vendor's own tutorial, first-hand, stated in three sections, including the error `plugin check` prints. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "What a plugin is"
    > A plugin has no network access, ever.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Permissions", bullet `net`
    > `net` is refused. SolidCraft gives plugins no network access, and a component that imports a socket or HTTP interface is refused too.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 6: check it", the example error
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## plugin-ships-no-ui-code
A plugin ships no UI code: SolidCraft draws an entry's dialog from the `input_schema` in the manifest, and a panel from data the plugin sends.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "What a plugin is", last paragraph
    > It ships no UI code: SolidCraft draws its dialog from the input schema in the manifest.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "A plugin with a panel", first paragraph
    > The plugin sends data, never pixels or UI code.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## manifest-id-format
A plugin's `id` is 1 to 64 lowercase letters, digits and dashes, and the package folder carries the same name.
- status: checked
- basis: The vendor's own tutorial, first-hand (manifest field table). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 1: the manifest", table row `id`
    > 1 to 64 lowercase letters, digits and dashes. The package folder has this name.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## manifest-text-length-limits
In `plugin.json`, `name`, `version` and `description` may be at most 80, 32 and 240 characters long.
- status: checked
- basis: The vendor's own tutorial, first-hand (manifest field table). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 1: the manifest", table row `name`, `version`, `description`
    > What the user sees: at most 80, 32 and 240 characters.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## manifest-capabilities-by-kind
The manifest's `capabilities` name the host interfaces used: `commands@0.2` for a command plugin, `formats@0.2` for an importer or exporter, and also `evaluate@0.2` for an importer that checks its result; plugins built for the 0.1 capabilities still run.
- status: checked
- basis: The vendor's own tutorial, first-hand (manifest field table). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 1: the manifest", table row `capabilities`
    > `commands@0.2` for a command plugin, `formats@0.2` for an importer or exporter, plus `evaluate@0.2` for an importer that checks its result. Plugins built for 0.1 still run.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. The panel example adds `ui@0.1`, `storage@0.1` and `forms@0.1`.

## runtime-commands-is-an-allowlist
Every SolidCraft command a plugin calls must be listed by exact id in `runtime.commands`; a call to any other command is refused at run time with `permission_denied: command ... is not granted`.
- status: checked
- basis: The vendor's own tutorial, first-hand: the field table and the troubleshooting table agree. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 1: the manifest", table row `runtime.commands`
    > Every SolidCraft command the plugin calls, by exact id. Anything else is refused.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "When something goes wrong", row `permission_denied`
    > A run fails with `permission_denied: command ... is not granted`
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## entry-fields-name-effect-schema-slots
Each `runtime.entries` item of a command plugin has a `name`, an `effect` (`edit`, or `read` for an entry that only reads), an `input_schema` that is a JSON schema of an object, and optional `slots`.
- status: checked
- basis: The vendor's own tutorial, first-hand (manifest field table). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 1: the manifest", table row `runtime.entries`
    > Each entry has a `name`, an `effect` (`edit`, or `read` for one that only reads), an `input_schema` (a JSON schema of an object) and optional `slots`.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. Importer entries differ (see `importer-entry-kind-and-extensions`).

## input-schema-is-the-dialog
An entry's `input_schema` is its dialog: SolidCraft draws one field per property using its `title`, `default`, limits and `unit`, and passes the values to the plugin as a JSON string.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us. Richer fields (viewport-picked geometry, dropdowns, a picture per option) are only pointed to, in `docs/plugins.md`.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 1: the manifest", paragraph after the table
    > The input schema is the entry's dialog: SolidCraft draws a field per property, with the `title`, `default`, limits and `unit`, and passes the values to the plugin as JSON.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## slots-place-entries-plugins-menu-always
An entry's `slots` can place it in a ribbon tab or in the File or Help menu, and every entry appears in the Plugins menu regardless of its slots.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 1: the manifest", last paragraph
    > `slots` place the entry in a ribbon tab or the File or Help menu; every entry is in the Plugins menu anyway.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. Example slot: `{"kind": "ribbon", "name": "Model"}`.

## wit-package-and-location
The plugin contract is the WIT package `craft:plugin@0.2.0`, kept in SolidCraft's source at `crates/craft-plugin/wit/plugin.wit`, which a plugin crate copies into its own `wit` folder.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 3: the interface"
    > Its package is `craft:plugin@0.2.0`
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. The version changes with SolidCraft releases.

## command-plugin-world
The `command-plugin` world imports `commands`, `log`, `control` (progress and cancel), `files` (granted folders) and `clock`, and exports `entry`, whose `execute(entry, params)` receives the entry's name and its parameters as JSON.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 3: the interface", bullet `command-plugin`
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), `craft:plugin@0.2.0`, captured 2026-12-17.

## importer-plugin-world
The `importer-plugin` world imports `source` (the file being opened), `design` (where the new design is written), `evaluate`, `log`, `control` and `clock`, and exports `importer`; it does not import `commands`.
- status: checked
- basis: The vendor's own tutorial, first-hand; that an importer calls no commands is also stated in the importer section. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 3: the interface", bullet `importer-plugin`
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "An importer", paragraph after the manifest
    > It calls no commands
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), `craft:plugin@0.2.0`, captured 2026-12-17.

## book-world-list-incomplete
The chapter says the WIT has three worlds (`command-plugin`, `importer-plugin`, `exporter-plugin`), yet its own panel example builds against a fourth, `panel-plugin`, so the chapter's list of worlds is not complete.
- status: checked
- basis: Drawn by us from two places of the same first-hand document that do not agree.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 3: the interface"
    > it has three worlds
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "A plugin with a panel", paragraph before the Job List code
    > The component implements the `panel-plugin` world
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## plugin-error-unsupported-vs-invalid-input
A plugin reports failure with the `plugin-error` variant (`permission-denied`, `command-failed`, `limit-exceeded`, `invalid-input`, `unsupported` and others), and should return `unsupported` for a valid file or option it does not handle and `invalid-input` only for broken input.
- status: checked
- basis: The vendor's own tutorial, first-hand; the importer section repeats the distinction with the message the user sees. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 3: the interface", last paragraph
    > Return `unsupported` for a valid file or option your plugin does not handle ("the model has no solids"); `invalid-input` is for input that is broken.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "An importer", paragraph after the test case
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. The user sees the error after the plugin's name, e.g. "Box Importer does not support part.box: ...".

## commands-run-mirrors-cli-exec
`commands::run` takes a command id and its parameters as a JSON string and returns the command's reply as JSON, the same command, parameters and reply as `solidcraft-cli exec <id> '{...}'`.
- status: checked
- basis: The vendor's own tutorial, first-hand (code comment and the paragraph after it). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 4: write the component"
    > The same command, parameters and reply as `solidcraft-cli exec solid.box`.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## command-groups-gate-commands-beyond-design
Commands that reach past the open design are grouped as `file` (save, export, import, libraries), `doc` (open, create or switch designs), `app` (settings, the window) and `plugin` (other plugins), and a plugin that lists such a command needs its group in `runtime.permissions.command_groups` and the user's grant.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Permissions", bullet `command_groups`
    > A listed command of a group needs the group here, and the user's grant.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## grant-path-needs-read-and-write
A `file` or `doc` command may name a file in a granted folder as `grant:<name>/<path>`, and for any command except a known input reader such as `file.insert_step` that folder must be granted with both `read` and `write`.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us; which commands count as "known input readers" is not listed here.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Permissions", bullet `command_groups`
    > any command but a known input reader (such as `file.insert_step`) needs that folder with both `read` and `write`.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## files-permission-named-folders
`runtime.permissions.files` declares named folders that the plugin reads or writes through the `files` interface by name and relative path; the user picks each folder at install, and the interface never tells the plugin where the folder is.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Permissions", bullet `files`
    > The user picks each folder at install; the `files` interface never shows the plugin where it is, but a `file` or `doc` command's reply or error can name the full path.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. A `file` or `doc` command's reply or error can still reveal the full path.

## file-writes-appear-only-on-success
Files a plugin writes through the `files` interface appear only when the run succeeds.
- status: checked
- basis: The vendor's own tutorial, first-hand, one sentence. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Permissions", bullet `files`
    > Writes appear only when the run succeeds.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## clock-without-permission-returns-zero
Without `"clock": true` in its permissions, a plugin's `clock` interface still links but tells the time as 0.
- status: checked
- basis: The vendor's own tutorial, first-hand, one sentence. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Permissions", bullet `clock`
    > the `clock` interface tells the time; without it, it says 0.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## input-folder-permission-importers-only
The `input_folder` permission, for importers only, lets the plugin read the other files in the folder of the file being opened, such as an assembly's parts.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Permissions", bullet `input_folder`
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## limits-fuel-and-memory
A run's `fuel` may go up to the user's ceiling (100,000,000,000 by default), and `memory_mib` may be 1 to 4096, with a request above the user's ceiling (128 MiB by default) needing the user's approval at install; both hold for command plugins and importers alike.
- status: checked
- basis: The vendor's own tutorial, first-hand (limits table). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Limits", table rows `fuel` and `memory_mib`
    > 1 to 4096; above the user's ceiling (128 by default) the user approves it at install
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), default host policy, captured 2026-12-17.

## limits-deadline-command-vs-importer
`deadline_ms` defaults to 5,000 and may go up to `max_deadline_ms` (30,000 by default) for a command plugin, while an importer may ask for up to the greater of `max_deadline_ms` and 600,000.
- status: checked
- basis: The vendor's own tutorial, first-hand (limits table, repeated in the importer section). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Limits", table row `deadline_ms`
    > default 5,000; up to `max_deadline_ms` (30,000 by default)
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "An importer", last paragraph
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), default host policy, captured 2026-12-17.

## deadline-counts-guest-compute-only
The deadline counts only guest compute time, including instantiation, and pauses while native host work such as a SolidCraft command runs.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Limits", paragraph after the table
    > The deadline counts guest compute, including instantiation, and pauses during native host work.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. Native commands keep their own limits and cancellation.

## host-calls-default-cap-256
A command plugin may make at most 256 command host calls per run by default, and the default host ceiling is also 256, so a plugin that runs more commands must request more in `runtime.limits.host_calls` and the user must raise the host's **Max plugin host calls** ceiling.
- status: checked
- basis: The vendor's own tutorial, first-hand (limits table and its worked example). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Limits", table row `host_calls`
    > default 256; up to `max_host_calls` (256 by default)
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Limits", paragraph on 300 commands
    > A plugin that runs 300 commands must request at least `"host_calls": 300` in `runtime.limits`.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), default host policy, captured 2026-12-17. Importers do not use `host_calls`; their host calls have a separate fixed limit.

## limits-sizes-command-vs-importer
The component may be at most 16 MiB for a command plugin and 64 MiB for an importer, `plugin.json` at most 16 KiB, and a command's parameters and replies at most 1 MiB of JSON each.
- status: checked
- basis: The vendor's own tutorial, first-hand (limits table). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Limits", table rows "Component size", `plugin.json`, "Parameters and replies"
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. Importer I/O: 1 MiB per read or write, 1 GiB read in total, a 256 MiB design. `stack_kib`: 64 to 1024 (command), 64 to 65,536 (importer).

## raising-ceiling-does-not-change-request
Raising a host ceiling does not raise a package's own request, and changing a budget in the manifest needs a fresh inspected content hash and the user's approval again.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Limits", paragraph on host ceilings
    > Changing either manifest budget requires a fresh inspected content hash and approval. Raising a host ceiling does not increase the package's request or run it automatically.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## importer-entry-kind-and-extensions
An importer's entry has `"kind": "importer"` and the `extensions` it opens, lowercase without the dot; its `input_schema`, if any, holds its options, and its `runtime.commands` is empty.
- status: checked
- basis: The vendor's own tutorial, first-hand (Box Importer manifest and the paragraph after it). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "An importer", paragraph after the manifest
    > An importer's entries have `"kind": "importer"` and the extensions they open, lowercase without the dot.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## importer-reads-source-in-1mib-chunks
An importer reads the opened file through `source::read` at path `""` in chunks of at most 1 MiB, and writes the new design through `design::write`, also in chunks; the design is what SolidCraft saves, a `.sc` file or the same design as plain JSON, and the book's example writes JSON.
- status: checked
- basis: The vendor's own tutorial, first-hand, prose and example code. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "An importer", paragraph before the code and the code
    > It reads the file through `source`, in chunks of at most 1 MiB, and writes a SolidCraft design through `design`.
    > A design file is what SolidCraft saves: a `.sc` file, or the same design as plain JSON.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## importer-writes-saved-design-format
What an importer writes is a SolidCraft design file as SolidCraft saves it (`.sc`, or the same design as plain JSON), whose `format` string (`"solidcraft/57"` in the example) should be copied from a design the target SolidCraft saves.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us. The chapter gives no schema for the design JSON; it says to produce one with `solidcraft-cli run ... --save design.json` and copy it.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "An importer", paragraph before the code
    > Copy its `format` from a design your SolidCraft saves.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), design format `solidcraft/57`, captured 2026-12-17. The format number changes with SolidCraft versions.

## importer-loss-report-shape
An importer returns a loss report, `{"summary": ..., "items": [...]}`, whose items each have `severity` (`info`, `degraded` or `dropped`), `title` (the kind of loss in the user's words), `subject`, `message` and a stable `code`; SolidCraft shows one line per title, worst first.
- status: checked
- basis: The vendor's own tutorial, first-hand (code and the paragraph after it). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "An importer", paragraph after the code
    > `{"severity": "info|degraded|dropped", "title": "...", "subject": "...", "message": "...", "code": "..."}`
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. A design with an empty name is named after the file.

## panel-is-command-plugin-with-ui
A docked panel is part of a command plugin: it adds `ui@0.1` to `capabilities` and a `runtime.ui` block declaring panels (`id`, `title`, dock `zones`, `layout`), and the component implements the `panel-plugin` world, exporting `ui-provider` beside `entry`.
- status: checked
- basis: The vendor's own tutorial, first-hand (Job List example). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "A plugin with a panel", list "What is new beside a command plugin" and the paragraph before the code
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), `ui_version` 1, captured 2026-12-17.

## panel-describe-must-match-manifest
A panel plugin's `ui-provider.describe` must return the same panels as `runtime.ui` in `plugin.json`, and every run checks that the two agree.
- status: checked
- basis: The vendor's own tutorial, first-hand, one parenthesis. Nothing run by us; what happens on disagreement is not said.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "A plugin with a panel", paragraph before the code
    > whose `describe` returns the same panels as `runtime.ui` (every run checks that the two agree)
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## panel-layout-flat-node-list
A panel's `layout` is a flat list of widget `nodes` with children named by index and a `root` index, and every `entry` a widget names must be one of `runtime.entries`.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "A plugin with a panel", first bullet of "What is new"
    > A layout is a flat list of widgets (`nodes`) with children named by index
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), `ui_version` 1, captured 2026-12-17.

## panel-data-not-persisted
Data a plugin puts in a panel with `ui::set-data` is not kept: it is cleared when the design closes, so a panel needs a way, such as a Refresh entry, to show it again from the design.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "A plugin with a panel", paragraph after the code
    > Panel data is not kept: it is cleared when the design closes
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. Cells are typed values at paths like `/jobs/0/name`, lengths in mm.

## panel-button-runs-entry-without-dialog
A panel button press runs its entry at once with the press as `params` (`panel`, `event`, `path`, `row`, `value`) and never opens the entry's dialog, so an entry that needs user input must be started from the Plugins menu or a ribbon slot instead.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "A plugin with a panel", paragraph on button presses
    > A button does not open the entry's dialog
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. With a table row selected, `row` carries that row's id; otherwise it is null.

## plugin-storage-in-design
With the `storage@0.1` capability and a `data_format`, a plugin keeps its own data in the design through the `storage.set` and `storage.get` commands, so each change is one undo step and is saved with the design.
- status: checked
- basis: The vendor's own tutorial, first-hand (Job List example). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "A plugin with a panel", bullet `"storage@0.1"`
    > so each change is one undo step and a saved design keeps them
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. `storage.get` and `storage.set` must be in `runtime.commands`.

## forms-open-another-entry-form
With the `forms@0.1` capability, an entry can call `forms::open(<entry>, <values>)` to open another of the plugin's entries' forms filled with values; the form opens only after the current run finishes, and an `"additionalProperties": true` schema lets hidden values such as an id come back on apply.
- status: checked
- basis: The vendor's own tutorial, first-hand (Job List `edit` and `update`). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "A plugin with a panel", bullets `"forms@0.1"` and `update`'s schema, and the paragraph on `on_edit`
    > the host opens `update`'s form once the run has finished
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## panel-limits
A plugin may declare at most eight panels, with at most 512 widgets per layout.
- status: checked
- basis: The vendor's own tutorial, first-hand, in a pointer to `docs/plugins.md`. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "A plugin with a panel", last paragraph
    > eight panels per plugin, 512 widgets per layout
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## panel-actions-reachable-over-mcp
Because a panel click runs one of the plugin's entries as an ordinary command, an agent over MCP can do everything a person does in the panel.
- status: checked
- basis: The vendor's own tutorial, first-hand, stated as a design intent. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "A plugin with a panel", first paragraph
    > A click in the panel runs one of the plugin's entries as an ordinary command, so an agent can do over MCP everything a person does in the panel.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## plugins-ship-no-ui-code
A SolidCraft plugin ships no UI code: the host draws entry forms from the entries' input schemas and places entries from slots declared in the manifest.
- status: checked
- basis: The vendor's plugin reference, first-hand on the host's design; stated at the top and repeated for menus and panels.
  - [[sources/solidcraft-plugins-md-7830a1cc]], introduction (before "Design revisions and notifications") and "Menu and ribbon entries"
    > Entries may declare named menu or ribbon slots; each app decides which slots exist and draws forms from the input schemas. Plugins ship no UI code.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Menu and ribbon entries"
    > Plugins declare placement in their manifests and supply no widget, menu or ribbon code.
- conditions: SolidCraft docs at 7830a1cc (v0.66.0), captured 2026-12-17; vendor's statement of intent.

## plugin-call-is-one-transaction
A plugin call is one transaction: a successful call is one undo step, and a failed guest call rolls back its design edits and deletes its staged file writes.
- status: checked
- basis: Vendor reference, first-hand; one paragraph.
  - [[sources/solidcraft-plugins-md-7830a1cc]], introduction
    > One successful plugin call is one undo step; a failed guest call rolls back the transaction. Granted file writes are staged and published only after the guest succeeds and the app commits. A rollback deletes staged files without replacing their targets.
- conditions: Docs at 7830a1cc (v0.66.0). The same paragraph notes a filesystem failure after commit may leave some files changed.

## capabilities-select-interfaces
A plugin's `plugin.json` must list in `capabilities` each host API it uses (e.g. `commands@0.2`, `formats@0.2`, `ui@0.1`, `storage@0.1`, `dialog@0.1`), and the host refuses the manifest when a required capability is unknown or incompatible.
- status: checked
- basis: Vendor reference, first-hand ("Versions" section).
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Versions"
    > A plugin's `plugin.json` lists what it needs in `capabilities`, for example `"capabilities": ["commands@0.2"]`; the host refuses an unknown or incompatible required capability when it reads the manifest
- conditions: WIT package `craft:plugin@0.2.0`; docs at 7830a1cc (v0.66.0).

## zero-x-minors-may-break
While a capability or WIT version is 0.x, a new minor version may break the one before it, so a capability's major and minor must match a version the host serves.
- status: checked
- basis: Vendor reference, first-hand; two sentences in "Versions".
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Versions"
    > While a version is 0.x, a minor version may break the one before it.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Versions", `optional_capabilities` bullet
    > Major versions must match; for major zero, the minor must match a version the host serves.
- conditions: Docs at 7830a1cc (v0.66.0).

## wit-version-read-from-component
The host serves the WIT version a component was built against, read from the component's own imports and exports: 0.1 plugins still run, and a component naming a version the host does not run, or two versions at once, is refused before any code runs.
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Versions", paragraph on `plugin-error.unsupported`
    > the host reads the WIT version from the component's own imports and exports, and serves the frozen 0.1 WIT (`crates/craft-plugin/wit-0.1/plugin.wit`) to those. A component that names a version the host does not run, or two versions at once, is refused before any of its code runs.
- conditions: Docs at 7830a1cc (v0.66.0); host serves `craft:plugin` 0.1 and 0.2.

## optional-capability-not-optional-import
Listing a capability under `optional_capabilities` does not make a static WIT import optional: a component that imports an interface the host lacks fails to load there.
- status: checked
- basis: Vendor reference, first-hand; stated twice (generally, and for `craft:host/limits`).
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Versions"
    > An optional manifest capability cannot make a static WIT import optional. A component that unconditionally imports an interface absent from a host cannot load there, even if that capability is listed as optional.
- conditions: Docs at 7830a1cc (v0.66.0). The doc's remedy: keep such interfaces out of the imports, or require them with `min_host_version` and a required capability.

## one-kind-per-plugin
All entries of one plugin's runtime must be of one kind (all commands, all importers or all exporters), so a format that is both read and written ships as two plugins.
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Exporters", last bullet
    > A runtime's entries are all commands, all importers or all exporters, so a format that is both read and written ships as two plugins for now.
- conditions: Docs at 7830a1cc (v0.66.0); "for now".

## runtimeless-kinds
Theme plugins (`themes@0.1`) and shader plugins (`shaders@0.1`) need no runtime, i.e. no WebAssembly component.
- status: checked
- basis: Vendor reference, first-hand; one sentence each, pointing to plugin-themes.md and plugin-shaders.md for details.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Versions"
    > `themes@0.1` lets a plugin add colour themes to Preferences > Appearance > Theme from `solidcraft-theme/1` files it ships; it needs no runtime.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Versions"
    > `shaders@0.1` lets a plugin draw the 3D view's background with a WGSL shader the host checks, wraps and limits; it needs no runtime.
- conditions: Docs at 7830a1cc (v0.66.0). A screen drawn by a shader alone (`screen@0.1` + `shaders@0.2`) also has no runtime ("Live screens on a face").

## commands-must-be-listed
A plugin can call only the app commands its manifest lists, and commands that reach past the open design (groups `file`, `doc`, `app`, `plugin`) are refused unless the manifest requests the group in `permissions.command_groups` and the user grants it.
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Commands and permissions"
    > A plugin can call every command in the MCP catalog that its manifest lists. Commands that reach past the open design are grouped (`file`, `doc`, `app`, `plugin`) and refused unless the manifest asks for the group in `permissions.command_groups` and the user grants it.
- conditions: Docs at 7830a1cc (v0.66.0). Some plain commands such as `plugin.preview` and `plugin.last_failure` still have to be listed in `runtime.commands` but need no group.

## files-named-by-grant
A plugin's `file` and `doc` commands name a file in a granted folder as `grant:<name>/<path>`, where `<name>` is the folder's name in `runtime.permissions.files`, so a plugin never needs the folder's absolute path.
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Commands and permissions", second paragraph
    > A `file` or `doc` command names a file in a granted folder by the grant's name, the `name` the manifest gives that folder in `runtime.permissions.files`: `grant:<name>/<path>` (for example `{"path": "grant:exports/part.step"}`), so a plugin never needs the folder's absolute path.
- conditions: Docs at 7830a1cc (v0.66.0). Only plain names after the grant (no `..`, `.`, root or drive). The doc does not say whether an absolute path is refused.

## no-network
A plugin has no network access: the wasm linker exposes no network imports and the reserved `net` permission is refused.
- status: checked
- basis: Vendor reference, first-hand; stated in the introduction and in "Commands and permissions".
  - [[sources/solidcraft-plugins-md-7830a1cc]], introduction
    > Its linker exposes no network imports.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Commands and permissions"
    > The reserved `net` permission is refused with a typed error.
- conditions: Docs at 7830a1cc (v0.66.0).

## read-entry-cannot-write
An entry declared `"effect": "read"` is refused edit commands and the `write-file` host import whatever folders the plugin was granted, so any entry that writes, even only user settings, must declare `"effect": "edit"`.
- status: checked
- basis: Vendor reference, first-hand; the general rule in "Plugins as tools for agents", the settings case in "Per-user settings".
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Plugins as tools for agents", "A `read` entry stays read-only"
    > the host refuses it edit commands and the file-writing host import `write-file`, whatever folders the plugin was granted.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Per-user settings (`user-storage@0.1`)"
    > A settings-only entry declares `edit`, since it writes, but its successful run leaves the design unchanged.
- conditions: Docs at 7830a1cc (v0.66.0).

## default-runtime-limits
Unless the user raises them, a plugin's manifest may ask for at most 128 MiB of memory and 100,000,000,000 fuel, and a command entry's `deadline_ms` is at most 30 seconds (an importer's or exporter's up to 10 minutes); a larger memory or fuel request is shown at install and runs only if approved for that exact package.
- status: checked
- basis: Vendor reference, first-hand; figures from "Installing" and "Long jobs".
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Installing"
    > When the plugin asks for more memory than the ceiling in **Preferences > Plugins** (128 MiB unless changed), or more fuel than **Max plugin fuel** (100,000,000,000 unless changed), the screen says how much it asks for and what the default limit is.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Long jobs", "Time"
    > The runtime's `deadline_ms` (at most 30 seconds unless a user raises it in Preferences > Plugins) still applies to the plugin's other entries.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Importers", "Limits"; "Exporters", "Limits"
    > with a deadline of up to 10 minutes under default host policy (or more with a raised `max_deadline_ms`)
- conditions: Default host policy, docs at 7830a1cc (v0.66.0). Hard fuel ceiling 10,000,000,000,000 (`OverCeiling` at install). The deadline counts guest execution only, not host calls.

## command-stack-limit
A command plugin may ask for at most 1 MiB of stack (`stack_kib`), while an importer or exporter may ask for up to 64 MiB and have a component of up to 64 MiB.
- status: checked
- basis: Vendor reference, first-hand; importer "Limits" bullet, referenced by the exporter "Limits" bullet.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Importers", "Limits"
    > The component may be up to 64 MiB and `stack_kib` up to 64 MiB (a command may ask for at most 1 MiB).
- conditions: Docs at 7830a1cc (v0.66.0). Inference, not stated: the installer limits each file to 16 MiB except an importer component ("Installing"), so a command component is presumably capped at 16 MiB.

## long-command-as-job
A command entry that may run longer than its deadline must declare `"job": true`, which gives it a fixed ten minutes of guest time, at least 1,048,576 host calls, and no Preview box; the cancellable progress row is not special to jobs, since every plugin run started from a dialog or by an agent gets one.
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Long jobs"
    > A job runs for up to ten minutes, a fixed limit.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Long jobs"
    > A job's dialog has no **Preview** box
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Long jobs", "Time" and "Where it shows"
    > Each job has at least 1,048,576 host calls, including progress reports
    > [...] Every plugin run started from its dialog or by an agent runs on a worker and is a row in the operations panel
- conditions: Docs at 7830a1cc (v0.66.0). Only commands are declared jobs; importers already run this way.

## cancel-without-cancelled-check
A cancelled run may be stopped by the host between any two host calls before it reaches `control.cancelled()`, so a plugin's cleanup must not depend on that call returning true.
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Long jobs", "Cancelling"
    > The host can stop the plugin between host calls, within a few milliseconds, before it reaches that call. Cleanup must not rely on `control.cancelled()` returning true.
- conditions: Docs at 7830a1cc (v0.66.0). Files the run already wrote (such as an export) are not undone.

## importer-world-has-no-commands
An importer component implements `importer-plugin`: it exports `importer.import-file(entry, file, options)`, reads the input through `source` and writes a new design through `design`, and has no `commands` import, so it cannot edit the open design.
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Importers", "The world"
    > The component implements `importer-plugin`: it exports `importer.import-file(entry, file, options)` and imports `source` (the file, read in chunks of at most 1 MiB), `design` (where it writes a SolidCraft design file), `log`, `control` and `clock`. It has no `commands` import
- conditions: `formats@0.2`, docs at 7830a1cc (v0.66.0). `importer-plugin-with-storage` adds `user-storage`; `evaluate@0.2` lets it check its result.

## importer-sibling-files-need-input-folder
An importer reads files other than the one being imported (e.g. an assembly's parts) only with the `input_folder` permission approved for that exact package; otherwise only the file itself is readable.
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Importers", "Assemblies"
    > Any other path is relative to that file's folder (an assembly's parts) and needs the `input_folder` permission.
- conditions: Docs at 7830a1cc (v0.66.0). Declared as `"permissions": {"input_folder": true}` in the importer example.

## user-import-ignores-limits
A user-started import runs with no fuel, time or host-call limit and with 4 GiB of memory, whatever `runtime.limits` asks for; the importer's `runtime.limits` applies only to its dialog hook.
- status: checked
- basis: Vendor reference, first-hand; repeated in "Versions" (`craft:host/limits`).
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Importers", "Limits"
    > The import runs with no fuel, time or host-call limit (Cancel on its progress card stops it) and with all the memory a 32-bit plugin can address, 4 GiB, whatever `runtime.limits` asks for
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Importers", "Limits"
    > `runtime.limits` still applies to the importer's dialog hook
- conditions: Docs at 7830a1cc (v0.66.0). `runtime.limits` must still fit the user's limits for install.

## exporter-returns-bytes-only
An exporter (`exporter-plugin`) returns the file's bytes (at most 256 MiB) from `formats-provider.export-file(slot, options)` and reaches no file: it may list only commands that read the design, and may ask for no folder, command group or `input_folder`.
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Exporters", "The world"
    > it exports `formats-provider.export-file(slot, options)`, which returns the file's bytes (at most 256 MiB), and imports `commands`, `log`, `control` and `clock`. `commands.run` runs only the commands the manifest lists, only those that read the design (`effect: read`) and reach no file or other design; a manifest that lists another is refused when it is read.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Exporters", "Files"
    > it has no `files` import and may ask for no folder, command group or `input_folder`.
- conditions: Docs at 7830a1cc (v0.66.0). With `"output": "files"` the bytes are a zip the host unpacks.

## exporter-gets-no-plugin-data
An exporter slot may declare `"needs_plugin_data": true`, but exporters do not yet receive the design's plugin data: the export runs without it and the reply carries a warning.
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Exporters", "Plugin data"
    > The flag is accepted, but exporters do not yet receive plugin data. The export runs without it and its reply carries a warning saying so.
- conditions: Docs at 7830a1cc (v0.66.0).

## unsupported-vs-invalid-input
In WIT 0.2 a plugin should return `plugin-error.unsupported(reason)` for input that is valid but not handled (e.g. a file with no solids) and `invalid-input` only for broken input, because the user then reads "does not support" instead of an invalid-file message.
- status: checked
- basis: Vendor reference, first-hand; the error table shows both texts.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Versions", paragraph on 0.2's error
    > 0.2 added one error, `plugin-error.unsupported(string)`: the input is valid, but this plugin does not handle it, such as a file with no solids or a newer version of its format. Use it instead of `invalid-input`, which means the input is broken
- conditions: `craft:plugin@0.2.0`, docs at 7830a1cc (v0.66.0).

## user-storage-budget
Per-user settings (`user-storage@0.1`) hold at most 128 keys and 64 KiB of compact JSON per plugin, are not part of the design or its undo history, and a commit that races another run fails with `user_storage_conflict`, after which the whole plugin call must be retried.
- status: checked
- basis: Vendor reference, first-hand; one section.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Per-user settings (`user-storage@0.1`)"
    > Each plugin can keep at most **128 keys** and **65,536 bytes (64 KiB)** for the entire compact JSON object
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Per-user settings (`user-storage@0.1`)"
    > Retry the whole plugin call to load the latest settings and apply its changes again; even changes to different keys require a retry.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Per-user settings (`user-storage@0.1`)"
    > A user-settings write **does not edit the design or add an undo step**.
- conditions: Docs at 7830a1cc (v0.66.0). Stored in `plugin-user-data/<plugin-id>.json` in the user's settings folder.

## design-storage-setup
To keep data in a design, a command plugin declares `storage@0.1`, a `runtime.data_format` number, and each `storage.*` command it calls in `runtime.commands`; writes are accepted only from its own run and are part of that run's undo step.
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Design storage (`storage@0.1`)"
    > A command plugin keeps its own data there with the `storage@0.1` capability and a data format number. Its manifest lists the `storage.*` commands it calls, like any other command
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Design storage (`storage@0.1`)", "Writing"
    > change only the running plugin's own data, and only from its run: the whole run is one undo step, and a failed run changes nothing.
- conditions: Docs at 7830a1cc (v0.66.0). Main document at most 16 MiB; a command result at most 1 MiB, so a larger document is read in parts with `storage.get-document`.

## design-storage-format-migration
When `storage.get` reports a data `format` lower than the running plugin's `plugin_format`, the plugin is expected to convert and write it back; when it is higher, every write is refused with "saved by a newer version of the plugin".
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Design storage (`storage@0.1`)", "Formats"
    > When `storage.get` says `format` is lower than `plugin_format`, the data is from an older version of the plugin: the plugin reads it, converts it and writes it back, which saves it in the new format as one undo step. When `format` is higher, the data is from a newer version: this version reads it, and every write is refused with "saved by a newer version of the plugin".
- conditions: Docs at 7830a1cc (v0.66.0).

## listeners-only-while-panel-open
A `design.changed` listener must name a declared entry with `"effect": "read"`, and it is called only while its plugin's panel or workspace is open, with at most 100 ms and 1,000,000 fuel per call.
- status: checked
- basis: Vendor reference, first-hand; "Design revisions and notifications".
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Design revisions and notifications"
    > Place this in `runtime`; `refresh` must name a declared command entry with `"effect": "read"`.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Design revisions and notifications"
    > Listeners run only while their plugin's panel or workspace is open. Closing both stops delivery.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Design revisions and notifications"
    > at most 1,000,000 fuel, 16 MiB memory, 512 KiB stack and 100 ms execution time
- conditions: Requires `design@0.1` beside `commands@0.2`; docs at 7830a1cc (v0.66.0).

## panel-describe-must-match-manifest-2
A docked-panel plugin declares `ui@0.1` beside `commands@0.2` and `runtime.ui`, targets the `panel-plugin` world, and its `ui-provider.describe` must return the same declarations as the manifest.
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Docked panels"
    > Add `"ui@0.1"` alongside `"commands@0.2"`, declare `runtime.ui`, and target `panel-plugin` in `crates/craft-plugin/wit/plugin.wit`.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Docked panels"
    > The component's `ui-provider.describe` must return those declarations.
- conditions: Docs at 7830a1cc (v0.66.0). Panels belong to command plugins only.

## panel-data-by-slash-paths
A panel's data is set cell by cell with `ui.set-data` on slash paths (e.g. `/jobs/0/name`) holding typed scalars; no JSON arrays cross the UI interface, and a failing entry's updates are discarded.
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Docked panels"
    > Values are typed scalars, with lengths in mm and angles in degrees. Slash paths identify cells; no JSON arrays cross the UI WIT interface.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Docked panels"
    > A failing entry discards its updates.
- conditions: `ui_version` 1, docs at 7830a1cc (v0.66.0). Limits: eight panels per plugin, 512 widgets per layout, 1 MiB data per panel, 100,000 rows.

## ui-kit-controls-manifest-only
Panels built from the UI kit's own controls (`"ui_version": 2`, a `controls` widget) are a preview and can be declared only in `plugin.json`, because the WIT `ui` records have no `controls` case for `ui-provider.describe` to return.
- status: checked
- basis: Vendor reference, first-hand; the section is titled "(preview)".
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Panels from the UI kit's own controls (preview)"
    > For now a `controls` layout is declared in `plugin.json` only: the WIT `ui` records have no `controls` case yet, so a component's `ui-provider.describe` can't return one.
- conditions: Docs at 7830a1cc (v0.66.0); "for now".

## component-not-core-module
A SolidCraft plugin's code must be a WebAssembly component, not a core `.wasm` module, and an import the host does not support fails instantiation; the host never falls back to starting another process.
- status: checked
- basis: The vendor's runtime reference, first-hand on its own host; one source, a statement of intent, not an observed run.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", last paragraph
    > The component must be a WebAssembly **component**, not an ordinary core `.wasm` module, DLL,
    > executable or script. Unsupported imports fail instantiation; the host never falls back to starting
    > another process.
- conditions: SolidCraft commit 7830a1cc (v0.66.0), experimental command runtime; doc captured 2026-12-17.

## no-wasi-no-network
The host links no WASI and no network: a component that imports sockets, HTTP or fetch is refused even if it never calls them, and a manifest asking `net: true` is refused.
- status: checked
- basis: The vendor's runtime reference, first-hand, stated in three places of the same document.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Boundary and lifecycle", step 4
    > No WASI is linked. Reserved
    > sockets, HTTP and fetch imports are refused even if unused.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", table row `permissions`
    > `net: true` is refused
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", paragraph on `files.read-file`, last sentence
    > There are no socket, HTTP, fetch or WASI imports.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## manifest-id-equals-folder
A plugin `id` is 1 to 64 lowercase letters, digits and hyphens with no leading or trailing hyphen, and it must equal the name of the package folder.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", first paragraph
    > IDs are 1..64
    > lowercase letters, digits and hyphens, without a leading/trailing hyphen, and must equal the folder
    > name.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Boundary and lifecycle", step 2
    > The package folder
    > must be named after the plugin's `id`, as Install names it; `plugin.check` accepts any folder
    > name and says when it differs.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## manifest-strict-fields
The manifest is parsed strictly: unknown fields and control characters are refused, the whole manifest is capped at 16 KiB, and name, version and description are capped at 80, 32 and 240 characters.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", first paragraph
    > Names are at most 80 characters; versions at most 32; descriptions at most 240. Control
    > characters and unknown fields are refused. The manifest has a 16 KiB byte cap.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## runtime-block-fields
An executable package declares a `runtime` block with `module` (one lowercase `.wasm` file at the package root), `entries` (1 to 32, each with `name`, `effect` read or edit, and `input_schema`), `commands`, and optional `limits` and `permissions`; a package without `runtime` is metadata-only.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", table of `runtime` fields
    > | `module` | One lowercase `.wasm` file name within the package; no directories |
    > | `entries` | 1..32 distinct entries with `name`, `effect: read \| edit`, `input_schema` and optional `slots`; legacy string ids default to edit |
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## capabilities-checked-before-code
A package with a `runtime` must list the commands capability in `capabilities` as `name@major.minor`, and the host refuses an unknown or newer capability with a typed `unsupported_capability` error when it reads the manifest, before any code runs.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source. The same paragraph names `commands@0.1` as required while its own example error names 0.2, and the WIT section makes the current capability `commands@0.2`.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", second paragraph
    > A package with
    > a `runtime` needs `"commands@0.1"`. The host checks the list when it reads the manifest
    > (inspection, listing, running) and refuses an unknown or newer capability with a typed
    > `unsupported_capability` error
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## wit-0-2-and-0-1-both-served
At commit 7830a1cc the WIT package is `craft:plugin@0.2.0` (capability `commands@0.2`), and the host also serves the frozen `craft:plugin@0.1.0`, picking bindings by the version the component imports, so a 0.1 plugin runs unchanged and gets `invalid-input` where 0.2 has `unsupported`.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Versions and capabilities"
    > The WIT package is `craft:plugin@0.2.0`.
    > [...] the host also serves the frozen
    > `craft:plugin@0.1.0` (`crates/craft-plugin/wit-0.1/plugin.wit`, `OLDER_CAPABILITIES`), choosing
    > the bindings by the version the component's imports and exports name, so plugins built against
    > 0.1 run unchanged and see `invalid-input` where 0.2 has `unsupported`.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. The same document says that while a version is 0.x a minor version may break the previous one.

## commands-listed-exactly
A plugin may call only the command ids it lists in `runtime.commands`: at most 128 exact ids from the app's MCP catalog, with no wildcards or aliases.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source, two places.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", table row `commands`
    > At most 128 exact command ids from the app's MCP catalog
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Command and data surface", first paragraph
    > A package lists the exact ids it
    > calls; there are no wildcards or aliases.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## sensitive-command-groups
Commands that reach past the open design are in four groups (`file`, `doc`, `app`, `plugin`); a manifest that lists such a command without requesting its group in `permissions.command_groups` is refused when read, and at run time the group must also have been granted by the user.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Command and data surface", first paragraph and the paragraph after the table
    > each group is refused unless the manifest asks for it in `permissions.command_groups` **and**
    > the user grants it, as folders are
    > [...]
    > A manifest that lists a grouped command without its group is refused when it is read.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. The `file` group includes all `file.*`, `library.*`, `sketch.insert_*` and the export commands named in the table.

## read-entry-read-commands-only
An entry declared with `effect: read` can call only commands that the app catalog marks as read.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", end of the paragraph on slots
    > A read entry can call only commands marked read in the app catalog.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## refusal-poisons-transaction
A refused host call, such as a missing permission or an exceeded call count, discards the whole run's transaction, even if the guest catches the error and returns success.
- status: checked
- basis: The vendor's runtime reference, first-hand; stated in three places of one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Command and data surface", paragraph after the table
    > A refused
    > call is a typed `permission_denied` error naming the group, and it poisons the transaction like
    > any other refusal.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Boundary and lifecycle", step 5
    > Refused calls poison the transaction, even if guest code
    > catches the error and returns success.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Budgets and limits", paragraph on `over_ceiling`
    > A call-count refusal discards the whole transaction,
    > even if the guest catches the error.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## run-accepted-only-if-features-evaluate
A run's edits are kept only if the result is valid JSON, every feature it added or changed evaluates (unless suppressed), no feature newly fails, and the budget held; then they land as one undo step, while a feature that fails mid-run is not a refusal and can still be fixed or deleted before the entry returns.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Boundary and lifecycle", steps 5 and 6
    > A feature that fails to compute is not a refusal: the
    > command's reply carries the feature and its `error`, as it does from a script, and the run goes
    > on.
    > [...]
    > The result must be valid JSON, every feature the run added or changed must evaluate (unless it
    > is suppressed), no feature may fail that did not fail the same way before the run, and the call
    > must remain within its budget. Only then are the native results accepted as one undo step.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. Edits run on a scratch session and are adopted only on success.

## no-state-between-runs
Every invocation gets a fresh component instance, so a plugin keeps nothing in guest memory between runs; data that must persist with a design goes through the `storage.*` commands under the `storage@0.1` capability.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Boundary and lifecycle", paragraph after the steps
    > Every invocation gets a fresh instance, so guest memory is not persistent state.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Per-design plugin data"
    > A plugin with the `storage@0.1` capability
    > reads and writes its own folder through the `storage.*` commands
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. Per-design data lives in `plugins/<plugin-id>/` of the design container; saving such a design as plain `.json` is refused.

## plugin-emits-native-features-only
A plugin computes outside the kernel and emits ordinary native commands or validated native features through `timeline.add`; SolidCraft's initial plugin boundary does not promise persistent custom feature types or automatic replay of plugin code on parameter changes.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Per-design plugin data", last paragraph
    > A plugin computes its specialised behaviour externally, then emits ordinary native commands or
    > validated native features through `timeline.add`.
    > [...]
    > This initial boundary does not promise arbitrary B-rep construction, a stable binary
    > kernel serialization, persistent custom feature types, or automatically replaying plugin code on
    > parameter changes.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17; stated for "this initial boundary".

## model-mesh-size-limits
`model.mesh`, a general read-only input boundary, returns a body's evaluated mesh and refuses meshes over 8192 vertices or 16384 triangles (after merging shared corners); a smaller mesh can still exceed the host-result JSON byte limit (1 MiB per the budgets table) and be refused.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Per-design plugin data", paragraph on `model.mesh`
    > The command refuses more than 8192 vertices or 16384 triangles after that, naming the counts. A plugin's host-call result must
    > also fit the JSON byte limit; a smaller mesh can still exceed that limit and be refused.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], budgets table
    > | Params, one host result, final result | 1 MiB each, bounded JSON parser depth |
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. Default tolerance 0.05 mm; positions in component-local millimetres.

## empty-file-scope-by-default
Commands a plugin runs have no file access by default: ungrouped commands run under an empty file scope, and file access comes only from folders the manifest requests and the user approves, so declaring a folder name grants nothing.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source, several places.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Command and data surface", paragraph after the table
    > Ungrouped commands run under an empty file scope, so even a feature that names
    > an external font or linked design gets no file access.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", paragraph on `files.read-file`
    > Declaring a folder
    > name does not itself grant access.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## grant-path-syntax
In the parameters of a granted `file` or `doc` command, a string `grant:<name>/<path>` names a file in the folder granted as `<name>`, and the host replaces it with the absolute path before the command runs.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Command and data surface", paragraph after the table
    > In such a command's parameters, any string `grant:<name>/<path>` names a file in the folder granted as `<name>`. The host replaces it with that file's absolute path before the command runs
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. Input-only commands may use read-only grants; commands that can write need read and write. Outside a plugin's `file` and `doc` commands `grant:` is an ordinary path.

## missing-file-is-invalid-input
Reading a file that does not exist through `files.read-file` returns `invalid-input` (field `path`, reason "no such file") without failing the run, so an entry can create its file on first use.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", paragraph on `files.read-file`
    > Reading a file that does not exist returns `invalid-input`
    > (field `path`, reason "no such file") without failing the run, so an entry can create its file
    > on first use.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## file-writes-staged-until-commit
Plugin file writes go to temporary sibling files and replace their targets only after the guest succeeds and the app transaction commits; a trap or refusal leaves targets untouched, but publishing several files is not atomic.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", paragraph on `files.read-file`
    > Writes use temporary sibling files,
    > and reads in the same call see their staged content. Targets are replaced only after successful guest execution and app
    > transaction commit.
    > [...]
    > publication of several files is not atomic.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## clock-fixed-without-permission
Without the `clock` permission, `clock.now` returns a fixed epoch rather than the wall clock.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", paragraph on `files.read-file`
    > `clock.now`
    > returns a fixed epoch without the clock permission.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## slots-where-entries-appear
Every installed entry appears in the Model tab's Plugins group and Plugins menu regardless of its slots; a declared `slots` item draws only under the File or Help menu or an existing Design ribbon tab (names matched ignoring case), and other names draw nothing.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", paragraph on slots
    > SolidCraft matches File and Help menu names ignoring case; other menu names draw no
    > host menu items. The Model tab's Plugins group (and its Plugins menu) lists every installed entry regardless of its slots.
    > Ribbon names match the existing Design tabs ignoring case; Model and unknown names draw no extra
    > button, and there is no separate Plugins tab.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. Only enabled plugins contribute slots; a slot never supplies UI code.

## consent-hash-covers-exact-bytes
`plugin.run` runs only with the exact content hash `plugin.inspect` returned, which covers the exact manifest and component bytes, so any change to either, even whitespace in the manifest or its declared limits, requires a fresh inspect.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source, two sections.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Consent and identity", first paragraph
    > `plugin.inspect` returns SHA-256 of a domain tag, the manifest byte length, exact manifest bytes,
    > and exact component bytes. `plugin.run` compares it before instantiation. Whitespace changes to a
    > manifest also require reinspection.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Approve the package's actual request"
    > The content hash covers the declared budgets: editing them requires fresh inspection and approval.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. The hash is an identity check, not a signature.

## default-invocation-budget
A plugin that omits `runtime.limits` gets 10,000,000 fuel, 64 MiB of memory, 256 host calls and a 5000 ms guest deadline, however high the host ceilings are; a `limits` object, when present, must give `fuel`, `memory_mib` and `deadline_ms`.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source, two sections.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Approve the package's actual request", first paragraph
    > Omitting that object requests 10 million fuel, 64 MiB, 256 host calls and 5000 ms, even under
    > much larger host ceilings.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", table row `limits`
    > Optional object requiring `fuel`, `memory_mib` and `deadline_ms`, with optional `host_calls` (default 256) and `stack_kib`
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## host-ceilings-user-only
A package can request more than the defaults, but it runs only if the user's host ceilings allow it (default ceilings 100,000,000,000 fuel, 128 MiB, 256 host calls, 30 s for commands); only the user can raise them, in Preferences or a CLI `--plugin-limits` file, never a package or a design.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Budgets and limits", table
    > | Guest fuel per invocation | 10,000,000; user host ceiling defaults to 100,000,000,000 |
    > | Guest memory | 64 MiB; user host ceiling defaults to 128 MiB; one memory total |
    > | Guest compute deadline | 5 s; user host ceiling defaults to 30 s for commands (600 s for importers) |
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Change the host ceilings without rebuilding", last paragraphs
    > GUI preferences and CLI
    > startup files are separate user settings; a package or saved design cannot supply either.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Approve the package's actual request", worked example
    > The user must raise `max_host_calls` to at least 2000 before that package can run.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. The 128 MiB ceiling is called a conservative policy choice, not a measured minimum.

## host-call-ceiling-equals-default
Host calls are the one budget whose default host ceiling (256) equals the default request, so a package that declares more than 256 `host_calls` cannot run anywhere until the user raises `max_host_calls`, while fuel, memory and deadline have headroom above their defaults.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source. The comparison across the budgets is read from its table; its worked example shows the host-call case.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Budgets and limits", table
    > | Host engine calls | 256 per invocation; user host ceiling defaults to 256 |
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Approve the package's actual request", worked example
    > For example, a command plugin that needs 1588 native commands can declare
    > `"limits": {"fuel": 10000000, "memory_mib": 64, "host_calls": 2000, "deadline_ms": 5000}`.
    > The user must raise `max_host_calls` to at least 2000 before that package can run.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. Applies to command plugins; importers have a separate fixed host-import count of 1,048,576.

## deadline-counts-guest-time-only
The guest deadline counts only the time the guest's own code runs (instantiation included); time inside native host commands does not count, so a long native operation does not need a larger deadline.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Approve the package's actual request", paragraph on fuel and epoch checks
    > Time spent inside native host work does not consume the guest compute
    > deadline. Guest instantiation and execution share that deadline.
    > [...]
    > A long native operation therefore does not require a larger guest
    > deadline merely because the operation takes longer than five seconds.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## json-size-limits
Entry parameters, each single host-call result and the final result are each limited to 1 MiB of JSON, and log messages to 1 KiB each and 64 KiB per call.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Budgets and limits", table
    > | Params, one host result, final result | 1 MiB each, bounded JSON parser depth |
    > | Log messages | 1 KiB each, 64 KiB per call; control characters stripped |
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. Component input is limited to 16 MiB.

## package-must-be-wasm-component
A SolidCraft plugin package must contain a WebAssembly component; a core Wasm module (or a DLL or executable) fails at component compilation.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "What you need", second paragraph
    > A package must contain a
    > WebAssembly **component**, not just a core Wasm module.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Troubleshooting", "Component compilation failed"
    > verify this is a compatible WebAssembly component,
    > not a core Wasm module, DLL or executable.
- conditions: SolidCraft commit 7830a1cc (v0.66.0), native command host; guide captured 2026-12-17.

## host-accepts-craft-plugin-0-2-and-0-1
The command host at 7830a1cc runs guests built for `craft:plugin@0.2.0` and still runs those built for `craft:plugin@0.1.0`; their manifests declare the capability `commands@0.2` or `commands@0.1` respectively.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "What you need", third paragraph
    > built for this host's `craft:plugin@0.2.0` WIT, or
    > for `craft:plugin@0.1.0`, which the host still runs. Its manifests say
    > `"capabilities": ["commands@0.2"]` (or `commands@0.1`).
- conditions: SolidCraft commit 7830a1cc (v0.66.0), native command host. The bundled example-box manifest is said to need `commands@0.1` ("Run the Windows test distribution", step 2).

## old-preview-kits-need-rebuild
Plugins built against the earlier `solidcraft:plugin@1.0.0` preview WIT are refused at inspection, and editing their manifest does not fix them: the component must be rebuilt against the new `craft:plugin` WIT.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "What you need", third paragraph
    > Kits from the earlier
    > `solidcraft:plugin@1.0.0` preview are refused at inspection with a message saying what they were
    > built for; editing their manifest alone does not update compiled components, which must be rebuilt
    > against the new WIT.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Troubleshooting", the "needs commands 0.2" item
    > "was built for solidcraft:plugin@1.0.0"
    > means a kit from the earlier preview: rebuild it against `craft:plugin@0.1.0`.
- conditions: SolidCraft commit 7830a1cc (v0.66.0). The two places name different rebuild targets (the "new WIT" in general; `craft:plugin@0.1.0` in Troubleshooting); both are accepted by this host.

## wit-package-is-api-identifier
The plugin API's identifier is the package declaration in the shared WIT file `crates/craft-plugin/wit/plugin.wit` of the SolidCraft repository, where the crate `craft-plugin` also defines the app-independent manifest and `craft-plugin-wasm` the native runtime.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "GUI behavior and current boundaries", paragraph beginning "The API identifier"
    > The API identifier is the package declaration in the
    > [shared WIT](../crates/craft-plugin/wit/plugin.wit). `craft-plugin` defines the app-independent
    > manifest and `PluginHost` trait; `craft-plugin-wasm` supplies the native runtime.
- conditions: SolidCraft commit 7830a1cc (v0.66.0).

## guest-has-no-wasi-io
A plugin guest receives no WASI filesystem, network or process imports, so it cannot read files, open connections or spawn processes on its own.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "GUI behavior and current boundaries", second paragraph
    > Guest code receives no WASI filesystem, network or process imports.
- conditions: SolidCraft commit 7830a1cc (v0.66.0), native command host.

## network-imports-refused-even-unused
A component that imports sockets, HTTP or fetch is refused before instantiation even if it never calls the import, and network permission requests in the manifest are refused.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "GUI behavior and current boundaries", paragraph beginning "Entries declare"
    > Network permission
    > requests are refused, and components importing sockets, HTTP or fetch are refused before
    > instantiation, even when the import is unused.
- conditions: SolidCraft commit 7830a1cc (v0.66.0). Matters for toolchains whose standard library pulls in such imports by default.

## command-grants-exact-no-wildcard
A plugin may call a host command only if its manifest lists that exact command id; there are no wildcard grants, and the manifest's grants are further intersected with host policy.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Troubleshooting", "Command is not granted"
    > the manifest must list the exact command id; there are no
    > wildcard grants.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "GUI behavior and current boundaries", second paragraph
    > Its exact
    > manifest grants are intersected with host policy.
- conditions: SolidCraft commit 7830a1cc (v0.66.0).

## command-groups-need-user-grant
Commands that reach past the open design (groups `file`, `doc`, `app`, `plugin`) need the group requested in the manifest's `runtime.permissions.command_groups` and granted by the user; the test build described has no grant UI, so it refuses them.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Troubleshooting", "Command needs the `file` ... permission"
    > The manifest must request the group in `runtime.permissions.command_groups`,
    > and the user must grant it. This test build has no grant UI, so such commands are refused.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); "no grant UI" is stated for the branch test build only.

## file-access-only-via-approved-folders
A plugin has no ambient file access: a named files permission works only together with a matching folder the app has approved.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "GUI behavior and current boundaries", paragraph beginning "Entries declare"
    > Named files permissions require
    > matching app-approved folders; the guest has no ambient file access.
- conditions: SolidCraft commit 7830a1cc (v0.66.0).

## clock-fixed-without-permission-2
Without the optional clock permission, a plugin's clock returns a fixed epoch rather than wall time.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "GUI behavior and current boundaries", paragraph beginning "Entries declare"
    > The optional clock
    > permission enables wall time; without it the clock returns a fixed epoch.
- conditions: SolidCraft commit 7830a1cc (v0.66.0).

## read-entry-cannot-edit
A manifest entry declares a read or an edit effect, and an entry declared as read cannot run an edit command.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "GUI behavior and current boundaries", paragraph beginning "Entries declare"
    > Entries declare read/edit effects, input schemas and optional named menu/ribbon slots.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], same paragraph
    > A read entry cannot run an edit command.
- conditions: SolidCraft commit 7830a1cc (v0.66.0). The same paragraph says selection and target inputs are lists.

## failure-discards-whole-transaction
A command plugin runs on a scratch design, and a refused host call, trap, invalid result or exceeded budget discards the whole transaction, even when the guest caught the error; a successful edit is committed as one undo step.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "GUI behavior and current boundaries", second paragraph
    > Commands run on a scratch design
    > under an empty file scope; a refused call, trap, invalid result or exceeded budget
    > discards the transaction, including errors caught by the guest. A successful edit
    > is committed as one undo step.
- conditions: SolidCraft commit 7830a1cc (v0.66.0), command plugins.

## plugin-output-is-native-geometry
In the test guide's `example-box` sample, the box the command plugin creates appears as an ordinary editable native feature, reopening the saved design runs no plugin code, and the saved result can be evaluated without the component installed.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us. Shown for the example-box sample only.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Run the Windows test distribution", step 5 and the table of checks
    > The box should appear as an ordinary editable native feature.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], same table
    > | Reopen the saved file | One body, volume 600 mm3; no plugin execution |
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], paragraph after the table
    > A saved result can be evaluated without the component installed.
- conditions: SolidCraft commit 7830a1cc (v0.66.0), the `example-box` sample only; the guide does not say it of every command plugin's output, nor that editing works without the component. Consistent with plugin-defined parametric feature types not being implemented (see not-implemented-at-7830a1cc).

## not-implemented-at-7830a1cc
The test guide at 7830a1cc lists as not implemented: browser execution, automatic updates, custom panels, persistent guest storage and plugin-defined parametric feature types.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us. Other docs at the same commit (e.g. plugin-panels.md) may describe some of these differently; not yet added.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "GUI behavior and current boundaries", paragraph beginning "The API identifier"
    > Browser execution, automatic
    > updates, custom panels, persistent guest storage and plugin-defined parametric
    > feature types are not implemented.
- conditions: SolidCraft commit 7830a1cc (v0.66.0), as stated in this guide for the command host; may lag other docs.

## plugin-data-kept-in-design
A design may carry plugin data under `plugins/<plugin-id>/` in its container, which is kept byte for byte when the design is opened and saved without the plugin; at 7830a1cc nothing writes that data yet.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], paragraph beginning "A design may carry plugin data"
    > A design may carry plugin data under `plugins/<plugin-id>/` in its container. Opening and saving
    > such a design with no plugin installed keeps that data byte for byte; nothing in this version
    > writes it yet.
- conditions: SolidCraft commit 7830a1cc (v0.66.0).

## model-mesh-grant-caps
The optional `model.mesh` grant returns an evaluated body's component-local vertices and triangle indices, capped at 8192 vertices, 16384 triangles and a 1 MiB result.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], paragraph beginning "The optional `model.mesh` grant"
    > The optional `model.mesh` grant returns an evaluated body's component-local vertices
    > and triangle indices, corners at the same point shared, up to 8192 vertices and 16384 triangles, subject also to a
    > 1 MiB result cap.
- conditions: SolidCraft commit 7830a1cc (v0.66.0). The example-box sample does not request it.

## default-guest-budget
By default a plugin invocation gets 10 million fuel, 64 MiB of guest memory and a 5000 ms execution deadline, and component compilation and native CAD work do not count against that budget.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], paragraph beginning "The API identifier"
    > Defaults are 10 million fuel,
    > 64 MiB guest memory and a 5000 ms execution deadline. Component compilation and native
    > CAD work are outside the guest execution budget.
- conditions: SolidCraft commit 7830a1cc (v0.66.0). Exact limits are referred to plugin-runtime.md.

## omitted-limits-request-256-calls-5000ms
A command plugin whose manifest omits limits requests 256 host calls and 5000 ms, and raising the host ceilings does not raise what a plugin requests; importers keep a 600000 ms default deadline ceiling.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Explicitly allow a larger plugin budget", CLI step 3 and the paragraph after it
    > Command plugins still request
    > 256 calls and 5000 ms when the manifest omits limits; larger host ceilings do not increase
    > those requests. Importers retain their 600000 ms default ceiling, or a raised
    > `max_deadline_ms` when larger.
- conditions: SolidCraft commit 7830a1cc (v0.66.0).

## original-host-ceilings
The host's original ceilings for a command plugin's requested budget are 100,000,000,000 fuel, 128 MiB of memory, 256 host calls and 30000 ms of guest compute; a manifest asking for more is outside host limits until the user raises them.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Explicitly allow a larger plugin budget", first paragraph
    > The original command host ceilings are 100,000,000,000 fuel, 128 MiB, 256 host calls and
    > 30000 ms of guest compute.
- conditions: SolidCraft commit 7830a1cc (v0.66.0). "Outside host limits" is read from the inspect fields `within_host_limits` and `limits_error` (same section, desktop step 1).

## memory-ceiling-max-4096-mib
Plugin memory ceilings accept only 1 to 4096 MiB because the runtime uses Wasm32, while fuel, host-call and deadline ceilings accept positive integers up to 18446744073709551615.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], paragraph beginning "Fuel, host calls and deadline milliseconds"
    > Fuel, host calls and deadline milliseconds accept positive integers through 18446744073709551615.
    > Memory accepts 1..4096 MiB because
    > this runtime uses Wasm32.
- conditions: SolidCraft commit 7830a1cc (v0.66.0).

## guest-deadline-pauses-during-host-work
The guest compute deadline is paused while the host does native work for a plugin's call.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], paragraph beginning "Fuel, host calls and deadline milliseconds"
    > The guest compute deadline pauses during native host work.
- conditions: SolidCraft commit 7830a1cc (v0.66.0).

## desktop-result-dropped-on-change
On the desktop a plugin call computes on a worker, and its result is not adopted if the user stops it or the design, selection, context, disabled-plugin preferences or resource ceilings change before it finishes.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "GUI behavior and current boundaries", first paragraph
    > Desktop plugin calls compute on a worker. Stop, a changed design/selection/context,
    > or changed disabled-plugin preferences or resource ceilings prevent the pending result from
    > being adopted.
- conditions: SolidCraft commit 7830a1cc (v0.66.0), desktop app.

## wit-0x-minor-may-break
The plugin WIT package at SolidCraft commit 7830a1cc is `craft:plugin@0.2.0`, and while its version is 0.x a minor version may break the one before it; 0.2 added the `plugin-error.unsupported` variant.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], line 1 and header comment (lines 23-26)
    > package craft:plugin@0.2.0; [...]
    > While the version is [...]
    > 0.x, a minor version may break the one before it. 0.2 added `plugin-error.unsupported`.
- conditions: SolidCraft v0.66.0, commit 7830a1cc, read 2026-12-17.

## host-runs-wit-0-1-components
A SolidCraft host at 7830a1cc still runs plugins built against the 0.1 WIT: it reads which version a component targets from the component's imports and exports.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], header comment (lines 24-26)
    > A host [...]
    > still runs plugins built against 0.1 (`../wit-0.1/plugin.wit`): it reads the version from the [...]
    > component's imports and exports
- conditions: commit 7830a1cc; how long 0.1 stays supported is not stated. The same header also ties versions to manifest capabilities (`commands@0.2`, `formats@0.2`), so the component is not the only place a version appears.

## capability-to-world-map
Each manifest capability selects a world to build against: `commands@0.2` the `command-plugin` world, `formats@0.2` the `importer-plugin` world for an import slot and the `exporter-plugin` world for an export slot, `ui@0.1` the `panel-plugin` world, and `screen@0.1` the `screen-plugin` world.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], header comment (lines 5-8, 17, 21)
    > An import slot is world `importer-plugin` [...]
    > an export slot is world [...]
    > `exporter-plugin` [...]
    > `ui@0.1`: ui and ui-provider (world `panel-plugin`). [...]
    > `screen@0.1`: world `screen-plugin`
- conditions: commit 7830a1cc.

## command-plugin-imports-and-export
The `command-plugin` world imports forms, commands, user-storage, design-state, log, control, files, clock and storage, and exports one function, `entry.execute(entry, params)`, which receives the manifest entry's name and its parameters as a JSON string and returns JSON or a `plugin-error`.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `entry` and world `command-plugin` (lines 141-144, 198-209)
    > execute: func(entry: string, params: json) -> result<json, plugin-error>;
- conditions: commit 7830a1cc. Some of these imports (forms, user-storage, design-state, storage) also need their own capability in the manifest.

## app-commands-are-json-data
A plugin runs the app's commands through `commands.run(command, args)`, with the command named by a string and arguments and result as JSON strings; the WIT names no app type, and the command surface is the same one the app's MCP clients get.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], header comment (line 27) and interface `commands` (lines 67-71)
    > App commands and their schemas are data; this world never names app types. [...]
    > The app's command surface: the same commands, inputs and results its MCP clients get. [...]
    > run: func(command: string, args: json) -> result<json, plugin-error>;
- conditions: commit 7830a1cc. Which commands exist is not in this file. It is not the only way to the host: the same file has other host interfaces (storage, forms, design-state, files, ui; source and design for importers, whose world imports no commands).

## importer-world-has-no-commands-2
The `importer-plugin` world imports no `commands` and no `files`: an importer reads its input only through `source` and writes its result only through `design.write`, as SolidCraft design-file bytes, at most 1 MiB per call.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `design` and world `importer-plugin` (lines 160-164, 210-218)
    > Where an importer writes its result: a SolidCraft design file, in order, at most 1 MiB per call.
- conditions: commit 7830a1cc. `importer-with-folders` adds `folders`; `importer-plugin-with-storage` adds `user-storage`.

## importer-returns-loss-report
An importer's export `importer.import-file(entry, file, options)` returns, on success, a JSON loss report of what could not be carried over, not the design; the design itself goes out through `design.write`.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `importer` (lines 182-188)
    > The design goes to `design.write`; the [...]
    > result is the loss report: what could not be carried over, as JSON.
- conditions: commit 7830a1cc. The loss report's schema is not in this file.

## importer-sibling-files-need-input-folder-2
An importer reads the file being imported with `source.read("", offset, len)` in chunks of at most 1 MiB; reading any other file (an assembly's parts) uses a path relative to that file's folder and needs the `input_folder` permission, and `source.resolve` finds a file whose name matches ignoring case.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `source` (lines 150-158)
    > `path` "" is the [...]
    > file being imported. Any other path is relative to that file's folder and needs the [...]
    > `input_folder` permission: an assembly reads its parts this way. [...]
    > else the one file whose name [...]
    > matches it ignoring case
- conditions: commit 7830a1cc.

## exporter-world-and-limits
The `exporter-plugin` world imports commands, log, control and clock and exports `formats-provider.export-file(slot, options)`, which returns the whole file as bytes (at most 256 MiB); the plugin reads the design only through the read-only commands its manifest lists, and the app writes the file to the user's chosen path only when the whole call succeeds.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `formats-provider` (lines 189-197) and world `exporter-plugin` (lines 253-259)
    > The plugin reads the design through `commands`, which runs only the read-only commands [...]
    > its manifest lists. It returns the file's bytes (at most 256 MiB); the app writes them to [...]
    > the path the user chose, and only when the whole call succeeds.
- conditions: commit 7830a1cc.

## screen-world-imports-only-log-source
The `screen-plugin` world imports only `log` and `source` (no commands, control, clock or files) and exports `screen-provider` with `start(file)` and `tick(now-ms, input)`; `tick` returns an RGBA frame (4 bytes per pixel, straight alpha, rows top to bottom) or none to keep the last one.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `screen-provider` (lines 463-497) and world `screen-plugin` (lines 499-503)
    > One picture: `width` x `height` pixels, rows top to bottom, 4 bytes each (red, green, blue, [...]
    > alpha; straight alpha). At most the manifest's size. [...]
    > tick: func(now-ms: u64, input: list<input>) -> result<option<frame>, plugin-error>;
- conditions: commit 7830a1cc.

## screen-tick-rate-and-escape
The host calls a screen's `tick` at the rate declared in the manifest's `runtime.screen`, at most 60 a second, pauses it while the screen is hidden, minimised or paused, and never sends Escape, which it keeps to take the focus back.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], comments before `screen-provider` and on `input` (lines 458-462, 478-479)
    > `start` once, then `tick` at the declared rate (at most 60 a [...]
    > second), paused while the screen is hidden, minimised or paused by the user. [...]
    > Escape is the [...]
    > host's: it takes the focus back and is never sent.
- conditions: commit 7830a1cc.

## panel-plugin-is-command-plugin-plus-ui
The `panel-plugin` world includes the whole `command-plugin` world, so a panel plugin is a command plugin that also imports `ui` and exports `ui-provider` (describe, on-event, on-enter, on-exit) besides `entry`.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], world `panel-plugin` (lines 421-425)
    > world panel-plugin { [...]
    > include command-plugin;
- conditions: commit 7830a1cc.

## ui-provider-on-enter-never-called
`ui-provider.on-enter` and `on-exit` are reserved and never called by the host, although a panel plugin must still export them to satisfy its world; a workspace's enter and exit hooks are instead `read` command entries named in its `workspace-spec`, run with input `{"workspace": id}`, a 1 s deadline and no file writes.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc. "Must still export them" is our reading of WIT world semantics (an exported interface is exported whole), not stated by the source.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], `workspace-spec` (lines 373-377) and interface `ui-provider` (lines 414-417)
    > with [...]
    > the input `{"workspace": id}` (the entry's input schema must accept it), a 1 s deadline, [...]
    > no file writes [...]
    > Reserved; the host does not call these. A workspace's hooks are the `read` command entries named [...]
    > by `on-enter` and `on-exit` in its `workspace-spec`.
- conditions: commit 7830a1cc.

## ui-layout-flat-host-drawn
Plugin panels are drawn by the host from a declared layout: a plugin ships no UI code, the layout is a flat list of nodes whose children are indexes into it (WIT has no recursive types), and colours are given as roles, never RGB.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interfaces `types` and `ui` (lines 48-49, 261, 267-268)
    > Colour roles. Plugins never send RGB. [...]
    > Panels and workspaces. Host-drawn; a plugin ships no UI code. [...]
    > Layouts are flat: nodes refer to children by index. WIT has no [...]
    > recursive types
- conditions: commit 7830a1cc.

## panel-data-in-mm-and-degrees
Panel data is addressed by slash paths such as `/tools/3/dia`, stored values are always in millimetres and degrees, and table columns with a unit are shown in the user's units by the host.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], `datum` and `column` (lines 41-42, 294-295)
    > Stored values are always mm and degrees. [...]
    > "length", "angle" and so on; shown in the user's units.
- conditions: commit 7830a1cc.

## command-with-folders-lacks-newer-imports
The `command-with-folders` world keeps only commands, log, control, files, clock and folders and exports `entry`: it lacks forms, user-storage, design-state and storage, so a command plugin that needs folders and any of those must compose a world of its own.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc. "Must compose a world of its own" is our inference from the world's import list and its comment.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], world `command-with-folders` (lines 238-247)
    > Keep this world's original imports: design-state is optional and belongs to command-plugin.
- conditions: commit 7830a1cc.

## folders-capability-read-only
The `folders@0.1` capability gives read-only access, chunked by offset and length, to directory fields of the input whose top-level property key is the grant; there is no write operation, and the capability is not listed in the file's header list of capabilities.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `folders` (lines 226-234) and header comment (lines 3-23)
    > Optional read-only access to annotated directory fields (capability folders@0.1). [...]
    > The grant is the top-level property key. [...]
    > There is no write operation.
- conditions: commit 7830a1cc.

## unsupported-vs-invalid-input-2
`plugin-error.unsupported(text)` is for input that is valid but that this plugin does not handle (a file with no solids, a newer file version, an unconverted feature, an option value it does not offer), with the text in the user's words; `invalid-input` is for input that is broken.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], `plugin-error` (lines 60-64)
    > The input is valid, but this plugin does not handle it [...]
    > The text says what it does not support, in the [...]
    > user's words. Use `invalid-input` for input that is broken.
- conditions: `unsupported` exists from WIT 0.2; for 0.1 components the host shows `invalid-input` as before.

## control-usage-free-observation
`control.usage()` returns the run's effective fuel, host-call and deadline budgets and what has been used; calling it (like `cancelled()`) does not use up the host-call budget, and elapsed time counts guest execution only.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `control` (lines 101-115)
    > Current effective budgets; elapsed time counts guest execution only. [...]
    > Like cancelled, this observation does not consume the host-call budget.
- conditions: commit 7830a1cc. A component built before `usage` was added may import a `control` instance with only progress and cancelled.

## storage-bytes-and-cache-files
With `storage@0.1` a plugin keeps files in the open design as bytes, never text: `put-blob` writes only the running plugin's own files and is part of the run's one undo step, a file written with `cache` may be dropped by a save, and a plugin's files and main document are read in chunks of at most 1 MiB, by plugin name; the comment says anyone reads them, but inside a run `get-blob` reads only the running plugin's own.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `storage` (lines 124-139)
    > a cache file is one the plugin can make again, which [...]
    > a save may drop. Only the plugin's own run writes its files; anyone reads them. [...]
    > Part of the run's one undo step.
    > [...] `plugin`: whose file, the running plugin's own when left out (inside a run, only its own).
- conditions: commit 7830a1cc. Who may read another plugin's files outside a run is not said beyond "anyone reads them" (line 126).

## user-storage-limits
`user-storage` keeps per-user JSON settings for the calling plugin outside designs: keys are 1 to 128 bytes, at most 128 keys and 64 KiB of compact JSON in all, writes need a non-read entry, add no undo step, and from an importer are published only after the app accepts the imported design.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `user-storage` (lines 77-87)
    > At most 128 keys and 64 KiB for the compact JSON map; set accepts up to 1 MiB of JSON text. [...]
    > Writes require a non-read entry and are published on success (for importers, after the app [...]
    > accepts the design); they do not edit a design or add an undo step.
- conditions: commit 7830a1cc.

## design-state-token-opaque
`design-state.get-token()` (capability `design@0.1`) returns JSON `{document_id, revision}` or null when no document is open; both fields are opaque ASCII of at most 128 characters, to be compared only for equality.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `design-state` (lines 88-94)
    > Both fields are opaque printable ASCII, bounded to 128 characters; compare them for equality.
- conditions: commit 7830a1cc.

## dialog-provider-two-reply-shapes
`dialog-provider.update-fields(entry, values)` serves two callers with different reply shapes: a command's `dialog_hook` entry gets the form values and returns per-field patches (visible, enabled, choices, default, value, hint), while a file-aware importer gets `{values, file}` and returns `{fields: {...}}` with title, description, default and enum or oneOf per declared field; the host validates the whole reply before applying it.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `dialog-provider` (lines 432-439)
    > The host validates the entire reply before applying it. [...]
    > A file-aware importer receives {values, file} and returns {fields: {declared-field: {title?, description?, default?, enum?/oneOf?}}}.
- conditions: commit 7830a1cc. Worlds: `command-dialog-plugin`, `importer-dialog-plugin`, `panel-dialog-plugin`, `dialog-plugin`.

## command-plugin-manifest-shape
A minimal Rust command plugin's `plugin.json` (as the community template ships it) declares the capability `commands@0.2` and, under `runtime`, the `module` file, the `commands` it may run, its `entries` (each with a `name`, an `effect` and a JSON-Schema `input_schema` that becomes its form) and `limits` of fuel, memory and deadline.
- status: checked
- basis: One community template's manifest, a working starting point by its author; not the vendor's statement of which fields are required.
  - [[sources/alpdmr-plugin-template-8eda628]], plugin.json
    > "capabilities": ["commands@0.2"],
    > [...] "limits": {"fuel": 1000000000, "memory_mib": 32, "deadline_ms": 5000}
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Make it yours" table
    > The manifest: id, name, version, the commands the plugin may run, and its entries with their forms.
- conditions: Template at commit 8eda628, built against SolidCraft 0.55.0's WIT, `min_host_version` 0.50.0; entry `effect` is `edit`; captured 2026-12-17.

## plugin-id-format
A plugin's `id` is up to 64 lowercase letters, digits and `-`, not starting or ending with `-`.
- status: checked
- basis: The template author's README, second-hand on a host rule; not checked against the vendor's docs or code.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Start your plugin", step 2
    > up to 64 lowercase letters, digits and `-`, not starting or ending
    > with `-`, such as `gear-maker`
- conditions: As the README states it at commit 8eda628 (SolidCraft 0.50.0-0.55.0).

## run-commands-must-be-listed
Every SolidCraft command a plugin runs through `commands::run` must be listed in its manifest under `runtime.commands`.
- status: checked
- basis: The template author says so twice (code comment and README); second-hand on a host rule, and no failure message is shown.
  - [[sources/alpdmr-plugin-template-8eda628]], src/lib.rs, comment in the `block` arm
    > Every command
    > // a plugin runs must be listed in plugin.json under `runtime.commands`.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Make it yours", "To add an entry" step 2
    > List every SolidCraft command it runs in `runtime.commands`.
- conditions: Capability `commands@0.2`, world `command-plugin`; template at 8eda628.

## execute-receives-entry-and-form-json
A command plugin exports one function, `execute(entry, params)`: SolidCraft calls it with the entry's name from `plugin.json` and the form's values as a JSON string, and the plugin returns a JSON string or a `plugin-error`.
- status: checked
- basis: First-hand only for the guest side: the template's code implements one `Guest` method, `execute(String, String) -> Result<String, PluginError>`, from bindings generated off its copy of the WIT, which we have not stored. That SolidCraft calls it with the entry's name and the form's values as JSON, and that this is the whole export of every command plugin, rests on the template author's doc comment and that unstored WIT: second-hand on the host.
  - [[sources/alpdmr-plugin-template-8eda628]], src/lib.rs, module comment and `impl Guest for Plugin`
    > SolidCraft calls `execute` with an entry's name, from plugin.json, and the
    > //! values of its form as JSON.
    > [...] fn execute(entry: String, params: String) -> Result<String, PluginError> {
- conditions: Rust with wit-bindgen 0.63, world `command-plugin` of WIT package `craft:plugin@0.2.0` copied from SolidCraft 0.55.0; template at 8eda628.

## entry-button-in-model-tab
Every entry gets a button in the Model tab's Plugins group, and an entry's `slots` (for example `{"kind": "ribbon", "name": "Surface"}`) add a button in another ribbon tab.
- status: checked
- basis: The template author's README, second-hand on host behaviour.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Make it yours", after "To add an entry"
    > Every entry gets a button in the Model tab's **Plugins** group. To give it a button in another
    > tab too, such as Surface, add `"slots": [{"kind": "ribbon", "name": "Surface"}]` to the entry.
- conditions: As the README states it at commit 8eda628 (SolidCraft 0.50.0-0.55.0).

## min-host-version-refuses-older-hosts
Raising `min_host_version` in `plugin.json` makes older SolidCraft versions refuse the plugin instead of failing on it.
- status: checked
- basis: The template author's README, second-hand on host behaviour; not observed.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Newer SolidCraft versions", step 2
    > Raise `min_host_version` in `plugin.json`, so older SolidCraft versions refuse the plugin
    > instead of failing on it.
- conditions: As the README states it at commit 8eda628.

## runtime-commands-lists-every-call
Teardrop Holes 1.1.0 lists in `runtime.commands` exactly the 13 host commands its code calls, each fully qualified (e.g. `sketch.constraint.tangent`), read commands such as `inspect.measure` and `model.faces` included.
- status: checked
- basis: One community plugin's shipped manifest compared by us with the `run(...)` calls in its own code; first-hand for this plugin. It shows what this author declared, not that the host refuses an undeclared command.
  - [[sources/teardrop-holes-314b7d0]], `package/plugin.json`, `runtime.commands`; `lib.rs`, every `run("<command>", ...)` call (functions `update_fields`, `convert`, `picked_face`, `cut`, `exit_point`, `face_at`)
    > "commands": [ "inspect.classify_points", "inspect.measure", "model.faces", "sketch.arc.three_point", "sketch.constraint.equal", "sketch.constraint.horizontal", "sketch.constraint.tangent", "sketch.create", "sketch.dimension", "sketch.finish", "sketch.line", "sketch.solve", "solid.extrude" ]
- conditions: Teardrop Holes 1.1.0, commit 314b7d0, `min_host_version` 0.53.0, capability `commands@0.2`. Captured 2026-12-17.

## command-dialog-world-one-struct
Teardrop, a Rust command plugin with a dialog hook, is generated with `wit_bindgen::generate!` for the world `command-dialog-plugin` and implements both `entry::Guest` (`execute`) and `dialog_provider::Guest` (`update_fields`) on one exported struct, with `dialog@0.1` beside `commands@0.2` in the manifest's `capabilities`.
- status: checked
- basis: One community plugin's code and manifest, first-hand for what it ships; one author's way, not shown to be the only one.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, top of file (the `generate!` line and the two `impl ... Guest for Plugin` blocks); `package/plugin.json`, `capabilities`
    > "capabilities": ["commands@0.2", "dialog@0.1"], [...] wit_bindgen::generate!({ path: "wit", world: "command-dialog-plugin" });
- conditions: craft:plugin@0.2.0 WIT from SolidCraft 0.53.0, wit-bindgen 0.63. Captured 2026-12-17.

## dialog-hook-reads-model-for-patch
Teardrop's dialog hook reads the face picks from the field values, calls the read command `model.faces` once per picked body, and returns a patch `{"diameter": {"value": d, "hint": ...}}` for one picked hole diameter, a hint alone for several, and `{}` when no picked face is a cylinder.
- status: checked
- basis: One community plugin's code, first-hand for what its hook does; whether the host applies the `value` is not shown here.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `update_fields`
    > [] => json!({}),
- conditions: `dialog@0.1`, entry `"dialog_hook": true`, SolidCraft 0.53.0. Captured 2026-12-17.

## dialog-hook-accepts-wrapped-values
Teardrop's dialog hook takes its input as the field values themselves, or as their `values` member when the input has no `faces` key and has a `values` key: the author guards against two input shapes.
- status: checked
- basis: One community plugin's code; first-hand for the guard. It does not show which shape the host sends to a command entry's hook, nor that the wrapped shape ever arrives.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `update_fields`, second line
    > let values = if values.get("faces").is_none() && values.get("values").is_some() { &values["values"] } else { &values };
- conditions: `dialog@0.1`, SolidCraft 0.53.0. Captured 2026-12-17.

## face-pick-reference-shape
A face pick reaches Teardrop as an object with `type`, `body`, `point` and, from the viewport, `index`; the plugin resolves it through `model.faces` by `index`, and a pick with no `index` (its test cases and scripts) by classifying `point` with `inspect.classify_points` and matching the face `name` returned.
- status: checked
- basis: One community plugin's code and its test cases, first-hand; the statement that viewport picks carry `index` is the author's comment.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `picked_face` and `face_at`; tests `teardrop-through.json` (no index) and `new-hole-mesh-pick.json` (with index)
    > A viewport pick names the face by its index; its [...] point lies on the drawn mesh, a little off a curved face, so the index decides. A pick without an [...] index (from a script) is found by its point, which must then lie on the exact face.
- conditions: selection field `{"version": 1, "accept": ["face"]}`, SolidCraft 0.53.0. Captured 2026-12-17.

## model-faces-reply-fields
As Teardrop reads it, `model.faces {"body": ...}` replies `{"faces": [...]}`, each face with `index`, `name`, `surface_type` (`"plane"`, `"cylinder"`, ...), `centroid` and `area`, plus `plane_normal` for a plane and `cylinder.radius`, `cylinder.axis`, `cylinder.origin` for a cylinder.
- status: checked
- basis: Inferred from the fields one community plugin's code reads; first-hand for the code, not a statement of the full reply (other fields may exist).
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `picked_face`, `convert`, `axis_line` and the `Some("plane")` branch of `teardrop`
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## open-sketch-implicit-target
In Teardrop, the sketch commands after `sketch.create` (`sketch.arc.three_point`, `sketch.line`, `sketch.dimension`, `sketch.constraint.*`, `sketch.solve`, `sketch.finish`) name no sketch: they act on the sketch just created, and only `solid.extrude` takes the sketch id that `sketch.create` returned.
- status: checked
- basis: One community plugin's code, first-hand; it shows the calls the author makes, not the host's documented rule.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `cut`
    > let sketch = run("sketch.create", json!({"plane": {"origin": origin, "x_dir": x, "y_dir": y}}))?; [...] let mut extrude = json!({"sketch": id, "operation": "cut", "targets": [body], "name": "Teardrop hole"});
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## sketch-solve-reports-dof
`sketch.solve {}` replies with a `dof` count, which Teardrop uses to report in its result whether every sketch it made was fully defined.
- status: checked
- basis: One community plugin's code; first-hand for the use, and its test cases assert `fully_defined: true`.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `cut` (`solved["dof"]`) and the end of `teardrop`
    > let fully_defined = made.iter().all(|f| f.get("dof").is_none_or(|d| d == 0));
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## extrude-cut-arguments
Teardrop's `solid.extrude` cut takes `sketch`, `operation: "cut"`, `targets` and `name`, and one end condition: `distance`, `through_all: true`, `through_all` with `direction: "symmetric"`, or `to` (a point) with `extend_to_face: true`.
- status: checked
- basis: One community plugin's code, first-hand for the arguments it sends; its test cases cover each end condition.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `cut`, the `match end` block
    > extrude["to"] = json!(p); extrude["extend_to_face"] = json!(true);
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## one-run-one-undo-step
According to its README, one run of Teardrop is one undo step however many holes it cuts, and each hole appears in the timeline as a sketch and a cut named "Teardrop hole".
- status: checked
- basis: The plugin author's README, describing the host's behaviour with this plugin; not observed by us.
  - [[sources/teardrop-holes-314b7d0]], `README.md`, section "Use"
    > One run is one undo step; each hole is a sketch and a cut named "Teardrop hole" in the timeline.
- conditions: `"effect": "edit"` entry, SolidCraft 0.53. Captured 2026-12-17.

## ribbon-slot-model
Teardrop places its entry with `"slots": [{"kind": "ribbon", "name": "Model"}]`, and its README tells users to start it from Model › Plugins › Teardrop Holes.
- status: checked
- basis: One community plugin's manifest and README, first-hand for the declaration; the menu path is the author's statement.
  - [[sources/teardrop-holes-314b7d0]], `package/plugin.json`, `entries[0].slots`; `README.md`, section "Use"
    > "slots": [{"kind": "ribbon", "name": "Model"}] [...] **Model › Plugins › Teardrop Holes**
- conditions: SolidCraft 0.53. Captured 2026-12-17.

## input-schema-extensions-used
Teardrop's input schema uses `x-solidcraft-field-order: "declared"`, `x-solidcraft-selection` on the face array, `x-solidcraft-visible-when` with `{"field", "eq"}` to show a field only for one value of another, `unit` (`"mm"`, `"deg"`), and `oneOf` lists of `{const, title, description}` for choices.
- status: checked
- basis: One community plugin's shipped manifest, first-hand; it shows the extensions this author relied on, not the full set.
  - [[sources/teardrop-holes-314b7d0]], `package/plugin.json`, `entries[0].input_schema`
    > "x-solidcraft-visible-when": {"field": "shape", "eq": "truncated"}
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## custom-world-for-entry-panel-and-dialog
To export `entry`, `ui-provider` and `dialog-provider` from one component, Gridfinity appends a world of its own to the vendored WIT, because none of that WIT's predefined worlds exports all three.
- status: checked
- basis: One community plugin's code, first-hand for what it builds against. The WIT around the appended world is SolidCraft's, repeated; that no predefined world combines the three is read from that copy, not from the docs.
  - [[sources/gridfinity-658edf9]], `plugin/wit/plugin.wit`, worlds `panel-plugin`, `command-dialog-plugin` and the appended `world gridfinity` at the end; `plugin/src/lib.rs` lines 16-17 (`generate!` with `world: "gridfinity"`)
    > // Gridfinity: entries, its own forms filled in, and a docked panel.
    > world gridfinity {
- conditions: WIT package `craft:plugin@0.2.0` as vendored in Gridfinity 1.7.6 (commit 658edf9), host 0.53.0. The world imports only commands, log, control and ui (not files, clock or storage). Captured 2026-12-17.

## storage-used-through-commands
Gridfinity declares the `storage@0.1` capability but imports no `storage` WIT interface: it reads and writes its per-design data only through the `storage.get` and `storage.patch` host commands, which it lists in `runtime.commands`.
- status: checked
- basis: One community plugin's code and manifest, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin.json` `capabilities` and `runtime.commands`; `plugin/wit/plugin.wit`, `world gridfinity`; `plugin/src/lib.rs` lines 1433-2179 (`host("storage.get", ...)`, `host("storage.patch", ...)`)
    > "capabilities": ["commands@0.2", "dialog@0.1", "storage@0.1", "ui@0.1"],
- conditions: Gridfinity 1.7.6, host 0.53.0, 2026-12-17. Shows the command route works for this author; does not show whether the `storage` interface would also have worked.

## storage-patch-merges
`storage.patch` merges the patch into the stored document, and a key set to `null` removes it, so replacing a stored item needs the old key nulled first or its old fields stay beside the new ones.
- status: checked
- basis: The author's comment on a bug they hit (#20) and the code that follows it; first-hand by the author, not checked by us.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1813-1826 (in `build`), and `panel_delete`
    > A patch merges into what is stored, so the part it replaces goes first: merged, the
- conditions: SolidCraft 0.53.0 era, Gridfinity 1.7.6. Patch shape used: `{"patch": {"items": {"<name>": null}}}`.

## host-call-budget-includes-control-calls
By Gridfinity's account, a plugin run may make 256 host calls, and `control::progress` and `control::cancelled` count against that budget like commands do.
- status: checked
- basis: The author's code comments and a counter they keep; their statement, not observed by us. The 256 figure is also in the README.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1447-1457 (`CALLS`, `calls_left`) and 1779-1788 (in `build`)
    > Host calls made in this run: SolidCraft allows 256, progress and cancel checks included.
  - [[sources/gridfinity-658edf9]], README.md, "Limits"
    > SolidCraft gives a plugin run 256 commands.
- conditions: Host 0.53.0, Gridfinity 1.7.6, 2026-12-17. The plugin checks progress and cancel only every 16 commands to save calls.

## host-time-not-counted-since-0-51
Since SolidCraft 0.51, by the author's report, the time the host spends executing the plugin's commands no longer counts against the run's 30-second deadline; before that it did, and a command on a large body cost seconds.
- status: checked
- basis: The author's report in the README, with an older code comment that records the earlier behaviour; first-hand observation by the author, not checked by us.
  - [[sources/gridfinity-658edf9]], README.md, "Limits"
    > Since SolidCraft 0.51 the time SolidCraft itself spends
    > (joining the cells, most of it) no longer counts against the plugin's 30 seconds
  - [[sources/gridfinity-658edf9]], `plugin/src/plate.rs` lines 1-9 (header comment, written for an earlier host)
    > one), and the whole run must finish in 30 s
- conditions: Change dated to SolidCraft 0.51; README written for 0.53.0 (2026-12-17). The manifest asks `deadline_ms: 30000`.

## long-job-entry
An entry declared with `"job": true` runs as a long job: by the author's account it may take up to ten minutes, shows progress, can be cancelled leaving the design as it was, and is not held to the 256-host-call budget.
- status: checked
- basis: Manifest (first-hand) plus the author's README and a code comment for the behaviour; not observed by us.
  - [[sources/gridfinity-658edf9]], `plugin.json`, entry `drawer` (`"job": true`)
  - [[sources/gridfinity-658edf9]], README.md, drawer baseplate section
    > It runs as a long job (SolidCraft 0.48): it may take up to ten minutes, shows its progress at
    > the bottom right of the view, and its red X cancels it and leaves the design as it was.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1751-1758
    > is a long job, with no such limit)
- conditions: Long jobs since SolidCraft 0.48; Gridfinity 1.7.6 on 0.53.0.

## long-job-form-has-no-preview
A long-job entry's form shows no live preview.
- status: checked
- basis: The author's README statement; not observed by us.
  - [[sources/gridfinity-658edf9]], README.md, drawer baseplate section
    > Like any
    > long job its form has no preview.
- conditions: SolidCraft 0.48 to 0.53, per Gridfinity 1.7.6's README (2026-12-17).

## plugin-preview-command
A run can ask the host whether it is a dialog's live preview with the `plugin.preview` command (reply `preview: true`), which Gridfinity lists in `runtime.commands`.
- status: checked
- basis: One community plugin's code, first-hand for how it calls it; the version comes from its comment.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` line 1730 (in `build`) and lines 1252-1253 (`preview_params` doc comment)
    > What a dialog's live preview builds (SolidCraft 0.52 tells a run it is one)
- conditions: SolidCraft 0.52 and later; Gridfinity 1.7.6, 2026-12-17.

## read-entry-command-restrictions
In a `read`-effect entry, `model.body_features` is refused while `body.print_faces` is allowed, so Gridfinity lists the design's bodies with `body.print_faces` there.
- status: checked
- basis: The author's code comment; their observation, not checked by us.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1878-1883 (`body_names`)
    > and is allowed in read entries (model.body_features is not), and its reply stays small.
- conditions: SolidCraft 0.53.0, Gridfinity 1.7.6, 2026-12-17.

## select-set-needs-edit-effect
SolidCraft counts `select.set` as an edit, so an entry that only selects bodies must be declared with `"effect": "edit"`.
- status: checked
- basis: The author's code comment, and the manifest declaring `panel-show` as edit; their observation, not checked by us.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1932-1934 (`panel_show`); `plugin.json` entry `panel-show`
    > An edit entry: SolidCraft counts select.set as one, though it changes nothing in the design.
- conditions: SolidCraft 0.53.0, Gridfinity 1.7.6, 2026-12-17.

## listener-fuel-too-small-for-panel-refresh
A design listener gets 1,000,000 fuel in SolidCraft 0.53, which Gridfinity found too little to refresh its panel, so the panel refreshes only through an explicit entry (a Refresh button and after its own actions).
- status: checked
- basis: The author's code comment; their observation, not checked by us.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1889-1893 (`panel_refresh` doc comment)
    > 1,000,000 fuel, and describing the panel before each call takes more than that.)
- conditions: SolidCraft 0.53.0. The plugin's own runs ask `fuel: 2000000000`. Gridfinity 1.7.6, 2026-12-17.

## panel-buttons-get-picked-row-from-0-53
From SolidCraft 0.53, a panel toolbar button's event carries the row picked in the panel's table (`row`), which Gridfinity's Select and Delete buttons need; on 0.52 they could not know it.
- status: checked
- basis: The author's README status note and the code reading `event["row"]`; first-hand by the author.
  - [[sources/gridfinity-658edf9]], README.md, status note
    > row picked in its table, which 0.53 sends
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs`, `picked_part`
- conditions: SolidCraft 0.53.0 (and the reason Gridfinity 1.7.6 requires it), 2026-12-17.

## panel-cannot-open-plugin-forms
As of Gridfinity 1.7.6 on SolidCraft 0.53, a panel button cannot open one of the plugin's own forms, so editing a part still goes through the ribbon entry (upstream issue #21538).
- status: checked
- basis: The author's README; their statement. The vendored WIT describes a `forms@0.1` capability with `forms.open`, which Gridfinity does not declare, so the statement may be about what the author had, not about what the host offers.
  - [[sources/gridfinity-658edf9]], README.md, "The Gridfinity panel", last paragraph
    > A panel can't open the plugin's own forms or tell its buttons which row is picked yet
  - [[sources/gridfinity-658edf9]], `plugin/wit/plugin.wit`, capability list at the top (`forms@0.1`)
- conditions: SolidCraft 0.53.0, 2026-12-17. The README sentence also says buttons are not told the row, which its own status note says 0.53 does: the paragraph is partly stale.

## panel-error-undoes-the-run
An entry run from a panel that returns an error has its changes undone, so Gridfinity's Layout entries report failure in a panel text field and return success.
- status: checked
- basis: The author's code comment; their understanding, not checked by us.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1953-1962 (`layout`)
    > What it did, or why not, shows in the Result field: an error would undo that too.
- conditions: SolidCraft 0.53.0, Gridfinity 1.7.6, 2026-12-17.

## duplicate-body-name-gets-unstable-auto-name
A body created with a name already in the design gets an automatic name (such as "Body2") that SolidCraft does not keep when it rebuilds, so the features made for it lose their target; Gridfinity picks a free name before running its plan.
- status: checked
- basis: The author's code comment and the code that avoids it; their observation, not checked by us.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1734-1750 (in `build`)
    > ("Body2") that SolidCraft doesn't keep when it rebuilds, and the features made for
- conditions: SolidCraft 0.53.0, Gridfinity 1.7.6, 2026-12-17.

## script-params-validated-against-schema
Gridfinity's README says SolidCraft checks a script's settings against the entries' forms, and that the plugin's older short forms and field names are no longer accepted from scripts; it does not say whether the host's schema check in `plugin.run` or the plugin itself refuses the old names.
- status: checked
- basis: The author's README statement about their own entries; not checked by us.
  - [[sources/gridfinity-658edf9]], README.md, after the parameter table in "Run from a script"
    > SolidCraft checks a script's settings against the forms, so use the names and choices above. [...] The older short forms (`"full"`, `"half"`, `"custom"`, `"open"`, and the names `magnets`, `screws`, `name` and `origin: [x, y]`) are no longer accepted from scripts;
- conditions: SolidCraft 0.53.0 era, Gridfinity 1.7.6 (2026-12-17). The README adds that the old names are still read from settings stored in saved parts.

## plugin-run-needs-inspect-approval-hash
To run an entry from a script, `plugin.run` needs the `approval` hash that `plugin.inspect` returns for the package path.
- status: checked
- basis: The author's README and example scripts; first-hand by the author.
  - [[sources/gridfinity-658edf9]], README.md, "Run from a script"
    > SolidCraft runs plugin code only when you ask: inspect the package to get its approval hash, then
    > run an entry with that hash
- conditions: SolidCraft 0.53.0 era, 2026-12-17.

## entries-exposed-as-assistant-tools
From SolidCraft 0.45, the assistant chat and MCP clients see a plugin's entries as tools named `<plugin id>.<entry>`, and the assistant asks before each run.
- status: checked
- basis: The author's README; their observation for this plugin's entries, not checked by us.
  - [[sources/gridfinity-658edf9]], README.md, after "Edit bin"
    > In SolidCraft 0.45 the assistant chat and MCP clients see the plugin's entries as tools
    > (`gridfinity.bin`, `gridfinity.baseplate`, `gridfinity.drawer`, `gridfinity.edit`)
- conditions: SolidCraft 0.45 and later. Whether panel-only entries are exposed too is not said.

## workspace-needs-restart-after-install
A plugin's workspace appears in the workspace switcher only after SolidCraft is restarted following an install or update.
- status: checked
- basis: The author's README instruction; their observation, not checked by us.
  - [[sources/gridfinity-658edf9]], README.md, "The Gridfinity workspace"
    > after installing or updating the plugin, restart SolidCraft first
- conditions: Workspaces since SolidCraft 0.51.2 (per `panel.rs` comment); README for 0.53.0, 2026-12-17.

## command-entry-label-refused
A command entry may not carry its own `"label"`: `plugin check` refuses it with "only an import or export slot claims file extensions and has a label" (reported under `runtime.entries.<name>.extensions`). Give a command's button text as its ribbon slot's `label` instead.
- status: draft
- basis: Our own experiment: the error was reported by another thread's run and the fix run by us, first-hand. It contradicts the docs' list of button labels, which names "the entry's own label".
  - [[sources/experiment-voronoi-cutouts-2026-12-17]], Text item 10
- conditions: solidcraft-cli 0.67.0 (upstream 641e72b7), 2026-12-17; the other thread reports the same rule in v0.66.0's source.
