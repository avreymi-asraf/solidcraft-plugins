---
type: concept
status: developing
updated: 2026-12-17
aliases: [slots, ribbon, menu placement, host_ui, x-solidcraft-dialog, plugin entries as MCP tools, agent tools]
---
# Where an entry appears, and the same entry as an agent tool

## In short
One manifest entry reaches three audiences. A person starts it from the Plugins menu or a ribbon button and fills in its form. A panel button can run it directly. An agent calls it as an MCP tool named `<plugin>.<entry>`, with the `input_schema` as the tool's arguments. The schema is written once and serves all three, but the host treats each path differently. Placement is much narrower than "slots" suggests. Agents get stricter argument checking than the form gives. Some paths open no form at all, and an entry that needs a form or the panel's selection fails for an agent. Placement rests on the vendor's reference and tutorial at 7830a1cc (v0.66.0), with Teardrop (0.53) as the only community example. The agent side also rests on our own run of the 78 Workshop plugins over MCP (solidcraft-cli 0.67.0, 2026-12-17).

## Placement in the host
Every entry with host UI already sits in the Plugins menu and in the Model tab's Plugins group. Slots can add more places, but only a few of them do anything ([[claims/dialogs-and-inputs#menu-slots-limited]]):

- A `menu` slot adds a host menu item only when it is named `File` or `Help`.
- A `ribbon` slot adds a group only in a Design tab other than Model.
- Any other slot name adds nothing.

