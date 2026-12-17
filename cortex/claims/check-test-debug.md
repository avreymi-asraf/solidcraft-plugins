---
type: claims
---
# Check, test and debug

How a plugin is inspected, run and tested against the host, and what its failures look like.

## inspect-reads-without-executing
`plugin.inspect` reads a package's static manifest and component bytes without executing plugin code, and returns an `approval` hash that `plugin.run` must be given.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Inspect and run another package", first paragraph
    > `plugin.inspect` reads its static manifest and component bytes without executing
    > plugin code. Review the package, its command grants and limits before passing its
    > returned `approval` hash to `plugin.run`.
- conditions: SolidCraft commit 7830a1cc (v0.66.0), CLI/MCP.

## approval-hash-covers-exact-content
The approval hash identifies the exact package content, so any change to the manifest, even whitespace, needs a new `plugin.inspect` and the new hash before `plugin.run` accepts it.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Inspect and run another package", after the run command
    > Changing even whitespace in the manifest requires inspecting and reviewing it again.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Troubleshooting", "Approval mismatch"
    > restore the bundled files, or inspect and review modified
    > package contents before using their new hash.
- conditions: SolidCraft commit 7830a1cc (v0.66.0). For a development loop this means inspect, then run, after every rebuild.

## cli-script-runs-plugin
A plugin can be run headless by a CLI script, a JSON array of `{"command", "params"}` objects, where `plugin.run` takes the package `path`, the `approval` hash, the `entry` name and the entry's `params`, run with `solidcraft-cli run <script>` (`--results`, `--json-out`, `--save`).
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Inspect and run another package", the inspect and run scripts and commands
    > Run `bin\solidcraft-cli.exe run inspect.json --results --json-out inspection.json`.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], same section, the run script
    > "approval":"COPY_THE_EXACT_APPROVAL_FROM_INSPECTION",
    > "entry":"make",
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], same section
    > Then run `bin\solidcraft-cli.exe run run.json --results --save box.sc`.
- conditions: SolidCraft commit 7830a1cc (v0.66.0), Windows test distribution; paths in a script are relative to the directory the CLI runs from.

## desktop-needs-standalone-plugin-run
A desktop control client must send `plugin.run` as a standalone `engine.execute` request; `engine.batch` and `engine.script` refuse it before applying any earlier edits.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Inspect and run another package", last paragraph
    > A desktop control client must send `plugin.run` as a standalone `engine.execute`
    > request; desktop batches and scripts refuse it before applying any earlier edits.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Troubleshooting", "Desktop asks for a standalone request"
    > send one `engine.execute` containing
    > `plugin.run`, outside `engine.batch` and `engine.script`.
- conditions: SolidCraft commit 7830a1cc (v0.66.0), desktop app.

## listing-never-executes
Listing or enabling a plugin in Preferences > Plugins never executes it.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "GUI behavior and current boundaries", first paragraph
    > Listing or enabling a package
    > never executes it. The CLI/MCP and standalone desktop command are the execution
    > entry points; this version has no dedicated plugin action panel or installer.
- conditions: SolidCraft commit 7830a1cc (v0.66.0), test build, where the guide names the CLI/MCP and the standalone desktop command as the only execution entry points; other docs at that commit (plugin-panels.md, plugin-runtime.md) not yet added and may differ.

## cli-ignores-gui-plugin-settings
The standalone CLI does not inherit the desktop app's plugin settings; its ceilings come from `--plugin-limits <file>` or the original defaults.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "GUI behavior and current boundaries", first paragraph
    > The CLI is a separate process and does not inherit the GUI's plugin settings.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Explicitly allow a larger plugin budget", CLI step 2
    > Missing
    > settings keys use the original ceilings; omitting the flag uses all original ceilings.
- conditions: SolidCraft commit 7830a1cc (v0.66.0).

## raise-ceilings-cli-plugin-limits
To run a plugin whose manifest asks for more than the original ceilings, the standalone CLI (and `mcp --headless`) takes `--plugin-limits <json>` with keys `max_fuel`, `max_memory_mib`, `max_host_calls` and `max_deadline_ms`, but refuses to override the policy of a connected desktop, whose ceilings are set in Preferences > Plugins.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Explicitly allow a larger plugin budget", CLI steps 1 to 3
    > {"max_fuel": 200000000000, "max_memory_mib": 512, "max_host_calls": 2000, "max_deadline_ms": 120000}
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], same section, CLI step 3
    > Headless MCP uses the same flag with `mcp --headless`. For a connected desktop, change the
    > desktop preferences instead; the CLI refuses to override a connected application's policy.
- conditions: SolidCraft commit 7830a1cc (v0.66.0).

## inspect-reports-limits-fit
`plugin.inspect` reports whether the manifest's requested limits fit the host's, through `manifest.runtime.limits`, `host_limits`, `within_host_limits` and `limits_error`, without running code.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Explicitly allow a larger plugin budget", desktop step 1
    > Inspect the package with `plugin.inspect` and read `manifest.runtime.limits`, `host_limits`,
    > `within_host_limits` and any `limits_error`. This step does not execute code.
- conditions: SolidCraft commit 7830a1cc (v0.66.0).

## newer-capability-error
A plugin built for a newer capability than the host has is refused with a message of the form "needs commands 0.2; update SolidCraft or the plugin".
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Troubleshooting"
    > **"needs commands 0.2; update SolidCraft or the plugin":** the plugin was built for a newer
    > capability than this build has.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); the example is for commands 0.2 on a build without it.

## vendor-acceptance-test-shape
The vendor's acceptance test for its example command plugin checks, in one CLI session, the resulting body and volume after the run, after one Undo (no bodies), after Redo, after saving and reopening (no plugin execution), and renders a snapshot.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us. The script itself is not in the source; only its checks and its PASS line are.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Run the Windows test distribution", step 4 and the table of checks
    > They inspect the exact bundled
    > component, run it, check the volume, undo once, redo, save and reopen the design,
    > and render an image.
- conditions: SolidCraft commit 7830a1cc (v0.66.0), example-box on the Windows test distribution (expected 600 mm3). A pattern a plugin's own end-to-end test could follow.
