---
type: page
page-type: concept
---
# Plugin design language: looking like part of SolidCraft

The practical guide built on this page is `design-language/README.md` at the repo root. This page
says what the guide rests on, and how firmly. Read at SolidCraft main `641e72b7` (2026-12-17) and
the v0.66.0 docs (`7830a1cc`).

## The host draws; the plugin chooses

A plugin cannot draw. Its dialogs, panels, ribbon buttons, menus, panel headers and badge are
drawn by the host with the app's own widgets and theme ([[claims/design-language#host-draws-all-plugin-ui]]),
and the newer kit-based panels deliberately have no styling hooks at all: the only visual choices
are semantic, a `primary` button tone and a `heading`/`hint`/`note` label role
([[claims/design-language#no-styling-hooks]]). Both statements come from the vendor's own docs and
design note, so they say what is intended; we have not yet seen a plugin drawn in the running app.

It follows, as our reasoning, that "looking like part of the software" is not a visual-styling
problem for a plugin. What a plugin still controls is its words, where its entries appear, the
structure of its dialogs and panels, and its icons. Those are where a plugin looks foreign.

## Words

The vendor's convention for its own English UI is Title Case for command labels and sentence case
for everything else ([[claims/design-language#app-case-rule]]), and never two buttons that differ
only by case ([[claims/design-language#buttons-never-differ-only-by-case]]). Nothing in the plugin
docs says plugins must follow it; we recommend it because plugin labels sit in the same menus and
ribbon as the app's command labels, and the host shows plugin text exactly as written, untranslated
([[claims/design-language#plugin-text-not-translated]]). Mapping: plugin name, entry and group
labels are command-like (Title Case); field titles, headings, panel text and messages are sentence
case. One upstream doc example (`"Create Sign"` as a submit label) does not follow the rule; we
follow the localization rule.

The host adds the ellipsis itself to Plugins-menu rows ([[claims/design-language#plugins-menu-adds-ellipsis]]),
so a plugin label should not end in one. Lengths belong to a `unit` field, which the host draws in
the design's units ([[claims/dialogs-and-inputs#mm-unit-is-a-length-field]]), so no label needs
"(mm)".

## Placement and structure

Where an entry can appear is fixed by the host: the Model tab's Plugins group and menu always, a
group named for the plugin in another Design tab, or File and Help
([[claims/dialogs-and-inputs#menu-slots-limited]], [[claims/plugin-contract#slots-where-entries-appear]]).
Agent-only entries can stay out of the host UI ([[claims/dialogs-and-inputs#agent-only-entries]]).
Dialog fields follow `required` then alphabetical order unless the schema asks for declared order
([[claims/dialogs-and-inputs#dialog-field-order-default]]), which is why the guide asks for
declared order in every dialog.

## Icons

Icons are where the host is strictest and the plugin most free to look foreign. The host refuses an
image that is not in the app's icon subset ([[claims/dialogs-and-inputs#icon-svg-subset]],
[[claims/design-language#icon-viewbox-checked-in-svg-tag]]). Reading the parser shows four ways an
accepted file still draws differently from a browser: no fill by default
([[claims/design-language#icon-default-fill-none]]), no paint inherited from groups
([[claims/design-language#icon-group-paint-not-inherited]]), a 1-unit default stroke
([[claims/design-language#icon-stroke-width-defaults-to-1]]) and non-blue dashes turned to the guide
colour ([[claims/design-language#icon-dashed-nonblue-becomes-guide]]). And `#34465b` means `ink`,
dark in the dark theme, so background line art needs `currentColor`
([[claims/design-language#ink-and-line-share-a-hex]]). These come from reading code at one
commit; none was observed in the running app.

The look itself comes from the app's binding icon specification: fixed categories
([[claims/design-language#icon-categories]]), three stroke weights with round caps
([[claims/design-language#icon-stroke-weights]]), one isometric projection with fixed face shading
([[claims/design-language#icon-isometric-shading]]), no ornament, and a standard "new" badge
([[claims/design-language#icon-detail-limits]]). It is written for the app's own masters. Workspace
accents are applied per app icon id ([[claims/design-language#accents-come-from-ids-not-svg]]), and
nothing offers them to plugins, so as far as we can tell a plugin icon is grey and blue.

Our mirror of the host's checks accepted every app master and every community package icon here;
the community icons differ from the app's only in style (thin strokes, stray `width`/`height`)
([[claims/design-language#mirror-accepts-app-and-community-icons]]).

## Open

- Whether the real `solidcraft-cli plugin check` agrees with the mirror on every file (not run: the
  CLI was not obtainable in this sandbox).
- How a plugin icon looks in the running app, beside built-in icons, in both themes.
- Theme and shader plugins: not yet drawn from sources into claims here.
