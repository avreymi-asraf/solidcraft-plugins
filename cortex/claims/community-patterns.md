---
type: claims
---
# Patterns from community plugins

What working community plugins do that the docs do not say: code structure, UI, storage, preview, edit, release habits.

## plan-as-data-then-run
Gridfinity turns an entry's params into a plain list of host commands (JSON) in host-free code, and only a small runner in the guest sends them with `commands::run`, resolving symbolic references (`@created`, `@last`, sketch and body names) from earlier replies as it goes.
- status: draft
- basis: One community plugin's code, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1322-1358 (`plan`), 955-1083 (`Runner::prepare`, `Runner::record`) and 1776-1790 (the loop in `build`)
    > /// The command list for an entry, or a message saying what is wrong with the input.
- conditions: Gridfinity 1.7.6, host 0.53.0, 2026-12-17. The same `plan` is what `cargo run --example plan` prints and what the native tests check.

## validate-plan-before-destructive-edit
Gridfinity's `edit` entry builds and checks the new part's plan before it deletes the old part, so invalid settings leave the design unchanged.
- status: draft
- basis: One community plugin's code, first-hand; the README says the same for users.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs`, `edit` in `mod guest`
    > // check the new settings before anything is deleted
- conditions: Gridfinity 1.7.6, 2026-12-17.

## per-part-settings-kept-in-design-storage
To make its parts editable later, Gridfinity stores in the design's plugin storage, under each part's body name, the entry and params it was made with, its timeline folder, feature ids, the names its parameters got, and its component.
- status: draft
- basis: One community plugin's code, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1085-1095 (`stored_item`) and 1813-1826 (in `build`)
    > /// What the design keeps about a part the plugin made (SolidCraft 0.45 and later): the entry and
- conditions: Since Gridfinity 1.4 on SolidCraft 0.45, per the README; Gridfinity 1.7.6, 2026-12-17. The picked `floor` selection is dropped before storing.

## edit-entry-rebuilds-from-stored-settings
Gridfinity edits a part by deleting it (its component, or its timeline folder, and its parameters) and running the original entry again with the stored params merged with the user's changes, in one run.
- status: draft
- basis: One community plugin's code, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs`, `edit`, `remove_part` and `rebuild` in `mod guest`
    > /// Makes stored part `name` again with `params`: its folder (sketches and features) and
- conditions: Gridfinity 1.7.6, 2026-12-17. Features the user added to the old part afterwards then fail; the reply carries a warning with their count.

## keep-sentinels-in-edit-form
Gridfinity's edit form uses sentinel values that mean "keep what the part has" (`"Keep"` in choices, 0 or -1 in numbers, empty text, `-` to clear), so a script that leaves a field out or at its sentinel changes nothing there.
- status: draft
- basis: One community plugin's manifest, code and README, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin.json` entry `edit` (field defaults and descriptions); README.md, "Edit bin"
    > In a script, a field left out or at **Keep** (0 or -1 for numbers) keeps the bin's own value.
- conditions: Gridfinity 1.7.6, 2026-12-17.

## dialog-hook-fills-edit-form-from-pick
Gridfinity's `edit` entry has `dialog_hook: true`, and its `update_fields` export, when a body is picked, reads that part's stored settings and returns `{"<field>": {"value": ...}}` for every field, so the form shows the part's current settings.
- status: draft
- basis: One community plugin's manifest and code, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin.json` entry `edit`; `plugin/src/lib.rs`, `edit_dialog` and `impl DialogGuest`
    > /// The Edit bin dialog's fields for what is picked (#20): the picked bin's own settings, or
- conditions: Gridfinity 1.7.6 on SolidCraft 0.53.0, 2026-12-17. The README says a field the user already changed is not filled in again.

## dialog-hook-hint-shows-derived-result
Gridfinity's `bin` form uses the dialog hook to put a computed hint under a field (the bin's outside size, or why the settings cannot be made), returned as `{"height": {"hint": ...}}`.
- status: draft
- basis: One community plugin's code, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1268-1280 (`bin_dialog`)
    > json!({"height": {"hint": hint}})
- conditions: Hints drawn under the field since SolidCraft 0.52, per the code comment; Gridfinity 1.7.6, 2026-12-17.

## cheaper-preview-build
When a run is a live preview, Gridfinity builds the same part without its magnet and screw holes, which take longest, so the preview keeps up; Run builds them.
- status: draft
- basis: One community plugin's code and README, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1252-1265 (`preview_params`) and line 1730; README.md, after the form description
    > The form's live preview leaves out the magnet and screw holes, which are under the part and take
