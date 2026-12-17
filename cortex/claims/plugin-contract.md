---
type: claims
---
# Plugin kinds and contract

What the host lets a plugin be and do: kinds, capabilities and WIT worlds, effects, permissions, limits, storage, importers and exporters.

## plugins-ship-no-ui-code
A SolidCraft plugin ships no UI code: the host draws entry forms from the entries' input schemas and places entries from slots declared in the manifest.
- status: draft
- basis: The vendor's plugin reference, first-hand on the host's design; stated at the top and repeated for menus and panels.
  - [[sources/solidcraft-plugins-md-7830a1cc]], introduction (before "Design revisions and notifications") and "Menu and ribbon entries"
    > Entries may declare named menu or ribbon slots; each app decides which slots exist and draws forms from the input schemas. Plugins ship no UI code.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Menu and ribbon entries"
    > Plugins declare placement in their manifests and supply no widget, menu or ribbon code.
- conditions: SolidCraft docs at 7830a1cc (v0.66.0), captured 2026-12-17; vendor's statement of intent.

## plugin-call-is-one-transaction
A plugin call is one transaction: a successful call is one undo step, and a failed guest call rolls back its design edits and deletes its staged file writes.
- status: draft
- basis: Vendor reference, first-hand; one paragraph.
  - [[sources/solidcraft-plugins-md-7830a1cc]], introduction
    > One successful plugin call is one undo step; a failed guest call rolls back the transaction. Granted file writes are staged and published only after the guest succeeds and the app commits. A rollback deletes staged files without replacing their targets.
- conditions: Docs at 7830a1cc (v0.66.0). The same paragraph notes a filesystem failure after commit may leave some files changed.

## capabilities-select-interfaces
A plugin's `plugin.json` must list in `capabilities` each host API it uses (e.g. `commands@0.2`, `formats@0.2`, `ui@0.1`, `storage@0.1`, `dialog@0.1`), and the host refuses the manifest when a required capability is unknown or incompatible.
- status: draft
- basis: Vendor reference, first-hand ("Versions" section).
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Versions"
    > A plugin's `plugin.json` lists what it needs in `capabilities`, for example `"capabilities": ["commands@0.2"]`; the host refuses an unknown or incompatible required capability when it reads the manifest
- conditions: WIT package `craft:plugin@0.2.0`; docs at 7830a1cc (v0.66.0).

## zero-x-minors-may-break
While a capability or WIT version is 0.x, a new minor version may break the one before it, so a capability's major and minor must match a version the host serves.
- status: draft
- basis: Vendor reference, first-hand; two sentences in "Versions".
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Versions"
    > While a version is 0.x, a minor version may break the one before it.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Versions", `optional_capabilities` bullet
    > Major versions must match; for major zero, the minor must match a version the host serves.
- conditions: Docs at 7830a1cc (v0.66.0).

## wit-version-read-from-component
The host serves the WIT version a component was built against, read from the component's own imports and exports: 0.1 plugins still run, and a component naming a version the host does not run, or two versions at once, is refused before any code runs.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Versions", paragraph on `plugin-error.unsupported`
    > the host reads the WIT version from the component's own imports and exports, and serves the frozen 0.1 WIT (`crates/craft-plugin/wit-0.1/plugin.wit`) to those. A component that names a version the host does not run, or two versions at once, is refused before any of its code runs.
- conditions: Docs at 7830a1cc (v0.66.0); host serves `craft:plugin` 0.1 and 0.2.

## optional-capability-not-optional-import
Listing a capability under `optional_capabilities` does not make a static WIT import optional: a component that imports an interface the host lacks fails to load there.
- status: draft
- basis: Vendor reference, first-hand; stated twice (generally, and for `craft:host/limits`).
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Versions"
    > An optional manifest capability cannot make a static WIT import optional. A component that unconditionally imports an interface absent from a host cannot load there, even if that capability is listed as optional.
- conditions: Docs at 7830a1cc (v0.66.0). The doc's remedy: keep such interfaces out of the imports, or require them with `min_host_version` and a required capability.

## one-kind-per-plugin
All entries of one plugin's runtime must be of one kind (all commands, all importers or all exporters), so a format that is both read and written ships as two plugins.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Exporters", last bullet
    > A runtime's entries are all commands, all importers or all exporters, so a format that is both read and written ships as two plugins for now.
- conditions: Docs at 7830a1cc (v0.66.0); "for now".

