---
type: source
kind: experiment
origin: "Claude, thread 'Research agent-friendly plugin UI patterns'"
published: 2026-12-18
captured: 2026-12-18
location: "solidcraft-cli 0.67.0 mcp --headless; plugins as installed 2026-12-17 (Workshop versions) plus our voronoi-cutouts 0.1.3 and lettering 0.1.1"
version: SolidCraft 0.67.0
read: full
route: written here
raw: sources/raw/exp-what-plugins-leave-2026-12-18/
---
# Experiment: what plugins leave in the design, and whether it can be changed with standard tools

## Notes
**What it is and what it can establish:** The owner said (2026-12-18) that a plugin's result must
be clear, well named and manageable with SolidCraft's standard tools, and that with Lettering it
was not clear what had been created and moving it was hard. This experiment lists what seven
plugins leave after one default run (bodies, features, History folders, parameters and their
names) and tries to move two results with standard commands, then runs the plugin's own edit to
see whether the move survives. It shows what each plugin does today; it cannot say why an author
chose it.

**Where it got its information:** First-hand. `leaves.py` runs one entry per plugin in a fresh
headless session and reads `document.inspect` and `parameters.list`. `moves.py` does the two move
tests and reads volumes and centres of mass from `inspect_design`. Their outputs are
`leaves.json` and `moves.json` in the raw folder. Both use the MCP client at
`sources/raw/exp-plugin-ui-agent-survey-2026-12-17/tools/mcpc.py`.

**Limits:** Headless, so nothing here is what the Browser or History look like on screen; names
are as the commands report them. One default run per plugin. Lettering's letters were moved by
commands, not by dragging in the app. The centre of mass moves only slightly when letters move
(29 mm³ of letters on a 60,000 mm³ block), so the letters' move is read from a shift of
0.012 mm in x and 0.006 mm in y, which matches a move of (-25, +12) mm.

## Results

### What one default run leaves

| Entry | Bodies | Features (new) | History folder | User parameters |
|---|---|---|---|---|
| `voronoi-cutouts.panel` | `Body1` | `Sketch1`, `Extrude1`, `Sketch2`, `Extrude2` | none | none |
| `lettering.add` on a box | none new (the box stays `Body1`) | `Lettering 1 sketch`, `Lettering 1 relief` | `Lettering 1` | `Lettering1_size` "Capital height of Lettering 1", `Lettering1_depth`, `Lettering1_text` |
| `first-gear-maker.spur` | `Spur Gear m2 z20` | `Spur Gear m2 z20 Profile`, `Spur Gear m2 z20` | `Spur Gear m2 z20` | none |
| `solidcraft-sprockets.make-sprocket` | `Sprocket` | `Sprocket`, `Tooth profile`, `Tooth`, `CircularPattern1` | none | none |
| `opengrid.board` | `openGrid 4x4` | 38: 14 sketches named `openGrid 4x4 …`, the rest `Extrude1`, `Loft1`, `RectangularPattern1`, `Combine1`… | `openGrid 4x4` (38 features) | none |
| `for-scale.add` | `Banana for scale (tips)`, `Banana for scale (peel)` | `Banana for scale` (a mesh feature) | none | none |
| `curve-generator.hammered` | `Textured panel`, `Curve Generator skin` | 53, named `CG1 panel`, `CG1 slice 01`… | `Hammered 1` (53 features) | none |

Also seen: `lettering.add` over MCP refuses a call without `edge` ("missing required argument
`edge`") although `edge` matters only when the line follows an edge; `"edge": []` passes.

### Moving a gear, then editing it (First Gear Maker)
`solid.move {bodies: ["Spur Gear m2 z20"], translate: [40, 10, 0]}` added a feature `Move1` and
the body's centre went from (0, 0, 5) to (40, 10, 5). The plugin's edit (`spur {gear: 2, teeth:
14}`) rebuilt the gear in place: centre still (40, 10, 5), body and both features renamed to
`Spur Gear m2 z14…`, `Move1` kept after them. The History folder kept its old name,
`Spur Gear m2 z20`.

### Moving Lettering's words, then editing them (Lettering 0.1.1)
The sketch `Lettering 1 sketch` holds 56 curves, no constraints and 4 degrees of freedom. The
words are a text linked to a construction line `l1` from (-310, 30) to (410, 30) (`style.path:
"l1"`, align center).

1. `sketch.edit_text {link, at: [20, 15]}` ran without error and moved nothing: volume and centre
   of mass unchanged. The text follows its path.
2. `sketch.move {entities: ["l1"], translate: [-25, 12]}` moved the words: the body's centre of
   mass went from (50.0, 30.0) to (49.988, 30.006), and no feature failed.
3. `lettering.edit {lettering: "Lettering 1", size: 8}` then rebuilt the words at the stored
   place: its reply's `settings.place` is the original point (50, 30, 10), `warnings` is empty, and
   the centre of mass is back at (50.001, 30.0). The move made with the sketch tool was undone
   without a word.

### Commands a plugin can use to leave a tidy result (0.67, from `find_commands`)
`body.rename`, `timeline.rename`, `timeline.group`, `timeline.rename_group`,
`timeline.move_to_group`, `browser.group`, `component.create`, `component.move_features`,
`parameters.add` (with `comment`), `parameters.rename`. `solid.move` moves bodies and takes
length expressions, so a move can follow parameters.
