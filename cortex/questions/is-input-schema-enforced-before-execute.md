---
type: question
status: open
created: 2026-12-17
asked_by: a consolidate
description: input_schema minimum validation enforced before execute plugin test plugin.run script MCP strict arguments dialog form host enforce
---
# Does the host enforce an entry's `input_schema` (such as a `minimum`) before `execute`, and does it differ between `plugin test`, `plugin.run` scripts, MCP and the app's dialog?

Every community plugin in the cortex validates its inputs in its own code. Whether a skill should tell an agent that this is *required* or only *prudent*, and whether refusal tests for out-of-range values test the plugin or the host, depends on what the host checks first. If the host refuses out-of-range parameters itself, a plugin's own checks and its refusal tests for them are partly redundant; if it does not, every plugin must validate its inputs. The sources point different ways for different callers: the template's test case expects `plugin test` to pass a value below the schema's `minimum` through to the plugin, Gridfinity's README says SolidCraft checks a script's settings against the entry's form, and the vendor says MCP arguments are checked strictly.

## What we have
- [[claims/check-test-debug#schema-minimum-not-enforced-before-execute]] — the template's test expects a length of -5, below `minimum` 0.1, to reach the plugin's code under `plugin test` (solidcraft-cli 0.55.0); an inference from a test case, not observed.
- [[claims/plugin-contract#script-params-validated-against-schema]] — Gridfinity's README: script settings are checked against the forms (SolidCraft 0.53 era); does not say by whom.
- [[claims/dialogs-and-inputs#plugin-entries-are-strict-mcp-tools]] — over MCP, arguments are checked strictly against the declared schema at 7830a1cc, and nothing runs when they don't fit; whether "strict" covers numeric bounds is not said.
- [[claims/dialogs-and-inputs#mcp-argument-errors-name-the-fix]] — observed on solidcraft-cli 0.67.0 over headless MCP (2026-12-17): unknown arguments, wrong types and missing required arguments are refused before the plugin runs; `minimum` and other bounds were not tried.
- [[claims/community-patterns#plugin-validates-and-defaults-in-code]] — the template defaults and validates every field in code either way.

## What would answer it
An experiment on one SolidCraft version: an entry with `minimum` 0.1, given -5 through `plugin test`, through an MCP tool call, through a CLI `plugin.run` script and through the dialog, recording whether the plugin's code is reached each time. Or the vendor's statement of which schema keywords each route validates (the docs on `plugin.run`, `plugin test` and the form at one commit).

## Searched
The stored extracts of the template, plugins.md and the book chapter (2026-12-17). Merged at consolidate (2026-12-17) with a duplicate question, `test-schema-enforced-before-execute`, written by another area.
