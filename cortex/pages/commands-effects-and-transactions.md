---
type: concept
status: developing
updated: 2026-12-17
aliases: [commands.run, effect read, effect edit, transaction, undo step, entry execute, command surface]
---
# Commands, effects and transactions

## In short
A command plugin does its work by calling SolidCraft's own commands, the same ones MCP clients and `solidcraft-cli exec` get, as JSON in and JSON out ([[claims/plugin-contract#app-commands-are-json-data]], [[claims/plugin-contract#commands-run-mirrors-cli-exec]]). It may call only the ids its manifest lists ([[claims/plugin-contract#commands-listed-exactly]]). Each run happens inside one transaction: kept whole as one undo step if it succeeds and the result evaluates, discarded whole otherwise, even if the guest caught the error ([[claims/plugin-contract#plugin-call-is-one-transaction]], [[claims/plugin-contract#refusal-poisons-transaction]], [[claims/plugin-contract#run-accepted-only-if-features-evaluate]]). The transaction rules are the vendor docs' at 7830a1cc: the refusal rule is stated by three documents, the one-undo-step rule by two, and the conditions for accepting a run by the runtime reference alone; nothing was run by us. the command-by-command details come from the code of two community plugins on SolidCraft 0.53.

## One entry point, JSON both ways
The component exports one function, `entry.execute(entry, params)`: the entry's name from the manifest and its form's values as a JSON string in, JSON or a `plugin-error` out ([[claims/plugin-contract#command-plugin-imports-and-export]]). Inside, `commands.run(command, args)` takes a command id and JSON arguments; the WIT names no app type, so which commands exist and what they reply is data, not contract ([[claims/plugin-contract#app-commands-are-json-data]]). That makes `solidcraft-cli exec <id> '{...}'` the way to learn a command before calling it from a plugin ([[claims/plugin-contract#commands-run-mirrors-cli-exec]], [[claims/check-test-debug#cli-commands-and-exec-to-explore]]).

No state survives between runs: every invocation gets a fresh instance ([[claims/plugin-contract#no-state-between-runs]]); data that must persist with a design goes through the `storage.*` commands under `storage@0.1` ([[claims/plugin-contract#no-state-between-runs]]), and per-user settings, kept outside designs, through `user-storage@0.1` ([[claims/plugin-contract#user-storage-budget]]; see [[pages/plugin-data-and-storage]]).

## The allow-list and the effect
- Every command called must be listed by exact id; any other is refused at run time with `permission_denied: command ... is not granted` ([[claims/plugin-contract#commands-listed-exactly]]). Commands that reach past the open design also need their group granted ([[claims/plugin-contract#sensitive-command-groups]]; see [[pages/permissions-and-grants]]).
- An entry declares `effect: read` or `edit`. A read entry can call only commands the catalog marks as read ([[claims/plugin-contract#read-entry-read-commands-only]]), and is refused the file-writing import as well, so an entry that writes anything, even user settings, must be `edit` ([[claims/plugin-contract#read-entry-cannot-write]]).
- Which commands count as read is the catalog's, not obvious from the name. Gridfinity found `model.body_features` refused and `body.print_faces` allowed in a read entry ([[claims/plugin-contract#read-entry-command-restrictions]]), and `select.set` counted as an edit although it changes nothing in the design ([[claims/plugin-contract#select-set-needs-edit-effect]]). Both are one author's observations on 0.53.0. The lesson for a skill: test each read entry's commands with `plugin test`, do not guess.

## The transaction
- A successful call is one undo step; a failed one rolls back its edits and deletes its staged file writes ([[claims/plugin-contract#plugin-call-is-one-transaction]]). Teardrop's README reports the same from the user's side: one run is one undo step however many holes it cuts ([[claims/plugin-contract#one-run-one-undo-step]]).
- A refused host call, a trap, an invalid result or an exhausted budget discards the whole transaction, even when the guest catches the error and returns success ([[claims/plugin-contract#refusal-poisons-transaction]]). Catching a refusal in guest code therefore buys nothing: the run is lost either way.
- A feature that fails to compute is not a refusal: the reply carries the error and the run goes on, so the plugin can fix or delete the feature. But the run is accepted only if the result is valid JSON, every feature it added or changed evaluates, no feature newly fails, and the budget held ([[claims/plugin-contract#run-accepted-only-if-features-evaluate]]).
- By a code comment of Gridfinity's author on 0.53.0 (their understanding, not checked by us), a panel entry that returns an error loses its changes too, which is why Gridfinity reports failure in a panel field and returns success ([[claims/plugin-contract#panel-error-undoes-the-run]]).
- The test guide, describing an experimental branch test build, says that on the desktop a run computes on a worker, and its result is not adopted if the user stops it or the design, selection, context, disabled plugins or ceilings change before it finishes; not observed by us ([[claims/plugin-contract#desktop-result-dropped-on-change]]).

## What a run leaves behind
A plugin computes outside the kernel and emits ordinary native commands or validated native features; the initial boundary promises no custom feature types and no replay of plugin code when parameters change ([[claims/plugin-contract#plugin-emits-native-features-only]]). The test guide's `example-box` shows the consequence: its box is an ordinary editable feature, and reopening the design runs no plugin code ([[claims/plugin-contract#plugin-output-is-native-geometry]]). A plugin that wants its parameters to be editable later has to keep them itself; the community answer is design storage and an edit entry that rebuilds ([[claims/community-patterns#edit-entry-rebuilds-from-stored-settings]]).

## What the command surface looks like from a plugin
These are read from community code on SolidCraft 0.53.0, first-hand for what the author sends and reads, not the vendor's statement of the full command:
- `model.faces {"body"}` replies with faces carrying `index`, `name`, `surface_type`, `centroid`, `area`, and plane or cylinder fields ([[claims/plugin-contract#model-faces-reply-fields]]). A viewport face pick carries `type`, `body`, `point` and `index`; a scripted pick has no `index` and is resolved by its point with `inspect.classify_points` ([[claims/plugin-contract#face-pick-reference-shape]]).
- After `sketch.create`, the sketch commands name no sketch: they act on the one just created; only `solid.extrude` takes its id ([[claims/plugin-contract#open-sketch-implicit-target]]). `sketch.solve` replies with `dof` ([[claims/plugin-contract#sketch-solve-reports-dof]]). A `solid.extrude` cut takes one of several end conditions ([[claims/plugin-contract#extrude-cut-arguments]]).
- A body created under a name already in the design gets an automatic name that a rebuild does not keep, so features aimed at it lose their target; Gridfinity picks a free name first ([[claims/plugin-contract#duplicate-body-name-gets-unstable-auto-name]]).
- `model.mesh` returns an evaluated body's mesh, refused above 8192 vertices or 16384 triangles and bounded by the 1 MiB result limit ([[claims/plugin-contract#model-mesh-size-limits]]).
- `plugin.preview` tells a run it is a dialog's live preview (from 0.52, by Gridfinity's comment) ([[claims/plugin-contract#plugin-preview-command]]).
- A dialog hook may read the model too: Teardrop's calls `model.faces` to fill a diameter from the picked hole ([[claims/plugin-contract#dialog-hook-reads-model-for-patch]]), and guards against two input shapes because it is not sure which the host sends ([[claims/plugin-contract#dialog-hook-accepts-wrapped-values]]); the host's rule is in [[claims/dialogs-and-inputs#dialog-hook-setup]].

## Runs from agents and scripts
Each entry is a tool for agents: `<plugin id>.<entry>` in the assistant chat and MCP, since 0.45 by Gridfinity's README, with the assistant asking before each run ([[claims/plugin-contract#entries-exposed-as-assistant-tools]], [[claims/dialogs-and-inputs#plugin-entries-are-strict-mcp-tools]]). The book states, as a design intent, that because a panel click runs an ordinary entry, an agent over MCP can do everything a person does in the panel; nothing was run by us ([[claims/plugin-contract#panel-actions-reachable-over-mcp]]). A script runs an entry with `plugin.run` and the exact content hash `plugin.inspect` returned ([[claims/plugin-contract#consent-hash-covers-exact-bytes]]). Gridfinity's README says SolidCraft checks a script's settings against the entries' forms and that old field names are no longer accepted from scripts, without saying whether host or plugin refuses them; not checked by us ([[claims/plugin-contract#script-params-validated-against-schema]]).

## Related
- [[pages/budgets-and-limits]]: the budget a run must stay within.
- [[pages/permissions-and-grants]]: what a run may reach beyond the design.
- [[pages/pattern-plan-as-data-then-run]] — because commands are JSON data and the same as `solidcraft-cli exec`, a plugin can build its run as a plain list of commands, test it without the host and print it as a CLI script.
- [[pages/pattern-results-that-fit-the-design]] — a run leaves only native features and no replay, so making its result editable and tidy is the plugin's own work; that page shows how two authors do it.
- [[pages/pattern-edit-part-from-stored-settings]] — the community answer to "no replay of plugin code": store the settings and rebuild.
- [[pages/check-running-plugins-headless]] — `solidcraft-cli exec` and scripts, the way to learn a command's reply before calling it from a plugin.
- [[pages/pattern-robust-geometry-from-picks]] — what one author learned about face picks and `inspect.classify_points` from the command surface described here.
