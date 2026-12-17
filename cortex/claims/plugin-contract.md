---
type: claims
---
# Plugin kinds and contract

What the host requires of a plugin and what it allows and refuses: the component, the manifest, capabilities, commands and permissions, files, consent, and budgets.

## component-not-core-module
A SolidCraft plugin's code must be a WebAssembly component, not a core `.wasm` module, and the host refuses any import it does not publish instead of falling back to anything else.
- status: draft
- basis: The vendor's runtime reference, first-hand on its own host; one source, a statement of intent, not an observed run.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", last paragraph
    > The component must be a WebAssembly **component**, not an ordinary core `.wasm` module, DLL,
    > executable or script. Unsupported imports fail instantiation; the host never falls back to starting
    > another process.
- conditions: SolidCraft commit 7830a1cc (v0.66.0), experimental command runtime; doc captured 2026-12-17.

## no-wasi-no-network
The host links no WASI and no network: a component that imports sockets, HTTP or fetch is refused even if it never calls them, and a manifest asking `net: true` is refused.
- status: draft
- basis: The vendor's runtime reference, first-hand, stated in three places of the same document.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Boundary and lifecycle", step 4
    > No WASI is linked. Reserved
    > sockets, HTTP and fetch imports are refused even if unused.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", table row `permissions`
    > `net: true` is refused
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", paragraph on `files.read-file`, last sentence
    > There are no socket, HTTP, fetch or WASI imports.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## manifest-id-equals-folder
A plugin `id` is 1 to 64 lowercase letters, digits and hyphens with no leading or trailing hyphen, and it must equal the name of the package folder.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", first paragraph
    > IDs are 1..64
    > lowercase letters, digits and hyphens, without a leading/trailing hyphen, and must equal the folder
    > name.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Boundary and lifecycle", step 2
    > The package folder
    > must be named after the plugin's `id`, as Install names it; `plugin.check` accepts any folder
    > name and says when it differs.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## manifest-strict-fields
The manifest is parsed strictly: unknown fields and control characters are refused, the whole manifest is capped at 16 KiB, and name, version and description are capped at 80, 32 and 240 characters.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", first paragraph
    > Names are at most 80 characters; versions at most 32; descriptions at most 240. Control
    > characters and unknown fields are refused. The manifest has a 16 KiB byte cap.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## runtime-block-fields
An executable package declares a `runtime` block with `module` (one lowercase `.wasm` file at the package root), `entries` (1 to 32, each with `name`, `effect` read or edit, and `input_schema`), `commands`, and optional `limits` and `permissions`; a package without `runtime` is metadata-only.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", table of `runtime` fields
    > | `module` | One lowercase `.wasm` file name within the package; no directories |
    > | `entries` | 1..32 distinct entries with `name`, `effect: read \| edit`, `input_schema` and optional `slots`; legacy string ids default to edit |
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## capabilities-checked-before-code
A package with a `runtime` must list the commands capability in `capabilities` as `name@major.minor`, and the host refuses an unknown or newer capability with a typed `unsupported_capability` error when it reads the manifest, before any code runs.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source. The same paragraph names `commands@0.1` as required while its own example error names 0.2, and the WIT section makes the current capability `commands@0.2`.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", second paragraph
    > A package with
    > a `runtime` needs `"commands@0.1"`. The host checks the list when it reads the manifest
    > (inspection, listing, running) and refuses an unknown or newer capability with a typed
    > `unsupported_capability` error
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## wit-0-2-and-0-1-both-served
At commit 7830a1cc the WIT package is `craft:plugin@0.2.0` (capability `commands@0.2`), and the host also serves the frozen `craft:plugin@0.1.0`, picking bindings by the version the component imports, so a 0.1 plugin runs unchanged and gets `invalid-input` where 0.2 has `unsupported`.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Versions and capabilities"
    > The WIT package is `craft:plugin@0.2.0`.
    > [...] the host also serves the frozen
    > `craft:plugin@0.1.0` (`crates/craft-plugin/wit-0.1/plugin.wit`, `OLDER_CAPABILITIES`), choosing
    > the bindings by the version the component's imports and exports name, so plugins built against
    > 0.1 run unchanged and see `invalid-input` where 0.2 has `unsupported`.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. The same document says that while a version is 0.x a minor version may break the previous one.

## commands-listed-exactly
A plugin may call only the command ids it lists in `runtime.commands`: at most 128 exact ids from the app's MCP catalog, with no wildcards or aliases.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source, two places.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", table row `commands`
    > At most 128 exact command ids from the app's MCP catalog
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Command and data surface", first paragraph
    > A package lists the exact ids it
    > calls; there are no wildcards or aliases.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## sensitive-command-groups
Commands that reach past the open design are in four groups (`file`, `doc`, `app`, `plugin`); a manifest that lists such a command without requesting its group in `permissions.command_groups` is refused when read, and at run time the group must also have been granted by the user.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Command and data surface", first paragraph and the paragraph after the table
    > each group is refused unless the manifest asks for it in `permissions.command_groups` **and**
    > the user grants it, as folders are
    > [...]
    > A manifest that lists a grouped command without its group is refused when it is read.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. The `file` group includes all `file.*`, `library.*`, `sketch.insert_*` and the export commands named in the table.

