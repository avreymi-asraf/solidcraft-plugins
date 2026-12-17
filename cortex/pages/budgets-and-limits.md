---
type: concept
status: developing
updated: 2026-12-17
aliases: [limits, budgets, fuel, memory_mib, deadline_ms, host_calls, host ceilings, long jobs, job]
---
# Budgets and limits

## In short
Every run has four budgets: fuel, memory, a guest-time deadline and a count of host calls. Two numbers matter for each: what the package **requests** (its `runtime.limits`, or defaults when omitted) and the user's **host ceiling**, which only the user can raise ([[claims/plugin-contract#default-invocation-budget]], [[claims/plugin-contract#host-ceilings-user-only]]). Whether a request above the ceiling can run, the docs state two ways: the runtime reference says a package runs only if the ceilings allow it and the user must raise them first ([[claims/plugin-contract#host-ceilings-user-only]]), while the plugin reference and the book say a larger memory or fuel request is shown at install and runs if approved for that exact package ([[claims/plugin-contract#default-runtime-limits]]); see [[questions/contract-ceiling-vs-install-approval]]. Host calls are the budget that bites: their default ceiling equals the default request, 256, so a plugin that needs more cannot run anywhere until the user raises the ceiling ([[claims/plugin-contract#host-call-ceiling-equals-default]]). The figures are the vendor docs' at 7830a1cc (v0.66.0): the default requests and ceilings are agreed by two or more documents, while the 1-to-4096 MiB bound on ceilings rests on the test guide alone and the JSON size limits on the runtime reference alone; nothing was run by us. One community plugin, Gridfinity on 0.53, counts its host calls against 256, by its author's code comments ([[claims/plugin-contract#host-call-budget-includes-control-calls]]).

## The numbers at 7830a1cc

