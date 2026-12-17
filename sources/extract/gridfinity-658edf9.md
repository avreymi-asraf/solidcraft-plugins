---
type: source
kind: code
origin: "tharje (community author); Workshop listing tharje/gridfinity"
published: unknown
captured: 2026-12-17
location: "https://github.com/tharje/gridfinity-solidcraft@658edf9; snapshot examples/community/gridfinity/source/ and released package examples/community/gridfinity/package/"
version: "658edf9 (plugin 1.7.6, min_host_version 0.53.0)"
read: partial (manifest, build script, Cargo.toml, README, WORKSHOP.md, NOTICE, Workshop listing, WIT, lib.rs entry/runner/guest parts, panel.rs declarations, test cases sampled)
route: file
---
# Gridfinity v1.7.6 for SolidCraft (community plugin, Rust)

## Notes
**What it is and what it can establish:** A large, maintained community plugin (17 entries: 4 form entries `bin`, `baseplate`, `drawer`, `edit`, plus 13 panel/quick/layout/settings entries; one docked panel with four tabs; one workspace; per-design storage; dialog hooks; live preview; a long-job entry). It shows what one experienced author does and ships against SolidCraft 0.53.0: how the crate is split (pure planning code vs. a wasm-only guest module), how it drives the host through `commands::run`, how it fits the 256-host-call and time limits, how it keeps per-part settings in the design to make an "edit" entry possible, how it tests on the real host with `solidcraft-cli plugin test`, and how it builds and releases. It cannot establish that these are the intended ways, nor that the limits it names (256 calls, 30 s, 1,000,000 fuel for listeners) hold in other host versions: those are the author's statements in comments and README, at 0.53.0.

**Where it got its information:** First-hand for what the code and package do (the code is the record). The README and code comments report the author's own observations of SolidCraft behaviour (timings, limits, which version added what); those are first-hand by the author but not checked by us. `plugin/wit/plugin.wit` is a vendored copy of SolidCraft's WIT (package `craft:plugin@0.2.0`) with a plugin-specific world appended at its end; it repeats the upstream WIT and is not independent of the official docs for anything in it except the appended `world gridfinity`.

**Limits:** One author, one plugin, one host version (0.53.0). Nothing here was built or run by us. `plugin/Cargo.toml` says version 1.7.1 while `plugin.json` says 1.7.6 (the manifest is the version that counts in build.sh). NOTICE says the WIT is `craft:plugin@0.1.0` "included unchanged", but the file is `@0.2.0` and ends in an added `world gridfinity`: the NOTICE is stale. A code comment in `remove_part` names "Gridfinity 1.8 and later" for components, while the package is 1.7.6.

**Left out:** Not read, or only skimmed: `plugin/src/geometry.rs` (1633 lines, the bin geometry), `plugin/src/drawer.rs` (drawer splitting, dovetails), most of `plugin/src/plate.rs` (only its header comment), `plugin/src/icons.rs`, the parsing and geometry-option helpers in `lib.rs` (lines 21-954 and 1111-1321, only function names read) and its tests (lines 2181-3079, only names and a few bodies read), `gen/gridfinity.py` (reference generator, first 30 lines), `gen/render.py`, `gen/stlcheck.py` (header only), `research/SPEC.md` (read, geometry only, not stored), the `.sc` design fixture (binary), most of the 32 test JSONs (5 stored), the SVG icons, and `plugin.wasm`. Docs images are referenced but not in the snapshot. The stored Text is: the whole of plugin.json, build.sh, Cargo.toml, .gitignore, NOTICE, solidcraft-workshop.json, WORKSHOP.md, README.md, plugin.wit, both `examples/*.rs`, gen/volumes.json and five test cases; and passages of lib.rs, panel.rs and plate.rs, each with its line range in its marker. Gridfinity geometry and print-fit choices were not drawn into claims (out of scope).

