---
type: page
page-type: concept
---
# Plugin design language: looking like part of SolidCraft

The practical guide built on this page is `design-language/README.md` at the repo root. This page
says what the guide rests on, and how firmly. Read at SolidCraft main `641e72b7` (2026-12-17) and
the v0.66.0 docs (`7830a1cc`).

## The host draws; the plugin chooses

The vendor's docs say the host supplies all drawing, theme colours, badges and panel headers for a
plugin, and draws its panels with the same widgets as any docked panel
([[claims/design-language#host-draws-all-plugin-ui]]). The design note for the newer kit-based
panels (a proposal with a prototype) goes further: no styling hooks at all, only semantic choices
such as a `primary` button tone, a `heading`/`hint`/`note` label role and colour roles
([[claims/design-language#no-styling-hooks]]). Both say what is intended; we have not yet seen a
plugin drawn in the running app, and several claims here are still drafts awaiting a second check.

It follows, as our reasoning, that "looking like part of the software" is not a visual-styling
problem for a plugin. What a plugin still controls is its words, where its entries appear, the
structure of its dialogs and panels, and its icons; we expect those to be where a plugin looks foreign.

## Words

The vendor's convention for its own English UI is Title Case for command labels and sentence case
for everything else ([[claims/design-language#app-case-rule]]), and never two buttons that differ
only by case ([[claims/design-language#buttons-never-differ-only-by-case]]). It is written for the
app's own text, not for plugins; we recommend it because plugin labels sit in the same menus and
ribbon as the app's command labels, and the host shows plugin text exactly as written, untranslated
([[claims/design-language#plugin-text-not-translated]]). Our recommended mapping: plugin name,
entry and group labels are command-like (Title Case); field titles, headings, panel text and
messages are sentence case.

The host adds the ellipsis itself to Plugins-menu rows ([[claims/design-language#plugins-menu-adds-ellipsis]]),
so a plugin label should not end in one. Lengths belong to a `unit` field, which the host draws in
the design's units ([[claims/dialogs-and-inputs#mm-unit-is-a-length-field]]), so no label needs
"(mm)".

## Placement and structure

Where an entry can appear is fixed by the host: the Model tab's Plugins group and menu (unless only
a panel names it, or it opts out), a
group named for the plugin in another Design tab, or File and Help
([[claims/dialogs-and-inputs#menu-slots-limited]], [[claims/plugin-contract#slots-where-entries-appear]]).
Agent-only entries can stay out of the host UI ([[claims/dialogs-and-inputs#agent-only-entries]]).
Dialog fields follow `required` then alphabetical order unless the schema asks for declared order
([[claims/dialogs-and-inputs#dialog-field-order-default]]), which is why the guide asks for
declared order in every dialog.

## Icons

In our judgment icons are where a plugin is most free to look foreign. The host refuses an
image that is not in the app's icon subset ([[claims/dialogs-and-inputs#icon-svg-subset]],
[[claims/design-language#icon-viewbox-checked-in-svg-tag]]). Reading the parser shows four ways an
accepted file can still draw differently from what its author expects: no fill by default, where a
browser fills black ([[claims/design-language#icon-default-fill-none]]); no paint inherited from
groups, where a browser inherits it (our general SVG knowledge;
[[claims/design-language#icon-group-paint-not-inherited]]); a 1-unit default stroke, thinner than
any app weight ([[claims/design-language#icon-stroke-width-defaults-to-1]]); and visible non-blue
dashes turned to the guide colour ([[claims/design-language#icon-dashed-nonblue-becomes-guide]]).
And `#34465b` means `ink`, dark in the default dark theme, so background line art needs
`currentColor` ([[claims/design-language#ink-and-line-share-a-hex]]; a theme's `icon_palette` may
override the values). These come from reading code at one
commit; none was observed in the running app.

The look itself comes from the app's binding icon specification: fixed categories
([[claims/design-language#icon-categories]]), three stroke weights with round caps
([[claims/design-language#icon-stroke-weights]]), one isometric projection with fixed face shading
([[claims/design-language#icon-isometric-shading]]), no ornament, and a standard "new" badge
([[claims/design-language#icon-detail-limits]]). It is written for the app's own masters. Workspace
accents are resolved per app icon id ([[claims/design-language#accents-come-from-ids-not-svg]]), and
nothing in the plugin docs offers one to a plugin icon, so as far as we can tell a plugin icon uses
the grey, blue, guide and `currentColor` roles without a workspace accent.

Our mirror of the host's checks refused no app master and none of the 10 community package icons
here; its findings on the community icons were style ones (thin strokes, stray `width`/`height`)
([[claims/design-language#mirror-accepts-app-and-community-icons]]). The mirror checks rules, not
looks.

## Open

- Whether the real `solidcraft-cli plugin check` agrees with the mirror on every file (not run: the
  CLI was not obtainable in this sandbox).
- How a plugin icon looks in the running app, beside built-in icons, in both themes.
- Theme and shader plugins: not yet drawn from sources into claims here.
