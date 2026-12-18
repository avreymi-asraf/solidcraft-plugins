# Deployment cycle

How a plugin change gets from code to the owner's PC, and what each step taught us. We went round
it end to end with Lettering 0.1.0 and 0.1.1 on 2026-12-17. The linked docs have the details.

```
change → build → fast checks → e2e by CLI → cloud app (install, e2e by MCP, UI) → record
   ↑                                                                                 ↓
owner's feedback ←── owner installs ←── zip to the PC ←── merge ←── pull request ←───┘
```

## 1. Change the plugin

- **Look for the feature in SolidCraft first** (`find_commands` with the idea's words). A plugin
  should add what the app lacks.
- **Bump the version in `plugin.json` and `Cargo.toml` together**, and let `Cargo.lock` follow. A
  new field is a patch version (Lettering 0.1.0 → 0.1.1).
- **A new field needs three things so that older work keeps working:** a `default` in the add
  entry; no default in the edit entry, so that an empty field keeps the saved value; and a default
  when reading settings saved by an older version. Lettering's `store.rs` gives `letter_spacing: 0`
  to letterings made by 0.1.0.
- **Dialog text is for people:** no JSON or backticks in what the dialog shows. Agents get the
  details from the reply and its `next` calls.
- **Name the field in a refusal's own words.** The CLI drops the field name from a plugin's
  refusal ("Lettering: must be at least -3 mm…").

## 2. Build

```sh
cd plugins/<id>
export PATH=/tmp/bin:$HOME/.cargo/bin:$PATH RUSTUP_TOOLCHAIN=1.99.1
./scripts/build.sh            # dist/<id>/ for the checks, dist/<id>.zip to install
```

- **Needs Rust 1.99.1** with the `wasm32-unknown-unknown` target, and `wasm-tools`.
- **The sandbox can't download the CLI.** A built copy is at
  `/mnt/project-files/tools/solidcraft-cli-0.67.0-linux-x86_64`: copy it to `/tmp/bin/solidcraft-cli`
  and `chmod +x` it.
- **The build is reproducible:** the same source gives the same `plugin.wasm` hash. If you build a
  variant for an experiment, rebuild before shipping and compare the hash with the build you tested.

## 3. Fast checks

```sh
solidcraft-cli plugin check dist/<id>
solidcraft-cli plugin test dist/<id> --require-cases   # the folder: the zip leaves tests/ out
cargo test --lib                                       # only for real calculations
```

## 4. e2e as an agent with the CLI

```sh
HOME=/tmp/clihome PATH=/tmp/bin:$PATH SCCLI=solidcraft-cli python3 tools/e2e/e2e.py cli \
  plugins/<id>/dist/<id> plugins/<id>/e2e/cases.json --out cli.json
```

- **Give it its own `HOME`.** It installs the zip there, away from the cloud app's plugins.
- **After a failure, re-run only those cases** with `--only id1,id2`.
- **Must-work cases need `bodies_added`, and edit cases need a `reply` check.** An edit that changed
  nothing passed until a case checked the settings in the reply.
- **For a new plugin or a big change**, add the irrational-user agent's cases
  ([testing.md](.claude/skills/solidcraft/references/testing.md)). That agent found the bugs that
  the planned cases missed.
- Lettering 0.1.1: 115 cases, 97 s of run time.

## 5. The cloud app: install, e2e by MCP, the UI

`tools/cloud-app/start.sh` starts the 0.67 desktop app on a virtual screen in about 20 s
([tools/cloud-app/README.md](tools/cloud-app/README.md)). Background processes stop a few
minutes after a session goes idle, and the app stops with them. If MCP calls return nothing, check
that the app is still running.

**Install the new build over MCP, then restart the app:**

```sh
TOKEN=$(cat /tmp/schome/.local/share/solidcraft/control/7878.token)
A="--connect 127.0.0.1:7878 --token $TOKEN --allow-path $PWD --allow-path /tmp/schome/.local/share/solidcraft/plugins"
SCCLI=solidcraft-cli python3 tools/cloud-app/scmcp.py \
  '[["call_command",{"id":"plugin.install","params":{"path":"<zip>","dry_run":true}}]]' -- $A
# gives approval and archive; send them back: {"path", "approval", "archive", "replace": true}
```

- **MCP may use only its `--allow-path` folders, and the open design must be in one of them**, or
  every call is refused ("the active design is outside the folders this caller may use").
- **Restart the app after replacing a plugin in it.** Otherwise its dialog said "approval does not
  match this manifest and component".
- **Check that the installed `plugin.wasm` has the built one's sha256.**
- **Before reopening a design after the app was killed**, delete the stale `.~<name>.sc.lock` next
  to it, or SolidCraft asks to recover it.

**Run the e2e cases by MCP:**

```sh
SCCLI=solidcraft-cli python3 tools/e2e/e2e.py mcp plugins/<id>/dist/<id> plugins/<id>/e2e/cases.json \
  --plugin-path /tmp/schome/.local/share/solidcraft/plugins/<id> --out mcp.json -- $A
```

- **It first closes every open tab, discarding changes,** so save what you need before running it.
- **The two agent runs agree case by case.** Lettering 0.1.1 passed 115 of 115 on both.
- **Without the app, run the same cases against headless SolidCraft.** Install the zip into a
  `HOME` of its own (`HOME=/tmp/mcphome solidcraft-cli exec plugin.install '{"path": "<zip>",
  "replace": true}'`), then give `e2e.py mcp` that folder as `--plugin-path` and
  `-- --headless --allow-path "$PWD" --allow-path /tmp`. Keep `--plugin-path`: headless 0.67
  drops fields sent flat to `<plugin>.<entry>` and runs the defaults instead.

**Test the UI by hand** with `tools/cloud-app/ui.sh`: the ribbon buttons, the dialog, the
preview, the face picks and some odd values. This step finds what agents miss, such as wording
written for agents, angles without a unit, and host errors that only the dialog's picks reach.

- **After a run, close the dialog and go through "Check before shipping"** in
  [docs/plugin-interface-principles.md](docs/plugin-interface-principles.md): names in the
  Browser and History, one folder, a change made in the Parameters table or with Move/Copy, then
  the plugin's Edit, which must keep it. Open every dialog once: 0.2.0 of both plugins passed
  all agent runs with a red error and ten-line descriptions in their dialogs.
- **Move the pointer off the part before a screenshot.** The selection highlight hides the
  preview's colours.
- **To replace a number,** click the field, press ctrl+a and type. Use `ui.sh paste` for Hebrew or
  Arabic.
- **What SolidCraft does in dialogs** (0.66 and 0.67):
  - A second click on the same face doesn't move a pick. Clear it (×) first.
  - The first pick field fills itself from whatever is selected when the dialog opens.
  - The text box shows several right-to-left words in reverse order. The part comes out right.
- **What the dialog hook gets:** its `values` held only the picks and checkboxes. A `value` patch
  overrides the person's later clicks in the dialog, but never a script's value. To explain a
  field, use a `hint`, not a `value` patch.

## 6. Record what happened

- **The plugin's README:** its fields, a Status section (version and results), and the known
  SolidCraft issues.
- **One experiment source for each round,** `sources/extract/exp-<id>-e2e-<date>.md`, with the
  reports and screenshots in `sources/raw/`. Shrink screenshots to 256-colour PNGs of about 120 KB.
  Before committing, search the raw files for the app's control token.
- **Screenshots for the owner** go in `/mnt/project-files/screenshots/<id>-e2e/`.

## 7. Pull request and merge

- **Work on the session's `claude/...` branch.** Once its PR has merged, restart the branch from
  `origin/main` before the next change.
- **Only `gh api` (REST) works here.** Open the PR with `POST repos/{owner}/{repo}/pulls` and
  assign the owner. A review request fails, because the owner is the PR's author. Merge with
  `PUT .../pulls/{n}/merge -f merge_method=merge`.
- **The repo has no CI, so steps 3 to 5 are the gate.** Threads may merge their own PRs: that is
  the owner's standing permission (2026-12-17).

## 8. Deliver to the owner's PC

- **Put the zip in two places:** `/mnt/project-files/plugins/<id>-<version>.zip`, and the PC with
  `device_commit_files` to `C:\Users\avrahamas\code\solidcraft-plugins\<id>-<version>.zip`. Check
  its sha256 there with `device_bash` (`$HOME/mnt/solidcraft-plugins/`).
- **The owner installs from the zip.** URL installs wait for later, by the owner's choice. The
  route is Preferences › Plugins › Install plugin…. On 0.66 under computer use:
  - The review's Install button ignored clicks. Enter works.
  - Preferences stopped taking clicks after the file dialog. Esc closes it.
- **The PC runs 0.66 and the cloud 0.67.** The plugin interface is the same. Some things differed:
  - **On 0.66, MCP runs an entry as its own command:** `call_command` with id `<id>.<entry>` and
    params `{approval, params: {...fields}}`. Fields sent flat fail ("Lettering: is required").
  - **The approval comes from `plugin.tools {name: "<id>.<entry>"}`.**
  - **`plugin.run` is refused there,** because the plugins folder is outside the MCP's folders.
  - **An MCP screenshot `path` outside its folders is refused.** The image the tool returns is also
    saved in the sandbox under `/tmp/claude-tool-results/`.
- **Test on the PC only when the owner asks.** Open a test design in its own tab. Leave the owner's
  tabs and their SolidCraft version alone: don't take the 0.67 update. Use computer use for
  SolidCraft only. A locked PC gives black screenshots.
- **Lettering 0.1.0 on the PC:** it installed from the zip, and its ribbon buttons opened the dialog
  with its live preview. Add, Edit, undo, the Parameters table and an MCP run all worked.

## 9. The owner's feedback starts the next round

The PC test of 0.1.0 brought two asks within the hour: moving the words, and the order of Hebrew
words in the text box. They became 0.1.1 the same evening, through the same cycle: one new field,
clearer hints for moving the words, and five new cases.