- conditions: SolidCraft 0.52+ (`plugin.preview`), Gridfinity 1.7.6, 2026-12-17.

## one-component-and-folder-per-run
Gridfinity wraps each part in a component of its own (created and activated before the commands, the previous one activated again after) and groups every feature the run made into one timeline folder named like the part.
- status: draft
- basis: One community plugin's code, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1765-1812 (in `build`)
    > // One folder in the timeline, named like the body, holds everything the run made.
- conditions: Gridfinity 1.7.6, 2026-12-17. The folder and storage writes are best effort: their failure does not fail the run.

## parameters-for-edits-without-rerun
Gridfinity adds user parameters (height in units, each label's text) to the design, so the user can change those in Parameters without running the plugin again, and prefixes their names (`Bin2_`, ...) to avoid clashing with earlier parts.
- status: draft
- basis: One community plugin's README and code, first-hand for what it does.
  - [[sources/gridfinity-658edf9]], README.md, "Height as a parameter" and "Label text"; `plugin/src/lib.rs`, `Runner::name_params`
    > Change it in **Parameters** and the bin grows or shrinks with its walls,
- conditions: Gridfinity 1.7.6, 2026-12-17. On edit, the stored params are updated with the parameters' current values first.

## panel-actions-as-entries
Gridfinity's panel does all its work through ordinary manifest entries named by its widgets (`on_select`, `on_change`, button `entry`), with empty `input_schema`s and no slots, and its `on_event` export does nothing.
- status: draft
- basis: One community plugin's manifest and code, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin.json` entries `panel-refresh` to `settings-change` and `runtime.ui`; `plugin/src/lib.rs`, `impl UiGuest`
    > // the entry the event names does the work
- conditions: Gridfinity 1.7.6 on SolidCraft 0.53.0, 2026-12-17. Entries that only read are declared `read`, the rest `edit`.

## panel-data-refreshed-from-storage
Gridfinity's panel table is filled from the per-part settings in design storage, filtered to bodies still in the design, by clearing the panel's data and setting it path by path (`/parts/<i>/<key>`).
- status: draft
- basis: One community plugin's code, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs`, `panel_refresh` and `part_rows`
    > ui::clear_data(PANEL)?;
- conditions: Gridfinity 1.7.6, 2026-12-17.

## workspace-reuses-form-entries
Gridfinity's workspace has a ribbon tab of its own made of its form entries and the panel entry, docks its panel at the bottom and keeps the host's Browser panel, and leaves the other workspaces as they were.
- status: draft
- basis: One community plugin's manifest and code, first-hand; README for the user-facing effect.
  - [[sources/gridfinity-658edf9]], `plugin/src/panel.rs`, `workspace` (lines 214-222)
    > "builtin_panels": ["browser"], "on_enter": null, "on_exit": null})
- conditions: Workspaces since SolidCraft 0.51.2, per the code comment; Gridfinity 1.7.6, 2026-12-17.

## plugin-settings-in-design-storage
Gridfinity keeps its panel's Settings (defaults for its one-click parts) in the design's plugin storage under `settings`, beside the per-part `items`, so they travel with the design rather than with the user.
- status: draft
- basis: One community plugin's code and panel text, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs`, `settings_change`; `plugin/src/panel.rs`, `declarations`
    > "For the parts the Quick tab makes, kept in this design."
- conditions: Gridfinity 1.7.6, 2026-12-17.

## copy-one-cell-to-stay-in-budget
To stay inside the per-run host-call and time limits at any size, Gridfinity builds one cell and copies it with pattern commands, joining the copies once at the end, rather than building each cell.
- status: draft
- basis: The author's README and the header comment of the plate builder, first-hand.
  - [[sources/gridfinity-658edf9]], README.md, "Limits"
    > The plugin makes one cell and copies it, so the number
  - [[sources/gridfinity-658edf9]], `plugin/src/plate.rs` lines 1-9
- conditions: Gridfinity 1.7.6, 2026-12-17; the plate comment dates from before SolidCraft 0.51 changed how host time counts.

## new-parts-placed-on-free-spot
Gridfinity places a new part on the free spot nearest the origin, clear of the bounding boxes `inspect.measure` reports for the bodies already in the design, unless a position is given.
- status: draft
- basis: One community plugin's code and README, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1716-1728 (in `build`)
    > // a new bin or plate goes on a free spot, clear of what is already there
- conditions: Gridfinity 1.7.6, 2026-12-17.