The vendor's tutorial gives the short version: slots place an entry in a ribbon tab or the File or Help menu, and every entry is in the Plugins menu anyway ([[claims/plugin-contract#slots-where-entries-appear]]). The reference's placement table is the exact one, and the two agree. Teardrop declares a `ribbon` slot named `Model` and tells users to start it from Model › Plugins › Teardrop Holes ([[claims/plugin-contract#ribbon-slot-model]]). By the reference's table, that slot adds no new place: the Model tab's Plugins group is where the entry would be anyway. That is our reading. Teardrop's README does not claim more. `ribbon_groups` puts several entries behind one button ([[claims/dialogs-and-inputs#menu-slots-limited]], conditions).

An entry meant only for agents and scripts sets `"host_ui": false`. It then leaves the Plugins menu and group, and it must declare no `slots` and belong to no `ribbon_groups`, or the whole manifest is invalid. Older hosts refuse the field, so set `min_host_version` ([[claims/dialogs-and-inputs#agent-only-entries]]).

## When no form opens
Three paths run an entry without its dialog:

- **A button with no form.** `"x-solidcraft-dialog": false` on the root schema makes the button run the entry immediately. It works only for a command entry with no properties and no dialog hook, and does nothing on any other entry ([[claims/dialogs-and-inputs#dialog-only-for-settings]]).
- **A panel button** runs its entry immediately, with the press event as `params`, and never opens the entry's dialog. An entry that needs user input must be started from the menu or a ribbon slot ([[claims/plugin-contract#panel-button-runs-entry-without-dialog]]). The `forms@0.1` capability is the way around this: an entry can open another entry's form, filled in, once the current run finishes ([[claims/plugin-contract#forms-open-another-entry-form]]). Gridfinity's README, at 0.53, still said a panel cannot open the plugin's forms ([[claims/plugin-contract#panel-cannot-open-plugin-forms]]). The two claims point at different hosts or at a capability Gridfinity did not declare, and no claim settles which.
- **Scripts and agents** never see a form (next section).

## The same entry as an agent tool
Every installed, enabled plugin's command entry is an MCP and assistant tool named `<plugin>.<entry>`. MCP arguments are checked **strictly** against the declared schema. Object schemas are closed unless they allow `additionalProperties` or use schema keywords the checker does not support, and nothing runs when the arguments do not fit. In the assistant chat, every plugin tool call asks for approval ([[claims/dialogs-and-inputs#plugin-entries-are-strict-mcp-tools]]). The vendor states this at v0.66.0, and we saw it on solidcraft-cli 0.67.0 with the 78 Workshop plugins: an unknown argument, a wrong type and a missing required argument were all refused before the plugin ran. The refusal is a JSON-RPC error that names the fault, and for an unknown argument it lists the arguments the entry takes ([[claims/dialogs-and-inputs#mcp-argument-errors-name-the-fix]]). Entries that only a panel runs are tools too ([[claims/dialogs-and-inputs#panel-entries-are-agent-tools]]). The vendor's tutorial gives the reason panels are built from entries: whatever a person does in a panel, an agent can do over MCP ([[claims/plugin-contract#panel-actions-reachable-over-mcp]]). Our run shows where that intent stops (below).

### What the agent is given
- **Little about each entry.** A tool's description is a host preamble followed by the plugin's manifest `description` ([[claims/dialogs-and-inputs#mcp-tool-description-is-plugin-text]]). So in 43 of the 72 plugins that had tools (single-tool plugins included), every tool's description read the same apart from the entry's name ([[claims/dialogs-and-inputs#tool-descriptions-same-across-entries]]). Only 8 of 61 command plugins gave any entry's schema a root `description`, though about half of all fields have one ([[claims/dialogs-and-inputs#root-schema-description-rare]]). The schema is the agent's whole documentation, and the `title`, `description` and `oneOf` titles that label the form are what tell the agent what to send. Our reasoning from these counts: an entry's purpose belongs in a root `description` on its `input_schema`, since the tool description says nothing per entry.
- **The form's annotations too.** The schema reaches the agent with its `x-solidcraft-*` dialog annotations, about a quarter of the schema text over the Workshop ([[claims/dialogs-and-inputs#mcp-schema-keeps-dialog-annotations]]). With every Workshop plugin installed, the tool list was about 2 million characters, and one tool alone was 127,485 ([[claims/dialogs-and-inputs#mcp-tool-list-size]]). Each plugin adds to what every agent must read, whether it uses the plugin or not (our reasoning).
- **Picks as data.** An agent fills a selection field with references such as `{"type": "face", "body", "index", "point"}` or `{"type": "body", "name"}`, and three plugins took them ([[claims/dialogs-and-inputs#agent-picks-as-references]]).

### What breaks for an agent (observed, solidcraft-cli 0.67.0, headless)
- **Opening a form.** An entry whose run opens another entry's form fails over headless MCP with `interactive_required` ([[claims/dialogs-and-inputs#forms-open-fails-over-headless-mcp]]). Where the plugin's edit works by reopening the original form, as in OmiGears and First Gear Maker, the edit entry fails for an agent, and in OmiGears neither the edit entry nor the generator's arguments could change a gear it made ([[claims/community-patterns#form-reopening-edit-blocks-agents]]). Gridfinity's edit takes the pick and only the fields to change, and an agent changed a bin with it in one call ([[claims/community-patterns#gridfinity-edit-works-for-agents]]). Whether the assistant inside the desktop app fares better was not tested.
- **The panel's selection.** Entries that act on the row picked in the plugin's panel refused an agent's call by asking for a click in the panel ([[claims/community-patterns#panel-selection-refusals]]). Only empty arguments were tried, so whether an agent could pass the row is open. As run, though, these entries do not bear out "everything a person does in the panel".
- **A refusal that loses its subject.** A plugin's "`<field>` is required" reached the agent as "<Plugin>: is required", with no field named, in 16 entries of 9 plugins ([[claims/dialogs-and-inputs#invalid-input-field-name-lost-over-mcp]]). Where the name is lost is not known. Until it is, a refusal that also says the thing in words ("pick the body to cast") survives the trip (our reasoning from the sweep's other refusals).

### What worked
Most entries ran with no arguments at all: 179 of 305 called with `{}` made something with their defaults ([[claims/community-patterns#most-entries-run-with-no-arguments]]). Agents could drive multi-step plugins end to end when each reply carried what the next call needed. SolidParts went from search to a placed, resized part by passing ids ([[claims/community-patterns#catalogue-flow-by-ids]]). Machinability's fix reports which findings went, stayed and are new ([[claims/community-patterns#fix-reports-gone-kept-new]]). Go/No-Go's check opens with a headline, a status and counts ([[claims/community-patterns#check-result-headline-status-counts]]). TopOpt refused a premature `optimize` with every missing setup step at once, and Go/No-Go marked a requirement on a missing body as pending with the entry that removes it ([[claims/community-patterns#refusal-lists-next-steps]]). A failed run's error also ends with the plugin's last log lines ([[claims/check-test-debug#mcp-error-carries-last-log-lines]]). Each of these is one plugin's practice, seen in one run. Taken together (our reasoning), they show what lets one entry serve a person and an agent: defaults that make sense, arguments rather than app state for targets, and results and refusals written as data that name the next step.

### Other consequences for whoever writes the schema (our reasoning)
- An extra key that a form would never send makes an agent's call fail, unless the schema allows it. An entry that carries hidden values such as an id needs `"additionalProperties": true`, as the `forms@0.1` example uses ([[claims/plugin-contract#forms-open-another-entry-form]]).
- Agent calls do not go through the form, but they do go through the entry's dialog hook, which runs once first under a tight budget ([[claims/dialogs-and-inputs#dialog-hook-runs-for-scripts-too]]; see [[pages/dialog-hooks-and-live-preview]]). A folder field gives agents no access ([[claims/dialogs-and-inputs#read-folder-for-one-run]]).
- Engine calls that already exist (`<plugin>.<entry>` from scripts) still pass inputs through unchanged ([[claims/dialogs-and-inputs#plugin-entries-are-strict-mcp-tools]], conditions). So only MCP is strict, and the entry's code must still check its own input ([[pages/entry-forms-from-input-schemas]], last section).

## Where it stops holding
- The placement table is the reference at 7830a1cc (v0.66.0). Teardrop's placement is from 0.53. Earlier hosts may have placed `ribbon`/`Model` differently, and no claim says so either way.
- The agent observations are one run of each call, with solidcraft-cli 0.67.0 headless on Linux, with the Workshop plugin versions of 2026-12-17. No dialog or panel drawn by the desktop app was seen. The claims behind them are drafts until verified.

## Related
- [[pages/entry-forms-from-input-schemas]]: the schema that is both form and tool arguments.
- [[pages/dialog-hooks-and-live-preview]]: the code that runs before an agent's call.
- [[pages/pattern-validate-inputs-and-refuse-clearly]] — MCP is the one path documented to check arguments strictly; the form and scripts are where a plugin's own checks matter most (reasoning from both pages, pending the open question there).
- [[pages/pattern-panel-built-on-entries]] — panel entries with empty schemas and no slots, which open no form.
