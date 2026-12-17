---
type: claims
---
# Patterns from community plugins

What working community plugins and templates do that the docs do not say.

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
