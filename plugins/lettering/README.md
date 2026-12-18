# Lettering

Words on any face of a part, in any language and any direction: along a straight line, an arc, a
circle or an edge; raised, recessed or cut through. Each lettering stays editable: the words, size,
depth and place from the Parameters table, everything else from Edit Lettering.

![Three letterings made in the app: a ring badge, words along an edge, and words recessed on a round post](docs/preview.png)

| Entry | Ribbon button (Model tab, Plugins group) | What it does |
|---|---|---|
| `add` | Lettering | Click a face: the words are centred where you clicked, and the preview shows them as you type. One click on **Add lettering** makes them. |
| `edit` | Edit Lettering | Choose a lettering: every field fills with its settings. Change only what you want; the words stay where they are now (also after a move in the Parameters table), and it is rebuilt in its own place in the history, so later features stay after it. |

![The Add Lettering dialog with words along an edge in the preview](docs/dialog.png)

## The owner's ask, and where each part lives

The ask (2026-12-17): letters on an object in every direction, on every line shape, in any language;
raised, recessed or absent; the line below or above, as an outer or an inner boundary; elegant and
simple; easy to change and maintain; built straight into the dialog, with no calculate-then-apply
step, and visual.

| Asked | Field or behaviour |
|---|---|
| every direction | **Direction**, any angle in degrees (0 reads left to right, 90 upward, 180 upside down). Walls, the bottom and round faces work too. |
| every line shape | **Line**: Straight, Arc (bent up, or down like a smile with a negative **Radius**), Circle, or Along an edge (any edge of the part or a sketch curve). |
| any language | SolidCraft shapes the words (`sketch.text`): Hebrew and Arabic read right to left by themselves, Arabic letters join. The built-in Liberation Sans has Latin, Greek, Cyrillic and Hebrew; other scripts need a font that has them, and the plugin refuses with advice when the font lacks letters. |
| raised, recessed or absent | **Relief**: Raised, Recessed, or Cut through (read "absent" as letters cut out of the part, like a stencil; flat faces only). |
| the line below or above, outer or inner boundary | **Letters**: Above the line (standing on it) or Below the line (hanging from it). On a circle that is outside or inside the ring. **Draw the line** raises, sinks or cuts the line itself, as a border. |
| simple, direct, visual | One dialog. Fields show only when they apply. The live preview is the real result on a scratch copy; there is no second step. A refusal shows in the dialog, in red, with the change that fixes it. |
| easy to change and maintain | Native features in one timeline folder per lettering, parameters for the words, size, depth and place (the sketch follows them), and Edit Lettering for the rest, which keeps what was changed with the standard tools. |

## The fields

| Field | What it does | Shown when |
|---|---|---|
| Text | The words. One lettering takes up to about 80 Latin letters (see below); split longer words into several. | always |
| Face (Move to, in Edit) | The face the words go on, centred on the click. Flat or round (cylinder, cone, sphere). In Edit, empty keeps the words where they are now. | always |
| Size | The height of a capital letter. | always |
| Letter spacing | Extra space between the letters, in mm: above 0 spreads them out, below 0 brings them closer (at most half the Size closer). | always |
| Relief | Raised, Recessed, Cut through. | always |
| Depth | How far the letters stand out or sink in. | Raised or Recessed |
| Line | Straight, Arc, Circle, Along an edge. | always |
| Direction | Which way the words read, in degrees. | Straight or Arc |
| Radius | Arc: how tightly the words bend (below 0 they bend down). Circle: its radius. | Arc or Circle |
| Position | Where round the circle the words sit: 90 top, 270 bottom, 0 right. They always stand upright. | Circle |
| Edge | The edge or sketch curve the words follow, on the side where you clicked the face. In Edit, empty keeps the same edge. | Along an edge |
| Draw the line | Raise, sink or cut the line too. | Straight, Arc, or Circle that isn't cut through |
| Letters | Above or below the line. | Circle, or the line is drawn |
| Gap | Space between the letters and the line. | Circle, Along an edge, or the line is drawn |
| Line width, Line length | The drawn line's width, and its length (0: as long as the words). | the line is drawn (length: Straight or Arc) |
| Font, Style | An installed font; Regular, Bold, Italic, Bold italic. Bold is offered only for a font that has a bold face, which the built-in Liberation Sans hasn't. | always |

