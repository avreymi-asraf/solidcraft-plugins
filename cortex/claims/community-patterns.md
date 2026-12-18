---
type: claims
---
# Patterns from community plugins

What community plugins and templates do, and what they show beyond the docs.

## community-template-endorsed-by-book
The official book recommends starting from the community-maintained template `AlpDmr/solidcraft-plugin-template`, which it describes as a working Rust command plugin with test cases, build scripts for Linux, macOS and Windows, and a GitHub Actions release workflow, and it warns to check the template's SolidCraft and WIT versions against the target.
- status: checked
- basis: The vendor's description of a third-party repository, from the outside; the template itself has not been read for this claim.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Start from a template"
    > Check the SolidCraft and WIT versions against the version you target.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. The template's own version at that time is not stated.

## template-ci-check-test-release
The community template's CI builds the plugin, runs `plugin check` and `plugin test --require-cases` on pull requests and on pushes to `main` and to `v*` tags, and on a `v*` tag first checks that the tag equals `v` + `plugin.json`'s `version` and that `updates.github` names the repository, then publishes `<id>.zip` as a GitHub release.
- status: checked
- basis: The template's own workflow, first-hand for what it is set up to do; we have not seen it run.
  - [[sources/alpdmr-plugin-template-8eda628]], .github/workflows/ci.yml, jobs `build` and `release`
    > on:
    >   push:
    >     branches: [main]
    >     tags: ['v*']
    >   pull_request:
    > [...]
    > run: ./solidcraft-cli plugin test "dist/$PLUGIN_ID" --require-cases
    > [...] if [ "$GITHUB_REF_NAME" != "v$version" ]; then
    > [...] if [ "$repo" != "$GITHUB_REPOSITORY" ]; then
    > [...] run: gh release create "$GITHUB_REF_NAME" "dist/$PLUGIN_ID.zip" --verify-tag --title "$GITHUB_REF_NAME" --generate-notes
- conditions: Template at 8eda628, GitHub Actions, solidcraft-cli 0.55.0. The workflow's comment and the README say "every push"; its `on:` block limits pushes to `main` and `v*` tags.

## plugin-validates-and-defaults-in-code
The template's code does not rely on the form's schema: for each field it falls back to the same default as `input_schema` when the field is missing or null, and refuses a value that is not a finite number above 0 with `invalid-input` naming the field.
- status: checked
- basis: The template's own code and manifest, first-hand; one author's choice.
  - [[sources/alpdmr-plugin-template-8eda628]], src/lib.rs, `number`
    > None | Some(Value::Null) => Ok(default),
    > [...] Some(n) if n.is_finite() && n > 0.0 => Ok(n),
  - [[sources/alpdmr-plugin-template-8eda628]], plugin.json, entry `block`
    > "length": {"type": "number", "title": "Length", "default": 40, "minimum": 0.1, "unit": "mm"},
- conditions: Template at 8eda628.

## add-entry-four-places
In the template, adding an entry touches four places: `runtime.entries` in `plugin.json`, every command it runs in `runtime.commands`, an arm of the `match` in `src/lib.rs`, and a test case in `tests/`.
- status: checked
- basis: The template author's README, first-hand for the template's layout.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Make it yours", "To add an entry"
    > 1. Add it to `runtime.entries` in `plugin.json`.
    > 2. List every SolidCraft command it runs in `runtime.commands`.
    > 3. Add its arm in `src/lib.rs`.
    > 4. Give it a test case in `tests/`.
- conditions: Template at 8eda628, Rust, one `execute` that dispatches on the entry name.

## resolve-all-picks-before-editing
Teardrop resolves every face pick through `model.faces` before its first cut, because, its author writes, each cut renumbers the faces, so a face index taken from the dialog is valid only against the model as it was before the run edits it.
- status: checked
- basis: One community plugin's code, with the reason in the author's comment; the renumbering is the author's statement about the host, not observed by us.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `teardrop`, comment before the `picks` loop; `README.md`, "How it works"
    > Every pick names its face by index, and each cut renumbers the faces, so all picks are read [...] before the first cut.
- conditions: SolidCraft 0.53.0, multi-pick edit entry. Captured 2026-12-17.

