---
type: concept
status: developing
updated: 2026-12-17
aliases: [edit entry, re-edit a part, stored part settings, Edit bin, rebuild from settings]
---
# Editing a part from its stored settings

## In short
A plugin cannot count on the host to re-edit what it made: the vendor's runtime reference (v0.66.0) says the initial plugin boundary promises neither persistent custom feature types nor automatic replay of plugin code on parameter changes ([[claims/plugin-contract#plugin-emits-native-features-only]]), and a plugin keeps nothing in memory between runs ([[claims/plugin-contract#no-state-between-runs]]). Gridfinity (1.7.6, SolidCraft 0.53.0) still lets the user edit a bin it made. It remembers how each part was made in the design's own storage, and its `edit` entry deletes the part and builds it again with the changed settings. This is one author's design, taken from their code and README. The cortex holds no second plugin that edits the same way. OmiGears and First Gear Maker edit by reopening the original form instead, which an agent cannot use (below).

## How Gridfinity does it
1. **Remember the recipe.** For each part it makes, Gridfinity stores, under the part's body name in the design's plugin storage: the entry and params, the timeline folder, the feature ids, the names its parameters got, and its component ([[claims/community-patterns#per-part-settings-kept-in-design-storage]]). It does this through the `storage.get` and `storage.patch` commands ([[claims/plugin-contract#storage-used-through-commands]]). By the author's comment on a bug they hit (#20), not checked by us, `storage.patch` merges into what is stored, so Gridfinity sets the old item's key to null before writing its replacement, or the old fields would stay ([[claims/plugin-contract#storage-patch-merges]]).
2. **Show the current settings.** The `edit` entry has a dialog hook. When a body is picked, the hook reads that part's stored settings and fills every field, so the form opens showing what the part has ([[claims/community-patterns#dialog-hook-fills-edit-form-from-pick]]).
3. **Let a script change one thing.** Each field has a sentinel that means "keep what the part has": `"Keep"` in choices, 0 or -1 in numbers, empty text, `-` to clear. A script that leaves a field out, or at its sentinel, changes nothing there ([[claims/community-patterns#keep-sentinels-in-edit-form]]).
4. **Check, delete, rebuild, all in one run.** The new plan is built and checked before anything is deleted ([[claims/community-patterns#validate-plan-before-destructive-edit]]). The old part is removed (its component or its timeline folder, plus its parameters), and the original entry runs again with the stored params merged with the user's changes ([[claims/community-patterns#edit-entry-rebuilds-from-stored-settings]]).

## What it costs
- Features the user added to the old part afterwards then fail. Gridfinity's reply carries a warning with their count ([[claims/community-patterns#edit-entry-rebuilds-from-stored-settings]]). In Gridfinity's edit, the user's later work on the part is lost; a skill that teaches this pattern should say so.
- The part's identity is its body name. By the author's code comment (their observation on SolidCraft 0.53.0, not checked by us), a body created with a name already in use gets an automatic name that SolidCraft does not keep when it rebuilds the design, so features made for it lose their target; Gridfinity picks a free name before it runs ([[claims/plugin-contract#duplicate-body-name-gets-unstable-auto-name]]).
- Stored settings outlive the plugin's field names. The README says old field names are still read from settings stored in saved parts, though scripts may no longer use them ([[claims/plugin-contract#script-params-validated-against-schema]]).

For smaller changes, Gridfinity also adds user parameters that can be changed without running the plugin at all ([[claims/community-patterns#parameters-for-edits-without-rerun]]). See [[pages/pattern-results-that-fit-the-design]].

## The same edit from an agent
The pattern also decides whether an agent can edit a part. Gridfinity's `edit` takes the part as a pick plus only the fields to change. Over headless MCP (solidcraft-cli 0.67.0) an agent sent the bin and `cells_x: 2`, and got the bin back two cells wide in one call ([[claims/community-patterns#gridfinity-edit-works-for-agents]]). OmiGears and First Gear Maker take the other road: their edit entries reopen the gear's original form, already filled. Over MCP that fails with `interactive_required`, and OmiGears' generator takes no argument naming an existing gear, so there an agent cannot change a gear it made (First Gear Maker's other routes were not checked) ([[claims/community-patterns#form-reopening-edit-blocks-agents]], [[claims/dialogs-and-inputs#forms-open-fails-over-headless-mcp]]). Both are single runs, seen once. Our reasoning: an edit entry that works without a form, taking the target and the changes as arguments with "keep" for the rest, serves both a person and an agent. Reopening a form serves only the person.

## Where it stops holding
- One plugin, SolidCraft 0.53.0, 2026-12-17; its use by an agent was seen once on solidcraft-cli 0.67.0. The storage commands and limits are documented by the vendor (v0.66.0; [[claims/plugin-contract#design-storage-setup]]), but the edit pattern built on them is only this author's.
- Whether checking the plan before deleting is needed, or only gives a clearer message, depends on whether a failed run is rolled back. See [[pages/pattern-plan-as-data-then-run]].

## Related
- [[pages/pattern-plan-as-data-then-run]]: what makes "check before delete" possible.
- [[pages/pattern-panel-built-on-entries]]: the panel that lists the stored parts.
- [[pages/plugin-data-and-storage]] — design storage, where the settings are kept.
- [[pages/dialog-hooks-and-live-preview]] — the hook that fills the edit form from the pick; what its `value` patch does to a set value is open.
- [[pages/entry-forms-from-input-schemas]] — the form being prefilled.
- [[pages/commands-effects-and-transactions]] — no replay of plugin code, the reason this pattern exists.
