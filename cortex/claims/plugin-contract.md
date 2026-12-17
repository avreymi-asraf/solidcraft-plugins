---
type: claims
---
# Plugin kinds and contract

What the host's contract allows, requires and refuses: worlds, capabilities, manifest fields, entry effects, host commands and limits.

## custom-world-for-entry-panel-and-dialog
To export `entry`, `ui-provider` and `dialog-provider` from one component, Gridfinity appends a world of its own to the vendored WIT, because none of that WIT's predefined worlds exports all three.
- status: draft
- basis: One community plugin's code, first-hand for what it builds against. The WIT around the appended world is SolidCraft's, repeated; that no predefined world combines the three is read from that copy, not from the docs.
  - [[sources/gridfinity-658edf9]], `plugin/wit/plugin.wit`, worlds `panel-plugin`, `command-dialog-plugin` and the appended `world gridfinity` at the end; `plugin/src/lib.rs` lines 16-17 (`generate!` with `world: "gridfinity"`)
    > // Gridfinity: entries, its own forms filled in, and a docked panel.
    > world gridfinity {
- conditions: WIT package `craft:plugin@0.2.0` as vendored in Gridfinity 1.7.6 (commit 658edf9), host 0.53.0. The world imports only commands, log, control and ui (not files, clock or storage). Captured 2026-12-17.

## storage-used-through-commands
Gridfinity declares the `storage@0.1` capability but imports no `storage` WIT interface: it reads and writes its per-design data only through the `storage.get` and `storage.patch` host commands, which it lists in `runtime.commands`.
- status: draft
- basis: One community plugin's code and manifest, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin.json` `capabilities` and `runtime.commands`; `plugin/wit/plugin.wit`, `world gridfinity`; `plugin/src/lib.rs` lines 1433-2179 (`host("storage.get", ...)`, `host("storage.patch", ...)`)
    > "capabilities": ["commands@0.2", "dialog@0.1", "storage@0.1", "ui@0.1"],
- conditions: Gridfinity 1.7.6, host 0.53.0, 2026-12-17. Shows the command route works for this author; does not show whether the `storage` interface would also have worked.

## storage-patch-merges
`storage.patch` merges the patch into the stored document, and a key set to `null` removes it, so replacing a stored item needs the old key nulled first or its old fields stay beside the new ones.
- status: draft
- basis: The author's comment on a bug they hit (#20) and the code that follows it; first-hand by the author, not checked by us.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1813-1826 (in `build`), and `panel_delete`
    > A patch merges into what is stored, so the part it replaces goes first: merged, the
- conditions: SolidCraft 0.53.0 era, Gridfinity 1.7.6. Patch shape used: `{"patch": {"items": {"<name>": null}}}`.

## host-call-budget-includes-control-calls
By Gridfinity's account, a plugin run may make 256 host calls, and `control::progress` and `control::cancelled` count against that budget like commands do.
- status: draft
- basis: The author's code comments and a counter they keep; their statement, not observed by us. The 256 figure is also in the README.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1447-1457 (`CALLS`, `calls_left`) and 1779-1788 (in `build`)
    > Host calls made in this run: SolidCraft allows 256, progress and cancel checks included.
  - [[sources/gridfinity-658edf9]], README.md, "Limits"
    > SolidCraft gives a plugin run 256 commands.
- conditions: Host 0.53.0, Gridfinity 1.7.6, 2026-12-17. The plugin checks progress and cancel only every 16 commands to save calls.

## host-time-not-counted-since-0-51
Since SolidCraft 0.51, by the author's report, the time the host spends executing the plugin's commands no longer counts against the run's 30-second deadline; before that it did, and a command on a large body cost seconds.
- status: draft
- basis: The author's report in the README, with an older code comment that records the earlier behaviour; first-hand observation by the author, not checked by us.
  - [[sources/gridfinity-658edf9]], README.md, "Limits"
    > Since SolidCraft 0.51 the time SolidCraft itself spends
    > (joining the cells, most of it) no longer counts against the plugin's 30 seconds
  - [[sources/gridfinity-658edf9]], `plugin/src/plate.rs` lines 1-9 (header comment, written for an earlier host)
    > one), and the whole run must finish in 30 s