## pick-point-off-exact-face
Teardrop treats a viewport pick's `point` as approximate: on a flat face it projects the point back onto the face's exact plane (and refuses a point more than 0.5 mm off), and on a round face it trusts the `index` and uses the point only to detect a stale index.
- status: checked
- basis: One community plugin's code and comments, first-hand for the handling; that the point lies on the drawn mesh is the author's statement, and the test `new-hole-mesh-pick.json` uses a point 0.01 mm off the face.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `teardrop` (`Some("plane")` branch) and `picked_face`
    > pick point lies on the drawn mesh, so it is put back onto the exact plane. [...] A stale index (the model changed since the pick) names another face: the point tells.
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## exit-face-by-classify-walk
Having no ray-cast command among those it uses, Teardrop finds where a line leaves a body by walking it with `inspect.classify_points` in windows of 256 points (0.02 mm apart at first, the spacing doubled each window), then narrowing the exit to 1e-7 mm, and passes that point as the extrude's `to`.
- status: checked
- basis: One community plugin's code and README, first-hand; the author notes the method can step over a gap narrower than the spacing at that depth. That the host offers no ray-cast is not shown, only that this plugin uses none.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `exit_point` and `SAMPLES`; `README.md`, "How it works"
    > Points per classification call (the command takes at most 256). [...] A gap in the material narrower than the step at that depth can be stepped over.
- conditions: SolidCraft 0.53.0; `inspect.classify_points` with at most 256 points per call, per the author. Captured 2026-12-17.

## classify-centroid-hole-vs-boss
Teardrop tells the wall of a hole from the outside of a boss by classifying a point on the round face's axis (the whole wall's centroid) with `inspect.classify_points`: `outside` means air on the axis, a hole; anything else is refused as a boss or bar.
- status: checked
- basis: One community plugin's code and a test case that expects the refusal; first-hand.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `convert`; test `convert-boss-refused.json`
    > // A hole has air on its axis; a boss or a round bar has material there.
- conditions: SolidCraft 0.53.0; only for a whole round wall, whose centroid lies on its axis. Captured 2026-12-17.

## fully-defined-sketches
Teardrop leaves every sketch it makes fully defined (centre on the sketch origin, a diameter dimension, tangent constraints, angle dimensions to the sketch's x axis, horizontal flats with a distance dimension), records `dof` from `sketch.solve` in its reply's `fully_defined`, and so leaves dimensions the user can edit in the timeline afterwards.
- status: checked
- basis: One community plugin's code and README. First-hand from the code: the diameter dimension, tangent constraints, angle dimensions, horizontal flats with their distance dimension, and `dof` read into `fully_defined` (the code does not act on it). The author's account, not shown by us: that the centre sits on the sketch origin (the code adds no constraint for it; its comment says the sketch ties a centre drawn there), that every sketch ends fully defined (also in test expectations we have not run), and that the dimensions can be edited afterwards.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `cut`; `README.md`, "How it works"
    > Each sketch is fully defined (no degree of freedom left) [...] The dimensions hold the numbers from the dialog. You can edit them in the sketch afterwards
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## empty-changed-bodies-as-error
Teardrop treats a `solid.extrude` reply whose `changed_bodies` is missing or empty as a failure of the run (`invalid_input` on `faces`: the hole "cuts nothing"), rather than as success.
- status: checked
- basis: One community plugin's code, first-hand.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, end of `cut`
    > if reply["changed_bodies"].as_array().is_none_or(|b| b.is_empty()) {
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## invalid-input-names-the-pick
Teardrop reports a user's mistake as `invalid_input` naming the field, a per-pick one on the pick (`faces[i]`), with a sentence that mostly says what is wrong and in a few cases what to do ("pick a face of a body", "pick it again"); it uses `trap` only for host replies it cannot use, but reports some unusable host replies (a face with no normal, centroid, bounding box or name) as `invalid_input` on the pick too.
- status: checked
- basis: One community plugin's code, first-hand; its refusal test cases match on words of the message.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `teardrop` (`let field = format!("faces[{i}]")`), `invalid`, `run`, `first_curve`
    > PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() })
- conditions: craft:plugin@0.2.0. Captured 2026-12-17. Not every message says what to do (e.g. "expected a number"), and the "cuts nothing" error names only `faces`.

## requested-limits-teardrop
Teardrop asks in its manifest for 1,000,000,000 fuel, 32 MiB of memory and a 5,000 ms deadline for a run that may cut several holes, each with a sketch: a new hole with extent "next" walks its axis with `inspect.classify_points`, and a converted hole makes one classify probe.
- status: checked
- basis: One community plugin's shipped manifest, first-hand for what it asks; whether these limits are needed or generous is not shown.
  - [[sources/teardrop-holes-314b7d0]], `package/plugin.json`, `runtime.limits`
    > "limits": {"fuel": 1000000000, "memory_mib": 32, "deadline_ms": 5000}
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## plan-as-data-then-run
Gridfinity turns an entry's params into a plain list of host commands (JSON) in host-free code, and only a small runner in the guest sends them with `commands::run`, resolving symbolic references (`@created`, `@last`, sketch and body names) from earlier replies as it goes.
- status: checked
- basis: One community plugin's code, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1322-1358 (`plan`), 955-1083 (`Runner::prepare`, `Runner::record`) and 1776-1790 (the loop in `build`)
    > /// The command list for an entry, or a message saying what is wrong with the input.
