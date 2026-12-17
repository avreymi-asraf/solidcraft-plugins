# Cortex index

> The map: one line per page, claims file and open question, under the area it belongs to. Updated in the same commit as the change.

- [[pages/overview-how-to-build-a-solidcraft-plugin]]: start here: the path from choosing a kind to publishing, the area pages in order, and the questions that block a skill

## Plugin kinds and contract
- Claims: [[claims/plugin-contract]]: plugin kinds, capabilities and WIT worlds, manifest fields, entry effects, permissions, limits, storage, importers and exporters, panels
- [[pages/plugin-kinds-and-worlds]]: which kinds exist (command, panel, importer, exporter, screen, theme, shader), their worlds, and when each is the right one
- [[pages/plugin-manifest]]: `plugin.json` field by field: identity, capabilities, the `runtime` block, entries and slots
- [[pages/capabilities-and-wit-versions]]: how the host checks capability and WIT versions, what 0.2 changed, which version to name
- [[pages/commands-effects-and-transactions]]: `commands.run`, the allow-list, read and edit entries, the one-transaction rule, what a run leaves, runs from agents
- [[pages/permissions-and-grants]]: no network or WASI, command groups, folders and `grant:` paths, clock, consent hash
- [[pages/budgets-and-limits]]: fuel, memory, deadline and host calls, requests against ceilings, jobs, cancelling
- [[pages/importers-and-exporters]]: the importer and exporter worlds, design output, loss reports, limits
- [[pages/panels-and-workspaces]]: docked panels, buttons and forms, listeners, workspaces, screens
- [[pages/plugin-data-and-storage]]: design storage and per-user settings
- Claims: [[claims/dialogs-and-inputs]]: input schemas and dialogs, `x-solidcraft-*` annotations, conditions, dialog hooks, selection and folder fields, preview, placement, entries as agent tools
- [[pages/entry-forms-from-input-schemas]]: how an `input_schema` becomes a dialog: field order, `oneOf` choices, `mm` lengths, conditions, selection and folder fields, `$defs`, icons; why the plugin still validates in code
- [[pages/dialog-hooks-and-live-preview]]: `dialog_hook` / `update-fields` setup and patches, the hook's pre-run call for scripts and MCP, live preview without grants, `plugin.preview`
- [[pages/entry-placement-and-agent-use]]: slots and what they really add, `host_ui: false`, entries run without a form, entries as strict MCP tools, and what worked and broke when an agent ran the 78 Workshop plugins over MCP

## Build methods and toolchains
- Claims: [[claims/build-methods]]: languages, toolchains, build target, component wrapping, crate setup, WIT files and binding generators
- [[pages/build-methods-compared]]: which method to choose, what each rests on, and that none has been run by us yet
- [[pages/method-rust-wit-bindgen-wasm-tools]]: the Rust route end to end (crate, wit-bindgen, `wasm32-unknown-unknown`, `wasm-tools component new`), its failure messages and community practices
- [[pages/method-community-template]]: starting from `AlpDmr/solidcraft-plugin-template`: what it fixes, its version gap and its pitfalls
- [[pages/method-typescript-jco]]: the JavaScript/TypeScript route with jco: the vendor's two sentences, and what is unknown
- [[pages/build-wit-copy-and-versions]]: which WIT to copy, which world to target, and what a version mismatch does

## Check, test and debug
- Claims: [[claims/check-test-debug]]: `plugin check`, `plugin test`, test cases, error kinds, budgets, diagnosing failures
- [[pages/check-package-before-running]]: what `plugin check` and `plugin.inspect` catch before any code runs, and the approval hash
- [[pages/test-plugin-test]]: how `plugin test` runs cases on the real host; grants, `--require-cases`, folder not zip
- [[pages/test-case-format]]: the fields of a test case, how expectations match, testing refusals and panel events
- [[pages/debug-errors-budgets-and-failures]]: error kinds, `exhausted` against `over_ceiling`, reading usage, panic hook, log tail, first-run timing
- [[pages/check-running-plugins-headless]]: getting `solidcraft-cli`, inspect-and-run scripts, `--plugin-limits`, the desktop route
- [[pages/test-patterns-from-community-plugins]]: where expected values come from, refusal and panel tests, manifest checks in the template, Teardrop and Gridfinity

