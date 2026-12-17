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
- [[pages/package-layout-and-zip]]: what the package folder and the zip hold, the layouts and limits the host accepts, and why tests stay out
- [[pages/install-approval-and-grants]]: the routes in, the dry run and its hashes, what `approve` may contain, why a rebuild must be reinstalled, grants versus run consent
- [[pages/publish-github-releases-and-updates]]: how a GitHub release must look to be installed from a URL or offered as an update, and a release pipeline
- [[pages/publish-host-version-gates]]: which SolidCraft versions a release runs on: unknown-field refusal, `min_host_version`, `extensions`, one release per host range
- [[pages/publish-solidcraft-workshop]]: the `solidcraft-workshop.json` listing as two community plugins write it, and where it does not match the manifest

## Patterns from community plugins
- Claims: [[claims/community-patterns]]: what working community plugins and the template do that the docs do not say

## Open questions
- [[questions/which-commands-capability-to-declare]]: target `commands@0.1` or `commands@0.2` in a new plugin?
- [[questions/publish-what-does-the-workshop-check]]: what the Workshop requires of `solidcraft-workshop.json`, what it checks, and what its `permissions` mean
- [[questions/publish-release-tag-vs-manifest-version]]: must a release tag equal the packaged `version` for an update to be offered?
