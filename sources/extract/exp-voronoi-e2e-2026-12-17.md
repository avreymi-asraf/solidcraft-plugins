---
type: source
kind: experiment
origin: "Claude, thread 'Get SolidCraft app and CLI running'"
published: 2026-12-17
captured: 2026-12-17
location: "plugins/voronoi-cutouts 0.1.2; solidcraft-cli 0.67.0 (641e72b7); cloud desktop app 0.67.0 (934fab2a)"
version: voronoi-cutouts 0.1.2
read: full
route: written here
raw: sources/raw/exp-voronoi-e2e-2026-12-17/
---
# Experiment: e2e, irrational-user and profiling tests of Voronoi Cutouts

## Notes
**What it is and what it can establish:** This is the first run of the owner's testing policy (`.claude/skills/solidcraft/references/testing.md`) on one plugin. It ran through three users: an agent with the CLI, an agent with MCP, and a person in the UI (computer use on the cloud app). It establishes how Voronoi Cutouts 0.1.2 behaves on 39 cases in SolidCraft 0.67.0, and which test routes and harness choices work. It does not establish anything about other plugins or 0.66.

**Where it got its information:** It is first-hand. The harness is `tools/e2e/e2e.py` and the cases are `plugins/voronoi-cutouts/e2e/cases.json`. The raw reports, the irrational agent's own case list and the screenshots are in the raw folder.

**Limits:** It covers one plugin and one sandbox with 4 cores, so timings are rough. MCP ran bridged (`--connect`) to the cloud app, not headless. The UI part covered the panel and cut dialogs with a handful of values, not all 39 cases.

## Setup
- **Cases:** 10 planned option combinations, and 29 cases from a separate "irrational user" agent. That agent read the manifest, README, source and tests, wrote 30 cases with classes (must-work / must-refuse-clearly / out-of-scope) and named the suspected code for each. One case was dropped because it duplicated another.
- **Agent with the CLI:** `e2e.py cli` installs the zip (`plugin.install` with a dry run, then the real install), then runs one `solidcraft-cli run` script per case. The script steps are: setup, `inspect.measure`, `plugin.run` (optionally repeated), and `inspect.measure` again.
- **Agent with MCP:** `e2e.py mcp ... --plugin-path <installed folder> -- --connect 127.0.0.1:7878 --token T --allow-path ...` runs each case in its own new tab, then closes it.
- **Person in the UI:** computer use on the cloud app (`tools/cloud-app/ui.sh`): install review, ribbon buttons, both dialogs, face pick and result.

## Results
`plugin check`: no problems. `plugin test --require-cases`: 6/6 pass. Both agents gave the same verdicts: 29 pass and 10 fail. All 10 planned combinations passed.

| Case (class) | What happened | Verdict |
|---|---|---|
| panel-cells-1-border-0-sharp (refuse) | the plate vanished (0 bodies), reported as success | bug |
| panel-border-0 (work) | the panel falls apart into 5 bodies | bug |
| panel-strip-1000x1 (refuse) | 199 loose bodies, reported as success | bug |
| panel-wall-50, panel-rounding-20, panel-200-cells-1mm2 (refuse) | a plain plate with "holes 0", reported as success | bug |
| cut-face-index-no-point (work) | refused: "the pick has no point on the face" | bug (a face index alone should do) |
| cut-point-outside-face (refuse) | reports 24 holes, but the volume is unchanged | bug |
| cut-small-side-face (refuse) | cuts the whole block from the side (60000 → 38108 mm³) | bug |
| cut-strip-1-cell-relax-20 (work) | refused: "used all 10,000,000 fuel" (the dialog-hook budget, before the run) | bug |

Refusals that passed, clear and with the design unchanged: thickness 0.001, cells 12.5, seed -1, string expressions, wrong field names, extent 3, a body that is gone, no face, and a curved face ("-15.000 mm off the face"). panel-1e9 was out of scope: it was refused after 55.8 s (the SMLib extrude failed). That is acceptable, but slow.

UI (cloud app 0.67.0):
- The install review lists both entries under "Ribbon: Plugins (unrecognized tabs appear under Plugins)".
- The Voronoi Panel and Voronoi Cutout buttons open their dialogs. The panel dialog shows a hint ("40 holes, 54 % of the plate open") and a live preview, and it made the panel with the defaults.
- UI-only findings:
  - With wall 50, the hint reads "0 holes, -0 %" while Make panel stays enabled.
  - Border 0 previews loose pieces.
  - The cutout preview, picked near the plate's edge, breaks the edge open.

