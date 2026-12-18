# Voronoi Cutouts

Organic lightening holes for SolidCraft: a Voronoi pattern with even walls and rounded corners,
either as a new panel or cut into a flat face you pick. Each panel and cutout is named, kept in a
History folder of its own, has its thickness, depth and position as parameters, and can be changed
afterwards with the standard tools or with its Edit dialog.

![Three panels from the mock host's preview](docs/preview.png)

| Entry | Ribbon label | What it does |
|---|---|---|
| `panel` | Voronoi Panel | A new plate (`width` × `height` × `thickness`, centred on the XY origin) with the pattern cut through it inside a solid `border`. |
| `edit` | Edit Voronoi Panel | Changes a panel in place: the same form, filled in with the panel as the design has it now. |
| `cut` | Voronoi Cutout | Pick a flat face: a `width` × `height` window of the pattern, centred where you clicked, is cut through the body (or to a `depth`). |
| `edit-cutout` | Edit Voronoi Cutout | Changes a cutout in place, the same way. |

Both kinds share the pattern fields: **Cells** (1 to 200), **Wall** (between holes), **Corner
rounding** (fillet radius; 0 leaves sharp corners), **Evenness** (Lloyd relaxation passes: 0 is
wild, 5+ is near a honeycomb) and **Seed**. While a dialog is open, its hook shows under Cells how
many holes the settings give and how much of the area they open.

## What a run leaves

The names carry the run's number, so a second and third run get names of their own. A number is
taken only when every name it gives is free in the design (a body, feature, folder or parameter
of the person's with that name moves it on).

**A panel** (`panel`), measured on SolidCraft 0.67 after a default run:

| Kind | Name |
|---|---|
| Body | `Voronoi Panel 1` |
| Sketch | `Voronoi Panel 1 outline` (the plate's rectangle) |
| Extrude | `Voronoi Panel 1 plate` (its distance is the thickness parameter) |
| Sketch | `Voronoi Panel 1 hole pattern` |
| Cut | `Voronoi Panel 1 holes` (through all) |
| History folder | `Voronoi Panel 1`, holding the four features |
| Parameter | `VoronoiPanel1_thickness`, "Thickness of the plate of Voronoi Panel 1" |

**A cutout** (`cut`) leaves the person's body its name, and adds:

| Kind | Name |
|---|---|
| Sketch | `Voronoi Cutout 1 hole pattern`, on a plane whose origin is written over the two position parameters |
| Cut | `Voronoi Cutout 1 holes`, into the picked body (through all, or to the depth parameter) |
| History folder | `Voronoi Cutout 1` |
| Parameters | `VoronoiCutout1_x`, `VoronoiCutout1_y`: where the window's centre is. On a face that faces along a world axis they are world coordinates ("X coordinate of the centre of Voronoi Cutout 1"; on a side face X and Z); on a slanted face, the distance along the face's own directions. `VoronoiCutout1_depth` for pockets: "How deep the holes of Voronoi Cutout 1 go" |

The reply names everything: `panel` or `cutout`, `body` (for a cut, the body that was changed),
`features`, `folder`, `parameters` (field → parameter name), `settings` (every field as used),
and for a panel its `bbox`. It keeps 0.1's keys (`holes`, `open_area_mm2`, `open_percent`,
`volume_mm3`; a cut's `feature` is now its cut feature's name), and adds a one-line `message`,
`warnings` and `next`: ready calls for the parameter, Move/Copy and Edit.

Each run's settings and feature ids are saved in the plugin's storage in the design, so Edit can
find them again after a person renamed them. One undo removes a whole run, its record included.

## Changing it afterwards

**With the standard tools**, without the plugin:

- **Move/Copy** moves a panel (it is a body of its own). A later Edit keeps the move: Edit never
  deletes the panel's features, so the Move stays after them.
- **Parameters**: a panel's thickness; a cutout's position (`_x`, `_y`) and a pocket's depth.
  These stay correct whatever their value: the holes go through all of the plate, and the
  pattern moves as a whole.
- **Width and height are not parameters**, on purpose. The cells are laid out for one size. Tried
  on 0.67 with the outline following a width parameter: 120 → 60 mm narrowed the plate and left
  the holes where they were laid out for 120 mm, so the outer ones were simply gone and no border
  was kept; a width between would cut holes through the plate's edge, a wider one leave a blank
  band. Size goes through Edit, which lays the pattern out again.
- Renaming the body, a feature, the folder or a parameter is fine: Edit finds them by id or by the
  parameter's comment, and keeps the person's names.

**With Edit** (`edit`, `edit-cutout`): choose the panel or cutout (the dialog starts with the
newest; a program may name it as "Voronoi Panel 2" or "2"), and change only what you want. Edit:

- reads the design first: the thickness, depth and position from their parameters, the panel's
  size from its outline sketch (so a size changed there by hand is kept), the extent from the cut;
- changes the run's own features in place, never deleting one: the outline's corners are moved
  (its faces keep their names, so a fillet on a plate corner follows), the hole pattern sketch
  gets new contents through `sketch.replace`, the thickness or depth goes through its parameter;
- refuses in plain words, changing nothing, when the change would break a feature built on the
  run's own ones (a chamfer on a hole's edge when the pattern changes), when the outline was
  reshaped or constrained by hand and the size is to change, when a feature of the run was
  deleted, or when a sketch is open;
- says what it did: `changed` (`{field: {from, to}}`), `kept` (the person's later features on the
  body, such as `Move1`), and `warnings` (a hand-edited pattern sketch drawn again, a parameter
  expression replaced by a value, a suppressed feature that hides the change). An edit that
  changes nothing says so and rebuilds nothing.

Not done by Edit: moving a cutout to another face (cut a new one; within its face, use the
position parameters), and changing a panel whose outline is no longer a rectangle in size. Not
read back: a corner radius changed through the radius dimension that `sketch.fillet` leaves in
the hole pattern sketch (a model parameter `dN`); Edit draws the pattern with its own Corner
rounding. A hand edit that adds or removes sketch geometry there is noticed and warned about; one
that only drags points is not.

## How it works

- `src/voronoi.rs` is pure geometry, tested natively with `cargo test --lib`: seeds from a
  deterministic generator, Lloyd relaxation, each cell clipped by its neighbours' bisectors moved
  back half a wall, then the rounded hole that fits the cell. A grid keeps it linear in the cell
  count, because the dialog hook may use only 10 million instructions.
- `src/settings.rs` reads and checks the fields for every door; `src/make.rs` builds and edits;
  `src/store.rs` keeps the names, the saved records and one read of the design; `src/face.rs`
  finds the picked face and checks that the window lies on it; `src/dialog.rs` is the hook.
- One `sketch.line` (closed) per hole and one `sketch.fillet` call per 500 corners: 200 cells use
  about 218 of a run's 256 host calls, an Edit included.
- Every check looks before it acts: a command that fails inside a run fails the whole run with
  SolidCraft's own words, even when the plugin catches the error. An Edit that would break a
  later feature returns the plugin's refusal after rebuilding, and SolidCraft then rolls the
  whole run back (seen on 0.67: the design, its undo history and the storage are as before).

## Build and test

```sh
./scripts/build.sh                      # dist/voronoi-cutouts/ and dist/voronoi-cutouts.zip
cargo test --lib                        # geometry
solidcraft-cli plugin check dist/voronoi-cutouts
solidcraft-cli plugin test dist/voronoi-cutouts --require-cases   # tests/*.json on the real host
HOME=/tmp/clihome SCCLI=solidcraft-cli python3 ../../tools/e2e/e2e.py cli dist/voronoi-cutouts e2e/cases.json
```

`e2e.py mcp` is written for the desktop app: it opens each case in a new tab, which headless MCP
refuses, and sends an entry's fields flat in `call_command`, which 0.67 headless drops (see below).
The headless runs in Status used it with those two calls adapted: no `new_tab`, and the fields as
the entry tool's arguments or nested in `params`.

`tests/panelled.sc` (a 100 × 60 panel of 12 cells) and `tests/cutout.sc` (a 60 × 30 pocket
pattern 4 mm deep in the 100 × 60 × 10 block) are designs made by 0.2.0, with its storage, for
the Edit cases. The mock host (`../../tools/mock-host`) answers only the commands 0.1 used, so it
no longer covers this plugin.

Needs Rust 1.99.1 with `wasm32-unknown-unknown` and `wasm-tools`, against `plugin.wit`
`craft:plugin@0.2.0` from SolidCraft v0.66/v0.67.

## Known SolidCraft behaviour

- A plugin may name its entries only with lowercase letters, digits and dashes: `edit-cutout`.
- An Edit field with `x-solidcraft-choices: "hook"` is refused by SolidCraft with its own words
  when a program sends a value outside the hook's choices; the hook therefore lets the given
  value through, so the plugin answers "there is no Voronoi Panel 7; this design has …".
- SolidCraft runs the dialog hook before a program's run too, and a field the program left out
  takes the hook's default: an Edit with no panel named changes the newest one (the reply names
  it).
