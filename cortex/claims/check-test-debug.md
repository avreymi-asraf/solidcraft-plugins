---
type: claims
---
# Check, test and debug

How a plugin is checked, tested on the host and debugged, and what fails along the way.

## host-tests-as-json-cases-in-package
Gridfinity keeps host tests as JSON files in `package/<id>/tests/`, each naming an `entry`, its `params`, optionally a `design` file to start from, and an `expect` of either the model (body count, total volume, tolerance) or an error (kind and message), and runs them with `solidcraft-cli plugin test package/<id>`.
- status: draft
- basis: One community plugin's README and its test files, first-hand for its own use; we did not run them.
  - [[sources/gridfinity-658edf9]], README.md, "Build", last paragraph
    > `solidcraft-cli plugin test package/gridfinity` runs each one on the real host and checks the body count and volume.
  - [[sources/gridfinity-658edf9]], `package/gridfinity/tests/bin-3x2x6.json`, `edit-height.json` (with `"design": "one-bin.sc"`), `edit-unknown-body.json` (expects `"error": "invalid_input"`)
- conditions: Test cases for SolidCraft 0.46.2 and later, per the README; 32 cases at Gridfinity 1.7.6, 2026-12-17.

## panel-events-tested-as-entries
A panel event is tested on the host like any entry: Gridfinity's test for its Settings form calls the `settings-change` entry with the event as `params` (`panel`, `event`, `path`, `row`, `value`).
- status: draft
- basis: One community plugin's test file, first-hand; not run by us.
  - [[sources/gridfinity-658edf9]], `package/gridfinity/tests/settings-change.json`
    > "params": {"panel": "parts", "event": "change", "path": "/settings/magnets", "row": null, "value": {"flag": true}},
- conditions: Gridfinity 1.7.6 on SolidCraft 0.53.0, 2026-12-17.

## manifest-ui-generated-and-checked-by-test
Gridfinity generates its panel and workspace declarations in Rust, prints them with `cargo run --example panel_ui` for `plugin.json`'s `runtime.ui`, and a unit test fails when the manifest's `runtime.ui` or entries differ from the code.
- status: draft
- basis: One community plugin's example and test, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/examples/panel_ui.rs`; `plugin/src/panel.rs` lines 287-296 (`manifest_has_the_panel`)
    > assert_eq!(m["runtime"]["ui"], declarations());
- conditions: Gridfinity 1.7.6, 2026-12-17. The same declarations are returned by the `describe` export (lib.rs `impl UiGuest`), so manifest and component agree by construction.

## plan-printed-as-script-for-debugging
Gridfinity can print the host commands an entry would run, as a SolidCraft command script, with `cargo run --example plan -- <entry> '<params json>'`, for timing and debugging outside the plugin.
- status: draft
- basis: One community plugin's example file and README, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/examples/plan.rs` lines 1-2
    > //! Print the commands an entry would run, as a SolidCraft script (for timing and debugging):
- conditions: Gridfinity 1.7.6, 2026-12-17. Symbolic steps (`@pattern`, `@created`) stay unresolved in the printed script.

## volumes-checked-against-reference-generator
Gridfinity's expected shapes were checked by comparing the volumes the host reports for plugin runs with those of a separate Python generator that writes the same command scripts, and by measuring STL exports.
- status: draft
- basis: The author's README and their recorded volumes file; first-hand by the author, not repeated by us.
  - [[sources/gridfinity-658edf9]], README.md, "Layout"
    > `gen/gridfinity.py` the reference generator (writes SolidCraft command scripts; `gen/reference/`
  - [[sources/gridfinity-658edf9]], `gen/volumes.json`, `note`
- conditions: Volumes recorded on SolidCraft 0.41.0, per the note; Gridfinity 1.7.6, 2026-12-17.
