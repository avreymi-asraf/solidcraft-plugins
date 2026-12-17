---
type: concept
status: developing
updated: 2026-12-17
aliases: [face picks, robust picks, stale face index, classify_points tricks, Teardrop geometry]
---
# Robust geometry from picks and probes

## In short
Teardrop Holes (1.1.0, SolidCraft 0.53.0) is an edit plugin that reads the model it cuts. It treats what the host hands it as fragile and checks it against the model:

- face indices are resolved before anything changes them;
- a pick's point is treated as approximate;
- questions the host has no direct command for are answered by probing with `inspect.classify_points`;
- a cut that changed nothing counts as a failure.

All of this comes from one author's code and comments. Where the author explains a host behaviour (faces renumber after a cut, the pick point lies on the drawn mesh), that is the author's statement, and we have not observed it.

## The practices

**Resolve every pick before the first edit.** Teardrop looks up every face pick through `model.faces` before its first cut. Its author's reason: each cut renumbers the faces, so an index from the dialog is valid only against the model as it was when the run started ([[claims/community-patterns#resolve-all-picks-before-editing]]). A pick reaches the plugin with `type`, `body`, `point` and, from the viewport, `index`. A pick without `index`, as in test cases and scripts, is resolved by classifying its point ([[claims/plugin-contract#face-pick-reference-shape]]).

**Treat the pick point as approximate.** On a flat face, Teardrop projects the point onto the face's exact plane and refuses it if it is more than 0.5 mm off. On a round face it trusts the index and uses the point only to notice a stale index ([[claims/community-patterns#pick-point-off-exact-face]]). The fields it reads from `model.faces` (plane normal, cylinder axis, origin and radius) are listed in [[claims/plugin-contract#model-faces-reply-fields]].

**Probe with `classify_points` where no command answers directly.** Two uses:
- *Finding where a line leaves the body.* Among the commands it uses, Teardrop has no ray cast. It walks the line in windows of 256 points, starting 0.02 mm apart and doubling the spacing each window, narrows the exit down to 1e-7 mm, and uses that point as the extrude's `to`. The author notes that a gap narrower than the current spacing can be stepped over ([[claims/community-patterns#exit-face-by-classify-walk]]). Whether the host offers a direct command for this is open: [[questions/host-ray-cast-command]].
- *Telling a hole from a boss.* It classifies the centroid of the whole round wall, which lies on the axis. `outside` (air on the axis) means a hole; anything else is refused as a boss or bar, and a test case expects that refusal ([[claims/community-patterns#classify-centroid-hole-vs-boss]]).

**Check that the edit did something.** A `solid.extrude` reply with no `changed_bodies`, or an empty list, is reported as `invalid_input` on `faces` ("cuts nothing"), not as success ([[claims/community-patterns#empty-changed-bodies-as-error]]).

## Why this matters for a skill
The common thread, as we read it: inputs and replies are checked against the model's own geometry, and a doubtful result becomes a refusal instead of a wrong cut. A skill that teaches edit plugins working from picks could pass on the first two practices as warnings. They rest on the author's statement about the host, so the skill should say so. The probing tricks are workarounds for commands this one plugin did not use. They should be taught as options, not as the way the host must be used.

## Where it stops holding
- One plugin, SolidCraft 0.53.0, captured 2026-12-17. Face renumbering and the mesh-point offset are the author's account, not a vendor rule, and we have not observed them.
- The hole-versus-boss test works only for a whole round wall, whose centroid lies on its axis.
- The 256-points-per-call limit on `inspect.classify_points` is the author's figure.

## Open
- [[questions/host-ray-cast-command]]: is there a host command that gives where a line leaves a body?

## Related
- [[pages/pattern-validate-inputs-and-refuse-clearly]]: how these refusals reach the user.
- [[pages/pattern-results-that-fit-the-design]]: the fully defined sketches Teardrop leaves behind.
- [[pages/pattern-staying-inside-budgets]]: the classify walk's cost in host calls.
- [[pages/entry-forms-from-input-schemas]] — the selection fields picks come from.
- [[pages/commands-effects-and-transactions]] — the face-pick shape and `model.faces` reply as read from the same code.
- [[pages/dialog-hooks-and-live-preview]] — Teardrop's hook reads the picked face to fill a field.
