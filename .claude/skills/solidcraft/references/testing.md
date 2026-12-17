# Testing a SolidCraft plugin

What to test, and how much, comes from the [testing skill](../../testing/SKILL.md): a few meaningful tests at the boundaries, not a pile of trivial unit tests. This file says what that means for a SolidCraft plugin. Its boundary with the host is where it breaks.

## Rule: a plugin is not done until it works in the SolidCraft UI

Passing `plugin check`, `plugin test` and an MCP run is not enough. On 2026-12-17 Voronoi Cutouts passed all three:

- the CLI check had no problems;
- `plugin test` passed 5 of 5;
- the MCP `call_command voronoi-cutouts.panel` built a valid panel.

Yet its ribbon button did nothing in the app, for the agent through computer use and for the owner by hand. Neither the CLI nor MCP goes through the ribbon, the dialog or the host's placement of the plugin, so neither can catch a failure there. Every plugin is therefore tested by hand in the real app, through the UI, before it is called working.

## The three levels, cheapest first

1. **`solidcraft-cli plugin check <package>`.** The manifest, limits, permissions and component world. Run it after every build. It is fast and catches rules the docs don't spell out (see using-solidcraft.md, "The CLI's checks that surprised us").
2. **`solidcraft-cli plugin test <package> --require-cases`.** The entry's logic against the real engine, headless: cases in `tests/`, each a boundary the plugin's purpose depends on (defaults, a refused input, an edge of the geometry). Format: `cortex/pages/test-case-format.md`. Keep the cases few and meaningful, as the testing skill says.
3. **In the app: the UI test.** This one is required. Run it in the sandbox's own copy of the app (`tools/cloud-app/`, see its README), or on the owner's PC when the sandbox can't. Steps:
   1. Install the `.zip` through Preferences › Plugins › Install plugin…. Read the review: "It asks for", and each entry's placement. A line like "unrecognized tabs appear under Plugins" means the slot names a tab the app doesn't know, so fix it.
   2. Find each entry where a user would look for it: the ribbon tab and group it claims, any panel or workspace it adds.
   3. Click it as a user would. Its dialog must open, with fields in order and units. Check that the live preview appears if the plugin has a dialog hook, and that the submit label is right.
   4. Run it with the defaults, then with one changed value, and once with a value it should refuse.
   5. Look at the result with a window screenshot. Check the timeline features and their names, that it is one undo step, and that the plugin's panel or result text shows.
   6. Record what happened, with screenshots, as an experiment source in the cortex (`sources/extract/exp-*.md`).

   In the sandbox, drive the UI with `tools/cloud-app/ui.sh` (click, key, type, pickfile, shot). On the PC, use computer use (keyboard fallbacks: Enter and Esc). In both, use MCP only to read the state: `inspect_design`, `screenshot` with `source: "window"`, `plugin.last_failure`. If the agent's clicks fail on a control, ask the owner to try it by hand before writing it off as a computer-use quirk. The Voronoi ribbon button failed for both.

## Where MCP runs help

`call_command <plugin-id>.<entry>` (see using-solidcraft.md) is the quickest way to run an entry in the real app with exact params and to read its `usage` (fuel, host calls, memory). Use it to measure and to reproduce a failure. It does not replace step 3.
