---
type: comparison
status: developing
updated: 2026-12-17
aliases: [plugin kinds, WIT worlds, command plugin, importer, exporter, panel plugin, screen plugin, theme plugin, shader plugin]
---
# Plugin kinds and their WIT worlds

## In short
A SolidCraft plugin is a folder (shipped as a `.zip`) with a `plugin.json` and, for every kind that runs code, one WebAssembly component ([[claims/plugin-contract#plugin-package-is-manifest-plus-one-component]]). What kind of plugin it is follows from the capabilities its manifest lists, and each capability selects the WIT world the component is built against ([[claims/plugin-contract#capability-to-world-map]]). The vendor docs at commit 7830a1cc (v0.66.0) describe more kinds than the book's tutorial names, and one plugin can be only one runtime kind ([[claims/plugin-contract#one-kind-per-plugin]]). Everything here is the vendor's account at that commit plus what three community plugins (template 8eda628, Teardrop 314b7d0, Gridfinity 658edf9) ship; we have run nothing yet.

## The kinds side by side

| Kind | Capability | World | What it can do | What it cannot |
|---|---|---|---|---|
| Command | `commands@0.2` | `command-plugin` | Runs SolidCraft's own commands on the open design through `commands.run`; one export, `entry.execute(entry, params)` ([[claims/plugin-contract#command-plugin-imports-and-export]]) | Ship UI code ([[claims/plugin-contract#plugin-ships-no-ui-code]]), reach the network ([[claims/plugin-contract#no-wasi-no-network]]) or files the user has not approved ([[claims/plugin-contract#empty-file-scope-by-default]]; see [[pages/permissions-and-grants]]) |
| Panel | `ui@0.1` beside `commands@0.2` | `panel-plugin` (includes `command-plugin`) | A command plugin plus a host-drawn docked panel ([[claims/plugin-contract#panel-is-command-plugin-with-ui]]) | Be anything but a command plugin |
| Importer | `formats@0.2` (import slot) | `importer-plugin` | Reads the opened file through `source`, writes a new design through `design` ([[claims/plugin-contract#importer-world-has-no-commands]]) | Call commands or edit the open design |
| Exporter | `formats@0.2` (export slot) | `exporter-plugin` | Returns the file's bytes; reads the design through read-only commands ([[claims/plugin-contract#exporter-returns-bytes-only]]) | Touch any file or folder |
| Screen | `screen@0.1` | `screen-plugin` | Draws RGBA frames on a tick ([[claims/plugin-contract#screen-world-imports-only-log-source]], [[claims/plugin-contract#screen-tick-rate-and-escape]]) | Commands, control, clock or files |
| Theme | `themes@0.1` | none | Adds colour themes from shipped files ([[claims/plugin-contract#runtimeless-kinds]]) | Run code |
| Shader | `shaders@0.1` | none | Draws the 3D view's background with a checked WGSL shader ([[claims/plugin-contract#runtimeless-kinds]]) | Run code |

Optional additions to a command plugin each have their own capability and, often, their own world: a dialog hook (`dialog@0.1`, world `command-dialog-plugin`; [[claims/plugin-contract#dialog-provider-two-reply-shapes]], [[claims/plugin-contract#command-dialog-world-one-struct]]), design storage, user settings, folders and design-state (see [[pages/plugin-data-and-storage]]).

## Which kind, when
- A tool that changes or inspects the open design: a **command** plugin. By the vendor docs, its whole run is one transaction and one undo step ([[claims/plugin-contract#plugin-call-is-one-transaction]]), and it emits ordinary native commands or features ([[claims/plugin-contract#plugin-emits-native-features-only]]; see [[pages/commands-effects-and-transactions]]).
- A foreign file format: an **importer** to read it, an **exporter** to write it. A format that is both read and written ships as two plugins, because one runtime's entries are all of one kind; the reference says "for now" ([[claims/plugin-contract#one-kind-per-plugin]]). See [[pages/importers-and-exporters]].
- A tool with a persistent list or controls: a **panel** on a command plugin. The panel is not a fourth kind: the book presents it as an addition to a command plugin ([[claims/plugin-contract#book-names-three-plugin-kinds]]), and the WIT world includes the command world whole ([[claims/plugin-contract#panel-is-command-plugin-with-ui]]). See [[pages/panels-and-workspaces]].
- Pure appearance: a **theme** or **shader** plugin needs no component at all ([[claims/plugin-contract#runtimeless-kinds]]).

## Where the docs differ
The book's "Writing a plugin" chapter names three kinds (command, importer, exporter) and three worlds, yet its own panel example builds against a fourth world, so its list is not complete ([[claims/plugin-contract#book-names-three-plugin-kinds]], [[claims/plugin-contract#book-world-list-incomplete]]). The plugin reference and the WIT name more: themes, shaders, screens and the dialog and storage variants. A skill should take the kinds from the WIT and the plugin reference, not from the book alone.

## Composing a world of one's own
The predefined worlds do not cover every combination. `command-with-folders` keeps only the original imports, so a command plugin that needs folders and also forms, storage or design-state has to compose its own world ([[claims/plugin-contract#command-with-folders-lacks-newer-imports]]). Gridfinity did exactly that for a different combination: it appended `world gridfinity` to its vendored WIT to export `entry`, `ui-provider` and `dialog-provider` from one component ([[claims/plugin-contract#custom-world-for-entry-panel-and-dialog]]). Teardrop, which needs only a command and a dialog hook, used the predefined `command-dialog-plugin` and implemented both exports on one struct ([[claims/plugin-contract#command-dialog-world-one-struct]]). The reasoning that follows: start from the predefined world that matches; append a world to the vendored WIT only when none does. Whether the host accepts any composed world, or only because each import is one it serves, is not stated; the claims show only that Gridfinity builds against one composed world for host 0.53.0, not that a host accepted or ran it.

## Where it stops holding
All vendor statements are of commit 7830a1cc (v0.66.0); the community plugins were built for 0.53.0 to 0.55.0. While versions are 0.x a minor version may break the previous one ([[claims/plugin-contract#zero-x-minors-may-break]]; see [[pages/capabilities-and-wit-versions]]).

## Related
- [[pages/plugin-manifest]]: where the kind is declared.
- [[pages/capabilities-and-wit-versions]]: which version of each capability to name.
- [[pages/build-methods-compared]] — theme and shader plugins need none of the build methods there, which is why that comparison has no page for them.
- [[pages/build-wit-copy-and-versions]] — the worlds as they are found in the WIT file, and why the list should be read from the WIT, not the book.
