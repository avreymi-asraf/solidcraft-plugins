---
type: question
status: open
created: 2026-12-17
asked_by: a consolidate (page check of budgets-and-limits)
description: host ceiling install approval memory fuel over_ceiling max_host_calls limits request above ceiling
---
# Can a package whose `runtime.limits` request is above the user's host ceiling run once it is approved at install, or only after the user raises the ceiling?

A skill has to tell an author what happens when a plugin asks for more fuel or memory than the default ceilings (100,000,000,000 fuel, 128 MiB): whether approving the package at install is enough, or whether the user must also raise the ceiling in Preferences > Plugins (or a `--plugin-limits` file). The vendor documents at one commit state it two ways.

## What we have
- [[claims/plugin-contract#host-ceilings-user-only]]: the runtime reference (with the test guide on the figures) says a package can request more than the defaults but runs only if the user's ceilings allow it; its worked example says the user must raise `max_host_calls` before such a package can run.
- [[claims/plugin-contract#default-runtime-limits]]: the plugin reference ("Installing") and the book's limits table say a memory or fuel request above the ceiling is shown at install and, by the book, approved there; the claim says it then runs if approved for that exact package.
- [[claims/plugin-contract#raising-ceiling-does-not-change-request]]: raising a ceiling neither raises a request nor runs it; a changed budget needs fresh approval.
- [[claims/check-test-debug#over-ceiling-vs-exhausted]]: an `over_ceiling` error names the Preferences field and `--plugin-limits` key to raise, which reads as if approval alone is not enough.
- [[claims/plugin-contract#host-call-ceiling-equals-default]]: for host calls, every document says the ceiling has to be raised.

Two readings fit: install approval is a per-package exception to the ceiling for memory and fuel only (and host calls and deadline always need the ceiling raised), or the install screen only shows the request and the user still has to raise the ceiling for it to run.

## What would answer it
An experiment on v0.66.0: a plugin requesting 256 MiB of memory (above the 128 MiB default ceiling), installed with approval from the review screen and from `plugin.install` with `approve`, then run with the ceilings left at their defaults; record whether it runs or fails with `over_ceiling`. The same with `host_calls` above 256.

## Searched
The claims of the runtime reference, the plugin reference, the book and the test guide at 7830a1cc (2026-12-17, consolidate). Nothing else searched.
