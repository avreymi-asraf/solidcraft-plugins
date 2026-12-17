---
type: finding
status: developing
updated: 2026-12-17
aliases: [testing patterns, expected values, reference generator, community tests]
---
# How working plugins test themselves

## In short
The community plugins in the cortex are the template, Teardrop and Gridfinity, by three authors. The template and Teardrop (SolidCraft 0.50–0.55) test on the host with `plugin test` cases in `tests/` ([[claims/check-test-debug#test-case-file-format]]); Gridfinity does the same from 0.46.2 on according to a draft claim not yet checked against its source ([[claims/check-test-debug#host-tests-as-json-cases-in-package]], unverified). Beyond the case format, they show where their expected values come from, how they test refusals and panels, and what they check outside the host. These are what each author did and shipped; none was run by us.

## Expected values from outside the plugin
The weak point of a host test is an expected volume copied from the plugin's own output: it passes whatever the plugin does. Two authors guard against it:
- Teardrop's README says every case's volume (and some centres of mass) is worked out from the profile's geometry in `src/expected.py`; the script itself covers only the block cases, so only for those is the independence shown ([[claims/check-test-debug#expectations-from-geometry]]).
- Gridfinity's author reports that the volumes SolidCraft 0.41.0 gave for the plugin's shapes match those of a separate reference generator that writes SolidCraft command scripts, except two shapes (half-4x4 and half-open-4x2) that were compared from their STL exports instead, and that every shape was checked by measuring cross-sections of its STL export ([[claims/check-test-debug#volumes-checked-against-reference-generator]]).

The vendor's own acceptance test for its example also checks a known volume (600 mm³ for its box) and then undo, redo, save and reopen ([[claims/check-test-debug#vendor-acceptance-test-shape]]). Taken together: compute the expected geometry independently, check volume and body count, and for an edit plugin also what survives undo and a reload.

## Refusals and partial replies
- A case per refusal: `"expect": {"error": "invalid_input", "message": "<a few words>"}` in Teardrop, matching part of the message ([[claims/check-test-debug#refusal-test-cases]]); the template does the same for a negative length ([[claims/check-test-debug#test-case-file-format]]).
- The plugin validates its own inputs. The template expects a length below the schema's `minimum` to reach its code and be refused there ([[claims/check-test-debug#schema-minimum-not-enforced-before-execute]], [[claims/community-patterns#plugin-validates-and-defaults-in-code]]); see [[questions/is-input-schema-enforced-before-execute]].
- Teardrop's cases list only some of the reply's keys ([[claims/check-test-debug#partial-reply-expectations]]). The tutorial says an expected object needs only the keys listed ([[claims/check-test-debug#test-matching-partial-objects-full-arrays]]); if that holds, such a case does not break when the plugin returns more. We have not run these cases, so the runner's subset matching is not shown by them.

## Panels and manifests
- Gridfinity tests a panel event by calling its entry with the event as `params` ([[claims/check-test-debug#panel-events-tested-as-entries]]).
- It generates its panel declarations in Rust, prints them into `plugin.json`, and a Rust unit test fails when the manifest and the code disagree; other entries and form schemas are not checked that way ([[claims/check-test-debug#manifest-ui-generated-and-checked-by-test]]). The host compares the two as well ([[claims/plugin-contract#panel-describe-must-match-manifest]]); the unit test finds a mismatch before a build reaches the host.

## The routine
Teardrop's README: `plugin check`, then `plugin test --require-cases`, on the built folder ([[claims/check-test-debug#check-then-test-require-cases]]) — the order the vendor's CI uses ([[claims/package-publish#ci-check-and-test-require-cases]]). Gridfinity keeps a tool that prints the commands an entry would run, for timing and debugging outside the plugin ([[claims/check-test-debug#plan-printed-as-script-for-debugging]]).

## Where it stops holding
Three plugins, each first-hand for its own practice; they show what each author wrote and states they do at their versions, not that the patterns work or are the intended way. None of their cases was run by us; that the CLI accepts them rests on each project's own CI or routine ([[claims/check-test-debug#test-case-file-format]]). Gridfinity's case format rests on a draft claim. Gridfinity's volume comparison was made on 0.41.0, earlier than its current cases.

## Related
- [[pages/test-case-format]] — the format these cases use.
- [[pages/test-plugin-test]] — the runner.
- [[pages/check-running-plugins-headless]] — for checks beyond one entry.
- [[pages/pattern-testable-layout-and-ci]] — the same three plugins' testing seen as repository layout and CI. The two pages overlap heavily on expectations from geometry, the check-then-test routine and the generated-UI test.
- [[pages/pattern-validate-inputs-and-refuse-clearly]] — the validation the refusal cases test.
- [[pages/pattern-plan-as-data-then-run]] — the printed plan Gridfinity uses for debugging is its plan-as-data design.
