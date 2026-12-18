# Testing a SolidCraft plugin

The owner's testing policy for plugins (2026-12-17), applied to SolidCraft. The general rules come from the [testing skill](../../testing/SKILL.md): few tests, each meaningful, aimed at boundaries. The worked example is Voronoi Cutouts: `plugins/voronoi-cutouts/e2e/`, with its results in `sources/extract/exp-voronoi-e2e-2026-12-17.md`.

## The policy

1. **End-to-end tests are the important ones.** Run the plugin the way it will really be used, in the real host, and look at what it made.
2. **Three kinds of user, each tested.** Every plugin must suit all three, and each reaches SolidCraft with different tools:
   - **an agent with the CLI** (`solidcraft-cli`: `run`, `exec`, `plugin.run`);
   - **an agent with MCP** (`solidcraft-cli mcp`, headless or bridged to the app: `call_command`, `measure`, `screenshot`);
   - **a person in the UI** (the ribbon button, the dialog, its preview, picking a face).
3. **Order:** CLI first (fastest), then MCP, then the UI through computer use. The UI test is never skipped: check, `plugin test` and MCP runs all passed while Voronoi's ribbon button did nothing.
4. **Several option combinations,** not just the defaults: each field moved, and the combinations a user would actually choose.
5. **The irrational user.** Users, human or agent, will not behave as planned. A separate agent, one that did not design the plugin, invents edge cases (see below). Each case gets a class:
   - `must-work`: a reasonable user could expect a result, so failing is a bug;
   - `must-refuse-clearly`: the input makes no sense, so the plugin must refuse with a clear message and leave the design unchanged. A crash, a hang, a half-built or broken design, or a silent "success" is a bug;
   - `out-of-scope`: the software isn't meant to handle it. Failing is acceptable, as long as nothing hangs, crashes or is left broken.
6. **Then profiling:** fuel, host calls, memory and time per case, against the manifest's limits and the dialog hook's budget.
7. **Unit tests only for complicated calculations and functions,** such as Voronoi's geometry (`cargo test --lib`). Most plugins need none. Don't write unit tests for glue, manifests or command plumbing, because the e2e runs cover those.

## Tools

- **`solidcraft-cli plugin check <package>`** after every build: the manifest, limits and component world.
- **`solidcraft-cli plugin test <package> --require-cases`** for the plugin's own `tests/*.json` cases, which the CLI checks exactly (reply, volume). Keep a few: one per entry and one per bug fixed.
- **`tools/e2e/e2e.py`** is the e2e harness. It runs one cases file through either agent path and grades each case by its class:
  ```sh
  # agent with the CLI: installs the zip into $HOME, then `solidcraft-cli run` per case
  HOME=/tmp/clihome SCCLI=solidcraft-cli tools/e2e/e2e.py cli dist/<id> e2e/cases.json --out cli.json
  # agent with MCP, bridged to the cloud app (tools/cloud-app/start.sh), plugin installed there
  SCCLI=solidcraft-cli tools/e2e/e2e.py mcp dist/<id> e2e/cases.json --plugin-path <installed folder> \
      -- --connect 127.0.0.1:7878 --token "$TOKEN" --allow-path "$PWD" --allow-path <plugins folder>
  ```
  A case is `{id, entry, params, class, design?, setup?, pre?, repeat?, bodies_added?}`; see the script's header. Set `bodies_added` on must-work cases (a panel adds 1, a cut 0), so that a part which falls apart into pieces fails. Each run's `usage` is kept, which gives the profiling for free.
- **The UI:** `tools/cloud-app/` (the desktop app on a virtual screen in the sandbox, driven by `ui.sh`). Use the owner's PC with computer use only when the sandbox can't.

## The irrational-user agent

Start a separate agent with no stake in the design. Give it the plugin's `plugin.json`, README, source and existing tests, and ask for 20 to 30 cases in the cases format, each with a class and one sentence on what could go wrong in the code. It may read and run the pure code natively, but must not edit the repository. Ask it to cover at least:

- **numbers:** boundaries, 0, the schema's minimum and maximum, huge and tiny values, floats where integers are meant;
- **types:** strings and expressions where numbers are meant, missing fields, fields from another command;
- **repetition:** the same run repeated in one design, and undo and redo;
- **design state:** a design that already holds bodies of the same names;
- **picks:** wrong ones, such as a curved face, a small face, a point off the face or outside it, a face index with no point, or a body that is gone;
- **shapes:** extreme aspect ratios.

