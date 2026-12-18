---
type: source
kind: experiment
origin: "Claude, thread 'Research agent-friendly plugin UI patterns'; the plugin changes were made by two Opus subagents, one per plugin, and checked here"
published: 2026-12-18
captured: 2026-12-18
location: "solidcraft-cli 0.67.0 (CLI and mcp --headless) and the 0.67.0 desktop app on the cloud sandbox's virtual screen; plugins/voronoi-cutouts 0.2.0 and plugins/lettering 0.2.0"
version: SolidCraft 0.67.0
read: full
route: written here
raw: sources/raw/exp-plugins-meet-part-c-2026-12-18/
---
# Experiment: bringing Voronoi Cutouts and Lettering in line with "what the plugin leaves behind"

## Notes
**What it is and what it can establish:** The owner decided (2026-12-18) that a plugin's result
must be clear, well named and manageable with SolidCraft's standard tools
(`docs/plugin-interface-principles.md`, part C). The earlier record
(`exp-what-plugins-leave-2026-12-18`) measured that neither of our plugins met it. Here both were
changed to 0.2.0 and the result was measured again: what a run leaves, whether a change made
with a standard tool survives the plugin's Edit, and what the dialogs look like. It shows that
the ways used here work on 0.67. It cannot say they are the only ways, or that they work on 0.66.

**Where it got its information:** First-hand. Each plugin was changed by a subagent that built
it and ran its tests; the two branches were then merged and everything here was run again on the
merged, final builds: `plugin check`, `plugin test`, the e2e cases by CLI and by headless MCP
(`tools/e2e/e2e.py`), Lettering's `e2e/standard-tools.py`, and both plugins by hand in the
desktop app (screens in the raw folder).

**Limits:** SolidCraft 0.67 only, in the cloud sandbox; not the owner's Windows PC (0.66). The app
check was one pass per entry, not a search for odd cases. In the app the standard-tool changes
were made through the Parameters table and through `solid.move` and `parameters.change` sent over
MCP, not by dragging with the mouse.

## Results

### What a run leaves now

| Entry | Body | Features | History folder | Parameters |
|---|---|---|---|---|
| Voronoi Cutouts `panel` | `Voronoi Panel 1` | `Voronoi Panel 1 outline`, `… plate`, `… hole pattern`, `… holes` | `Voronoi Panel 1` | `VoronoiPanel1_thickness` |
| Voronoi Cutouts `cut` | the person's body, name unchanged | `Voronoi Cutout 1 hole pattern`, `Voronoi Cutout 1 holes` | `Voronoi Cutout 1` | `VoronoiCutout1_x`, `_y`; `_depth` when the holes are a pocket |
| Lettering `add` | the person's body, name unchanged | `Lettering 1 sketch`, `Lettering 1 relief` | `Lettering 1` | `Lettering1_size`, `_depth`, `_text`, `_x`, `_y`, `_direction` |

Every parameter has a comment that says what it is and which object it belongs to, for example
"Lettering 1, x: X of the middle of the words, in mm from the design's origin". A second run in
the same design gets the next number; a number is skipped when any name it would give is taken.

### Changed with a standard tool, then edited by the plugin (in the app)

1. **Voronoi panel.** Made from the dialog. Moved with `solid.move` by (40, 25, 0): `Move1` was
   added after the folder, bounding box x −20 to 100, y −15 to 65. Then Edit Voronoi Panel from
   the ribbon: the dialog opened with the panel chosen and every field filled in; Cells changed
   from 40 to 20; the preview and the result stayed at the moved place (same bounding box),
   volume went from 14,286 to 12,263 mm³, and the body, the four features, the folder and
   `Move1` kept their names and order.
2. **Lettering.** "Hello" added on a 100 × 60 × 10 block by clicking the top face. In the
   Parameters table `Lettering1_x` was changed to 70 mm and the words moved there at once. Then
   Edit Lettering: under Move to the dialog said "Left empty, the words stay where they are:
   Lettering1_x 70 mm and Lettering1_y … in the Parameters table"; Size changed from 6 to 9; the
   preview and the result kept the words at x 70. On 0.1.1 this Edit put them back at the click.
3. **Voronoi cutout.** Cut into the block's top face from the dialog. `VoronoiCutout1_x` changed
   from 52.26 to 40 mm with `parameters.change`: the body's volume stayed 46,790 mm³ and its
   centre of mass moved from x 49.57 to 53.04, as it should when holes move toward −x.

