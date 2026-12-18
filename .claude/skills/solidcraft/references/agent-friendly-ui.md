# Plugin interfaces for people and agents

Every command entry of an installed plugin is also an MCP tool, `<plugin>.<entry>`, for any agent connected to SolidCraft, the in-app assistant included. The host draws the dialog from `input_schema` and hands the agent the same schema as the tool's arguments. So the words and structure you write for the dialog are also the agent's only documentation. Use this list when you design a plugin's entries and before you ship one.

The basis is a survey of all 78 Workshop plugins and our runs of them as an agent over `solidcraft-cli 0.67 mcp --headless` on 2026-12-17. The record is `sources/extract/exp-plugin-ui-agent-survey-2026-12-17.md`, and the findings are on the cortex page `cortex/pages/entry-placement-and-agent-use.md`. The deck is at https://claude.ai/artifact/PQEYFo1RqXFinY3BeLNGxo. Each rule below names the plugin it comes from.

## What the agent gets

- **Title:** "Plugin Name: entry". The entry id is the tool's name, so name entries with plain verbs (`sizes`, `insert`, `configure`), not `panel` or `go`.
- **Description:** a host preamble, then the plugin's manifest `description` inside `<plugin-text>`. It is the same for every entry. The only text about one entry is the root `description` of its `input_schema`, and only 8 of 61 command plugins wrote one.
- **Schema:** the whole `input_schema`, x-solidcraft-* keys included. Arguments are checked strictly: an unknown key, a wrong type or a missing required argument is refused before the plugin runs, with a message that names the fault.
- **No dialogs:** an entry that opens a form (`forms.open`) returns `interactive_required` to an agent.

## Ten rules

1. **Describe every entry.** Put a root `description` on each `input_schema`: what the entry does, what it returns, and which tool comes next (SolidParts: "Pass an item id to solidparts.sizes").
2. **Name entries as plain verbs**, and keep test and debug entries out of the package (Ball Chain Lab exposes seven `regression-*` tools).
3. **Make every pick an argument.** Anything a person chooses in a panel row or in the app's selection must also be a field: a selection field takes `{"type":"face","body":"Body1","index":3,"point":[x,y,z]}` from an agent. Ten Workshop tools refused agents with "select … in the table first" or "click a finding in the panel first".
4. **Edit by parameters.** A form reopen is fine for people, but also give the edit entry a pick for the target and the fields to change (Gridfinity `edit {bin, cells_x}`; SolidParts `configure {component, changes}`). OmiGears and First Gear Maker edits fail for agents.
5. **Reply with data:** a one-line headline, the ids the next call needs, and what changed (Go/No-Go `headline`, `status`; Machinability `gone`, `kept`, `new`; MCP Plus "+ Block: vol … bbox … faces 9").
6. **Return next steps as calls.** Machinability's findings carry `fix_calls: [{entry, params}]` that the agent can copy.
7. **Refuse with a name and a fix:** "OmiPrint: pick a face where the hole goes"; "TopOpt: not ready yet: choose the design body; add at least one support; add at least one load". Don't rely on a backticked field name. "`{field}` is required" reached the agent as "Airfoil Sketch: is required" (20 tools hit this).
8. **Split heavy human entries.** Keep picture catalogues for people, and add small `host_ui: false` entries for agents (SolidParts: one picture-grid `pick`, 12 agent tools). `solidparts.pick` alone is 127 KB in the tool list.
9. **Make reruns safe.** Give every feature a name that is unique per run, such as `Lettering 2 sketch`; a fixed name collides (SKADIS Board refused a second run: "another feature is called `SKADIS profile`"). Create the subfolders you need inside a granted folder (TopOpt failed every entry until `results/topopt/solver` existed). Keep log lines under 1 KB (FDM Toolkit's `print-notes` failed on a 1,079-byte log message).
10. **Test as an agent, not just as a person.** Call each entry with `{}` and with realistic arguments over `solidcraft-cli mcp --headless`, and read the replies as an agent would. A minimal stdio client is in `sources/raw/exp-plugin-ui-agent-survey-2026-12-17/tools/mcpc.py`.

## Test as an agent

```bash
solidcraft-cli --plugins-dir /tmp/plugins --keep-plugin-approvals mcp --headless --structured --allow-path "$PWD"
```

Drive it over stdio JSON-RPC: `initialize`, `tools/list`, then `tools/call` with `{"name": "<plugin>.<entry>", "arguments": {...}}`. Install first with `call_command` `plugin.install {path: <zip>, dry_run: true}`, then again with the `approval`, `archive` and `approve` it asks for. The zip needs `plugin.json` at its root and at most 256 entries.
