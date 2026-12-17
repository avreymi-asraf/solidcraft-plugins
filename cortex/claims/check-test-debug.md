---
type: claims
---
# Check, test and debug

How a plugin is checked and tested, what the test files look like, and what fails.

## check-then-test-require-cases
Teardrop's README checks the built plugin folder with `solidcraft-cli plugin check teardrop-holes` and then runs `solidcraft-cli plugin test teardrop-holes --require-cases`.
- status: draft
- basis: The plugin author's instructions, first-hand for this author's routine; we have not run them.
  - [[sources/teardrop-holes-314b7d0]], `README.md`, section "Build and test"
    > solidcraft-cli plugin check teardrop-holes solidcraft-cli plugin test teardrop-holes --require-cases
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## test-case-file-format
A Teardrop test case is a JSON file in the plugin folder's `tests/` with `entry`, `design` (the file name of a design in the same folder), `params` (picks given as `{"type": "face", "body", "point"}`, with or without `index`) and `expect`, which holds `reply.result` and `model` checks (`body_count`, `total.volume_mm3`, `bodies[].center_of_mass`).
- status: draft
- basis: One community plugin's test files, first-hand; we have not run them, so not shown which keys the runner requires.
  - [[sources/teardrop-holes-314b7d0]], `tests/teardrop-through.json`, `tests/diameter-from-picked-hole.json`
    > "design": "block.json", [...] "volume_mm3": 15160.951377451915
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## test-design-file-format
The designs Teardrop's tests run on are small saved design files in `tests/` (format `"solidcraft/76"`) built from features such as `box`, `shell`, `hole` and `cylinder`.
- status: draft
- basis: One community plugin's test designs, first-hand (one stored, three seen in the snapshot).
  - [[sources/teardrop-holes-314b7d0]], `tests/block.json`
    > "format": "solidcraft/76",
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## refusal-test-cases
A Teardrop test case can expect a refusal: `"expect": {"error": "invalid_input", "message": "<words>"}`, where the words are part of the plugin's message (e.g. "boss", "straight up or down").
- status: draft
- basis: One community plugin's test files compared by us with its code's messages, first-hand; that `message` matches a part of the text is our reading of the cases, since the code's messages are longer than the expected words.
  - [[sources/teardrop-holes-314b7d0]], `tests/vertical-refused.json`, `tests/convert-boss-refused.json`; `lib.rs`, `sketch_axes`, `convert`
    > "error": "invalid_input", "message": "straight up or down"
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## partial-reply-expectations
Teardrop's test cases list only some of the reply's keys under `expect.reply.result` (e.g. each item of `features` with only `kind` and `diameter`, where the plugin also returns `sketch`, `feature`, `dof` and `length`).
- status: draft
- basis: One community plugin's test files compared by us with what its code returns; first-hand. That the runner matches subsets follows only if these cases pass, which we have not run.
  - [[sources/teardrop-holes-314b7d0]], `tests/convert-all-both-walls-picked.json`; `lib.rs`, `cut` and `convert`
    > "kind": "converted", "diameter": 6
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## expectations-from-geometry
Teardrop's expected volumes and centres of mass are worked out from the profile's geometry in a Python script (`src/expected.py`), not taken from a run of the plugin, so a test cannot pass by recording whatever the plugin did.
- status: draft
- basis: The author's README and the script, first-hand; the second half of the sentence is the consequence of the first.
  - [[sources/teardrop-holes-314b7d0]], `README.md`, "Build and test"; `source/src/expected.py`
    > Each case checks the resulting volume, and some the centre of mass, against values worked out from the profile's geometry in `src/expected.py`, not taken from a run.
- conditions: 25 cases on four test designs, Teardrop 1.1.0. Captured 2026-12-17.
