---
type: concept
status: developing
updated: 2026-12-17
aliases: [test case, tests/*.json, expect, plugin test case format]
---
# The `plugin test` case format

## In short
A case is one JSON file in the package's `tests/` folder: the `entry` to run, its `params`, optionally a `design` (or, for an importer, a `file`) from `tests/`, optional `grants`, and an `expect` block ([[claims/check-test-debug#test-case-json-format]]). The vendor's tutorial at 7830a1cc (v0.66.0) gives the full field table; two community plugins (the template and Teardrop, on SolidCraft 0.50–0.55) write their cases in the same shape ([[claims/check-test-debug#test-case-file-format]]). Gridfinity's cases (from 0.46.2 on) appear to as well, but that rests on a draft claim not yet checked against its source ([[claims/check-test-debug#host-tests-as-json-cases-in-package]], unverified). That the community cases agree with the later tutorial is the best sign the format has been stable since at least 0.53; none of these cases has been run by us.

## The fields
| Field | What it holds | Basis |
|---|---|---|
| `entry`, `params` | The entry and its parameters (an importer's options). Picks are given as objects, in Teardrop `{"type": "face", "body", "point"}`. | [[claims/check-test-debug#test-case-json-format]], [[claims/check-test-debug#test-case-file-format]] |
| `design` | A design file in `tests/` the command runs on; default an empty design. A `.json` design there is not read as a case. Teardrop's designs are small saved `.json` designs (format `"solidcraft/76"`); Gridfinity uses a `.sc` file (draft claim, unverified). | [[claims/check-test-debug#test-case-json-format]], [[claims/check-test-debug#test-design-file-format]], [[claims/check-test-debug#host-tests-as-json-cases-in-package]] |
| `file` | An importer's input file in `tests/`. | [[claims/check-test-debug#test-case-json-format]] |
| `grants` | What the user approved; default everything the manifest asks. `{}` tests a refusal. | [[claims/check-test-debug#test-grants-default-all-requested]] |
| `expect.reply` | For a command, `{"result": <what the entry returned>}`; for an importer, `file.import`'s reply (`bodies`, `features`, `errors`, `loss_report`). | [[claims/check-test-debug#test-expect-reply-shape-by-kind]], [[claims/check-test-debug#test-reply-wraps-result]] |
| `expect.model` | Values `inspect.measure` gives for the result, as `solidcraft-cli eval` prints them: `body_count`, `total.volume_mm3`, per-body values such as `center_of_mass`. | [[claims/check-test-debug#test-expect-model-uses-inspect-measure]], [[claims/check-test-debug#test-case-file-format]] |
| `expect.error`, `expect.message` | The kind of failure, and text the error contains. | [[claims/check-test-debug#test-expected-error-kinds]], [[claims/check-test-debug#refusal-test-cases]] |
| `expect.files`, `expect.tolerance` | Files written; how far numbers may be off (default 1e-6, relative, absolute below 1). | [[claims/check-test-debug#test-case-json-format]], [[claims/check-test-debug#test-matching-partial-objects-full-arrays]] |

The template adds a `description` key the tutorial does not list ([[claims/check-test-debug#test-case-file-format]]); whether the runner ignores or requires it is not shown. Gridfinity puts `tolerance` beside the model expectation, per a draft claim not yet verified ([[claims/check-test-debug#host-tests-as-json-cases-in-package]]).

## How matching works
An expected object needs only the keys listed, an array must match every item, and numbers may differ by the tolerance ([[claims/check-test-debug#test-matching-partial-objects-full-arrays]]). Teardrop relies on the first rule: its cases list only some of the result's keys ([[claims/check-test-debug#partial-reply-expectations]]). The reply wrapper is the easiest thing to get wrong: the entry's own JSON goes under `result` — the tutorial says so, and the template's case is written so ([[claims/check-test-debug#test-expect-reply-shape-by-kind]], [[claims/check-test-debug#test-reply-wraps-result]]).

## Testing a refusal
`expect.error` names a kind: `permission_denied`, `command_failed`, `limit_exceeded` (or exactly `exhausted` / `over_ceiling`), `invalid_input`, `unsupported`, `trap`, `cancelled` or `any` ([[claims/check-test-debug#test-expected-error-kinds]]). A plugin's `PluginError::InvalidInput` is matched as `invalid_input`, with the reason as `message` — read from the template's code against its case ([[claims/check-test-debug#invalid-input-error-code]]). `message` need only be part of the text: Teardrop expects a few words of a longer message, and the tutorial defines it as text the error contains ([[claims/check-test-debug#refusal-test-cases]]). Permission refusals are tested with `"grants": {}` ([[claims/check-test-debug#test-grants-default-all-requested]]).

## Panels
A panel event is tested like any entry: Gridfinity calls its `settings-change` entry with the event (`panel`, `event`, `path`, `row`, `value`) as `params` ([[claims/check-test-debug#panel-events-tested-as-entries]]). That works because its panel does all its work through ordinary manifest entries ([[claims/community-patterns#panel-actions-as-entries]]).

## Where it stops holding
- The field table is the tutorial's at 7830a1cc; the community cases show a subset in use on 0.53–0.55. Keys beyond those seen, and which are required, are the tutorial's word only.
- Two inferences above (the `invalid_input` mapping and the `result` wrapper from the template) are readings of code against cases; the tutorial states the wrapper directly.
- Whether input-schema bounds are enforced before the plugin sees the parameters is open: [[questions/is-input-schema-enforced-before-execute]].

## Related
- [[pages/test-plugin-test]] — the runner.
- [[pages/test-patterns-from-community-plugins]] — how to choose the expected values.
- [[pages/debug-errors-budgets-and-failures]] — the error kinds in a real run.
- [[pages/pattern-testable-layout-and-ci]] — where cases sit in a repository and how CI runs them.
- [[pages/pattern-validate-inputs-and-refuse-clearly]] — the refusals that `expect.error` cases test.
- [[pages/panels-and-workspaces]] — panel events, tested here as entry params.
