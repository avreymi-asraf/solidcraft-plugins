# Using SolidCraft: what we learned by doing

Observed 2026-12-17: SolidCraft v0.66.0 on the owner's Windows PC, driven through its MCP server and computer use, and solidcraft-cli 0.67.0 built in the sandbox. The record is `sources/extract/exp-obtain-cli-and-app-2026-12-17.md`. GUI behaviour may change between versions, so re-check a trap before working around it.

## Running a plugin through MCP

- **Every installed entry is a command:** `call_command` with id `<plugin-id>.<entry>` and params `{approval: <hash>, params: {...the entry's inputs}}`. Inputs sent flat, beside `approval`, fail with "<Plugin>: is required" (measured with Lettering on 0.66, 2026-12-17). An input left out of `params` takes its schema default.
- **Get the approval hash** from `call_command plugin.tools {name: "<plugin-id>.<entry>"}`. Without a `name`, it lists every installed entry with its input schema, but no hash.
- **Add `delta: true`** to see the bodies added or changed, their volume, faces and bbox, and whether the result is valid.
- **The reply carries the entry's own result plus `usage`:** fuel consumed and the limit, host calls and the limit, peak memory and running time. This is the best place to see how close a plugin is to its budgets.
  Example, Voronoi Cutouts `panel` with defaults: 6.75M of 2G fuel, 48 of 256 host calls, 1.3 MB peak memory.
- **Other plugin commands:** `plugin.grants` (what was approved), `plugin.remove`, `plugin.revoke`, `plugin.last_failure`, `plugin.precompile`, `plugin.check`, `plugin.inspect` and `plugin.install` (the last three need a path the server may read).
- **`plugin.run`** takes a package `path`, so it is refused like the others unless the server has `--allow-path`.
- **Screenshots:** `screenshot` with `source: "window"` captures the app as the owner sees it, and `source: "model"` renders only the model. The image comes back in the reply. A `path` outside the server's folders is refused.

## The MCP server's folders

- **By default it reads and writes only** SolidCraft's recovery folder, its own scratch folder in `%TEMP%\solidcraft-mcp-*`, the open design's folder and folders it opened or saved designs in.
- **Error text for any other path:** "outside the folders this agent may use (...); allow another folder with `--allow-path DIR`".
- **The fix is for the owner to make:** in the Claude desktop app's MCP config, add `"--allow-path", "C:\\Users\\avrahamas\\code\\solidcraft-plugins"` to the `solidcraft` server's args, then restart. The folder must already exist.

## Installing through the GUI

- **Where:** Preferences (gear icon at the top right, or `Ctrl+,`) › Extend › Plugins › Install plugin…. A native Open dialog filtered to `.zip` appears. Type the full path into File name and press Enter.
- **The zip:** `plugin.json` and the component must sit at the zip's root, not inside a folder.
- **The review dialog shows** the plugin's name, version, description, "It asks for" (for example "Use of 6 SolidCraft commands") and each entry's placement.
- **Its Install button ignored mouse clicks. Press Enter to confirm.**
- **After installing:** the plugin is listed as installed with an on/off switch and Remove. It shows "Approved for nothing yet" even though it runs.
- **After the native file dialog, the Preferences window stopped taking mouse clicks.** OK, Cancel and the side list all did nothing, while clicks elsewhere in the app still worked. Esc closed it, and the install was kept.

## Where a plugin shows up

- **Ribbon placement:** an entry's ribbon slot names a tab. If v0.66.0 doesn't recognise the name, the review says "Ribbon: Plugins (unrecognized tabs appear under Plugins)". The entries then land in a "Plugins" group at the end of the Model tab, under the ribbon group's label shortened to fit ("Voro…") with a dropdown chevron.
- **Clicking that ribbon button opened nothing:** no menu and no dialog. It showed a pressed state and that was all. It failed the same way for the owner by hand, so it is a real UI failure, not a computer-use quirk. The MCP run of the same entry worked. That's why every plugin gets a UI test (references/testing.md).
- **Command search** ("S", or Search commands at the top right) does not list plugin entries.
- **In the timeline,** a plugin's run appears as ordinary features (sketches, extrudes, cuts) with the names the plugin gave them. It is one undo step.

## Computer use on the PC

- **Request access to `SolidCraft` only.** Chrome and system windows are masked.
- **The screenshot frame** is 1389x868 in logical pixels, while the app window is 1920x1128 physical pixels, about 0.72 scale. Click in the screenshot's frame.
- **A locked PC** gives black screenshots, and clicks fail with "Lockapp is ... in front". Nothing works until the owner unlocks it.
- **Keyboard input** reached the app every time, including when mouse clicks didn't. Enter and Esc are good fallbacks in dialogs.

## The CLI's checks that surprised us

- **A command entry may not have a `label`.** Only importer and exporter entries take `label` and `extensions`. The error names the wrong field: `runtime.entries.<entry>.extensions: only an import or export slot claims file extensions and has a label`. To give a command a button name, put the label on its ribbon slot.
- **`plugin check` warns when the package folder's name differs from the plugin id.** That's fine for a zip, which installs into a folder named after the id.
- **`plugin test --require-cases`** fails unless the package has a `tests/` folder with cases. The zip leaves `tests/` out, so test the folder, not the zip.
