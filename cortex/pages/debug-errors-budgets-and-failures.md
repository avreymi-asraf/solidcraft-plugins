---
type: concept
status: developing
updated: 2026-12-17
aliases: [errors, error kinds, exhausted, over_ceiling, trap, budgets, fuel, limits, diagnosing failures, panic hook]
---
# Errors, budgets and diagnosing a failed run

## In short
When a plugin run fails, SolidCraft says why in a structured error, keeps nothing the run did, and shows the last lines the plugin logged ([[claims/check-test-debug#exhausted-names-budget-keeps-nothing]], [[claims/check-test-debug#failure-shows-last-three-log-lines]]). The two budget failures mean different fixes: `over_ceiling` (the manifest asks more than the host allows; raise the host ceiling) and `exhausted` (the run used up its own request; raise the manifest request and get fresh approval) ([[claims/check-test-debug#over-ceiling-vs-exhausted]]). A Rust panic arrives only as a `trap` unless the plugin logs it, so the vendor's tutorial installs a panic hook first thing ([[claims/check-test-debug#panic-hook-surfaces-panic-message]]). All of this is the vendor's docs at 7830a1cc (v0.66.0) — the reference, the runtime reference and the tutorial, one team writing three times — and not yet observed by us.

## The kinds of failure
The test runner's list is the most complete: `permission_denied`, `command_failed`, `limit_exceeded` (split into `exhausted` and `over_ceiling`), `invalid_input`, `unsupported`, `trap`, `cancelled` ([[claims/check-test-debug#test-expected-error-kinds]]). The reference names the structured fields: `over_ceiling` carries `limit` (fuel, memory, host calls or deadline) with `requested` and `allowed`; `exhausted` carries `limit` (those, plus stack and the 256 MiB design size) with `allowed` ([[claims/check-test-debug#limit-error-kinds]]). The `exhausted` message names the budget and its size ([[claims/check-test-debug#exhausted-names-budget-keeps-nothing]]).

Two other refusals come with their remedy in the text:
- A missing grant is an error naming the plugin, the grant and how to approve it, never a prompt; over MCP it is also `structuredContent.plugin_error` ([[claims/check-test-debug#missing-grant-is-error]]).
- A plugin built for a newer capability than the host has is refused with "needs commands 0.2; update SolidCraft or the plugin" — the test guide's wording ([[claims/check-test-debug#newer-capability-error]]). Which capability a new plugin should target is [[questions/which-commands-capability-to-declare]].

No failure retries the component or commits a partial result ([[claims/check-test-debug#over-ceiling-vs-exhausted]]). For an author this means a failing edit leaves no half-built geometry to inspect; the evidence is in the error and the log.

## Seeing what happened
- **The log tail.** SolidCraft shows the last three logged lines (200 characters each) with a failure; a `trap` says where it happened and ends with them ([[claims/check-test-debug#failure-shows-last-three-log-lines]]). Hence the tutorial's panic hook (`std::panic::set_hook` calling `log::log(Level::Error, ...)`), installed first in the exported function, after which a panic shows its file, line and message ([[claims/check-test-debug#panic-hook-surfaces-panic-message]]).
- **The last failure, from inside.** After a failure, the plugin's panels show the reason, and on its next run the plugin can read it with `plugin.last_failure` (listed in `runtime.commands`, no group needed); it is kept in memory only ([[claims/check-test-debug#last-failure-readable]]).
- **Test output.** `plugin test --out DIR` keeps each case's resulting design and log ([[claims/check-test-debug#plugin-test-out-dir-and-json]]).
- **The commands themselves.** `solidcraft-cli commands` lists every command with its parameters and `solidcraft-cli exec <id> '{...}'` tries one on an empty design ([[claims/check-test-debug#cli-commands-and-exec-to-explore]]); Gridfinity goes further and prints the commands an entry would run as a script ([[claims/check-test-debug#plan-printed-as-script-for-debugging]]). When a `commands::run` call fails, trying it by hand separates a plugin bug from a misused command — our reading of what these tools are for.

## Budgets: measuring and raising
- **What a run used.** A finished `plugin.run` reply carries `usage`: fuel, host calls, peak memory and running time, each beside its limit ([[claims/check-test-debug#run-reply-reports-usage]]); `--debug` in the CLI prints consumed and remaining fuel on stderr ([[claims/check-test-debug#cli-debug-shows-fuel]]). That is how to size a manifest's `limits` from a real run instead of guessing.
- **During a run.** A command can read `control.usage()` (in `control@0.2.0`) without spending a host call and stop a search early with its best result ([[claims/check-test-debug#usage-for-anytime-results]]).
- **Before a run.** `plugin.inspect` says whether the request fits the host ceilings ([[claims/check-test-debug#inspect-reports-limit-fit]]).
- **Raising ceilings.** The desktop's ceilings are set in Preferences > Plugins; a headless CLI or `mcp --headless` takes them from a `--plugin-limits` JSON file, and does not inherit the desktop's settings ([[claims/check-test-debug#cli-plugin-limits-file]], [[claims/check-test-debug#cli-ignores-gui-plugin-settings]]). A test that passes in the desktop can therefore hit `over_ceiling` headless, and the other way round.

## Timing is not fuel
A new build's first call is compiled with the quick baseline compiler and later calls use cached optimised code, so the first run's time is not representative ([[claims/check-test-debug#first-run-slower-compile]]); `solidcraft-cli plugin precompile <plugin>` compiles ahead of repeated CLI runs ([[claims/check-test-debug#precompile-for-cli]]). Fuel is counted the same under both compilers ([[claims/check-test-debug#first-run-slower-compile]]), so a fuel budget sized on a first run still holds; a deadline sized on it is loose.

## Importers checking themselves
An importer can stage its own result and run a read-only command on it in a private session (`evaluate.stage`, `evaluate.run`) ([[claims/check-test-debug#importer-self-check-evaluate]]). A command that fails there comes back as a successful `{"error": ...}`, so the check must read the JSON, not only the error branch ([[claims/check-test-debug#evaluate-failure-is-json-not-error]]).

## Where it stops holding
- Everything here is the vendor's statement at 7830a1cc. Error texts change between versions; the capability error and the CLI/desktop split rest on the test guide, which describes a branch build ([[questions/test-guide-describes-which-build]]).
- No failure has been provoked by us; which of the kinds a given mistake really produces is not yet observed.

## Related
- [[pages/test-case-format]] — the same kinds as `expect.error`.
- [[pages/check-running-plugins-headless]] — the CLI flags used above.
- [[pages/check-package-before-running]] — limits caught before a run.
- [[pages/budgets-and-limits]] — the budgets themselves, their defaults and ceilings. The two overlap on `over_ceiling` against `exhausted` and on reading usage.
- [[pages/commands-effects-and-transactions]] — why a failed run keeps nothing: the one-transaction rule.
- [[pages/pattern-staying-inside-budgets]] — what to change in the plugin when a budget is the cause.
