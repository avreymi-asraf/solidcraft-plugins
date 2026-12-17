# SolidCraft desktop app in the cloud sandbox

Runs the real SolidCraft desktop app (Linux build) on a virtual screen in the sandbox, so a
plugin's UI test (install review, ribbon button, dialog, live preview, result) needs neither
the owner's PC nor computer use. Verified 2026-12-17 with upstream `934fab2a` (v0.67.0);
see `sources/extract/exp-cloud-app-ui-test-2026-12-17.md`.

The browser build (solidcraft.io/app, `apps/solidcraft-web`) is no substitute: it cannot run
plugins ("There is no browser execution backend", `crates/craft-plugin-wasm/README.md`).

## Get the app

A built, stripped binary is kept at
`/mnt/project-files/tools/solidcraft-app-0.67.0-934fab2a-linux-x86_64.xz` (138 MB; 580 MB
unpacked). `start.sh` unpacks it to `/tmp/solidcraft-app` when that is missing.

To build it yourself (about 70 minutes on 4 cores / 15 GB):

```sh
git clone --depth 1 https://github.com/tangency-labs/solidcraft && cd solidcraft
cargo build -p solidcraft -j3     # dev profile: dependencies at opt-level 2
# if rustc is killed for memory (the solidcraft-engine crate alone peaks near 9 GB),
# run the same command again with -j1; finished crates are kept
strip -o /tmp/solidcraft-app target/debug/solidcraft
```

`cargo build --release` ran out of memory (LTO) at any useful parallelism; don't use it here.

## Run and drive it

```sh
tools/cloud-app/start.sh                 # Xvfb :99 (1600x1000), lavapipe Vulkan, control on :7878
tools/cloud-app/ui.sh click 1565 856     # dismiss the usage-statistics notice (OK)
tools/cloud-app/ui.sh shot /tmp/s.png    # then look at it with the Read tool
tools/cloud-app/start.sh stop
```

`ui.sh` does clicks, keys, typing, screenshots and the file dialog (`pickfile`); see its header.
`scmcp.py` talks MCP to the running app through `solidcraft-cli mcp --connect` (state, measure,
model commands, `plugin.install` without the GUI):

```sh
TOKEN=$(cat /tmp/schome/.local/share/solidcraft/control/7878.token)
SCCLI=/path/to/solidcraft-cli tools/cloud-app/scmcp.py \
  '[["call_command",{"id":"solid.box","params":{"length":120,"width":80,"height":10}}],["measure",{}]]' \
  -- --connect 127.0.0.1:7878 --token "$TOKEN" --allow-path /tmp/plug
```

## Record what a plugin looks like in use

`record.py` keeps frames while you drive the app and turns them into a GIF or a close-up still
(the plugin-interfaces deck's recordings were made with it):

```python
import sys; sys.path.insert(0, 'tools/cloud-app'); from record import *
rec('sprockets'); click(1316, 145); snap(1500)      # act, then keep a frame for 1.5 s
gif('sprockets', crop=(0, 60, 1600, 870), width=960)  # -> /tmp/record/out/sprockets.gif
```

Wait out previews (8 to 20 s here) before `snap`, keep the pointer on the dialog header, and look
at a fresh screenshot before each click. The GIF palette is built from all frames without
dithering, so small coloured details (previews, the view cube, icons) survive.

## Install a plugin through the GUI

Gear icon (1237,17) › Plugins (425,671) › Install plugin… › `ui.sh pickfile /path/plugin.zip`
› the review dialog › Install. All mouse clicks work here, unlike on the PC under computer use.
On Linux the file dialog is zenity (start.sh installs it); without it the button does nothing.

## Traps

- **Keys go nowhere unless the window has focus.** No window manager runs; `ui.sh` focuses the
  SolidCraft window before every click and key.
- **The app repaints only on input.** A dialog-hook preview or a finished command stays off
  screen until the pointer moves. `ui.sh shot` and `ui.sh wait` wiggle the pointer first.
- **MCP `plugin.install` needs the plugins folder allowed and existing:** add
  `--allow-path /tmp/schome/.local/share/solidcraft/plugins` (start.sh creates it).
- **Version:** this is 0.67.0 (upstream main); the owner's PC runs 0.66.0. The plugin WIT is the
  same, but GUI behaviour can differ (the 0.66 install button ignored clicks; 0.67 here didn't).
- **A path typed slowly into the file dialog gets mangled:** GTK autocompletes each folder as it
  is typed and appends "/" to the file's path. `ui.sh pickfile` types the whole path at once.
- **`xdotool type` can't type Hebrew, Arabic or other non-Latin text** ("Invalid multi-byte
  sequence"). `ui.sh paste TEXT` puts it on the clipboard with xclip and pastes it with ctrl+v.
- Coordinates above are for the default 1600x1000 layout; take a screenshot before trusting them.
