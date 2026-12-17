---
type: concept
status: developing
updated: 2026-12-17
aliases: [plugin test, solidcraft-cli plugin test, --require-cases, host tests]
---
# `plugin test`: running a plugin's cases on the real host

## In short
`solidcraft-cli plugin test <folder>` is the host-side test runner. Per the vendor's tutorial and reference at 7830a1cc (v0.66.0), it checks the package as `plugin check` does, installs it into a scratch folder with SolidCraft's own installer, and runs each JSON case in `tests/` on a new session through the same `plugin.run`, `file.import` or `file.export` the app uses, under the real limits, without installing anything for the user ([[claims/check-test-debug#plugin-test-uses-real-installer-and-limits]], [[claims/check-test-debug#plugin-test-cases]]). Two community plugins in the cortex use it: the template, whose README describes it for 0.50–0.55 (second-hand on the CLI's behaviour), and Teardrop, whose README runs it on 0.53 ([[claims/check-test-debug#plugin-test-runs-cases-on-real-design]], [[claims/check-test-debug#check-then-test-require-cases]]). Gridfinity appears to use it from 0.46.2 on, but that rests on a draft claim not yet checked against its source ([[claims/check-test-debug#host-tests-as-json-cases-in-package]], unverified). So community authors were using it before v0.66.0, from 0.53 at the latest; whether it is the standard route is not shown, and nobody in the cortex has yet run it themselves.

## How it runs
- **Get the CLI.** `solidcraft-cli` comes with the app, per the template's README for 0.50.0 and later, second-hand on what the app ships ([[claims/check-test-debug#solidcraft-cli-ships-with-app]]). For CI, the template downloads a Linux x86-64 tarball from the vendor's GitHub release of the pinned version; we have not seen that workflow run, so the asset name is unconfirmed ([[claims/check-test-debug#solidcraft-cli-linux-release-tarball]]). The tutorial's CI also pins a matching CLI to the WIT it builds against ([[claims/package-publish#ci-check-and-test-require-cases]]).
- **Grants.** Each case runs with everything the manifest asks for, as Install would approve it, unless the case sets `grants`; `"grants": {}` is how a refusal is tested ([[claims/check-test-debug#test-grants-default-all-requested]]). The reference adds that each case gets its own temporary settings folder and its grants are stored as an install stores them ([[claims/check-test-debug#plugin-test-cases]]).
- **Entries without a case.** An entry with no case is run once on its defaults when it needs nothing else, and is otherwise reported as skipped; `--require-cases` makes a skipped entry fail the run, and both vendor docs and the template recommend it in CI ([[claims/check-test-debug#require-cases-in-ci]]); the template's CI runs it on pull requests and on pushes to `main` and `v*` tags; its comment and README say "every push", but the workflow's `on:` block is narrower ([[claims/community-patterns#template-ci-check-test-release]]). Entries that refuse their defaults (the tutorial's panel entries) therefore need their own cases. What happens when a default run fails, rather than being skipped, is stated in none of the vendor reference, the tutorial or the template ([[claims/check-test-debug#require-cases-in-ci]]): [[questions/test-failing-default-run]].
- **Folder, not zip.** Given a `.zip`, it runs only the `tests/` inside it, and the release zip leaves `tests/` out, so test the folder ([[claims/check-test-debug#test-the-folder-not-the-zip]], [[claims/package-publish#zip-holds-manifest-and-component-not-tests]]).
- **Output.** It exits with an error when a case fails; `--json` gives per-case results as data, and `--out DIR` keeps each case's resulting design and log, the first place to look when a case fails ([[claims/check-test-debug#plugin-test-out-dir-and-json]]).

The case files themselves are on [[pages/test-case-format]].

## What it does not cover
Reasoning from what the docs say it runs: `plugin test` exercises one entry per case on a fresh session. It does not exercise what the vendor's own acceptance test for its example adds around a run — undo, redo, save and reopen ([[claims/check-test-debug#vendor-acceptance-test-shape]]) — nor the desktop's own route of sending `plugin.run` ([[claims/check-test-debug#desktop-needs-standalone-plugin-run]]). Where a plugin's correctness depends on those, a headless script is the tool ([[pages/check-running-plugins-headless]]).

The template's negative-length case suggests that `plugin test` passes parameters outside the schema's `minimum` to the plugin unchanged, so a plugin must validate its own inputs; this is an inference from what the test expects ([[claims/check-test-debug#schema-minimum-not-enforced-before-execute]]), open in [[questions/is-input-schema-enforced-before-execute]].

## Where it stops holding
- The process description is the vendor's at 7830a1cc; the community READMEs describe it from the outside. Nothing has been run by us.
- The plugin test guide at the same commit tests through inspect-and-run scripts ([[claims/check-test-debug#cli-script-runs-plugin]], [[claims/check-test-debug#vendor-acceptance-test-shape]]); which build it describes is open ([[questions/test-guide-describes-which-build]]).

## Related
- [[pages/check-package-before-running]] — the check it repeats first.
- [[pages/test-case-format]] — what a case says.
- [[pages/test-patterns-from-community-plugins]] — how working plugins use it.
- [[pages/debug-errors-budgets-and-failures]] — reading a failed case.
- [[pages/package-layout-and-zip]] — the runner reads the package folder with its `tests/`, which the release zip leaves out.
- [[pages/pattern-testable-layout-and-ci]] — `plugin check` and `plugin test --require-cases` wired into CI by the template.
- [[pages/importers-and-exporters]] — importer and exporter cases run through `file.import` and `file.export`.
