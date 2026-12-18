# Plugin interface principles

How a SolidCraft plugin of ours should behave towards the people and agents who use it, and what
it should leave behind in the design. This file collects the principles in one place; the detail
and the tools live in the files it links to.

- **Decided** means the owner (Avreymi) decided it; the date is given.
- **Proposed** means it comes from our tests and is waiting for the owner's yes or no.

Every principle was tried hands-on in SolidCraft 0.67 (cloud app, MCP and CLI) on 17 and 18
December 2026. The deck with the recordings is
[Plugin interfaces worth borrowing](https://claude.ai/artifact/PQEYFo1RqXFinY3BeLNGxo).

## The frame

A plugin draws nothing. It describes entries and fields in `plugin.json`, and SolidCraft draws the
buttons, dialogs and panels in its own style. When an entry runs, the plugin asks SolidCraft to
run ordinary commands, and the design ends up holding ordinary features. So a plugin's interface
is three things: **what it asks** (fields, choices, words), **what it answers** (hints, previews,
refusals, replies) and **what it leaves** (bodies, sketches, features, parameters, names).

The third is as much interface as the first two. A person works with the result long after the
dialog has closed.

## A. Who the plugin serves

### 1. Three users, one entry — decided 2026-12-17

Every plugin must suit a person in the app, an agent over MCP and an agent with the CLI. They
reach the same entry through different doors, and the plugin cannot tell who is calling.

### 2. Agent tools mirror the dialog — decided 2026-12-17

An agent's call has the same steps, field names and choices as the dialog, so what the agent
chose maps directly onto what a person sees. No separate agent interface with its own concepts.
What only the dialog does (defaults that follow another field, choices that narrow) must not be
needed to make a correct call: an agent that leaves a field out gets a clear error or a sensible
default.

### 3. Fail loudly at the edge, never succeed strangely — decided 2026-12-17

Users will act irrationally. Failing is fine where the plugin was never meant to work, as long as
it is clear. A plausible wrong result reported as success is the expensive failure. Six rules
follow from the tests:

1. Make the schema strict: types, units, limits, choices. SolidCraft then refuses most nonsense.
2. Refuse in words that stand alone: the field's name and the fix are inside the sentence.
3. Show the shape you expect when a pick or value has the wrong form.
4. Know the envelope: check that the job makes sense (the pattern fits the face, a hole fits).
5. Say what you did: names of what was made or changed, and a warning when it overlaps.
6. One check for all doors: the same core check feeds the hint, the preview and the refusal.

### 4. Results are checked by looking — decided 2026-12-17

Pictures help agents too. A reply gives what an agent needs to look at the result (the names of
what was made, and a camera when the detail is small), and agents verify with the MCP screenshot
or the CLI snapshot, not only by reading the reply.

## B. The dialog

### 5. A field appears only when it applies — decided 2026-12-17

No long form folded into sections. `x-solidcraft-visible-when` hides a field,
`x-solidcraft-when` hides a choice, `x-solidcraft-defaults` moves a default when another field
changes. Seen working in Sprockets and openGrid.

### 6. One step: choose, understand and build in the same dialog — decided 2026-12-17

No calculate-then-apply. Explanations and calculations live in the dialog that builds and update
as values are chosen: a hint line under the field (dialog hook) and a live preview. Teaching is a
live view of each choice, inside the choosing step, not a separate Help step. When a preview is
slow, say so on screen.

### 7. Choose by picture, in SolidCraft's own design language — decided 2026-12-17

A mode (through or blind) gets an icon drawn to SolidCraft's icon rules. A thing (an object, a
profile, a pattern) gets a picture rendered by SolidCraft itself from the option's real result.
We never draw pictures in another style.

### 8. Words say what happened and what to do — proposed

Refusals name the field and the fix. No codes, JSON or ids in any text a person sees. Units
belong to the field. When something is slow or stale, say so.

### 9. Dialog first; a panel only for lists — proposed

The action is a dialog. A docked panel is for lists (materials, findings). Agents cannot see a
panel, so every panel action is also an entry with arguments.

### 10. When checking, answer on the model and offer the fix — proposed

A checking plugin marks its findings on the model. Next steps are given as ready calls
(`fix_calls`) for agents and one-click fixes for people.

## C. What the plugin leaves behind

Decided 2026-12-18. The owner's words: think not only about creating, but about keeping the
result easy to maintain and change; be clear about what is actually created; name objects and
parameters with care; what a plugin creates must fit into the system and be managed with the
standard tools. With Lettering it was not clear what had been created, and moving it afterwards
was hard.

### 11. It is clear what was created

After a run a person can answer "what did this make?" from the Browser and the History alone.

