# Cortex index

> The map: one line per page, claims file and open question, under the area it belongs to. Updated in the same commit as the change.

## Plugin kinds and contract
- Claims: [[claims/plugin-contract]]: plugin kinds, capabilities and WIT worlds, manifest fields, entry effects, permissions, limits, storage, importers and exporters, panels
- Claims: [[claims/dialogs-and-inputs]]: input schemas and dialogs, `x-solidcraft-*` annotations, conditions, dialog hooks, selection and folder fields, preview, placement, entries as agent tools

## Build methods and toolchains
- Claims: [[claims/build-methods]]: languages, toolchains, build target, component wrapping, crate setup, WIT files and binding generators

## Check, test and debug
- Claims: [[claims/check-test-debug]]: `plugin check`, `plugin test`, test cases, error kinds, budgets, diagnosing failures

## Package, install and publish
- Claims: [[claims/package-publish]]: the zip, install review and hashes, grants, GitHub releases and updates, host-version gates, Workshop publishing

## Patterns from community plugins
- Claims: [[claims/community-patterns]]: what working community plugins and the template do that the docs do not say
- [[pages/pattern-plan-as-data-then-run]]: Gridfinity's host-free command plan and small runner, and what it buys (native tests, printable plan, check before acting)
- [[pages/pattern-testable-layout-and-ci]]: how the template, Teardrop and Gridfinity arrange code, tests and CI; adding an entry; releasing from a tag
- [[pages/pattern-validate-inputs-and-refuse-clearly]]: defaults and validation in code, `invalid_input` naming the field or pick, hints before Run
- [[pages/pattern-robust-geometry-from-picks]]: Teardrop's handling of face picks, stale indices and `classify_points` probes
- [[pages/pattern-results-that-fit-the-design]]: what a run leaves behind: fully defined sketches, user parameters, one component and folder, free-spot placement
- [[pages/pattern-edit-part-from-stored-settings]]: Gridfinity's edit entry: stored per-part settings, prefilled form, keep-sentinels, check then rebuild
- [[pages/pattern-staying-inside-budgets]]: copying one cell, counting host calls, cheaper previews, long jobs, what small plugins ask for
- [[pages/pattern-panel-built-on-entries]]: Gridfinity's panel and workspace made of ordinary entries and stored data
- Question: [[questions/is-input-schema-enforced-before-execute]]: does the host apply `input_schema` before `execute`, on which path?
- Question: [[questions/host-ray-cast-command]]: is there a command that gives where a line leaves a body?

## Open questions
- [[questions/which-commands-capability-to-declare]]: target `commands@0.1` or `commands@0.2` in a new plugin?
