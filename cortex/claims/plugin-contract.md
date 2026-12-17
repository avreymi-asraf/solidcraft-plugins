---
type: claims
---
# Plugin kinds and contract

What the host's contract (WIT worlds, interfaces, manifest capabilities, limits) gives each kind of plugin and refuses it.

## wit-0x-minor-may-break
The plugin WIT package at SolidCraft commit 7830a1cc is `craft:plugin@0.2.0`, and while its version is 0.x a minor version may break the one before it; 0.2 added the `plugin-error.unsupported` variant.
- status: draft
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], line 1 and header comment (lines 23-26)
    > package craft:plugin@0.2.0; [...]
    > While the version is [...]
    > 0.x, a minor version may break the one before it. 0.2 added `plugin-error.unsupported`.
- conditions: SolidCraft v0.66.0, commit 7830a1cc, read 2026-12-17.

## host-runs-wit-0-1-components
A SolidCraft host at 7830a1cc still runs plugins built against the 0.1 WIT: it reads which version a component targets from the component's imports and exports, so a plugin does not declare its WIT version anywhere else in this file's terms.
- status: draft
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc. The second half (no other declaration) is our reading of what the comment omits, not a statement of the source.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], header comment (lines 24-26)
    > A host [...]
    > still runs plugins built against 0.1 (`../wit-0.1/plugin.wit`): it reads the version from the [...]
    > component's imports and exports
- conditions: commit 7830a1cc; how long 0.1 stays supported is not stated.

## capability-to-world-map
Each manifest capability selects a world to build against: `commands@0.2` the `command-plugin` world, `formats@0.2` the `importer-plugin` world for an import slot and the `exporter-plugin` world for an export slot, `ui@0.1` the `panel-plugin` world, and `screen@0.1` the `screen-plugin` world.
- status: draft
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
- status: draft
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `entry` and world `command-plugin` (lines 141-144, 198-209)
    > execute: func(entry: string, params: json) -> result<json, plugin-error>;
- conditions: commit 7830a1cc. Some of these imports (forms, user-storage, design-state, storage) also need their own capability in the manifest.

## app-commands-are-json-data
A plugin reaches the app's features through one function, `commands.run(command, args)`, with the command named by a string and arguments and result as JSON strings; the WIT names no app type, and the command surface is the same one the app's MCP clients get.
- status: draft
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], header comment (line 27) and interface `commands` (lines 67-71)
    > App commands and their schemas are data; this world never names app types. [...]
    > The app's command surface: the same commands, inputs and results its MCP clients get. [...]
    > run: func(command: string, args: json) -> result<json, plugin-error>;
- conditions: commit 7830a1cc. Which commands exist is not in this file.

## importer-world-has-no-commands
The `importer-plugin` world imports no `commands` and no `files`: an importer reads its input only through `source` and writes its result only through `design.write`, as SolidCraft design-file bytes, at most 1 MiB per call.
- status: draft
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `design` and world `importer-plugin` (lines 160-164, 210-218)
    > Where an importer writes its result: a SolidCraft design file, in order, at most 1 MiB per call.
- conditions: commit 7830a1cc. `importer-with-folders` adds `folders`; `importer-plugin-with-storage` adds `user-storage`.

## importer-returns-loss-report
An importer's export `importer.import-file(entry, file, options)` returns, on success, a JSON loss report of what could not be carried over, not the design; the design itself goes out through `design.write`.
- status: draft
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `importer` (lines 182-188)
    > The design goes to `design.write`; the [...]
    > result is the loss report: what could not be carried over, as JSON.
- conditions: commit 7830a1cc. The loss report's schema is not in this file.

