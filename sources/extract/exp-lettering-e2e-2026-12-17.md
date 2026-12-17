---
type: source
kind: experiment
origin: "Claude, thread 'Plan a text-on-object lettering plugin'"
published: 2026-12-17
captured: 2026-12-17
location: "plugins/lettering 0.1.0; solidcraft-cli 0.67.0 (641e72b7); cloud desktop app 0.67.0 (934fab2a)"
version: lettering 0.1.0
read: full
route: written here
raw: sources/raw/exp-lettering-e2e-2026-12-17/
---
# Experiment: e2e, UI, irrational-user and profiling tests of Lettering

## Notes
**What it is and what it can establish:** The second run of the owner's testing policy
(`.claude/skills/solidcraft/references/testing.md`), on a plugin with an Edit entry, stored
settings and many option combinations. It ran through the three users the policy names: an agent
with the CLI, an agent with MCP, and a person in the UI. It shows which kinds of fault each route
finds, and it records host facts that a lettering plugin, or any plugin that edits its own
features, runs into.

**Where it got its information:** First-hand. The harness is `tools/e2e/e2e.py`, the cases are
`plugins/lettering/e2e/cases.json` (110), and the plugin's own cases are `plugins/lettering/tests/`
(11). The raw folder holds both final reports (`cli.*`, `mcp.*`), the irrational agent's own case
list and report as it handed them over, and screenshots: the UI before and after its fixes, the
agent's pictures from the reply's camera, and two of the irrational agent's pictures.

**Limits:** One sandbox with 4 cores, so the times are rough. MCP ran bridged (`--connect`) to the
cloud app, not headless. The UI test covered about twenty steps by hand, not all 110 cases. Nothing
was checked on the owner's PC (SolidCraft 0.66).

## Setup
- **Plugin:** two entries, `add` (ribbon "Lettering") and `edit` (ribbon "Edit Lettering", with a
  dialog hook that lists the letterings and fills the fields). Settings are kept with storage@0.1;
  the words, size and depth are design parameters.
- **Cases:** 80 planned (every line kind, relief, side, direction, face kind, language, edit of
  each field, refusals), then 30 from a separate "irrational user" agent that read the manifest,
  README, source and tests and ran its cases through the CLI. It was told not to repeat the
  planned cases.
- **Agent with the CLI:** `e2e.py cli`, one `solidcraft-cli run` script per case. **Agent with
  MCP:** `e2e.py mcp ... --plugin-path <installed folder> -- --connect 127.0.0.1:7878`. **Person:**
  `tools/cloud-app/ui.sh` on the cloud app, plugin installed from its zip through Preferences ›
  Plugins › Install plugin….
