---
type: source
kind: experiment
origin: "Claude, thread 'Move plugin UI testing to the cloud'"
published: 2026-12-17
captured: 2026-12-17
location: "tangency-labs/solidcraft@934fab2a (v0.67.0), Linux desktop app in the cloud sandbox"
version: 934fab2a
read: full
route: written here
---
# Experiment: plugin UI testing with the desktop app in the cloud sandbox

## Notes
**What it is and what it can establish:** Our own record of whether SolidCraft can run somewhere other than the owner's PC for UI tests of plugins: in a browser, or as the Linux desktop app on a virtual screen in the sandbox. It establishes what worked in this sandbox on this date with this build.

**Where it got its information:** first-hand: builds and runs by the agent; upstream docs and source read at 934fab2a.

**Limits:** One sandbox (Linux x86_64, 4 cores, 15 GB RAM, no GPU). App 0.67.0 from upstream main, while the owner's PC runs 0.66.0. One plugin tested (Voronoi Cutouts 0.1.2).

**Left out:** Compiler logs.

## Text
### The browser build
- Upstream has a web build (`apps/solidcraft-web`, eframe + WebGPU/WebGL2), hosted at solidcraft.io/app, with a JavaScript control API `window.solidcraft` (docs/browser-api.md).
- It cannot run plugins. `crates/craft-plugin-wasm/README.md`: "Native execution is provided on x86-64 and AArch64. On other architectures, including browser `wasm32`, functions return ... `HostError::Trap` explaining that execution is unsupported. There is no browser execution backend." `crates/engine/Cargo.toml` links craft-plugin-wasm only on x86_64/aarch64. docs/plugins.md: "The browser Plugins page remains desktop-only" and "browser execution follows".

### Building the Linux desktop app
- `cargo build --release -j3 -p solidcraft`: killed for memory (rustc SIGKILL in solidcore-kernel with linker-plugin LTO).
- `cargo build -j3 -p solidcraft` (dev profile; dependencies at opt-level 2): reached crate 737, then rustc for `solidcraft-engine` was killed for memory. Continuing with `-j1` finished: "Finished `dev` profile [optimized + debuginfo] target(s) in 32m 18s" for the rest. The engine crate's rustc peaked at about 9.3 GB RSS. Total about 70 minutes.
- Binary 1.68 GB, 580 MB stripped, 138 MB xz. Links only libc/libm/libgcc_s; X11, xkbcommon and Vulkan are loaded at run time.

### Running it
- apt: `mesa-vulkan-drivers xdotool libxkbcommon-x11-0` (Xvfb and ImageMagick were present), later `zenity`.
- `Xvfb :99 -screen 0 1600x1000x24`, `HOME=/tmp/schome WGPU_BACKEND=vulkan solidcraft --control 7878`. Log: "SolidCraft graphics: Vulkan, MSAA 1x (requested 4x), llvmpipe (LLVM 20.1.2, 256 bits) (Cpu)", "control server listening on 127.0.0.1:7878". Window up in about 20 s.
- xdotool mouse clicks worked at once. Keys did nothing until `xdotool windowfocus` on the SolidCraft window (no window manager).
- The dialog-hook preview did not show until the pointer moved: the app repaints on input.
- Preferences › Plugins › Install plugin… did nothing visible without a desktop portal; with zenity installed a GTK file chooser opened. Typing the path (Ctrl+L, path, Return) and OK opened the install review: "Voronoi Cutouts 0.1.2", "It asks for: Use of 6 SolidCraft commands", each entry "Ribbon: Plugins (unrecognized tabs appear under Plugins)". Clicking Install worked (on the 0.66 PC it ignored clicks); toast "Installed Voronoi Cutouts 0.1.2"; card says "Approved for nothing yet".
- MCP bridged to the app: `solidcraft-cli mcp --connect 127.0.0.1:7878 --token <token>` works. `plugin.install {path}` needed `--allow-path` for both the zip's folder and `$HOME/.local/share/solidcraft/plugins`, which must exist ("allow-path ... ignored: it doesn't exist").

### UI test of Voronoi Cutouts 0.1.2
- Ribbon: Model tab, group "Plugins", buttons "Voronoi Panel" and "Voronoi Cutout". (One button per entry, the 0.1.1 change.)
- Voronoi Panel: click opened the dialog with Width 120, Height 80, Thickness 3, Border 6, Cells 40, Wall 2.5, Corner rounding 1.5, Evenness 3, Seed 1, Preview on, buttons Cancel / Make panel. Hint "40 holes, 54 % of the plate open" (the 0.66 PC showed 55 % for seed 5). Preview drawn in yellow after a pointer move. Cells 60: hint "60 holes, 49 % of the plate open", preview updated. Make panel: toast "Voronoi Panel finished.", Body1, Sketch1, Sketch2, four timeline items. MCP `measure`: bbox 120 x 80 x 3, closed, 596 faces, mass 18.99 g at 1.29 g/cm3 (14,722 mm3, 51 % of the solid 28,800 mm3).
- Voronoi Cutout on a 120 x 80 x 10 box (`solid.box` via MCP): dialog "Face * Select", "Fill in Face to run.", Cut pattern disabled. Clicking the top face filled "Body1 · face 0", hint "24 holes, 63 % of the window open", red preview of the cuts. Cut pattern: holes cut through all, Sketch1 added, one feature in the timeline.
- Screenshots: /mnt/project-files/screenshots/cloud-app/1-install-review.jpg … 5-cutout-result.jpg.
