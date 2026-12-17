# Cortex index

> The map: one line per page, claims file and open question, under the area it belongs to. Updated in the same commit as the change.

## Plugin kinds and contract
- Claims: [[claims/plugin-contract]]: plugin kinds, capabilities and WIT worlds, manifest fields, entry effects, permissions, limits, storage, importers and exporters, panels
- Claims: [[claims/dialogs-and-inputs]]: input schemas and dialogs, `x-solidcraft-*` annotations, conditions, dialog hooks, selection and folder fields, preview, placement, entries as agent tools

## Build methods and toolchains
- Claims: [[claims/build-methods]]: languages, toolchains, build target, component wrapping, crate setup, WIT files and binding generators

## Check, test and debug
- Claims: [[claims/check-test-debug]]: `plugin check`, `plugin test`, test cases, error kinds, budgets, diagnosing failures
- [[pages/check-package-before-running]]: what `plugin check` and `plugin.inspect` catch before any code runs, and the approval hash
- [[pages/test-plugin-test]]: how `plugin test` runs cases on the real host; grants, `--require-cases`, folder not zip
- [[pages/test-case-format]]: the fields of a test case, how expectations match, testing refusals and panel events
- [[pages/debug-errors-budgets-and-failures]]: error kinds, `exhausted` against `over_ceiling`, reading usage, panic hook, log tail, first-run timing
- [[pages/check-running-plugins-headless]]: getting `solidcraft-cli`, inspect-and-run scripts, `--plugin-limits`, the desktop route
- [[pages/test-patterns-from-community-plugins]]: where expected values come from, refusal and panel tests, manifest checks in the template, Teardrop and Gridfinity
- Open: [[questions/test-guide-describes-which-build]]: the plugin test guide at 7830a1cc says no installer, grants UI, panels or storage; the rest of the docs and community plugins say otherwise
- Open: [[questions/test-failing-default-run]]: does a failing default run of an uncased entry count as a failure or a skip?
- Open: [[questions/test-schema-enforced-before-execute]]: are input-schema bounds enforced before the plugin runs, under `plugin test`, MCP and the dialog?

## Package, install and publish
- Claims: [[claims/package-publish]]: the zip, install review and hashes, grants, GitHub releases and updates, host-version gates, Workshop publishing

## Patterns from community plugins
- Claims: [[claims/community-patterns]]: what working community plugins and the template do that the docs do not say

## Open questions
- [[questions/which-commands-capability-to-declare]]: target `commands@0.1` or `commands@0.2` in a new plugin?
