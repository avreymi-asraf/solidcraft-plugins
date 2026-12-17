---
type: source
kind: experiment
origin: "Claude, thread 'Get SolidCraft app and CLI running'"
published: 2026-12-17
captured: 2026-12-17
location: "tangency-labs/solidcraft@641e72b7 (v0.67.0 workspace); user's Windows PC running SolidCraft v0.66.0"
version: 641e72b7bca481c9c66852ae13685cb582956215
read: full
route: written here
---
# Experiment: obtaining solidcraft-cli and driving the SolidCraft app

## Notes
**What it is and what it can establish:** Our own record of the routes tried to get a working `solidcraft-cli` in the cloud sandbox and to reach the SolidCraft desktop app on the owner's PC, with the commands run and what came out. It establishes what works in this environment on this date; it does not establish anything about other machines or networks.

**Where it got its information:** first-hand: commands run by the agent, outputs copied from the tools.

**Limits:** One sandbox (Linux x86_64, 4 cores, 15 GB RAM, egress proxy) and one Windows PC. The CLI built is 0.67.0 while the PC's app is 0.66.0; the plugin WIT file is byte-identical between the two (`git diff v0.66.0 HEAD -- crates/craft-plugin/wit` is empty).

**Left out:** Full compiler logs.

## Text
### Routes to a CLI in the sandbox (2026-12-17)
- GitHub release assets (`https://github.com/tangency-labs/solidcraft/releases/download/...`) and `gh api`: refused by the sandbox egress proxy (earlier thread).
- PyPI: `pip download solidcraft` gives only `solidcraft-0.66.0-py3-none-any.whl` (pure Python, 687 kB). Its `solidcraft/_download.py` fetches the CLI from `https://github.com/{REPO}/releases/download/v{version}` (overridable with `SOLIDCRAFT_DOWNLOAD_URL`), so it hits the same refused host. No platform wheel exists on PyPI.
- Build from source: works.
  ```
  git clone --depth 1 https://github.com/tangency-labs/solidcraft   # 641e72b7, version 0.67.0
  cd solidcraft && cargo build -p solidcraft-cli -j3
  ```
  `rust-toolchain.toml` pins 1.99.1 with the `wasm32-unknown-unknown` target; rustup installed it on first use. The whole tree is Rust (the SolidCore kernel is vendored in `solidcore/`); no C/C++ toolchain was needed.
  A first run with default parallelism, while `cargo install wasm-tools` ran beside it, was killed by the kernel (rustc `signal: 9, SIGKILL`) compiling `solidcore-kernel`. The rerun with `-j3` and nothing beside it finished: `Finished dev profile [optimized + debuginfo] target(s) in 34m 59s`.
  Binary `target/debug/solidcraft-cli`: 1,279,905,848 bytes; after `strip`: 449,013,304 bytes. `solidcraft-cli --version` -> `solidcraft-cli 0.67.0`.
- `cargo install wasm-tools --locked` -> `Installed package wasm-tools v1.264.0`.

### Building and testing the official plate-maker example with the built CLI
```
cp crates/craft-plugin/wit/plugin.wit docs/book/plugin-examples/plate-maker-src/wit/
cargo build --release --locked --target wasm32-unknown-unknown --manifest-path docs/book/plugin-examples/plate-maker-src/Cargo.toml
wasm-tools component new plate_maker_src.wasm -o plate-maker/plate-maker.wasm
solidcraft-cli plugin check plate-maker
  plate-maker 0.1.0 (command plugin): no problems
  entry   plate-maker.plate (command; fields: size, thickness)
solidcraft-cli plugin test plate-maker --require-cases
  pass  default-plate (plate), 141 ms
  plate-maker 0.1.0: 1 passed, 0 failed, 0 skipped
```
Component size 71,950 bytes.

### Voronoi Cutouts (branch claude/project-thread-p1eb9j) with the built CLI
`scripts/build.sh` under the default `stable` toolchain failed (`error[E0463]` on crate `zmij`: no `wasm32-unknown-unknown` std); with `RUSTUP_TOOLCHAIN=1.99.1` it built.
```
solidcraft-cli plugin check dist/voronoi-cutouts
  dist/voronoi-cutouts: 1 error(s), 0 warning(s)
  error   runtime.entries.panel.extensions: only an import or export slot claims file extensions and has a label
          fix: List 1 to 32 distinct lowercase extensions without the dot, such as ["f3d"], on an importer entry only.
```
The entries were command entries with `"label": "Voronoi Panel"` / `"Voronoi Cutout"`. Source of the rule: `crates/craft-plugin/src/lib.rs` `validate_kind`, `EntryKind::Command if !entry.extensions.is_empty() || !entry.label.is_empty()` (same line 1317 at v0.66.0 and 641e72b7). The error's field name says `extensions` even when only `label` is set.
With both `label` keys removed: `0 error(s), 1 warning(s)` (folder name differs from id), and `plugin test --require-cases`: 5 passed, 0 failed (panel-default 2041 ms, cut-top-face 1388 ms).

### The SolidCraft app on the owner's Windows PC
- SolidCraft v0.66.0 installed at `C:\Users\<user>\AppData\Local\Programs\SolidCraft\solidcraft.exe`, running; Start screen shows New design / part / assembly / drawing, Import, Samples.
- A local MCP server named `solidcraft` is configured in the Claude desktop app; its tools: find_commands, call_command, inspect_design, screenshot, batch, measure, body_topology, skill_reference, assistant_*.
- `find_commands "plugin"` lists 29 matches, among them plugin.check, plugin.inspect, plugin.install (path or url, dry_run, approval hash), plugin.run (approval hash, entry, params), plugin.tools, plugin.grants, plugin.remove, plugin.revoke, plugin.precompile, plugin.screen / plugin.screen_run (screen@0.1 live screens), plugin.preview, plugin.last_failure.
- `plugin.check {path: C:\Users\<user>\code\solidcraft-plugins\plate-maker}` was refused: "outside the folders this agent may use (...\AppData\Local\SolidCraft\recovery, ...\AppData\Local\Temp\solidcraft-mcp-24236-892fec); allow another folder with `--allow-path DIR`". docs/mcp.md: the MCP server reaches only the open design's folder, folders it opened or saved designs in, the recovery folder, its scratch folder and each `--allow-path DIR`.
- Computer use: clicks on the Start screen had no effect; the next action reported "Lockapp is ... currently in front": the PC was locked. A locked Windows session takes no input and screenshots come back black.
- Docs, Preferences > Plugins > Install plugin... takes a .zip whose root holds plugin.json and the component (docs/book/src/dev/plugins.md, step 9).