## runtimeless-kinds
Theme plugins (`themes@0.1`) and shader plugins (`shaders@0.1`) need no runtime, i.e. no WebAssembly component.
- status: draft
- basis: Vendor reference, first-hand; one sentence each, pointing to plugin-themes.md and plugin-shaders.md for details.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Versions"
    > `themes@0.1` lets a plugin add colour themes to Preferences > Appearance > Theme from `solidcraft-theme/1` files it ships; it needs no runtime.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Versions"
    > `shaders@0.1` lets a plugin draw the 3D view's background with a WGSL shader the host checks, wraps and limits; it needs no runtime.
- conditions: Docs at 7830a1cc (v0.66.0). A screen drawn by a shader alone (`screen@0.1` + `shaders@0.2`) also has no runtime ("Live screens on a face").

## commands-must-be-listed
A plugin can call only the app commands its manifest lists, and commands that reach past the open design (groups `file`, `doc`, `app`, `plugin`) are refused unless the manifest requests the group in `permissions.command_groups` and the user grants it.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Commands and permissions"
    > A plugin can call every command in the MCP catalog that its manifest lists. Commands that reach past the open design are grouped (`file`, `doc`, `app`, `plugin`) and refused unless the manifest asks for the group in `permissions.command_groups` and the user grants it.
- conditions: Docs at 7830a1cc (v0.66.0). Some plain commands such as `plugin.preview` and `plugin.last_failure` still have to be listed in `runtime.commands` but need no group.

## files-named-by-grant
A plugin's `file` and `doc` commands name a file in a granted folder as `grant:<name>/<path>`, where `<name>` is the folder's name in `runtime.permissions.files`, never by its absolute path.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Commands and permissions", second paragraph
    > A `file` or `doc` command names a file in a granted folder by the grant's name, the `name` the manifest gives that folder in `runtime.permissions.files`: `grant:<name>/<path>` (for example `{"path": "grant:exports/part.step"}`), so a plugin never needs the folder's absolute path.
- conditions: Docs at 7830a1cc (v0.66.0). Only plain names after the grant (no `..`, `.`, root or drive).

## no-network
A plugin has no network access: the wasm linker exposes no network imports and the reserved `net` permission is refused.
- status: draft
- basis: Vendor reference, first-hand; stated in the introduction and in "Commands and permissions".
  - [[sources/solidcraft-plugins-md-7830a1cc]], introduction
    > Its linker exposes no network imports.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Commands and permissions"
    > The reserved `net` permission is refused with a typed error.
- conditions: Docs at 7830a1cc (v0.66.0).

## read-entry-cannot-write
An entry declared `"effect": "read"` is refused edit commands and the `write-file` host import whatever folders the plugin was granted, so any entry that writes, even only user settings, must declare `"effect": "edit"`.
- status: draft
- basis: Vendor reference, first-hand; the general rule in "Plugins as tools for agents", the settings case in "Per-user settings".
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Plugins as tools for agents", "A `read` entry stays read-only"
    > the host refuses it edit commands and the file-writing host import `write-file`, whatever folders the plugin was granted.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Per-user settings (`user-storage@0.1`)"
    > A settings-only entry declares `edit`, since it writes, but its successful run leaves the design unchanged.
- conditions: Docs at 7830a1cc (v0.66.0).

## default-runtime-limits
Unless the user raises them, a plugin's manifest may ask for at most 128 MiB of memory, 100,000,000,000 fuel and a 30-second `deadline_ms`; a larger memory or fuel request is shown at install and runs only if approved for that exact package.
- status: draft
- basis: Vendor reference, first-hand; figures from "Installing" and "Long jobs".
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Installing"
    > When the plugin asks for more memory than the ceiling in **Preferences > Plugins** (128 MiB unless changed), or more fuel than **Max plugin fuel** (100,000,000,000 unless changed), the screen says how much it asks for and what the default limit is.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Long jobs", "Time"
    > The runtime's `deadline_ms` (at most 30 seconds unless a user raises it in Preferences > Plugins) still applies to the plugin's other entries.
- conditions: Default host policy, docs at 7830a1cc (v0.66.0). Hard fuel ceiling 10,000,000,000,000 (`OverCeiling` at install). The deadline counts guest execution only, not host calls.

## command-stack-limit
A command plugin may ask for at most 1 MiB of stack (`stack_kib`), while an importer or exporter may ask for up to 64 MiB and have a component of up to 64 MiB.
- status: draft
- basis: Vendor reference, first-hand; importer "Limits" bullet, referenced by the exporter "Limits" bullet.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Importers", "Limits"
    > The component may be up to 64 MiB and `stack_kib` up to 64 MiB (a command may ask for at most 1 MiB).
