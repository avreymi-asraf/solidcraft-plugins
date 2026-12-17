---
type: concept
status: developing
updated: 2026-12-17
aliases: [panel, docked panel, ui@0.1, runtime.ui, ui-provider, workspace, screen, panel-plugin]
---
# Panels, workspaces and screens

## In short
A panel is a command plugin that also declares a host-drawn layout and fills it with data; it ships no UI code, never sends pixels, and every button runs one of the plugin's ordinary entries ([[claims/plugin-contract#panel-is-command-plugin-with-ui]], [[claims/plugin-contract#plugin-ships-no-ui-code]], [[claims/plugin-contract#panel-actions-reachable-over-mcp]]). The book, the plugin reference and the WIT at 7830a1cc (v0.66.0) describe it in detail, while the test guide at the same commit lists custom panels as not implemented ([[claims/plugin-contract#not-implemented-at-7830a1cc]]); nothing was run by us. Gridfinity, built for 0.53.0, shows what working with panels was like a few versions earlier; whether the limits its README names still hold at v0.66.0 the claims do not settle (see below).

## How a panel is built
- **Declaration.** `ui@0.1` beside `commands@0.2`, a `runtime.ui` block with each panel's `id`, `title`, dock `zones` and `layout`, and the `panel-plugin` world ([[claims/plugin-contract#panel-is-command-plugin-with-ui]]). `ui-provider.describe` must return the same panels as the manifest, and every run checks they agree ([[claims/plugin-contract#panel-describe-must-match-manifest]]). Gridfinity generates both from one Rust source and has a unit test that fails when they drift ([[claims/check-test-debug#manifest-ui-generated-and-checked-by-test]]).
- **Layout.** A flat list of widget nodes whose children are indexes, because WIT has no recursive types; colours are roles, never RGB; every entry a widget names must be one of `runtime.entries` ([[claims/plugin-contract#ui-layout-flat-host-drawn]], [[claims/plugin-contract#panel-layout-flat-node-list]]). At most eight panels per plugin and 512 widgets per layout ([[claims/plugin-contract#panel-limits]]). Panels from the UI kit's own `controls` (`ui_version` 2) are a preview and can be declared only in the manifest ([[claims/plugin-contract#ui-kit-controls-manifest-only]]).
- **Data.** Set cell by cell with `ui.set-data` on slash paths holding typed scalars, stored in millimetres and degrees and shown in the user's units; a failing entry's updates are discarded ([[claims/plugin-contract#panel-data-by-slash-paths]]). Panel data is not kept: it is cleared when the design closes, so the panel needs a way to rebuild it from the design ([[claims/plugin-contract#panel-data-not-persisted]]); the community way is design storage plus a Refresh entry ([[claims/community-patterns#panel-data-refreshed-from-storage]]).

## Buttons and events
A button runs its entry at once with the press as `params` (`panel`, `event`, `path`, `row`, `value`) and never opens the entry's dialog ([[claims/plugin-contract#panel-button-runs-entry-without-dialog]]). Since the press is ordinary entry input, panel events are tested like any entry ([[claims/check-test-debug#panel-events-tested-as-entries]]), and panel entries are agent tools ([[claims/dialogs-and-inputs#panel-entries-are-agent-tools]]). Reachable is not usable, though: over headless MCP, entries that act on the panel's selected row refused an agent's call by asking for a click in the panel ([[claims/community-patterns#panel-selection-refusals]]), and an entry that opens another entry's form fails with `interactive_required` ([[claims/dialogs-and-inputs#forms-open-fails-over-headless-mcp]]). Both were seen on solidcraft-cli 0.67.0 (2026-12-17). To ask the user for input from a panel, an entry can call `forms::open` (capability `forms@0.1`) to open another entry's form, filled, after the current run finishes ([[claims/plugin-contract#forms-open-another-entry-form]]).

How this changed, by Gridfinity's account:
- **The picked row.** On 0.52 a toolbar button could not know the selected table row; from 0.53 the event carries it ([[claims/plugin-contract#panel-buttons-get-picked-row-from-0-53]]).
- **Opening forms.** On 0.53, Gridfinity's README says a panel button could not open the plugin's own forms (issue #21538) ([[claims/plugin-contract#panel-cannot-open-plugin-forms]]). The book at 0.66.0 describes `forms.open` doing exactly that ([[claims/plugin-contract#forms-open-another-entry-form]]), and the WIT Gridfinity vendored already lists `forms@0.1`. So either the capability arrived after Gridfinity's README was written or the author did not use it; a skill for v0.66.0 should use `forms@0.1`.
- **Errors.** By a code comment of Gridfinity's author on 0.53.0 (their understanding, not checked by us), an entry run from a panel that returns an error has its changes undone, so Gridfinity reports failures in a result field and returns success ([[claims/plugin-contract#panel-error-undoes-the-run]]). Our reading is that this is the vendor's rule that a failed guest call rolls back its edits ([[claims/plugin-contract#plugin-call-is-one-transaction]]) seen from a panel; the refusal rule ([[claims/plugin-contract#refusal-poisons-transaction]]) names refused calls, traps, invalid results and exhausted budgets, not an entry returning an error. the vendor's own answer to showing a failure is a banner and `plugin.last_failure` ([[claims/check-test-debug#last-failure-readable]]).

## Keeping a panel current
A `design.changed` listener can refresh a panel, but it must be a `read` entry, is called only while the panel or workspace is open, and gets 100 ms and 1,000,000 fuel ([[claims/plugin-contract#listeners-only-while-panel-open]]). Gridfinity found that too little to describe its panel and refreshes only after its own actions and from a Refresh button ([[claims/plugin-contract#listener-fuel-too-small-for-panel-refresh]]). `design-state.get-token()` gives an opaque document id and revision to compare for equality, a cheap way to tell whether the design changed ([[claims/plugin-contract#design-state-token-opaque]]).

## Workspaces
A workspace's enter and exit hooks are `read` command entries named in its `workspace-spec`, run with `{"workspace": id}`, a 1 s deadline and no file writes; `ui-provider.on-enter` and `on-exit` are reserved and never called ([[claims/plugin-contract#ui-provider-on-enter-never-called]]). By the plugin reference at 7830a1cc, updating a plugin that has registered workspace panels needs a restart of SolidCraft before its workspace is entered again, while other installs and updates take effect with no restart ([[claims/package-publish#workspace-update-needs-restart]]). Gridfinity's README, for 0.53.0, tells users to restart after an install too ([[claims/plugin-contract#workspace-needs-restart-after-install]]); that is the author's instruction for an older host, not checked by us. Gridfinity reuses its form entries in its workspace ([[claims/community-patterns#workspace-reuses-form-entries]]).

## Screens
A different, smaller world: `screen-plugin` imports only `log` and `source` and returns RGBA frames from `tick`, at most 60 a second, paused while hidden; Escape is kept by the host ([[claims/plugin-contract#screen-world-imports-only-log-source]], [[claims/plugin-contract#screen-tick-rate-and-escape]]). It is the one runtime kind that sends pixels. The cortex has no example of one.

## Where the docs differ
The test guide at the same commit lists custom panels as not implemented ([[claims/plugin-contract#not-implemented-at-7830a1cc]]), against the book, the plugin reference and the WIT, which describe them in detail ([[questions/test-guide-describes-which-build]]).

## Related
- [[pages/plugin-data-and-storage]]: where a panel's data lives between runs.
- [[pages/commands-effects-and-transactions]]: what a button's run may do.
- [[pages/pattern-panel-built-on-entries]] — the one community panel, Gridfinity's, built as this page describes. The two overlap heavily on Gridfinity's 0.53 limits (picked row, opening forms, errors in a field).
- [[pages/test-case-format]] — a panel event is tested as ordinary entry `params`, since a button only runs an entry.
- [[pages/entry-placement-and-agent-use]] — entries run from a panel open no form, and the same entries are agent tools.
