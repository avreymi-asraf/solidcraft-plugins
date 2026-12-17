---
type: concept
status: developing
updated: 2026-12-17
aliases: [plugin check, plugin.check, plugin.inspect, static check, approval hash]
---
# Checking a package without running it: `plugin check` and `plugin.inspect`

## In short
Two host commands look at a plugin package without executing any of its code. `solidcraft-cli plugin check` (command `plugin.check`) is the author's tool: it runs the checks Install and a call would make and says how to fix each problem ([[claims/check-test-debug#plugin-check-static]], [[claims/check-test-debug#plugin-check-gives-fix-and-exit-code]]). `plugin.inspect` is the runner's first step: it returns the manifest and an `approval` hash that `plugin.run` must be given ([[claims/check-test-debug#inspect-before-run]]). Everything here is what the vendor's docs at commit 7830a1cc (v0.66.0) state; none of it has been run by us yet.

## `plugin check`
What it covers, per the reference and the tutorial at the same commit (the same maintainers, so one line of evidence): the installer's reader and size limits, the manifest, the permissions (`net` is refused), the requested limits against the app's ceilings, and whether the component links against its world and the app's WIT version. Each problem carries a severity, the field and a fix; the command exits with an error when there is one, and `--json` returns the same as data, which an MCP client can also get by calling `plugin.check` ([[claims/check-test-debug#plugin-check-static]], [[claims/check-test-debug#plugin-check-gives-fix-and-exit-code]]). The community template's README describes it the same way, from the outside ([[claims/check-test-debug#plugin-check-gives-fix-and-exit-code]]).

On a folder, `tests/` and hidden files are left out, as they are from the release `.zip` ([[claims/check-test-debug#plugin-check-static]], [[claims/package-publish#zip-holds-manifest-and-component-not-tests]]). So a passing check on the folder speaks for the zip you will ship, as far as the docs describe it.

The vendor's tutorial, the template's CI and Teardrop's README agree on the order: build, `plugin check`, then `plugin test --require-cases`, on the package folder; the tutorial's CI does this before it makes the archive ([[claims/package-publish#ci-check-and-test-require-cases]], [[claims/community-patterns#template-ci-check-test-release]], [[claims/check-test-debug#check-then-test-require-cases]]). Each is a recommendation or an author's routine; none of them has been run by us. `plugin test` repeats the check before running anything ([[claims/check-test-debug#plugin-test-uses-real-installer-and-limits]]); on our reading, a separate `check` step is then mostly for its clearer report.

## `plugin.inspect` and the approval hash
`plugin.inspect` reads the manifest and component bytes, instantiates nothing, and returns the manifest with a content `approval` hash; `plugin.run` accepts only that exact hash ([[claims/check-test-debug#inspect-before-run]]). The hash covers the exact content: per the test guide, even a whitespace change in the manifest needs a fresh inspect ([[claims/check-test-debug#approval-hash-covers-exact-content]]). In a development loop that means inspect again after every rebuild, before each headless run; see [[pages/check-running-plugins-headless]].

Its reply also says whether the requested limits fit the current host ceilings (`host_limits`, `within_host_limits`, `limits_error`), so a manifest that asks for more than the host allows shows up before any run ([[claims/check-test-debug#inspect-reports-limit-fit]]); a run of such a package is refused with `over_ceiling`, the error for a manifest that asks for more than the host allows ([[claims/check-test-debug#over-ceiling-vs-exhausted]], [[pages/debug-errors-budgets-and-failures]]).

## Where it stops holding
- All of this is the vendor's statement at 7830a1cc. The template README (SolidCraft 0.50–0.55) mentions only the fix lines of `plugin check`; when `--json` or each individual check arrived is not recorded.
- Neither command runs the plugin. A package that passes can still trap, run out of budget or be refused a command at run time; that is what `plugin test` is for ([[pages/test-plugin-test]]).
- The hash claims about edits rest on the test guide, which describes a branch test build ([[questions/test-guide-describes-which-build]]); the runtime reference agrees on the inspect-then-run flow itself.

## Related
- [[pages/test-plugin-test]] — what runs after the check.
- [[pages/check-running-plugins-headless]] — inspect and run from a CLI script.
- [[pages/debug-errors-budgets-and-failures]] — what the limit fields mean when they do not fit.
- [[pages/install-approval-and-grants]] — the same content hash seen at install: the dry run, `approve`, and why a rebuild must be reinstalled.
- [[pages/plugin-manifest]] — the strict manifest rules most `plugin check` findings come from.