- The harness gained a `reply` check (a subset of the last run's reply, numbers within 1e-6), so an
  edit case can say what must have changed.

## Results

### Planned cases (CLI, then MCP)
78 of 78 passed on both routes, with the same verdicts, after three fixes to the cases themselves
(text is required; a second run on the same spot lands on the first lettering's letters; a turn
doesn't change the volume). Then a planned case found a real bug: **an edit that names one field
changed nothing.** `edit {lettering, direction: 90}` ran cleanly and left the direction at 0. Cause:
SolidCraft drops a field whose `x-solidcraft-visible-when` is false, also when a program supplies
it, and a condition on a field the program left out (`line`) matches neither `eq` nor `in`. Fix:
each of Edit's conditions also holds when its controlling field is missing; the reply echoes the
settings used; seven `edit-only-*` cases check them with `reply`.

### The UI (cloud app 0.67.0)
Worked: the install review, the ribbon buttons, fields that show only when they apply, the live
preview while typing (Hebrew mixed with Latin read correctly), refusals shown in red in the dialog,
a ring badge, words along an edge, words recessed on a round post, Edit (it lists the letterings
and refills every field when the choice changes), one undo step for a run (model and stored
settings together), the font picker, and the Parameters table (changing `Lettering2_text` updated
the model).

Found only in the UI, all fixed:
- Descriptions written for agents (backticks, JSON) showed in the dialog and its tooltip. Dialog
  text is now plain; script formats moved to the field tooltips.
- Angles showed without a unit. `"unit": "deg"` works ("0.0 deg").
- Words along an edge that ran into another lettering's raised ring failed with SolidCraft's own
  error: `inspect.classify_points` with `face` refuses points that lie inside the part. The fit
  check now classifies without `face` and refuses in the plugin's words.

### Irrational-user cases
The agent's 30 cases: the harness failed 14, and the agent judged 4 of its passes wrong (unclear
or misleading). Bugs it found, with the fix:

| Case | What happened | Fix |
|---|---|---|
| edit-folder-holds-body | Edit deleted a box the user had moved into the lettering's folder | delete only the lettering's own features; rebuilt features go back into that folder |
| edit-sketch-reused | Edit deleted "Stamp", an extrude built on the lettering's sketch (and 7 bodies) | `timeline.dependents` first; refuse, naming Stamp and the Parameters table |
| edit-after-height-change | refused after the box got taller: the saved point was now inside | carry the saved point onto the plane the sketch lies on now |
| edit-body-renamed | refused: "no body named Body1" | a body that is gone is found again by the point |
| edit-param-renamed | after `Lettering1_text` → `Words`, Edit used the old words and left `Words` unused | find the parameter by the comment the plugin gave it |
| edit-place-empty | an empty "Move to" was refused | an empty pick keeps the saved one |
| text-500-flat | "command result size (1048576 bytes): sketch.inspect returned 4701598 bytes" | refuse words past 1400 outline curves (about 80 letters); text field at most 200 |
| many-bodies-point-only | 131 bodies: "used all 256 host calls" | look a point up with one call per body (up to 200 bodies) |
| arc-radius-huge-negative, line-length-tiny | SolidCraft's own messages | bounds checked first (radius at most 10 m, a line 0 or at least 0.01 mm) |
| point-in-air-cylinder | accepted a point 40 mm above a cylinder (on its infinite surface) | the snapped point must classify as "on" |
| circle-radius-smaller-than-letters | letters crossed each other, reported as success | refuse words longer than their circle or arc |
| cut-hollow-box | Cut through also cut the far wall | `to_next` instead of `through_all` |
| gap-larger-than-face | the refusal blamed Size | the advice names Gap when the gap is the cause |

Reclassified, with the reason in each case's `note`: Edit without `lettering` changes the newest
lettering (the dialog's choice; documented), unknown fields are refused by SolidCraft before the
plugin runs, an arc radius past 10 m and an edit that would delete a feature built on the
lettering are clear refusals, and words larger than a fillet carry on over the tangent faces
beside it, which is what SolidCraft's emboss does for a side of flats and rounds (out of scope).

### Final runs (same build)
- `plugin check`: no problems. `plugin test --require-cases`: 11 of 11. `cargo test --lib`: 15.
- CLI: 110 of 110. MCP (bridged to the app): 110 of 110, the same verdicts as the CLI.
- UI, installed from the final zip: Edit listed both letterings and refilled every field; typing
  new words and a new size updated the preview at once; Update rebuilt Lettering 2 in its own place
  in the history, with no errors, and the Parameters table showed the new words and size.

## Profiling (CLI, 81 successful runs)
| Measure | Median | Max | Limit |
|---|---|---|---|
| Fuel | 11.2M | 37.2M (add-overline) | 4,000M |
| Host calls | 19 | 149 (a point alone among 131 bodies) | 256 |
| Peak memory | | 2.4 MB | 64 MiB |
| `plugin.run` time | 0.74 s | 6.3 s (add-sphere) | |

Time is the kernel's: the slowest runs are a sphere (6.3 s), an edit with a later feature (2.5 s),
an edit to Cut through (2.3 s) and a cone (2.1 s). The plugin's own running time is a few
milliseconds.

## Findings about the method
- **Each route found its own kind of fault.** The planned cases found the silent no-op edit; the
  UI found wording, units and a host error that only the dialog's picks reached; the irrational
  agent found the data-loss and maintenance bugs (an edit after the part changed, or with a
  person's work around the lettering). CLI and MCP gave the same verdicts throughout.
- **Edit entries need `reply` checks.** A successful run that changed nothing passed every other
  check.
- **A plugin that rebuilds its own features must look at what depends on them first.** Deleting a
  sketch or a folder takes more than the plugin made.
- **Agents can see the result.** The reply's `look` is a camera aimed at the words; MCP
  `screenshot {camera}` and `solidcraft-cli snapshot --camera` render it face on (the raw folder has
  three such pictures).
