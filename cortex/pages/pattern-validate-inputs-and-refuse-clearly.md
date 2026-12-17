---
type: concept
status: developing
updated: 2026-12-17
aliases: [input validation, invalid_input, refusals, error messages, defaults in code, dialog hint]
---
# Validate inputs in code and refuse clearly

## In short
The community codebases take care that a bad input is caught with a message the user can act on, each in its own way. The template checks its inputs in its own code rather than relying on the form's schema. The template and Teardrop refuse with invalid input naming the field, so the user can see what to change. For Gridfinity, its README says the host checks script settings against the forms ([[claims/plugin-contract#script-params-validated-against-schema]]), one of its test cases expects `invalid_input` ([[claims/check-test-debug#host-tests-as-json-cases-in-package]], a draft), and whether its refusals name the field is open: [[questions/pattern-gridfinity-refusal-shape]]. The template falls back to the schema's defaults and refuses bad numbers itself. Teardrop names the exact pick that is wrong. Gridfinity explains, in the form itself, why some settings cannot be built. These are the authors' practices, read from their code (template 8eda628; Teardrop 1.1.0 and Gridfinity 1.7.6 on SolidCraft 0.53.0). Whether the host would enforce the schema anyway is open: [[questions/is-input-schema-enforced-before-execute]].

## The practices

**Default and validate in code (template).** For each field, the template falls back to the default that `input_schema` declares when the field is missing or null. It refuses any value that is not a finite number above 0 with `invalid-input`, naming the field ([[claims/community-patterns#plugin-validates-and-defaults-in-code]]). Its test case sends -5, below the schema's `minimum` of 0.1, and expects the plugin's own refusal. So its author expects `plugin test` not to apply the minimum first ([[claims/check-test-debug#schema-minimum-not-enforced-before-execute]]). That is an inference from the test, not observed.

**Name the pick, and say what to do (Teardrop).** A user's mistake comes back as `invalid_input` on the field, and a mistake in one pick is reported on that pick (`faces[i]`). Most messages say what to do instead. `trap` is kept for host replies the code cannot use, though some unusable replies also come back as `invalid_input` on the pick ([[claims/community-patterns#invalid-input-names-the-pick]], a draft that has not been checked yet). A cut that changes nothing is also a refusal ([[claims/community-patterns#empty-changed-bodies-as-error]]). The refusals are tested: a case expects `invalid_input` and words from the message ([[claims/check-test-debug#refusal-test-cases]], [[claims/check-test-debug#invalid-input-error-code]]).

**Warn before Run (Gridfinity).** Gridfinity's `bin` form uses a dialog hook to put a computed hint under a field: the bin's outside size, or the reason these settings cannot be made ([[claims/community-patterns#dialog-hook-hint-shows-derived-result]]). Its author dates hints under fields to SolidCraft 0.52. The user learns of the problem while filling in the form, before running.

## Why it matters, and when a refusal is not right
The vendor's docs (v0.66.0) say a failed guest call rolls back its design edits, and the book that a failure changes nothing ([[claims/plugin-contract#plugin-call-is-one-transaction]]). We read a plugin's own `invalid_input` return as such a failed call, so a refusal is safe for the design; the docs' list of refusals that discard a run even when the guest catches them (refused host calls, traps, invalid results, exhausted budgets; [[claims/plugin-contract#refusal-poisons-transaction]]) does not name it. What these plugins add is a refusal the user can act on. The exception is a panel. By Gridfinity's account, an entry run from a panel that returns an error has its changes undone, so its Layout entries report failure in a panel text field and return success ([[claims/plugin-contract#panel-error-undoes-the-run]]). That reflects one author's understanding of the host at 0.53 and has not been checked.

## Where it stops holding
- The template's expectation concerns `plugin test` (solidcraft-cli 0.55.0). The app's form may behave differently. Gridfinity's README says the host checks script settings against the form ([[claims/plugin-contract#script-params-validated-against-schema]]). The two need not conflict, but together they leave the question open.
- `invalid-input-names-the-pick` is still a draft.

## Open
- [[questions/is-input-schema-enforced-before-execute]]: which paths into `execute` apply the schema, and which reach the plugin unchecked?

## Related
- [[pages/pattern-robust-geometry-from-picks]]: where Teardrop's pick refusals come from.
- [[pages/pattern-testable-layout-and-ci]]: refusal cases in the test suite.
- [[pages/entry-forms-from-input-schemas]] — what the schema does for the form, and why it is not a validator for the plugin.
- [[pages/entry-placement-and-agent-use]] — MCP's strict argument check, the one path documented to check.
- [[pages/test-case-format]] — `expect.error` cases for each refusal.
