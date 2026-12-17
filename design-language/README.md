# SolidCraft plugin design language

How to make a plugin look and read like part of SolidCraft. Written 2026-12-17 from SolidCraft
`main` at `641e72b7` (the plugin docs snapshot in `../reference/` is `7830a1cc`, release v0.66.0).
Every rule here comes from the app's own source, docs or contributor skills; the sources and the
claims behind each rule are in the cortex (`../cortex/claims/design-language.md`,
`../cortex/pages/plugin-design-language.md`).

## The one idea: SolidCraft draws, the plugin chooses

A plugin ships **no drawing code**. Dialogs are drawn from the entry's JSON Schema, panels from a
declarative layout, buttons and menus from the manifest. The host owns layout, theme, spacing,
fonts, focus and the plugin badge, with the same UI kit its own panels use. The plugin UI design
says it plainly: *"No styling hooks of any kind. No colours, sizes, fonts, margins, padding,
alignment, classes or custom drawing."* The upstream generator even refuses a prop named `color`,
`size`, `font`, `margin`, `padding`, `width`, `height`, `style` or `class`.

So a plugin looks native for free, **or it looks foreign through the things it does
control**:

| You control | Gets it right | Section |
|---|---|---|
| Words: names, labels, titles, hints, messages | Title Case for commands, sentence case for the rest, the app's terms | [Words](#1-words) |
| Placement: which tab, group, menu, panel zone | Next to the built-in tools of the same kind | [Placement](#2-placement) |
| Structure: dialog fields, sections, panel layout | The app's patterns: toolbar over a table, one primary action | [Dialogs](#3-dialogs) and [Panels](#4-panels-and-workspaces) |
| Icons | The app's icon style, palette roles and weights | [Icons](#5-icons) |
| Option pictures and live views | Rendered by SolidCraft itself from the option's real result | [Option pictures](#6-option-pictures-and-live-views) |
| Themes and shaders (only if that is the plugin) | Built-in theme format, readable contrast | [Themes and shaders](#7-themes-and-shaders) |

## 1. Words

**Case.** SolidCraft writes command labels in Title Case and everything else in sentence case
(`docs/localization.md`, "Case"). For a plugin that means:

| Text | Case | Examples from the app and its examples |
|---|---|---|
| Plugin `name` | Title Case | Plate Maker, Job List |
| Entry `label`, slot `label`, `ribbon_groups` label (what the ribbon and menus show) | Title Case | Home View, Center of Mass, Spur Gear |
| Dialog field `title`, section heading, `oneOf` option title | sentence case | Tool diameter, Center of mass |
| Panel `title`, table column label | sentence case | Jobs, Design properties |
| Buttons inside a panel, `x-solidcraft-submit-label` | sentence case | Restore page defaults, Make gear |
| `description`, hints, messages, errors | sentence case, full sentences | Retracts fully after each peck. |

Two buttons on one page never differ only by case; give them different words. (One upstream doc
example uses `"Create Sign"` for a submit label; the localization rule wins.)

**No ellipsis in your labels.** The Plugins menu appends `…` to every entry that opens a dialog
(`plugin_menu.rs`). Write `Spur Gear`, not `Spur Gear...`.

**Use the app's terms.** SolidCraft's glossary (`docs/book/src/reference/glossary.md`) fixes one
English word per idea: body, component, sketch, construction plane, browser, timeline. Say
"body", not "solid" or "part", when you mean a body. English text is US spelling (Center, Color);
the app keeps UK spellings in a separate catalog, but **the host never translates plugin text**,
so write one clear US-English string.

**Units belong to the field, not the label.** Give a length `"unit": "mm"`; the dialog then shows
it in the design's units, accepts `2*3` or `1/4 in`, and the plugin still receives millimetres.
Never write "Width (mm)". Use `x-solidcraft-unit-from` for a field whose unit is a choice.

**Lengths of text.** Labels are one line and at most 80 characters (60 for a submit label). Keep
ribbon labels to one or two words: the ribbon is dense.

**Words seen in real use** (eight plugins recorded in the cloud app, 2026-12-17):

| Keep | Avoid |
|---|---|
| A refusal that names the fix: "no hole fits: make the plate larger, or the wall or corner rounding smaller" (Voronoi Cutouts) | Raw JSON shown to a person: `{"filter":"Bendable","rows":56,...}` (SendCutSend's panel entry) |
| One line under the field in trouble, warnings first: "⚠ Too steep: sides about N° (max M°). Less depth, or see below." (Curve Generator's code) | Internal codes: "finding 1 is MACH-UNDERCUT; this fix is for MACH-HOLE-FLAT-BOTTOM" (Machinability) |
| Field help from the `description`, shown on hover (Sprockets) | A name left stale: the body became "Spur Gear m2 z14", History still says "z30 2" (First Gear Maker) |
| A stale state said plainly: "The panel shows the rating of another open design: press Rate again to rate this one." (Machinability) | "Body is outside the values it allows." for an empty field; a preview that vanishes with no word (openGrid) |

The rule behind both columns: say what happened and what to do, with the field's own name; never
show codes, JSON or ids to a person; update every name you show after an edit; when something is
slow or stale, say so on screen. A refusal is the same text for a person and for an agent, so
these words serve both.

## 2. Placement

Put the plugin where a user looks for that kind of tool (the ribbon's tabs and sections are listed
in `docs/ribbon-layout.md`).

- **Default:** every entry gets a button in the Model tab's **Plugins** group and a row in the
  Plugins menu. That is right for a first plugin.
- **A slot named for another Design tab** (Surface, Assemble, Insert, Inspect, Manage, View, Sketch,
  Sheet Metal, Weldments) adds a group named for the plugin in that tab. A measuring tool belongs
  in Inspect; a part generator in Insert or Model. Set `"model_group": false` if it should not also
  stay in the Model tab's Plugins group.
- **`menu` slot `File` or `Help`** for file-like or help-like entries (an exporter's companion, an
  "about" page). Other menu names add nothing.
- **More than three related entries:** put them behind one button with `ribbon_groups`
  (Title Case label, optional icon, `"-"` for a separator line). Built-in sections work the same
  way: a few promoted buttons and the rest in the section's menu.
- **Entries only an agent or script should call:** `"host_ui": false`. **Entries that only
  serve a panel** are left out of the ribbon automatically.
- **An action with no settings:** `"x-solidcraft-dialog": false` on an empty `input_schema`,
  so the button runs at once, like a built-in toggle.
- **A whole mode** (CAM, rendering, a generator with many tools): a plugin workspace with its own
  ribbon (at most six tabs, 60 entries), named with a noun like the built-in ones
  (Design, Manufacture), using a host icon such as `ws_design`.

## 3. Dialogs

A dialog is the entry's `input_schema`, drawn with the same rows as built-in dialogs. To make it
read like one:

- Order the fields deliberately: `"x-solidcraft-field-order": "declared"`.
- Most important first, with defaults that produce a sensible result on the first Run.
- Group a long dialog with `x-solidcraft-section` headings (sentence case); with
  `"x-solidcraft-sections": "collapsible"`, fold advanced sections with
  `"x-solidcraft-section-open": false`.
- Use the app's field kinds instead of inventing text conventions: a string `oneOf` for a choice
  (with an `x-solidcraft-icon` for a mode or an `x-solidcraft-image` for a thing, see
  [Option pictures](#6-option-pictures-and-live-views)), `x-solidcraft-selection` for picking
  geometry, `x-solidcraft-font` for fonts.
- Show a field only when it applies: `x-solidcraft-visible-when` hides a field,
  `x-solidcraft-when` on a `oneOf` option hides that option, `x-solidcraft-defaults` changes a
  default when another field changes (Sprockets: the standard narrows the chain list; a square bore
  hides Keyway). Prefer this to a long form folded into sections. These act in the dialog only: an
  agent sees the whole schema, so its error for a hidden choice must still make sense.
- Explain and calculate in the dialog that builds, not in a separate step: the dialog hook
  (`update-fields`) suggests values as field defaults and writes one hint line per field, and the
  preview shows the result as you choose. Curve Generator's `src/edit.rs` (`dialog_patch`) is a
  good model.
- Offer a **Preview** where the entry builds geometry, as built-in tools do.
- `x-solidcraft-help` adds a "More about this field" link; use it instead of long hint text.
- Leave the Run button as it is, or give it a short sentence-case verb phrase with
  `x-solidcraft-submit-label` ("Make gear").

## 4. Panels and workspaces

The host draws panels with the same widgets as any docked panel, adds the panel header and the
plugin badge, and docks them where you allow (`zones`: `right`, `bottom`, ...).

- **Shape:** follow the official `job-list` example, which mirrors built-in panels: a `toolbar` of
  short verbs over a `table` (or list), edit through the entry's form (`forms@0.1`), state in the
  design (`storage@0.1`). An `empty-state` when there is nothing yet.
- **Size:** set `default_height` for a short panel (a button row over a few rows); otherwise
  it opens 320 points tall. `"initially_visible": false` for a panel that only makes sense after a
  command runs.
- **Emphasis is semantic, not visual:** in a `controls` tree (UI version 2, preview), a button is
  `normal` or `primary` (one primary per panel: its main action), a label's `role` is `note`,
  `hint` or `heading`. That is the whole styling vocabulary.
- **Toolbar and panel button icons** may name a host icon or a package SVG; use the *flat*
  (monochrome `currentColor`) style there, like the app bar. Without an icon the button shows its
  label alone, which is fine.
- **Errors:** do not draw your own error area. When a run fails the host shows a banner with Copy
  and close at the top of each of the plugin's panels.
- **Ids:** plugin, panel, node and entry ids are lowercase letters, digits and dashes
  (`set-coolant`); the command is always `<plugin-id>.<entry>`.

## 5. Icons

An icon is the part of a plugin most likely to look foreign. The host **refuses** an SVG it cannot
draw as an app icon (the plugin then gets the generic plugin icon), and draws an accepted one with
the theme, so the same file follows light, dark and colour-vision modes.

### What the host accepts (else refused)

- `viewBox="0 0 64 64"` on the `<svg>` tag; at most 64 KiB; at most 64 images per package; a
  plain relative path ending in `.svg` (letters, digits, `.`, `_`, `-`).
- Elements: `svg`, `title`, `defs`, `g`, `path`, `circle`, `mask`, `clipPath`. No `rect`,
  `line`, `ellipse`, `polygon`, `text`, `use`, `image`, `style`.
- Path data: absolute `M L C Q A Z` only (no `m`, `h`, `v`, `s`, `t`).
- Every `fill` and `stroke` is `none`, `currentColor` or one of the palette's role colours below
  (`white`/`black` only inside a mask).

### What the host silently does differently from a browser

These are the traps: the file passes the check and still draws wrong.

- **The default fill is `none`**, not black. A path with no `fill` and no `stroke` draws nothing.
- **Paint is not inherited from `<g>`.** Put `fill`, `stroke`, `stroke-width` and the line caps on
  every `path` and `circle`.
- **`transform`, `style` and `class` are ignored.** Bake transforms into the coordinates.
- **A missing `stroke-width` is 1**, a hairline next to the app's 2.55.
- **A dashed stroke in a non-blue role is drawn in the guide colour.**

### The palette: roles, not colours

Write the *source* hex; the host swaps in the theme's value. Workspace accents (green Sketch, red
constraints, orange Surface) are assigned by the app per icon id and are not available to plugin
icons, so a plugin icon uses the grey and blue roles.

| Role | Write this hex | Light | Dark | Use |
|---|---|---|---|---|
| line | `currentColor` | #34465b | #dbe4ee | Monochrome line art on the background (flat toolbar icons) |
| ink | `#34465b` | #34465b | #1f2021 | Outlines and details drawn over a fill |
| passive-1 | `#e2e8ef` | #e2e8ef | #8da3c3 | Top / lightest grey face |
| passive-2 | `#b8c3cf` | #b8c3cf | #6d81a2 | Screen-left grey face |
| passive-3 | `#8e9faf` | #8e9faf | #546782 | Screen-right grey face |
| active-1 | `#b9ddf8` | #b9ddf8 | #4ea1dc | Pale result face |
| active-2 | `#328bd3` | #328bd3 | #3287d1 | Medium result face |
| active-3 | `#236ead` | #236ead | #2976b8 | Strong blue action or result stroke |
| guide | `#6f879c` | #6f879c | #8093a4 | Sparse construction references |
| gap | `#ffffff` | erases to transparency | | Knockout under an overlaid arrow or badge |

(`#34465b` is both `ink` and `line`; the host reads it as `ink`, which turns near-black in the
dark theme. Line art standing on the background must use `currentColor`.)

### The style

From the app's binding icon style guide (`crates/look/icons/STYLE_GUIDE.md`):

1. **Pick the category** and copy its shape language:
   - *Solid or modelling feature:* one isometric volume; grey reference geometry, blue
     change or result.
   - *Construction or analysis:* sparse grey references and one blue result.
   - *Document or utility:* a compact object; grey fill, dark outline, a restrained blue cue.
   - *Panel toolbar or navigation:* monochrome `currentColor`, no filled faces.
2. **Weights:** geometry outline **2.55**, action stroke **4.25**, navigation (flat) **5.6**,
   guides 2.0 to 2.55. Round caps and round joins on every stroke.
3. **Geometry:** keep the drawing centred on (32,32) and inside 3 to 61. Isometric, never
   perspective; 30 degree diagonals; faces shaded top passive-1, left passive-2, right passive-3.
   The canonical cube's corners are back-top (32,5), left-top (8.62,18.5), front-top (32,32),
   right-top (55.38,18.5), left-bottom (8.62,45.5), front-bottom (32,59), right-bottom (55.38,45.5).
4. **One base object plus one cue.** No text, gradients, shadows, bitmaps or hatching. "Add" or
   "new" is a blue circle with a punched-out plus (a mask), at the lower right.
5. **Read it at 16 and 24 px, in both themes.** If the operation is not clear at 16 px, simplify.

### Tools in this folder

- [`check_icons.py`](check_icons.py) (Python 3.11+, standard library): mirrors the host's
  refusals (`error`) and flags the silent traps and style slips (`style`).
  `python3 check_icons.py path/to/package/icons`. Tested on all 583 app icon masters (0 refused)
  and on the 10 icons in the community packages in `../examples` (0 refused; Gridfinity's use
  1.2-1.9 hairlines, Airfoil Sketch's carry `width`/`height`).
- [`kit/extent_icons.py`](kit/extent_icons.py): draws option icons from code, here the two
  Extent modes of Voronoi Cutouts (an isometric slab in the passive greys, the opening's walls in
  the active blues; Through all shows the background, Depth a pale floor). Both pass
  `check_icons.py` and `plugin check` and were seen in the real dropdown
  ([preview](kit/extent-preview.png)). Copy it for another pair of modes.
- [`kit/preview_icons.js`](kit/preview_icons.js): any SVGs at 64/24/16 px on the light and dark
  themes, with the dark palette swapped in, as a PNG (Playwright).
- [`icon-starters/`](icon-starters/): three starters drawn to these rules, to copy and edit:
  `solid-create.svg` (canonical cube + "new" badge), `utility-document.svg`, `flat-list.svg`
  (toolbar glyph). [`preview.png`](icon-starters/preview.png) shows them beside the app's own
  `box`, `new` and `save` and two community icons, at 64/24/16 px in the light and dark themes.

## 6. Option pictures and live views

A choice is shown in one of two ways, and the kind of choice decides which:

- **A mode** (through or blind, inside or outside, left or right) gets an `x-solidcraft-icon` on
  each `oneOf` option. The dropdown draws it at about 16 px, so it must read as a silhouette: one
  base object and one cue, drawn to the icon rules above. Icons show only when **every** option
  of the choice has one that passes.
- **A thing** (an object, a profile, a pattern, a part) gets an `x-solidcraft-image`: a PNG or
  JPEG, at most 1024 × 1024 and 512 KiB; the host keeps at most 512 px a side. With pictures on
  every option the dropdown becomes a grid with search and a large picture of the highlighted
  option (For Scale). `x-solidcraft-swatch` (≤ 256 px, 128 recommended) is for materials.

**Make pictures with SolidCraft, never draw them.** A picture in another style is the quickest way
to look foreign. Run the plugin's own entry once per option and let SolidCraft render the result:
[`kit/render_options.py`](kit/render_options.py) does it with `solidcraft-cli snapshot
--transparent --no-grid --no-axes --view iso --width 512 --height 512`. The picture is then the
option's real result in the viewport's own look, and cannot drift from what the option makes.
Use one camera for the whole set, at the angle that shows the shape (a profile from the side, a
pattern from above). For Scale's shipped pictures turned out to be made this way, which is why its
grid looks native; ours differed only by camera.

**Teach inside the choosing step.** A picture tells what an option is; the live view tells what it
does here. Keep both in the dialog that builds: the hint line and the preview update as each
choice is made, so there is no separate Help or calculate step. When a preview is slow (8 to 20 s
was common on the cloud app), say so: a blank viewport reads as broken.

## 7. Themes and shaders

Only if the plugin *is* a look.

- **A theme** (`themes@0.1`) is a `solidcraft-theme/1` JSON file, the format of the built-in
  themes (`crates/look/themes/*.json`, 25 of them): `name`, `base` (`dark` or `light`), `colors`
  keyed by token (`accent`, `panel`, `text`, `border`, `dialog_bg`, ...), optional
  `icon_palette` overrides for the roles above. Start from the built-in theme nearest to yours and
  change values, so every token is set. Keep text readable on its panels (the app's theme crate
  checks token pairs for WCAG contrast).
- **A shader** (`shaders@0.x`) draws a view background, a tint, or the backing of see-through
  panels. The app draws the panel's theme fill and its controls over the shader's output, so a
  panel shader should stay a backdrop: subtle, low contrast, with a strength setting (the official
  Frost example has a single "Tint" slider, default 0.2).

## Checklist before publishing

- [ ] Plugin name and every ribbon/menu label in Title Case; titles, headings, panel text and
      messages in sentence case; no `...` at the end of labels.
- [ ] The app's terms (glossary); US spelling; no units in labels (`unit` on the field).
- [ ] Entries placed in the tab where the matching built-in tools are; related entries in a
      `ribbon_groups` button; agent-only entries `host_ui: false`.
- [ ] Dialog fields in a deliberate order with working defaults; sections for long dialogs.
- [ ] Panels: toolbar over table, one `primary` action at most, sensible `default_height`.
- [ ] Every icon passes `check_icons.py` with no errors, looks right at 16 px in light and dark.
- [ ] Fields appear only when they apply; hints and the preview update as values are chosen.
- [ ] Modes have icons on every option or none; things have pictures rendered by SolidCraft from
      the option's own result, one camera per set, transparent, 512 px.
- [ ] No codes, JSON or ids in any text a person sees; names updated after an edit; refusals name
      the field and the fix.
- [ ] `solidcraft-cli plugin check` reports no missing or invalid images.

## Sources

Upstream `tangency-labs/solidcraft` at `641e72b7` (2026-12-17): `docs/design/plugin-ui.md`,
`docs/plugins.md`, `docs/localization.md`, `docs/ribbon-layout.md`, `docs/plugin-themes.md`,
`docs/plugin-panels.md`, `crates/look/icons/STYLE_GUIDE.md`, `crates/color/inputs/palette.toml`,
`crates/icon-svg/src/lib.rs`, `crates/craft-plugin/src/images.rs`, `crates/engine/src/plugin/check.rs`,
`crates/ui-egui/src/plugin_menu.rs`, `crates/ui-kit/plugin-ui/controls.md`,
`.agents/skills/solidcraft-ui/SKILL.md`, `.agents/skills/solidcraft-ui-text/SKILL.md`. Examples:
`../examples/official/job-list`, `../examples/community/gridfinity`, `airfoil-sketch`.
Option pictures and words: `docs/plugins.md` (option icons, `x-solidcraft-swatch`,
`x-solidcraft-image`); Curve Generator's `src/edit.rs` (github.com/trentster/curve-generator);
For Scale, Sprockets, openGrid, First Gear Maker, SendCutSend and Machinability from the Workshop,
recorded in the cloud app (0.67) on 2026-12-17 with `../tools/cloud-app/record.py`.