## read-entry-read-commands-only
An entry declared with `effect: read` can call only commands that the app catalog marks as read.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", end of the paragraph on slots
    > A read entry can call only commands marked read in the app catalog.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## refusal-poisons-transaction
A refused host call, such as a missing permission or an exceeded call count, discards the whole run's transaction, even if the guest catches the error and returns success.
- status: draft
- basis: The vendor's runtime reference, first-hand; stated in three places of one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Command and data surface", paragraph after the table
    > A refused
    > call is a typed `permission_denied` error naming the group, and it poisons the transaction like
    > any other refusal.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Boundary and lifecycle", step 5
    > Refused calls poison the transaction, even if guest code
    > catches the error and returns success.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Budgets and limits", paragraph on `over_ceiling`
    > A call-count refusal discards the whole transaction,
    > even if the guest catches the error.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## run-accepted-only-if-features-evaluate
A run's edits are kept only if the result is valid JSON, every feature it added or changed evaluates, no feature newly fails, and the budget held; then they land as one undo step, while a feature that fails mid-run is not a refusal and can still be fixed or deleted before the entry returns.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Boundary and lifecycle", steps 5 and 6
    > A feature that fails to compute is not a refusal: the
    > command's reply carries the feature and its `error`, as it does from a script, and the run goes
    > on.
    > [...]
    > The result must be valid JSON, every feature the run added or changed must evaluate (unless it
    > is suppressed), no feature may fail that did not fail the same way before the run, and the call
    > must remain within its budget. Only then are the native results accepted as one undo step.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. Edits run on a scratch session and are adopted only on success.

## no-state-between-runs
Every invocation gets a fresh component instance, so a plugin keeps nothing in guest memory between runs; data that must persist with a design goes through the `storage.*` commands under the `storage@0.1` capability.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Boundary and lifecycle", paragraph after the steps
    > Every invocation gets a fresh instance, so guest memory is not persistent state.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Per-design plugin data"
    > A plugin with the `storage@0.1` capability
    > reads and writes its own folder through the `storage.*` commands
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. Per-design data lives in `plugins/<plugin-id>/` of the design container; saving such a design as plain `.json` is refused.

## plugin-emits-native-features-only
A plugin cannot define a custom feature type or be replayed on parameter changes: it computes outside the kernel and emits ordinary native commands or validated native features through `timeline.add`.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Per-design plugin data", last paragraph
    > A plugin computes its specialised behaviour externally, then emits ordinary native commands or
    > validated native features through `timeline.add`.
    > [...]
    > This initial boundary does not promise arbitrary B-rep construction, a stable binary
    > kernel serialization, persistent custom feature types, or automatically replaying plugin code on
    > parameter changes.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17; stated for "this initial boundary".

## model-mesh-size-limits
`model.mesh` is the read-only way for a plugin to get a body's geometry, and it refuses meshes over 8192 vertices or 16384 triangles (after merging shared corners); a smaller mesh can still fail the 1 MiB host-result limit.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Per-design plugin data", paragraph on `model.mesh`
    > The command refuses more than 8192 vertices or 16384 triangles after that, naming the counts. A plugin's host-call result must
    > also fit the JSON byte limit; a smaller mesh can still exceed that limit and be refused.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. Default tolerance 0.05 mm; positions in component-local millimetres.

## empty-file-scope-by-default
Commands a plugin runs have no file access by default: ungrouped commands run under an empty file scope, and file access comes only from folders the manifest requests and the user approves, so declaring a folder name grants nothing.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source, several places.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Command and data surface", paragraph after the table
    > Ungrouped commands run under an empty file scope, so even a feature that names
    > an external font or linked design gets no file access.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", paragraph on `files.read-file`
    > Declaring a folder
    > name does not itself grant access.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## grant-path-syntax
In the parameters of a granted `file` or `doc` command, a string `grant:<name>/<path>` names a file in the folder granted as `<name>`, and the host replaces it with the absolute path before the command runs.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Command and data surface", paragraph after the table
    > In such a command's parameters, any string `grant:<name>/<path>` names a file in the folder granted as `<name>`. The host replaces it with that file's absolute path before the command runs
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. Input-only commands may use read-only grants; commands that can write need read and write. Outside a plugin's `file` and `doc` commands `grant:` is an ordinary path.

## missing-file-is-invalid-input
Reading a file that does not exist through `files.read-file` returns `invalid-input` (field `path`, reason "no such file") without failing the run, so an entry can create its file on first use.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", paragraph on `files.read-file`
    > Reading a file that does not exist returns `invalid-input`
    > (field `path`, reason "no such file") without failing the run, so an entry can create its file
    > on first use.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## file-writes-staged-until-commit
