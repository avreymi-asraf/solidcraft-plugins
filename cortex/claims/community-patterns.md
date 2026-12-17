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