## importer-sibling-files-need-input-folder
An importer reads the file being imported with `source.read("", offset, len)` in chunks of at most 1 MiB; reading any other file (an assembly's parts) uses a path relative to that file's folder and needs the `input_folder` permission, and `source.resolve` finds a file whose name matches ignoring case.
- status: draft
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
- status: draft
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `formats-provider` (lines 189-197) and world `exporter-plugin` (lines 253-259)
    > The plugin reads the design through `commands`, which runs only the read-only commands [...]
    > its manifest lists. It returns the file's bytes (at most 256 MiB); the app writes them to [...]
    > the path the user chose, and only when the whole call succeeds.
- conditions: commit 7830a1cc.

## screen-world-imports-only-log-source
The `screen-plugin` world imports only `log` and `source` (no commands, control, clock or files) and exports `screen-provider` with `start(file)` and `tick(now-ms, input)`; `tick` returns an RGBA frame (4 bytes per pixel, straight alpha, rows top to bottom) or none to keep the last one.
- status: draft
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `screen-provider` (lines 463-497) and world `screen-plugin` (lines 499-503)
    > One picture: `width` x `height` pixels, rows top to bottom, 4 bytes each (red, green, blue, [...]
    > alpha; straight alpha). At most the manifest's size. [...]
    > tick: func(now-ms: u64, input: list<input>) -> result<option<frame>, plugin-error>;
- conditions: commit 7830a1cc.

## screen-tick-rate-and-escape
The host calls a screen's `tick` at the rate declared in the manifest's `runtime.screen`, at most 60 a second, pauses it while the screen is hidden, minimised or paused, and never sends Escape, which it keeps to take the focus back.
- status: draft
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], comments before `screen-provider` and on `input` (lines 458-462, 478-479)
    > `start` once, then `tick` at the declared rate (at most 60 a [...]
    > second), paused while the screen is hidden, minimised or paused by the user. [...]
    > Escape is the [...]
    > host's: it takes the focus back and is never sent.
- conditions: commit 7830a1cc.

## panel-plugin-is-command-plugin-plus-ui
The `panel-plugin` world includes the whole `command-plugin` world, so a panel plugin is a command plugin that also imports `ui` and exports `ui-provider` (describe, on-event, on-enter, on-exit) besides `entry`.
- status: draft
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], world `panel-plugin` (lines 421-425)
    > world panel-plugin { [...]
    > include command-plugin;
- conditions: commit 7830a1cc.

## ui-provider-on-enter-never-called
`ui-provider.on-enter` and `on-exit` are reserved and never called by the host, although a panel plugin must still export them to satisfy its world; a workspace's enter and exit hooks are instead `read` command entries named in its `workspace-spec`, run with input `{"workspace": id}`, a 1 s deadline and no file writes.
- status: draft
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
- status: draft
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interfaces `types` and `ui` (lines 48-49, 261, 267-268)
    > Colour roles. Plugins never send RGB. [...]
    > Panels and workspaces. Host-drawn; a plugin ships no UI code. [...]
    > Layouts are flat: nodes refer to children by index. WIT has no [...]
    > recursive types
- conditions: commit 7830a1cc.

## panel-data-in-mm-and-degrees
Panel data is addressed by slash paths such as `/tools/3/dia`, stored values are always in millimetres and degrees, and table columns with a unit are shown in the user's units by the host.
- status: draft
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], `datum` and `column` (lines 41-42, 294-295)
    > Stored values are always mm and degrees. [...]
    > "length", "angle" and so on; shown in the user's units.
- conditions: commit 7830a1cc.

## command-with-folders-lacks-newer-imports
The `command-with-folders` world keeps only commands, log, control, files, clock and folders and exports `entry`: it lacks forms, user-storage, design-state and storage, so a command plugin that needs folders and any of those must compose a world of its own.
- status: draft
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc. "Must compose a world of its own" is our inference from the world's import list and its comment.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], world `command-with-folders` (lines 238-247)
    > Keep this world's original imports: design-state is optional and belongs to command-plugin.
- conditions: commit 7830a1cc.