- conditions: Gridfinity 1.7.6, host 0.53.0, 2026-12-17. The same `plan` is what `cargo run --example plan` prints and what the native tests check.

## validate-plan-before-destructive-edit
Gridfinity's `edit` entry builds and checks the new part's plan before it deletes the old part, so invalid settings leave the design unchanged.
- status: checked
- basis: One community plugin's code, first-hand; the README says the same for users.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs`, `edit` in `mod guest`
    > // check the new settings before anything is deleted
- conditions: Gridfinity 1.7.6, 2026-12-17.

## per-part-settings-kept-in-design-storage
To make its parts editable later, Gridfinity stores in the design's plugin storage, under each part's body name, the entry and params it was made with, its timeline folder, feature ids, the names its parameters got, and its component.
- status: checked
- basis: One community plugin's code, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1085-1095 (`stored_item`) and 1813-1826 (in `build`)
    > /// What the design keeps about a part the plugin made (SolidCraft 0.45 and later): the entry and
- conditions: Since Gridfinity 1.4 on SolidCraft 0.45, per the README; Gridfinity 1.7.6, 2026-12-17. The picked `floor` selection is dropped before storing.

## edit-entry-rebuilds-from-stored-settings
Gridfinity edits a part by deleting it (its component, or its timeline folder, and its parameters) and running the original entry again with the stored params merged with the user's changes, in one run.
- status: checked
- basis: One community plugin's code, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs`, `edit`, `remove_part` and `rebuild` in `mod guest`
    > /// Makes stored part `name` again with `params`: its folder (sketches and features) and
- conditions: Gridfinity 1.7.6, 2026-12-17. Features the user added to the old part afterwards then fail; the reply carries a warning with their count.

## keep-sentinels-in-edit-form
Gridfinity's edit form uses sentinel values that mean "keep what the part has" (`"Keep"` in choices, 0 or -1 in numbers, empty text, `-` to clear), so a script that leaves a field out or at its sentinel changes nothing there.
- status: checked
- basis: One community plugin's manifest, code and README, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin.json` entry `edit` (field defaults and descriptions); README.md, "Edit bin"
    > In a script, a field left out or at **Keep** (0 or -1 for numbers) keeps the bin's own value.
- conditions: Gridfinity 1.7.6, 2026-12-17.

## dialog-hook-fills-edit-form-from-pick
Gridfinity's `edit` entry has `dialog_hook: true`, and its `update_fields` export, when a body is picked, reads that part's stored settings and returns `{"<field>": {"value": ...}}` for every field, so the form shows the part's current settings.
- status: checked
- basis: One community plugin's manifest and code, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin.json` entry `edit`; `plugin/src/lib.rs`, `edit_dialog` and `impl DialogGuest`
    > /// The Edit bin dialog's fields for what is picked (#20): the picked bin's own settings, or
- conditions: Gridfinity 1.7.6 on SolidCraft 0.53.0, 2026-12-17. The README says a field the user already changed is not filled in again.

## dialog-hook-hint-shows-derived-result
Gridfinity's `bin` form uses the dialog hook to put a computed hint under a field (the bin's outside size, or why the settings cannot be made), returned as `{"height": {"hint": ...}}`.
- status: checked
- basis: One community plugin's code, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1268-1280 (`bin_dialog`)
    > json!({"height": {"hint": hint}})
- conditions: Hints drawn under the field since SolidCraft 0.52, per the code comment; Gridfinity 1.7.6, 2026-12-17.

## cheaper-preview-build
When a run is a live preview, Gridfinity builds the same part without its magnet and screw holes, which take longest, so the preview keeps up; Run builds them.
- status: checked
- basis: One community plugin's code and README, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1252-1265 (`preview_params`) and line 1730; README.md, after the form description
    > The form's live preview leaves out the magnet and screw holes, which are under the part and take
- conditions: SolidCraft 0.52+ (`plugin.preview`), Gridfinity 1.7.6, 2026-12-17.

