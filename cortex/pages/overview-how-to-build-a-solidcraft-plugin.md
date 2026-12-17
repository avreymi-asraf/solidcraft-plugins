---
type: concept
status: developing
updated: 2026-12-17
aliases: [overview, how to build a plugin, plugin workflow, from kind to publish, map of the cortex]
---
# Overview: how to build a SolidCraft plugin, from choosing a kind to publishing

## In short
Building a SolidCraft plugin is a path of six steps: choose a kind, write the manifest against the host's contract, build a WebAssembly component (for every kind that runs code), check and test it on the real host, package and install it, and publish it. Each step has its pages, listed below in order. Everything the cortex holds on that path comes from reading the vendor docs at commit 7830a1cc (v0.66.0) and three community plugins built for SolidCraft 0.46 to 0.55 (the community template, Teardrop and Gridfinity). **No step has yet been run by us**: the cortex holds no experiment (as of 2026-12-17). That is the main thing a skill written from it must not hide, and the questions at the end are what an experiment has to settle before a skill can say "do this" instead of "the docs say".

## 1. Choose a kind
A plugin is a folder with a `plugin.json` and, for every kind that runs code, one WebAssembly component; its kind follows from the capabilities it lists. A tool that changes or inspects the open design is a command plugin; a persistent list or controls is a panel on a command plugin; a file format is an importer and an exporter, two plugins; pure appearance is a theme or shader, with no component at all ([[pages/plugin-kinds-and-worlds]], [[pages/importers-and-exporters]], [[pages/panels-and-workspaces]]).

## 2. Write the manifest against the contract
- [[pages/plugin-manifest]]: the fields, read strictly and before any code runs.
- [[pages/capabilities-and-wit-versions]]: which capability and WIT version to name; the documents point to `commands@0.2` and `craft:plugin@0.2.0`.
- [[pages/commands-effects-and-transactions]]: the command allow-list, `read` against `edit`, and the one-transaction rule that decides what a failed run keeps.
- [[pages/permissions-and-grants]] and [[pages/budgets-and-limits]]: what a plugin may reach and how much it may spend; host calls (256 by default) are the budget that shapes design.
- [[pages/entry-forms-from-input-schemas]], [[pages/dialog-hooks-and-live-preview]], [[pages/entry-placement-and-agent-use]]: the form drawn from each entry's `input_schema`, code that runs while it is open, and the same entry as an agent tool.
- [[pages/plugin-data-and-storage]]: nothing survives between runs except what goes into design storage or user settings.

## 3. Build the component
- [[pages/build-methods-compared]]: which route to take. The Rust route is the only one with shipped plugins behind it.
- [[pages/method-rust-wit-bindgen-wasm-tools]], or the same route prepackaged in [[pages/method-community-template]]; [[pages/method-typescript-jco]] is so far two sentences of the vendor's, not a method.
- [[pages/build-wit-copy-and-versions]]: which `plugin.wit` to copy, which world to target, and what a version mismatch may do.

## 4. Check, test and debug
- [[pages/check-package-before-running]]: `plugin check` and `plugin.inspect`, before any code runs.
- [[pages/test-plugin-test]] and [[pages/test-case-format]]: `plugin test` runs JSON cases in `tests/` on the real host, under the real limits; `--require-cases` in CI.
- [[pages/debug-errors-budgets-and-failures]] and [[pages/check-running-plugins-headless]]: reading a failed run, and running a plugin from a CLI script for checks the test runner does not make.

## 5. Package and install
- [[pages/package-layout-and-zip]]: the folder (with `tests/`) that the tools read, and the zip (without them) that a person installs.
- [[pages/install-approval-and-grants]]: install is a review, grants are bound to a hash of the exact content, and a rebuild must be installed again.

## 6. Publish
- [[pages/publish-github-releases-and-updates]]: the GitHub release that `plugin.install` and the update check accept.
- [[pages/publish-host-version-gates]]: which host versions a release runs on; every newer manifest field is a floor.
- [[pages/publish-solidcraft-workshop]]: the Workshop listing, known only from two community files.

## What working plugins add along the way
The community pages are the practice beside the contract, each one author's (or three authors') way at SolidCraft 0.53 to 0.55: [[pages/pattern-testable-layout-and-ci]] and [[pages/test-patterns-from-community-plugins]] for steps 4 and 6; [[pages/pattern-validate-inputs-and-refuse-clearly]] for step 2's forms; [[pages/pattern-staying-inside-budgets]] and [[pages/pattern-plan-as-data-then-run]] for living within budgets and testing without the host; [[pages/pattern-results-that-fit-the-design]], [[pages/pattern-robust-geometry-from-picks]], [[pages/pattern-edit-part-from-stored-settings]] and [[pages/pattern-panel-built-on-entries]] for what a good command or panel plugin does.

## What blocks a skill
Each of these is something no experiment has established, ordered by how much of the path it holds up. This ordering is our judgment.
- [[questions/rust-route-end-to-end-experiment]]: one recorded Rust build on v0.66.0, through `plugin check` and `plugin test`. Every step above rests on reading; this is the experiment the others build on.
- [[questions/which-commands-capability-to-declare]] (narrowed) and [[questions/build-wit-version-mismatch]]: which version a new plugin names, and how far the WIT copy may differ from the host.
- [[questions/template-host-version-span]]: whether one build can span host versions, or a plugin is released per host range.
- [[questions/test-guide-describes-which-build]]: one vendor document at the same commit says there is no installer, grant UI, panels or storage; until settled, a skill should not lean on that document alone.
- [[questions/is-input-schema-enforced-before-execute]]: whether input validation in code is required or only prudent, on each path into a plugin.
- [[questions/test-failing-default-run]]: whether an uncased entry with a bug can pass CI.
- [[questions/does-jco-component-load-without-wasi]] and [[questions/how-are-shader-and-theme-plugins-built]]: whether a skill can offer any route besides Rust, and anything for the runtimeless kinds.
- [[questions/publish-release-tag-vs-manifest-version]] and [[questions/publish-what-does-the-workshop-check]]: the last step, publishing, as the host and the Workshop actually check it.

Smaller questions that refine a step rather than block it: [[questions/do-control-calls-count-against-host-calls]] (narrowed), [[questions/dialog-hook-value-patch-vs-set-values]], [[questions/are-guest-examples-in-solidcraft-source]], [[questions/host-ray-cast-command]].

## Related
- [[pages/build-methods-compared]] — the decision at step 3 in detail.
- [[pages/plugin-kinds-and-worlds]] — the decision at step 1 in detail.
