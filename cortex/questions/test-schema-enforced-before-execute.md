---
type: question
status: open
created: 2026-12-17
asked_by: a consolidate
description: input_schema minimum enforced before execute plugin test MCP strict arguments dialog validation
---
# Does SolidCraft enforce an entry's input-schema bounds (such as `minimum`) before calling the plugin, and does it differ between `plugin test`, MCP and the app's dialog?

If the host refuses out-of-range parameters itself, a plugin's own checks and its refusal tests for them are partly redundant; if it does not, every plugin must validate its inputs. The sources point different ways for different callers.

## What we have
- [[claims/check-test-debug#schema-minimum-not-enforced-before-execute]] — the template's test expects a length of -5, below `minimum` 0.1, to reach the plugin's code under `plugin test` (an inference from the test, solidcraft-cli 0.55.0).
- [[claims/community-patterns#plugin-validates-and-defaults-in-code]] — the template validates every field itself.
- [[claims/dialogs-and-inputs#plugin-entries-are-strict-mcp-tools]] — over MCP, arguments are checked strictly against the declared schema at 7830a1cc, and nothing runs when they don't fit; whether "strict" covers numeric bounds is not said.

## What would answer it
An experiment on one SolidCraft version: an entry with `minimum` 0.1, given -5 through `plugin test`, through an MCP tool call, through a CLI `plugin.run` script and through the dialog. Or the vendor's statement of which schema keywords each route validates.

## Searched
The stored extracts of the template, plugins.md and the book chapter (2026-12-17).