Plugin file writes go to temporary sibling files and replace their targets only after the guest succeeds and the app transaction commits; a trap or refusal leaves targets untouched, but publishing several files is not atomic.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", paragraph on `files.read-file`
    > Writes use temporary sibling files,
    > and reads in the same call see their staged content. Targets are replaced only after successful guest execution and app
    > transaction commit.
    > [...]
    > publication of several files is not atomic.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## clock-fixed-without-permission
Without the `clock` permission, `clock.now` returns a fixed epoch rather than the wall clock.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", paragraph on `files.read-file`
    > `clock.now`
    > returns a fixed epoch without the clock permission.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## slots-where-entries-appear
Every installed entry appears in the Model tab's Plugins group and Plugins menu regardless of its slots; a declared `slots` item draws only under the File or Help menu or an existing Design ribbon tab (names matched ignoring case), and other names draw nothing.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", paragraph on slots
    > SolidCraft matches File and Help menu names ignoring case; other menu names draw no
    > host menu items. The Model tab's Plugins group (and its Plugins menu) lists every installed entry regardless of its slots.
    > Ribbon names match the existing Design tabs ignoring case; Model and unknown names draw no extra
    > button, and there is no separate Plugins tab.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. Only enabled plugins contribute slots; a slot never supplies UI code.

## consent-hash-covers-exact-bytes
`plugin.run` runs only with the exact content hash `plugin.inspect` returned, which covers the exact manifest and component bytes, so any change to either, even whitespace in the manifest or its declared limits, requires a fresh inspect.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source, two sections.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Consent and identity", first paragraph
    > `plugin.inspect` returns SHA-256 of a domain tag, the manifest byte length, exact manifest bytes,
    > and exact component bytes. `plugin.run` compares it before instantiation. Whitespace changes to a
    > manifest also require reinspection.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Approve the package's actual request"
    > The content hash covers the declared budgets: editing them requires fresh inspection and approval.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. The hash is an identity check, not a signature.

## default-invocation-budget
A plugin that omits `runtime.limits` gets 10,000,000 fuel, 64 MiB of memory, 256 host calls and a 5000 ms guest deadline, however high the host ceilings are; a `limits` object, when present, must give `fuel`, `memory_mib` and `deadline_ms`.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source, two sections.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Approve the package's actual request", first paragraph
    > Omitting that object requests 10 million fuel, 64 MiB, 256 host calls and 5000 ms, even under
    > much larger host ceilings.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Manifest", table row `limits`
    > Optional object requiring `fuel`, `memory_mib` and `deadline_ms`, with optional `host_calls` (default 256) and `stack_kib`
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## host-ceilings-user-only
A package can request more than the defaults, but it runs only if the user's host ceilings allow it (default ceilings 100,000,000,000 fuel, 128 MiB, 256 host calls, 30 s for commands); only the user can raise them, in Preferences or a CLI `--plugin-limits` file, never a package or a design.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Budgets and limits", table
    > | Guest fuel per invocation | 10,000,000; user host ceiling defaults to 100,000,000,000 |
    > | Guest memory | 64 MiB; user host ceiling defaults to 128 MiB; one memory total |
    > | Guest compute deadline | 5 s; user host ceiling defaults to 30 s for commands (600 s for importers) |
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Change the host ceilings without rebuilding", last paragraphs
    > GUI preferences and CLI
    > startup files are separate user settings; a package or saved design cannot supply either.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Approve the package's actual request", worked example
    > The user must raise `max_host_calls` to at least 2000 before that package can run.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. The 128 MiB ceiling is called a conservative policy choice, not a measured minimum.

## host-call-ceiling-equals-default
Host calls are the one budget whose default host ceiling (256) equals the default request, so a package that declares more than 256 `host_calls` cannot run anywhere until the user raises `max_host_calls`, while fuel, memory and deadline have headroom above their defaults.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source. The comparison across the budgets is read from its table; its worked example shows the host-call case.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Budgets and limits", table
    > | Host engine calls | 256 per invocation; user host ceiling defaults to 256 |
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Approve the package's actual request", worked example
    > For example, a command plugin that needs 1588 native commands can declare
    > `"limits": {"fuel": 10000000, "memory_mib": 64, "host_calls": 2000, "deadline_ms": 5000}`.
    > The user must raise `max_host_calls` to at least 2000 before that package can run.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. Applies to command plugins; importers have a separate fixed host-import count of 1,048,576.

## deadline-counts-guest-time-only
The guest deadline counts only the time the guest's own code runs (instantiation included); time inside native host commands does not count, so a long native operation does not need a larger deadline.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Approve the package's actual request", paragraph on fuel and epoch checks
    > Time spent inside native host work does not consume the guest compute
    > deadline. Guest instantiation and execution share that deadline.
    > [...]
    > A long native operation therefore does not require a larger guest
    > deadline merely because the operation takes longer than five seconds.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## json-size-limits
Entry parameters, each single host-call result and the final result are each limited to 1 MiB of JSON, and log messages to 1 KiB each and 64 KiB per call.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Budgets and limits", table
    > | Params, one host result, final result | 1 MiB each, bounded JSON parser depth |
    > | Log messages | 1 KiB each, 64 KiB per call; control characters stripped |
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. Component input is limited to 16 MiB.
