---
name: solidcraft
description: Get and drive SolidCraft for plugin work - build solidcraft-cli, run the real desktop app on a virtual screen in the cloud sandbox (or reach the one on the owner's Windows PC), install a plugin and run its entries, and avoid the known GUI and checker traps. Use before building, installing, checking, testing or running a SolidCraft plugin, or when SolidCraft or its CLI is not reachable.
---

# SolidCraft: getting it and driving it

How an agent in this project gets a working SolidCraft to build plugins against: the CLI in the cloud sandbox for `plugin check` and `plugin test`, and the real desktop app for installing, running and the UI test. The desktop app runs in the sandbox itself (see [The app in the cloud](#the-app-in-the-cloud)); the owner's PC is the fallback. What a plugin is and how to write one lives in the cortex (`cortex/pages/overview-how-to-build-a-solidcraft-plugin.md`); this skill is about the tools around it.

Everything here was observed on 2026-12-17 with SolidCraft v0.66.0 on the PC and solidcraft-cli 0.67.0 built from upstream 641e72b7. The record is `sources/extract/exp-obtain-cli-and-app-2026-12-17.md`. Check versions again before trusting a detail.

## The loop

The whole cycle on one page, from a change to the owner's PC, with what each step taught us: [deployment-cycle.md](../../../deployment-cycle.md).

1. **Build** the component in the sandbox: Rust, target `wasm32-unknown-unknown`, then `wasm-tools component new`. See [Toolchain](#toolchain).
2. **Check and test** with the CLI: `solidcraft-cli plugin check <package>` and `solidcraft-cli plugin test <package> --require-cases`. That's fast, and it catches what the docs don't spell out.
3. **Start the app in the sandbox**: `tools/cloud-app/start.sh` (see below). Copy the plugin's `.zip` to `/mnt/project-files/plugins/` too, so the owner has it.
4. **Install** in the app: Preferences › Plugins › Install plugin… and `tools/cloud-app/ui.sh pickfile <zip>`, or `plugin.install` through MCP.
5. **Run the e2e cases as an agent would, with the CLI and then with MCP:** `tools/e2e/e2e.py cli|mcp <package> e2e/cases.json`. Those cases are planned option combinations plus a separate agent's "irrational user" cases, and each run reports fuel and host calls for profiling. In bridged 0.67 MCP, use `plugin.run`, because `<plugin-id>.<entry>` is unknown there.
6. **Test it in the UI. This step is required.** Click it as a person would, from its ribbon slot: its dialog, preview and result, with the defaults and with odd values. A plugin that passes check, test and an MCP run can still be broken in the UI.

**Testing policy** (the owner's, 2026-12-17): e2e tests are the important ones. Every plugin must suit three users: an agent with the CLI, an agent with MCP (different tools) and a person in the UI. Expect them to act irrationally. Failing is acceptable only where the software isn't meant to work, and even then without a hang, a crash or a broken design. Profiling comes after. Unit tests are only for complicated calculations. The details and the traps are in [references/testing.md](references/testing.md), which follows the [testing skill](../testing/SKILL.md).

**Read [docs/plugin-interface-principles.md](../../../docs/plugin-interface-principles.md) before designing a plugin.** It holds the owner's principles for what a plugin asks, answers and leaves behind: three users on one entry, fields that appear when they apply, one step, and a result that is clearly named, grouped in one History folder and manageable with SolidCraft's standard tools. Its "Check before shipping" list is part of the UI test.

Designing the entries themselves (names, descriptions, replies, refusals) so that both a person and an agent can use them is covered in [references/agent-friendly-ui.md](references/agent-friendly-ui.md).

Making it look and speak like SolidCraft (words, placement, dialogs, panels, icons, option pictures) is covered in [design-language/README.md](../../../design-language/README.md): draw icons for modes to the app's rules and check them with `check_icons.py`, render pictures of things with SolidCraft itself (`design-language/kit/render_options.py`), and record the dialog in use with `tools/cloud-app/record.py` to judge it.

## Toolchain

- **Getting the CLI.** GitHub release downloads and `gh api` are refused from the sandbox. The PyPI `solidcraft` wheel is pure Python and downloads the CLI from those same GitHub releases, so it doesn't help either. What works is building from source:
  `git clone --depth 1 https://github.com/tangency-labs/solidcraft && cd solidcraft && cargo build -p solidcraft-cli -j3`
  `rust-toolchain.toml` installs Rust 1.99.1 with the wasm target. The build takes about 35 minutes on 4 cores. Don't run other builds beside it, and keep `-j3`, because default parallelism ran out of memory.
- **A built copy may already exist** at `/mnt/project-files/tools/solidcraft-cli-0.67.0-linux-x86_64`. Copy it, `chmod +x`, and run `--version`.
- **wasm-tools:** `cargo install wasm-tools --locked`.
- **Plugin builds need a toolchain that has the wasm target.** If `stable` lacks it you get `error[E0463]` on the first crate. Use `RUSTUP_TOOLCHAIN=1.99.1`, or `rustup target add wasm32-unknown-unknown`.
- **Versions:** the plugin WIT is identical in v0.66.0 and 0.67.0, so a 0.67 CLI checks plugins for the 0.66 app. Re-check with `git diff v0.66.0 HEAD -- crates/craft-plugin/wit` when the versions move.

## The app in the cloud

The Linux build of the desktop app runs in the sandbox on a virtual screen (Xvfb, Vulkan on the CPU through Mesa lavapipe), and is driven with real clicks and keys (xdotool), screenshots, and MCP bridged to it. Everything a UI test needs worked there on 2026-12-17: the install review, the ribbon buttons, plugin dialogs with live preview, face picking, the result. Scripts and traps: [tools/cloud-app/README.md](../../../tools/cloud-app/README.md).

- `tools/cloud-app/start.sh` unpacks the built app from `/mnt/project-files/tools/solidcraft-app-*.xz` and starts it in about 20 s. Building it again takes about 70 minutes (dev profile, `-j3`, then `-j1` for the engine crate; release builds run out of memory).
- **The browser version is no substitute.** solidcraft.io/app and `apps/solidcraft-web` cannot run plugins: there is no WASM-in-browser plugin backend upstream.
- **It is 0.67.0 (upstream main), the PC has 0.66.0.** The plugin WIT is the same. Before calling a plugin done for the owner, check the release notes for UI changes between the two, or do one last check on the PC.
- Look at screenshots with the Read tool. `ui.sh shot` moves the pointer first, because the app repaints only on input.

## The app on the owner's PC

The details are in [references/using-solidcraft.md](references/using-solidcraft.md), and how to test a plugin there is in [references/testing.md](references/testing.md). The essentials:

- The owner's Windows PC runs SolidCraft with a local MCP server named `solidcraft`, reachable as `mcp__remote-devices__solidcraft__*` once the thread is connected to the device. Its tools are `find_commands`, `call_command`, `batch`, `inspect_design`, `measure`, `screenshot`, `skill_reference` and others. It is bridged to the running app, so what it does shows in the open design.
- **Prefer MCP over clicking.** It is faster and exact, and it reports fuel, memory and host-call usage. Use computer use for what MCP can't do: the install review, plugin dialogs and how things look. Every plugin still gets a UI test (step 6), because MCP skips the ribbon and the dialog.
- **The MCP server only reads its own folders** (its recovery and scratch folders). For any other path, `plugin.check`, `plugin.inspect`, `plugin.install` and a screenshot `path` are refused until the owner adds `--allow-path <dir>` to the server's args in the Claude desktop config.
- **Computer use stops while the PC is locked.** When a click reports `Lockapp` in front, ask the owner to unlock the PC.

## Before writing a plugin

Look for the feature in SolidCraft first: `find_commands` with the idea's words. For example, the built-in `solid.cell_grid` already makes Voronoi cell patterns. A plugin should add something the app doesn't have, or a much better workflow for it.
