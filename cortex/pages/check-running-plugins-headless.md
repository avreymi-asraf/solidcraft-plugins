---
type: method
status: developing
updated: 2026-12-17
aliases: [solidcraft-cli, headless run, CLI script, plugin.run, inspect and run, mcp --headless]
---
# Running a plugin headless: `solidcraft-cli` scripts and the desktop route

## In short
Beyond `plugin check` and `plugin test`, a plugin can be run by hand outside the app's menus: inspect the package, then call `plugin.run` with the returned `approval` hash, the entry and its parameters, from a CLI script ([[claims/check-test-debug#inspect-before-run]], [[claims/check-test-debug#cli-script-runs-plugin]]). On our reading of the claims below, this is the route for end-to-end checks a `plugin test` case is not described as making (undo, save and reopen, a render), for sizing budgets, and for trying commands. The flow is stated by two vendor documents at 7830a1cc (v0.66.0); the script details come only from the plugin test guide, which describes a Windows branch test build ([[questions/test-guide-describes-which-build]]). Not run by us.

## Getting the CLI
The template's README says `solidcraft-cli` comes with SolidCraft 0.50.0 or later, second-hand on what the app ships ([[claims/check-test-debug#solidcraft-cli-ships-with-app]]); the template's CI fetches a Linux x86-64 build from the vendor's GitHub release ([[claims/check-test-debug#solidcraft-cli-linux-release-tarball]]). Execution needs a native build on x86-64 or AArch64 with the engine's `plugins` feature; other architectures and the browser build keep the commands but refuse to run plugins ([[claims/check-test-debug#execution-native-only]]). A CI runner must therefore be one of those two architectures.

## Inspect, then run
1. Inspect: a script with `plugin.inspect` on the package returns the manifest, the limit fit and the `approval` hash, running no code ([[claims/check-test-debug#inspect-before-run]], [[claims/check-test-debug#inspect-reports-limit-fit]]).
2. Run: a script is a JSON array of `{"command", "params"}`; `plugin.run` takes `path`, `approval`, `entry` and `params`, run with `solidcraft-cli run <script>` and `--results`, `--json-out` or `--save` ([[claims/check-test-debug#cli-script-runs-plugin]]).
3. After any change to the package, even whitespace in the manifest, inspect again: the old hash no longer matches ([[claims/check-test-debug#approval-hash-covers-exact-content]]).

The test guide gives the vendor's own acceptance check for its example in this form: run, check the volume, undo once, redo, save and reopen, render ([[claims/check-test-debug#vendor-acceptance-test-shape]]). A plugin whose edits must survive undo or a reload can copy that shape. A `plugin test` case runs on a new session and checks an error kind, reply values, `inspect.measure` values or files written ([[claims/check-test-debug#plugin-test-uses-real-installer-and-limits]], [[claims/check-test-debug#plugin-test-cases]]); none of the claims here describes a case that undoes, redoes or reopens, so on that reading it does not cover this ([[pages/test-plugin-test]]).

## Limits and settings in a headless process
The CLI is a separate process: it does not inherit the desktop's plugin settings, and takes raised ceilings from `--plugin-limits <file>` (also for `mcp --headless`), which `--connect` and non-headless `mcp` refuse ([[claims/check-test-debug#cli-ignores-gui-plugin-settings]], [[claims/check-test-debug#cli-plugin-limits-file]]). Before repeated runs, `plugin precompile` compiles an installed plugin with Cranelift into the per-user cache; without it, the first call in a fresh cache runs code from the quick baseline compiler and the optimised code arrives later ([[claims/check-test-debug#precompile-for-cli]]); `--debug` shows the fuel used ([[claims/check-test-debug#cli-debug-shows-fuel]]).

## Exploring commands
`solidcraft-cli commands` and `solidcraft-cli exec <id> '{...}'` show what a host command takes and does, on an empty design ([[claims/check-test-debug#cli-commands-and-exec-to-explore]]). Gridfinity prints the host commands an entry would run as a SolidCraft command script (`cargo run --example plan`), for timing and debugging outside the plugin ([[claims/check-test-debug#plan-printed-as-script-for-debugging]]); a plugin that plans its commands in plain Rust can offer the same.

## The desktop
A desktop control client must send `plugin.run` as one standalone `engine.execute`, never inside `engine.batch` or `engine.script` ([[claims/check-test-debug#desktop-needs-standalone-plugin-run]]). Listing or enabling a plugin in Preferences > Plugins never runs it ([[claims/check-test-debug#listing-never-executes]]); the test guide adds that its build has no plugin action panel or installer, while the vendor's tutorial at the same commit describes an install screen in Preferences > Plugins and the plugin reference describes docked panels ([[claims/package-publish#install-ui-shows-requests]], [[claims/plugin-contract#panel-is-command-plugin-with-ui]]); which build the guide describes is open ([[questions/test-guide-describes-which-build]]).

Driving the app by computer use is not reliable yet. In one session on SolidCraft 0.66.0 the keyboard reached the app and no injected mouse click did, though an earlier session had clicked ribbon buttons ([[claims/check-test-debug#computer-use-clicks-ignored-by-app]]). The keyboard route (S for command search, Ctrl+, for Preferences) is the one to try first. Running "Install Plugin" from command search gave only the error "provide exactly one of path or url" ([[claims/package-publish#install-from-command-search-has-no-picker]]).

The same headless MCP server is also the way to see a plugin as an agent sees it: `solidcraft-cli --plugins-dir D --keep-plugin-approvals mcp --headless` lists every entry as a tool and runs it ([[claims/package-publish#headless-approvals-per-run]] for the flags), and a failed run's error carries the plugin's last log lines ([[claims/check-test-debug#mcp-error-carries-last-log-lines]]; see [[pages/entry-placement-and-agent-use]]).

## Where it stops holding
- The script form, the desktop rule and the CLI/desktop settings split rest on the test guide alone, written for a Windows test distribution; paths in a script are relative to where the CLI runs.
- The flow itself (inspect, approval hash, run) is also in the runtime reference.

## Related
- [[pages/check-package-before-running]] — the inspect step.
- [[pages/debug-errors-budgets-and-failures]] — budgets and what a failure shows.
- [[pages/test-plugin-test]] — the runner that wraps this flow.
- [[pages/commands-effects-and-transactions]] — `solidcraft-cli exec`, the same commands a plugin calls.
- [[pages/pattern-staying-inside-budgets]] — no host-call or fuel use has been measured for any plugin; a headless run reading `usage` is where it could be (reasoning from both pages).
- [[pages/pattern-plan-as-data-then-run]] — a plugin whose plan can be printed as a CLI script can be checked this way without the plugin.
