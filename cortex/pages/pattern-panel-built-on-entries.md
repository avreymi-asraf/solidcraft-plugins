---
type: concept
status: developing
updated: 2026-12-17
aliases: [panel pattern, panel actions, panel data, workspace, plugin settings]
---
# A panel built on ordinary entries

## In short
Gridfinity (1.7.6, SolidCraft 0.53.0) is the only community plugin in the cortex with a panel and a workspace. Its panel does almost nothing by itself. Every widget action calls an ordinary manifest entry, and the panel's data is rebuilt from what the plugin stored in the design. This is one author's design, from their manifest and code. The cortex has no vendor guidance on how to structure a panel plugin, and no second example to compare.

## How it is put together
- **Actions are entries.** Widgets name entries (`on_select`, `on_change`, a button's `entry`). Those entries have empty `input_schema`s and no ribbon slots, and the `on_event` export does nothing ([[claims/community-patterns#panel-actions-as-entries]]). Entries that only read are declared `read`; the rest are `edit`. One gain is testing: a panel event can be tested on the host like any entry, by passing the event as `params` ([[claims/check-test-debug#panel-events-tested-as-entries]]).
- **Data comes from storage.** The panel's table is filled from the per-part settings in design storage, filtered to the bodies still in the design. The panel's data is cleared, then set path by path (`/parts/<i>/<key>`) ([[claims/community-patterns#panel-data-refreshed-from-storage]]). Those are the settings kept for editing parts ([[pages/pattern-edit-part-from-stored-settings]]). The refresh runs as an explicit entry, because a design listener's fuel was too little for it on 0.53 ([[claims/plugin-contract#listener-fuel-too-small-for-panel-refresh]]).
- **Settings travel with the design.** The defaults for the panel's one-click parts are kept in the design's plugin storage under `settings`, beside the per-part `items`, so they go with the design rather than with the user ([[claims/community-patterns#plugin-settings-in-design-storage]]). The cortex records no reason for choosing design storage over the per-user `user-storage` the WIT offers ([[claims/plugin-contract#user-storage-budget]]).
- **The workspace reuses the form entries.** Its ribbon tab is made of the plugin's existing form entries plus the panel entry. Its panel is docked at the bottom, the host's Browser panel is kept, and other workspaces are left alone ([[claims/community-patterns#workspace-reuses-form-entries]]). The panel and workspace declarations are generated in Rust, and a unit test checks them against the manifest ([[claims/check-test-debug#manifest-ui-generated-and-checked-by-test]]).

## What the host allowed at the time
Some of this design follows from what the host offered at 0.53, by the author's account. Toolbar buttons are told the picked row only from 0.53 ([[claims/plugin-contract#panel-buttons-get-picked-row-from-0-53]]). A panel button could not open one of the plugin's forms, so editing still goes through the ribbon ([[claims/plugin-contract#panel-cannot-open-plugin-forms]]). That claim notes that the WIT describes a `forms@0.1` capability Gridfinity does not declare. An error from a panel entry undoes its changes, so failures are reported in a text field instead ([[claims/plugin-contract#panel-error-undoes-the-run]]). A skill should check each of these against the host version it targets.

## Related
- [[pages/pattern-edit-part-from-stored-settings]]: the stored items the panel lists.
- [[pages/pattern-staying-inside-budgets]]: the listener fuel limit.
- [[pages/panels-and-workspaces]] — the vendor's account of panels at v0.66.0, which lifts some of the 0.53 limits this design works around (`forms.open`). Heavy overlap on those limits.
- [[pages/plugin-data-and-storage]] — design storage, the panel's source of data.
- [[pages/entry-placement-and-agent-use]] — entries that open no form, and are agent tools too.
