---
type: claims
---
# Plugin kinds and contract

What the host requires of a plugin and what it allows and refuses: the component format, WIT worlds and capabilities, manifest grants and permissions, budgets and limits, and how results are committed.

## package-must-be-wasm-component
A SolidCraft plugin package must contain a WebAssembly component; a core Wasm module (or a DLL or executable) fails at component compilation.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "What you need", second paragraph
    > A package must contain a
    > WebAssembly **component**, not just a core Wasm module.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Troubleshooting", "Component compilation failed"
    > verify this is a compatible WebAssembly component,
    > not a core Wasm module, DLL or executable.
- conditions: SolidCraft commit 7830a1cc (v0.66.0), native command host; guide captured 2026-12-17.

## host-accepts-craft-plugin-0-2-and-0-1
The command host at 7830a1cc runs guests built for `craft:plugin@0.2.0` and still runs those built for `craft:plugin@0.1.0`; their manifests declare the capability `commands@0.2` or `commands@0.1` respectively.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "What you need", third paragraph
    > built for this host's `craft:plugin@0.2.0` WIT, or
    > for `craft:plugin@0.1.0`, which the host still runs. Its manifests say
    > `"capabilities": ["commands@0.2"]` (or `commands@0.1`).
- conditions: SolidCraft commit 7830a1cc (v0.66.0), native command host. The bundled example-box manifest is said to need `commands@0.1` ("Run the Windows test distribution", step 2).

## old-preview-kits-need-rebuild
Plugins built against the earlier `solidcraft:plugin@1.0.0` preview WIT are refused at inspection, and editing their manifest does not fix them: the component must be rebuilt against the new `craft:plugin` WIT.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "What you need", third paragraph
    > Kits from the earlier
    > `solidcraft:plugin@1.0.0` preview are refused at inspection with a message saying what they were
    > built for; editing their manifest alone does not update compiled components, which must be rebuilt
    > against the new WIT.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Troubleshooting", the "needs commands 0.2" item
    > "was built for solidcraft:plugin@1.0.0"
    > means a kit from the earlier preview: rebuild it against `craft:plugin@0.1.0`.
- conditions: SolidCraft commit 7830a1cc (v0.66.0). The two places name different rebuild targets (the "new WIT" in general; `craft:plugin@0.1.0` in Troubleshooting); both are accepted by this host.

## wit-package-is-api-identifier
The plugin API's identifier is the package declaration in the shared WIT file `crates/craft-plugin/wit/plugin.wit` of the SolidCraft repository, where the crate `craft-plugin` also defines the app-independent manifest and `craft-plugin-wasm` the native runtime.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "GUI behavior and current boundaries", paragraph beginning "The API identifier"
    > The API identifier is the package declaration in the
    > [shared WIT](../crates/craft-plugin/wit/plugin.wit). `craft-plugin` defines the app-independent
    > manifest and `PluginHost` trait; `craft-plugin-wasm` supplies the native runtime.
- conditions: SolidCraft commit 7830a1cc (v0.66.0).

## guest-has-no-wasi-io
A plugin guest receives no WASI filesystem, network or process imports, so it cannot read files, open connections or spawn processes on its own.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "GUI behavior and current boundaries", second paragraph
    > Guest code receives no WASI filesystem, network or process imports.
- conditions: SolidCraft commit 7830a1cc (v0.66.0), native command host.

## network-imports-refused-even-unused
A component that imports sockets, HTTP or fetch is refused before instantiation even if it never calls the import, and network permission requests in the manifest are refused.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "GUI behavior and current boundaries", paragraph beginning "Entries declare"
    > Network permission
    > requests are refused, and components importing sockets, HTTP or fetch are refused before
    > instantiation, even when the import is unused.
- conditions: SolidCraft commit 7830a1cc (v0.66.0). Matters for toolchains whose standard library pulls in such imports by default.

