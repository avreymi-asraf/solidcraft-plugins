---
type: concept
status: developing
updated: 2026-12-17
aliases: [slots, ribbon, menu placement, host_ui, x-solidcraft-dialog, plugin entries as MCP tools, agent tools]
---
# Where an entry appears, and the same entry as an agent tool

## In short
One manifest entry reaches three audiences. A person starts it from the Plugins menu or a ribbon button and fills in its form. A panel button can run it directly. An agent calls it as an MCP tool named `<plugin>.<entry>`, with the `input_schema` as the tool's arguments. The schema is written once and serves all three, but the host treats each path differently. Placement is much narrower than "slots" suggests. Agents get stricter argument checking than the form gives. Some paths open no form at all. All of this rests on the vendor's reference and tutorial at 7830a1cc (v0.66.0), with Teardrop (0.53) as the only community example of placement.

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
Every installed, enabled plugin's command entry is an MCP and assistant tool named `<plugin>.<entry>`. MCP arguments are checked **strictly** against the declared schema. Object schemas are closed unless they allow `additionalProperties` or use schema keywords the checker does not support, and nothing runs when the arguments do not fit. In the assistant chat, every plugin tool call asks for approval ([[claims/dialogs-and-inputs#plugin-entries-are-strict-mcp-tools]]). The vendor's tutorial gives the reason panels are built from entries: whatever a person does in a panel, an agent can do over MCP ([[claims/plugin-contract#panel-actions-reachable-over-mcp]]).

Consequences for whoever writes the schema (our reasoning from these claims):

- The schema is the agent's whole documentation. The `title`, `description` and `oneOf` titles that label the form also tell the agent what to send.
- An extra key that a form would never send makes an agent's call fail, unless the schema allows it. An entry that carries hidden values such as an id needs `"additionalProperties": true`, as the `forms@0.1` example uses ([[claims/plugin-contract#forms-open-another-entry-form]]).
- Agent calls do not go through the form, but they do go through the entry's dialog hook, which runs once first under a tight budget ([[claims/dialogs-and-inputs#dialog-hook-runs-for-scripts-too]]; see [[pages/dialog-hooks-and-live-preview]]). A folder field gives agents no access ([[claims/dialogs-and-inputs#read-folder-for-one-run]]).
- Engine calls that already exist (`<plugin>.<entry>` from scripts) still pass inputs through unchanged ([[claims/dialogs-and-inputs#plugin-entries-are-strict-mcp-tools]], conditions). So only MCP is strict, and the entry's code must still check its own input ([[pages/entry-forms-from-input-schemas]], last section).

## Where it stops holding
- The placement table and MCP strictness are the reference at 7830a1cc (v0.66.0). Teardrop's placement is from 0.53. Earlier hosts may have placed `ribbon`/`Model` differently, and no claim says so either way.
- None of this has been observed by us.

## Related
- [[pages/entry-forms-from-input-schemas]]: the schema that is both form and tool arguments.
- [[pages/dialog-hooks-and-live-preview]]: the code that runs before an agent's call.
- [[pages/pattern-validate-inputs-and-refuse-clearly]] — MCP is the one path documented to check arguments strictly; the form and scripts are where a plugin's own checks matter most (reasoning from both pages, pending the open question there).
- [[pages/pattern-panel-built-on-entries]] — panel entries with empty schemas and no slots, which open no form.