## Text
=== package/gridfinity/plugin.json ===
{
 "id": "gridfinity",
 "name": "Gridfinity",
 "version": "1.7.6",
 "description": "Gridfinity bins (hollow, eco or solid), baseplates, and drawer baseplates split to fit your printer or a picked drawer floor, on a full, half or custom grid. Edit bin changes a bin it made, showing its settings.",
 "min_host_version": "0.53.0",
 "updates": {"github": "tharje/gridfinity-solidcraft"},
 "capabilities": ["commands@0.2", "dialog@0.1", "storage@0.1", "ui@0.1"],
 "runtime": {
  "module": "plugin.wasm",
  "entries": [
   {
    "name": "bin",
    "effect": "edit",
    "dialog_hook": true,
    "input_schema": {
     "type": "object",
     "x-solidcraft-field-order": "declared",
     "properties": {
      "grid": {"type": "string", "title": "Grid size", "description": "Full: 42 mm feet. Half: 21 mm feet, four fit in one baseplate pocket. Custom: your own cell size, set below (fits only other parts with the same size)", "enum": ["42 mm (full)", "21 mm (half)", "Custom (sizes below)"], "default": "42 mm (full)"},
      "custom_size_x": {"type": "number", "title": "Custom cell X", "description": "Cell size along X, only used when Grid size is Custom", "minimum": 15, "maximum": 100, "default": 42, "unit": "mm", "x-solidcraft-visible-when": {"field": "grid", "eq": "Custom (sizes below)"}},
      "custom_size_y": {"type": "number", "title": "Custom cell Y", "description": "Cell size along Y, only used when Grid size is Custom", "minimum": 15, "maximum": 100, "default": 42, "unit": "mm", "x-solidcraft-visible-when": {"field": "grid", "eq": "Custom (sizes below)"}},
      "width": {"type": "integer", "title": "Width (cells)", "description": "Cells along X (42 mm, 21 mm on the half grid, or the custom size), up to 504 mm. A script may also give a half more (1.5, 2.5) on the 42 mm grid", "minimum": 1, "maximum": 24, "default": 1},
      "half_width": {"type": "boolean", "title": "Plus a half cell across X", "description": "On the 42 mm grid: a row of half feet more, for a base plate's half cells (1.5, 2.5, ...). Not with leave out cells or a stackable lid", "default": false},
      "depth": {"type": "integer", "title": "Depth (cells)", "description": "Cells along Y (42 mm, 21 mm on the half grid, or the custom size), up to 504 mm. A script may also give a half more (1.5, 2.5) on the 42 mm grid", "minimum": 1, "maximum": 24, "default": 1},
      "half_depth": {"type": "boolean", "title": "Plus a half cell across Y", "description": "On the 42 mm grid: a row of half feet more, for a base plate's half cells (1.5, 2.5, ...). Not with leave out cells or a stackable lid", "default": false},
      "height": {"type": "integer", "title": "Height (units)", "description": "Height units, 7 mm each", "minimum": 2, "maximum": 20, "default": 3},
      "leave_out": {"type": "string", "title": "Leave out cells", "description": "Cells to leave out, for an L, T or other shape: column-row, counted from 1 at the front left, e.g. 3-2, 3-3. The walls, lip and lid follow the cells left; no filler", "maxLength": 400, "default": ""},
      "inside": {"type": "string", "title": "Inside", "description": "Eco: 0.8 mm walls, hollow feet, less filament (no screw holes). Solid: filled, to cut your own shapes into", "enum": ["Hollow", "Eco (thin walls, hollow feet)", "Solid (for custom cutouts)"], "default": "Hollow"},
      "inside_wall": {"type": "number", "title": "Wall thickness", "description": "Thicker or thinner walls, inward: the outside stays the same. 0.4 to 5 mm, 0 = standard (0.95, eco 0.8)", "minimum": 0, "maximum": 5, "default": 0, "unit": "mm"},
      "inside_fill_height": {"type": "number", "title": "Fill height (solid)", "description": "Solid bins: where the fill stops, mm from the bottom of the bin. Above it the bin is hollow, so a bin stacked on top clears what sits in your cutout. 0 = filled to the top of the walls", "minimum": 0, "maximum": 140, "default": 0, "unit": "mm"},
      "dividers_x": {"type": "integer", "title": "Dividers across X", "description": "Walls splitting the bin along X (hollow bins)", "minimum": 0, "maximum": 10, "default": 0},
      "dividers_y": {"type": "integer", "title": "Dividers across Y", "description": "Walls splitting the bin along Y (hollow bins)", "minimum": 0, "maximum": 10, "default": 0},
      "compartments": {"type": "string", "title": "Compartments (layout)", "description": "Compartments of their own sizes, drawn with letters a row at a time from the back, rows separated by /: AAB/CDB is a wide A and a tall B at the back, C and D in front. The same letter is one compartment, a rectangle. Leave Dividers at 0. Labels follow the compartments in reading order", "maxLength": 200, "default": ""},
      "compartment_depths": {"type": "string", "title": "Compartment depths", "description": "Shallower compartments on a raised floor: a compartment and its depth in mm below the top of the inside, e.g. C 15, D 10 (letters from Compartments, or 1, 2, ... in reading order)", "maxLength": 200, "default": ""},
      "inside_scoop": {"type": "string", "title": "Scoop", "description": "Rounded floor along the front wall of each compartment, so small parts slide out (hollow bins only). Auto sizes it to the bin; Custom uses Scoop radius. With a stacking lip the front wall is made flush with the lip, so it doesn't hang over the scoop", "enum": ["None", "Auto", "Custom"], "default": "None"},
      "inside_scoop_radius": {"type": "number", "title": "Scoop radius", "description": "Radius of a Custom scoop", "minimum": 1, "maximum": 40, "default": 10, "unit": "mm", "x-solidcraft-visible-when": {"field": "inside_scoop", "eq": "Custom"}},
      "inside_label_tab": {"type": "string", "title": "Label tab", "description": "A shelf along the back wall of each compartment, at the top, for a label (hollow bins only). For sticker: a plain tab, and with a stacking lip the back wall is made flush with it, so the lip doesn't hang over the sticker. Printed text: text on the tab, as its own body", "enum": ["None", "For sticker", "Printed text"], "default": "None"},
      "inside_label_tab_width": {"type": "number", "title": "Label tab width", "description": "The label shelf's width, front to back: a little more than your label tape. At most half the compartment; in a low bin the tab stands on the floor", "minimum": 5, "maximum": 30, "default": 12, "unit": "mm", "x-solidcraft-visible-when": {"field": "inside_label_tab", "in": ["For sticker", "Printed text"]}},
      "inside_label_text": {"type": "string", "title": "Label text (a; b; c)", "description": "Text on the label tab, as its own body so it can be printed in another filament. One label per compartment, separated by ; (back row first, left to right), e.g. M3x6; M3x8; Washers. Each label becomes a text parameter (Label_1, Label_2, ...): change it in Parameters to relabel. Hollow bins only", "maxLength": 200, "default": "", "x-solidcraft-visible-when": {"field": "inside_label_tab", "eq": "Printed text"}},
      "inside_label_icon": {"type": "string", "title": "Label icon", "description": "An icon before every label's text: a screw, nut, washer or insert. A label can name its own at the start, e.g. [nut] M3; [socket] M3x10; [washer] M3 (also [button], [countersunk], [grub], [wood], [bolt], [locknut], [square], [insert], [none])", "enum": ["None", "Socket head screw", "Button head screw", "Countersunk screw", "Grub screw", "Wood / self-tapping screw", "Hex bolt", "Hex nut", "Lock nut", "Square nut", "Washer", "Heat-set insert"], "default": "None", "x-solidcraft-visible-when": {"field": "inside_label_tab", "eq": "Printed text"}},
      "inside_label_text_size": {"type": "number", "title": "Label text size", "description": "Capital height of the label text. 0 = as big as fits on the tab", "minimum": 0, "maximum": 20, "default": 0, "unit": "mm", "x-solidcraft-visible-when": {"field": "inside_label_tab", "eq": "Printed text"}},
      "inside_label_text_style": {"type": "string", "title": "Label text style", "description": "Raised: the text stands up from the tab. Flush (inlaid): it is sunk into the tab, its top level with the tab, for a flat label in two colours. Engraved: cut into the tab as deep as Label text height, no text body, one colour. Outline: flush and one 0.2 mm layer deep, so the slicer prints it as the top layer in another colour (export 3MF: the label keeps its own colour)", "enum": ["Raised", "Flush (inlaid)", "Engraved (cut into the tab)", "Outline (one layer, multicolour)"], "default": "Raised", "x-solidcraft-visible-when": {"field": "inside_label_tab", "eq": "Printed text"}},
      "inside_label_text_font": {"type": "string", "title": "Label text font", "description": "An installed font, e.g. Arial, DejaVu Sans or Segoe UI. Empty = SolidCraft's built-in font. Sizes are fitted for the built-in one, so a wide font may need a smaller Label text size", "maxLength": 200, "default": "", "x-solidcraft-visible-when": {"field": "inside_label_tab", "eq": "Printed text"}},
      "inside_label_text_height": {"type": "number", "title": "Label text height", "description": "How far the label text stands up from the tab, or how deep it is sunk in (flush), e.g. one or two layers", "minimum": 0.1, "maximum": 3, "default": 0.4, "unit": "mm", "x-solidcraft-visible-when": {"field": "inside_label_tab", "eq": "Printed text"}},
      "stacking_lip": {"type": "boolean", "title": "Stacking lip", "description": "Lip on top so bins stack", "default": true},
      "lid": {"type": "string", "title": "Lid", "description": "A lid made beside the bin, to print plug down: it sits in the stacking lip. Stackable has a stacking lip on top, so another bin stands on it", "enum": ["None", "Flat", "Stackable"], "default": "None"},
      "lid_fit": {"type": "number", "title": "Lid fit", "description": "Room between the lid's plug and the stacking lip on each side: less holds tighter (a stacked bin has 0.25)", "minimum": 0, "maximum": 0.5, "default": 0.15, "unit": "mm", "x-solidcraft-visible-when": {"not": {"field": "lid", "eq": "None"}}},
      "clearance": {"type": "number", "title": "Clearance", "description": "Room the bin leaves on each side, to its neighbours and the base plate's pockets: more for a looser fit, less for a tighter one (the spec: 0.25)", "minimum": 0.05, "maximum": 0.5, "default": 0.25, "unit": "mm"},
      "holes_magnet": {"type": "boolean", "title": "Magnet holes", "description": "Holes in every foot for 6 x 2 mm magnets, 6.5 x 2.4 mm unless you set their size", "default": false},
      "magnet_diameter": {"type": "number", "title": "Magnet hole diameter", "description": "Magnets sold as 6 x 2 mm often differ a little: measure yours and add some clearance. 3.5 to 8 mm", "minimum": 3.5, "maximum": 8, "default": 6.5, "unit": "mm", "x-solidcraft-visible-when": {"field": "holes_magnet", "eq": true}},
      "magnet_depth": {"type": "number", "title": "Magnet hole depth", "description": "Magnets sold as 6 x 2 mm often differ a little: measure yours and add some clearance. 1 to 4 mm", "minimum": 1, "maximum": 4, "default": 2.4, "unit": "mm", "x-solidcraft-visible-when": {"field": "holes_magnet", "eq": true}},
      "holes_screw": {"type": "boolean", "title": "Screw holes", "description": "3 mm holes in every foot", "default": false},
      "filler_left": {"type": "number", "title": "Filler left", "description": "Wall moved out on the left (-X), over a baseplate's filler. Flat bottom there, wide ones need support. 0 = none", "minimum": 0, "maximum": 200, "default": 0, "unit": "mm"},
      "filler_right": {"type": "number", "title": "Filler right", "description": "Wall moved out on the right (+X), over a baseplate's filler. Flat bottom there, wide ones need support. 0 = none", "minimum": 0, "maximum": 200, "default": 0, "unit": "mm"},
      "filler_front": {"type": "number", "title": "Filler front", "description": "Wall moved out on the front (-Y), over a baseplate's filler. Flat bottom there, wide ones need support. 0 = none", "minimum": 0, "maximum": 200, "default": 0, "unit": "mm"},
      "filler_back": {"type": "number", "title": "Filler back", "description": "Wall moved out on the back (+Y), over a baseplate's filler. Flat bottom there, wide ones need support. 0 = none", "minimum": 0, "maximum": 200, "default": 0, "unit": "mm"},
      "joint_origins": {"type": "boolean", "title": "Joint origins", "description": "A joint origin at the bottom middle of each foot, to place the bin in a base plate's pocket with a joint. The part is always a component of its own", "default": false},
      "placement": {"type": "string", "title": "Placement", "description": "Free spot: with Position X and Y at 0, the bin goes on the free spot nearest the origin, on the 42 mm grid, clear of what is already in the design. At the position: always at Position X and Y", "enum": ["Free spot", "At the position"], "default": "Free spot"},
      "position_x": {"type": "number", "title": "Position X", "description": "Corner of the bin, filler included", "default": 0, "unit": "mm"},
      "position_y": {"type": "number", "title": "Position Y", "description": "Corner of the bin, filler included", "default": 0, "unit": "mm"},
      "title": {"type": "string", "title": "Body name", "description": "Leave empty for an automatic name with the real size, e.g. Gridfinity bin 2x1x3 (83.5 x 41.5 x 25.1 mm): less the 0.5 mm gap, with filler and stacking lip", "maxLength": 60}
     },
     "x-solidcraft-icon": "i/bin.svg"
    },
    "slots": [{"kind": "menu", "name": "Gridfinity bin"}, {"kind": "ribbon", "name": "Bin"}]
   },
   {
    "name": "baseplate",
    "effect": "edit",
    "input_schema": {
     "type": "object",
     "x-solidcraft-field-order": "declared",
     "properties": {
      "grid": {"type": "string", "title": "Grid size", "description": "Full: 42 mm pockets. Half: 21 mm pockets. Custom: your own cell size, set below (fits only other parts with the same size)", "enum": ["42 mm (full)", "21 mm (half)", "Custom (sizes below)"], "default": "42 mm (full)"},
      "custom_size_x": {"type": "number", "title": "Custom cell X", "description": "Cell size along X, only used when Grid size is Custom", "minimum": 15, "maximum": 100, "default": 42, "unit": "mm", "x-solidcraft-visible-when": {"field": "grid", "eq": "Custom (sizes below)"}},
      "custom_size_y": {"type": "number", "title": "Custom cell Y", "description": "Cell size along Y, only used when Grid size is Custom", "minimum": 15, "maximum": 100, "default": 42, "unit": "mm", "x-solidcraft-visible-when": {"field": "grid", "eq": "Custom (sizes below)"}},
      "width": {"type": "integer", "title": "Width (cells)", "description": "Cells along X (42 mm, 21 mm on the half grid, or the custom size), up to 504 mm", "minimum": 1, "maximum": 24, "default": 3},
      "depth": {"type": "integer", "title": "Depth (cells)", "description": "Cells along Y (42 mm, 21 mm on the half grid, or the custom size), up to 504 mm", "minimum": 1, "maximum": 24, "default": 3},
      "bottom": {"type": "string", "title": "Bottom", "description": "Solid floor; skeletonized (the floor cut away but for pads round the magnet and screw holes, less plastic); or just the frame (lightest, no holes)", "enum": ["Solid", "Skeletonized (less plastic)", "Open (frame only)"], "default": "Solid"},
      "holes_magnet": {"type": "boolean", "title": "Magnet holes", "description": "Holes in every pocket for 6 x 2 mm magnets, 6.5 x 2.4 mm unless you set their size (needs a solid bottom)", "default": false},
      "magnet_diameter": {"type": "number", "title": "Magnet hole diameter", "description": "Magnets sold as 6 x 2 mm often differ a little: measure yours and add some clearance. 3.5 to 8 mm", "minimum": 3.5, "maximum": 8, "default": 6.5, "unit": "mm", "x-solidcraft-visible-when": {"field": "holes_magnet", "eq": true}},
      "magnet_depth": {"type": "number", "title": "Magnet hole depth", "description": "Magnets sold as 6 x 2 mm often differ a little: measure yours and add some clearance. 1 to 4 mm", "minimum": 1, "maximum": 4, "default": 2.4, "unit": "mm", "x-solidcraft-visible-when": {"field": "holes_magnet", "eq": true}},
      "holes_screw": {"type": "boolean", "title": "Screw holes", "description": "M3 holes through the floor where the magnets go, countersunk underneath, to screw bins down from below (needs a solid bottom)", "default": false},
      "leftover": {"type": "string", "title": "Leftover space", "description": "Half cells: pockets half a cell wide and as long as the cells (21 x 42 mm), for half-width bins, where 21 mm or more is left over; the rest solid. Solid: all solid", "enum": ["Half cells", "Solid"], "default": "Half cells"},
      "leave_out": {"type": "string", "title": "Leave out cells", "description": "Cells to leave empty, so the plate fits a space that isn't a rectangle: column-row, counted from 1 at the front left, e.g. 1-1, 3-2. In SolidCraft 0.48 the Gridfinity panel's Layout tab picks them in the model", "maxLength": 400, "default": ""},
      "filler_left": {"type": "number", "title": "Filler left", "description": "Strip on the left (-X) side, to fill out a drawer (see Leftover space). 0 = none", "minimum": 0, "maximum": 200, "default": 0, "unit": "mm"},
      "filler_right": {"type": "number", "title": "Filler right", "description": "Strip on the right (+X) side, to fill out a drawer (see Leftover space). 0 = none", "minimum": 0, "maximum": 200, "default": 0, "unit": "mm"},
      "filler_front": {"type": "number", "title": "Filler front", "description": "Strip on the front (-Y) side, to fill out a drawer (see Leftover space). 0 = none", "minimum": 0, "maximum": 200, "default": 0, "unit": "mm"},
      "filler_back": {"type": "number", "title": "Filler back", "description": "Strip on the back (+Y) side, to fill out a drawer (see Leftover space). 0 = none", "minimum": 0, "maximum": 200, "default": 0, "unit": "mm"},
      "joint_origins": {"type": "boolean", "title": "Joint origins", "description": "A joint origin at the bottom middle of each pocket, so a bin's foot can be jointed into it. The part is always a component of its own", "default": false},
      "placement": {"type": "string", "title": "Placement", "description": "Free spot: with Position X and Y at 0, the plate goes on the free spot nearest the origin, on the 42 mm grid, clear of what is already in the design. At the position: always at Position X and Y", "enum": ["Free spot", "At the position"], "default": "Free spot"},
      "position_x": {"type": "number", "title": "Position X", "description": "Corner of the baseplate", "default": 0, "unit": "mm"},
      "position_y": {"type": "number", "title": "Position Y", "description": "Corner of the baseplate", "default": 0, "unit": "mm"},
      "title": {"type": "string", "title": "Body name", "description": "Leave empty for an automatic name", "maxLength": 60}
     },
     "x-solidcraft-icon": "i/baseplate.svg"
    },
    "slots": [{"kind": "menu", "name": "Gridfinity baseplate"}, {"kind": "ribbon", "name": "Base plate"}]
   },
   {
    "name": "drawer",
    "effect": "edit",
    "job": true,
    "input_schema": {
     "type": "object",
     "x-solidcraft-field-order": "declared",
     "additionalProperties": true,
     "properties": {
      "floor": {"type": "array", "title": "Drawer floor", "description": "SolidCraft 0.44+: click the drawer's floor. The plate fills it up to the walls, less 0.5 mm, and sits on it with its pieces together. Overrides width, depth and position", "maxItems": 1, "x-solidcraft-selection": {"version": 1, "accept": ["face"]}},
      "drawer_width": {"type": "number", "title": "Drawer width", "description": "Inside width of the drawer (along X)", "minimum": 15, "maximum": 1000, "default": 300, "unit": "mm"},
      "drawer_depth": {"type": "number", "title": "Drawer depth", "description": "Inside depth of the drawer (along Y)", "minimum": 15, "maximum": 1000, "default": 300, "unit": "mm"},
      "printer_x": {"type": "number", "title": "Printer bed X", "description": "Largest piece your printer can print along X", "minimum": 50, "maximum": 1000, "default": 256, "unit": "mm"},
      "printer_y": {"type": "number", "title": "Printer bed Y", "description": "Largest piece your printer can print along Y", "minimum": 50, "maximum": 1000, "default": 256, "unit": "mm"},
      "dovetails": {"type": "boolean", "title": "Dovetail tabs", "description": "Lock neighbouring pieces with dovetail tabs. Off: straight cuts along the grid, for printers that cannot print the tabs cleanly", "default": true},
      "dovetail_fit": {"type": "number", "title": "Dovetail fit", "description": "Room round each tab in its socket, each side: more if the pieces are hard to push together, less if they sit loose", "minimum": 0.05, "maximum": 0.3, "default": 0.15, "unit": "mm"},
      "grid": {"type": "string", "title": "Grid size", "description": "Full: 42 mm pockets. Half: 21 mm pockets. Custom: your own cell size, set below", "enum": ["42 mm (full)", "21 mm (half)", "Custom (sizes below)"], "default": "42 mm (full)"},
      "custom_size_x": {"type": "number", "title": "Custom cell X", "description": "Cell size along X, only used when Grid size is Custom", "minimum": 15, "maximum": 100, "default": 42, "unit": "mm", "x-solidcraft-visible-when": {"field": "grid", "eq": "Custom (sizes below)"}},
      "custom_size_y": {"type": "number", "title": "Custom cell Y", "description": "Cell size along Y, only used when Grid size is Custom", "minimum": 15, "maximum": 100, "default": 42, "unit": "mm", "x-solidcraft-visible-when": {"field": "grid", "eq": "Custom (sizes below)"}},
      "bottom": {"type": "string", "title": "Bottom", "description": "Solid floor; skeletonized (the floor cut away but for pads round the magnet and screw holes, less plastic); or just the frame (lightest, no holes)", "enum": ["Solid", "Skeletonized (less plastic)", "Open (frame only)"], "default": "Solid"},
      "holes_magnet": {"type": "boolean", "title": "Magnet holes", "description": "Holes in every pocket for 6 x 2 mm magnets, 6.5 x 2.4 mm unless you set their size (needs a solid bottom)", "default": false},
      "magnet_diameter": {"type": "number", "title": "Magnet hole diameter", "description": "Magnets sold as 6 x 2 mm often differ a little: measure yours and add some clearance. 3.5 to 8 mm", "minimum": 3.5, "maximum": 8, "default": 6.5, "unit": "mm", "x-solidcraft-visible-when": {"field": "holes_magnet", "eq": true}},
      "magnet_depth": {"type": "number", "title": "Magnet hole depth", "description": "Magnets sold as 6 x 2 mm often differ a little: measure yours and add some clearance. 1 to 4 mm", "minimum": 1, "maximum": 4, "default": 2.4, "unit": "mm", "x-solidcraft-visible-when": {"field": "holes_magnet", "eq": true}},
      "holes_screw": {"type": "boolean", "title": "Screw holes", "description": "M3 holes through the floor where the magnets go, countersunk underneath, to screw bins down from below (needs a solid bottom)", "default": false},
      "filler_x": {"type": "string", "title": "Filler along X", "description": "Where the space left over beside the cells goes", "enum": ["Even (both sides)", "Left", "Right"], "default": "Even (both sides)"},
      "filler_y": {"type": "string", "title": "Filler along Y", "description": "Where the space left over in front of and behind the cells goes", "enum": ["Even (both sides)", "Front", "Back"], "default": "Even (both sides)"},
      "leftover": {"type": "string", "title": "Leftover space", "description": "Half cells: a row of pockets half a cell wide and as long as the cells (21 x 42 mm), for half-width bins, where 21 mm or more is left over (on the side Filler names; for Even, right and back); the rest solid. Solid: all solid", "enum": ["Half cells", "Solid"], "default": "Half cells"},
      "leave_out": {"type": "string", "title": "Leave out cells", "description": "Cells to leave empty, across the whole drawer: column-row, counted from 1 at the front left, e.g. 1-3, 4-1. With a picked Drawer floor that isn't a rectangle, the cells off the floor are left out by themselves", "maxLength": 400, "default": ""},
      "joint_origins": {"type": "boolean", "title": "Joint origins", "description": "A joint origin at the bottom middle of each pocket, so a bin's foot can be jointed into it. Each piece is part of the drawer's component", "default": false},
      "position_x": {"type": "number", "title": "Position X", "description": "Corner of the first piece", "default": 0, "unit": "mm"},
      "position_y": {"type": "number", "title": "Position Y", "description": "Corner of the first piece", "default": 0, "unit": "mm"},
      "title": {"type": "string", "title": "Body name", "description": "Leave empty for an automatic name", "maxLength": 60},
      "piece": {"type": "integer", "title": "Piece (0 = all)", "description": "Build just one piece (numbered along X, then Y), for instance to make one again", "minimum": 0, "maximum": 99, "default": 0},
      "layout_sheet": {"type": "boolean", "title": "Layout sheet", "description": "Also make a drawing (A3) of the pieces from above, each with its number and size, to lay them in the drawer in order. Open it in the Drawing workspace to print it or export it as SVG or PNG. Made when all pieces are built, or with the last piece when they are built one at a time", "default": true}
     },
     "x-solidcraft-icon": "i/drawer.svg"
    },
    "slots": [{"kind": "menu", "name": "Gridfinity drawer baseplate"}, {"kind": "ribbon", "name": "Drawer plate"}]
   },
   {
    "name": "edit",
    "effect": "edit",
    "dialog_hook": true,
    "input_schema": {
     "type": "object",
     "x-solidcraft-field-order": "declared",
     "required": ["bin"],
     "properties": {
      "bin": {"type": "array", "title": "Bin", "description": "Click the bin to change. Its settings come from when it was made (Gridfinity 1.4 or later), with the height and label texts as they are now in Parameters", "minItems": 1, "maxItems": 1, "x-solidcraft-selection": {"version": 1, "accept": ["body"]}},
      "cells_x": {"type": "number", "title": "Width (cells)", "description": "Cells along X. 0 keeps the bin's width", "minimum": 0, "multipleOf": 0.5, "maximum": 24, "default": 0},
      "cells_y": {"type": "number", "title": "Depth (cells)", "description": "Cells along Y. 0 keeps the bin's depth", "minimum": 0, "multipleOf": 0.5, "maximum": 24, "default": 0},
      "height": {"type": "integer", "title": "Height (units)", "description": "Height units, 7 mm each. 0 keeps the bin's height", "minimum": 0, "maximum": 20, "default": 0},
      "leave_out": {"type": "string", "title": "Leave out cells", "description": "Cells to leave out, column-row from 1 at the front left, e.g. 3-2. Empty keeps the bin's, a single - leaves none out", "maxLength": 400, "default": ""},
      "dividers_x": {"type": "integer", "title": "Dividers across X", "description": "-1 keeps the bin's dividers", "minimum": -1, "maximum": 10, "default": -1},
      "dividers_y": {"type": "integer", "title": "Dividers across Y", "description": "-1 keeps the bin's dividers", "minimum": -1, "maximum": 10, "default": -1},
      "compartments": {"type": "string", "title": "Compartments (layout)", "description": "Compartments drawn with letters, rows from the back separated by /, e.g. AAB/CDB. Empty keeps the bin's, a single - goes back to Dividers", "maxLength": 200, "default": ""},
      "compartment_depths": {"type": "string", "title": "Compartment depths", "description": "Compartment depths, e.g. C 15, D 10. Empty keeps the bin's, a single - makes them all full depth", "maxLength": 200, "default": ""},
      "inside": {"type": "string", "title": "Inside", "description": "Keep, or Hollow, Eco or Solid as on Gridfinity bin", "enum": ["Keep", "Hollow", "Eco (thin walls, hollow feet)", "Solid (for custom cutouts)"], "default": "Keep"},
      "inside_scoop": {"type": "string", "title": "Scoop", "description": "Keep, or a rounded floor along the front wall of each compartment: None, Auto (sized to the bin) or Custom (Scoop radius)", "enum": ["Keep", "None", "Auto", "Custom"], "default": "Keep"},
      "inside_scoop_radius": {"type": "number", "title": "Scoop radius", "description": "Radius of the Custom scoop. 0 = keep", "minimum": 0, "maximum": 40, "default": 0, "unit": "mm", "x-solidcraft-visible-when": {"field": "inside_scoop", "eq": "Custom"}},
      "inside_label_tab": {"type": "string", "title": "Label tab", "description": "Keep, or a label shelf along the back wall of each compartment: None, For sticker (with a stacking lip the back wall is made flush with it) or Printed text", "enum": ["Keep", "None", "For sticker", "Printed text"], "default": "Keep"},
      "inside_label_tab_width": {"type": "number", "title": "Label tab width", "description": "The label shelf's width, front to back. 0 = keep", "minimum": 0, "maximum": 30, "default": 0, "unit": "mm", "x-solidcraft-visible-when": {"not": {"field": "inside_label_tab", "eq": "None"}}},
      "inside_label_text": {"type": "string", "title": "Label text (a; b; c)", "description": "New label texts, one per compartment separated by ;. Empty keeps the texts, a single - removes them", "maxLength": 400, "default": "", "x-solidcraft-visible-when": {"field": "inside_label_tab", "in": ["Keep", "Printed text"]}},
      "inside_label_icon": {"type": "string", "title": "Label icon", "description": "The icon before every label's text, or Keep", "enum": ["Keep", "None", "Socket head screw", "Button head screw", "Countersunk screw", "Grub screw", "Wood / self-tapping screw", "Hex bolt", "Hex nut", "Lock nut", "Square nut", "Washer", "Heat-set insert"], "default": "Keep", "x-solidcraft-visible-when": {"field": "inside_label_tab", "in": ["Keep", "Printed text"]}},
      "inside_label_text_style": {"type": "string", "title": "Label text style", "description": "Keep, or Raised (stands up from the tab) or Flush (inlaid: sunk into the tab, its top level with it, for a flat label in two colours)", "enum": ["Keep", "Raised", "Flush (inlaid)", "Engraved (cut into the tab)", "Outline (one layer, multicolour)"], "default": "Keep", "x-solidcraft-visible-when": {"field": "inside_label_tab", "in": ["Keep", "Printed text"]}},
      "inside_label_text_size": {"type": "number", "title": "Label text size", "description": "Capital height of the label text, 0 = as big as fits on the tab. -1 keeps the bin's size", "minimum": -1, "maximum": 20, "default": -1, "unit": "mm", "x-solidcraft-visible-when": {"field": "inside_label_tab", "in": ["Keep", "Printed text"]}},
      "inside_label_text_height": {"type": "number", "title": "Label text height", "description": "How far the text stands up from the tab, or how deep it is sunk in (flush). 0 keeps the bin's", "minimum": 0, "maximum": 3, "default": 0, "unit": "mm", "x-solidcraft-visible-when": {"field": "inside_label_tab", "in": ["Keep", "Printed text"]}},
      "inside_label_text_font": {"type": "string", "title": "Label text font", "description": "An installed font. Empty keeps the bin's font, a single - uses SolidCraft's built-in font", "maxLength": 200, "default": "", "x-solidcraft-visible-when": {"field": "inside_label_tab", "in": ["Keep", "Printed text"]}},
      "holes_magnet": {"type": "string", "title": "Magnet holes", "description": "Keep, or magnet holes in every foot (Yes) or none (No)", "enum": ["Keep", "Yes", "No"], "default": "Keep"},
      "magnet_diameter": {"type": "number", "title": "Magnet hole diameter", "description": "3.5 to 8 mm. 0 keeps the bin's", "minimum": 0, "maximum": 8, "default": 0, "unit": "mm", "x-solidcraft-visible-when": {"not": {"field": "holes_magnet", "eq": "No"}}},
      "magnet_depth": {"type": "number", "title": "Magnet hole depth", "description": "1 to 4 mm. 0 keeps the bin's", "minimum": 0, "maximum": 4, "default": 0, "unit": "mm", "x-solidcraft-visible-when": {"not": {"field": "holes_magnet", "eq": "No"}}},
      "holes_screw": {"type": "string", "title": "Screw holes", "description": "Keep, or 3 mm holes in every foot (Yes) or none (No)", "enum": ["Keep", "Yes", "No"], "default": "Keep"},
      "stacking_lip": {"type": "string", "title": "Stacking lip", "description": "Keep, or the lip on top that the next bin stacks in (Yes) or none (No)", "enum": ["Keep", "Yes", "No"], "default": "Keep"}
     },
     "x-solidcraft-icon": "i/edit.svg"
    },
    "slots": [{"kind": "menu", "name": "Edit Gridfinity bin"}, {"kind": "ribbon", "name": "Edit bin"}]
   },
   {
    "name": "panel",
    "effect": "read",
    "input_schema": {
     "type": "object"
    },
    "slots": [{"kind": "menu", "name": "Gridfinity panel"}, {"kind": "ribbon", "name": "Panel"}]
   },
   {
    "name": "panel-refresh",
    "effect": "read",
    "input_schema": {
     "type": "object"
    }
   },
   {
    "name": "panel-select",
    "effect": "read",
    "input_schema": {
     "type": "object"
    }
   },
   {
    "name": "panel-show",
    "effect": "edit",
    "input_schema": {
     "type": "object"
    }
   },
   {
    "name": "panel-delete",
    "effect": "edit",
    "input_schema": {
     "type": "object"
    }
   },
   {
    "name": "quick-bin-1x1",
    "effect": "edit",
    "input_schema": {
     "type": "object"
    }
   },
   {
    "name": "quick-bin-scoop",
    "effect": "edit",
    "input_schema": {
     "type": "object"
    }
   },
   {
    "name": "quick-bin-4",
    "effect": "edit",
    "input_schema": {
     "type": "object"
    }
   },
   {
    "name": "quick-bin-eco",
    "effect": "edit",
    "input_schema": {
     "type": "object"
    }
   },
   {
    "name": "quick-plate",
    "effect": "edit",
    "input_schema": {
     "type": "object"
    }
   },
   {
    "name": "layout-remove",
    "effect": "edit",
    "input_schema": {
     "type": "object"
    }
   },
   {
    "name": "layout-restore",
    "effect": "edit",
    "input_schema": {
     "type": "object"
    }
   },
   {
    "name": "settings-change",
    "effect": "edit",
    "input_schema": {
     "type": "object"
    }
   }
  ],
  "commands": ["sketch.create", "sketch.rectangle.rounded", "sketch.circle.center", "sketch.finish", "solid.extrude", "solid.box", "sketch.line", "sketch.pattern.rectangular", "solid.move", "solid.pattern.rectangular", "solid.combine", "sketch.rectangle.two_point", "sketch.text", "parameters.add", "parameters.list", "model.body_features", "timeline.group", "model.faces", "model.edges", "inspect.measure", "storage.get", "storage.patch", "timeline.delete", "parameters.delete", "drawing.create", "drawing.view.base", "drawing.view.inspect", "drawing.note.add", "drawing.close", "plugin.preview", "sketch.fillet", "appearance.assign", "select.set", "body.print_faces", "component.create", "component.activate", "component.delete", "joint.origin", "sketch.point"],
  "data_format": 1,
  "limits": {"fuel": 2000000000, "memory_mib": 64, "deadline_ms": 30000},
  "ui": {"panels": [{"id": "parts", "layout": {"nodes": [{"widget": {"tabs": [{"child": 1, "label": "Parts"}, {"child": 6, "label": "Quick"}, {"child": 13, "label": "Layout"}, {"child": 16, "label": "Settings"}]}}, {"widget": {"split": {"first": 5, "second": 4, "vertical": false}}}, {"widget": {"toolbar": [{"entry": "panel-refresh", "icon": null, "label": "Refresh"}, {"entry": "panel-show", "icon": null, "label": "Select in model"}, {"entry": "panel-delete", "icon": null, "label": "Delete part"}]}}, {"widget": {"table": {"bind": "/parts", "columns": [{"key": "name", "label": "Name", "unit": null}, {"key": "kind", "label": "Part", "unit": null}, {"key": "size", "label": "Size", "unit": null}, {"key": "height", "label": "Height", "unit": null}, {"key": "label", "label": "Label", "unit": null}], "on_edit": null, "on_select": "panel-select", "row_id": "id", "select": "single"}}}, {"widget": {"form": {"bind": "/details", "fields": [{"choices": [], "key": "part", "kind": "text", "label": "Part", "on_change": null}, {"choices": [], "key": "size", "kind": "text", "label": "Size", "on_change": null}, {"choices": [], "key": "height", "kind": "text", "label": "Height", "on_change": null}, {"choices": [], "key": "inside", "kind": "text", "label": "Inside", "on_change": null}, {"choices": [], "key": "compartments", "kind": "text", "label": "Compartments", "on_change": null}, {"choices": [], "key": "scoop", "kind": "text", "label": "Scoop", "on_change": null}, {"choices": [], "key": "label_tab", "kind": "text", "label": "Label tab", "on_change": null}, {"choices": [], "key": "label", "kind": "text", "label": "Label text", "on_change": null}, {"choices": [], "key": "holes", "kind": "text", "label": "Holes", "on_change": null}, {"choices": [], "key": "lip", "kind": "text", "label": "Stacking lip", "on_change": null}]}}}, {"widget": {"group": [2, 3]}}, {"widget": {"group": [7, 8, 9, 10, 11, 12]}}, {"widget": {"text": "One click makes the part beside what is already in the design. Change a bin afterwards with Edit bin."}}, {"widget": {"button": {"entry": "quick-bin-1x1", "icon": null, "label": "Bin 1 x 1 x 6"}}}, {"widget": {"button": {"entry": "quick-bin-scoop", "icon": null, "label": "Bin 2 x 1 x 6, scoop and sticker tab"}}}, {"widget": {"button": {"entry": "quick-bin-4", "icon": null, "label": "Bin 2 x 2 x 6, four compartments"}}}, {"widget": {"button": {"entry": "quick-bin-eco", "icon": null, "label": "Eco bin 3 x 1 x 3"}}}, {"widget": {"button": {"entry": "quick-plate", "icon": null, "label": "Base plate 4 x 4, magnet holes"}}}, {"widget": {"group": [14, 15]}}, {"widget": {"text": "Make a base plate that fits a space that isn't a rectangle: click Remove a cell, then a pocket of a base plate in the model, and it is made again without that cell. Restore all cells: click it, then the plate."}}, {"widget": {"form": {"bind": "/layout", "fields": [{"choices": [], "key": "remove", "kind": "selection", "label": "Remove a cell", "on_change": "layout-remove"}, {"choices": [], "key": "restore", "kind": "selection", "label": "Restore all cells", "on_change": "layout-restore"}, {"choices": [], "key": "status", "kind": "text", "label": "Result", "on_change": null}]}}}, {"widget": {"group": [17, 18]}}, {"widget": {"text": "For the parts the Quick tab makes, kept in this design."}}, {"widget": {"form": {"bind": "/settings", "fields": [{"choices": [], "key": "magnets", "kind": "toggle", "label": "Magnet holes", "on_change": "settings-change"}, {"choices": [], "key": "screws", "kind": "toggle", "label": "Screw holes", "on_change": "settings-change"}, {"choices": [], "key": "lip", "kind": "toggle", "label": "Stacking lip on bins", "on_change": "settings-change"}, {"choices": ["Hollow", "Eco (thin walls, hollow feet)"], "key": "inside", "kind": "choice", "label": "Bins", "on_change": "settings-change"}]}}}], "root": 0}, "title": "Gridfinity", "zones": ["bottom", "right"]}], "ui_version": 1, "workspaces": [{"applies_to": ["part", "assembly"], "builtin_panels": ["browser"], "icon": "pattern_rect", "id": "gridfinity", "name": "Gridfinity", "on_enter": null, "on_exit": null, "panels": [["bottom", ["parts"]]], "ribbon": [{"groups": [{"entries": ["bin", "baseplate", "drawer"], "name": "Make"}, {"entries": ["edit", "panel"], "name": "Change"}], "name": "Gridfinity"}]}]}
 }
}