## command-grants-exact-no-wildcard
A plugin may call a host command only if its manifest lists that exact command id; there are no wildcard grants, and the manifest's grants are further intersected with host policy.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Troubleshooting", "Command is not granted"
    > the manifest must list the exact command id; there are no
    > wildcard grants.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "GUI behavior and current boundaries", second paragraph
    > Its exact
    > manifest grants are intersected with host policy.
- conditions: SolidCraft commit 7830a1cc (v0.66.0).

## command-groups-need-user-grant
Commands that reach past the open design (groups `file`, `doc`, `app`, `plugin`) need the group requested in the manifest's `runtime.permissions.command_groups` and granted by the user; the test build described has no grant UI, so it refuses them.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Troubleshooting", "Command needs the `file` ... permission"
    > The manifest must request the group in `runtime.permissions.command_groups`,
    > and the user must grant it. This test build has no grant UI, so such commands are refused.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); "no grant UI" is stated for the branch test build only.

## file-access-only-via-approved-folders
A plugin has no ambient file access: a named files permission works only together with a matching folder the app has approved.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "GUI behavior and current boundaries", paragraph beginning "Entries declare"
    > Named files permissions require
    > matching app-approved folders; the guest has no ambient file access.
- conditions: SolidCraft commit 7830a1cc (v0.66.0).

## clock-fixed-without-permission
Without the optional clock permission, a plugin's clock returns a fixed epoch rather than wall time.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "GUI behavior and current boundaries", paragraph beginning "Entries declare"
    > The optional clock
    > permission enables wall time; without it the clock returns a fixed epoch.
- conditions: SolidCraft commit 7830a1cc (v0.66.0).

## read-entry-cannot-edit
A manifest entry declares a read or an edit effect, and an entry declared as read cannot run an edit command.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "GUI behavior and current boundaries", paragraph beginning "Entries declare"
    > Entries declare read/edit effects, input schemas and optional named menu/ribbon slots.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], same paragraph
    > A read entry cannot run an edit command.
- conditions: SolidCraft commit 7830a1cc (v0.66.0). The same paragraph says selection and target inputs are lists.

## failure-discards-whole-transaction
A command plugin runs on a scratch design, and a refused host call, trap, invalid result or exceeded budget discards the whole transaction, even when the guest caught the error; a successful edit is committed as one undo step.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "GUI behavior and current boundaries", second paragraph
    > Commands run on a scratch design
    > under an empty file scope; a refused call, trap, invalid result or exceeded budget
    > discards the transaction, including errors caught by the guest. A successful edit
    > is committed as one undo step.
- conditions: SolidCraft commit 7830a1cc (v0.66.0), command plugins.

## plugin-output-is-native-geometry
What a command plugin creates is saved as ordinary native features: reopening the saved design runs no plugin code, and the design can be evaluated and edited without the plugin installed.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us. Shown for the example-box sample only.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Run the Windows test distribution", step 5 and the table of checks
    > The box should appear as an ordinary editable native feature.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], same table
    > | Reopen the saved file | One body, volume 600 mm3; no plugin execution |
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], paragraph after the table
    > A saved result can be evaluated without the component installed.
- conditions: SolidCraft commit 7830a1cc (v0.66.0), command plugins. Consistent with plugin-defined parametric feature types not being implemented (see not-implemented-at-7830a1cc).

## not-implemented-at-7830a1cc
The test guide at 7830a1cc lists as not implemented: browser execution, automatic updates, custom panels, persistent guest storage and plugin-defined parametric feature types.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us. Other docs at the same commit (e.g. plugin-panels.md) may describe some of these differently; not yet added.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "GUI behavior and current boundaries", paragraph beginning "The API identifier"
    > Browser execution, automatic
    > updates, custom panels, persistent guest storage and plugin-defined parametric
    > feature types are not implemented.
- conditions: SolidCraft commit 7830a1cc (v0.66.0), as stated in this guide for the command host; may lag other docs.

