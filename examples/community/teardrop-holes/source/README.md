# Teardrop Holes for SolidCraft

Horizontal round holes print badly: the top of the circle is a near-flat overhang, so the printer
bridges it and the filament sags. A teardrop hole runs its top up to a point at the overhang angle
(45° by default), so nothing prints into the air. This plugin cuts such holes into a body, or turns
existing round holes into teardrops.

![Three teardrop holes: pointed at 45°, flat-topped, pointed at 60°](docs/shapes.png)

## Use

**Model › Plugins › Teardrop Holes**, then click where the holes go:

- **A flat side face:** a new hole goes straight into the face at the point you clicked.
- **The wall of an existing round hole:** the hole becomes a teardrop with the same diameter and
  axis. The Diameter field shows the picked hole's diameter.

You can pick several faces in one go, and mix new and existing holes. One run is one undo step;
each hole is a sketch and a cut named "Teardrop hole" in the timeline.

| Field | What it does |
|---|---|
| Diameter | Size of new holes; filled in from a picked hole |
| Shape | Pointed teardrop, or flat-topped |
| Flat top above the circle | Flat-topped shape only; 0.2 to 0.4 mm suits most printers |
| Flat bottom | Also widen the bottom: lines at the overhang angle down to a flat just below the circle |
| Flat bottom below the circle | With Flat bottom only; about one layer height, twice that for 0.1 mm layers |
| Extent | Up to the next face, Through all, or a Depth |
| Overhang angle | Slope of the top from horizontal, 20° to 70° |
| Print direction (up) | Which world axis points up on the print bed |

**Pointed or flat-topped?** Use the pointed teardrop for screw holes, where a thread only passes
through. For a shaft or a bearing that must be guided exactly, use the flat-topped shape: the point
is cut off just above the circle, which keeps the fit and saves height.

**Flat bottom** is for holes that must keep their size up and down: the printer squashes the
lowest layers of a hole a little, so its bottom comes out flat and the hole too low. The option
mirrors the flat top below the circle (same angle, a flat about one layer height below it), which
leaves room for that. A gap at least as big as the point's height gives a pointed bottom instead.

**Extent** for a new hole: *Up to the next face* cuts through the wall the hole starts in and stops
where it leaves the material, so a hole in one side of a hollow box does not go through the
opposite side. *Through all* cuts through every wall behind the face. *Depth* makes a blind hole.

For an existing hole, *Up to the next face* keeps its length, *Through all* carries the teardrop on
along its axis through everything (opening a teardrop hole in the opposite wall too), and *Depth* is
measured from the hole's outer end and never makes the hole shorter.

![An existing through hole turned into a teardrop](docs/convert-through-hole.png)

The plugin refuses a vertical hole (it prints fine round), the outside of a round boss or bar, and a
round wall that another feature cuts open.

## Install

In SolidCraft 0.53 or later: **File › Plugins… › Install from URL…** and paste
`MarkusReichart/solidcraft-teardrop-holes`, or download `teardrop-holes-<version>.zip` from the
latest release and use **Install plugin…**. The plugin asks for no folders, no network and no
command groups. SolidCraft offers new releases on the plugin's card.

## Build and test

The plugin is a Rust WebAssembly component built against SolidCraft's plugin interface
(`src/wit/plugin.wit`, `craft:plugin@0.2.0` from SolidCraft 0.53.0).

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-tools
cd src
cargo build --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/teardrop_holes_src.wasm -o ../teardrop-holes/teardrop-holes.wasm
cd ..
solidcraft-cli plugin check teardrop-holes
solidcraft-cli plugin test teardrop-holes --require-cases
```

The package for a release is a zip of `teardrop-holes/plugin.json` and
`teardrop-holes/teardrop-holes.wasm` at its top level, named `teardrop-holes-<version>.zip`.

`teardrop-holes/tests/` holds 25 cases on four test designs (a block, a hollow box, a hollow box
with holes and a boss). Each case checks the resulting volume, and some the centre of mass, against
values worked out from the profile's geometry in `src/expected.py`, not taken from a run.

## How it works

The profile is exact: a 270° arc (for 45°) below, two tangent lines at the overhang angle up to the
point, or a horizontal line for the flat top. It is sketched on a plane square to the hole's axis,
with the sketch's y axis set to "up" as seen along the hole, and cut with Extrude.

Each sketch is fully defined (no degree of freedom left): the arc's centre sits on the sketch
origin, a diameter dimension sizes it, each slanted line is tangent to the arc with an angle
dimension to the sketch's x axis, and a flat is horizontal with a distance dimension from the
centre. With a flat bottom, the two arcs are equal.

- *Up to the next face* walks the hole's axis with `inspect.classify_points` (0.02 mm steps at
  first, then coarser) until it leaves the material, narrows the exit to 1e-7 mm and extrudes to
  that face. A gap in the material narrower than the step at that depth can be stepped over.
- An existing hole's wall comes from `model.faces`: its axis and radius, and its length from the
  wall's area (2πr × length). All picked faces are read before the first cut, because each cut
  renumbers the faces.
- The dialog hook (`dialog@0.1`) fills in the Diameter field from the picked holes.

The dimensions hold the numbers from the dialog. You can edit them in the sketch afterwards: a
flat's distance is measured from the centre, so change it along with the diameter. For a converted
hole, run the plugin again rather than editing, since the original round hole stays as it was.

## Licence

MIT, see [LICENSE](LICENSE).
