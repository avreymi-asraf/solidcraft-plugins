# Cortex index

> The map: one line per page, claims file and open question, under the area it belongs to. Updated in the same commit as the change.

## Plugin kinds and contract
- Claims: [[claims/plugin-contract]]: plugin kinds, capabilities and WIT worlds, manifest fields, entry effects, permissions, limits, storage, importers and exporters, panels
- Claims: [[claims/dialogs-and-inputs]]: input schemas and dialogs, `x-solidcraft-*` annotations, conditions, dialog hooks, selection and folder fields, preview, placement, entries as agent tools
- [[pages/entry-forms-from-input-schemas]]: how an `input_schema` becomes a dialog: field order, `oneOf` choices, `mm` lengths, conditions, selection and folder fields, `$defs`, icons; why the plugin still validates in code
- [[pages/dialog-hooks-and-live-preview]]: `dialog_hook` / `update-fields` setup and patches, the hook's pre-run call for scripts and MCP, live preview without grants, `plugin.preview`
- [[pages/entry-placement-and-agent-use]]: slots and what they really add, `host_ui: false`, entries run without a form, entries as strict MCP tools

## Build methods and toolchains
- Claims: [[claims/build-methods]]: languages, toolchains, build target, component wrapping, crate setup, WIT files and binding generators

## Check, test and debug
- Claims: [[claims/check-test-debug]]: `plugin check`, `plugin test`, test cases, error kinds, budgets, diagnosing failures

## Package, install and publish
- Claims: [[claims/package-publish]]: the zip, install review and hashes, grants, GitHub releases and updates, host-version gates, Workshop publishing

## Patterns from community plugins
- Claims: [[claims/community-patterns]]: what working community plugins and the template do that the docs do not say

## Open questions
- [[questions/dialog-hook-value-patch-vs-set-values]]: does a dialog hook's `value` patch overwrite what the user or a script set?
- [[questions/which-commands-capability-to-declare]]: target `commands@0.1` or `commands@0.2` in a new plugin?
