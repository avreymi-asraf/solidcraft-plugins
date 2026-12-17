# Lettering

Words on any face of a part, in any language and any direction: along a straight line, an arc, a
circle or an edge; raised, recessed or cut through. Each lettering stays editable: the words, size
and depth from the Parameters table, everything else from Edit Lettering.

![Three letterings made in the app: a ring badge, words along an edge, and words recessed on a round post](docs/preview.png)

| Entry | Ribbon button (Model tab, Plugins group) | What it does |
|---|---|---|
| `add` | Lettering | Click a face: the words are centred where you clicked, and the preview shows them as you type. One click on **Add lettering** makes them. |
| `edit` | Edit Lettering | Choose a lettering: every field fills with its settings. Change only what you want; it is rebuilt in its own place in the history, so later features stay after it. |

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
| easy to change and maintain | Native features in one timeline folder per lettering, parameters for the words, size and depth, and Edit Lettering for the rest. |

## The fields

| Field | What it does | Shown when |
|---|---|---|
| Text | The words. One lettering takes up to about 80 Latin letters (see below); split longer words into several. | always |
| Face (Move to, in Edit) | The face the words go on, centred on the click. Flat or round (cylinder, cone, sphere). In Edit, empty keeps the words where they are. | always |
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
For a lettering already made, click the new spot in Edit Lettering's Move to, on the same face or
another. If a face is selected when Edit opens, SolidCraft fills Move to with it; a line under the
field then says the words will move there, and clearing it keeps them where they are. Single
letters can't be moved: SolidCraft keeps the words as one text, which is what keeps Hebrew and
Arabic in the right order and Arabic letters joined. Letter spacing spreads them out or closes
them up instead.

What it refuses, in words that name the field to change: words that run off the face, past its
edge, over a hole or into something raised on it; words longer than the circle or arc they follow
(they would run round and cross); words too long for one lettering; a font that lacks some of the
letters; Cut through on a round face. On a round face the words may carry on over the faces
tangent to it, as SolidCraft's emboss does on a side of flats and rounds: the preview shows it.

## What a lettering leaves in the design

Only native SolidCraft features, so the design opens and rebuilds without the plugin:

- a timeline folder **Lettering N** holding `Lettering N sketch` (live text, bound to the
  parameters) and `Lettering N relief` (an extrude or an emboss), plus `Lettering N plane` on a
  round face (a tangent construction plane, hidden after the run);
- parameters **LetteringN_text**, **LetteringN_size** and **LetteringN_depth**: change them in the
  Parameters table and the lettering follows;
- a record of its settings in the plugin's storage, which Edit Lettering reads. It is undone and
  redone together with the model, in one step.

## How it works

`src/` is plain Rust compiled to a WebAssembly component. Every door (the dialog and its preview,
MCP, a CLI script) goes through the same code, so a refusal reads the same everywhere.

- `settings.rs` reads and checks the fields in one place. A missing field comes from the lettering's
  saved settings (Edit), then from the defaults, which match `plugin.json`.
- `layout.rs` is plain geometry: the guide curve, which way the words read along it, which side of
  it they are on, and the drawn line. Unit tests cover it (`cargo test --lib`).
- `build.rs` runs five steps. **Frame:** a sketch on the face (attached to it, so it follows when
  the part changes), or on a plane touching a round face at the click. **Line:** a construction
  line, arc or circle, or the edge projected into the sketch and offset by the gap. **Words:**
  `sketch.text` along the guide, its words and size bound to the parameters. **Relief:** on a flat
  face, `solid.extrude` (join or cut) of the letters' regions, picked even-odd so that letter
  insides and a ring's middle stay open; on a round face, `solid.emboss`. **Tidy:** group into the
  folder, hide the sketch and plane, save the record.
- Edit rolls the timeline back to the lettering, deletes its own features, builds it again with
  the changed settings in the same place in the history, and rolls to the end. It never takes a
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

The reply holds what was made (`lettering`, `features`, `folder`, `parameters`), the `settings` it
was made with (so an edit shows what it kept and changed), any `warnings`, `next`: the calls that
change it (`parameters.change` for the words and size, `lettering.edit` for the rest), and `look`:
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
```

Needs Rust 1.99.1 with `wasm32-unknown-unknown` and `wasm-tools` (`RUSTUP_TOOLCHAIN=1.99.1` if your
default toolchain lacks the target). Built against `craft:plugin@0.2.0` from SolidCraft 0.66/0.67.

## Status

Version 0.1.1, 2026-12-17. On SolidCraft 0.67.0 (CLI and the desktop app in the cloud sandbox):

- `plugin check`: no problems. `plugin test --require-cases`: 11 of 11. `cargo test --lib`: 15.
- e2e: 115 of 115 with the CLI and 115 of 115 with MCP bridged to the app, the same verdicts. 30 of
  the cases came from a separate "irrational user" agent; every bug it found is fixed.
- UI: installed from the zip and used by hand: both entries, the live preview, Hebrew and Latin,
  every line kind, two letterings in one design, Edit (moving, letter spacing), undo and the
  Parameters table.
- SolidCraft 0.66.0 on Windows (the owner's PC, version 0.1.0): installed from the zip, and Add,
  Edit, undo, the Parameters table and an MCP run all worked.

0.1.1 added Letter spacing, says in both dialogs how to move the words, and explains Edit's Move to
when SolidCraft fills it from the selection. A lettering made by 0.1.0 opens in Edit with Letter
spacing 0.

Known SolidCraft issues (0.66 and 0.67), not the plugin's:

- The dialog's text box shows several right-to-left words, such as Hebrew, in the wrong order,
  though each word is right. The preview and the part have them in the right order.
- A second click on the same face, at another point, doesn't move a face pick. Clear the field (×)
  and click again.

The full record, with what each test found: `sources/extract/exp-lettering-e2e-2026-12-17.md`.