- conditions: Docs at 7830a1cc (v0.66.0). Inference, not stated: the installer limits each file to 16 MiB except an importer component ("Installing"), so a command component is presumably capped at 16 MiB.

## long-command-as-job
A command entry that may run longer than its deadline must declare `"job": true`, which gives it a fixed ten minutes of guest time, a cancellable progress row, and no Preview box.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Long jobs"
    > A job runs for up to ten minutes, a fixed limit.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Long jobs"
    > A job's dialog has no **Preview** box
- conditions: Docs at 7830a1cc (v0.66.0). Only commands are declared jobs; importers already run this way.

## cancel-without-cancelled-check
A cancelled run may be stopped by the host between any two host calls before it reaches `control.cancelled()`, so a plugin's cleanup must not depend on that call returning true.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Long jobs", "Cancelling"
    > The host can stop the plugin between host calls, within a few milliseconds, before it reaches that call. Cleanup must not rely on `control.cancelled()` returning true.
- conditions: Docs at 7830a1cc (v0.66.0). Files the run already wrote (such as an export) are not undone.

## importer-world-has-no-commands
An importer component implements `importer-plugin`: it exports `importer.import-file(entry, file, options)`, reads the input through `source` and writes a new design through `design`, and has no `commands` import, so it cannot edit the open design.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Importers", "The world"
    > The component implements `importer-plugin`: it exports `importer.import-file(entry, file, options)` and imports `source` (the file, read in chunks of at most 1 MiB), `design` (where it writes a SolidCraft design file), `log`, `control` and `clock`. It has no `commands` import
- conditions: `formats@0.2`, docs at 7830a1cc (v0.66.0). `importer-plugin-with-storage` adds `user-storage`; `evaluate@0.2` lets it check its result.

## importer-sibling-files-need-input-folder
An importer reads files other than the one being imported (e.g. an assembly's parts) only with the `input_folder` permission approved for that exact package; otherwise only the file itself is readable.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Importers", "Assemblies"
    > Any other path is relative to that file's folder (an assembly's parts) and needs the `input_folder` permission.
- conditions: Docs at 7830a1cc (v0.66.0). Declared as `"permissions": {"input_folder": true}` in the importer example.

## user-import-ignores-limits
A user-started import runs with no fuel, time or host-call limit and with 4 GiB of memory, whatever `runtime.limits` asks for; the importer's `runtime.limits` applies only to its dialog hook.
- status: draft
- basis: Vendor reference, first-hand; repeated in "Versions" (`craft:host/limits`).
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Importers", "Limits"
    > The import runs with no fuel, time or host-call limit (Cancel on its progress card stops it) and with all the memory a 32-bit plugin can address, 4 GiB, whatever `runtime.limits` asks for
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Importers", "Limits"
    > `runtime.limits` still applies to the importer's dialog hook
- conditions: Docs at 7830a1cc (v0.66.0). `runtime.limits` must still fit the user's limits for install.

## exporter-returns-bytes-only
An exporter (`exporter-plugin`) returns the file's bytes (at most 256 MiB) from `formats-provider.export-file(slot, options)` and reaches no file: it may list only commands that read the design, and may ask for no folder, command group or `input_folder`.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Exporters", "The world"
    > it exports `formats-provider.export-file(slot, options)`, which returns the file's bytes (at most 256 MiB), and imports `commands`, `log`, `control` and `clock`. `commands.run` runs only the commands the manifest lists, only those that read the design (`effect: read`) and reach no file or other design; a manifest that lists another is refused when it is read.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Exporters", "Files"
    > it has no `files` import and may ask for no folder, command group or `input_folder`.
- conditions: Docs at 7830a1cc (v0.66.0). With `"output": "files"` the bytes are a zip the host unpacks.

## exporter-gets-no-plugin-data
An exporter slot may declare `"needs_plugin_data": true`, but exporters do not yet receive the design's plugin data: the export runs without it and the reply carries a warning.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Exporters", "Plugin data"
    > The flag is accepted, but exporters do not yet receive plugin data. The export runs without it and its reply carries a warning saying so.
- conditions: Docs at 7830a1cc (v0.66.0).