Its cases go into `e2e/cases.json` beside the planned ones. Keep its class unless it is clearly wrong. If you change one, say why in the case's `note`.

## The UI test, step by step

Run it in the cloud app, or on the PC with computer use:

1. **Install:** install the `.zip` through Preferences › Plugins › Install plugin…. Read the review: "It asks for", and each entry's placement. "Unrecognized tabs appear under Plugins" means the slot names a tab the app doesn't know.
2. **Find each entry** where a person would look: its ribbon tab and group, its panel.
3. **Open its dialog:** check the fields, their order and units, the hint and preview, the submit label, and Restore defaults.
4. **Run it the way a person would:** the defaults, a few changed values, then the irrational ones in the dialog. Watch the preview and hint before submitting. A hint like "0 holes" with the submit button still enabled is a bug.
5. **Pick faces as a person would,** including near an edge.
6. **Check the result:** a screenshot, the timeline and feature names, one undo step.
7. **Keep the screenshots** (`/mnt/project-files/screenshots/<plugin>-e2e/`) and record the run as an experiment source in the cortex.

## After the run: what it left

The dialog closing is not the end of the test. With the result in the design, go through "Check before shipping" in [docs/plugin-interface-principles.md](../../../../docs/plugin-interface-principles.md): tell what was made from the Browser and History alone, move it with a standard tool, change it in Parameters, then run the plugin's Edit and check that those changes survived and every name is still true. Lettering 0.1.1 passed 115 of 115 e2e cases and still put the words back after they were moved in the sketch, because no case made a change with a standard tool before the Edit.

## Recording

Write one experiment source per test round, `sources/extract/exp-<plugin>-e2e-<date>.md`. It holds the tool versions, the cases file, both agents' result tables, the UI steps with screenshots, the profiling table and the bugs found. Tell the plugin's owner thread which cases fail.

## Traps we hit

- **The CLI has no `<plugin>.<entry>` command.** An agent with the CLI runs `plugin.run {path, entry, approval, params}` on the installed folder. MCP on the PC (0.66) took `<plugin>.<entry>`, but 0.67 bridged through `--connect` doesn't, so use `plugin.run` there too, with the plugins folder allowed.
- **The approval hash differs by path:** the CLI gets it from `plugin.install {dry_run: true}`, MCP from `plugin.tools {name}`.
- **Isolate each case:** open its design in a new tab and close the tab afterwards (`document.close {discard: true}`). The app keeps at most 32 tabs. A run that leaked into another tab gave different results.
- **A failing step in `solidcraft-cli run` stops the script and writes nothing,** so the design after a refusal is the design before it.
- **The dialog hook's budget is 10M fuel, and SolidCraft runs the hook before an entry's run** (the CLI's `plugin.run` too). So a slow hook refuses runs that the entry itself could finish.
- **The GTK file dialog in the cloud app autocompletes a path typed slowly,** appending "/" to the file's path. `ui.sh pickfile` types the whole path at once. Non-Latin text (Hebrew, Arabic) can't be typed with xdotool; `ui.sh paste` pastes it.
- **An edit entry's cases must check what changed, not only that it ran.** Echo the settings used in the reply and compare them with the case's `reply` check. Lettering's `{lettering, direction: 90}` ran cleanly and changed nothing until a case checked it (see the next trap).
- **SolidCraft drops a hidden field from the run, also when a program supplies it, and a condition on a field the program left out matches neither `eq` nor `in`.** In an edit entry, where every field is optional, a field shown "when line is arc" vanishes when a program sends it without `line`. Add a clause that keeps it visible when its controller is missing: `{"any": [{"not": {"field": "line", "in": [every choice]}}, {"field": "line", "eq": "arc"}]}`.
- **The UI test finds what agents don't.** Lettering passed 78 of 78 cases with the CLI and with MCP, and the UI still found three problems: descriptions written for agents (JSON, backticks) showing in the dialog, angles without a unit (`"unit": "deg"` works), and a SolidCraft error from a check that only the dialog's picks reached.
