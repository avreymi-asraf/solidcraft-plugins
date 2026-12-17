---
type: question
status: open
created: 2026-12-17
asked_by: a consolidate
description: input_schema minimum validation execute plugin test plugin.run script form host enforce
---
# Does the host enforce an entry's `input_schema` before `execute`, and on which path?

Every community plugin in the cortex validates its inputs in its own code. Whether a skill should tell an agent that this is *required* or only *prudent* depends on what the host checks first. The evidence comes from two community authors and points two ways, on different paths: the template's test case expects `plugin test` to pass a value below the schema's `minimum` through to the plugin, while Gridfinity's README says SolidCraft checks a script's settings against the entry's form.

## What we have
- [[claims/check-test-debug#schema-minimum-not-enforced-before-execute]] — the template's author expects `plugin test` (solidcraft-cli 0.55.0) not to enforce `minimum`; an inference from a test case, not observed.
- [[claims/plugin-contract#script-params-validated-against-schema]] — Gridfinity's README: script settings are checked against the forms (SolidCraft 0.53 era); does not say by whom.
- [[claims/community-patterns#plugin-validates-and-defaults-in-code]] — the template defaults and validates in code either way.

## What would answer it
The vendor's docs on `plugin.run`, `plugin test` and the form at one commit, and an experiment on one host version: an entry whose schema sets `minimum`, called below it from `plugin test`, from `plugin.run` in a script, and from the app's form.

## Searched
Nothing yet beyond the claims above (2026-12-17).