- **Everything the run made carries a name that says what it is**: the body, each sketch, each
  feature. Never leave `Body1`, `Sketch2`, `Extrude1`.
- **One History folder per run**, named like the thing, holds every feature the run made.
- **Something the person can point at.** A separate thing is its own body. A change to the
  person's body (letters, holes) is at least one named folder and named features on that body,
  and the dialog or toast says which body was changed.
- **The reply lists what was made** by name: body, features, folder, parameters.

### 12. The result is an ordinary SolidCraft object, managed with the standard tools

Move/Copy, hide, appearance, delete, suppress, patterns, Parameters and sketch editing should work
on the result as they do on anything the person built by hand. The design must open and rebuild
without the plugin.

- **Placement belongs to the design.** A separate body is moved with Move/Copy. Something placed
  on the person's body gets its position as named parameters or sketch dimensions, so it can be
  moved without the plugin.
- **Sketches are left tidy**: constrained and dimensioned where a person would edit them, no
  loose helper geometry without a reason.
- **Delete and suppress work as one**: the folder is the unit.
- **One run is one undo step.**

### 13. What will change later is a named parameter

Whatever a person is likely to change afterwards (a size, a count, the words, the position) is a
user parameter with a clear name and a comment, prefixed per instance (`Lettering1_size`) so
instances do not clash. Bigger changes go through an Edit entry that reopens the same form,
filled in.

### 14. The design is the source of truth, not the plugin's memory

Before an Edit rebuilds, the plugin reads the current state back from the design: parameters,
the sketch's position, a Move the person added. An Edit never silently undoes a change made with
a standard tool. If it cannot keep such a change, it says so before running. If the person built
on the plugin's features, Edit refuses rather than break their work.

### 15. Names stay true

When an Edit changes what a thing is, every name follows: body, features, folder, parameters'
comments. A stale name is worse than a plain one.

### 16. One vocabulary

The same word for the same thing everywhere: the dialog field's title, the agent's argument, the
parameter's name, the reply's key and the feature's name. Entries are verbs (`add`, `edit`),
fields are nouns with units. Use SolidCraft's own terms (body, sketch, component). Names made by
a run are unique per run (`Lettering 2`), so a second run never collides with the first.

## What plugins leave today

Measured on SolidCraft 0.67, 18 December 2026, one default run each. Our two plugins are shown
before and after the change that followed this file.

| Plugin | Body | Features | History folder | Parameters |
|---|---|---|---|---|
| Voronoi Cutouts 0.1.3 (ours, before) | `Body1` | `Sketch1`, `Extrude1`, `Sketch2`, `Extrude2` | none | none |
| **Voronoi Cutouts 0.2.0** (ours) | `Voronoi Panel 1` | `Voronoi Panel 1 outline`, `… plate`, `… hole pattern`, `… holes` | `Voronoi Panel 1` | `VoronoiPanel1_thickness`; a cutout adds `VoronoiCutout1_x`, `_y`, `_depth` |
| Lettering 0.1.1 (ours, before) | none of its own: joined to the person's body | `Lettering 1 sketch`, `Lettering 1 relief` | `Lettering 1` | `Lettering1_size`, `_depth`, `_text`, with comments |
| **Lettering 0.2.0** (ours) | none of its own; the reply and message name the body it changed | `Lettering 1 sketch`, `Lettering 1 relief` | `Lettering 1` | the same three, plus the place: `Lettering1_x`, `_y`, `_direction` |
| First Gear Maker | `Spur Gear m2 z20` | `Spur Gear m2 z20 Profile`, `Spur Gear m2 z20` | `Spur Gear m2 z20` | none |
| Sprockets | `Sprocket` | `Sprocket`, `Tooth profile`, `Tooth`, `CircularPattern1` | none | none |
| openGrid | `openGrid 4x4` | 38: sketches named (`openGrid 4x4 Opening 1`), the rest `Loft1`, `Extrude1`… | `openGrid 4x4` | none |
| For Scale | `Banana for scale (tips)`, `(peel)` | `Banana for scale` | none | none |
| Curve Generator | `Textured panel`, `Curve Generator skin` | 53, named `CG1 panel`, `CG1 slice 01`… | `Hammered 1` | none |

Two tests of changing the result afterwards, as first measured:

- **First Gear Maker, the good case.** The gear is its own body with a telling name. The standard
  Move/Copy moved it. The plugin's edit to 14 teeth then kept the move and renamed the body and
  its features to `Spur Gear m2 z14`. One flaw: the History folder still said `z20`.