=== build.sh ===
#!/bin/sh
# Build the plugin package: tests, wasm32 core module, component, zip.
set -e
cd "$(dirname "$0")/plugin"
~/.cargo/bin/cargo test --quiet
RUSTFLAGS="--remap-path-prefix=$HOME=~" ~/.cargo/bin/cargo build --release --target wasm32-unknown-unknown
~/.cargo/bin/wasm-tools component new target/wasm32-unknown-unknown/release/gridfinity.wasm -o ../package/gridfinity/plugin.wasm
cd ../package
rm -f gridfinity-*.zip
VERSION=$(python3 -c "import json;print(json.load(open('gridfinity/plugin.json'))['version'])")
python3 -c "import os, zipfile; z=zipfile.ZipFile('gridfinity-$VERSION.zip','w',zipfile.ZIP_DEFLATED); [z.write('gridfinity/'+f) for f in ['plugin.json','plugin.wasm']+sorted('i/'+i for i in os.listdir('gridfinity/i'))]"
echo "package/gridfinity-$VERSION.zip"

=== plugin/Cargo.toml ===
[package]
name = "gridfinity"
version = "1.7.1"
edition = "2021"
description = "Gridfinity bins and baseplates for SolidCraft"
license = "MIT"
publish = false

[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
wit-bindgen = { version = "0.63", default-features = false, features = ["macros", "realloc"] }
serde_json = "1"

[profile.release]
opt-level = "s"
lto = true
strip = true

=== .gitignore ===
# local working files
NOTES.md
tools/
.venv/
out/
plugin/target/
gen/__pycache__/
package/*.zip
# third-party reference copies (see research/SPEC.md for the sources)
research/*
!research/SPEC.md

=== NOTICE ===
plugin/wit/plugin.wit is the plugin interface (WIT package craft:plugin@0.1.0) published by
SolidCraft, https://github.com/tangency-labs/solidcraft, under the Apache License 2.0. It is
included unchanged so the plugin can be built.

Gridfinity is by Zack Freedman. The dimensions in research/SPEC.md are taken from
gridfinity-rebuilt-openscad by Kenneth Hodson (MIT), https://github.com/kennetek/gridfinity-rebuilt-openscad.
No code from either project is included.

=== solidcraft-workshop.json ===
{
  "schema": 1,
  "id": "gridfinity",
  "name": "Gridfinity",
  "kind": "plugin",
  "version": "1.7.6",
  "licence": "MIT",
  "min_app_version": "0.53.0",
  "summary": "Gridfinity bins (also L, T and U shapes), lids, baseplates and drawer plates split to fit your printer, as editable SolidCraft features.",
  "description": "WORKSHOP.md",
  "category": "generators",
  "tags": [
    "gridfinity",
    "storage",
    "bins",
    "organizer",
    "baseplate",
    "drawer"
  ],
  "permissions": [
    "commands:drawing",
    "commands:inspect",
    "commands:model",
    "commands:parameters",
    "commands:sketch",
    "commands:solid",
    "commands:storage",
    "commands:timeline"
  ],
  "files": [
    {
      "asset": "gridfinity-1.7.6.zip",
      "role": "package"
    },
    {
      "path": "docs/images/workshop-cover.png",
      "role": "image"
    },
    {
      "path": "docs/images/bin-shapes.png",
      "role": "image"
    },
    {
      "path": "docs/images/drawer-pieces.png",
      "role": "image"
    },
    {
      "path": "docs/images/workspace.png",
      "role": "image"
    },
    {
      "path": "docs/images/dialog-bin-shape.png",
      "role": "image"
    }
  ]
}

=== WORKSHOP.md ===
# Gridfinity for SolidCraft

Make [Gridfinity](https://gridfinity.xyz) bins, lids, baseplates and whole drawer layouts in
SolidCraft. Fill in a form and press Run: the result is ordinary SolidCraft features in one folder in
the History bar, one undo step, and it keeps working without the plugin.

## Bins

- Any size from 1 × 1 cells, also 1.5, 2.5 … with a row of half feet for a base plate's half
  cells; height in 7 mm units, with the Gridfinity feet and stacking lip.
- **Shaped bins**: leave cells out for an L, T, U or tetris shape. The walls, lip, inside and lid
  follow the shape.
- Hollow, **eco** (0.8 mm walls and hollow feet, much less filament) or **solid** (to cut your own
  holders into), and any wall thickness from 0.4 to 5 mm.
- Dividers both ways, a **scoop** along the front of each compartment and a **label tab** for a
  sticker or for **printed text**: raised, flush, **engraved**, or **outline** (one layer deep, its own colour in a
  3MF export, for multicolour printing), in any installed font, as its own body.
- **Compartments of their own sizes**, drawn with letters (`AAB/CDB`), each with its own scoop,
  label and depth on a raised floor.
- **Label icons**: a screw (socket, button, countersunk, grub, wood), bolt, nut (hex, lock, square),
  washer or heat-set insert before the text, for every label or one per label: `[nut] M3`.
- **Lids**: flat, or stackable with a baseplate grid on top so the next bin locks onto it.
- Magnet holes (size of your choice) and screw holes, fillers that reach over a baseplate's filler,
  the real outside size in the name and under Height in the form, and a **clearance** of your
  choice for a looser or tighter fit.
- **Edit bin**: click a bin and the form fills in with its settings; change what you want.
- Every part is a component of its own, with optional **joint origins** under each foot and in
  each pocket, to put a whole drawer together before printing.
- New parts go on a free spot beside what is already in the design.

## Baseplates and drawers

- Baseplates with a solid, **skeletonized** (less plastic) or open bottom, magnet and screw holes,
  fillers, half cells in the leftover space and cells left out for spaces that aren't rectangles.
- **Drawer plates**: give the inside of the drawer (or click its floor) and the size of your print
  bed. The plate is split into pieces that fit, joined with dovetail tabs (or cut straight, with
  the tabs turned off), and comes with a drawing of the layout.
- Full 42 mm grid, half grid (21 mm) or a custom cell size.

## In SolidCraft

- Buttons in the ribbon and a **Gridfinity workspace** of its own.
- The **Gridfinity panel** lists the parts in the design (select or delete one from there), makes
  common parts in one click and leaves cells out of a plate by clicking them.
- Live preview while you fill in the form (without the holes, so it keeps up).
- Every size the form allows is built in one run; big parts take a while and can be cancelled.

Needs SolidCraft 0.53.0 or newer. Older SolidCraft versions: see the releases on GitHub.

Source, documentation and issues: https://github.com/tharje/gridfinity-solidcraft

=== README.md ===
# Gridfinity for SolidCraft

A [SolidCraft](https://github.com/tangency-labs/solidcraft) plugin that makes
[Gridfinity](https://gridfinity.xyz) bins and baseplates, including baseplates that fill a drawer and
are split to fit your printer. The result is ordinary SolidCraft features:
one undo step, editable afterwards, and they keep working without the plugin.

![Bins on a baseplate: an L-shaped bin with label text, a two-compartment bin, an eco bin and a bin with its stackable lid](docs/images/workshop-cover.png)

| Underside: feet with magnet and screw holes | 4×3 baseplate with magnet holes |
|---|---|
| ![Bin underside](docs/images/bin-3x2x6-bottom.png) | ![Baseplate](docs/images/baseplate-4x3.png) |

- **bin**: width × depth cells, height in units (7 mm), Gridfinity feet, 0.95 mm walls,
  stacking lip, optional magnet holes (6.5 × 2.4 mm, or the size you set), screw holes (3 mm) and dividers.
  The dividers are spaced so the compartments, and their label tabs, look the same width from
  above: the stacking lip reaches in over the side walls, so the outer compartments are a little
  wider at the floor (#14).
  Full grid (42 mm cells) or **half grid** (21 mm cells: four feet fit one baseplate pocket; magnet
  holes sit on the same spots as a full-grid baseplate's magnets), or a **custom cell size**.
- **Custom grid** (`grid`: "Custom (sizes below)"): your own cell size from 15 to 100 mm, set
  separately along X and Y (`custom_size_x`, `custom_size_y`), so bins and baseplates divide evenly
  into a drawer or organizer. Parts with the same custom size fit each other, but not standard
  Gridfinity. Magnet and screw holes sit 8 mm in from the cell edges, or one in the middle of cells
  under 29 mm.
- **Scoop and label tab**: a rounded floor along the front wall of each compartment
  (`inside_scoop`), so small parts slide out, and a shelf along the back wall at the top
  (`inside_label_tab`) for a label. Label tab is None, For sticker or Printed text (see Label
  text below). Scoop is None, Auto or Custom: Auto sizes it to the
  compartment (the smallest of the height inside, the depth / 2.5 and 18 mm), Custom uses
  `inside_scoop_radius`. The label tab is 12 mm wide (front to back) unless you set
  `inside_label_tab_width` (5–30 mm), for example to a little more than your label tape. Its
  underside slopes at 45° to the back wall; in a bin too low for that it slopes to the floor and
  the tab stands on a block, so a low bin gets the full width too. Scoop radius and Label tab width
  only show when they are used. Both follow the dividers. With a stacking lip, the lip would hang over the scoop and over the back
  of a sticker, so there the front wall (with a scoop) and the back wall (with a tab For sticker)
  are made 2.6 mm thick, flush with the lip. The side walls, and the back wall behind printed text,
  stay as they are: a 1×2×4 bin with a scoop and a tab for a sticker takes 33.6 cm³ instead of
  31.0 (38.3 with all walls at 2.6 mm).
- **Components and joint origins**: every part is a component of its own, named like it, with its
  bodies (a bin's label and lid too) inside, so it moves as one and a bill of materials counts it.
  It is made inside the component that is active, which is active again afterwards. Bins can be
  moved; plates are grounded. With **Joint origins** (`joint_origins`, off by default) a bin has
  one at the bottom middle of each foot (`<bin> foot 1-1`, ...) and a base plate or drawer plate one
  at the bottom of each pocket (`<plate> pocket 2-1`, `<drawer> piece 2 pocket 1-1`, ...): a
  rigid joint between a foot and a pocket seats the bin in it, so a whole drawer can be put
  together in SolidCraft before printing. Edit bin and Delete part replace or remove the
  component, so joints made to it go with it. Parts made by older versions stay as they were.
- **Placement** (`placement`, bins and base plates): with Position X and Y left at 0, a new part
  goes on the free spot nearest the origin, on the 42 mm grid, clear of what is already in the
  design, so parts made one after the other stand side by side instead of in each other
  ([picture](docs/images/placement-free-spot.png)). A position you give is kept, and
  "At the position" always uses it, 0 included. Edit bin keeps a bin where it is.
- **Half sizes** (42 mm grid): tick **Plus a half cell across X** or **across Y** under Width and
  Depth (which step with the up/down arrows) for a half more, 1.5, 2.5 and so on; a script may
  also give `width` 1.5 directly. The bin stands on full feet where they fit and a row of half feet (21 × 42 mm) along the
  right or the back, with a 21 × 21 mm foot in the corner when both are half, so it fills a base
  plate's half cells (checked: no overlap at rest on a plate with half cells). Magnet and screw
  holes, eco feet, dividers, scoops, labels and a flat lid work as on any bin; cells left out and a
  stackable lid need whole cells. Edit bin shows and changes the halves too. Seen from below:
  [2.5 × 1.5 eco bin](docs/images/bin-half-sizes-bottom.png).
- **Clearance** (`clearance`, 0.05–0.5 mm, 0.25 by default as in the spec): the room a bin leaves on
  each side, to its neighbours and the base plate's pockets. More gives a looser fit (for a printer
  that prints a little wide), less a tighter one; the walls, the feet, the stacking lip and a lid
  follow it, and the size in the name shows it (a 2 × 1 bin with 0.35: 83.3 x 41.3 mm).
- **Edit bin**: click a bin, and the dialog shows its settings to change (see [Edit bin](#edit-bin)).
- **Lids** (`lid`: "None", "Flat" or "Stackable"): a lid made beside the bin, ready to print. Its
  plug is shaped like the inside of the stacking lip, a little smaller (`lid_fit`, 0.15 mm on each
  side by default, where a stacked bin has 0.25), so it sits in the lip and stays on by friction;
  less holds tighter, more comes off easier. Its plate rests on top of the lip. A flat lid lies
  plate down with its plug hollow, a 1.6 mm ring (a 2×1 lid takes 9.3 cm³). A stackable lid has a
  baseplate's grid on top, a pocket over each cell, so other bins stand on it in place; the
  pockets stop 0.6 mm below a baseplate's top, so the lid's edge keeps a 0.4 mm wall. It stands on
  its plug, which is solid so it prints without supports (a 3×2 lid takes 67.9 cm³). A lid needs
  the bin's stacking lip.

  ![A bin with a stackable lid, and a smaller one with a flat lid](docs/images/bin-lids.png)
- **Layout sheet** (SolidCraft 0.46.2): a drawer baseplate comes with a drawing of its pieces, each
  numbered and with its size, to print or export (see the drawer baseplate below).
- **Label text** (`inside_label_text`): text on the label tabs, one label per compartment
  separated by `;` (back row first, left to right; `M3x6; M3x8;; Washers` leaves the third one
  empty). It is a body of its own, so you can print it in another filament: in the slicer, give the
  label body its own filament. It either stands up from the tab or is sunk into it with its top
  flush with the tab, for a flat two-colour label (`inside_label_text_style`: "Raised" or "Flush
  (inlaid)"), by `inside_label_text_height` (0.4 mm by default, so one or two layers). The size
  (`inside_label_text_size`, capital height) is picked to fit the tab unless you set it, and
  `inside_label_text_font` takes any installed font (empty: SolidCraft's built-in one). The text
  fields only show, and are only used, with Label tab "Printed text".
  Each label becomes a **text parameter** (`Label_1`, `Label_2`, …, `Bin2_Label_1` for the next
  bin): change it in **Parameters** and the label follows, without running the plugin again. The
  size stays as it was fitted, so keep a new label about as long. The label's extrude shows a
  warning that its letters don't touch the label body: that is expected, they are kept as one body
  on purpose.
- **Compartments of their own sizes** (`compartments`, "Compartments (layout)"): draw the
  compartments with letters, a row at a time from the back, rows separated by `/`. The same letter
  is one compartment and must be a rectangle: `AAB/CDB` is a wide A and a tall B at the back, and C
  and D in front of A. Dividers go only between different compartments, each compartment gets its
  own scoop along its front and label tab along its back, as wide as it is, and the labels follow
  the compartments in reading order (A, B, C, D). Leave Dividers across X and Y at 0.
  **Compartment depths** (`compartment_depths`): `C 15, D 10` makes C 15 mm and D 10 mm deep below
  the top of the inside, on a raised floor (the scoop follows it). Without drawn compartments, name
  them 1, 2, … in reading order. Edit bin shows both and changes them (`-` goes back to dividers or
  to full depth).

  | AAB/CDB with C 15 mm deep, and ABC/ADC/EEE with B 10 and D 20 mm deep | From above |
  |---|---|
  | ![Compartments](docs/images/bin-compartments.png) | ![Compartments from above](docs/images/bin-compartments-top.png) |
- **Label icons** (`inside_label_icon`): a screw, nut, washer or insert before the label's text,
  as tall as its capitals and part of the label body. Pick one for every label in the form, or
  start a label with its own: `[nut] M3; [socket] M3x10; [washer] M3`, and `[none]` for a label
  without. The icons: socket head, button head, countersunk, grub and wood (self-tapping) screws,
  hex bolt, hex nut, lock nut, square nut, washer and heat-set insert (`[socket]`, `[button]`,
  `[countersunk]`, `[grub]`, `[wood]`, `[bolt]`, `[nut]`, `[locknut]`, `[square]`, `[washer]`,
  `[insert]`). Screws, bolts and inserts are drawn from the side, head on the left; nuts and
  washers from above. A label can be an icon alone (`[washer]`). Edit bin keeps each label's icon
  when you change the text in Parameters.
- **Engraved labels** (`inside_label_text_style`: "Engraved (cut into the tab)"): the text and icons
  are cut into the tab, as deep as the label text height, with no body of their own: one part in
  one filament ([picture](docs/images/bin-label-engraved.png)).
- **Outline labels** (`inside_label_text_style`: "Outline (one layer, multicolour)"): the text and
  icon are sunk into the tab one 0.2 mm layer deep, their top flush with it, so the slicer prints
  them as the tab's top layer in another filament. The label body has a colour of its own (white),
  which a **3MF export** keeps, so the slicer sees it as a part of its own colour.

  | Every icon | Outline labels and a raised one, from above |
  |---|---|
  | ![Label icons](docs/images/bin-label-icons.png) | ![Label icons from above](docs/images/bin-label-icons-top.png) |
- **Height as a parameter**: every bin gets a `Height_units` parameter (`Bin2_Height_units` for
  the next bin, and so on). Change it in **Parameters** and the bin grows or shrinks with its walls,
  lip, dividers, fill and labels, without running the plugin again. Scoops and label tabs keep the
  size they were made with, and the body keeps its name.
- **Solid bins** (`inside`: "Solid (for custom cutouts)"): filled to the top of the walls with the
  stacking lip around, so you can sketch on the flat top and cut holders for your own tools
  ([example](examples/solid-holder.json)). Set a **fill height** (`inside_fill_height`, mm from the
  bottom of the bin) to stop the fill lower: above it the bin is hollow with walls and lip, so a bin
  stacked on top clears what sits in your cutouts.
- **Eco bins** (`inside`: "Eco (thin walls, hollow feet)"): 0.8 mm walls and floor and hollow
  feet (a 0.8 mm shell, open into the bin), for much less filament and print time: a 1×1×3 bin takes
  5.3 cm³ instead of 12.8. Dividers, scoops, label tabs and magnet holes work as in other bins;
  under dividers and scoops the feet stay solid, so they stand on something, and with magnet holes
  the hollow starts above them. No screw holes. Like the eco bins of the
  [FreeCAD Gridfinity Workbench](https://github.com/Stu142/FreeCAD-Gridfinity-Workbench).
- **Filler on bins** (`filler_left`, `filler_right`, `filler_front`, `filler_back`, in mm): the
  wall moves out on that side, so a bin at the edge of a baseplate reaches over the baseplate's
  filler instead of leaving it empty. The feet stay on the grid; the part outside it has a flat
  bottom that rests on the filler. The lip, the inside, dividers, scoops and label tabs grow with
  the bin, and a solid bin stays solid. **Position** is the corner of the bin with its filler, as
  on the baseplate: give a bin the baseplate's filler on the sides it shares, at the same corner,
  and it sits on the grid. The flat bottom is 4.75 mm above the print bed, so a wide filler needs
  support (support on build plate only).
- **Shaped bins** (`leave_out`, "Leave out cells"): an L, T, U, S or other shape. Make the bin as
  wide and deep as the whole shape and list the cells to leave out, column-row from 1 at the front
  left, e.g. `2-2` for an L of 2 × 2 cells. The walls, the stacking lip, the inside and a lid follow
  the cells that are left: outer corners are rounded like the feet, inner corners a little
  (0.25 mm outside), and there are no feet under the cells left out. Dividers, scoops and label tabs
  are laid out over the whole width and depth and stop at the walls, so a compartment may be cut off
  by the shape; label text over a cell left out is refused (leave that label empty with `;;`). The
  cells left must hang together along their sides, with no hole in the middle, and a shaped bin has
  no filler. **Edit bin** shows and changes the cells (`-` leaves none out).

  | L, T, S and U | An L with dividers, label text and its stackable lid |
  |---|---|
  | ![Shaped bins](docs/images/bin-shapes.png) | ![An L-shaped bin](docs/images/bin-shape-l.png) |

  ![The bin form with Leave out cells](docs/images/dialog-bin-shape.png)
- **Wall thickness** (`inside_wall`, 0.4–5 mm; 0: the standard 0.95 mm, or 0.8 mm on eco bins):
  thicker or thinner walls. They grow inward, so the outside, the feet and the stacking lip stay
  the same, and the inside, dividers, scoops and label tabs move in with them. A wall thicker than
  the lip (2.6 mm) gets a flat ledge under the lip instead of the slope; on eco bins the feet stay
  solid under a thick wall.
- **Real size in the name**: a bin without a body name of its own is named with its outside size,
  e.g. "Gridfinity bin 2x1x3 (83.5 x 41.5 x 25.1 mm)": the cells less the 0.5 mm gap, with filler,
  and the height with the stacking lip. If you change `Height_units` in Parameters afterwards, the
  name keeps the height it was made with.
- **baseplate**: width × depth pockets with the Gridfinity profile, full, half or custom grid, a solid
  bottom (optional magnet and screw holes), a **skeletonized** bottom or an **open frame** (no bottom,
  the lightest). Skeletonized, as gridfinity-rebuilt's plates: under each pocket the floor is cut away
  in a cross, leaving a pad round each magnet and screw hole (it needs holes, and the 42 mm grid or a
  custom size of 42 mm or more). A 3 × 2 plate with magnet holes takes 22.4 cm³ instead of 38.0;
  drawer plates take it too (seen from below:
  [picture](docs/images/baseplate-skeleton.png)). Add **filler** on any side
  (`filler_left`, `filler_right`, `filler_front`, `filler_back`, in mm) to fill out a drawer
  without the drawer settings. Where 21 mm or more of filler fits, it gets **half cells** next to the
  cells: pockets half a cell wide and as long as the cells (21 × 42 mm beside them, 42 × 21 mm in
  front and behind, 21 × 21 mm in the corners), for half-width bins and half-grid 1 × 2 bins. Only
  the rest is solid; set **Leftover space** (`leftover`) to "Solid" for solid filler only. Half cells are made
  on the 42 and 21 mm grids, not on a custom one, and have no magnet or screw holes.
- **Leave out cells** (`leave_out`): a base plate that isn't a rectangle, to fit round a corner
  or an obstacle. List the cells to leave empty as column-row, counted from 1 at the front left,
  such as `1-3, 2-3, 4-1`, or click them in the model with the panel's **Layout** tab (below). Where
  a cell is left out, the plate ends just as at its outer edge, since a Gridfinity cell's edge is
  the plate's edge. The corners it leaves are rounded like the plate's own (4 mm): outer corners
  are cut round, and inner corners are filled in round (#2, thanks to kinghat). Cells that only
  meet at a corner become separate bodies. A drawer plate keeps its corners square, to fit its
  drawer.

  | The base plate form with Leave out cells | The plate it makes (back), and one with cells clicked away |
  |---|---|
  | ![Leave out cells in the form](docs/images/dialog-baseplate-leave-out.png) | ![Base plates with cells left out](docs/images/panel-layout.png) |

- **Magnet hole size** (`magnet_diameter`, `magnet_depth`): 6.5 × 2.4 mm by default, for 6 × 2 mm
  magnets. Magnets sold as 6 × 2 mm often come a little bigger or smaller, so bins, baseplates and
  drawer baseplates let you set the hole from 3.5 to 8 mm across and 1 to 4 mm deep (#17, thanks to
  JoeJambo). A deeper hole makes a baseplate's floor as much thicker, and an eco bin's hollow feet
  start higher. **Edit bin** changes them too (0 keeps the bin's).
- **Screw holes** (`holes_screw`) on a baseplate or drawer baseplate go where the magnet holes go,
  with or without magnets: an M3 hole (3.4 mm) through the floor, countersunk 90° from the underside
  (6.8 mm) for a flat-head screw (ISO 10642) that sits flush. The screw goes up into a bin's screw
  hole (3 mm, 6 mm deep) and holds it down. The floor is 3.05 mm with screw holes (use M3 × 8), and
  4.75 mm with magnet and screw holes (M3 × 10): the countersink sits under the magnet hole, with
  0.6 mm between them for the magnet to rest on. Put a magnet or a screw in each spot.

  | 2×2 baseplate from below, magnet and screw holes | Section through a row of holes |
  |---|---|
  | ![Screw holes from below](docs/images/baseplate-screw-holes.png) | ![Section through the holes](docs/images/baseplate-screw-section.png) |
- **drawer baseplate**: enter the inside size of a drawer and the size of your printer's bed. It
  fits as many cells as the drawer takes, fills the space left over with filler (split evenly or
  all on one side): a row of half cells where 21 mm or more is left over (on the side you choose,
  for Even on the right and at the back), the rest solid. Then it cuts the plate along the grid lines into pieces that fit the printer, as
  evenly as it can. The pieces lock together with dovetail tabs (0.15 mm round each tab;
  **Dovetail fit**, `dovetail_fit` 0.05–0.3 mm, for a looser or tighter fit), which
  sit low in the wall between pockets so they don't show; the piece with the sockets goes on from
  above. Tabs and sockets lean in towards the top (0.67 mm over the tab's height), so a tab that
  comes down a little off finds its socket by itself instead of bending its edge. **Dovetail tabs**
  (`dovetails`, on by default) turns this off: pieces are cut straight along the grid, with no
  lock, for printers that cannot print the tabs cleanly.

  It runs as a long job (SolidCraft 0.48): it may take up to ten minutes, shows its progress at
  the bottom right of the view, and its red X cancels it and leaves the design as it was. So a big
  drawer is built in one go: 600 × 500 mm with magnet holes (9 pieces) takes about a minute.
  Pieces that are the same, as in the middle of a big drawer, are built once and copied: 1000 × 1000 mm
  with magnet holes (25 pieces, 9 different) takes about 80 s instead of 165. Like any
  long job its form has no preview. **Piece** builds just one piece, to make one again.

  ![A drawer baseplate being built, with its progress at the bottom right](docs/images/drawer-job-progress.png)

  With SolidCraft 0.44 or newer you can instead click the drawer's floor in your design
  (**Drawer floor**, `floor`). The plate then gets the floor's size less 0.5 mm, centred, sits on
  the floor, and its pieces lie together as they will in the drawer (otherwise they are laid out
  10 mm apart). Width, depth and position are not used then. The floor must be flat and face up.

  A floor that isn't a rectangle (an L or a U, a cut-off or rounded corner, a hole for a pipe)
  works too: every cell that isn't wholly on the
  floor, 0.25 mm in from its edges, is left out (**Leave out cells**, `leave_out`, which you can
  also fill in yourself), and a piece with no cells left isn't made. Beside the cells kept, the
  floor left over in a cell left out is filled up to 0.25 mm from its edge, as the plate's own
  filler is: with half cells where 21 mm or more fits (42 mm grid, Leftover space Half cells), the
  rest solid. A cell (or half cell) up to 0.3 mm short of that is kept, and the plate's edge there
  is cut back to 0.25 mm from the floor's: two half cells never stand where a whole cell fits. The
  plate's own filler along its outer edges is checked the same way, a cell's length at a time, so
  it stops short of a rounded corner. What is made is rectangles, so along a slanted or curved edge
  the plate steps, and some floor shows. The floor's outline is kept with the plate's settings (`floor_outline`).

  ![A drawer plate on a U-shaped floor](docs/images/drawer-u-floor.png)

  The plate stops at the walls, also when they are bodies of their own standing on a bigger floor
  (like *up to next*): from the middle of the floor it looks in each of the four directions for
  the nearest upright face that rises at least 10 mm above the floor, in any body. With no wall
  that way it goes to the floor's edge. A floor that isn't a rectangle is filled to the rectangle
  around it.

  **Layout sheet** (SolidCraft 0.46.2, `layout_sheet`, on by default): the drawer baseplate also makes
  a drawing, an A3 sheet with the pieces seen from above, each with its number and its size, so
  you know which piece goes where when you lay them in the drawer. Open it in the **Drawing**
  workspace to print it, or export it as SVG or PNG. For a drawer built a piece at a time, the
  sheet comes with the last piece.

  ![The layout sheet of a 400 × 300 mm drawer in 4 pieces](docs/images/layout-sheet.png)

  ![A drawer plate made by clicking the drawer's floor](docs/images/drawer-floor.png)

![Solid bin with custom cutouts](docs/images/solid-bin-cutouts.png)

| Half-grid 2×2 bin, underside | Open-frame baseplate |
|---|---|
| ![Half-grid bin](docs/images/half-bin-bottom.png) | ![Open baseplate](docs/images/baseplate-open.png) |

| Custom 40 × 25 mm cells: 2×1 bin | Custom 40 × 25 mm cells: 2×2 baseplate |
|---|---|
| ![Custom bin](docs/images/custom-bin.png) | ![Custom baseplate](docs/images/custom-baseplate.png) |

| 2×2×6 bin with dividers, 12 mm scoops and label tabs | Cut through: scoop at the front, label tab at the back |
|---|---|
| ![Scoop and label tab](docs/images/bin-scoop-label.png) | ![Section](docs/images/bin-scoop-section.png) |

| Eco 2×2×4 bin with a divider, scoops and label tabs | Cut through: hollow feet, solid under the scoop |
|---|---|
| ![Eco bin](docs/images/bin-eco.png) | ![Eco section](docs/images/bin-eco-section.png) |

| Bins with filler on a 3×3 baseplate with 12 mm filler all round (baseplate green) | Cut through the left edge: the foot in its pocket, the bin over the filler |
|---|---|
| ![Bins with filler](docs/images/bin-filler.png) | ![Filler section](docs/images/bin-filler-section.png) |

| Cut through three bins, from left to right with 0.4, 4 and 2 mm walls (the last with a divider, scoops and label tabs): the outside and the lip are the same |
|---|
| ![Wall thickness](docs/images/bin-wall-section.png) |

| Label text, raised (the text is its own body, shown red) | Label text, flush (inlaid) |
|---|---|
| ![Label text](docs/images/bin-label-text.png) | ![Flush label text](docs/images/bin-label-flush.png) |

| A 3-unit bin… | …set to 6 units in Parameters |
|---|---|
| ![3 units](docs/images/height-3.png) | ![6 units](docs/images/height-6.png) |

| The labels in Parameters | Label text in DejaVu Serif |
|---|---|
| ![Parameters](docs/images/label-parameters.png) | ![Font](docs/images/bin-label-font.png) |

![Label text fields](docs/images/dialog-label-text.png)

| Solid 3×2×6 bin filled to 20 mm, with cutouts | Cut through: solid fill below, open above |
|---|---|
| ![Fill height](docs/images/bin-fill-height.png) | ![Section](docs/images/bin-fill-height-section.png) |

| 4×3 baseplate with solid filler (Leftover space: Solid): 12 mm left and right, 25 mm at the back | The baseplate form with the filler fields |
|---|---|
| ![Baseplate with filler](docs/images/baseplate-filler.png) | ![Filler fields](docs/images/dialog-filler.png) |

| A 400 × 300 mm drawer on a 256 mm printer: four pieces, half cells along the right edge | Dovetails between two pieces, from above and below |
|---|---|
| ![Drawer baseplate](docs/images/drawer-400x300.png) | ![Tabs](docs/images/drawer-tabs.png) ![Sockets](docs/images/drawer-tabs-under.png) |

| 4×3 baseplate with magnet holes, 25 mm filler on the left and 30 mm in front: half cells |
|---|
| ![Half cells in the filler](docs/images/baseplate-half-cells.png) |

Dimensions follow the Gridfinity spec as implemented in gridfinity-rebuilt-openscad
([research/SPEC.md](research/SPEC.md)). Every shape was checked by exporting STL from SolidCraft and
measuring its cross-sections. Not yet printed: please report how it fits.

> Status: 1.7.6. Needs SolidCraft 0.53.0 or newer: the panel's Select and Delete buttons act on the
> row picked in its table, which 0.53 sends, and 0.53 keeps the panel's own buttons out of the
> Plugins group. For SolidCraft 0.52 use [1.7.2](../../releases/tag/v1.7.2); for 0.50 or 0.51,
> [1.7.1](../../releases/tag/v1.7.1); for 0.49.1, [1.7.0](../../releases/tag/v1.7.0).
> Tested with SolidCraft 0.53.0 through scripts/`solidcraft-cli` and in the desktop app's
> plugin dialog. SolidCraft's plugin runtime is itself experimental, so other versions may refuse the
> package. For SolidCraft 0.46.2 or 0.47, use [Gridfinity 1.5.0](../../releases/tag/v1.5.0); for 0.45, use
> [Gridfinity 1.4.1](../../releases/tag/v1.4.1); for 0.43 or 0.44,
> [Gridfinity 1.3.1](../../releases/tag/v1.3.1).

## Install
Download `gridfinity-1.7.6.zip` from the [latest release](../../releases/latest), then in SolidCraft:
**Plugins › Install plugin…** (or **Preferences › Plugins**) and pick the zip. From a script:

```json
{"commands": [{"command": "plugin.install", "params": {"path": "gridfinity-1.7.6.zip"}}]}
```

Add `"replace": true` to update an installed version. You can also unpack the zip into
`~/.local/share/solidcraft/plugins/` (Linux), `%LOCALAPPDATA%/SolidCraft/plugins` (Windows) or
`~/Library/Application Support/SolidCraft/plugins` (macOS).

## Use it in SolidCraft
Press **Bin**, **Base plate**, **Drawer plate** or **Edit bin** in the Plugins part of the Model ribbon
(SolidCraft 0.44), or open **Plugins › Gridfinity › Gridfinity bin…**, **Gridfinity baseplate…** or
**Gridfinity drawer baseplate…**. Fill in the form and press **Run**. Open a design first: from
the start page the form opens behind it (press Esc to see it). The result is ordinary features in
the History bar, in one folder named like the body (open the folder to edit a single step).

![The plugin's buttons in the ribbon](docs/images/ribbon.png)

![The bin's folder in the History bar](docs/images/timeline-folder.png)

| Plugins menu | The bin form |
|---|---|
| ![Plugins menu](docs/images/plugins-menu.png) | ![Bin dialog](docs/images/dialog-bin.png) |

![A bin on a custom 40 × 25 mm grid in SolidCraft after Run](docs/images/gui-custom-bin.png)

The bin form shows under **Height** how big the bin comes out, outside and with the stacking lip
("Outside: 83.5 x 41.5 x 25.1 mm"), and it follows the fields as you change them. If the settings
can't be made, it says why there instead.

The form's live preview leaves out the magnet and screw holes, which are under the part and take
the longest to build, so it keeps up while you change the fields; **Run** makes them as asked.

### The Gridfinity workspace
Gridfinity has a workspace of its own beside Design and Render (pick it in the workspace switcher
at the top left; after installing or updating the plugin, restart SolidCraft first). Its ribbon
has one **Gridfinity** tab with the bin, base plate and drawer plate, Edit bin and the panel, and the
[Gridfinity panel](#the-gridfinity-panel) sits along the bottom, with the Browser on the left. The
other workspaces keep their buttons as before.

| The Gridfinity workspace | The bin form with its size under Height |
|---|---|
| ![Gridfinity workspace](docs/images/workspace.png) | ![Bin form with the outside size](docs/images/dialog-bin-size.png) |

### Edit bin
**Edit bin** changes a bin the plugin made. Press it and click the bin: the fields fill in with the
bin's own size and settings, so change only what should change. A field you have changed is not
filled in again. In a script, a field left out or at **Keep** (0 or -1 for numbers) keeps the bin's own value. Run
removes the old bin (its folder in the History bar and its parameters) and makes it again in the same
place, with the same name, or the new automatic name with the new size. A height or label text
changed in **Parameters** since is kept too. Label text: leave it empty to keep the texts, or type
`-` to remove them. The label text's style (raised or flush, for a label in two colours), size,
height and font can be changed too; for the font, `-` goes back to SolidCraft's built-in one. If the new settings don't work (two labels for one compartment), nothing is
removed. It works on bins made with Gridfinity 1.4 or newer; an older bin has no settings stored, so
make it again with **Bin**. Features you added to the bin afterwards (a fillet, a move) used the old
bin, so they fail after an edit.

| Edit bin, filled in with the picked bin's settings | A bin made one cell wider with Edit bin |
|---|---|
| ![Edit bin dialog](docs/images/dialog-edit.png) | ![The edited bin](docs/images/gui-edit.png) |

In SolidCraft 0.45 the assistant chat and MCP clients see the plugin's entries as tools
(`gridfinity.bin`, `gridfinity.baseplate`, `gridfinity.drawer`, `gridfinity.edit`), so you can ask
for "a Gridfinity bin 3 × 2 with magnet holes"; the assistant asks before each run.

| The drawer baseplate form | Its four pieces in SolidCraft |
|---|---|
| ![Drawer dialog](docs/images/dialog-drawer.png) | ![Drawer pieces](docs/images/gui-drawer.png) |

### Limits
SolidCraft gives a plugin run 256 commands. The plugin makes one cell and copies it, so the number
of commands stays small at any size. Since SolidCraft 0.51 the time SolidCraft itself spends
(joining the cells, most of it) no longer counts against the plugin's 30 seconds, so every size the
form allows is built in one run, up to 12 × 12 cells of 42 mm (504 mm a side). Big parts take a
while: on a 4-core desktop a 10 × 10 bin takes about 32 s, 8 × 8 with magnet holes 28 s, an 8 × 8 eco
bin 49 s, a 12 × 12 baseplate with magnet holes a minute and 10 × 10 with screw holes four and a
half. The run shows at the bottom right of the view, and its red X cancels it and leaves the design
as it was. Label text is slow too, about half a second a letter.

The drawer baseplate is a long job and is split into pieces that fit the printer, so a drawer of
any size is built in one run (800 × 600 mm, 12 pieces: about a minute). To build it a piece at a
time instead, set **Piece** to 1, 2, … (numbered along X, then Y) and run once for each. Pieces
built separately land where they would have with the others.

### The Gridfinity panel
SolidCraft 0.48 lets a plugin dock a panel. Press **Panel** in the ribbon (or open **Plugins ›
Gridfinity › Gridfinity panel…**) and **Run**; it docks at the bottom of the window, with four tabs:

- **Parts**: every part the plugin made in the design and still there, with its size, height and
  label. Click a row for all its settings. **Select in model** selects the part's bodies (a bin's
  label and lid, a drawer's pieces too); **Delete part** removes the part with its timeline folder,
  parameters and stored settings, in one undo step. **Refresh** reads the design again after a
  change.
- **Quick**: one click makes a common part beside what is already in the design: a 1 × 1 × 6 bin,
  a 2 × 1 × 6 bin with a scoop and a sticker tab, a 2 × 2 × 6 bin in four compartments, an eco bin
  3 × 1 × 3 and a 4 × 4 base plate.
- **Layout**: click **Remove a cell**, then a pocket of a base plate in the model, and the plate is
  made again without that cell (one undo step each). **Restore all cells**, then the plate, makes
  it whole again.
- **Settings**: magnet and screw holes, the stacking lip and hollow or eco bins for the Quick parts,
  kept in the design.

| Parts | Layout: two cells clicked away |
|---|---|
| ![The panel's Parts tab](docs/images/panel-parts.png) | ![A base plate with two cells left out](docs/images/panel-layout.png) |

| Quick | Settings |
|---|---|
| ![The panel's Quick tab](docs/images/panel-quick.png) | ![The panel's Settings tab](docs/images/panel-settings.png) |

A panel can't open the plugin's own forms or tell its buttons which row is picked yet, so a bin is
still changed with **Edit bin** in the ribbon
([SolidCraft #21538](https://github.com/tangency-labs/solidcraft/issues/21538)).

## Run from a script
SolidCraft runs plugin code only when you ask: inspect the package to get its approval hash, then
run an entry with that hash ([examples/](examples/)).

```json
{"commands": [{"command": "plugin.inspect", "params": {"path": "/path/to/plugins/gridfinity"}}]}
```
```json
{"commands": [{"command": "plugin.run", "params": {
  "path": "/path/to/plugins/gridfinity", "approval": "<hash from plugin.inspect>", "entry": "bin",
  "params": {"width": 2, "depth": 1, "height": 3, "holes_magnet": true, "dividers_x": 1}}}]}
```
`solidcraft-cli run bin.json --out bin.stl` builds it and exports an STL.

| Entry | Parameters (default) |
|---|---|
| `bin` | `grid` "42 mm (full)" / "21 mm (half)" / "Custom (sizes below)", `custom_size_x`, `custom_size_y` 15–100 mm (42, Custom only), `width` up to 504 mm and 24 cells (1; on the 42 mm grid also 1.5, 2.5 …), `depth` (1), `height` 2–20 units (3), `inside` "Hollow" / "Eco (thin walls, hollow feet)" / "Solid (for custom cutouts)", `dividers_x` 0–10 (0), `dividers_y` 0–10 (0), `holes_magnet` (false), `magnet_diameter` 3.5–8 mm (6.5), `magnet_depth` 1–4 mm (2.4), `holes_screw` (false), `inside_scoop` "None" / "Auto" / "Custom" (None), `inside_scoop_radius` 1–40 mm (10, Custom only), `inside_label_tab` "None" / "For sticker" / "Printed text" (None; `true` and `false` from before still work in saved bins), `inside_label_tab_width` 5–30 mm (12, with a tab only), `inside_label_text` (labels separated by `;`), `inside_label_text_size` 0–20 mm (0: fit), `inside_label_text_height` 0.1–3 mm (0.4), `inside_label_text_style` "Raised" / "Flush (inlaid)" / "Engraved (cut into the tab)" / "Outline (one layer, multicolour)", `inside_label_text_font` (installed font, empty: built-in), `inside_fill_height` mm (0: to the top; solid bins, from 6 mm to 1 mm under the inside top), `inside_wall` 0.4–5 mm (0: standard), `filler_left`, `filler_right`, `filler_front`, `filler_back` 0–200 mm (0), `joint_origins` (false), `placement` "Free spot" / "At the position", `position_x`, `position_y` mm (0, the corner of the bin with its filler), `stacking_lip` (true), `lid` "None" / "Flat" / "Stackable" (None; needs the stacking lip), `lid_fit` 0–0.5 mm (0.15), `clearance` 0.05–0.5 mm (0.25), `title` (body name; empty: automatic, with the real size) |
| `baseplate` | `grid`, `custom_size_x`, `custom_size_y`, `width` (3), `depth` (3), `bottom` "Solid" / "Skeletonized (less plastic)" / "Open (frame only)", `holes_magnet` (false, solid or skeletonized only), `magnet_diameter`, `magnet_depth` (as on `bin`), `holes_screw` (false, solid or skeletonized only), `filler_left`, `filler_right`, `filler_front`, `filler_back` 0–200 mm (0), `leftover` "Half cells" / "Solid", `leave_out` ("", cells as column-row, e.g. "1-3, 4-1"), `joint_origins` (false), `placement` "Free spot" / "At the position", `position_x`, `position_y` mm (0, the corner of the plate with its filler), `title` |
| `edit` | `bin` (one picked body: `[{"type": "body", "name": "<bin's name>"}]`), and what to change: `cells_x` (width), `cells_y` (depth), `height` (0: keep; `width` and `depth` work too), `dividers_x`, `dividers_y` (-1: keep), `inside_scoop` ("Keep" / "None" / "Auto" / "Custom"), `inside_scoop_radius` mm (0: keep; Custom only), `inside_label_tab_width` mm (0: keep; not with Label tab "None"), `inside` ("Keep" or as on `bin`), `holes_magnet`, `magnet_diameter`, `magnet_depth` mm (0: keep), `holes_screw`, `stacking_lip`, `inside_label_tab` ("Keep" / "None" / "For sticker" / "Printed text"), `inside_label_text` (empty: keep, `-`: none; new text on a tab For sticker makes it Printed text; the text fields show with Keep and Printed text), `inside_label_text_style` ("Keep" or as on `bin`), `inside_label_text_size` mm (-1: keep), `inside_label_text_height` mm (0: keep), `inside_label_text_font` (empty: keep, `-`: built-in) |
| `drawer` | `drawer_width`, `drawer_depth` 15–1000 mm (300), `printer_x`, `printer_y` 50–1000 mm (256), `grid`, `custom_size_x`, `custom_size_y`, `bottom`, `holes_magnet`, `magnet_diameter`, `magnet_depth`, `holes_screw`, `filler_x` "Even (both sides)" / "Left" / "Right", `filler_y` "Even (both sides)" / "Front" / "Back", `leftover` "Half cells" / "Solid", `piece` (0: all), `leave_out` ("", cells across the drawer as column-row), `position_x`, `position_y` mm (0), `dovetails` (true), `dovetail_fit` 0.05–0.3 mm (0.15), `joint_origins` (false), `title`, `layout_sheet` (true), `floor` (SolidCraft 0.44+: one picked face, e.g. `[{"type": "face", "body": "Drawer", "index": 10}]`; sets the size and position) |

SolidCraft checks a script's settings against the forms, so use the names and choices above. A setting left out takes its default. The older short forms (`"full"`, `"half"`, `"custom"`, `"open"`, and the names `magnets`, `screws`, `name` and `origin: [x, y]`) are no longer accepted from scripts; parts made with them can still be edited.

Choices that differ slightly from the spec: the stacking lip has a 0.3 mm flat on top instead of a
knife edge, the floor inside a bin is at 6 mm (5.55 mm in an eco bin), and baseplate pockets keep a 0.05 mm rim between
them (SolidCraft's kernel can't taper profiles that touch).

## Build
`./build.sh` runs the tests, builds the `wasm32-unknown-unknown` module, wraps it as a component with
`wasm-tools component new` and zips the package into `package/`. Needs Rust with the
`wasm32-unknown-unknown` target and [wasm-tools](https://github.com/bytecodealliance/wasm-tools).

`package/gridfinity/tests/` holds test cases for SolidCraft 0.46.2 and later. `solidcraft-cli plugin test package/gridfinity` runs each one on the real host and checks the body count and volume. The tests are left out of the zip.

## Layout
- `plugin/` the Rust plugin: `src/geometry.rs` bins and shared shapes, `src/plate.rs` baseplates
  (and why they are built row by row), `src/drawer.rs` splitting a drawer into pieces, `src/lib.rs`
  the entries and the runner, `src/panel.rs` the docked panel (`cargo run --example panel_ui`
  prints its declarations for `plugin.json`); `cargo run --example plan -- drawer '{...}'` prints a plan's commands
- `gen/gridfinity.py` the reference generator (writes SolidCraft command scripts; `gen/reference/`
  holds its output); `gen/volumes.json` the volumes SolidCraft measured for the plugin's shapes,
  which match the generator's; `gen/stlcheck.py` measures an STL, `gen/render.py` makes the
  preview images
- `package/gridfinity/` the plugin package (`plugin.json` + `plugin.wasm`)
- `research/SPEC.md` the dimensions and where they come from

## Licence
MIT, see [LICENSE](LICENSE). `plugin/wit/plugin.wit` is SolidCraft's plugin interface (Apache-2.0);
see [NOTICE](NOTICE).

=== plugin/wit/plugin.wit ===
package craft:plugin@0.2.0;

// Capabilities are sets of the interfaces in this file. A plugin names the ones it needs in its
// manifest's `capabilities` list:
// - `commands@0.2`: types, commands, log, control, files, clock and entry (world `command-plugin`);
// - `formats@0.2`: file-format slots (RFC 0015 §4). An import slot is world `importer-plugin`
//   (types, log, control, clock, source, design and importer); an export slot is world
//   `exporter-plugin` (types, commands, log, control, clock and formats-provider). A plugin
//   declares its slots in its manifest (kind, extensions, label, options, needs_plugin_data), so
//   the install review shows them before any of its code runs;
// - `evaluate@0.2`: with `formats`, evaluate, so an importer can check its result;
// - `storage@0.1`: with `commands`, the app's `storage.*` commands and the `storage` interface, so a
//   plugin keeps its own data in the open design: its main document as JSON, its files as bytes.
// - `design@0.1`: with `commands`, design-state, for document identity/revision and read listeners.
// - `ui@0.1`: ui and ui-provider (world `panel-plugin`).
// - `forms@0.1`: with `commands`, forms.open, to request a populated command form;
//   programs receive an interactive-required refusal instead of a window.
// Later capabilities (viewport) arrive as their own interfaces. While the version is
// 0.x, a minor version may break the one before it. 0.2 added `plugin-error.unsupported`. A host
// still runs plugins built against 0.1 (`../wit-0.1/plugin.wit`): it reads the version from the
// component's imports and exports, and shows their `invalid-input` as before.
// App commands and their schemas are data; this world never names app types.
interface types {
    type json = string;
  /// A scalar the host can show, edit and store.
  variant value {
    none,
    flag(bool),
    integer(s64),
    number(f64),
    text(string),
    /// A reference to a face, edge or body, stable across edits.
    geometry-ref(string),
  }

  /// One entry in a panel's data, addressed by a slash path such as
  /// "/tools/3/dia". Stored values are always mm and degrees.
  record datum {
    path: string,
    value: value,
  }

  /// Colour roles. Plugins never send RGB.
  enum color-role { accent, ok, warn, danger, dim, series-1, series-2, series-3, series-4, series-5, series-6, series-7, series-8 }
    record command-failure { command: string, reason: string }
    record field-failure { field: string, reason: string }
    variant plugin-error {
        permission-denied(string),
        command-failed(command-failure),
        limit-exceeded(string),
        invalid-manifest(field-failure),
        invalid-input(field-failure),
        trap(string),
        cancelled,
        // The input is valid, but this plugin does not handle it: a file it can open in general
        // but not this one (no solids, a newer file version, a feature it does not convert), or
        // an option value it does not offer. The text says what it does not support, in the
        // user's words. Use `invalid-input` for input that is broken.
        unsupported(string),
    }
}
// The app's command surface: the same commands, inputs and results its MCP clients get.
interface commands {
    use types.{json, plugin-error};
    run: func(command: string, args: json) -> result<json, plugin-error>;
}
// Additive forms@0.1 capability. Existing command components need not import this.
interface forms {
    use types.{json, plugin-error};
    open: func(entry: string, params: json) -> result<_, plugin-error>;
}
// Additive read-only import: JSON {document_id: string, revision: string}, or null with no document.
// Both fields are opaque printable ASCII, bounded to 128 characters; compare them for equality.
// Importing this interface requires the manifest capability design@0.1. Older components omit it.
interface design-state {
    use types.{json, plugin-error};
    get-token: func() -> result<json, plugin-error>;
}
interface log {
    enum level { debug, info, warn, error }
    log: func(level: level, message: string);
}
interface control {
    progress: func(fraction: f32, message: string);
    cancelled: func() -> bool;
}
interface files {
    use types.{plugin-error};
    read-file: func(grant: string, path: string) -> result<list<u8>, plugin-error>;
    write-file: func(grant: string, path: string, data: list<u8>) -> result<_, plugin-error>;
}
interface clock {
    now: func() -> u64;
}
// A plugin's own files in the open design (capability `storage@0.1`), as bytes: never as text.
// Files are named by a plain relative path; a cache file is one the plugin can make again, which
// a save may drop. Only the plugin's own run writes its files; anyone reads them.
interface storage {
    use types.{plugin-error};
    // Writes the running plugin's file `name` (`cache`: as a cache file), its bytes as they are;
    // `append` adds them to the file's end, to write a large file in parts. One name is one file:
    // writing it as the other kind moves it. Returns the file's size. Part of the run's one undo step.
    put-blob: func(name: string, data: list<u8>, cache: bool, append: bool) -> result<u64, plugin-error>;
    // Up to `len` bytes (at most 1 MiB) of a plugin's file from `offset`; empty past its end.
    // `plugin`: whose file, the running plugin's own when left out (inside a run, only its own).
    get-blob: func(plugin: option<string>, name: string, offset: u64, len: u32) -> result<list<u8>, plugin-error>;
    // Up to `len` bytes (at most 1 MiB) of a plugin's main document, its saved JSON, from
    // `offset`; empty past its end, or when it has none.
    get-document: func(plugin: option<string>, offset: u64, len: u32) -> result<list<u8>, plugin-error>;
}
// What the plugin exports: its manifest's entries, called by name.
interface entry {
    use types.{json, plugin-error};
    execute: func(entry: string, params: json) -> result<json, plugin-error>;
}
// The file an importer converts, read in chunks so each host call stays small.
interface source {
    use types.{plugin-error};
    // The file being imported: its name, without folders, and its size in bytes.
    record file-info { name: string, size: u64 }
    // At most `len` bytes (up to 1 MiB) at `offset`; empty at the end of the file. `path` "" is the
    // file being imported. Any other path is relative to that file's folder and needs the
    // `input_folder` permission: an assembly reads its parts this way.
    read: func(path: string, offset: u64, len: u32) -> result<list<u8>, plugin-error>;
    // The size of a file, or none when there is no such file.
    size: func(path: string) -> result<option<u64>, plugin-error>;
    // The path as the folder spells it: `path` itself when it exists, else the one file whose name
    // matches it ignoring case, else none. Needs `input_folder` for any path but "".
    resolve: func(path: string) -> result<option<string>, plugin-error>;
}
// Where an importer writes its result: a SolidCraft design file, in order, at most 1 MiB per call.
interface design {
    use types.{plugin-error};
    write: func(bytes: list<u8>) -> result<_, plugin-error>;
}
// An importer checks its own result in the app (capability `evaluate@0.2`). It stages a design
// file it made; the app opens it in a private session, apart from every open design and every
// file, and runs read-only commands on it. Nothing here reaches the user's designs or files.
interface evaluate {
    use types.{json, plugin-error};
    // Appends at most 1 MiB to the staged design (256 MiB in all). Staging after a run starts a
    // new design.
    stage: func(bytes: list<u8>) -> result<_, plugin-error>;
    // Runs one command on the staged design, opening it on the first run. The app names the
    // commands it allows (SolidCraft: document.inspect, inspect.measure, model.edges, model.faces
    // and timeline.roll_to). A command that fails returns {"error": "..."}; a design the app
    // can't open fails the call.
    run: func(command: string, args: json) -> result<json, plugin-error>;
    // Discards the staged design and its session.
    reset: func();
}
// What an importer exports: its manifest's importer entries, called by name.
interface importer {
    use types.{json, plugin-error};
    use source.{file-info};
    // Convert `file` with the entry's declared options. The design goes to `design.write`; the
    // result is the loss report: what could not be carried over, as JSON.
    import-file: func(entry: string, file: file-info, options: json) -> result<json, plugin-error>;
}
// What an exporter exports: its manifest's export slots, called by name (RFC 0015 §4).
interface formats-provider {
    use types.{json, plugin-error};
    // Write the open design in the slot's format, with the options the user filled in the slot's
    // form. The plugin reads the design through `commands`, which runs only the read-only commands
    // its manifest lists. It returns the file's bytes (at most 256 MiB); the app writes them to
    // the path the user chose, and only when the whole call succeeds.
    export-file: func(slot: string, options: json) -> result<list<u8>, plugin-error>;
}
world command-plugin {
    import forms;
    import commands;
    import design-state;
    import log;
    import control;
    import files;
    import clock;
    import storage;
    export entry;
}
world importer-plugin {
    import log;
    import control;
    import clock;
    import source;
    import design;
    import evaluate;
    export importer;
}
world exporter-plugin {
    import commands;
    import log;
    import control;
    import clock;
    export formats-provider;
}

/// Panels and workspaces. Host-drawn; a plugin ships no UI code.
interface ui {
  use types.{value, datum, color-role, plugin-error};

  enum dock-zone { left, right, bottom }

  /// Layouts are flat: nodes refer to children by index. WIT has no
  /// recursive types, and the flat form is easy to validate and limit.
  record layout {
    /// Index of the root node.
    root: u32,
    nodes: list<node>,
  }

  record node {
    widget: widget,
  }

  enum field-kind { number, length, angle, text, toggle, choice, selection }

  record field {
    key: string,
    label: string,
    kind: field-kind,
    /// For choice fields.
    choices: list<string>,
    /// Entry called when the value changes. Absent: read-only.
    on-change: option<string>,
  }

  record column {
    key: string,
    label: string,
    /// "length", "angle" and so on; shown in the user's units.
    unit: option<string>,
  }

  enum selection-mode { none, single, multi }

  record table-spec {
    /// Data path of the rows, for example "/tools".
    bind: string,
    row-id: string,
    columns: list<column>,
    select: selection-mode,
    on-select: option<string>,
    on-edit: option<string>,
  }

  record button-spec {
    label: string,
    icon: option<string>,
    entry: string,
  }

  record chart-series {
    label: string,
    role: color-role,
    /// Data path of the x and y lists.
    x: string,
    y: string,
  }

  enum chart-kind { line, bar, scatter }

  variant widget {
    /// Children are indexes into layout.nodes.
    group(list<u32>),
    tabs(list<tab>),
    split(split-spec),
    toolbar(list<button-spec>),
    button(button-spec),
    form(form-spec),
    item-list(list-spec),
    item-tree(tree-spec),
    table(table-spec),
    chart(chart-spec),
    text(string),
    progress(string),
    empty-state(string),
  }

  record tab { label: string, child: u32 }
  record split-spec { vertical: bool, first: u32, second: u32 }
  record form-spec { bind: string, fields: list<field> }
  record list-spec { bind: string, on-select: option<string> }
  record tree-spec { bind: string, on-select: option<string> }
  record chart-spec { kind: chart-kind, series: list<chart-series> }

  record panel-spec {
    id: string,
    title: string,
    zones: list<dock-zone>,
    layout: layout,
  }

  record ribbon-group { name: string, entries: list<string> }
  record ribbon-tab { name: string, groups: list<ribbon-group> }

  enum design-kind { part, assembly, sketch, drawing }

  record workspace-spec {
    id: string,
    name: string,
    /// Name from the app icon registry.
    icon: string,
    applies-to: list<design-kind>,
    ribbon: list<ribbon-tab>,
    /// Panel ids per zone.
    panels: list<tuple<dock-zone, list<string>>>,
    /// Host panels kept, for example "browser".
    builtin-panels: list<string>,
    /// Read-only entries with a 1 s deadline.
    on-enter: option<string>,
    on-exit: option<string>,
  }

  record declarations {
    /// Bump when widget kinds are added; unknown kinds draw a placeholder.
    ui-version: u32,
    panels: list<panel-spec>,
    workspaces: list<workspace-spec>,
  }

  enum event-kind { press, select, edit, change, enter, exit }

  record ui-event {
    panel: string,
    event: event-kind,
    path: string,
    row: option<string>,
    value: option<value>,
  }

  /// Host calls, available to a plugin that declares the "ui" capability.
  /// Replace some or all of a panel's data. Merged once per frame.
  set-data: func(panel: string, updates: list<datum>) -> result<_, plugin-error>;
  clear-data: func(panel: string) -> result<_, plugin-error>;
  /// Show or hide a panel in the current workspace.
  show-panel: func(panel: string, visible: bool) -> result<_, plugin-error>;
}

/// What a UI plugin exports. Static declarations are read at install time,
/// so the approval screen can list them without running any entry.
interface ui-provider {
  use types.{plugin-error};
  use ui.{declarations, ui-event};

  describe: func() -> declarations;
  /// The host turns user actions into events. They run as ordinary commands.
  on-event: func(event: ui-event) -> result<_, plugin-error>;
  /// Called when a plugin workspace is entered or left, if declared.
  on-enter: func(workspace: string) -> result<_, plugin-error>;
  on-exit: func(workspace: string) -> result<_, plugin-error>;
}


world panel-plugin {
    // Keep this world's original imports when command-plugin gains optional capabilities.
    import commands;
    import log;
    import control;
    import files;
    import clock;
    export entry;
    import ui;
    export ui-provider;
}

// Optional, additive capability dialog@0.1. Existing worlds retain their exports.
interface dialog-provider {
    use types.{json, plugin-error};
    // Values and reply are JSON objects. The host validates the entire reply before applying it.
    update-fields: func(entry: string, values: json) -> result<json, plugin-error>;
}
world dialog-plugin {
    import commands;
    import log;
    import control;
    import files;
    import clock;
    export dialog-provider;
}
world command-dialog-plugin {
    include command-plugin;
    export dialog-provider;
}

// Gridfinity: entries, its own forms filled in, and a docked panel.
world gridfinity {
    import commands;
    import log;
    import control;
    import ui;
    export entry;
    export ui-provider;
    export dialog-provider;
}

=== plugin/src/lib.rs (lines 1-20) ===
//! Gridfinity plugin for SolidCraft: entries `bin` and `baseplate` build
//! ordinary, editable SolidCraft features through the host's command API.

pub mod drawer;
pub mod geometry;
pub mod icons;
pub mod panel;
pub mod plate;

use drawer::{drawer_commands, DrawerOptions, Filler, LAYOUT_GAP};
use geometry::{baseplate_commands, bin_commands, Lid, bin_inside_top, bin_size, bin_wall, label_areas, label_size, text_depth, BaseplateOptions, BinOptions, FLOOR_Z, HALF_PITCH, PITCH, UNIT_H};
use serde_json::{Map, Value};
use serde_json::json;

#[cfg(target_arch = "wasm32")]
mod bindings {
    wit_bindgen::generate!({ world: "gridfinity", path: "wit" });
}

/// Largest bin or baseplate side: 12 full cells (504 mm), and never more than 24 cells.
=== plugin/src/lib.rs (lines 1252-1282) ===
}

/// What a dialog's live preview builds (SolidCraft 0.52 tells a run it is one): the same part
/// without magnet and screw holes, which are under it and take the longest to join.
pub fn preview_params(params: &Value) -> Value {
    let mut p = params.clone();
    if let Some(m) = p.as_object_mut() {
        for key in ["holes_magnet", "magnets", "holes_screw", "screws"] {
            if m.contains_key(key) {
                m.insert(key.into(), json!(false));
            }
        }
    }
    p
}

/// The Bin dialog's hint under Height (SolidCraft 0.52 draws it under the field, #11): how big
/// the bin comes out, outside and with the lip, or why it can't be made.
pub fn bin_dialog(values: &Value) -> Value {
    let hint = match parse_bin(values) {
        Ok(o) => {
            let [w, d, h] = bin_size(&o);
            format!("Outside: {} x {} x {} mm", mm(w), mm(d), mm(h))
        }
        Err(e) => e,
    };
    json!({"height": {"hint": hint}})
}

/// The `edit` fields filled in with what a bin has (#20), so the dialog shows its size and
/// settings. Given back to `apply_edits` unchanged, they make the same bin.
=== plugin/src/lib.rs (lines 1433-2179) ===
mod guest {
    use super::*;
    use bindings::craft::plugin::commands;
    use bindings::craft::plugin::control;
    use bindings::craft::plugin::types::{FieldFailure, PluginError};
    use bindings::craft::plugin::types::{Datum, Value as UiValue};
    use bindings::craft::plugin::ui::{self, ButtonSpec, Column, Declarations, DockZone, Field, FieldKind, FormSpec, Layout, Node,
        PanelSpec, SelectionMode, SplitSpec, Tab, TableSpec, UiEvent, Widget, WorkspaceSpec, RibbonTab, RibbonGroup, DesignKind};
    use bindings::exports::craft::plugin::entry::Guest;
    use bindings::exports::craft::plugin::ui_provider::Guest as UiGuest;
    use bindings::exports::craft::plugin::dialog_provider::Guest as DialogGuest;

    struct Gridfinity;

    /// Host calls made in this run: SolidCraft allows 256, progress and cancel checks included.
    static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    fn run_cmd(c: &str, a: &str) -> Result<String, PluginError> {
        CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        commands::run(c, &a.to_string())
    }

    fn calls_left() -> usize {
        256usize.saturating_sub(CALLS.load(std::sync::atomic::Ordering::Relaxed))
    }

    /// Runs a host command and returns its result.
    fn host(c: &str, a: Value) -> Result<Value, String> {
        let r: Value = serde_json::from_str(&run_cmd(c, &a.to_string()).map_err(|e| format!("{c}: {e:?}"))?).unwrap_or(Value::Null);
        Ok(r.get("result").cloned().unwrap_or(r))
    }

    /// The picked face's outline as an axis-aligned rectangle: its size, its minimum corner and
    /// its height, and the outline itself as segments seen from above (an arc as two). The face
    /// must be flat and face up. Its outline is the edges that name it.
    #[allow(clippy::type_complexity)]
    fn floor_rect(face: &Value) -> Result<([f64; 2], [f64; 2], f64, Vec<[[f64; 2]; 2]>), String> {
        let body = face["body"].as_str().ok_or("Drawer floor: pick a face")?;
        let index = face["index"].as_u64().ok_or("Drawer floor: pick a face")?;
        let faces = host("model.faces", json!({"body": body}))?;
        let f = faces["faces"].as_array().into_iter().flatten().find(|f| f["index"].as_u64() == Some(index))
            .ok_or("Drawer floor: that face is gone")?;
        if f["plane_normal"][2].as_f64().unwrap_or(0.0) < 0.999 {
            return Err("Drawer floor: pick a flat face that faces up".into());
        }
        let name = f["name"].as_str().unwrap_or_default().to_string();
        let edges = host("model.edges", json!({"body": body}))?;
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        let mut z = 0.0;
        let mut outline = Vec::new();
        for e in edges["edges"].as_array().into_iter().flatten() {
            if !e["name"].as_str().unwrap_or_default().split('|').any(|n| n == name) {
                continue;
            }
            let xy = |k: &str| [e[k][0].as_f64().unwrap_or(0.0), e[k][1].as_f64().unwrap_or(0.0)];
            let pts = if e["mid"].is_array() { drawer::edge_points(xy("start"), xy("mid"), xy("end")) } else { vec![xy("start"), xy("end")] };
            outline.extend(pts.windows(2).map(|w| [w[0], w[1]]));
            for k in ["start", "end", "mid"] {
                for i in 0..2 {
                    let v = e[k][i].as_f64().unwrap_or(0.0);
                    lo[i] = lo[i].min(v);
                    hi[i] = hi[i].max(v);
                }
                z = e[k][2].as_f64().unwrap_or(0.0);
            }
        }
        if lo[0] > hi[0] {
            return Err("Drawer floor: found no edges around that face".into());
        }
        // Walls may be bodies of their own standing on a bigger floor: stop at them.
        let (lo, hi) = up_to_walls(lo, hi, z, &wall_faces(lo, hi, z));
        Ok(([hi[0] - lo[0], hi[1] - lo[1]], lo, z, outline))
    }

    /// The upright faces, square to x or y, of every body over the floor that rises above it.
    /// Best effort: if the design can't be read this way, there are just no walls.
    fn wall_faces(lo: [f64; 2], hi: [f64; 2], z: f64) -> Vec<WallFace> {
        let Ok(m) = host("inspect.measure", json!({})) else { return Vec::new() };
        let over = |b: &&Value| {
            let (bmin, bmax) = (&b["bbox"]["min"], &b["bbox"]["max"]);
            let f = |v: &Value, i: usize| v[i].as_f64().unwrap_or(f64::NAN);
            f(bmin, 0) < hi[0] && f(bmax, 0) > lo[0] && f(bmin, 1) < hi[1] && f(bmax, 1) > lo[1]
                && f(bmin, 2) <= z + 1.0 && f(bmax, 2) >= z + WALL_MIN_HEIGHT
        };
        let mut out = Vec::new();
        for b in m["bodies"].as_array().into_iter().flatten().filter(over).take(40) {
            let Some(body) = b["name"].as_str() else { continue };
            let (Ok(faces), Ok(edges)) = (host("model.faces", json!({"body": body})), host("model.edges", json!({"body": body}))) else { continue };
            // upright faces by name: (axis, facing), and their extent from the edges around them
            let mut upright: Vec<(String, usize, f64, [f64; 3], [f64; 3])> = Vec::new();
            for f in faces["faces"].as_array().into_iter().flatten() {
                let n = |i: usize| f["plane_normal"][i].as_f64().unwrap_or(0.0);
                let axis = if n(0).abs() > 0.999 { 0 } else if n(1).abs() > 0.999 { 1 } else { continue };
                upright.push((f["name"].as_str().unwrap_or_default().to_string(), axis, n(axis).signum(), [f64::MAX; 3], [f64::MIN; 3]));
            }
            for e in edges["edges"].as_array().into_iter().flatten() {
                let names: Vec<&str> = e["name"].as_str().unwrap_or_default().split('|').collect();
                for u in upright.iter_mut().filter(|u| names.contains(&u.0.as_str())) {
                    for k in ["start", "end", "mid"] {
                        for i in 0..3 {
                            let v = e[k][i].as_f64().unwrap_or(f64::NAN);
                            u.3[i] = u.3[i].min(v);
                            u.4[i] = u.4[i].max(v);
                        }
                    }
                }
            }
            for (_, axis, facing, mn, mx) in upright {
                if mn[0] <= mx[0] {
                    let o = 1 - axis;
                    out.push(WallFace { axis, facing, at: mn[axis], span: [mn[o], mx[o]], z: [mn[2], mx[2]] });
                }
            }
        }
        out
    }

    fn invalid_in(field: &str) -> impl Fn(String) -> PluginError + '_ {
        move |reason| PluginError::InvalidInput(FieldFailure { field: field.into(), reason })
    }

    /// `edit`: make a stored bin again with some of its settings changed. The old bin's folder
    /// (its sketches and features) and parameters are deleted first, so the new one gets its name.
    fn edit(edits: &Value) -> Result<String, PluginError> {
        let invalid = invalid_in("edit");
        let picked = edits["bin"].get(0)
            .and_then(|b| b["name"].as_str().or(b["body"].as_str()).or(b.as_str()))
            .ok_or_else(|| invalid("Edit bin: pick the bin to change".into()))?.to_string();
        let stored = host("storage.get", json!({})).map_err(&invalid)?;
        let items = &stored["document"]["items"];
        let Some((name, item)) = find_item(items, &picked) else {
            return Err(invalid(format!("Edit bin: the design has no settings for \"{picked}\". Only bins made with \
                Gridfinity 1.4 or later in SolidCraft 0.45 or later can be edited; make this one again with Gridfinity bin.")));
        };
        if item["entry"].as_str() != Some("bin") {
            return Err(invalid(format!("Edit bin: \"{name}\" is a {}, not a bin.",
                item["entry"].as_str().unwrap_or("part").replace("drawer", "drawer baseplate"))));
        }
        let (name, item) = (name.to_string(), item.clone());
        let list = host("parameters.list", json!({"filter": "user"})).map_err(&invalid)?;
        let list: Vec<Value> = list["parameters"].as_array().cloned().unwrap_or_default();
        let params = apply_edits(&with_current_values(&item["params"], &item["parameters"], &list), edits);
        // check the new settings before anything is deleted
        plan("bin", &params).map_err(&invalid)?;
        rebuild(&name, &item, params)
    }

    /// The Edit bin dialog's fields for what is picked (#20): the picked bin's own settings, or
    /// Keep in every field with a note when the design has none for it.
    fn edit_dialog(values: &Value) -> Value {
        let keep = |hint: Option<String>| {
            let mut r: Map<String, Value> = edit_keep_fields().as_object().into_iter().flatten()
                .map(|(k, v)| (k.clone(), json!({"value": v}))).collect();
            if let Some(h) = hint {
                r.insert("bin".into(), json!({"hint": h}));
            }
            Value::Object(r)
        };
        let Some(picked) = values["bin"].get(0).and_then(|b| b["name"].as_str().or(b["body"].as_str()).or(b.as_str())) else {
            return keep(None);
        };
        let Ok(stored) = host("storage.get", json!({})) else { return keep(None) };
        let item = match find_item(&stored["document"]["items"], picked) {
            Some((_, item)) if item["entry"].as_str() == Some("bin") => item,
            Some(_) => return keep(Some("This is not a bin.".into())),
            None => return keep(Some("No settings stored for this body: the fields keep what it has.".into())),
        };
        let list = host("parameters.list", json!({"filter": "user"})).ok()
            .and_then(|l| l["parameters"].as_array().cloned()).unwrap_or_default();
        match edit_fields(&with_current_values(&item["params"], &item["parameters"], &list)) {
            Ok(fields) => {
                Value::Object(fields.as_object().into_iter().flatten()
                    .map(|(k, v)| (k.clone(), json!({"value": v}))).collect())
            }
            Err(e) => keep(Some(e)),
        }
    }

    /// Removes a stored part's folder (sketches and features) and parameters from the design;
    /// returns what timeline.delete answered.
    fn remove_part(item: &Value) -> Result<Value, String> {
        let entry = item["entry"].as_str().unwrap_or("part");
        // a part made as a component of its own (Gridfinity 1.8 and later) goes with it; older
        // parts are their folder in the timeline
        let deleted = match (item["component"].as_u64(), item["folder"].as_u64()) {
            (Some(c), _) => host("component.delete", json!({"component": c})),
            (None, Some(folder)) => host("timeline.delete", json!({"groups": [folder]})),
            (None, None) => host("timeline.delete", json!({"features": item["features"]})),
        }.map_err(|e| format!("could not remove the {entry}: {e}"))?;
        // Only the parameters still in the design: one the user deleted, or one a design saved by
        // 1.7.2 or older still lists after its label was cleared (#20), would fail the run.
        let list = host("parameters.list", json!({"filter": "user"}))?;
        let present: Vec<&str> = list["parameters"].as_array().into_iter().flatten()
            .filter_map(|p| p["name"].as_str()).collect();
        for n in item["parameters"].as_object().into_iter().flatten().filter_map(|(_, n)| n.as_str()) {
            if present.contains(&n) {
                let _ = host("parameters.delete", json!({"name": n}));
            }
        }
        Ok(deleted)
    }

    /// Makes stored part `name` again with `params`: its folder (sketches and features) and
    /// parameters go first, so the new one gets its name.
    fn rebuild(name: &str, item: &Value, params: Value) -> Result<String, PluginError> {
        let entry = item["entry"].as_str().unwrap_or("bin");
        let deleted = remove_part(item).map_err(invalid_in(entry))?;
        let failing = deleted["failing"].as_array().map_or(0, |f| f.len());
        build(entry, params, Some(name), failing)
    }

    /// A drawing of the drawer's pieces from above, each with its number and size in the pocket
    /// in its middle, so the pieces can be laid in the drawer in order. The drawing is the last
    /// thing the run makes; without room for it in the run's host calls, there is none. The view
    /// is shaded: as lines, a drawer of 9 pieces is more than a sheet takes (100000 records).
    fn layout_sheet(o: &DrawerOptions) -> Result<(), String> {
        let pl = drawer::plan(o)?;
        let labels = drawer::labels(o, &pl);
        if calls_left() < 2 * labels.len() + 6 {
            return Err("this run has no host calls left for it".into());
        }
        let d = host("drawing.create", json!({"name": format!("{} layout", o.name), "template": "iso-a3-part",
            "first_sheet_paper": {"size": {"standard": "a3"}, "orientation": "landscape"}}))?;
        let made = (|| {
            let sheet = d["sheets"][0]["id"].clone();
            let v = host("drawing.view.base", json!({"sheet": sheet, "view": "top", "visual_style": "shaded"}))?;
            let view = v["view"].clone();
            let scale = v["scale"]["factor"].as_f64().ok_or("no scale")?;
            let e = host("drawing.view.inspect", json!({"view": view}))?["extents"].clone();
            let f = |k: &str, i: usize| e[k][i].as_f64().unwrap_or(0.0);
            let centre = [(f("min", 0) + f("max", 0)) / 2.0, (f("min", 1) + f("max", 1)) / 2.0];
            let pocket = o.pitch[0].min(o.pitch[1]) * scale;
            for l in &labels {
                let at = [(l.at[0] - centre[0]) * scale, (l.at[1] - centre[1]) * scale];
                let size = format!("{} x {}", mm(l.size[0]), mm(l.size[1]));
                let big = (pocket * 0.35).clamp(2.5, 10.0);
                let small = (pocket * 0.13).min(pocket * 0.65 / (0.6 * size.len() as f64)).clamp(1.8, 5.0);
                host("drawing.note.add", json!({"anchor": {"view": view}, "at": [geometry::r4(at[0]), geometry::r4(at[1] + pocket * 0.12)],
                    "content": l.number.to_string(), "cap_mm": geometry::r4(big), "align": "centre"}))?;
                host("drawing.note.add", json!({"anchor": {"view": view}, "at": [geometry::r4(at[0]), geometry::r4(at[1] - pocket * 0.25)],
                    "content": size, "cap_mm": geometry::r4(small), "align": "centre"}))?;
            }
            let low = v["boundary_mm"]["min"].clone();
            let high = v["boundary_mm"]["max"].clone();
            let x = (low[0].as_f64().unwrap_or(0.0) + high[0].as_f64().unwrap_or(0.0)) / 2.0;
            host("drawing.note.add", json!({"anchor": {"sheet": sheet}, "at": [geometry::r4(x), geometry::r4(low[1].as_f64().unwrap_or(20.0) - 8.0)],
                "content": format!("{}: {} pieces, numbered along X, then Y, from the front left. Sizes in mm, with the tabs.",
                    o.name, labels.len()), "cap_mm": 3.5, "align": "centre"}))?;
            Ok::<(), String>(())
        })();
        let _ = host("drawing.close", json!({}));
        made
    }

    /// Plan an entry and run it on the design; `replaces` names the stored part this one takes
    /// the place of, and `failing` the later features that failed when it was removed.
    fn build(entry: &str, params: Value, replaces: Option<&str>, failing: usize) -> Result<String, PluginError> {
        let invalid = invalid_in(entry);
        // A picked drawer floor gives the drawer's size and where the plate goes; the plate
        // is built at z 0 and lifted onto the floor at the end.
        let mut params = params;
        let mut lift = 0.0;
        if let Some(face) = picked_floor(&params).filter(|_| entry == "drawer").cloned() {
            let (size, corner, z, outline) = floor_rect(&face).map_err(&invalid)?;
            params = fill_floor(&params, size, corner);
            // a floor that isn't a rectangle: the cells off it are left out
            let o = parse_drawer(&params).map_err(&invalid)?;
            let mut cells = o.leave_out.clone();
            for c in drawer::cells_off_floor(&o, &outline, FLOOR_CLEARANCE / 2.0).map_err(&invalid)? {
                if !cells.contains(&c) {
                    cells.push(c);
                }
            }
            cells.sort();
            params["leave_out"] = json!(cells.iter().map(|[c, r]| format!("{c}-{r}")).collect::<Vec<_>>().join(", "));
            if !cells.is_empty() {
                // kept with the settings, so the plate can be made again the same without the pick
                params["floor_outline"] = json!(outline.iter().map(|[a, b]| json!([[geometry::r4(a[0]), geometry::r4(a[1])],
                    [geometry::r4(b[0]), geometry::r4(b[1])]])).collect::<Vec<_>>());
            }
            lift = z;
        }
        // a new bin or plate goes on a free spot, clear of what is already there
        if replaces.is_none() && matches!(entry, "bin" | "baseplate") && wants_free_spot(&params).map_err(&invalid)? {
            let size = footprint(entry, &params).map_err(&invalid)?;
            let m = host("inspect.measure", json!({})).map_err(&invalid)?;
            let taken: Vec<[f64; 4]> = m["bodies"].as_array().into_iter().flatten().filter_map(|b| {
                let (lo, hi) = (&b["bbox"]["min"], &b["bbox"]["max"]);
                Some([lo[0].as_f64()?, lo[1].as_f64()?, hi[0].as_f64()?, hi[1].as_f64()?])
            }).collect();
            let [x, y] = free_spot(size, &taken);
            if [x, y] != [0.0, 0.0] {
                params["position_x"] = json!(x);
                params["position_y"] = json!(y);
            }
        }
        // the real run builds the holes; a preview only has to show the shape
        if matches!(entry, "bin" | "baseplate") && host("plugin.preview", json!({})).is_ok_and(|r| r["preview"] == true) {
            params = preview_params(&params);
        }
        let (mut body, mut cmds) = plan(entry, &params).map_err(&invalid)?;
        // A body named like one already in the design would get an automatic name
        // ("Body2") that SolidCraft doesn't keep when it rebuilds, and the features made for
        // it would lose it: give it a free name of its own instead.
        let list: Value = serde_json::from_str(&run_cmd("model.body_features", &json!({}).to_string())?).unwrap_or(Value::Null);
        let list = list.get("result").unwrap_or(&list);
        let existing: Vec<String> = list["bodies"].as_array().into_iter().flatten()
            .filter_map(|b| b["body"].as_str().map(String::from)).collect();
        // A drawer built a piece at a time: the other pieces already there have its name, and
        // only the piece itself being there again means another drawer.
        let taken = match piece_body(entry, &params) {
            Some(piece) => existing.iter().any(|e| e.eq_ignore_ascii_case(&piece)),
            None => true,
        };
        if let Some(free) = free_name(&body, &existing).filter(|_| taken) {
            let mut p = params.clone();
            p["title"] = json!(free);
            (body, cmds) = plan(entry, &p).map_err(&invalid)?;
        }
        // with joint origins a big part can need more host calls than a run may make (a drawer
        // is a long job, with no such limit)
        let joints = cmds.iter().filter(|c| c["command"] == "joint.origin").count();
        if joints > 0 && entry != "drawer" && cmds.len() + 24 > calls_left() {
            return Err(invalid(format!("Joint origins: this part needs {} host calls with its {joints} joint origins, and a run may make \
                256. Turn Joint origins off for a part this big.", cmds.len() + 24)));
        }
        // a plate built on a picked drawer floor is lifted onto it: its joint origins go up too
        if lift.abs() > 1e-6 {
            for c in cmds.iter_mut().filter(|c| c["command"] == "sketch.create" && c["params"]["name"].as_str().is_some_and(|n| n.ends_with(" joint origins"))) {
                let z = c["params"]["offset"].as_f64().unwrap_or(0.0) + lift;
                c["params"]["offset"] = json!(geometry::r4(z));
            }
        }
        // The part is a component of its own, named like it, inside the one that is active: it
        // moves as one, and joints can place it. A bin can be moved; a plate stays where it is.
        let made = host("component.create", json!({"name": body, "activate": true, "grounded": entry != "bin"})).map_err(&invalid)?;
        let (component, parent) = (made["component"].clone(), made["parent"].clone());
        let total = cmds.len();
        let mut run = Runner::default();
        let planned = planned_params(&cmds);
        if !planned.is_empty() {
            let list: Value = serde_json::from_str(&run_cmd("parameters.list", &json!({"filter": "user"}).to_string())?).unwrap_or(Value::Null);
            let list = list.get("result").unwrap_or(&list);
            let existing: Vec<String> = list["parameters"].as_array().into_iter().flatten()
                .filter_map(|p| p["name"].as_str().map(String::from)).collect();
            run.name_params(&planned, &existing);
        }
        for (i, c) in cmds.iter().enumerate() {
            // progress and cancel checks are host calls too, and a run may make only 256
            if i % 16 == 0 {
                CALLS.fetch_add(2, std::sync::atomic::Ordering::Relaxed);
                if control::cancelled() {
                    return Err(PluginError::Cancelled);
                }
                control::progress(i as f32 / total as f32, &format!("step {} of {total}", i + 1));
            }
            let (name, args) = run.prepare(c);
            let reply = run_cmd(&name, &args.to_string())?;
            run.record(c, &serde_json::from_str(&reply).unwrap_or(Value::Null));
        }
        if lift.abs() > 1e-6 {
            let list = host("model.body_features", json!({})).map_err(&invalid)?;
            let made: Vec<&str> = list["bodies"].as_array().into_iter().flatten()
                .filter_map(|b| b["body"].as_str()).filter(|b| !existing.iter().any(|e| e == b)).collect();
            let reply = host("solid.move", json!({"bodies": made, "translate": [0.0, 0.0, lift]})).map_err(&invalid)?;
            if let Some(f) = reply.get("feature") {
                run.features.push(f.clone());
            }
        }
        // One folder in the timeline, named like the body, holds everything the run made.
        // The model is finished by now, so a folder that can't be made doesn't fail the run.
        let mut folder = None;
        if !run.features.is_empty() {
            folder = host("timeline.group", json!({"name": body, "features": run.features})).ok()
                .and_then(|r| r.get("group").cloned());
        }
        // back to the component that was active, so what comes next isn't made inside this part
        if !parent.is_null() {
            let _ = host("component.activate", json!({"component": parent}));
        }
        // The settings go in the design, so Edit bin can make it again with a change. Best
        // effort too: without them the part is still there, it just can't be edited.
        // A patch merges into what is stored, so the part it replaces goes first: merged, the
        // old settings and parameter names would stay beside the new ones (#20: a cleared label
        // kept its parameter, and the next Edit bin failed deleting it).
        if let Some(old) = replaces {
            let _ = host("storage.patch", json!({"patch": {"items": {old: null}}}));
        }
        let mut items = json!({});
        items[body.as_str()] = stored_item(entry, &params, folder.as_ref(), &run.features, run.param_names());
        if component.is_number() {
            items[body.as_str()]["component"] = component.clone();
        }
        let _ = host("storage.patch", json!({"patch": {"items": items}}));
        let mut reply = json!({"body": body, "commands": total});
        if entry == "drawer" && params.get("layout_sheet").and_then(|v| v.as_bool()).unwrap_or(true) {
            if let Ok(o) = parse_drawer(&params).map(|o| DrawerOptions { name: body.clone(), ..o }) {
                // with every piece built: in this run, or this run builds the last one
                let count = drawer::plan(&o).map(|pl| pl.axes[0].pieces.len() * pl.axes[1].pieces.len()).unwrap_or(0);
                if o.piece == 0 || o.piece as usize == count {
                    if let Some(why) = layout_sheet(&DrawerOptions { piece: 0, ..o }).err() {
                        reply["warning"] = json!(format!("No layout sheet: {why}"));
                    }
                }
            }
        }
        if failing > 0 {
            reply["warning"] = json!(format!("{failing} later feature(s) used the old bin and now fail: see the timeline."));
        }
        Ok(reply.to_string())
    }

    impl Guest for Gridfinity {
        fn execute(entry: String, params: String) -> Result<String, PluginError> {
            let params: Value = serde_json::from_str(if params.trim().is_empty() { "{}" } else { &params })
                .map_err(|e| PluginError::InvalidInput(FieldFailure { field: "params".into(), reason: e.to_string() }))?;
            match entry.as_str() {
                "edit" => edit(&params),
                "panel" => {
                    let _ = ui::show_panel(PANEL, true);
                    panel_refresh().map(|n| json!({"parts": n}).to_string())
                }
                "panel-refresh" => panel_refresh().map(|n| json!({"parts": n}).to_string()),
                "panel-select" => panel_select(&params),
                "panel-show" => panel_show(&params),
                "panel-delete" => panel_delete(&params),
                e if e.starts_with("quick-") => quick(e),
                "layout-remove" | "layout-restore" => layout(&entry, &params),
                "settings-change" => settings_change(&params),
                _ => build(&entry, params, None, 0),
            }
        }
    }

    const PANEL: &str = "parts";

    fn text(path: String, v: &str) -> Datum {
        Datum { path, value: UiValue::Text(v.to_string()) }
    }

    fn stored_items() -> Result<Value, PluginError> {
        let stored = host("storage.get", json!({})).map_err(invalid_in("panel"))?;
        Ok(stored["document"]["items"].clone())
    }

    /// The bodies in the design, or None if they can't be listed. body.print_faces lists them
    /// and is allowed in read entries (model.body_features is not), and its reply stays small.
    fn body_names() -> Option<Vec<String>> {
        let list = host("body.print_faces", json!({})).ok()?;
        Some(list["bodies"].as_array()?.iter().filter_map(|b| b["body"].as_str().map(String::from)).collect())
    }

    /// The table's rows: the stored parts still in the design.
    fn part_rows(items: &Value) -> Vec<panel::Row> {
        panel::rows(items, body_names().as_deref())
    }

    /// Fills the parts table from the settings stored in the design and empties the settings
    /// form; returns the row count. (Not a design listener: SolidCraft 0.53 gives a listener
    /// 1,000,000 fuel, and describing the panel before each call takes more than that.)
    fn panel_refresh() -> Result<usize, PluginError> {
        let rows = part_rows(&stored_items()?);
        ui::clear_data(PANEL)?;
        let mut data = Vec::new();
        for (i, r) in rows.iter().enumerate() {
            for (key, v) in [("id", &r.id), ("name", &r.name), ("kind", &r.kind), ("size", &r.size), ("height", &r.height), ("label", &r.label)] {
                data.push(text(format!("/parts/{i}/{key}"), v));
            }
        }
        for (key, _) in panel::DETAILS {
            data.push(text(format!("/details/{key}"), ""));
        }
        data.extend(settings_data(&stored_settings()?));
        ui::set_data(PANEL, &data)?;
        Ok(rows.len())
    }

    /// A row clicked: its settings in the form below the table.
    fn panel_select(event: &Value) -> Result<String, PluginError> {
        let Some(id) = event["row"].as_str() else { return Ok("{}".into()) };
        let items = stored_items()?;
        let Some(row) = panel::rows(&items, None).into_iter().find(|r| r.id == id) else { return Ok("{}".into()) };
        let data: Vec<Datum> = panel::details(&row, &items[id]).into_iter()
            .map(|(key, v)| text(format!("/details/{key}"), &v)).collect();
        ui::set_data(PANEL, &data)?;
        Ok(json!({"selected": id}).to_string())
    }

    /// The part of the row picked in the table, and its stored settings; None with no row picked
    /// (the buttons then do nothing).
    fn picked_part(event: &Value) -> Result<Option<(String, Value)>, PluginError> {
        let Some(id) = event["row"].as_str() else { return Ok(None) };
        let item = stored_items()?[id].clone();
        if !item.is_object() {
            return Err(PluginError::InvalidInput(FieldFailure { field: "row".into(), reason: "That part is no longer in the design".into() }));
        }
        Ok(Some((id.to_string(), item)))
    }

    /// Select in model: the picked part's bodies (a drawer's pieces, a bin's label and lid too).
    /// An edit entry: SolidCraft counts select.set as one, though it changes nothing in the design.
    fn panel_show(event: &Value) -> Result<String, PluginError> {
        let Some((id, _)) = picked_part(event)? else { return Ok("{}".into()) };
        let items = stored_items()?;
        let bodies: Vec<Value> = body_names().unwrap_or_default().into_iter()
            .filter(|b| find_item(&items, b).is_some_and(|(name, _)| name == id))
            .map(|b| json!({"type": "body", "name": b})).collect();
        host("select.set", json!({"items": bodies})).map_err(invalid_in("panel"))?;
        Ok(json!({"selected": bodies.len()}).to_string())
    }

    /// Delete part: its folder in the timeline, its parameters and its stored settings, as one
    /// undo step.
    fn panel_delete(event: &Value) -> Result<String, PluginError> {
        let Some((id, item)) = picked_part(event)? else { return Ok("{}".into()) };
        remove_part(&item).map_err(invalid_in("panel"))?;
        host("storage.patch", json!({"patch": {"items": {id.as_str(): null}}})).map_err(invalid_in("panel"))?;
        let _ = panel_refresh();
        Ok(json!({"deleted": id}).to_string())
    }

    /// Layout: a pick in the model, from the Remove a cell or Restore all cells field.
    /// What it did, or why not, shows in the Result field: an error would undo that too.
    fn layout(entry: &str, event: &Value) -> Result<String, PluginError> {
        let said = match layout_change(entry, event) {
            Ok(s) | Err(s) => s,
        };
        let _ = panel_refresh();
        ui::set_data(PANEL, &[text("/layout/status".into(), &said), text("/layout/remove".into(), ""), text("/layout/restore".into(), "")])?;
        Ok(json!({"result": said}).to_string())
    }

    fn layout_change(entry: &str, event: &Value) -> Result<String, String> {
        let pick: Value = event["value"]["geometry-ref"].as_str().and_then(|s| serde_json::from_str(s).ok())
            .ok_or("Nothing picked: click the field, then a pocket of a base plate")?;
        let body = pick["body"].as_str().or(pick["name"].as_str()).ok_or("Pick a face of a base plate")?;
        let items = stored_items().map_err(|e| format!("{e:?}"))?;
        let (name, item) = find_item(&items, body).ok_or(format!("{body} isn't a part Gridfinity made (1.4 or later)"))?;
        if item["entry"] != "baseplate" {
            return Err(format!("{} is a {}: only a base plate can leave cells out", panel::short_name(name),
                item["entry"].as_str().unwrap_or("part").replace("drawer", "drawer baseplate")));
        }
        let (name, item) = (name.to_string(), item.clone());
        let mut params = item["params"].clone();
        let o = parse_baseplate(&params)?;
        if entry == "layout-restore" {
            if o.leave_out.is_empty() {
                return Ok(format!("{} has all its cells", panel::short_name(&name)));
            }
            params["leave_out"] = json!("");
            rebuild(&name, &item, params).map_err(|e| format!("{e:?}"))?;
            return Ok(format!("{}: all cells back", panel::short_name(&name)));
        }
        // where the pick is: the point clicked, else the face's middle
        let at = match pick["point"].as_array() {
            Some(p) => [p[0].as_f64().unwrap_or(f64::NAN), p[1].as_f64().unwrap_or(f64::NAN)],
            None => {
                let faces = host("model.faces", json!({"body": body}))?;
                let face = faces["faces"].as_array().into_iter().flatten().find(|f| f["index"] == pick["index"])
                    .ok_or("that face is gone; pick again")?;
                [face["centroid"][0].as_f64().unwrap_or(f64::NAN), face["centroid"][1].as_f64().unwrap_or(f64::NAN)]
            }
        };
        let corner = geometry::baseplate_piece(&o).cells.corner;
        let cell = [((at[0] - corner[0]) / o.pitch[0]).floor() + 1.0, ((at[1] - corner[1]) / o.pitch[1]).floor() + 1.0];
        if !(cell[0] >= 1.0 && cell[0] <= o.nx as f64 && cell[1] >= 1.0 && cell[1] <= o.ny as f64) {
            return Err("That is the plate's filler, not a cell: pick a pocket".into());
        }
        let cell = [cell[0] as u32, cell[1] as u32];
        let mut cells = o.leave_out.clone();
        cells.push(cell);
        if cells.len() as u32 >= o.nx * o.ny {
            return Err("That is the plate's last cell".into());
        }
        cells.sort();
        params["leave_out"] = json!(cells.iter().map(|[c, r]| format!("{c}-{r}")).collect::<Vec<_>>().join(", "));
        rebuild(&name, &item, params).map_err(|e| format!("{e:?}"))?;
        Ok(format!("{}: cell {}-{} left out", panel::short_name(&name), cell[0], cell[1]))
    }

    fn stored_settings() -> Result<Value, PluginError> {
        let stored = host("storage.get", json!({})).map_err(invalid_in("panel"))?;
        Ok(panel::settings(&stored["document"]["settings"]))
    }

    fn settings_data(s: &Value) -> Vec<Datum> {
        panel::SETTINGS.iter().map(|(key, _, kind, _, _)| Datum {
            path: format!("/settings/{key}"),
            value: if *kind == "toggle" { UiValue::Flag(s[key].as_bool().unwrap_or(false)) } else { UiValue::Text(st(&s[key])) },
        }).collect()
    }

    /// A setting changed in the Settings tab: kept in the design.
    fn settings_change(event: &Value) -> Result<String, PluginError> {
        let invalid = invalid_in("settings");
        let key = event["path"].as_str().and_then(|p| p.strip_prefix("/settings/")).unwrap_or_default();
        let (_, _, kind, choices, _) = panel::SETTINGS.iter().find(|s| s.0 == key)
            .ok_or_else(|| invalid(format!("no setting {key}")))?;
        let v = &event["value"];
        let value = match *kind {
            "toggle" => v["flag"].as_bool().map(Value::Bool),
            _ => v["text"].as_str().filter(|t| choices.contains(t)).map(|t| json!(t)),
        }.ok_or_else(|| invalid(format!("{key}: {v}")))?;
        host("storage.patch", json!({"patch": {"settings": {key: value.clone()}}})).map_err(&invalid)?;
        ui::set_data(PANEL, &settings_data(&stored_settings()?))?;
        Ok(json!({key: value}).to_string())
    }

    /// A Quick button: its part, beside everything in the design (to the right, 10 mm apart).
    fn quick(entry: &str) -> Result<String, PluginError> {
        let invalid = invalid_in("quick");
        let (_, _, what, preset) = panel::presets().into_iter().find(|p| p.0 == entry)
            .ok_or_else(|| invalid(format!("unknown entry `{entry}`")))?;
        let mut params = panel::with_settings(what, &preset, &stored_settings()?);
        let m = host("inspect.measure", json!({})).map_err(&invalid)?;
        let right = m["bodies"].as_array().into_iter().flatten()
            .filter_map(|b| b["bbox"]["max"][0].as_f64()).fold(f64::NEG_INFINITY, f64::max);
        if right.is_finite() {
            params["position_x"] = json!(((right + 10.0) * 10.0).round() / 10.0);
        }
        let reply = build(what, params, None, 0)?;
        let _ = panel_refresh();
        Ok(reply)
    }

    fn st(v: &Value) -> String {
        v.as_str().unwrap_or_default().to_string()
    }

    fn opt(v: &Value) -> Option<String> {
        v.as_str().map(String::from)
    }

    /// One layout node of `panel::declarations()` as the WIT record.
    fn widget(w: &Value) -> Widget {
        let ids = |v: &Value| v.as_array().into_iter().flatten().filter_map(|i| i.as_u64()).map(|i| i as u32).collect::<Vec<_>>();
        let button = |b: &Value| ButtonSpec { label: st(&b["label"]), icon: opt(&b["icon"]), entry: st(&b["entry"]) };
        let (kind, v) = w.as_object().and_then(|o| o.iter().next()).expect("one widget a node");
        match kind.as_str() {
            "group" => Widget::Group(ids(v)),
            "tabs" => Widget::Tabs(v.as_array().into_iter().flatten()
                .map(|t| Tab { label: st(&t["label"]), child: t["child"].as_u64().unwrap_or(0) as u32 }).collect()),
            "split" => Widget::Split(SplitSpec { vertical: v["vertical"].as_bool().unwrap_or(false),
                first: v["first"].as_u64().unwrap_or(0) as u32, second: v["second"].as_u64().unwrap_or(0) as u32 }),
            "toolbar" => Widget::Toolbar(v.as_array().into_iter().flatten().map(button).collect()),
            "button" => Widget::Button(button(v)),
            "text" => Widget::Text(st(v)),
            "table" => Widget::Table(TableSpec {
                bind: st(&v["bind"]),
                row_id: st(&v["row_id"]),
                columns: v["columns"].as_array().into_iter().flatten()
                    .map(|c| Column { key: st(&c["key"]), label: st(&c["label"]), unit: opt(&c["unit"]) }).collect(),
                select: match v["select"].as_str() { Some("multi") => SelectionMode::Multi, Some("none") => SelectionMode::None, _ => SelectionMode::Single },
                on_select: opt(&v["on_select"]),
                on_edit: opt(&v["on_edit"]),
            }),
            "form" => Widget::Form(FormSpec {
                bind: st(&v["bind"]),
                fields: v["fields"].as_array().into_iter().flatten().map(|f| Field {
                    key: st(&f["key"]),
                    label: st(&f["label"]),
                    kind: match f["kind"].as_str() { Some("number") => FieldKind::Number, Some("toggle") => FieldKind::Toggle,
                                                     Some("choice") => FieldKind::Choice, Some("selection") => FieldKind::Selection,
                                                     _ => FieldKind::Text },
                    choices: f["choices"].as_array().into_iter().flatten().map(st).collect(),
                    on_change: opt(&f["on_change"]),
                }).collect(),
            }),
            other => Widget::EmptyState(format!("unknown widget {other}")),
        }
    }

    fn zone(z: &Value) -> DockZone {
        match z.as_str() {
            Some("left") => DockZone::Left, Some("bottom") => DockZone::Bottom, _ => DockZone::Right,
        }
    }

    fn strings(v: &Value) -> Vec<String> {
        v.as_array().into_iter().flatten().map(st).collect()
    }

    fn workspace_spec(w: &Value) -> WorkspaceSpec {
        WorkspaceSpec {
            id: st(&w["id"]),
            name: st(&w["name"]),
            icon: st(&w["icon"]),
            applies_to: w["applies_to"].as_array().into_iter().flatten().filter_map(|k| match k.as_str() {
                Some("part") => Some(DesignKind::Part), Some("assembly") => Some(DesignKind::Assembly),
                Some("sketch") => Some(DesignKind::Sketch), Some("drawing") => Some(DesignKind::Drawing), _ => None }).collect(),
            ribbon: w["ribbon"].as_array().into_iter().flatten().map(|t| RibbonTab {
                name: st(&t["name"]),
                groups: t["groups"].as_array().into_iter().flatten()
                    .map(|g| RibbonGroup { name: st(&g["name"]), entries: strings(&g["entries"]) }).collect(),
            }).collect(),
            panels: w["panels"].as_array().into_iter().flatten().map(|z| (zone(&z[0]), strings(&z[1]))).collect(),
            builtin_panels: strings(&w["builtin_panels"]),
            on_enter: w["on_enter"].as_str().map(String::from),
            on_exit: w["on_exit"].as_str().map(String::from),
        }
    }

    impl UiGuest for Gridfinity {
        fn describe() -> Declarations {
            let d = panel::declarations();
            Declarations {
                ui_version: d["ui_version"].as_u64().unwrap_or(1) as u32,
                panels: d["panels"].as_array().into_iter().flatten().map(|p| PanelSpec {
                    id: st(&p["id"]),
                    title: st(&p["title"]),
                    zones: p["zones"].as_array().into_iter().flatten().map(zone).collect(),
                    layout: Layout {
                        root: p["layout"]["root"].as_u64().unwrap_or(0) as u32,
                        nodes: p["layout"]["nodes"].as_array().into_iter().flatten().map(|n| Node { widget: widget(&n["widget"]) }).collect(),
                    },
                }).collect(),
                workspaces: d["workspaces"].as_array().into_iter().flatten().map(workspace_spec).collect(),
            }
        }

        fn on_event(_event: UiEvent) -> Result<(), PluginError> {
            // the entry the event names does the work
            Ok(())
        }

        fn on_enter(_workspace: String) -> Result<(), PluginError> {
            Ok(())
        }

        fn on_exit(_workspace: String) -> Result<(), PluginError> {
            Ok(())
        }
    }

    impl DialogGuest for Gridfinity {
        fn update_fields(entry: String, values: String) -> Result<String, PluginError> {
            let values: Value = serde_json::from_str(&values).unwrap_or(Value::Null);
            Ok(match entry.as_str() {
                "edit" => edit_dialog(&values),
                "bin" => bin_dialog(&values),
                _ => json!({}),
            }.to_string())
        }
    }

    bindings::export!(Gridfinity with_types_in bindings);
}
=== plugin/src/lib.rs (lines 2295-2307) ===
    fn big_parts_are_made_in_one_run() {
        // SolidCraft 0.51+ doesn't count its own work (joining cells) against a plugin's time, so
        // nothing is refused for taking long any more: every size the fields allow is built
        for (entry, p) in [
            ("baseplate", json!({"width": 12, "depth": 12, "holes_magnet": true, "holes_screw": true})),
            ("bin", json!({"width": 12, "depth": 12, "holes_magnet": true, "holes_screw": true})),
            ("bin", json!({"width": 12, "depth": 12, "inside": "Eco"})),
            ("bin", json!({"width": 6, "depth": 6, "dividers_x": 10, "dividers_y": 10, "inside_scoop": 10, "inside_label_tab": true})),
            ("drawer", json!({"drawer_width": 1000, "drawer_depth": 1000, "grid": "21 mm (half)", "holes_magnet": true, "holes_screw": true})),
        ] {
            assert!(plan(entry, &p).is_ok(), "{entry} {p}");
        }
    }

=== plugin/src/panel.rs (lines 155-297) ===
}

/// The entries the panel runs, and their effect. `panel` also has a ribbon button.
pub fn entries() -> Vec<(&'static str, &'static str)> {
    let mut v = vec![("panel", "read"), ("panel-refresh", "read"), ("panel-select", "read"),
                     ("panel-show", "edit"), ("panel-delete", "edit")];
    v.extend(presets().into_iter().map(|p| (p.0, "edit")));
    v.extend([("layout-remove", "edit"), ("layout-restore", "edit"), ("settings-change", "edit")]);
    v
}

const PANEL_ID: &str = "parts";

/// The node the Layout tab starts at: after the Quick buttons.
const LAYOUT: usize = 8 + 5;

/// The panel's declarations, as in plugin.json's `runtime.ui`.
pub fn declarations() -> Value {
    let col = |k: &str, l: &str| json!({"key": k, "label": l, "unit": null});
    let mut nodes = vec![
        json!({"widget": {"tabs": [{"label": "Parts", "child": 1}, {"label": "Quick", "child": 6}, {"label": "Layout", "child": LAYOUT}, {"label": "Settings", "child": LAYOUT + 3}]}}),
        // the table, and beside it the settings of the row clicked
        json!({"widget": {"split": {"vertical": false, "first": 5, "second": 4}}}),
        // Select and Delete act on the row picked in the table (SolidCraft 0.53 sends it)
        json!({"widget": {"toolbar": [{"label": "Refresh", "icon": null, "entry": "panel-refresh"},
                                      {"label": "Select in model", "icon": null, "entry": "panel-show"},
                                      {"label": "Delete part", "icon": null, "entry": "panel-delete"}]}}),
        json!({"widget": {"table": {"bind": "/parts", "row_id": "id",
            "columns": [col("name", "Name"), col("kind", "Part"), col("size", "Size"), col("height", "Height"), col("label", "Label")],
            "select": "single", "on_select": "panel-select", "on_edit": null}}}),
        json!({"widget": {"form": {"bind": "/details", "fields": DETAILS.iter().map(|(k, l)|
            json!({"key": k, "label": l, "kind": "text", "choices": [], "on_change": null})).collect::<Vec<_>>()}}}),
    ];
    nodes.push(json!({"widget": {"group": [2, 3]}}));
    let quick: Vec<usize> = (0..presets().len() + 1).map(|i| 7 + i).collect();
    nodes.push(json!({"widget": {"group": quick}}));
    nodes.push(json!({"widget": {"text": "One click makes the part beside what is already in the design. Change a bin afterwards with Edit bin."}}));
    for (entry, label, _, _) in presets() {
        nodes.push(json!({"widget": {"button": {"label": label, "icon": null, "entry": entry}}}));
    }
    assert_eq!(nodes.len(), LAYOUT);
    let n = nodes.len();
    nodes.push(json!({"widget": {"group": [n + 1, n + 2]}}));
    nodes.push(json!({"widget": {"text": "Make a base plate that fits a space that isn't a rectangle: click Remove a cell, then a pocket of a \
        base plate in the model, and it is made again without that cell. Restore all cells: click it, then the plate."}}));
    nodes.push(json!({"widget": {"form": {"bind": "/layout", "fields": [
        {"key": "remove", "label": "Remove a cell", "kind": "selection", "choices": [], "on_change": "layout-remove"},
        {"key": "restore", "label": "Restore all cells", "kind": "selection", "choices": [], "on_change": "layout-restore"},
        {"key": "status", "label": "Result", "kind": "text", "choices": [], "on_change": null},
    ]}}}));
    let n = nodes.len();
    nodes.push(json!({"widget": {"group": [n + 1, n + 2]}}));
    nodes.push(json!({"widget": {"text": "For the parts the Quick tab makes, kept in this design."}}));
    nodes.push(json!({"widget": {"form": {"bind": "/settings", "fields": SETTINGS.iter().map(|(k, l, kind, choices, _)|
        json!({"key": k, "label": l, "kind": kind, "choices": choices, "on_change": "settings-change"})).collect::<Vec<_>>()}}}));
    json!({"ui_version": 1, "panels": [{"id": PANEL_ID, "title": "Gridfinity", "zones": ["bottom", "right"],
        "layout": {"root": 0, "nodes": nodes}}], "workspaces": [workspace()]})
}

/// A Gridfinity workspace beside Design and Render (SolidCraft 0.51.2+): its own ribbon tab with
/// every part, and the panel along the bottom (its Quick tab has the one-click parts).
fn workspace() -> Value {
    json!({"id": "gridfinity", "name": "Gridfinity", "icon": "pattern_rect", "applies_to": ["part", "assembly"],
        "ribbon": [{"name": "Gridfinity", "groups": [
            {"name": "Make", "entries": ["bin", "baseplate", "drawer"]},
            {"name": "Change", "entries": ["edit", "panel"]}]}],
        "panels": [["bottom", [PANEL_ID]]], "builtin_panels": ["browser"], "on_enter": null, "on_exit": null})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_workspace_places_the_panel_and_names_only_command_entries() {
        let d = declarations();
        let w = &d["workspaces"][0];
        assert_eq!(w["panels"], json!([["bottom", [PANEL_ID]]]));
        assert_eq!(d["panels"][0]["id"], PANEL_ID);
        let names: Vec<&str> = entries().iter().map(|e| e.0).chain(["bin", "baseplate", "drawer", "edit"]).collect();
        let mut n = 0;
        for g in w["ribbon"][0]["groups"].as_array().unwrap() {
            for e in g["entries"].as_array().unwrap() {
                assert!(names.contains(&e.as_str().unwrap()), "{e}");
                n += 1;
            }
        }
        assert!(n <= 60);
    }
    use serde_json::json;

    #[test]
    fn rows_say_what_each_part_is() {
        let items = json!({
            "Gridfinity bin 2x1x6": {"entry": "bin", "params": {"width": 2, "depth": 1, "height": 6, "inside": "Eco (thin walls, hollow feet)",
                                                                 "inside_label_text": "M3; M4"}},
            "Gridfinity drawer 400x300": {"entry": "drawer", "params": {"drawer_width": 400, "drawer_depth": 300}},
            "Base": {"entry": "baseplate", "params": {"width": 4, "depth": 3}},
            "gone": null
        });
        let r = rows(&items, None);
        assert_eq!(r.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["Base", "Gridfinity bin 2x1x6", "Gridfinity drawer 400x300"]);
        assert_eq!(r[1], Row { id: "Gridfinity bin 2x1x6".into(), name: "bin 2x1x6".into(), kind: "Eco bin".into(), size: "2 x 1".into(), height: "6 u".into(), label: "M3, M4".into() });
        assert_eq!((r[0].kind.as_str(), r[0].size.as_str()), ("Base plate", "4 x 3"));
        assert_eq!(r[2].size, "400 x 300 mm");
        // a part whose body was deleted in the design is left out
        let bodies = vec!["Base (2)".to_string(), "Base".to_string(), "Gridfinity drawer 400x300 Piece 1".to_string()];
        let there: Vec<String> = rows(&items, Some(&bodies)).into_iter().map(|r| r.id).collect();
        assert_eq!(there, ["Base", "Gridfinity drawer 400x300"]);
        let two = json!({"Bin": {"entry": "bin", "params": {}}, "Bin (2)": {"entry": "bin", "params": {}}});
        let left: Vec<String> = rows(&two, Some(&["Bin (2)".to_string(), "Bin (2) Label".to_string()])).into_iter().map(|r| r.id).collect();
        assert_eq!(left, ["Bin (2)"]);
        assert_eq!(short_name("Gridfinity bin 2x1x6 (83.5 x 41.5 x 46.1 mm)"), "bin 2x1x6");
        assert_eq!(short_name("Base"), "Base");
        assert_eq!(short_name("Gridfinity bin 2x1x6 (83.5 x 41.5 x 46.1 mm) (2)"), "bin 2x1x6 (2)");
        let d = details(&r[1], &items["Gridfinity bin 2x1x6"]);
        assert_eq!(d.iter().find(|(k, _)| *k == "inside").unwrap().1, "Eco (thin walls, hollow feet)");
        assert_eq!(d.iter().find(|(k, _)| *k == "compartments").unwrap().1, "1 x 1");
        assert_eq!(details(&r[0], &items["Base"]).iter().find(|(k, _)| *k == "inside").unwrap().1, "");
    }

    #[test]
    fn quick_parts_take_the_settings() {
        let s = settings(&json!({"magnets": true, "inside": "Eco (thin walls, hollow feet)", "lip": "no"}));
        assert_eq!(s, json!({"magnets": true, "screws": false, "lip": true, "inside": "Eco (thin walls, hollow feet)"}));
        let (_, _, what, preset) = presets().into_iter().find(|p| p.0 == "quick-bin-1x1").unwrap();
        let p = with_settings(what, &preset, &s);
        assert_eq!((p["holes_magnet"].as_bool(), p["inside"].as_str()), (Some(true), Some("Eco (thin walls, hollow feet)")));
        let plate = with_settings("baseplate", &json!({"width": 4}), &s);
        assert!(plate.get("inside").is_none() && plate["holes_magnet"] == true);
    }

    /// plugin.json's panel and entries are the ones made here.
    #[test]
    fn manifest_has_the_panel() {
        let m: Value = serde_json::from_str(include_str!("../../package/gridfinity/plugin.json")).unwrap();
        assert_eq!(m["runtime"]["ui"], declarations());
        let entries = m["runtime"]["entries"].as_array().unwrap();
        for (entry, effect) in super::entries() {
            assert!(entries.iter().any(|e| e["name"] == entry && e["effect"] == effect), "{entry}");
        }
    }
}
=== plugin/src/plate.rs (lines 1-9) ===
//! Baseplates, built so they stay quick in a plugin run.
//!
//! In a plugin run SolidCraft spends time after every command in proportion to how big the
//! bodies it changed are (a command on a 6 x 6 plate costs 8 to 10 s, on a single row well under
//! one), and the whole run must finish in 30 s. So a plate is built from small bodies: one cell,
//! copied into a row; the row gets what every row has (filler at its ends, the tabs and sockets
//! of the seams across X); the row is copied for every row; the first and last rows get what only
//! they have (filler, rounded corners, the tabs and sockets of the seams across Y); and only then
//! are the rows joined, once.

=== plugin/examples/panel_ui.rs ===
//! Prints the panel's declarations and entries, for plugin.json's `runtime.ui` and `entries`.
fn main() {
    let entries: Vec<_> = gridfinity::panel::entries().into_iter().map(|(name, effect)| serde_json::json!([name, effect])).collect();
    println!("{}", serde_json::json!({"ui": gridfinity::panel::declarations(), "entries": entries}));
}

=== plugin/examples/plan.rs ===
//! Print the commands an entry would run, as a SolidCraft script (for timing and debugging):
//! `cargo run --example plan -- bin '{"width":2}'`. `@pattern` and `@created` are left as they are.
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let params: serde_json::Value = serde_json::from_str(a.get(2).map(String::as_str).unwrap_or("{}")).unwrap();
    match gridfinity::plan(&a[1], &params) {
        Ok((_, cmds)) => println!("{}", serde_json::json!({ "commands": cmds })),
        Err(e) => eprintln!("{e}"),
    }
}

=== gen/volumes.json ===
{
  "note": "Volumes (mm3) SolidCraft 0.41.0 reports for plugin runs. 0.5.0 builds the cells differently (one cell made and repeated); every shape here measured the same as 0.4.0 / gen/gridfinity.py to within 1e-6 mm3. half-4x4 and half-open-4x2 were compared from their STL exports instead.",
  "runs": [
    {"entry": "bin", "params": {"width": 2, "depth": 1, "height": 3, "holes_magnet": true, "dividers_x": 1}, "volume": 23799.4611},
    {"entry": "baseplate", "params": {"width": 3, "depth": 2, "holes_magnet": true}, "volume": 38008.2673},
    {"entry": "bin", "params": {"width": 3, "depth": 2, "height": 6, "holes_magnet": true, "holes_screw": true, "dividers_x": 2, "dividers_y": 1}, "volume": 81117.6537},
    {"entry": "bin", "params": {"grid": "21 mm (half)", "width": 3, "depth": 3, "height": 3, "holes_magnet": true}, "volume": 22300.4840},
    {"entry": "bin", "params": {"grid": "custom", "custom_size_x": 40, "custom_size_y": 25, "width": 2, "depth": 1, "height": 3, "holes_magnet": true, "dividers_x": 1}, "volume": 14407.8061},
    {"entry": "baseplate", "params": {"grid": "custom", "custom_size_x": 40, "custom_size_y": 25, "width": 2, "depth": 2, "holes_magnet": true}, "volume": 15414.7768},
    {"entry": "baseplate", "params": {"grid": "custom", "custom_size_x": 40, "custom_size_y": 25, "width": 2, "depth": 2, "bottom": "Open (frame only)"}, "volume": 3893.7821},
    {"entry": "bin", "params": {"grid": "custom", "custom_size_x": 15, "custom_size_y": 15, "width": 2, "depth": 2, "height": 2, "inside": "Solid (for custom cutouts)", "holes_magnet": true}, "volume": 10616.2790},
    {"entry": "baseplate", "params": {"grid": "21 mm (half)", "width": 4, "depth": 4, "holes_magnet": true}, "stl_volume": 30147.235},
    {"entry": "baseplate", "params": {"grid": "21 mm (half)", "width": 4, "depth": 2, "bottom": "Open (frame only)"}, "stl_volume": 4934.795}
  ]
}

=== package/gridfinity/tests/bin-3x2x6.json ===
{
  "entry": "bin",
  "params": {
    "width": 3,
    "depth": 2,
    "height": 6,
    "holes_magnet": true,
    "holes_screw": true,
    "dividers_x": 2,
    "dividers_y": 1
  },
  "expect": {
    "model": {
      "body_count": 1,
      "total": {
        "volume_mm3": 81117.654
      }
    },
    "tolerance": 0.0001
  }
}

=== package/gridfinity/tests/edit-height.json ===
{
  "entry": "edit",
  "design": "one-bin.sc",
  "params": {
    "height": 4,
    "dividers_x": -1,
    "dividers_y": -1,
    "inside_scoop": "Keep",
    "inside": "Keep",
    "holes_magnet": "Keep",
    "holes_screw": "Keep",
    "stacking_lip": "Keep",
    "inside_label_tab": "Keep",
    "inside_label_text": "",
    "bin": [
      {
        "type": "body",
        "name": "Test bin"
      }
    ],
    "cells_x": 0,
    "cells_y": 0,
    "inside_label_text_style": "Keep",
    "inside_label_text_size": -1,
    "inside_label_text_height": 0,
    "inside_label_text_font": ""
  },
  "expect": {
    "reply": {
      "result": {
        "body": "Test bin"
      }
    },
    "model": {
      "body_count": 1,
      "total": {
        "volume_mm3": 13493.482
      }
    },
    "tolerance": 0.0001
  }
}

=== package/gridfinity/tests/edit-unknown-body.json ===
{
  "entry": "edit",
  "design": "one-bin.sc",
  "params": {
    "height": 4,
    "dividers_x": -1,
    "dividers_y": -1,
    "inside_scoop": "Keep",
    "inside": "Keep",
    "holes_magnet": "Keep",
    "holes_screw": "Keep",
    "stacking_lip": "Keep",
    "inside_label_tab": "Keep",
    "inside_label_text": "",
    "bin": [
      {
        "type": "body",
        "name": "Box1"
      }
    ],
    "cells_x": 0,
    "cells_y": 0,
    "inside_label_text_style": "Keep",
    "inside_label_text_size": -1,
    "inside_label_text_height": 0,
    "inside_label_text_font": ""
  },
  "expect": {
    "error": "invalid_input",
    "message": "no settings for \"Box1\""
  }
}

=== package/gridfinity/tests/settings-change.json ===
{
  "entry": "settings-change",
  "params": {"panel": "parts", "event": "change", "path": "/settings/magnets", "row": null, "value": {"flag": true}},
  "expect": {
    "model": {
      "body_count": 0
    }
  }
}

=== package/gridfinity/tests/drawer-800x600-magnets-job.json ===
{
  "entry": "drawer",
  "params": {
    "drawer_width": 800,
    "drawer_depth": 600,
    "printer_x": 256,
    "printer_y": 256,
    "holes_magnet": true,
    "grid": "42 mm (full)",
    "bottom": "Solid"
  },
  "expect": {
    "model": {
      "body_count": 12,
      "total": {
        "volume_mm3": 1771143.444
      }
    },
    "tolerance": 0.0001
  }
}

=== plugin/src/lib.rs (lines 955-1110) ===
pub fn planned_params(cmds: &[Value]) -> Vec<String> {
    cmds.iter().filter(|c| c["command"] == "parameters.add")
        .filter_map(|c| c["params"]["name"].as_str().map(String::from)).collect()
}

impl Runner {
    /// Give the plan's parameters names no parameter in the design has yet: Label_1, Label_2,
    /// ... for the first bin, Bin2_Label_1, ... for the next.
    pub fn name_params(&mut self, planned: &[String], existing: &[String]) {
        let taken = |n: &String| existing.iter().any(|e| e.eq_ignore_ascii_case(n));
        let prefix = (1..).map(|k: u32| if k == 1 { String::new() } else { format!("Bin{k}_") })
            .find(|pre| !planned.iter().any(|p| taken(&format!("{pre}{p}")))).unwrap();
        self.params = planned.iter().map(|p| (p.clone(), format!("{prefix}{p}"))).collect();
    }

    /// The plan's parameter names and the names they got in the design.
    pub fn param_names(&self) -> &std::collections::HashMap<String, String> {
        &self.params
    }

    fn fill_names(&self, v: &mut Value) {
        match v {
            Value::String(s) if s.contains('{') => {
                for (from, to) in &self.params {
                    *s = s.replace(&format!("{{{from}}}"), to);
                }
            }
            Value::Array(x) => x.iter_mut().for_each(|e| self.fill_names(e)),
            _ => {}
        }
    }

    pub fn prepare(&self, c: &Value) -> (String, Value) {
        let name = c["command"].as_str().unwrap_or_default();
        if name == "@pattern" {
            return ("sketch.pattern.rectangular".into(), pattern_args(&c["params"], &self.drawn));
        }
        let mut p = c["params"].clone();
        if let Some(o) = p.as_object_mut() {
            o.remove("@aside");
        }
        let body = |v: &str| self.bodies.get(v).cloned().unwrap_or_else(|| v.to_string());
        for key in ["targets", "bodies", "tools"] {
            if let Some(Value::Array(list)) = p.get(key) {
                let mut out = Vec::new();
                for v in list {
                    match v.as_str() {
                        Some("@created") => out.extend(self.created.iter().cloned()),
                        Some("@aside") => out.extend(self.aside.iter().cloned()),
                        Some("@last") => out.extend(self.created.last().cloned()),
                        Some(s) => out.push(json!(body(s))),
                        None => out.push(v.clone()),
                    }
                }
                p[key] = json!(out);
            }
        }
        for key in ["target", "body"] {
            match p.get(key).and_then(|v| v.as_str()) {
                Some("@last") => p[key] = self.created.last().cloned().unwrap_or(Value::Null),
                Some(s) => p[key] = json!(body(s)),
                None => {}
            }
        }
        // `{Height_units}` in an expression: the parameter's name in the design
        if !self.params.is_empty() {
            for (key, v) in p.as_object_mut().into_iter().flatten() {
                if !(name == "parameters.add" && (key == "expression" || key == "comment")) {
                    self.fill_names(v);
                }
            }
        }
        for key in ["name", "text_expression"] {
            if name == "parameters.add" || name == "sketch.text" {
                if let Some(v) = p.get(key).and_then(|v| v.as_str()).and_then(|v| self.params.get(v)) {
                    p[key] = json!(v);
                }
            }
        }
        if let Some(s) = p.get("sketch").and_then(|v| v.as_str()) {
            if let Some(id) = self.sketches.get(s) {
                p["sketch"] = id.clone();
            }
        }
        (name.to_string(), p)
    }

    pub fn record(&mut self, c: &Value, reply: &Value) {
        let name = c["command"].as_str().unwrap_or_default();
        let reply = reply.get("result").filter(|r| r.is_object()).unwrap_or(reply);
        let made = if name == "sketch.create" { reply.get("sketch") } else { reply.get("feature") };
        if let Some(id) = made.filter(|id| id.is_number()) {
            self.features.push(id.clone());
        }
        match name {
            "@pattern" => self.drawn.clear(),
            "sketch.create" => {
                self.drawn.clear();
                if let (Some(n), Some(id)) = (c["params"]["name"].as_str(), reply.get("sketch")) {
                    self.sketches.insert(n.to_string(), id.clone());
                }
            }
            "sketch.finish" => {}
            n if n.starts_with("sketch.") => {
                if let Some(Value::Array(ids)) = reply.pointer("/created/curves") {
                    self.drawn.extend(ids.iter().cloned());
                }
            }
            _ => {}
        }
        if let Some(Value::Array(made)) = reply.get("created_bodies") {
            // `@created` / `@last`: the copies the last body pattern made
            if name == "solid.pattern.rectangular" {
                if c["params"]["@aside"] == json!(true) {
                    self.aside = made.clone();
                } else {
                    self.created = made.clone();
                }
            }
            // the body this command asked to make, by the name SolidCraft gave it
            if let (Some(asked), Some(Value::String(got))) = (c["params"]["body_name"].as_str(), made.first()) {
                self.bodies.insert(asked.to_string(), got.clone());
            }
        }
    }
}

/// What the design keeps about a part the plugin made (SolidCraft 0.45 and later): the entry and
/// the settings it was made with, the timeline folder and features that make it, and the names
/// its parameters got in the design. `edit` reads it back.
pub fn stored_item(entry: &str, params: &Value, folder: Option<&Value>, features: &[Value],
                   names: &std::collections::HashMap<String, String>) -> Value {
    let mut p = params.clone();
    if let Some(o) = p.as_object_mut() {
        o.remove("floor");
    }
    json!({"entry": entry, "params": p, "folder": folder.cloned().unwrap_or(Value::Null),
           "features": features, "parameters": names})
}

/// The stored part a picked body belongs to: the body itself, or one of its parts (the bodies
/// named `<name> Label`, ...). The longest name wins, so `Bin (2)` is not taken for `Bin`.
pub fn find_item<'a>(items: &'a Value, picked: &str) -> Option<(&'a str, &'a Value)> {
    items.as_object()?.iter()
        .filter(|(k, _)| picked == k.as_str() || picked.starts_with(&format!("{k} ")))
        .max_by_key(|(k, _)| k.len())
        .map(|(k, v)| (k.as_str(), v))
}

/// The stored settings with what was changed in Parameters since: the height (`Height_units`)
/// and the label texts (`Label_1`, ...). `names` maps the plan's names to the design's,
/// `list` is `parameters.list`'s `parameters`.
pub fn with_current_values(params: &Value, names: &Value, list: &[Value]) -> Value {
    let mut p = params.clone();
    let current = |plan_name: &str| names.get(plan_name).and_then(|n| n.as_str())
        .and_then(|n| list.iter().find(|q| q["name"].as_str() == Some(n)));
=== plugin/src/lib.rs (lines 1322-1358) ===
/// The command list for an entry, or a message saying what is wrong with the input.
pub fn plan(entry: &str, params: &Value) -> Result<(String, Vec<Value>), String> {
    let empty = Map::new();
    let joints = get_b(params.as_object().unwrap_or(&empty), &["joint_origins"], false)?;
    match entry {
        "bin" => {
            let o = parse_bin(params)?;
            let mut c = parametric_height(&o, bin_commands(&o));
            if joints {
                c.extend(joint_commands(&o.name, 0.0, &bin_joint_points(&o)));
            }
            Ok((o.name.clone(), c))
        }
        "baseplate" => {
            let o = parse_baseplate(params)?;
            let mut c = baseplate_commands(&o);
            if joints {
                let p = geometry::baseplate_piece(&o);
                c.extend(joint_commands(&o.name, pocket_floor(p.h), &plate_joint_points(&[p])));
            }
            Ok((o.name.clone(), c))
        }
        "drawer" => {
            let o = parse_drawer(params)?;
            let (pl, mut c) = drawer_commands(&o)?;
            if joints {
                let pieces: Vec<plate::Piece> = drawer::pieces(&o, &pl).into_iter().enumerate()
                    .filter(|(i, _)| o.piece == 0 || o.piece as usize == i + 1).map(|(_, p)| p).collect();
                if let Some(h) = pieces.first().map(|p| p.h) {
                    c.extend(joint_commands(&o.name, pocket_floor(h), &plate_joint_points(&pieces)));
                }
            }
            Ok((o.name.clone(), c))
        }
        other => Err(format!("unknown entry `{other}` (use `bin`, `baseplate`, `drawer` or `edit`)")),
    }
}
