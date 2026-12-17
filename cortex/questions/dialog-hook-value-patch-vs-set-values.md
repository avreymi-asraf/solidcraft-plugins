---
type: question
status: open
created: 2026-12-17
asked_by: a consolidate (dialogs and inputs)
description: dialog hook value patch default user-edited field scripted call plugin.run MCP arguments overwrite
---
# What does a dialog hook's `value` patch do to a value the user or a script has already set?

A command entry's dialog hook may return `value` (and `default`) patches for declared fields, and the host runs the same hook once before every scripted, `plugin.run` or MCP call. A plugin author needs to know whether the hook can fill fields in for a script, or could overwrite what the script sent. They also need to know whether, in the form, a patch replaces a field the user has already edited. The answer decides whether an edit form's "keep the part's value" logic belongs in the hook or in the entry's own code.

## What we have
- [[claims/dialogs-and-inputs#dialog-hook-setup]]: the patchable keys include `value` and `default`.
- [[claims/dialogs-and-inputs#dialog-hook-runs-for-scripts-too]]: the hook runs read-only before scripted and MCP calls. The claim does not say whether its patches change the call's arguments.
- [[claims/community-patterns#dialog-hook-fills-edit-form-from-pick]]: Gridfinity's README says a field the user already changed is not filled in again (the author's statement, at 0.53).
- [[claims/plugin-contract#dialog-hook-reads-model-for-patch]]: Teardrop returns a `value` patch. Its claim notes that whether the host applies it is not shown.
- [[claims/community-patterns#keep-sentinels-in-edit-form]]: Gridfinity handles "keep" for scripts in its own code, through sentinels, rather than relying on the hook.

## What would answer it
The "Computed fields with an optional dialog hook" section of the reference at 7830a1cc, read for how patches are merged. Or an experiment: an entry whose hook patches `value` on a field, run once from the dialog after editing that field and once by `plugin.run` with the field set, recording the params the entry receives each time.

## Searched
Only the claims above (consolidate reads no source).