## Package, install and publish
- Claims: [[claims/package-publish]]: the zip, install review and hashes, grants, GitHub releases and updates, host-version gates, Workshop publishing
- [[pages/package-layout-and-zip]]: what the package folder and the zip hold, the layouts and limits the host accepts, and why tests stay out
- [[pages/install-approval-and-grants]]: the routes in, the dry run and its hashes, what `approve` may contain, why a rebuild must be reinstalled, grants versus run consent
- [[pages/publish-github-releases-and-updates]]: how a GitHub release must look to be installed from a URL or offered as an update, and a release pipeline
- [[pages/publish-host-version-gates]]: which SolidCraft versions a release runs on: unknown-field refusal, `min_host_version`, `extensions`, one release per host range
- [[pages/publish-solidcraft-workshop]]: the `solidcraft-workshop.json` listing as two community plugins write it, and where it does not match the manifest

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

## Look and feel
- Page: [[pages/plugin-design-language]]: how a plugin looks and reads like part of SolidCraft (words, placement, icons); the guide is `design-language/README.md`
- Claims: [[claims/design-language]]: what the host draws, no styling hooks, case and wording, the host's icon parser, the app's icon style

## Open questions
Build methods and versions:
- [[questions/rust-route-end-to-end-experiment]]: the first recorded Rust build on v0.66.0, through `plugin check` and `plugin test`
- [[questions/which-commands-capability-to-declare]]: target `commands@0.1` or `commands@0.2` in a new plugin? (narrowed: the docs point to 0.2; an experiment remains)
- [[questions/build-wit-version-mismatch]]: does the host refuse only another WIT package version, or also a copy from another release?
- [[questions/template-host-version-span]]: does the template's 0.50.0-to-0.55.0 span hold, and does it run on 0.66.0?
- [[questions/does-jco-component-load-without-wasi]]: does the jco route pass `plugin check` and fit the budget?
- [[questions/how-are-shader-and-theme-plugins-built]]: no-runtime kinds; sources not yet added
- [[questions/are-guest-examples-in-solidcraft-source]]: the book and the test guide disagree on official examples in the source

Contract, forms and budgets:
- [[questions/test-guide-describes-which-build]]: the plugin test guide at 7830a1cc says no installer, grant UI, panels or storage; the other docs and community plugins say otherwise
- [[questions/is-input-schema-enforced-before-execute]]: does the host apply `input_schema` bounds before `execute`, under `plugin test`, scripts, MCP and the dialog?
- [[questions/dialog-hook-value-patch-vs-set-values]]: does a dialog hook's `value` patch overwrite what the user or a script set?
- [[questions/do-control-calls-count-against-host-calls]]: do progress and cancel checks spend the 256 host calls? (narrowed: v0.66.0 docs say only `progress` does)
- [[questions/host-ray-cast-command]]: is there a command that gives where a line leaves a body?
- [[questions/contract-manifest-size-cap]]: is `plugin.json` capped at 16 KiB (runtime reference, book) or 128 KiB (plugin reference)?
- [[questions/contract-ceiling-vs-install-approval]]: does a request above the host ceiling run once approved at install, or only after the user raises the ceiling?
- [[questions/pattern-gridfinity-refusal-shape]]: does Gridfinity refuse bad input with `invalid_input` naming the field, as the template and Teardrop do?

Testing and publishing:
- [[questions/test-failing-default-run]]: does a failing default run of an uncased entry count as a failure or a skip?
- [[questions/publish-release-tag-vs-manifest-version]]: must a release tag equal the packaged `version` for an update to be offered?
- [[questions/publish-what-does-the-workshop-check]]: what the Workshop requires of `solidcraft-workshop.json`, what it checks, and what its `permissions` mean
- [[questions/publish-update-offer-host-version-gate]]: is an installed plugin offered an update whose `min_host_version` its host does not meet?
- [[questions/publish-install-zip-top-folder]]: does `plugin.install` accept a zip with `plugin.json` inside one top-level folder (reference) or only at the root (our MCP survey, 0.67.0)?
