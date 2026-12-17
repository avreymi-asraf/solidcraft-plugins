---
type: source
kind: doc
origin: "tangency-labs/solidcraft maintainers, docs/localization.md"
published: "unknown"
captured: 2026-12-17
location: "tangency-labs/solidcraft@641e72b7 docs/localization.md lines 64-81"
version: 641e72b7
read: part
route: file
---
# UI localization: Terms and Case sections (641e72b7)

## Notes
**What it is and what it can establish:** The app's rule for English letter case in UI text and the pointer to its glossary. It establishes the app's own convention; it does not say plugins must follow it (the host never translates plugin text).

**Where it got its information:** First-hand.

**Limits:** At main 641e72b7.

**Left out:** Everything but lines 64-81 (the end of Messages, Terms, Case): catalog mechanics and per-language notes are out of scope.

## Text
translation keys, and placeholder consistency. Run `cargo xtask ci` before submitting changes.

## Terms

The [glossary](book/src/reference/glossary.md) gives one English term for each idea, and each
entry has a note for translators: what the term must not be confused with. Its "Words with more
than one meaning" table lists the English words that need a separate catalogue entry for each
meaning (Construction, Flat, Round, Normal, Gap, Clearance).

## Case

Command labels (`cmd.*`: what menus, the toolbar, the command palette and the shortcut list show)
are in title case: "Home View", "Center of Mass". All other English text is in sentence case:
buttons, links, settings, rows, headings and tooltips, as in "Restore page defaults" or the "Center of
mass" row in Design properties. So the same words can appear in both cases, as a command and as a
link or row beside it (New Design in the File menu, New design on the home screen). Two buttons
on one page never differ only by case; give them different words.