## Profiling (CLI; fuel and host calls from `usage`; time from `--timings`)
| Case | Time | Fuel | Host calls (limit 256) |
|---|---|---|---|
| cut-defaults-top | 1.0 s | 4.1M | 29 |
| panel-defaults | 1.6–1.9 s | 6.8M | 48 |
| cut-dense-rounded | 4.2–5.0 s | 14.2M | 85 |
| panel-200-relax-20 | 16.2 s | 76.0M | 207 |
| panel-max-cells (200) | 20–23 s | 37.4M | 210 |

`--profile` of panel-max-cells (21.6 s): the plugin's own time (`plugin.run` self) is 0.22 s. Almost all the rest is the kernel:
- one boolean (`SmApiBoolean`) takes 9.7 s;
- `sketch.fillet` takes 2.8 s;
- sketch solves take 2.4 s;
- doc evaluation takes 2.2 s.

Host calls grow at one per cell. At 200 cells it's at 210 of the 256 allowed, so the cell limit is set by the host-call cap, not by fuel. The fuel limit matters only for the dialog hook (10M), and a 1-cell, relax-20 strip already exceeds it.

## Findings about the method
- **The routes found the same bugs.** CLI and MCP gave identical verdicts. The UI added three findings that the agents can't see: a misleading hint, an enabled submit button, and the preview. The CLI is the cheapest route and the UI is the only one that tests the dialog.
- **The irrational agent found all 10 bugs; the planned combinations found none.**
- **A must-work case needs a body count** (`bodies_added`). Without it, "the panel fell apart into 5 pieces" passed as ok.
- **Isolate cases.** In MCP a leaked tab changed a result (15 bodies instead of 1), and the app's 32-tab limit stopped the run.
- **Routes differ between versions.** 0.67 bridged MCP doesn't know `voronoi-cutouts.panel`, and neither does the CLI, so `plugin.run` is the one route that works in both.

## Follow-up: fixes in Voronoi Cutouts 0.1.3 (same day)

All 10 failures were fixed in the plugin, and the e2e cases rerun through the CLI (solidcraft-cli 0.67.0, Linux): 40 pass, 0 fail. `plugin test` 6/6 after updating three expected volumes (holes now keep half a wall from the window edge, so plates keep more material; hole counts unchanged).

- Root cause of the split and vanished panels: holes were clipped to the window but not pulled back from its edge, so with border 0 they reached the plate's edge. Fix: the window edge is treated like a neighbour (gap/2).
- 0-hole patterns are refused with "no hole fits", in the run and in the dialog hint. A dialog hook cannot turn Run off (only `visible`, `enabled`, `choices`, `default`, `value`, `hint` patches), so the hint and the run's refusal are the only signals.
- `model.faces` gives no face boundary. The face's outer edge comes from `model.edges`: an edge's `name` is its two faces' names joined by `|`, with `start`, `mid`, `end` points; chained into loops, the largest is the outer edge.
- Face indexes differ between the mock (index 4 = top) and the real CLI on `tests/block.json` (0 = `F1:+z` top, 4 = `F1:+x`, a 60x10 side). The case cut-face-index-no-point used 4 and now uses 0; on 4 the 60x40 window is rightly refused.
- Reclassified with the plugin's owner's reasoning: panel-cells-1-border-0-sharp and panel-strip-1000x1 now make one valid body (a frame, a ladder), so they are must-work; cut-strip-1-cell-relax-20 (a 1000 mm window on a 100 mm face) is must-refuse, and cut-strip-in-face-relax-20 (90x1) keeps the fuel check (665k fuel, was over 10M).
- Grid::ring visited the whole (2r+1)^2 block per ring and skipped the out-of-grid squares one by one: quadratic on a one-row grid. It now visits only in-grid squares.

### 0.1.3 through MCP and the UI (cloud app v0.67.0, Linux, same day)

- **Agent with MCP**: `e2e.py mcp`, bridged to the cloud app with `--plugin-path` to the installed folder. 40 pass, 0 fail, with the same verdicts as the CLI.
- **UI**: the three problems that only the UI showed are gone.
  - *Wall 50*: the dialog shows the red line "Preview: … no hole fits: …" and no preview. The same text is the hint under Cells. Make panel stays enabled, because a hook can't turn it off. Pressing it shows "The plugin did not run: … no hole fits …", and the design is unchanged.
  - *Border 0*: the preview shows an intact rim. Make panel gives one closed body (8609.2 mm³).
  - *Cutout near the edge* (a 100×60×10 box, top face picked near its left edge): "the 60 × 40 mm window reaches past the face's edge …", with no preview. A pick on a curved fillet face gives "pick a flat face". A pick on a flat hole wall is refused as past the edge.
  - *Normal cut* (top face picked in the middle): the preview shows 24 holes. Cut pattern gives one closed body (46790.4 mm³).
- Screenshots are in `/mnt/project-files/screenshots/voronoi-0.1.3-*.png`.