## one-component-and-folder-per-run
Gridfinity wraps each part in a component of its own (created and activated before the commands, the previous one activated again after) and groups every feature the run made into one timeline folder named like the part.
- status: checked
- basis: One community plugin's code, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1765-1812 (in `build`)
    > // One folder in the timeline, named like the body, holds everything the run made.
- conditions: Gridfinity 1.7.6, 2026-12-17. The folder and storage writes are best effort: their failure does not fail the run.

## parameters-for-edits-without-rerun
Gridfinity adds user parameters (height in units, each label's text) to the design, so the user can change those in Parameters without running the plugin again, and prefixes their names (`Bin2_`, ...) to avoid clashing with earlier parts.
- status: checked
- basis: One community plugin's README and code, first-hand for what it does.
  - [[sources/gridfinity-658edf9]], README.md, "Height as a parameter" and "Label text"; `plugin/src/lib.rs`, `Runner::name_params`
    > Change it in **Parameters** and the bin grows or shrinks with its walls,
- conditions: Gridfinity 1.7.6, 2026-12-17. On edit, the stored params are updated with the parameters' current values first.

## panel-actions-as-entries
Gridfinity's panel does all its work through ordinary manifest entries named by its widgets (`on_select`, `on_change`, button `entry`), with empty `input_schema`s and no slots, and its `on_event` export does nothing.
- status: checked
- basis: One community plugin's manifest and code, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin.json` entries `panel-refresh` to `settings-change` and `runtime.ui`; `plugin/src/lib.rs`, `impl UiGuest`
    > // the entry the event names does the work
- conditions: Gridfinity 1.7.6 on SolidCraft 0.53.0, 2026-12-17. Entries that only read are declared `read`, the rest `edit`.

## panel-data-refreshed-from-storage
Gridfinity's panel table is filled from the per-part settings in design storage, filtered to bodies still in the design, by clearing the panel's data and setting it path by path (`/parts/<i>/<key>`).
- status: checked
- basis: One community plugin's code, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs`, `panel_refresh` and `part_rows`
    > ui::clear_data(PANEL)?;
- conditions: Gridfinity 1.7.6, 2026-12-17.

## workspace-reuses-form-entries
Gridfinity's workspace has a ribbon tab of its own made of its form entries and the panel entry, docks its panel at the bottom and keeps the host's Browser panel, and leaves the other workspaces as they were.
- status: checked
- basis: One community plugin's manifest and code, first-hand; README for the user-facing effect.
  - [[sources/gridfinity-658edf9]], `plugin/src/panel.rs`, `workspace` (lines 214-222)
    > "builtin_panels": ["browser"], "on_enter": null, "on_exit": null})
- conditions: Workspaces since SolidCraft 0.51.2, per the code comment; Gridfinity 1.7.6, 2026-12-17.

## plugin-settings-in-design-storage
Gridfinity keeps its panel's Settings (defaults for its one-click parts) in the design's plugin storage under `settings`, beside the per-part `items`, so they travel with the design rather than with the user.
- status: checked
- basis: One community plugin's code and panel text, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs`, `settings_change`; `plugin/src/panel.rs`, `declarations`
    > "For the parts the Quick tab makes, kept in this design."
- conditions: Gridfinity 1.7.6, 2026-12-17.

## copy-one-cell-to-stay-in-budget
To stay inside the per-run host-call and time limits at any size, Gridfinity builds one cell and copies it with pattern commands, joining the copies once at the end, rather than building each cell.
- status: checked
- basis: The author's README and the header comment of the plate builder, first-hand.
  - [[sources/gridfinity-658edf9]], README.md, "Limits"
    > The plugin makes one cell and copies it, so the number
  - [[sources/gridfinity-658edf9]], `plugin/src/plate.rs` lines 1-9
- conditions: Gridfinity 1.7.6, 2026-12-17; the plate comment dates from before SolidCraft 0.51 changed how host time counts.