- **Lettering 0.1.1, the owner's case.** There is no object to select: the letters are part of
  the person's body. In the sketch the words hung on a 720 mm construction line with no
  dimensions or constraints. Changing the text's own position did nothing, because the words
  followed that line. Moving the line moved the words. The plugin's next Edit then put them
  back where it remembered them, with no warning. So the only reliable way to move the words
  was the plugin's own Edit, which broke principles 12 and 14.

## How our two plugins meet part C now

Both were changed to 0.2.0 on 18 December 2026 and checked by CLI, by MCP and in the app
([record](../sources/extract/exp-plugins-meet-part-c-2026-12-18.md)). The ways they do it are
the ones to copy in the next plugin.

**Voronoi Cutouts 0.2.0**

- A panel is the body `Voronoi Panel 1`, its sketches and features carry that name, and they sit
  in one History folder of that name. A cutout on the person's body leaves their body's name
  alone and names only its own sketch, cut and folder (`Voronoi Cutout 1`). The number skips
  any name already taken.
- The plate's thickness, and a cutout's depth and position on its face, are named parameters.
  Width and height are not: the pattern is laid out for one size, so a width parameter would
  leave holes laid out for the old one. Those go through Edit.
- **Edit Voronoi Panel** and **Edit Voronoi Cutout** reopen the same form, filled in from the
  design. Edit deletes nothing: it moves the outline's corners and replaces the hole sketch's
  contents, so a Move, a fillet or a hole added afterwards stays. Seen in the app: a panel moved
  by 40 and 25 mm with Move/Copy stayed there after Edit changed 40 cells to 20.
- When an Edit would break something built on the panel, it refuses in its own words and
  changes nothing.

**Lettering 0.2.0**

- Where the words are is in the design: `Lettering1_x`, `Lettering1_y` and `Lettering1_direction`
  in the Parameters table, measured from the design's origin on a flat face that lines up with
  the axes (`_across` and `_up` on a round or slanted face). The sketch is fully defined and has
  no long guide line. Changing a parameter moves the words, for a person and for an agent alike.
- **Edit reads the place back from the design.** It uses the parameters, or the sketch when
  someone moved the words there, and only a new click in Move to changes the place. The dialog
  says where the words are now. Seen in the app: x changed to 70 mm in Parameters, then Edit
  changed only the size, and the words stayed at 70 in the preview and after Update.
- The reply and the finishing message name the body that was changed, the folder, the features
  and the parameters. A lettering made by 0.1 gets its place parameters on its first Edit.
- `edge` is no longer required from agents; Along an edge without one is refused in plain words.

**Still open**

- Lettering has no object of its own to click: the letters are part of the person's body, so
  Move/Copy can't move them. The Parameters table and Edit can. The Browser still lists the
  sketch and the relief in two places; only History shows the folder.
- Changing a place parameter can push words off the face. Nothing stops it at that moment; the
  next Edit refuses and says which parameters to change.
- On an arc the direction, and on a circle the reading side, change only through Edit.
- A Voronoi cutout can't move to another face, and its sketch does not follow its face when the
  body is later made taller.

## Check before shipping

After the plugin has run, with the dialog closed:

- [ ] From the Browser and History alone, can you tell what was made? No `Body1`, `Sketch2`,
      `Extrude1`.
- [ ] Is everything the run made in one History folder, and can it be suppressed or deleted as
      one?
- [ ] Can you move it with a standard tool (Move/Copy, a parameter, a sketch dimension)?
- [ ] Can you change its main values in Parameters, without the plugin?
- [ ] After those changes, does the plugin's Edit keep them?
- [ ] After an Edit, are all names still true?
- [ ] Does a second run in the same design work, with names of its own?
- [ ] Does one undo remove the whole run?
- [ ] Does the reply list what was made, by name?

## Where the detail lives

- Looks and words (case, placement, icons, option pictures):
  [`design-language/README.md`](../design-language/README.md)
- Entries for agents (ten rules):
  [`.claude/skills/solidcraft/references/agent-friendly-ui.md`](../.claude/skills/solidcraft/references/agent-friendly-ui.md)
- Testing the three users:
  [`.claude/skills/solidcraft/references/testing.md`](../.claude/skills/solidcraft/references/testing.md)
- What community plugins do to fit the design:
  [`cortex/pages/pattern-results-that-fit-the-design.md`](../cortex/pages/pattern-results-that-fit-the-design.md)
- The records of the 18 December measurements:
  [`exp-what-plugins-leave-2026-12-18.md`](../sources/extract/exp-what-plugins-leave-2026-12-18.md) (before) and
  [`exp-plugins-meet-part-c-2026-12-18.md`](../sources/extract/exp-plugins-meet-part-c-2026-12-18.md) (after)
