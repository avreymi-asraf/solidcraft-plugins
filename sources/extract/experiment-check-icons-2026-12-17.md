---
type: source
kind: experiment
origin: "this project (thread 'Define plugin design language')"
published: "2026-12-17"
captured: 2026-12-17
location: "design-language/check_icons.py and design-language/icon-starters/ in this repo"
version: 2026-12-17
read: full
route: file
---
# Running the plugin icon checker on the app's icons, the community packages and the starters (2026-12-17)

## Notes
**What it is and what it can establish:** Our own run of design-language/check_icons.py (a Python mirror of the host's icon checks at solidcraft 641e72b7) and a browser rendering of icons with the theme's role values. It establishes what the mirror reports. It does not establish what the real host reports: solidcraft-cli was not available in this sandbox, so `plugin check` was not run.

**Where it got its information:** First-hand (observed).

**Limits:** The mirror can differ from the Rust parser in edge cases; the browser rendering approximates the app's renderer (default fill, knockouts).

**Left out:** Nothing.

## Text
Run 2026-12-17, Linux x86_64 sandbox, Python 3.13.18. design-language/check_icons.py mirrors crates/icon-svg/src/lib.rs and crates/craft-plugin/src/images.rs at solidcraft 641e72b7.

$ python3 -I design-language/check_icons.py --quiet <solidcraft>/crates/look/icons/design/svg | tail -1
583 files, 0 refused, 33 with style findings

$ python3 -I design-language/check_icons.py examples/community/airfoil-sketch/package
examples/community/airfoil-sketch/package/icons/airfoil-create.svg: ok
  style: width/height on <svg>: the app's masters have only the viewBox
examples/community/airfoil-sketch/package/icons/airfoil-list.svg: ok
  style: width/height on <svg>: the app's masters have only the viewBox
examples/community/airfoil-sketch/package/icons/airfoil-update.svg: ok
  style: width/height on <svg>: the app's masters have only the viewBox
examples/community/airfoil-sketch/package/icons/airfoil.svg: ok
  style: width/height on <svg>: the app's masters have only the viewBox
4 files, 0 refused, 4 with style findings
$ python3 -I design-language/check_icons.py examples/community/autodesk-import/package
examples/community/autodesk-import/package/autodesk-import/icons/autodesk_import.svg: ok
1 files, 0 refused, 0 with style findings
$ python3 -I design-language/check_icons.py examples/community/code-maker/package
examples/community/code-maker/package/code-maker/i/code.svg: ok
1 files, 0 refused, 0 with style findings
$ python3 -I design-language/check_icons.py examples/community/fdm-toolkit/package
0 files, 0 refused, 0 with style findings
$ python3 -I design-language/check_icons.py examples/community/gridfinity/package
examples/community/gridfinity/package/gridfinity/i/baseplate.svg: ok
  style: stroke-width 1.67 is a hairline at 16-24 px: the app draws 2.55, 4.2, 4.25, 5.6 (guides 2.0-2.55)
examples/community/gridfinity/package/gridfinity/i/bin.svg: ok
  style: stroke-width 1.88 is a hairline at 16-24 px: the app draws 2.55, 4.2, 4.25, 5.6 (guides 2.0-2.55)
examples/community/gridfinity/package/gridfinity/i/drawer.svg: ok
  style: stroke-width 1.16 is a hairline at 16-24 px: the app draws 2.55, 4.2, 4.25, 5.6 (guides 2.0-2.55)
examples/community/gridfinity/package/gridfinity/i/edit.svg: ok
  style: stroke-width 1.88 is a hairline at 16-24 px: the app draws 2.55, 4.2, 4.25, 5.6 (guides 2.0-2.55)
4 files, 0 refused, 4 with style findings
$ python3 -I design-language/check_icons.py examples/community/studio-showcase/package
0 files, 0 refused, 0 with style findings
$ python3 -I design-language/check_icons.py examples/community/teardrop-holes/package
0 files, 0 refused, 0 with style findings
$ python3 -I design-language/check_icons.py design-language/icon-starters
design-language/icon-starters/flat-list.svg: ok
design-language/icon-starters/solid-create.svg: ok
design-language/icon-starters/utility-document.svg: ok
3 files, 0 refused, 0 with style findings

Rendering: design-language/icon-starters/preview.png, made with Chromium (Playwright) by replacing each role source hex with its light or dark value from palette.toml and currentColor with the line role; app panel colours #fafbfc (light) and #272b34 (dark) from crates/theme/src/palettes.rs. Seen by eye: the three starters sit in the same visual family as the app's box, new and save masters at 64, 24 and 16 px in both themes; the Gridfinity bin icon's thin strokes read lighter than the app's at 16 px.