## new-parts-placed-on-free-spot
Gridfinity places a new bin or base plate (not a drawer plate, an edit or a Quick part) on the free spot nearest the origin, on the 42 mm grid, clear of the bounding boxes `inspect.measure` reports for the bodies already in the design, when its placement is Free spot and Position X and Y are left at 0.
- status: checked
- basis: One community plugin's code and README, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/src/lib.rs` lines 1716-1728 (in `build`)
    > // a new bin or plate goes on a free spot, clear of what is already there
    > if replaces.is_none() && matches!(entry, "bin" | "baseplate") && wants_free_spot(&params).map_err(&invalid)? {
  - [[sources/gridfinity-658edf9]], `package/gridfinity/plugin.json`, `placement` of `bin` and `baseplate`
    > Free spot: with Position X and Y at 0, the bin goes on the free spot nearest the origin, on the 42 mm grid, clear of what is already in the
- conditions: Gridfinity 1.7.6, 2026-12-17. Quick parts go beside everything instead, to the right, 10 mm apart (lib.rs, Quick button comment).

## feature-names-must-be-unique
A plugin must not give its sketches or features fixed `name`s: SolidCraft refuses a feature name the design already has ("another feature is called `...`"), so the entry fails, preview included, the second time it runs in a design. Leave names out (SolidCraft numbers them) or make them unique.
- status: checked
- basis: Two of our own experiments, first-hand, with two plugins: our Voronoi plugin in the app (with the owner's report of the same failure), and a community plugin, SKADIS Board Generator, whose `fit-coupon` failed with the same refusal over headless MCP after the plugin's earlier entries had run in the same design. The second shows the host's refusal again; that it was the plugin's own earlier feature that held the name is our reading of the sweep's order.
  - [[sources/experiment-voronoi-cutouts-2026-12-17]], Text item 12
  - [[sources/exp-plugin-ui-agent-survey-2026-12-17]], Text item 7, sweep (`skadis-board.fit-coupon`; `file.new` only before each plugin)
    > skadis-board.fit-coupon | "SKADIS Board Generator: command sketch.create failed: another feature is called `SKADIS profile`"
- conditions: SolidCraft v0.66.0, Windows, and solidcraft-cli 0.67.0, Linux; 2026-12-17.

## ribbon-group-button-opened-nothing
In SolidCraft v0.66.0 a `runtime.ribbon_groups` button ("Voro..." with a dropdown) opened neither its menu nor a dialog when clicked; one button per entry (no `ribbon_groups`) opened each dialog at once.
- status: checked
- basis: Our own experiment in the app (computer use) and the owner's report; one plugin, one machine. Not traced to a cause in the source.
  - [[sources/experiment-voronoi-cutouts-2026-12-17]], Text items 11 and 12
- conditions: SolidCraft v0.66.0, Windows, 2026-12-17.

## ui-test-finds-what-cli-tests-miss
`plugin test` passed every case while the plugin failed in the app's UI twice: a ribbon group button that opened nothing, and fixed feature names that broke a second run in one design. Our conclusion, not the record's: test each plugin in the real UI too, including running each entry twice in one design.
- status: checked
- basis: Our own experiment, first-hand: CLI results and UI results for the same builds.
  - [[sources/experiment-voronoi-cutouts-2026-12-17]], Text items 10, 11 and 12
- conditions: solidcraft-cli 0.67.0 and SolidCraft v0.66.0, 2026-12-17.

## form-reopening-edit-blocks-agents
OmiGears 0.51.0 and First Gear Maker 0.2.0 let a user edit a gear they made by reopening its original form, and both edit entries failed over MCP with `interactive_required`; for OmiGears neither the edit entry nor `spur`'s arguments gave the agent a way to change the existing gear (`spur` has no argument that names one; `record` was refused as unknown). Every OmiGears and First Gear Maker tool was called once with `{}` in the sweep, but none was tried as a way to change the existing gear.
- status: draft
- basis: Our own experiment, first-hand: the calls in order and their replies, and the edit entry's schema.
  - [[sources/exp-plugin-ui-agent-survey-2026-12-17]], Text item 6, Editing what a plugin made (runs/08b-edit.txt)
    > "First Gear Maker: interactive_required: opening first-gear-maker.spur requires the app form; call the entry with params instead"
  - [[sources/exp-plugin-ui-agent-survey-2026-12-17]], Text item 6, Edit entry schemas (`omigears.edit`)
    > "The gear to change: pick its body or one of its faces, and its own form opens with the inputs it was made with"
- conditions: `solidcraft-cli 0.67.0 mcp --headless`, 2026-12-17. The agent could still make a new gear with other values; changing the one in the design was what failed. First Gear Maker's `edit-gear` schema has no properties at all (item 6, Edit entry schemas), and it failed with `interactive_required` even with the gear selected (raw runs/08b-edit.txt reports "Selected in SolidCraft right now: 1 item(s)" before the call).

## gridfinity-edit-works-for-agents
Gridfinity 1.7.6's `edit` entry, which takes the part as a pick plus only the fields to change, let an agent change a bin it had made in one call: `{"bin": [<body>], "cells_x": 2}` turned the 1x1x3 bin into a 2x1x3 one.
- status: checked
- basis: Our own experiment, first-hand: the call and its reply.
  - [[sources/exp-plugin-ui-agent-survey-2026-12-17]], Text item 6, Editing what a plugin made (runs/08b-edit.txt)
    > {"err": false, "result": {"body": "Gridfinity bin 2x1x3 (83.5 x 41.5 x 25.1 mm)", "commands": 43}
- conditions: `solidcraft-cli 0.67.0 mcp --headless`, 2026-12-17. How Gridfinity's edit works inside is in `edit-entry-rebuilds-from-stored-settings` and `keep-sentinels-in-edit-form`.

## panel-selection-refusals
Entries that act on what is selected in the plugin's own panel refused an agent's call with no arguments by asking for a click or a selection there: Machinability's and Moldability's `show` ("click a finding in the panel first"), five Nomenclature entries ("select one or more parts in the table first", in French) and SendCutSend's `pick` and `use` ("select a material in the SendCutSend table first").
- status: checked
- basis: Our own experiment, first-hand: the refusals word for word. Only `{}` was tried; whether an agent could pass the panel row as an argument was not tested.
  - [[sources/exp-plugin-ui-agent-survey-2026-12-17]], Text item 7, sweep
    > machinability.show | "Machinability: click a finding in the panel first"
  - [[sources/exp-plugin-ui-agent-survey-2026-12-17]], Text item 7, sweep
    > nomenclature.toggle | "Nomenclature: sélectionnez d'abord une ou plusieurs pièces dans le tableau"
  - [[sources/exp-plugin-ui-agent-survey-2026-12-17]], Text item 7, sweep
    > sendcutsend.use | "SendCutSend: select a material in the SendCutSend table first"
- conditions: `solidcraft-cli 0.67.0 mcp --headless`, Workshop versions of 2026-12-17. TopOpt's `create-body` similarly names a panel button ("click 3. Optimize first") rather than its tool.

## refusal-lists-next-steps
TopOpt 0.13.0's `optimize`, called by an agent before setup, refused with every missing setup step in one message (three); in the same spirit, Go/No-Go 0.5.2's `check` marked a requirement on a body not made yet as pending, naming the entry that removes it and the bodies that do exist.
- status: checked
- basis: Our own experiment, first-hand: the two replies.
  - [[sources/exp-plugin-ui-agent-survey-2026-12-17]], Text item 6, TopOpt first attempt
    > "TopOpt: not ready yet: choose the design body; add at least one support; add at least one load"
  - [[sources/exp-plugin-ui-agent-survey-2026-12-17]], Text item 5
    > "pending: no body named Lid yet. If it was renamed or deleted, update or remove this requirement (remove-requirements). Bodies: Plate"
- conditions: `solidcraft-cli 0.67.0 mcp --headless`, 2026-12-17. Go/No-Go's message is part of a successful `check` result, not a refusal.

## check-result-headline-status-counts
Go/No-Go 0.5.2's `check` returns, beside its details, a one-sentence `headline`, a `status` word (`review`) and counts of requirements by outcome (passed, failed, skipped, restating sizes, unparsed, unsupported), so an agent can decide from a few keys.
- status: checked
- basis: Our own experiment, first-hand: the reply.
  - [[sources/exp-plugin-ui-agent-survey-2026-12-17]], Text item 5
    > "headline": "Requirements 4/5 passed, 1 skipped (3 of them restate sizes); no advisories; coverage assertions only (not run: section area, snap fits).",
    > "status": "review",
- conditions: `solidcraft-cli 0.67.0 mcp --headless`, 2026-12-17, after `set-requirements` and `set-intent`.

## fix-reports-gone-kept-new
Machinability 0.2.2's findings carry rule ids, severities and row numbers, and its `fix-finding` takes a finding's number and an action and replies with the findings that went, those kept, those new, and the new rating, so an agent sees the effect of a fix without another call.
- status: checked
- basis: Our own experiment, first-hand: `rate` and `fix-finding` replies (cut at 500 characters in the record).
  - [[sources/exp-plugin-ui-agent-survey-2026-12-17]], Text item 6, Machinability
    > --- machinability.fix-finding {"action": "through", "finding": 2}
    > {"err": false, "result": {"action": "through", "applied": true, "finding": 2, "gone": [{"rule_id": "MACH-HOLE-FLAT-BOTTOM",
- conditions: `solidcraft-cli 0.67.0 mcp --headless`, 2026-12-17. Its `fix-all` refused as unsupported when the part had no finding of the kind it fixes.

## catalogue-flow-by-ids
SolidParts 1.0.6 let an agent go from a text search to a placed, resized part in five calls, each taking ids the one before returned: `search` (part id), `sizes` (size id), `describe`, `insert` (component number), and `configure` on that component with a changed `Length`.
- status: checked
- basis: Our own experiment, first-hand: the calls and replies.
  - [[sources/exp-plugin-ui-agent-survey-2026-12-17]], Text item 6, SolidParts (runs/07-solidparts.txt)
    > --- solidparts.configure {"component": 1, "changes": {"Length": "35 mm"}} 7.2s
- conditions: `solidcraft-cli 0.67.0 mcp --headless`, 2026-12-17. One guess at an argument's shape failed (`solidparts.match` wanted `filters` as an object, the agent sent a list).

## most-entries-run-with-no-arguments
Called once each with `{}`, 179 of the 305 non-job command tools of the 78 Workshop plugins ran; the plugin refused 73 and the schema 53. Generators typically made a default part and replied with its body name and key dimensions.
- status: checked
- basis: Our own sweep, first-hand; "ran" means something ran with defaults, not that it did the right thing.
  - [[sources/exp-plugin-ui-agent-survey-2026-12-17]], Text item 3
    > sweep calls 366 Counter({'ok': 179, 'error': 73, 'skipped-job': 61, 'schema': 53})
  - [[sources/exp-plugin-ui-agent-survey-2026-12-17]], Text item 6, Generators with no arguments
    > "body": "Gridfinity bin 1x1x3 (41.5 x 41.5 x 25.1 mm)"
- conditions: `solidcraft-cli 0.67.0 mcp --headless`, a new design before each plugin, Workshop versions of 2026-12-17. Importer and exporter tools were not called.

## mcp-plus-failed-command-rolls-back
MCP Plus 0.1.1's README says a failing script returns ok with `error: true` and keeps the steps before the error, but a script whose host command failed came back as a plugin error, and the box it had made before failing was gone from the design.
- status: checked
- basis: Our own experiment, first-hand, against the plugin's README as quoted in the record. That the failed host command is what turned it into a plugin error is our reading, in line with the vendor's rule that a refused host call discards the run ([[claims/plugin-contract#refusal-poisons-transaction]]).
  - [[sources/exp-plugin-ui-agent-survey-2026-12-17]], Text item 4, MCP Plus README line and "run fails after a step", "design after"
    > "A failing script returns ok with `error: true`, so the steps before the error stay (a plugin error would roll the whole run back)."
  - [[sources/exp-plugin-ui-agent-survey-2026-12-17]], Text item 4, same run
    > "result": "MCP Plus: command model.edges failed: invalid parameters for `model.edges`: no body `Nope`"
- conditions: `solidcraft-cli 0.67.0 mcp --headless`, 2026-12-17. A script error that is not a failed host command (a Python exception) was not tried.

## run-leaves-names-folder-parameters-vary
After one default run on SolidCraft 0.67, plugins differ widely in what they leave: First Gear Maker, openGrid and Curve Generator name the body and group every feature in one History folder named like the thing; Sprockets and For Scale name the body but make no folder; our Voronoi Cutouts 0.1.3 leaves `Body1`, `Sketch1`, `Extrude1`, `Sketch2`, `Extrude2` with no folder; of the seven only our Lettering adds user parameters.
- status: checked
- basis: Our own experiment, first-hand: one default run per plugin, names read from `document.inspect` and `parameters.list`.
  - [[sources/exp-what-plugins-leave-2026-12-18]], "What one default run leaves", table
    > | `voronoi-cutouts.panel` | `Body1` | `Sketch1`, `Extrude1`, `Sketch2`, `Extrude2` | none | none |
- conditions: `solidcraft-cli 0.67.0 mcp --headless`, 2026-12-18, Workshop versions installed 2026-12-17, voronoi-cutouts 0.1.3, lettering 0.1.1. Names as commands report them, not as the app shows them.

## own-body-moves-with-standard-tool-and-survives-edit
A First Gear Maker gear, being its own body, moved with the standard `solid.move`, and the plugin's edit afterwards rebuilt it in place: the move stayed and the body and features were renamed for the new tooth count, while the History folder kept the old name.
- status: checked
- basis: Our own experiment, first-hand.
  - [[sources/exp-what-plugins-leave-2026-12-18]], "Moving a gear, then editing it (First Gear Maker)"
    > centre still (40, 10, 5), body and both features renamed to `Spur Gear m2 z14…`, `Move1` kept after them. The History folder kept its old name,
- conditions: SolidCraft 0.67.0 headless, 2026-12-18, First Gear Maker as on the Workshop 2026-12-17; one gear, one move, one edit.

## lettering-edit-undoes-standard-tool-move
In Lettering 0.1.1 the words follow an unconstrained construction line in their sketch; moving that line with the sketch tool moves the words, but the plugin's next Edit rebuilds them at the place it stored and reports no warning, so a move made with a standard tool is lost.
- status: checked
- basis: Our own experiment, first-hand; the letters' move is read from a small shift of the body's centre of mass that matches the move.
  - [[sources/exp-what-plugins-leave-2026-12-18]], "Moving Lettering's words, then editing them (Lettering 0.1.1)", step 3
    > its reply's `settings.place` is the original point (50, 30, 10), `warnings` is empty, and
- conditions: SolidCraft 0.67.0 headless, 2026-12-18, lettering 0.1.1, a straight line on a flat face. Dragging in the app was not tried.

## owner-rule-results-managed-with-standard-tools
The owner's rule for our plugins (2026-12-18): it must be clear what a run created; objects and parameters are named with care; the result fits the existing system and can be managed with the standard tools; and the result must stay easy to maintain and change after it is made.
- status: checked
- basis: The owner's own statement in the project thread, recorded in the experiment's notes; a decision for our plugins, not a vendor rule.
  - [[sources/exp-what-plugins-leave-2026-12-18]], Notes, "What it is and what it can establish"
    > The owner said (2026-12-18) that a plugin's result must
- conditions: Our plugins, from 2026-12-18. Written out as principles 11 to 16 in `docs/plugin-interface-principles.md`.

## place-as-parameter-expressions-survives-edit
A plugin can keep where its result sits in the design itself: on SolidCraft 0.67 sketch points, a sketch plane's origin and a text's position, angle and height accept parameter expressions, so the place follows named parameters in the Parameters table, the sketch is fully defined, and the plugin's Edit can read the place back from those parameters instead of from its own stored settings. Lettering 0.2.0 and Voronoi Cutouts 0.2.0 (cutouts) work this way, and a place changed in the Parameters table stayed after the plugin's Edit.
- status: checked
- basis: Our own experiment, first-hand: both plugins built this way, run by CLI, headless MCP and in the desktop app.
  - [[sources/exp-plugins-meet-part-c-2026-12-18]], "Changed with a standard tool, then edited by the plugin (in the app)", step 2
    > the preview and the result kept the words at x 70. On 0.1.1 this Edit put them back at the click.
  - [[sources/exp-plugins-meet-part-c-2026-12-18]], "How each plugin does it"
    > The sketch's points and the text's position, angle and height are written as
- conditions: SolidCraft 0.67.0, 2026-12-18; flat faces that line up with the world axes use world coordinates, round and slanted faces use distances on the sketch plane. Not tried on 0.66.

## edit-in-place-without-deleting-keeps-later-work
An Edit entry that changes its own sketches in place and deletes no feature keeps what the person built afterwards: Voronoi Cutouts 0.2.0 moves the outline's corners with `sketch.move_points`, swaps the hole sketch's contents with `sketch.replace` and changes thickness and depth through their parameters, so a Move, a fillet or a hole added after the panel stays, and it refuses without changing anything when a later feature would newly fail.
- status: checked
- basis: Our own experiment, first-hand; the move was checked in the app by bounding box, the refusals by the plugin's e2e cases.
  - [[sources/exp-plugins-meet-part-c-2026-12-18]], "Changed with a standard tool, then edited by the plugin (in the app)", step 1
    > the preview and the result stayed at the moved place (same bounding box),
  - [[sources/exp-plugins-meet-part-c-2026-12-18]], "How each plugin does it"
    > Edit deletes no feature. It moves the outline's corners
- conditions: SolidCraft 0.67.0, 2026-12-18, voronoi-cutouts 0.2.0. Lettering's Edit still deletes and rebuilds its own two features inside its folder.

## ui-pass-finds-what-agent-runs-miss-again
After both plugins passed every agent run (CLI and MCP), one pass through the desktop app's dialogs still found three faults: entry descriptions eight to ten lines long, a dialog that opened with a red error because its one required pick had been made optional for agents, and click positions shown to six decimals in the Parameters table.
- status: checked
- basis: Our own experiment, first-hand.
  - [[sources/exp-plugins-meet-part-c-2026-12-18]], "What the app showed that the agents' runs did not"
    > Voronoi Cutout's form no longer required Face, so the dialog opened with a red preview error
- conditions: SolidCraft 0.67.0 desktop app on the cloud sandbox, 2026-12-18.

