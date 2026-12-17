---
type: question
status: open
created: 2026-12-17
asked_by: a consolidate
description: plugin test entry without case default run fails skipped require-cases
---
# When `plugin test` runs an entry that has no case on its defaults and that run fails, is it reported as a failure or as a skip?

The docs say an entry with no case runs once on its defaults "if it needs nothing else" and is skipped otherwise, and `--require-cases` fails a skipped entry. They do not say what happens when the default run is attempted and the entry refuses or traps. A skill has to tell an agent whether an entry with good defaults but a bug can pass CI unnoticed without its own case.

## What we have
- [[claims/check-test-debug#require-cases-in-ci]] — the vendor's tutorial and reference at 7830a1cc, and the template's README and CI comment; the CI comment says an entry "whose defaults are not enough fails the run", which can be read either way.
- [[claims/check-test-debug#plugin-test-runs-cases-on-real-design]] — the template's README: runs once "when they are enough".

## What would answer it
An experiment: a plugin with one uncased entry whose defaults are valid but whose code returns an error, run with and without `--require-cases` on a current `solidcraft-cli`.

## Searched
The stored extracts of the book chapter, plugins.md and the template (2026-12-17).
