---
type: claims
---
# Patterns from community plugins

What community plugins and templates do, and what they show beyond the docs.

## community-template-endorsed-by-book
The official book recommends starting from the community-maintained template `AlpDmr/solidcraft-plugin-template`, which it describes as a working Rust command plugin with test cases, build scripts for Linux, macOS and Windows, and a GitHub Actions release workflow, and it warns to check the template's SolidCraft and WIT versions against the target.
- status: draft
- basis: The vendor's description of a third-party repository, from the outside; the template itself has not been read for this claim.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Start from a template"
    > Check the SolidCraft and WIT versions against the version you target.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. The template's own version at that time is not stated.

## template-ci-check-test-release
The community template's CI builds the plugin, runs `plugin check` and `plugin test --require-cases` on every push and pull request, and on a `v*` tag first checks that the tag equals `v` + `plugin.json`'s `version` and that `updates.github` names the repository, then publishes `<id>.zip` as a GitHub release.
- status: draft
- basis: The template's own workflow, first-hand for what it is set up to do; we have not seen it run.
  - [[sources/alpdmr-plugin-template-8eda628]], .github/workflows/ci.yml, jobs `build` and `release`
    > run: ./solidcraft-cli plugin test "dist/$PLUGIN_ID" --require-cases
    > [...] if [ "$GITHUB_REF_NAME" != "v$version" ]; then
    > [...] if [ "$repo" != "$GITHUB_REPOSITORY" ]; then
    > [...] run: gh release create "$GITHUB_REF_NAME" "dist/$PLUGIN_ID.zip" --verify-tag --title "$GITHUB_REF_NAME" --generate-notes
- conditions: Template at 8eda628, GitHub Actions, solidcraft-cli 0.55.0.

## plugin-validates-and-defaults-in-code
The template's code does not rely on the form's schema: for each field it falls back to the same default as `input_schema` when the field is missing or null, and refuses a value that is not a finite number above 0 with `invalid-input` naming the field.
- status: draft
- basis: The template's own code and manifest, first-hand; one author's choice.
  - [[sources/alpdmr-plugin-template-8eda628]], src/lib.rs, `number`
    > None | Some(Value::Null) => Ok(default),
    > [...] Some(n) if n.is_finite() && n > 0.0 => Ok(n),
  - [[sources/alpdmr-plugin-template-8eda628]], plugin.json, entry `block`
    > "length": {"type": "number", "title": "Length", "default": 40, "minimum": 0.1, "unit": "mm"},
- conditions: Template at 8eda628.

## add-entry-four-places
In the template, adding an entry touches four places: `runtime.entries` in `plugin.json`, every command it runs in `runtime.commands`, an arm of the `match` in `src/lib.rs`, and a test case in `tests/`.
- status: draft
- basis: The template author's README, first-hand for the template's layout.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Make it yours", "To add an entry"
    > 1. Add it to `runtime.entries` in `plugin.json`.
    > 2. List every SolidCraft command it runs in `runtime.commands`.
    > 3. Add its arm in `src/lib.rs`.
    > 4. Give it a test case in `tests/`.
- conditions: Template at 8eda628, Rust, one `execute` that dispatches on the entry name.

## resolve-all-picks-before-editing
Teardrop resolves every face pick through `model.faces` before its first cut, because, its author writes, each cut renumbers the faces, so a face index taken from the dialog is valid only against the model as it was before the run edits it.
- status: draft
- basis: One community plugin's code, with the reason in the author's comment; the renumbering is the author's statement about the host, not observed by us.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `teardrop`, comment before the `picks` loop; `README.md`, "How it works"
    > Every pick names its face by index, and each cut renumbers the faces, so all picks are read [...] before the first cut.
- conditions: SolidCraft 0.53.0, multi-pick edit entry. Captured 2026-12-17.

