---
type: source
kind: code
origin: "tangency-labs/solidcraft, crates/color/inputs/palette.toml"
published: "unknown"
captured: 2026-12-17
location: "tangency-labs/solidcraft@641e72b7 crates/color/inputs/palette.toml lines 1-100"
version: 641e72b7
read: part
route: file
---
# Icon colour roles and stroke weights (palette.toml, 641e72b7)

## Notes
**What it is and what it can establish:** The colour authority for icons: each role's stable source hex and its light and dark display values, the stroke weights, and the accent ramps. It establishes the values at this commit.

**Where it got its information:** First-hand.

**Limits:** main 641e72b7; themes may override display values through `icon_palette`.

**Left out:** Lines after 100 (the rest of the accent ramps, colour-vision variants, icon-accent assignments).

## Text
# Icon colour roles. Artwork in svg/ uses the stable source hex values below (or `currentColor`
# for the `line` role); the generator maps each identifier to its role and the app resolves the role to the
# value for the active theme. `source` is the stable SVG identifier; edit only light/dark
# display values or accent ramps to recolour finished artwork without modifying SVGs.
# Dark theme: outlines become light and passive faces keep their shading order.
# Accent entries match the corresponding blue entry's OKLab lightness in both themes.
# Non-blue dotted/dashed references use roles.guide, without workspace overrides.
# Active blue source strokes retain their semantic accent, including dashed results.

[roles.ink]        # outlines and details drawn over a face
source = "#34465b"
light = "#34465b"
dark  = "#1f2021"
[roles.line]       # line art that sits directly on the UI background (SVG: currentColor)
source = "#34465b"
light = "#34465b"
dark  = "#dbe4ee"
[roles.passive-1]  # passive geometry, lightest face
source = "#e2e8ef"
light = "#e2e8ef"
dark  = "#8da3c3"
[roles.passive-2]
source = "#b8c3cf"
light = "#b8c3cf"
dark  = "#6d81a2"
[roles.passive-3]  # darkest passive face
source = "#8e9faf"
light = "#8e9faf"
dark  = "#546782"
[roles.gap]        # erases earlier artwork to transparency; light/dark retained for legacy schema only
source = "#ffffff"
light = "#ffffff"
dark  = "#1e2530"
[roles.guide]      # construction and guide dots
source = "#6f879c"
light = "#6f879c"
dark  = "#8093a4"
[roles.active-1]   # changed or result geometry, palest face
source = "#b9ddf8"
light = "#b9ddf8"
dark  = "#4ea1dc"
[roles.active-2]
source = "#328bd3"
light = "#328bd3"
dark  = "#3287d1"
[roles.active-3]   # strongest blue: strokes and accents
source = "#236ead"
light = "#236ead"
dark  = "#2976b8"

# Simultaneous component colours for inspection icons; existing workspace ramps stay unchanged.

[roles.component-orange-1]
source = "#f1d2af"
light = "#f1d2af"
dark = "#ba8f6a"

[roles.component-orange-2]
source = "#c06f00"
light = "#c06f00"
dark = "#b86f04"

[roles.component-orange-3]
source = "#a45000"
light = "#a45000"
dark = "#95682d"

[roles.component-yellow-1]
source = "#e5d99b"
light = "#e5d99b"
dark = "#a9985f"

[roles.component-yellow-2]
source = "#a28200"
light = "#a28200"
dark = "#9a8100"

[roles.component-yellow-3]
source = "#826700"
light = "#826700"
dark = "#857100"

[strokes]          # on the 64 grid
geometry = 2.55
action = 4.25
navigation = 5.6
parameters = 4.2

# Accent colours. An accent replaces the roles it lists (normally the three `active-*` blues), so
# an icon keeps its drawing and only changes colour: "extrude" in the Solid accent and
# "surface_extrude" (see aliases.toml) are the same artwork in orange. Roles an accent does not
# list keep their base value. Edit hex values here; nothing else needs to change.
# Shared accent definitions: Solid uses the base palette; Surface uses orange,
# Form purple, Mesh yellow, Sketch green, constraints red and Sketch construction orange.
# This is the single colour authority for SVGs, semantic UI tokens and the review page.
# Active-3 is the primary stroke; active-1/2 preserve face shading. SVG source hexes
# above are stable role identifiers: change these accent ramps, not accepted artwork.

[accents.surface.active-1]
light = "#f1d2af"