## plugin-data-kept-in-design
A design may carry plugin data under `plugins/<plugin-id>/` in its container, which is kept byte for byte when the design is opened and saved without the plugin; at 7830a1cc nothing writes that data yet.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], paragraph beginning "A design may carry plugin data"
    > A design may carry plugin data under `plugins/<plugin-id>/` in its container. Opening and saving
    > such a design with no plugin installed keeps that data byte for byte; nothing in this version
    > writes it yet.
- conditions: SolidCraft commit 7830a1cc (v0.66.0).

## model-mesh-grant-caps
The optional `model.mesh` grant returns an evaluated body's component-local vertices and triangle indices, capped at 8192 vertices, 16384 triangles and a 1 MiB result.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], paragraph beginning "The optional `model.mesh` grant"
    > The optional `model.mesh` grant returns an evaluated body's component-local vertices
    > and triangle indices, corners at the same point shared, up to 8192 vertices and 16384 triangles, subject also to a
    > 1 MiB result cap.
- conditions: SolidCraft commit 7830a1cc (v0.66.0). The example-box sample does not request it.

## default-guest-budget
By default a plugin invocation gets 10 million fuel, 64 MiB of guest memory and a 5000 ms execution deadline, and component compilation and native CAD work do not count against that budget.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], paragraph beginning "The API identifier"
    > Defaults are 10 million fuel,
    > 64 MiB guest memory and a 5000 ms execution deadline. Component compilation and native
    > CAD work are outside the guest execution budget.
- conditions: SolidCraft commit 7830a1cc (v0.66.0). Exact limits are referred to plugin-runtime.md.

## omitted-limits-request-256-calls-5000ms
A command plugin whose manifest omits limits requests 256 host calls and 5000 ms, and raising the host ceilings does not raise what a plugin requests; importers keep a 600000 ms default deadline ceiling.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Explicitly allow a larger plugin budget", CLI step 3 and the paragraph after it
    > Command plugins still request
    > 256 calls and 5000 ms when the manifest omits limits; larger host ceilings do not increase
    > those requests. Importers retain their 600000 ms default ceiling, or a raised
    > `max_deadline_ms` when larger.
- conditions: SolidCraft commit 7830a1cc (v0.66.0).

## original-host-ceilings
The host's original ceilings for a command plugin's requested budget are 100,000,000,000 fuel, 128 MiB of memory, 256 host calls and 30000 ms of guest compute; a manifest asking for more is outside host limits until the user raises them.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Explicitly allow a larger plugin budget", first paragraph
    > The original command host ceilings are 100,000,000,000 fuel, 128 MiB, 256 host calls and
    > 30000 ms of guest compute.
- conditions: SolidCraft commit 7830a1cc (v0.66.0). "Outside host limits" is read from the inspect fields `within_host_limits` and `limits_error` (same section, desktop step 1).

## memory-ceiling-max-4096-mib
Plugin memory ceilings accept only 1 to 4096 MiB because the runtime uses Wasm32, while fuel, host-call and deadline ceilings accept positive integers up to 18446744073709551615.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], paragraph beginning "Fuel, host calls and deadline milliseconds"
    > Fuel, host calls and deadline milliseconds accept positive integers through 18446744073709551615.
    > Memory accepts 1..4096 MiB because
    > this runtime uses Wasm32.
- conditions: SolidCraft commit 7830a1cc (v0.66.0).

## guest-deadline-pauses-during-host-work
The guest compute deadline is paused while the host does native work for a plugin's call.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], paragraph beginning "Fuel, host calls and deadline milliseconds"
    > The guest compute deadline pauses during native host work.
- conditions: SolidCraft commit 7830a1cc (v0.66.0).

## desktop-result-dropped-on-change
On the desktop a plugin call computes on a worker, and its result is not adopted if the user stops it or the design, selection, context, disabled-plugin preferences or resource ceilings change before it finishes.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "GUI behavior and current boundaries", first paragraph
    > Desktop plugin calls compute on a worker. Stop, a changed design/selection/context,
    > or changed disabled-plugin preferences or resource ceilings prevent the pending result from
    > being adopted.
- conditions: SolidCraft commit 7830a1cc (v0.66.0), desktop app.