## unsupported-vs-invalid-input
In WIT 0.2 a plugin should return `plugin-error.unsupported(reason)` for input that is valid but not handled (e.g. a file with no solids) and `invalid-input` only for broken input, because the user then reads "does not support" instead of an invalid-file message.
- status: draft
- basis: Vendor reference, first-hand; the error table shows both texts.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Versions", paragraph on 0.2's error
    > 0.2 added one error, `plugin-error.unsupported(string)`: the input is valid, but this plugin does not handle it, such as a file with no solids or a newer version of its format. Use it instead of `invalid-input`, which means the input is broken
- conditions: `craft:plugin@0.2.0`, docs at 7830a1cc (v0.66.0).

## user-storage-budget
Per-user settings (`user-storage@0.1`) hold at most 128 keys and 64 KiB of compact JSON per plugin, are not part of the design or its undo history, and a commit that races another run fails with `user_storage_conflict`, after which the whole plugin call must be retried.
- status: draft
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
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Design storage (`storage@0.1`)"
    > A command plugin keeps its own data there with the `storage@0.1` capability and a data format number. Its manifest lists the `storage.*` commands it calls, like any other command
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Design storage (`storage@0.1`)", "Writing"
    > change only the running plugin's own data, and only from its run: the whole run is one undo step, and a failed run changes nothing.
- conditions: Docs at 7830a1cc (v0.66.0). Main document at most 16 MiB; a command result at most 1 MiB, so a larger document is read in parts with `storage.get-document`.

## design-storage-format-migration
When `storage.get` reports a data `format` lower than the running plugin's `plugin_format`, the plugin is expected to convert and write it back; when it is higher, every write is refused with "saved by a newer version of the plugin".
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Design storage (`storage@0.1`)", "Formats"
    > When `storage.get` says `format` is lower than `plugin_format`, the data is from an older version of the plugin: the plugin reads it, converts it and writes it back, which saves it in the new format as one undo step. When `format` is higher, the data is from a newer version: this version reads it, and every write is refused with "saved by a newer version of the plugin".
- conditions: Docs at 7830a1cc (v0.66.0).

## listeners-only-while-panel-open
A `design.changed` listener must name a declared entry with `"effect": "read"`, and it is called only while its plugin's panel or workspace is open, with at most 100 ms and 1,000,000 fuel per call.
- status: draft
- basis: Vendor reference, first-hand; "Design revisions and notifications".
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Design revisions and notifications"
    > Place this in `runtime`; `refresh` must name a declared command entry with `"effect": "read"`.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Design revisions and notifications"
    > Listeners run only while their plugin's panel or workspace is open. Closing both stops delivery.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Design revisions and notifications"
    > at most 1,000,000 fuel, 16 MiB memory, 512 KiB stack and 100 ms execution time
- conditions: Requires `design@0.1` beside `commands@0.2`; docs at 7830a1cc (v0.66.0).

## panel-describe-must-match-manifest
A docked-panel plugin declares `ui@0.1` beside `commands@0.2` and `runtime.ui`, targets the `panel-plugin` world, and its `ui-provider.describe` must return the same declarations as the manifest.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Docked panels"
    > Add `"ui@0.1"` alongside `"commands@0.2"`, declare `runtime.ui`, and target `panel-plugin` in `crates/craft-plugin/wit/plugin.wit`.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Docked panels"
    > The component's `ui-provider.describe` must return those declarations.
- conditions: Docs at 7830a1cc (v0.66.0). Panels belong to command plugins only.

## panel-data-by-slash-paths
A panel's data is set cell by cell with `ui.set-data` on slash paths (e.g. `/jobs/0/name`) holding typed scalars; no JSON arrays cross the UI interface, and a failing entry's updates are discarded.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Docked panels"
    > Values are typed scalars, with lengths in mm and angles in degrees. Slash paths identify cells; no JSON arrays cross the UI WIT interface.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Docked panels"
    > A failing entry discards its updates.
- conditions: `ui_version` 1, docs at 7830a1cc (v0.66.0). Limits: eight panels per plugin, 512 widgets per layout, 1 MiB data per panel, 100,000 rows.

## ui-kit-controls-manifest-only
Panels built from the UI kit's own controls (`"ui_version": 2`, a `controls` widget) are a preview and can be declared only in `plugin.json`, because the WIT `ui` records have no `controls` case for `ui-provider.describe` to return.
- status: draft
- basis: Vendor reference, first-hand; the section is titled "(preview)".
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Panels from the UI kit's own controls (preview)"
    > For now a `controls` layout is declared in `plugin.json` only: the WIT `ui` records have no `controls` case yet, so a component's `ui-provider.describe` can't return one.
- conditions: Docs at 7830a1cc (v0.66.0); "for now".
