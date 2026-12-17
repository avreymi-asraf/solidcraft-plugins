---
type: concept
status: developing
updated: 2026-12-17
aliases: [repository layout, code structure for testing, CI, template, adding an entry, test before build]
---
# A layout that tests itself: repository, build and CI

## In short
All three community codebases carry test cases for the host's `plugin test`. They differ in how much they can test without the host. The template (AlpDmr, 8eda628) wires `plugin check` and `plugin test --require-cases` into CI and refuses to release a tag that does not match the manifest. Teardrop (1.1.0) runs the same two commands by hand; its README says its expected values are computed from geometry, which its script shows for the block-design cases only. Gridfinity (1.7.6) adds native Rust tests of a host-free core, run before every build. These are three authors' routines, read from their files. We have run none of them. The vendor's book points newcomers to the template but says to check its versions ([[claims/community-patterns#community-template-endorsed-by-book]]).

## The common core: check, then test with cases
- The template's CI builds the plugin and runs `plugin check` and `plugin test --require-cases` on pull requests and on pushes to `main` and to `v*` tags. The workflow's comment and the README say "every push", but its `on:` block is narrower ([[claims/community-patterns#template-ci-check-test-release]]).
- Teardrop's README gives the same two steps ([[claims/check-test-debug#check-then-test-require-cases]]). By the template author's account, `--require-cases` fails an entry that has neither a test case nor defaults enough to run ([[claims/check-test-debug#require-cases-in-ci]]).
- Gridfinity keeps its host tests as JSON cases in the package and runs them with `plugin test` ([[claims/check-test-debug#host-tests-as-json-cases-in-package]], a draft), but its build script does not run them ([[claims/build-methods#build-script-tests-before-building]]).

## Making expectations trustworthy
A host test only means something if its expected values did not come from the plugin's own run. Teardrop's README says the expected volumes are worked out from the profile's geometry by a script. The script shows this only for its block design ([[claims/check-test-debug#expectations-from-geometry]]). Gridfinity's author compared volumes with a separate reference generator, and cross-sections of STL exports, on SolidCraft 0.41.0 ([[claims/check-test-debug#volumes-checked-against-reference-generator]]). Both authors went to the trouble of an independent oracle. The cortex records no case where a recorded expectation hid a bug, so how much this matters is our judgment.

## Code arranged for testing
- **A host-free core (Gridfinity).** The crate is `cdylib` + `rlib`, and only the bindings and guest exports are tied to `wasm32`, so planning code is tested natively ([[claims/build-methods#cdylib-plus-rlib-for-native-tests]]). `build.sh` runs `cargo test` before building ([[claims/build-methods#build-script-tests-before-building]]). The panel and workspace declarations are generated in code and checked against the manifest by a unit test ([[claims/check-test-debug#manifest-ui-generated-and-checked-by-test]]). See [[pages/pattern-plan-as-data-then-run]] for the design that makes this possible.
- **One dispatch, four places to touch (template).** In the template, adding an entry means editing `runtime.entries`, `runtime.commands`, an arm of the `match` in `src/lib.rs`, and a test case in `tests/` ([[claims/community-patterns#add-entry-four-places]]). Each place can be forgotten. Gridfinity's generated-UI test fails when the manifest's `runtime.ui` differs from the code or a panel entry is missing or has another effect ([[claims/check-test-debug#manifest-ui-generated-and-checked-by-test]]). As we read it, a test of that kind would guard against such drift, but Gridfinity's covers only the panel's declarations and entries, and nothing says the author wrote it for that reason.

## Releasing from CI
On a `v*` tag, the template first checks that the tag is `v` + the manifest's `version` and that `updates.github` names the repository, and only then publishes `<id>.zip` as a GitHub release ([[claims/community-patterns#template-ci-check-test-release]]). The author's reason is that the host offers a release as an update only under those conditions. That is second-hand on the host ([[claims/package-publish#github-release-updates-need-matching-tag-and-repo]]).

## Where it stops holding
- The template targets SolidCraft 0.50.0 to 0.55.0 at once ([[claims/build-methods#template-host-version-span]]). Teardrop and Gridfinity target 0.53.0. The vendor docs are at v0.66.0. A skill can take these routines as starting points, but they are read from files and none has been seen to run here; it should check each step against the CLI of the host version it targets.

## Related
- [[pages/pattern-plan-as-data-then-run]]: the host-free core.
- [[pages/pattern-validate-inputs-and-refuse-clearly]]: refusal cases in the suite.
- [[pages/test-plugin-test]] — the runner this CI calls, and what it does not cover.
- [[pages/test-case-format]] — the case files the CI runs.
- [[pages/test-patterns-from-community-plugins]] — the same plugins' tests, by what they check. Heavy overlap; see that page.
- [[pages/publish-github-releases-and-updates]] — the release the CI makes, and the vendor's update rule it guards.
- [[pages/method-community-template]] — the template this CI comes with.