- Over MCP on 0.67 headless, `call_command {id: "voronoi-cutouts.edit", params: {approval,
  ...fields}}` drops fields sent flat without a word, and the run uses the defaults; the entry's
  own tool (`voronoi-cutouts.edit {panel, cells}`) and nested `params: {...}` work.

## Status

0.2.0, 2026-12-18, on SolidCraft 0.67.0 in the cloud sandbox (`plugin.wasm` sha256 `8f68a809…`):

- `plugin check`: no problems. `plugin test --require-cases`: 10 of 10.
- e2e cases (`e2e/cases.json`, 99: the 40 of 0.1.3 and 59 new ones on names, folders,
  parameters, second and third runs, Edit after Move, renames, fillets, chamfers, hand edits in
  the sketches, deletes, and odd calls):
  - CLI (`e2e.py cli`): 99 of 99.
  - Headless MCP (`e2e.py mcp --plugin-path … -- --headless`): 99 of 99.
  - Called as the entries' own MCP tools (`voronoi-cutouts.edit {panel, cells}`), an earlier
    build of 0.2.0 passed 98 of 99: `panel-cells-40.0` is refused there by SolidCraft's argument
    check ("argument `cells` must be of type integer"), which the CLI and `plugin.run` let
    through.
  - The most host calls a case used: 218 of 256 (200 cells, made or edited).
- In the desktop app: a panel made from the dialog, moved 40 and 25 mm with Move, then Edit
  Voronoi Panel from 40 to 20 cells: the panel stayed where it was moved, with its names and
  folder. A cutout made on a block; `VoronoiCutout1_x` changed in Parameters moved the holes;
  Edit Voronoi Cutout opened filled in. That pass made Face required again (the Cutout dialog
  had opened with a red error), cut the descriptions to two sentences and rounded a cutout's
  position to hundredths of a millimetre.
- Not tested in 0.2.0: SolidCraft on Windows (the owner's PC runs 0.66).

The record: `sources/extract/exp-plugins-meet-part-c-2026-12-18.md`.

Earlier: 0.1.3 (2026-12-17) fixed what the first e2e round found (holes keep half a wall from the
edge, a pattern where no hole fits is refused, the cut checks its window against the face's
edge, a face picked by index gets the pattern at its centre). 0.1.2 stopped naming features,
which broke a second run; 0.2.0 names everything again, numbered per run.
