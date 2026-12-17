---
type: question
status: open
created: 2026-12-17
asked_by: a consolidate
description: host_calls budget control.progress control.cancelled control.usage count 256
---
# Do `control` calls (progress, cancelled, usage) count against a run's host-call budget?

The default host-call budget is 256, and it is the budget plugins run out of first, so whether progress and cancel checks spend it changes how often a plugin can report progress. The WIT at 7830a1cc (v0.66.0) says `usage()` and `cancelled()` do not consume the budget; the plugin reference counts progress reports within a job's host calls; Gridfinity's author, on 0.53.0, counts progress and cancel checks against the 256 and checks only every 16 commands.

## What we have
- [[claims/plugin-contract#control-usage-free-observation]] — WIT 0.66.0: `usage()`, like `cancelled()`, does not consume the host-call budget.
- [[claims/plugin-contract#long-command-as-job]] — plugin reference: a job's 1,048,576 host calls include progress reports.
- [[claims/plugin-contract#host-call-budget-includes-control-calls]] — Gridfinity 1.7.6 on 0.53.0: progress and cancelled count.

The two readings: the host changed between 0.53 and 0.66 for `cancelled` (Gridfinity was right for its host, the WIT is right now), or Gridfinity counted conservatively. On `progress` the sources do not conflict: both count it.

## What would answer it
An experiment on v0.66.0: a plugin that calls `cancelled()` (and `progress`) 300 times with no commands, under the default 256 ceiling, and reads `control.usage()` or the run reply's `usage` before and after.

## Searched
Only the claims in the cortex (2026-12-17, consolidate).
