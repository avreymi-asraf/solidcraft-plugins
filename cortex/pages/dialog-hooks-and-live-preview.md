---
type: concept
status: developing
updated: 2026-12-17
aliases: [dialog hook, dialog_hook, update-fields, dialog-provider, computed defaults, live preview, plugin.preview]
---
# Dialog hooks and live preview: plugin code that runs while a form is open

## In short
A form normally runs no plugin code until the user presses Run ([[claims/package-publish#install-runs-no-code]]; the vendor reference at 7830a1cc says so in several sections). There are two exceptions, and both put your code inside the dialog. A **dialog hook** is an optional export that the host calls as fields change. It returns patches to the form: computed defaults, choices, hints. A **live preview** runs an edit entry itself on a scratch copy while the user is still editing. Both are documented in the vendor's reference at 7830a1cc (v0.66.0). Two community plugins (Teardrop and Gridfinity, on 0.53) use them, and their code shows uses the docs only describe in general terms. We have not run either feature ourselves.

## Dialog hooks

### What it takes
For a command entry you need three things: `dialog@0.1` in `capabilities`, `"dialog_hook": true` on that entry, and an exported `dialog-provider.update-fields(entry, values)` from the world `command-dialog-plugin` ([[claims/dialogs-and-inputs#dialog-hook-setup]]). The reply may patch only `visible`, `enabled`, `choices`, `default`, `value` and `hint` of fields the schema already declares, so a hook cannot add a field. The host checks the whole reply before applying it, and ignores a malformed reply entirely ([[claims/dialogs-and-inputs#dialog-hook-setup]], [[claims/plugin-contract#dialog-provider-two-reply-shapes]]).

Teardrop shows the build side for Rust. It generates bindings for `command-dialog-plugin` and implements both `entry::Guest` and `dialog_provider::Guest` on one struct ([[claims/plugin-contract#command-dialog-world-one-struct]]). In the WIT Gridfinity vendored (`craft:plugin@0.2.0`, from host 0.53.0) no predefined world exports `entry`, `ui-provider` and `dialog-provider` together, so Gridfinity, which has entries, a hook and a panel, appended a world of its own ([[claims/plugin-contract#custom-world-for-entry-panel-and-dialog]]). That is read from Gridfinity's copy, not from the docs; whether the 7830a1cc WIT adds such a world is not checked.

Importers get a second, different hook. A file-aware importer hook (`dialog@0.1` beside `formats@0.2`, world `importer-dialog-plugin`) receives `{values, file}` and returns `{fields: {...}}`, which may change `title`, `description`, `default` and `enum` or `oneOf` ([[claims/plugin-contract#dialog-provider-two-reply-shapes]], conditions of [[claims/dialogs-and-inputs#dialog-hook-setup]]). The function name is the same and the reply shape is not, so code written for one kind of hook does not carry over to the other. For an importer, `runtime.limits` applies only to this hook: the import itself runs without limits ([[claims/plugin-contract#user-import-ignores-limits]]).

### What the community uses it for
Both plugins use the hook to make the form reflect the model:

- **Fill a field from a pick.** Teardrop reads the picked faces, calls `model.faces`, and sets `diameter` to the picked hole's diameter with a hint. When several holes are picked it sends only a hint, and when nothing usable is picked it sends `{}` ([[claims/plugin-contract#dialog-hook-reads-model-for-patch]]). Gridfinity's `edit` entry reads the stored settings of the picked part and returns a `value` for every field, so the form opens showing that part as it is ([[claims/community-patterns#dialog-hook-fills-edit-form-from-pick]]).
- **Show a derived result.** Gridfinity's `bin` form puts a computed hint under a field: the bin's outside size, or the reason the settings cannot be made ([[claims/community-patterns#dialog-hook-hint-shows-derived-result]]).

So a hook may call read commands on the design (Teardrop calls `model.faces`), even though it cannot save storage ([[claims/dialogs-and-inputs#dialog-hook-runs-for-scripts-too]]).

### It also runs for scripts and agents
This is easy to miss. The hook does not run only for people. Before every scripted call, `plugin.run` call or MCP call of the entry, the host runs it once, read-only. Its budget is at most 10,000,000 fuel and 250 ms. If the hook uses up that budget, the call fails with `exhausted` and the entry never runs ([[claims/dialogs-and-inputs#dialog-hook-runs-for-scripts-too]]). Two things follow, as reasoning:

1. A hook that is slow on a large design breaks the entry for agents, not just the form. Keep it to a few read commands, as Teardrop does.
2. The hook will see input that did not come from the form. Teardrop's hook accepts both the bare values and a `{values: ...}` wrapper ([[claims/plugin-contract#dialog-hook-accepts-wrapped-values]]). By the WIT contract, a command hook receives the bare form values and only an importer's hook receives `{values, file}` ([[claims/plugin-contract#dialog-provider-two-reply-shapes]]). The guard is therefore defensive, not something the docs ask for.

What the pre-run call does to a scripted call's arguments is not written in any claim. Nobody says whether a `value` patch overwrites what the script sent. Gridfinity's edit form does not rely on it: a script that leaves a field out keeps the part's value through sentinels in the plugin's own code ([[claims/community-patterns#keep-sentinels-in-edit-form]]). See [[questions/dialog-hook-value-patch-vs-set-values]].

## Live preview
By default, the dialog of an edit entry previews it: the entry runs on a scratch copy about 300 ms after the inputs stop changing. Read entries, jobs and importers have no preview. The preview run has **none of the plugin's folder or command-group grants**. An entry that needs a file therefore either turns preview off with `"x-solidcraft-preview": false` on its root schema, or checks the `plugin.preview` command (listed in `runtime.commands`, no command group needed), which answers `{"preview": true}` in a preview ([[claims/dialogs-and-inputs#preview-runs-without-grants]]). A long-job entry (`"job": true`) has no Preview box. The reference says so, and Gridfinity's README says the same ([[claims/plugin-contract#long-command-as-job]], [[claims/plugin-contract#long-command-as-job]]).

Gridfinity uses `plugin.preview` for a different reason: speed rather than permissions. In a preview it builds the part without its magnet and screw holes, which take the longest, so the preview keeps up with the user. Run builds them ([[claims/community-patterns#cheaper-preview-build]], [[claims/plugin-contract#plugin-preview-command]]). This is one author's pattern. Our reading, which no source states as a rule: another entry whose slowest part is detail the user does not judge while typing could do the same.

## Where it stops holding
- The rules are the reference at 7830a1cc (v0.66.0). The plugins were written for 0.53. Gridfinity dates `plugin.preview` and field hints to 0.52 ([[claims/plugin-contract#plugin-preview-command]], [[claims/community-patterns#dialog-hook-hint-shows-derived-result]]). Set `min_host_version` accordingly.
- "A form runs no code without a hook" is the vendor reference's statement at 7830a1cc ([[claims/package-publish#install-runs-no-code]], checked against it); it also names a second exception, an entry with `x-solidcraft-dialog: false`, which runs on the click. Nobody here has observed it.
- Whether the host applies a hook's `value` to a field the user has already edited is unknown. Gridfinity's README says it does not ([[claims/community-patterns#dialog-hook-fills-edit-form-from-pick]], conditions), and Teardrop's claim leaves it open.

## Open
- [[questions/dialog-hook-value-patch-vs-set-values]]: what a hook's `value` patch does to a value the user or a script has already set.

## Related
- [[pages/entry-forms-from-input-schemas]]: the static form the hook patches.
- [[pages/entry-placement-and-agent-use]]: the scripted and MCP calls the hook also runs for.
- [[pages/pattern-edit-part-from-stored-settings]] — an edit form that a hook fills from the picked part. Whether "keep the part's value" belongs in the hook or in the entry depends on what a hook's `value` patch does to a value already set, which is open.
- [[pages/pattern-staying-inside-budgets]] — a cheaper build when `plugin.preview` says the run is a preview.
- [[pages/pattern-robust-geometry-from-picks]] — Teardrop's hook reads the model to fill a diameter from the pick.