### How each plugin does it

- **Lettering.** The sketch's points and the text's position, angle and height are written as
  expressions of the parameters ("Lettering1_x + 12 mm"), so the sketch is fully defined (0
  degrees of freedom) and follows the Parameters table. Straight words have no guide line.
  Edit reads the place from the parameters when they still drive the sketch, otherwise from the
  sketch itself, sets the parameters to match and says so in `warnings`. A lettering made by
  0.1 gets its parameters on its first Edit, at where the words are.
- **Voronoi Cutouts.** Edit deletes no feature. It moves the outline's corners
  (`sketch.move_points`) and replaces the hole sketch's contents from a scratch sketch
  (`sketch.replace`), so faces keep their identity and features built later stay. It then looks
  at every feature in the timeline and refuses, changing nothing, if one would newly fail. A
  cutout's sketch plane origin is written as expressions of its two position parameters.
- **Both** keep their settings in plugin storage, find their parameters by name or by comment
  (a rename survives), and list body, features, folder and parameters in the reply.

### What the app showed that the agents' runs did not

- The entry descriptions written for the new behaviour were eight to ten lines in the dialog.
  They were cut to two sentences each.
- Voronoi Cutout's form no longer required Face, so the dialog opened with a red preview error
  that included words meant for programs. Face is required again: the dialog now opens with
  "Fill in Face to run."
- A click gives a place such as 42.053887 mm, which is what the Parameters table then shows.
  Places are now kept to hundredths of a millimetre (42.05).

### Test results on the final builds

| | Voronoi Cutouts 0.2.0 | Lettering 0.2.0 |
|---|---|---|
| `plugin check` | no problems | no problems |
| `plugin test --require-cases` | 10 of 10 | 12 of 12 |
| e2e by CLI | 99 of 99 | 138 of 138 |
| e2e by headless MCP (`plugin.run`) | 99 of 99 | 138 of 138 |
| `e2e/standard-tools.py` | (none) | 18 of 18 |
| In the app | panel, edit after Move, cutout, Edit Cutout dialog | add, Parameters table, edit after a move |

### Host facts found on the way (0.67)

- Sketch points, a sketch plane's origin, and `sketch.text`'s `at`, `angle` and `height` accept
  parameter expressions; a point given that way counts as fully defined and a drag does not move
  it.
- `sketch.move` or `sketch.edit_text {at}` on a text drops its expressions.
- Text on a path runs on straight past the path's end, and its reading direction flips across
  the vertical.
- `sketch.replace {sketch, from}` swaps a sketch's contents and keeps its plane and the features
  built on it. `sketch.move_points {moves: [{near, to}]}` works inside `sketch.edit` /
  `sketch.finish`. `timeline.edit {feature, set: {extent: …}}` changes an extrude's extent.
- `solid.extrude` takes `name` and `body_name`; `sketch.create` takes `name`;
  `timeline.group {name, features}` returns `{group}`.
- `browser.group` holds sketches, bodies and construction, not features, so it cannot gather a
  lettering's sketch and relief in the Browser.
- A plugin error rolls back everything the run did, including what it wrote to storage.
- An entry name may hold lowercase letters, digits and dashes only (`edit-cutout`).
- Headless MCP holds one design and refuses `new_tab`. Called as `call_command <plugin>.<entry>`
  it wants the entry's fields nested in `params` and silently drops flat ones; called as the
  entry's own tool it checks argument types before the plugin runs (`cells: 40.0` is refused
  for an integer field). `tools/e2e/e2e.py mcp` now handles `--headless` and should be given
  `--plugin-path` there.
- A run made 20 to 26 host calls for a lettering and up to 218 of 256 for a 200-cell panel.

### What is still open

- Lettering has no object of its own, so Move/Copy cannot move the words; the Parameters table
  and Edit can. The Browser lists its sketch and relief apart; only History shows the folder.
- A place parameter can put words off the face; nothing stops it until the next Edit refuses.
- On an arc the direction, and on a circle the side the words read from, change only in Edit.
- A Voronoi cutout cannot move to another face, and its sketch does not follow the face when
  the body is made taller later.
- Neither 0.2.0 has run on the owner's PC yet.
