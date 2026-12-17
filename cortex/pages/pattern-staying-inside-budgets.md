---
type: concept
status: developing
updated: 2026-12-17
aliases: [limits, host call budget, fuel, deadline, 256 host calls, preview speed, long job]
---
# Staying inside the run's budgets

## In short
A run has budgets: fuel, memory, a guest deadline, and host calls, which default to 256 ([[claims/plugin-contract#host-call-ceiling-equals-default]], [[claims/plugin-contract#default-runtime-limits]]; vendor docs at v0.66.0). Gridfinity (1.7.6, SolidCraft 0.53.0) builds large parts and shapes its work around these budgets. Teardrop (1.1.0) and the template show what a small plugin asks for. The figures and behaviours below are what each author reports or what their code does. We have measured none of them.

## How Gridfinity fits a big part into one run
- **Copy one cell instead of building every cell.** Gridfinity builds a single grid cell and copies it with pattern commands, joining the copies once at the end. The author's reason is to stay inside the per-run host-call and time limits at any size ([[claims/community-patterns#copy-one-cell-to-stay-in-budget]]).
- **Count every host call.** By the author's account, `control::progress` and `control::cancelled` count against the 256-call budget just as commands do. Gridfinity keeps its own counter and checks progress and cancel only every 16 commands ([[claims/plugin-contract#host-call-budget-includes-control-calls]]).
- **A cheaper preview.** When the run is a live preview, which it learns from `plugin.preview` ([[claims/plugin-contract#plugin-preview-command]]), Gridfinity leaves out the magnet and screw holes, the slowest part, so the preview keeps up. Run builds them ([[claims/community-patterns#cheaper-preview-build]]).
- **A long job for what will not fit.** Its drawer base plate entry is declared `"job": true`. By the author's account such an entry may run up to ten minutes, shows progress, can be cancelled, and is not held to the 256-call budget ([[claims/plugin-contract#long-command-as-job]]). The cost: its form shows no live preview ([[claims/plugin-contract#long-command-as-job]]).
- **Panel work stays out of listeners.** A design listener gets 1,000,000 fuel on 0.53. Gridfinity found that too little to refresh its panel, so the panel refreshes only through an explicit entry ([[claims/plugin-contract#listener-fuel-too-small-for-panel-refresh]]).

How much host time counts has changed between versions. The author reports that before SolidCraft 0.51, time the host spent executing commands counted against the run's deadline, and from 0.51 it did not. The comment in Gridfinity's plate builder that justifies copying cells dates from before that change ([[claims/plugin-contract#host-time-not-counted-since-0-51]], [[claims/community-patterns#copy-one-cell-to-stay-in-budget]]). The vendor's v0.66.0 reference agrees that the deadline counts guest execution only ([[claims/plugin-contract#deadline-counts-guest-time-only]]). So the host-call count, not the deadline, is the reason for copying cells that still holds. This is our inference.

## What small plugins ask for
Teardrop's manifest asks for 1,000,000,000 fuel, 32 MiB of memory and a 5,000 ms deadline, for a run that may cut several holes and walk each hole's axis with `inspect.classify_points` ([[claims/community-patterns#requested-limits-teardrop]], [[claims/community-patterns#exit-face-by-classify-walk]]). The community template's manifest asks for exactly the same three figures ([[claims/plugin-contract#command-plugin-manifest-shape]]). The match suggests Teardrop's limits were taken from the template, or from the same habit, rather than measured. That is our guess, and neither author says it. Nothing shows whether either plugin needs that much.

## Where it stops holding
- The budget behaviours Gridfinity relies on are the author's report on SolidCraft 0.48 to 0.53. The vendor figures are at v0.66.0. A skill should cite the vendor's limits and present Gridfinity's tactics as one author's way of living within them.
- Nobody here has measured how many host calls or how much fuel a typical entry uses. At v0.66.0 a command can read its own fuel, host calls and guest time used with `control.usage()` ([[claims/check-test-debug#usage-for-anytime-results]]), one place where that could be seen.

## Related
- [[pages/pattern-plan-as-data-then-run]]: the plan is where the number of commands can be seen before the run.
- [[pages/pattern-robust-geometry-from-picks]]: the classify walk, a probe paid for in host calls.
- [[pages/pattern-panel-built-on-entries]]: why the panel refreshes through an entry.
- [[pages/budgets-and-limits]] — the vendor's figures and rules at v0.66.0. The vendor's docs at v0.66.0 say reading `control.cancelled()` consumes no host call and `progress` does ([[claims/check-test-debug#usage-for-anytime-results]]), so on that version only the progress half of Gridfinity's every-16 tactic would still save host calls. That is our reasoning across two versions; see [[questions/do-control-calls-count-against-host-calls]].
- [[pages/dialog-hooks-and-live-preview]] — the preview run that the cheaper build is for.
- [[pages/check-running-plugins-headless]] — where the host calls and fuel a run actually uses could be measured.