- conditions: Change dated to SolidCraft 0.51; README written for 0.53.0 (2026-12-17). The manifest asks `deadline_ms: 30000`.

## long-job-entry
An entry declared with `"job": true` runs as a long job: by the author's account it may take up to ten minutes, shows progress, can be cancelled leaving the design as it was, and is not held to the 256-host-call budget.
- status: draft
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
- status: draft
- basis: The author's README statement; not observed by us.
  - [[sources/gridfinity-658edf9]], README.md, drawer baseplate section
    > Like any
    > long job its form has no preview.
- conditions: SolidCraft 0.48 to 0.53, per Gridfinity 1.7.6's README (2026-12-17).

## plugin-preview-command
A run can ask the host whether it is a dialog's live preview with the `plugin.preview` command (reply `preview: true`), which Gridfinity lists in `runtime.commands`.
- status: draft
- basis: One community plugin's code, first-hand for how it calls it; the version comes from its comment.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` line 1730 (in `build`) and lines 1252-1253 (`preview_params` doc comment)
    > What a dialog's live preview builds (SolidCraft 0.52 tells a run it is one)
- conditions: SolidCraft 0.52 and later; Gridfinity 1.7.6, 2026-12-17.

## read-entry-command-restrictions
In a `read`-effect entry, `model.body_features` is refused while `body.print_faces` is allowed, so Gridfinity lists the design's bodies with `body.print_faces` there.
- status: draft
- basis: The author's code comment; their observation, not checked by us.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1878-1883 (`body_names`)
    > and is allowed in read entries (model.body_features is not), and its reply stays small.
- conditions: SolidCraft 0.53.0, Gridfinity 1.7.6, 2026-12-17.

## select-set-needs-edit-effect
SolidCraft counts `select.set` as an edit, so an entry that only selects bodies must be declared with `"effect": "edit"`.
- status: draft
- basis: The author's code comment, and the manifest declaring `panel-show` as edit; their observation, not checked by us.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1932-1934 (`panel_show`); `plugin.json` entry `panel-show`
    > An edit entry: SolidCraft counts select.set as one, though it changes nothing in the design.
- conditions: SolidCraft 0.53.0, Gridfinity 1.7.6, 2026-12-17.

## listener-fuel-too-small-for-panel-refresh
A design listener gets 1,000,000 fuel in SolidCraft 0.53, which Gridfinity found too little to refresh its panel, so the panel refreshes only through an explicit entry (a Refresh button and after its own actions).
- status: draft
- basis: The author's code comment; their observation, not checked by us.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1889-1893 (`panel_refresh` doc comment)
    > 1,000,000 fuel, and describing the panel before each call takes more than that.)
- conditions: SolidCraft 0.53.0. The plugin's own runs ask `fuel: 2000000000`. Gridfinity 1.7.6, 2026-12-17.