In Edit Lettering every field but Lettering is optional: a field left out keeps the lettering's
value, and an empty Move to or Edge keeps the face or edge. That holds for programs too (see
[For agents](#for-agents)).

**Moving the words.** While adding, clear Face (×) and click the new spot: the preview follows.
For a lettering already made there are three ways, and each one stays:

- **In the Parameters table.** `Lettering1_x` and `Lettering1_y` are where the words are, in mm
  along the design's axes (on a top face; on a wall `Lettering1_x` and `Lettering1_z`, and so on:
  each parameter's comment says what it measures). Type 55 for 50 and the words move 5 mm.
  `Lettering1_direction` turns straight words (0 reads left to right, 90 upward). An agent does
  the same with `parameters.change`.
- **With Edit Lettering's Move to:** click the new spot, on the same face or another. The place
  parameters are set to it (and renamed, when the new face has other axes). If a face is selected
  when Edit opens, SolidCraft fills Move to with it; a line under the field then says the words
  will move there, and clearing it keeps them where they are. With Move to empty, the line says
  where they are now ("Lettering1_x 55 mm and Lettering1_y 30 mm in the Parameters table").
- **In the sketch** (Edit Sketch on `Lettering 1 sketch`): every point there is fixed by the place
  parameters, so dragging doesn't move the words, and a stray drag can't fling them off the part.
  SolidCraft's Move does move the whole text; it lets go of the parameters, and the next Edit
  Lettering keeps the words where Move put them, sets the parameters to match, and says so.

Words that follow a round edge (a rim) or a curve other than a straight edge follow that edge, so
they have no place parameters: move them with Move to. Moved past the face's edge in the
Parameters table, the words hang over the edge (SolidCraft keeps them joined to the part), and
Edit Lettering refuses until they are back on the face, naming the parameters that put them there.

Single letters can't be moved: SolidCraft keeps the words as one text, which is what keeps Hebrew
and Arabic in the right order and Arabic letters joined. Letter spacing spreads them out or closes
them up instead.

What it refuses, in words that name the field to change: words that run off the face, past its
edge, over a hole or into something raised on it; words longer than the circle or arc they follow
(they would run round and cross); words too long for one lettering; a font that lacks some of the
letters; Cut through on a round face. On a round face the words may carry on over the faces
tangent to it, as SolidCraft's emboss does on a side of flats and rounds: the preview shows it.

## What a lettering leaves in the design

Only native SolidCraft features, so the design opens and rebuilds without the plugin. The words
become part of the body they are on (no body of their own), and the reply and its `message` name
that body. One default run on the 100 x 60 x 10 mm test block leaves (SolidCraft 0.67):

- **Body** `Body1`, changed: the letters are joined to it (or cut from it).
- **History folder** `Lettering 1`, holding `Lettering 1 sketch` and `Lettering 1 relief` (an
  extrude on a flat face, an emboss on a round one), plus `Lettering 1 plane` on a round face (a
  tangent construction plane). The sketch and plane are hidden after the run. One undo takes the
  whole run back.
- **The sketch** holds only the words (53 curves for "Hello"), no construction line, and is fully
  defined (0 degrees of freedom, solved). Arc and circle words follow a construction arc about as
  long as the words need (twice their likely length, at most nearly a whole circle), fixed by the
  same parameters; a drawn ring's circles are dimensioned.
- **Parameters**, each with a comment that says what it is:

  | Parameter | Value | Comment |
  |---|---|---|
  | `Lettering1_text` | Hello | The words of Lettering 1 |
  | `Lettering1_size` | 6 mm | Capital height of Lettering 1 |
  | `Lettering1_depth` | 1 mm | How far Lettering 1 stands out or sinks in (not for Cut through) |
  | `Lettering1_x` | 50 mm | Lettering 1, x: X of the middle of the words, in mm from the design's origin |
  | `Lettering1_y` | 30 mm | Lettering 1, y: Y of the middle of the words, in mm from the design's origin |
  | `Lettering1_direction` | 0 deg | Lettering 1, direction: which way the words read, in degrees: 0 left to right, 90 upward, 180 upside down |

  The place parameters are named by the design's axes on a flat face that lies along them (a
  box's faces, a plate, a wall). On a round face they are `Lettering1_across` (round the face) and
  `Lettering1_up`, measured from where `Lettering 1 plane` touches it; on a slanted face, along the
  sketch's own axes. What they stand for, by line: straight, the middle of the words (of the drawn
  line, when there is one); arc, the middle of the arc; circle, its centre; along a straight
  edge, the middle of the words' side next to the edge. Only straight words have a direction
  parameter: words on a path follow the path. A renamed parameter is found again by its comment.
- **A record of its settings** in the plugin's storage, which Edit Lettering reads for what isn't
  a parameter (line, relief, font, the face). It is undone and redone with the model.

Why not a Browser group: `browser.group` (0.67) groups sketches, bodies or construction planes,
not features, so it can't put `Lettering 1 sketch` and `Lettering 1 relief` together. The History
folder does; the sketch's name says which lettering it belongs to.

## How it works

`src/` is plain Rust compiled to a WebAssembly component. Every door (the dialog and its preview,
MCP, a CLI script) goes through the same code, so a refusal reads the same everywhere.

- `settings.rs` reads and checks the fields in one place. A missing field comes from the lettering's
  saved settings (Edit), then from the defaults, which match `plugin.json`.
- `layout.rs` is plain geometry: where straight words stand and which way they read, the guide arc
  of curved words, which side of it they are on, and the drawn line. Unit tests cover it (`cargo
  test --lib`).
- `place.rs` keeps the place in the design: the place parameters (named by the design's axes where
  the face lies along them), and Edit's reading back of where the words are now, from the
  parameters while the sketch follows them, else from the sketch.
- `build.rs` runs five steps. **Frame:** a sketch on the face (attached to it, so it follows when
  the part changes), or on a plane touching a round face at the click. **Line:** none for
  straight words; a construction arc for curved ones, or the edge projected into the sketch and
  offset by the gap; every point written as an expression of the place parameters, so it is
  fixed by them. **Words:** `sketch.text` at the place (straight words) or along the guide, its
  words, size, place and direction bound to the parameters. **Relief:** on a flat
  face, `solid.extrude` (join or cut) of the letters' regions, picked even-odd so that letter
  insides and a ring's middle stay open; on a round face, `solid.emboss`. **Tidy:** group into the
  folder, hide the sketch and plane, save the record.
- Edit first reads where the words are now (the parameters, or the sketch when it no longer follows
  them, or was made by 0.1), then rolls the timeline back to the lettering, deletes its own
  features, builds it again with the changed settings in the same place in the history, and rolls
  to the end. Only a Move to pick changes the place. It never takes a
  person's work with it: a feature put in the lettering's folder stays there, and when a feature
  is built on the lettering's sketch (`timeline.dependents` says what would go with it), Edit
  refuses and says to change the words in the Parameters table instead. It follows the part: the
  words stay where the sketch went when the face moved (a taller box), a renamed body is found
  again by the point, and a renamed parameter by the comment the plugin gave it.
- `store.rs` keeps the names, parameters and records; `dialog.rs` is the Edit dialog's hook, which
  lists the letterings ("Lettering 2 · POST 8") and fills the fields from the chosen one.
- `fonts.rs` turns a font's missing letters into a refusal that names them and the fonts that
  usually have them.

## For agents

Both entries are ordinary SolidCraft plugin entries. In a CLI script, or in MCP bridged to the app
on 0.67, run them with `plugin.run {path, entry, approval, params}` on the installed folder (the
approval comes from `plugin.install {dry_run: true}` or `plugin.tools`). On the 0.66 app's MCP each
entry is a command of its own: `call_command` with id `lettering.add` (or `lettering.edit`) and
params `{approval, params: {...fields}}`, the approval from `plugin.tools {name: "lettering.add"}`.
Fields sent flat, outside `params`, fail with "Lettering: is required". A face or edge from a
script: `[{"type": "face", "body": "Body1", "point": [x, y, z]}]`, or `{"type": "edge", "body":
"Body1", "index": 1}`; a point alone finds the face under it.

The reply holds what was made and where: `message` (one sentence: the body changed, the History
folder and its features, the parameters), `lettering`, `body`, `folder` (its name) and
`folder_id`, `features`, `parameters` (key → parameter name: `text`, `size`, `depth`, and the
place ones, such as `x`, `y`, `direction`), `at` (the place parameters' values, by the same keys;
null for words that follow a round edge), `moving` (how to move it, in words), the `settings` it
was made with (so an edit shows what it kept and changed), any `warnings` (something a person
changed that Edit could not keep as it was, said plainly), `notes` (such as an older lettering
getting its place parameters), `next`: the calls that change it (`parameters.change` for the
words, size and place, `lettering.edit` for the rest), and `look`:
a camera aimed straight at the words, so an agent can see what it made with MCP's `screenshot
{camera}` or `solidcraft-cli snapshot <design> --camera '<camera>' --out look.png`.

![What an agent sees with the reply's camera: words on a cylinder, face on](docs/agent-look.png)

The fields are the dialog's, with the same names and choices, so what an agent sends is what a
person would choose. Edit without `lettering` changes the newest lettering, which is the one the
dialog chooses first; the reply names it.

## SolidCraft facts that shaped the design

Measured on 0.67 while building this; the details are in
`sources/extract/exp-lettering-e2e-2026-12-17.md`.

- **A failing command fails the whole run** with SolidCraft's message, even when the plugin catches
  it. So the plugin looks before it acts (`model.faces`, `inspect.classify_points`,
  `document.inspect`) and never tries something to see whether it works, such as a font.
- **A hidden field is dropped from the run, also when a program supplies it, and a condition on a
  field the program left out matches neither `eq` nor `in`.** So Edit's `x-solidcraft-visible-when`
  conditions also hold when their controlling field is missing (`{"not": {"field": "line", "in":
  [every choice]}}`); otherwise `{lettering, direction: 90}` would silently change nothing.
- **`inspect.classify_points` with `face` refuses a point that lies inside the part,** such as
  under another lettering's raised letters. The fit check classifies without `face`, so words that
  run into raised material are refused in the plugin's words.
- **A plugin gets at most 1 MiB from one command.** `sketch.inspect` takes about 600 bytes an
  outline curve (100 Latin letters: 1644 curves, 1.0 MB), so the plugin refuses words whose
  outlines pass 1400 curves before reading them back.
- **Deleting a sketch deletes every feature built on it** (`timeline.delete`), and deleting a
  timeline folder deletes everything in it. `timeline.dependents` says beforehand what would go.
- **Cut through uses To Next** (`to_next`): from the face inward until the material ends, so a
  hollow part's far wall stays whole, where `through_all` cut both walls.
- **A parameter's comment survives a rename** in the Parameters table, and `parameters.list`
  gives it, so the plugin finds its parameters again by their comments.
- **A sketch point given as an expression of a parameter is fixed by it** (`sketch.line`,
  `sketch.arc.center_point`, `sketch.circle.center`: "Lettering1_x + 12 mm", "p5.x - 3 mm") and
  follows it; `sketch.text` takes expressions for `at`, `angle` and `height`. `sketch.inspect`
  shows such a point's `fixed_by`, and `parameters.list` the sketch under the parameter's
  `used_by`. `sketch.drag` on such a point reports success and moves nothing.
- **Text on a path runs on straight past the path's end**, along its last direction. So an arc
  must be as long as the words; the plugin makes it twice their likely length.
- **SolidCraft's Move of a text outline moves the whole text** and drops the expressions of what
  it moved (`at`'s x and y), so the place parameters lose their hold (`used_by` no longer names
  the sketch). Edit notices that and reads the place from the sketch.
- **The dialog hook's defaults can reach a program's run:** an Edit called as an MCP tool with
  Direction left out received the lettering's direction, the hook's default. So Edit counts a
  Direction equal to the lettering's current one as no change, and a turn made in the sketch
  stays.
- **`browser.group` groups sketches, bodies or construction, not features**; item keys are the
  sketch's id as text ("2").
- **`solid.emboss` on a flat face** failed after earlier turned or curved words ("vertex tolerance",
  "not a closed solid"), so flat faces use `solid.extrude`. Profiles "all" raise every region but
  the letters' insides, filling a ring's middle, hence the even-odd pick.
- **Fonts:** a plugin cannot list the computer's fonts, a font that isn't installed fails the run,
  and a font that lacks letters only warns and draws boxes. The built-in Liberation Sans has no bold
  face, so Bold and Bold italic are offered only for other fonts.

## Differences from the plan

The [plan](https://claude.ai/artifact/4pvdiTFJkPb5HKZGFnjKQQ) proposed a few things that were left
out or changed while building:

- **No Fit option** (stretch the words to a length) and **no Reverse switch:** Direction covers
  reversing, and Line length sets a drawn line's length.
- **No folded "More" section:** the owner dislikes long forms folded into sections, so every field
  shows only when it applies.
- **No automatic font:** SolidCraft can't list fonts to a plugin and an unknown font fails the run,
  so the plugin never guesses. It refuses missing letters with advice instead.
- **Flat faces use extrude, not emboss** (see above).

## Build and test

```sh
./scripts/build.sh                       # dist/lettering/ and dist/lettering.zip (the zip installs)
cargo test --lib                         # the layout geometry
solidcraft-cli plugin check dist/lettering
solidcraft-cli plugin test dist/lettering --require-cases     # tests/*.json, in the real geometry kernel
# e2e as an agent would: with the CLI, then with MCP bridged to the app (see tools/e2e/e2e.py)
SCCLI=solidcraft-cli ../../tools/e2e/e2e.py cli dist/lettering e2e/cases.json --out cli.json
# the same cases by MCP against headless SolidCraft (no desktop app); install the zip in that HOME first
SCCLI=solidcraft-cli ../../tools/e2e/e2e.py mcp dist/lettering e2e/cases.json \
  --plugin-path ~/.local/share/solidcraft/plugins/lettering --out mcp.json -- --headless --allow-path "$PWD"
# moves made with SolidCraft's own tools (Parameters table, sketch Move, drag, undo), by MCP
SCCLI=solidcraft-cli python3 e2e/standard-tools.py dist/lettering.zip
# remake e2e/designs/ (needs the 0.1.1 zip for the old designs; use a HOME of its own)
SCCLI=solidcraft-cli python3 e2e/make-designs.py dist/lettering.zip lettering-0.1.1.zip
```

Needs Rust 1.99.1 with `wasm32-unknown-unknown` and `wasm-tools` (`RUSTUP_TOOLCHAIN=1.99.1` if your
default toolchain lacks the target). Built against `craft:plugin@0.2.0` from SolidCraft 0.66/0.67.

## Status

Version 0.2.0, 2026-12-18. On SolidCraft 0.67.0 in the cloud sandbox, with the CLI, headless MCP
and the desktop app:

- `plugin check`: no problems. `plugin test --require-cases`: 12 of 12. `cargo test --lib`: 19.
- e2e: 138 of 138 with the CLI and 138 of 138 by MCP against `solidcraft-cli mcp --headless`
  (the 115 cases of 0.1.1 and 23 new `place-*` cases). The new cases fail on 0.1.1, as they
  should.
- `e2e/standard-tools.py`: 18 of 18. Among them: `Lettering1_x` + 5 mm moves the letters' centre
  by exactly (5, 0) mm; an Edit of Size only keeps a move and a turn made in the Parameters table;
  a move made in the sketch survives Edit (with a warning) and the parameters are set to match;
  one undo takes a whole run away; a 0.1.1 design whose words were moved keeps them where they
  are and gets place parameters.
- In the desktop app: "Hello" added from the dialog, `Lettering1_x` changed to 70 mm in the
  Parameters table, then Edit Lettering with only Size changed. The dialog said where the words
  were, and the preview and the result kept them at 70 mm. That pass also cut both dialogs'
  descriptions to two sentences and rounded places to hundredths of a millimetre.
- Not tested in 0.2.0: SolidCraft on Windows (the owner's PC runs 0.66).

0.2.0 put where the words are into the design: named parameters (`Lettering1_x`, `Lettering1_y`,
and `Lettering1_direction` for straight words) drive the sketch, which is fully defined, and Edit
reads the place back from the design instead of from the click that made it. The reply and the
finishing message name the body, the History folder, its features and the parameters. Over MCP
`edge` is no longer required. 0.1.0 and 0.1.1 letterings are migrated on their first Edit.

Version 0.1.1, 2026-12-17: the UI was installed from the zip and used by hand (both entries, the
live preview, Hebrew and Latin, every line kind, two letterings, Edit, undo, the Parameters
table), and 0.1.0 ran on the owner's Windows PC with SolidCraft 0.66.0.

0.1.1 added Letter spacing, says in both dialogs how to move the words, and explains Edit's Move to
when SolidCraft fills it from the selection. A lettering made by 0.1.0 opens in Edit with Letter
spacing 0.

Known SolidCraft issues (0.66 and 0.67), not the plugin's:

- The dialog's text box shows several right-to-left words, such as Hebrew, in the wrong order,
  though each word is right. The preview and the part have them in the right order.
- A second click on the same face, at another point, doesn't move a face pick. Clear the field (×)
  and click again.

The records: `sources/extract/exp-plugins-meet-part-c-2026-12-18.md` for 0.2.0, and
`sources/extract/exp-lettering-e2e-2026-12-17.md` for the 0.1.1 tests, with what each found.
