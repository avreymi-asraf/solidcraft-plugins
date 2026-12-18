---
type: concept
status: developing
updated: 2026-12-18
aliases: [what a run leaves behind, fully defined sketches, user parameters, timeline folder, component per part, free spot placement]
---
# Results that fit the design

## In short
Both community plugins take care over *what a run leaves in the design*, not only over getting the shape right. Teardrop (1.1.0) constrains and dimensions its sketches and, by its author's account, leaves them fully defined with dimensions the user can edit. Gridfinity (1.7.6) puts each part in its own component and timeline folder, adds named user parameters, and places a new part where it does not collide with what is already there. Each practice comes from one author's code (and, where said, their README), on SolidCraft 0.53.0, captured 2026-12-17. None is a vendor rule, and we have not observed any of the effects in the app.

## The practices

**Editable sketches (Teardrop).** Every sketch is constrained with a diameter dimension, tangents, angle dimensions to the x axis, and horizontal flats with a distance dimension. Teardrop records the `dof` from `sketch.solve` in its reply as `fully_defined` ([[claims/community-patterns#fully-defined-sketches]], [[claims/plugin-contract#sketch-solve-reports-dof]]). The code shows the constraints and the `dof` report. That every sketch ends fully defined, and that its dimensions can be edited afterwards, is the author's account. The code records `dof` but does not act on it.

**Parameters the user can change without the plugin (Gridfinity).** Gridfinity adds user parameters for height in units and for each label's text. The user can change those in Parameters without running the plugin again. Their names are prefixed (`Bin2_`, ...) so they do not clash with earlier parts ([[claims/community-patterns#parameters-for-edits-without-rerun]]). Bigger changes go through its edit entry ([[pages/pattern-edit-part-from-stored-settings]]).

**One component and one folder per part (Gridfinity).** Each part gets its own component, created and activated before the commands, with the previous one activated again afterwards. Every feature the run made is grouped into one timeline folder named like the part. The folder and storage writes are best effort: if they fail, the run does not fail ([[claims/community-patterns#one-component-and-folder-per-run]]). The vendor's tutorial says a run is one undo step ([[claims/plugin-contract#plugin-call-is-one-transaction]]). Teardrop's README says the same of its runs ([[claims/plugin-contract#one-run-one-undo-step]]). The folder makes that single step visible as one unit in the timeline. That last sentence is our reading.

**Placed clear of what is there (Gridfinity).** A new bin or base plate goes on the free spot nearest the origin, on the 42 mm grid, clear of the bounding boxes `inspect.measure` reports for existing bodies. This happens when the placement is Free spot and Position X and Y are left at 0. Edits, drawer plates and Quick parts are placed otherwise ([[claims/community-patterns#new-parts-placed-on-free-spot]]).

## What follows
As we read it, the two authors share an aim: the user should be able to keep working on the result with the host's own tools (sketch dimensions, Parameters, the timeline) without coming back to the plugin. This fits the vendor's statement (v0.66.0) that plugins emit native features and that the initial plugin boundary does not promise automatic replay of plugin code when parameters change ([[claims/plugin-contract#plugin-emits-native-features-only]]): what should stay editable without counting on such replay has to be native. A skill could list these as options for a generator plugin. Which ones pay off depends on the plugin.

## What we observed ourselves (2026-12-18)
On SolidCraft 0.67 we listed what seven plugins leave after one run. They differ widely: some name the body and put every feature in one History folder, our Voronoi Cutouts left `Body1`, `Sketch1`, `Extrude1` and no folder, and only our Lettering added user parameters ([[claims/community-patterns#run-leaves-names-folder-parameters-vary]]). A result that is its own body can be moved with the standard Move tool, and First Gear Maker's edit kept such a move ([[claims/community-patterns#own-body-moves-with-standard-tool-and-survives-edit]]). Lettering's words can be moved in their sketch, but its Edit then puts them back where it stored them, without a warning ([[claims/community-patterns#lettering-edit-undoes-standard-tool-move]]). The owner made this a rule for our plugins: the result must be clear, well named and manageable with the standard tools ([[claims/community-patterns#owner-rule-results-managed-with-standard-tools]]); the principles are in `docs/plugin-interface-principles.md`, part C.

## How our own plugins do it now (2026-12-18)
Both of our plugins were changed to meet the owner's rule. Two ways carried most of it. First, the place lives in the design: sketch points, a sketch plane's origin and a text's position accept parameter expressions, so named parameters hold where the result sits, anyone can change them in the Parameters table, and the plugin's Edit reads the place back from them ([[claims/community-patterns#place-as-parameter-expressions-survives-edit]]). Second, Edit changes its own sketches in place and deletes nothing, so a Move, a fillet or a hole the person added afterwards stays, and it refuses when a later feature would break ([[claims/community-patterns#edit-in-place-without-deleting-keeps-later-work]]). Agent runs passed before the dialogs were right; a pass through the app still found three faults ([[claims/community-patterns#ui-pass-finds-what-agent-runs-miss-again]]).

## Where it stops holding
- Each practice is from one plugin at SolidCraft 0.53.0. The component, folder and parameter commands they use are not described here; see the contract area.

## Related
- [[pages/pattern-edit-part-from-stored-settings]]: edits that the host's own tools cannot make.
- [[pages/pattern-robust-geometry-from-picks]]: the rest of Teardrop's practice.
- [[pages/commands-effects-and-transactions]] — what the host promises a run leaves: native features, no replay, unstable names for duplicate bodies.