## panel-buttons-get-picked-row-from-0-53
From SolidCraft 0.53, a panel toolbar button's event carries the row picked in the panel's table (`row`), which Gridfinity's Select and Delete buttons need; on 0.52 they could not know it.
- status: draft
- basis: The author's README status note and the code reading `event["row"]`; first-hand by the author.
  - [[sources/gridfinity-658edf9]], README.md, status note
    > row picked in its table, which 0.53 sends
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs`, `picked_part`
- conditions: SolidCraft 0.53.0 (and the reason Gridfinity 1.7.6 requires it), 2026-12-17.

## panel-cannot-open-plugin-forms
As of Gridfinity 1.7.6 on SolidCraft 0.53, a panel button cannot open one of the plugin's own forms, so editing a part still goes through the ribbon entry (upstream issue #21538).
- status: draft
- basis: The author's README; their statement. The vendored WIT describes a `forms@0.1` capability with `forms.open`, which Gridfinity does not declare, so the statement may be about what the author had, not about what the host offers.
  - [[sources/gridfinity-658edf9]], README.md, "The Gridfinity panel", last paragraph
    > A panel can't open the plugin's own forms or tell its buttons which row is picked yet
  - [[sources/gridfinity-658edf9]], `plugin/wit/plugin.wit`, capability list at the top (`forms@0.1`)
- conditions: SolidCraft 0.53.0, 2026-12-17. The README sentence also says buttons are not told the row, which its own status note says 0.53 does: the paragraph is partly stale.

## panel-error-undoes-the-run
An entry run from a panel that returns an error has its changes undone, so Gridfinity's Layout entries report failure in a panel text field and return success.
- status: draft
- basis: The author's code comment; their understanding, not checked by us.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1953-1962 (`layout`)
    > What it did, or why not, shows in the Result field: an error would undo that too.
- conditions: SolidCraft 0.53.0, Gridfinity 1.7.6, 2026-12-17.

## duplicate-body-name-gets-unstable-auto-name
A body created with a name already in the design gets an automatic name (such as "Body2") that SolidCraft does not keep when it rebuilds, so the features made for it lose their target; Gridfinity picks a free name before running its plan.
- status: draft
- basis: The author's code comment and the code that avoids it; their observation, not checked by us.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1734-1750 (in `build`)
    > ("Body2") that SolidCraft doesn't keep when it rebuilds, and the features made for
- conditions: SolidCraft 0.53.0, Gridfinity 1.7.6, 2026-12-17.

## script-params-validated-against-schema
`plugin.run` checks a script's `params` against the entry's `input_schema`, so values that are not among an `enum`'s choices, or old field names, are refused.
- status: draft
- basis: The author's README statement about their own entries; not checked by us.
  - [[sources/gridfinity-658edf9]], README.md, after the parameter table in "Run from a script"
    > SolidCraft checks a script's settings against the forms, so use the names and choices above.
- conditions: SolidCraft 0.53.0 era, Gridfinity 1.7.6 (2026-12-17). The README adds that the old names are still read from settings stored in saved parts.

## plugin-run-needs-inspect-approval-hash
To run an entry from a script, `plugin.run` needs the `approval` hash that `plugin.inspect` returns for the package path.
- status: draft
- basis: The author's README and example scripts; first-hand by the author.
  - [[sources/gridfinity-658edf9]], README.md, "Run from a script"
    > SolidCraft runs plugin code only when you ask: inspect the package to get its approval hash, then
    > run an entry with that hash
- conditions: SolidCraft 0.53.0 era, 2026-12-17.

## entries-exposed-as-assistant-tools
From SolidCraft 0.45, the assistant chat and MCP clients see a plugin's entries as tools named `<plugin id>.<entry>`, and the assistant asks before each run.
- status: draft
- basis: The author's README; their observation for this plugin's entries, not checked by us.
  - [[sources/gridfinity-658edf9]], README.md, after "Edit bin"
    > In SolidCraft 0.45 the assistant chat and MCP clients see the plugin's entries as tools
    > (`gridfinity.bin`, `gridfinity.baseplate`, `gridfinity.drawer`, `gridfinity.edit`)
- conditions: SolidCraft 0.45 and later. Whether panel-only entries are exposed too is not said.

## workspace-needs-restart-after-install
A plugin's workspace appears in the workspace switcher only after SolidCraft is restarted following an install or update.
- status: draft
- basis: The author's README instruction; their observation, not checked by us.
  - [[sources/gridfinity-658edf9]], README.md, "The Gridfinity workspace"
    > after installing or updating the plugin, restart SolidCraft first
- conditions: Workspaces since SolidCraft 0.51.2 (per `panel.rs` comment); README for 0.53.0, 2026-12-17.