## pick-point-off-exact-face
Teardrop treats a viewport pick's `point` as approximate: on a flat face it projects the point back onto the face's exact plane (and refuses a point more than 0.5 mm off), and on a round face it trusts the `index` and uses the point only to detect a stale index.
- status: draft
- basis: One community plugin's code and comments, first-hand for the handling; that the point lies on the drawn mesh is the author's statement, and the test `new-hole-mesh-pick.json` uses a point 0.01 mm off the face.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `teardrop` (`Some("plane")` branch) and `picked_face`
    > pick point lies on the drawn mesh, so it is put back onto the exact plane. [...] A stale index (the model changed since the pick) names another face: the point tells.
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## exit-face-by-classify-walk
Having no ray-cast command among those it uses, Teardrop finds where a line leaves a body by walking it with `inspect.classify_points` in windows of 256 points (0.02 mm apart at first, the spacing doubled each window), then narrowing the exit to 1e-7 mm, and passes that point as the extrude's `to`.
- status: draft
- basis: One community plugin's code and README, first-hand; the author notes the method can step over a gap narrower than the spacing at that depth. That the host offers no ray-cast is not shown, only that this plugin uses none.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `exit_point` and `SAMPLES`; `README.md`, "How it works"
    > Points per classification call (the command takes at most 256). [...] A gap in the material narrower than the step at that depth can be stepped over.
- conditions: SolidCraft 0.53.0; `inspect.classify_points` with at most 256 points per call, per the author. Captured 2026-12-17.

## classify-centroid-hole-vs-boss
Teardrop tells the wall of a hole from the outside of a boss by classifying a point on the round face's axis (the whole wall's centroid) with `inspect.classify_points`: `outside` means air on the axis, a hole; anything else is refused as a boss or bar.
- status: draft
- basis: One community plugin's code and a test case that expects the refusal; first-hand.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `convert`; test `convert-boss-refused.json`
    > // A hole has air on its axis; a boss or a round bar has material there.
- conditions: SolidCraft 0.53.0; only for a whole round wall, whose centroid lies on its axis. Captured 2026-12-17.

## fully-defined-sketches
Teardrop leaves every sketch it makes fully defined (centre on the sketch origin, a diameter dimension, tangent constraints, angle dimensions to the sketch's x axis, horizontal flats with a distance dimension), checks `dof` after `sketch.solve`, and so leaves dimensions the user can edit in the timeline afterwards.
- status: draft
- basis: One community plugin's code and README, first-hand for what it builds; the editability is the author's statement.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `cut`; `README.md`, "How it works"
    > Each sketch is fully defined (no degree of freedom left) [...] The dimensions hold the numbers from the dialog. You can edit them in the sketch afterwards
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## empty-changed-bodies-as-error
Teardrop treats a `solid.extrude` reply whose `changed_bodies` is missing or empty as a failure of the run (`invalid_input` on `faces`: the hole "cuts nothing"), rather than as success.
- status: draft
- basis: One community plugin's code, first-hand.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, end of `cut`
    > if reply["changed_bodies"].as_array().is_none_or(|b| b.is_empty()) {
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## invalid-input-names-the-pick
Teardrop reports a user's mistake as `invalid_input` naming the field, down to the pick (`faces[i]`), with a sentence that says what to do instead, and uses `trap` only for a host reply it cannot use.
- status: draft
- basis: One community plugin's code, first-hand; its refusal test cases match on words of the message.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `teardrop` (`let field = format!("faces[{i}]")`), `invalid`, `run`, `first_curve`
    > PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() })
- conditions: craft:plugin@0.2.0. Captured 2026-12-17.

## requested-limits-teardrop
Teardrop asks in its manifest for 1,000,000,000 fuel, 32 MiB of memory and a 5,000 ms deadline for a run that may cut several holes, each with a classify walk and a sketch.
- status: draft
- basis: One community plugin's shipped manifest, first-hand for what it asks; whether these limits are needed or generous is not shown.
  - [[sources/teardrop-holes-314b7d0]], `package/plugin.json`, `runtime.limits`
    > "limits": {"fuel": 1000000000, "memory_mib": 32, "deadline_ms": 5000}
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.
