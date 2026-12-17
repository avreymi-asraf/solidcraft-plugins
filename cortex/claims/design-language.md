---
type: claims
---
# Design language: how a plugin looks and reads like SolidCraft

What the host draws for a plugin and what the plugin still chooses: words and case, placement, panel emphasis, icons (the SVG the host accepts, how it draws it, the app's icon style).

## host-draws-all-plugin-ui
The host supplies all drawing, theme colours, plugin badges and panel headers for a plugin, and draws plugin panels with the same widgets as any docked panel.
- status: checked
- basis: Vendor reference and the vendor's design note, both first-hand and from the same maintainers (not independent); the design note is a proposal, part prototype, not shipped behaviour.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Plugin workspaces", paragraph after the example
    > The host supplies all drawing, theme colours, plugin badges and panel headers, and draws the panels with the same widgets as any docked panel.
  - [[sources/solidcraft-plugin-ui-design-641e72b7]], "The model"
    > **The host owns layout, theme, spacing, focus, scroll and the text cursor.**
- conditions: Docs at 7830a1cc (v0.66.0); design note at main 641e72b7 (2026-12-17).

## no-styling-hooks
The design for UI version 2 plugin panels has no styling hooks (no colours, sizes, fonts, margins, padding, alignment or classes); the only visual choices are semantic: a button's `normal`/`primary` tone, a label's `note`/`hint`/`heading` role, and colour roles such as `accent` or `warn`.
- status: checked
- basis: The vendor's design note for UI version 2 panels, first-hand; one source, a proposal with a prototype, not a description of a shipped host.
  - [[sources/solidcraft-plugin-ui-design-641e72b7]], "The model"
    > **No styling hooks of any kind.** No colours, sizes, fonts, margins, padding, alignment, classes or custom drawing. The only choices are the semantic ones the kit itself offers: a button is `normal` or `primary`, a label's `role` is `note`, `hint` or `heading`, a colour is a role (`accent`, `warn`, `series-3`).
  - [[sources/solidcraft-plugin-ui-design-641e72b7]], "Where the vocabulary comes from"
    > The xtask also refuses a prop named like styling (`color`, `colour`, `size`,
- conditions: Main 641e72b7 (2026-12-17). The `controls` panel (UI version 2) is a preview.

## plugin-text-not-translated
In the plugin UI design, the host never runs a plugin's labels through its own message catalogues, and plugin text is never a link.
- status: checked
- basis: The vendor's design note (a proposal), first-hand; one source.
  - [[sources/solidcraft-plugin-ui-design-641e72b7]], "The model"
    > **Plugin text stays the plugin's.** The host never runs plugin labels through its own message catalogues, and text is never a link.
- conditions: Main 641e72b7 (2026-12-17).

## app-case-rule
In SolidCraft's own English UI, command labels (menus, toolbar, command palette, shortcut list) are in Title Case and all other text (buttons, links, settings, rows, headings, tooltips) is in sentence case.
- status: checked
- basis: The vendor's localization doc, first-hand; one source. It states the app's convention, not a rule for plugins.
  - [[sources/solidcraft-localization-641e72b7]], "Case"
    > are in title case: "Home View", "Center of Mass". All other English text is in sentence case:
- conditions: Main 641e72b7 (2026-12-17).

## buttons-never-differ-only-by-case
SolidCraft's localization rule says two buttons on one page must not differ only by letter case; they get different words.
- status: checked
- basis: The vendor's localization doc, first-hand; one source. A writing rule, not an observation of the app.
  - [[sources/solidcraft-localization-641e72b7]], "Case"
    > on one page never differ only by case; give them different words.
- conditions: Main 641e72b7 (2026-12-17).

## plugins-menu-adds-ellipsis
The Plugins menu appends an ellipsis character (`…`) to the title of each plugin entry row itself, so a label that already ends in an ellipsis shows two.
- status: checked
- basis: The host's source, read by us; first-hand, one line. Not run.
  - [[sources/solidcraft-icon-host-code-641e72b7]], `crates/ui-egui/src/plugin_menu.rs` line 1283
    > let mut item = Item::action(&format!("entry:{p}:{e}"), &format!("{}…", command_title(plugin, entry)), icon);
- conditions: Main 641e72b7 (2026-12-17). Only the Plugins menu row is shown here; ribbon buttons were not read.

## icon-viewbox-checked-in-svg-tag
The host refuses a plugin image whose opening `<svg>` tag lacks `viewBox="0 0 64 64"`, with the reason that the app's icons have that view box.
- status: checked
- basis: The host's source, first-hand.
  - [[sources/solidcraft-icon-host-code-641e72b7]], `crates/craft-plugin/src/images.rs`, `source`
    > return Err("its <svg> needs viewBox=\"0 0 64 64\", as the app's icons have".into());
- conditions: Main 641e72b7 (2026-12-17); same rule in the 7830a1cc docs ([[claims/dialogs-and-inputs#icon-svg-subset]]).

## icon-default-fill-none
In the host's icon parser, a `path` or `circle` with no `fill` attribute is unfilled (fill `none`), unlike a browser, which fills it black.
- status: checked
- basis: The host's shared icon parser, read by us; first-hand. The browser default is general SVG knowledge.
  - [[sources/solidcraft-icon-host-code-641e72b7]], `crates/icon-svg/src/lib.rs`, node construction
    > self.parse_paint(t.get("fill").or(Some("none")), in_mask)?
- conditions: Main 641e72b7 (2026-12-17). Inside a mask, a missing fill is also none.

## icon-group-paint-not-inherited
The host's icon parser reads only `clip-path` and `opacity` on a `<g>`; `fill`, `stroke` and stroke attributes on a group are not passed to its children.
- status: checked
- basis: The host's shared icon parser, read by us; first-hand. Shown by what the `g` branch reads; there is no inheritance code in the excerpt.
  - [[sources/solidcraft-icon-host-code-641e72b7]], `crates/icon-svg/src/lib.rs`, the `("g", false)` branch
    > stack.push(Frame::Group { clip, opacity, items: Vec::new() });
- conditions: Main 641e72b7 (2026-12-17).

## icon-stroke-width-defaults-to-1
In the host's icon parser a stroke with no `stroke-width` is drawn 1 unit wide on the 64-unit grid, thinner than any of the app's stroke weights.
- status: checked
- basis: The host's shared icon parser, first-hand; the weights come from the palette file.
  - [[sources/solidcraft-icon-host-code-641e72b7]], `crates/icon-svg/src/lib.rs`, node construction
    > width: t.get("stroke-width").and_then(|w| w.parse().ok()).unwrap_or(1.0),
  - [[sources/solidcraft-icon-palette-641e72b7]], `[strokes]`
    > geometry = 2.55
- conditions: Main 641e72b7 (2026-12-17).

## icon-dashed-nonblue-becomes-guide
The host draws a visible dashed or dotted stroke (`currentColor` or a non-blue role) in the guide colour; strokes in an `active-*` blue role, the `gap` knockout, and strokes inside a mask keep their paint.
- status: checked
- basis: The host's shared icon parser, first-hand.
  - [[sources/solidcraft-icon-host-code-641e72b7]], `crates/icon-svg/src/lib.rs`, node construction
    > // Non-blue dotted/dashed references share the guide colour.
- conditions: Main 641e72b7 (2026-12-17).

## ink-and-line-share-a-hex
The `ink` and `line` icon roles have the same source hex `#34465b`; the host maps that hex to the first role, `ink`, whose dark-theme value is near-black `#1f2021`, so line art on the background must use `currentColor` (the `line` role, `#dbe4ee` in dark) to stay visible.
- status: checked
- basis: The palette file and the parser, first-hand; the conclusion is our reading of the two together (the check builds roles in palette order and takes the first matching hex). Not observed in the app.
  - [[sources/solidcraft-icon-palette-641e72b7]], `[roles.ink]` and `[roles.line]`
    > [roles.ink]        # outlines and details drawn over a face
  - [[sources/solidcraft-icon-palette-641e72b7]], `[roles.line]`
    > [roles.line]       # line art that sits directly on the UI background (SVG: currentColor)
  - [[sources/solidcraft-icon-host-code-641e72b7]], `crates/icon-svg/src/lib.rs`, `parse_paint`
    > .position(|h| *h == lower)
- conditions: Main 641e72b7 (2026-12-17). A theme's `icon_palette` may override the display values.

## icon-categories
SolidCraft's icon style has fixed categories with their own shape language: solid/modelling features (one isometric volume, grey reference, blue result), construction/analysis, sketch/constraints, documents/utilities (grey fill, dark outline, restrained blue cue), application bar/navigation (monochrome `currentColor`, no filled faces) and workspaces.
- status: checked
- basis: The app's binding icon specification, first-hand; one source.
  - [[sources/solidcraft-icon-style-guide-641e72b7]], "First choose the category", table
    > | Solid / modelling feature | One substantial isometric volume; grey reference geometry, blue change/result |
  - [[sources/solidcraft-icon-style-guide-641e72b7]], same table
    > | Application bar / navigation | Simple monochrome `currentColor`, no filled modelling faces |
- conditions: Main 641e72b7 (2026-12-17). Written for the app's own masters.

## icon-stroke-weights
The app's icons use three stroke weights on the 64-unit grid, geometry outline 2.55, action 4.25 and navigation 5.6 (parameters 4.2), always with round caps and round joins.
- status: checked
- basis: The icon specification and the palette file, first-hand, same maintainers.
  - [[sources/solidcraft-icon-style-guide-641e72b7]], "Exact common measurements"
    > Geometry outline: **2.55**; action / Sketch stroke: **4.25**; navigation: **5.6**.
  - [[sources/solidcraft-icon-style-guide-641e72b7]], "Exact common measurements"
    > Every stroke has round caps and round joins.
- conditions: Main 641e72b7 (2026-12-17). Sparse guides may use 2.0 to 2.55.

## icon-isometric-shading
App icons draw solids in a fixed isometric projection with no perspective, shading faces top passive-1, left passive-2, right passive-3, and never swap them.
- status: checked
- basis: The icon specification, first-hand; one source.
  - [[sources/solidcraft-icon-style-guide-641e72b7]], "Canonical grey cube"
    > Default passive fills are **top P1, left P2, right P3**. Never swap
- conditions: Main 641e72b7 (2026-12-17). The canonical cube's screen corners are listed in the same section.

## icon-detail-limits
App icons carry no ornamental layers, shadows, gradients, text, bitmaps or micro-hatching, and a "new" cue is a blue circle with a background-punched plus.
- status: checked
- basis: The icon specification, first-hand; one source.
  - [[sources/solidcraft-icon-style-guide-641e72b7]], "Exact common measurements"
    > No ornamental layers, shadows, gradients, text, bitmap inserts or micro-hatching.
  - [[sources/solidcraft-icon-style-guide-641e72b7]], "Arrows, overlap and detail"
    > Badge vocabulary: a blue circle with a background-punched plus, as in `new` and
- conditions: Main 641e72b7 (2026-12-17).

## accents-come-from-ids-not-svg
In the app's icon rules, workspace accent colours (orange Surface, green Sketch, red constraints, yellow Mesh) are resolved at draw time through palette.toml, aliases and icon-accent entries keyed by icon id; authors must never recolour an SVG for an accent, and the accented parts keep the `active-*` blue source roles.
- status: checked
- basis: The icon specification, first-hand; one source.
  - [[sources/solidcraft-icon-style-guide-641e72b7]], "Colour and semantic roles"
    > The source hexes identify paint roles, not the displayed colour. **Never recolour an
- conditions: Main 641e72b7 (2026-12-17). Whether a plugin icon can receive an accent is not stated; nothing in the plugin docs offers one.

## mirror-accepts-app-and-community-icons
A Python mirror of the host's icon checks (design-language/check_icons.py) refused none of the 583 app icon masters (33 had style findings) and none of the 10 icons in the four community packages here that ship icons; in those packages the only findings were style ones: Gridfinity's icons use 1.16 to 1.88 strokes and Airfoil Sketch's carry `width`/`height` on `<svg>`.
- status: checked
- basis: Our own run, observed; one run. The mirror is ours and not the host itself; `solidcraft-cli plugin check` was not available.
  - [[sources/experiment-check-icons-2026-12-17]], run log
    > 583 files, 0 refused, 33 with style findings
  - [[sources/experiment-check-icons-2026-12-17]], Gridfinity run
    > style: stroke-width 1.16 is a hairline at 16-24 px
- conditions: 2026-12-17, Linux x86_64, Python 3.13; rules mirrored from solidcraft 641e72b7; community packages as snapshotted in examples/.