| Budget | Request if `limits` omitted | Default host ceiling | Bound |
|---|---|---|---|
| Fuel | 10,000,000 | 100,000,000,000 | hard ceiling 10,000,000,000,000 ([[claims/plugin-contract#default-runtime-limits]]) |
| Memory | 64 MiB | 128 MiB | 1 to 4096 MiB, because the runtime is Wasm32 ([[claims/plugin-contract#memory-ceiling-max-4096-mib]]) |
| Deadline (guest time) | 5,000 ms | 30,000 ms for commands; 600,000 for importers | |
| Host calls | 256 | 256 | |

Sources: [[claims/plugin-contract#default-invocation-budget]], [[claims/plugin-contract#host-ceilings-user-only]], [[claims/plugin-contract#default-runtime-limits]], [[claims/plugin-contract#host-call-ceiling-equals-default]].

Size limits sit beside them: the component at most 16 MiB for a command plugin and 64 MiB for an importer, `plugin.json` 16 KiB, parameters, each host result and the final result 1 MiB of JSON each, and log lines 1 KiB each ([[claims/plugin-contract#limits-sizes-command-vs-importer]], [[claims/plugin-contract#json-size-limits]]). A longer log line is not cut: we saw it fail the whole call with `plugin limit exceeded` ([[claims/plugin-contract#log-message-over-limit-fails-run]], one plugin, solidcraft-cli 0.67.0); stack up to 1 MiB for a command and 64 MiB for an importer or exporter ([[claims/plugin-contract#command-stack-limit]]).

## Request, ceiling, approval
- Omitting `limits` requests the defaults however high the ceilings are; a `limits` object must give fuel, memory and deadline ([[claims/plugin-contract#default-invocation-budget]]).
- More memory or fuel than the ceiling is shown at install and runs only if approved for that exact package, by the plugin reference and the book ([[claims/plugin-contract#default-runtime-limits]]); the runtime reference has the user raise the ceiling first ([[claims/plugin-contract#host-ceilings-user-only]], [[questions/contract-ceiling-vs-install-approval]]).
- Raising a ceiling does not raise a package's request, and changing a request changes the content hash, so it needs a fresh inspect and approval ([[claims/plugin-contract#raising-ceiling-does-not-change-request]], [[claims/plugin-contract#consent-hash-covers-exact-bytes]]).
- Ceilings are raised in Preferences or, for the CLI, with a `--plugin-limits` file; never by a package or a design ([[claims/plugin-contract#host-ceilings-user-only]], [[claims/package-publish#host-ceilings-raised-by-user-or-cli-file]], [[claims/check-test-debug#cli-plugin-limits-file]]).
- Going over a ceiling and running out are reported differently, `over_ceiling` and `exhausted` ([[claims/check-test-debug#over-ceiling-vs-exhausted]]); running out discards the run ([[claims/plugin-contract#refusal-poisons-transaction]]).

## What counts
- **Deadline**: only the guest's own time, instantiation included; time inside native commands does not count ([[claims/plugin-contract#deadline-counts-guest-time-only]]). By Gridfinity's README this changed in SolidCraft 0.51; before it, host time counted against the 30 s ([[claims/plugin-contract#host-time-not-counted-since-0-51]]). A plugin written for a pre-0.51 host may carry workarounds that are no longer needed.
- **Host calls**: every command call counts. Whether `control` calls count is where sources differ. The WIT at 0.66.0 says `control.usage()` and `cancelled()` do not consume the budget ([[claims/plugin-contract#control-usage-free-observation]]); the plugin reference counts progress reports within a job's host calls ([[claims/plugin-contract#long-command-as-job]]); Gridfinity's code, for 0.53.0, counts both progress and cancel checks against 256 and checks them only every 16 commands ([[claims/plugin-contract#host-call-budget-includes-control-calls]]). The plugin reference at the same commit says it outright: reading usage, like `cancelled()`, consumes no host call, while `progress` does ([[claims/check-test-debug#usage-for-anytime-results]]). So for v0.66.0 the docs agree that only `progress` costs; the versions differ from Gridfinity's, and nothing says whether the host changed in between ([[questions/do-control-calls-count-against-host-calls]], narrowed). A plugin that counts them anyway loses only a little headroom.
- `control.usage()` returns the effective budgets and what has been used, so a plugin can stop a search early with its best result ([[claims/plugin-contract#control-usage-free-observation]], [[claims/check-test-debug#usage-for-anytime-results]]).

## Escapes from the budget
- **Long jobs.** A command entry with `"job": true` gets a fixed ten minutes of guest time and at least 1,048,576 host calls, and its dialog has no preview ([[claims/plugin-contract#long-command-as-job]]). Gridfinity's manifest marks its `drawer` entry as a job, and its author's README describes the same behaviour from 0.48 on ([[claims/plugin-contract#long-command-as-job]], basis).
- **User-started imports** run with no fuel, time or host-call limit and 4 GiB of memory; the importer's `runtime.limits` applies only to its dialog hook ([[claims/plugin-contract#user-import-ignores-limits]]).
- **Design listeners** go the other way: at most 1,000,000 fuel, 16 MiB, 100 ms per call, and only while the plugin's panel is open ([[claims/plugin-contract#listeners-only-while-panel-open]]). Gridfinity found that too little to refresh its panel and refreshes through an explicit entry instead ([[claims/plugin-contract#listener-fuel-too-small-for-panel-refresh]]).

## Cancelling
A cancelled run may be stopped between any two host calls before it reaches `control.cancelled()`, so cleanup must not depend on that call; files it already wrote are not undone ([[claims/plugin-contract#cancel-without-cancelled-check]]).

## What follows for a plugin author
The budget that shapes design is host calls: a plugin that issues one command per geometric element runs out at 256 under default ceilings. The answers in the cortex are batching work into fewer commands, as Gridfinity does ([[claims/community-patterns#copy-one-cell-to-stay-in-budget]]); declaring the entry a job, as Gridfinity does for one entry ([[claims/plugin-contract#long-command-as-job]]); or, as in the vendor docs' worked example, asking for more `host_calls` and having the user raise the ceiling ([[claims/plugin-contract#host-call-ceiling-equals-default]]). That ranking is our reasoning from the claims, not a measured comparison.

## Open
- [[questions/do-control-calls-count-against-host-calls]]

## Related
- [[pages/commands-effects-and-transactions]]: what is lost when a budget runs out.
- [[pages/importers-and-exporters]]: importer limits in detail.
- [[pages/pattern-staying-inside-budgets]] — how one community plugin lives within these budgets: copying one cell, counting host calls, a cheaper preview, a long job. Under the v0.66.0 docs only `progress` spends a host call, so Gridfinity's habit of checking cancel only every 16 commands is needed for progress alone (reasoning from both pages).
- [[pages/debug-errors-budgets-and-failures]] — the same budgets from the side of a failed run: `over_ceiling` against `exhausted`, reading usage, raising limits. The two pages overlap on that distinction.
- [[pages/install-approval-and-grants]] — more fuel or memory than the host ceiling runs only if approved for that exact package at install, so raising those `limits` means a fresh install review.
- [[pages/method-typescript-jco]] — a JavaScript engine inside the component must fit the default 10,000,000 fuel and 64 MiB, and the 16 MiB command-component size; whether it does is untested.