## folders-capability-read-only
The `folders@0.1` capability gives read-only access, chunked by offset and length, to directory fields of the input whose top-level property key is the grant; there is no write operation, and the capability is not listed in the file's header list of capabilities.
- status: draft
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `folders` (lines 226-234) and header comment (lines 3-23)
    > Optional read-only access to annotated directory fields (capability folders@0.1). [...]
    > The grant is the top-level property key. [...]
    > There is no write operation.
- conditions: commit 7830a1cc.

## unsupported-vs-invalid-input
`plugin-error.unsupported(text)` is for input that is valid but that this plugin does not handle (a file with no solids, a newer file version, an unconverted feature, an option value it does not offer), with the text in the user's words; `invalid-input` is for input that is broken.
- status: draft
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], `plugin-error` (lines 60-64)
    > The input is valid, but this plugin does not handle it [...]
    > The text says what it does not support, in the [...]
    > user's words. Use `invalid-input` for input that is broken.
- conditions: `unsupported` exists from WIT 0.2; for 0.1 components the host shows `invalid-input` as before.

## control-usage-free-observation
`control.usage()` returns the run's effective fuel, host-call and deadline budgets and what has been used; calling it (like `cancelled()`) does not use up the host-call budget, and elapsed time counts guest execution only.
- status: draft
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `control` (lines 101-115)
    > Current effective budgets; elapsed time counts guest execution only. [...]
    > Like cancelled, this observation does not consume the host-call budget.
- conditions: commit 7830a1cc. A component built before `usage` was added may import a `control` instance with only progress and cancelled.

## storage-bytes-and-cache-files
With `storage@0.1` a plugin keeps files in the open design as bytes, never text: `put-blob` writes only the running plugin's own files and is part of the run's one undo step, a file written with `cache` may be dropped by a save, and any plugin can read another's files and main document in chunks of at most 1 MiB.
- status: draft
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `storage` (lines 124-139)
    > a cache file is one the plugin can make again, which [...]
    > a save may drop. Only the plugin's own run writes its files; anyone reads them. [...]
    > Part of the run's one undo step.
- conditions: commit 7830a1cc. "Inside a run, only its own": the cross-plugin read is limited inside a run (line 134).

## user-storage-limits
`user-storage` keeps per-user JSON settings for the calling plugin outside designs: keys are 1 to 128 bytes, at most 128 keys and 64 KiB of compact JSON in all, writes need a non-read entry, add no undo step, and from an importer are published only after the app accepts the imported design.
- status: draft
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `user-storage` (lines 77-87)
    > At most 128 keys and 64 KiB for the compact JSON map; set accepts up to 1 MiB of JSON text. [...]
    > Writes require a non-read entry and are published on success (for importers, after the app [...]
    > accepts the design); they do not edit a design or add an undo step.
- conditions: commit 7830a1cc.

## design-state-token-opaque
`design-state.get-token()` (capability `design@0.1`) returns JSON `{document_id, revision}` or null when no document is open; both fields are opaque ASCII of at most 128 characters, to be compared only for equality.
- status: draft
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `design-state` (lines 88-94)
    > Both fields are opaque printable ASCII, bounded to 128 characters; compare them for equality.
- conditions: commit 7830a1cc.

## dialog-provider-two-reply-shapes
`dialog-provider.update-fields(entry, values)` serves two callers with different reply shapes: a command's `dialog_hook` entry gets the form values and returns per-field patches (visible, enabled, choices, default, value, hint), while a file-aware importer gets `{values, file}` and returns `{fields: {...}}` with title, description, default and enum or oneOf per declared field; the host validates the whole reply before applying it.
- status: draft
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `dialog-provider` (lines 432-439)
    > The host validates the entire reply before applying it. [...]
    > A file-aware importer receives {values, file} and returns {fields: {declared-field: {title?, description?, default?, enum?/oneOf?}}}.
- conditions: commit 7830a1cc. Worlds: `command-dialog-plugin`, `importer-dialog-plugin`, `panel-dialog-plugin`, `dialog-plugin`.

