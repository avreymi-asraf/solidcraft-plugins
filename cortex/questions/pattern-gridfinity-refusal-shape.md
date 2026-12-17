---
type: question
status: open
created: 2026-12-17
asked_by: a consolidate (page check of the patterns area)
description: Gridfinity refusal invalid_input field name error message plan check edit unknown body validate inputs
---
# When Gridfinity refuses an input, what error kind does it return, and does it name the field?

The page on validating inputs compares how three community codebases refuse bad input. The template and Teardrop are recorded as refusing with invalid input naming the field; for Gridfinity the cortex records only that its `plan` returns "a message saying what is wrong with the input", that a dialog hook shows why settings cannot be made, and that one test case (an edit of an unknown body) expects `invalid_input`. Whether a third author follows the same shape decides whether a skill can present "invalid_input naming the field" as common community practice or as two authors' habit.

## What we have
- [[claims/community-patterns#plan-as-data-then-run]] — the plan is built or refused with a message, in host-free code.
- [[claims/check-test-debug#host-tests-as-json-cases-in-package]] — a draft; `edit-unknown-body.json` expects `"error": "invalid_input"`.
- [[claims/community-patterns#dialog-hook-hint-shows-derived-result]] — the form shows why settings cannot be made, before Run.

## What would answer it
Reading Gridfinity's `mod guest` entries (lib.rs, gridfinity-658edf9) for how a refused plan becomes a `PluginError`, and which `field` it carries; or running its refusal test cases.

## Searched
The claims of the cortex only (2026-12-17); the Gridfinity source was not reread for this.
