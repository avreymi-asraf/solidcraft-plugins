---
type: claims
---
# Check, test and debug

How a plugin is checked, tested and debugged: `solidcraft-cli plugin check`, `plugin test`, the test-case format, and diagnosing failures.

## plugin-check-gives-fix-and-exit-code
`plugin check` prints each problem with how to fix it, exits with an error when there is one, and with `--json` prints the same as data (the reply of the `plugin.check` command, which MCP clients can also call).
- status: checked
- basis: The vendor's own tutorial, first-hand, with an example error and its fix line; the community template's README says the same of the fix lines, second-hand on the CLI's behaviour and without output. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 6: check it"
    > Each problem comes with how to fix it, and the command exits with an error when there is one
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Check and test"
    > `plugin check` reports problems in the package, each with how to fix it.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17; template at 8eda628 (SolidCraft 0.50.0 or later, CI on 0.55.0). On a folder, `tests/` and hidden files are left out, as they are from the `.zip`.

## plugin-test-uses-real-installer-and-limits
`solidcraft-cli plugin test` first checks the package as `plugin check` does, installs it into a scratch folder with SolidCraft's own installer, and runs each case on a new session through the same `plugin.run` (or `file.import` for an importer) the app uses, under its real limits, without installing anything for the user.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 7: test it", paragraph after the output
    > Each case then runs on a new session, through the same `plugin.run` (or, for an importer, `file.import`) the app uses, with its real limits.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## test-case-json-format
A plugin test case is one JSON file in the package's `tests` folder with `entry`, optional `params`, an optional `design` or `file` from `tests`, optional `grants`, and an `expect` block (`error`, `message`, `reply`, `model`, `files`, `tolerance`).
- status: checked
- basis: The vendor's own tutorial, first-hand (case field table and three worked cases). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 7: test it", case field table
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. A design saved in `tests` as `.json` is not read as a case.

## test-expect-model-uses-inspect-measure
A test's `expect.model` compares values that `inspect.measure` gives for the resulting design, as `solidcraft-cli eval` prints them, such as `body_count` and `total.volume_mm3`.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 7: test it", table row `expect.model`
    > Values `inspect.measure` gives for the resulting design, as `solidcraft-cli eval` prints them
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## test-expect-reply-shape-by-kind
In a test, `expect.reply` for a command entry matches `{"result": <what the entry returned>}`, and for an importer matches `file.import`'s reply with `bodies`, `features`, `errors` and `loss_report`.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 7: test it", table row `expect.reply`
    > `plugin.run`'s is `{"result": <what the entry returned>}`; `file.import`'s has `bodies`, `features`, `errors` and the `loss_report`.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## test-expected-error-kinds
A test's `expect.error` names the kind of failure: `permission_denied`, `command_failed`, `limit_exceeded` (or more exactly `exhausted` or `over_ceiling`), `invalid_input`, `unsupported`, `trap`, `cancelled`, or `any`.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 7: test it", table row `expect.error`
    > `limit_exceeded` (or, more exactly, `exhausted` when a budget ran out and `over_ceiling` when the app refused it before it ran)
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## test-matching-partial-objects-full-arrays
In test expectations an expected object needs only the keys listed, an expected array must match every item, and numbers may differ by `expect.tolerance` (relative, or absolute below 1; default 1e-6).
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 7: test it", paragraph after the table
    > An expected object needs only the keys you list; an array needs every item.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## test-grants-default-all-requested
A test case's `grants` default to everything the manifest asks for, as Install approves it, and `"grants": {}` makes a call that needs a command group or folder fail with `permission_denied`, which is how a refusal is tested.
- status: checked
- basis: The vendor's own tutorial, first-hand (case table and Permissions section). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 7: test it", table row `grants`
    > Default: everything the manifest asks for, as Install approves it.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Permissions", last paragraph
    > with `"grants": {}`, a call that needs a group or folder fails with `permission_denied`.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## test-the-folder-not-the-zip
`plugin test` given a `.zip` runs only the cases in the `tests/` folder inside that `.zip`, and a release `.zip` leaves `tests/` out, so tests are run on the package folder.
- status: checked
- basis: Two vendor documents at the same commit, first-hand, by the same maintainers: the reference states what a `.zip`'s cases are, the tutorial adds that its release `.zip` leaves them out and draws the advice. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 7: test it", last paragraph
    > the `.zip` from Step 8 leaves them out, so test the folder.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Checking and testing a plugin", second bullet
    > a `.zip`'s are the `tests/` folder it holds, so a `.zip` made without one has none.
- conditions: Docs and book at 7830a1cc (v0.66.0), captured 2026-12-17.

## plugin-test-out-dir-and-json
`plugin test --out DIR` keeps each case's resulting design and log for inspection, `--json` prints pass or fail per case as data, and the command exits with an error when a case fails.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 7: test it", last paragraph
    > `--out DIR` keeps each case's resulting design and log for a closer look
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## cli-commands-and-exec-to-explore
`solidcraft-cli commands` lists every SolidCraft command with its parameters, and `solidcraft-cli exec <id> '{...}'` tries one on an empty design, which is how a plugin author learns what `commands::run` will do.
- status: checked
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 4: write the component", paragraph after the code
    > `solidcraft-cli commands` lists every command with its parameters, and `solidcraft-cli exec <id> '{...}'` tries one on an empty design.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## exhausted-names-budget-keeps-nothing
A run that goes past its fuel, memory, host calls, stack or deadline stops with `exhausted`, whose message names the budget and its size, and nothing it did is kept.
- status: checked
- basis: The vendor's own tutorial, first-hand (Limits section and troubleshooting row). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Limits", paragraph after the table
    > ("it used all 100000 fuel it asks for and was stopped"), and nothing it did is kept.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## failure-shows-last-three-log-lines
When a plugin run fails, SolidCraft shows the last three lines the plugin logged, the first 200 characters of each, and a `trap` failure says where it happened and ends with those lines.
- status: checked
- basis: The vendor's own tutorial, first-hand, in the troubleshooting table and the panic section. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Show a panic's message"
    > When a run fails, SolidCraft shows the last three lines the plugin logged (the first 200 characters of each)
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "When something goes wrong", row `trap`
    > the message says where, and ends with the last lines the plugin logged
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## panic-hook-surfaces-panic-message
A Rust plugin's panic shows up only as a `trap` unless the plugin logs it, so the book's pattern is a panic hook (`std::panic::set_hook` calling `log::log(Level::Error, ...)`) installed first in the exported function, after which the failure ends with the panic's file, line and message.
- status: checked
- basis: The vendor's own tutorial, first-hand, with the hook's code. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Show a panic's message"
    > A panic stops the plugin before it can return an error, so the failure says only that it trapped.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), Rust, captured 2026-12-17. In an importer or exporter the hook goes first in the function SolidCraft calls.

## plugin-check-static
`solidcraft-cli plugin check <folder|plugin.zip>` (command `plugin.check`) validates a package without running it, through the installer's reader and limits, the manifest, permissions, limits and the component against its world and the app's WIT version, and reports each problem with its severity, field and fix.
- status: checked
- basis: Two vendor documents at the same commit, first-hand, written by the same maintainers (the reference and the tutorial), so one line of evidence stated twice; the tutorial adds that these are the checks made at install and run. Nothing run by us.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Checking and testing a plugin", first bullet
    > `plugin.check` (`solidcraft-cli plugin check <folder|plugin.zip>`) checks a package without running it, through the code Install and a call use: the installer's reader and limits, the manifest, the permissions (`net` is refused), the limits against the app's ceilings, and the component against its world
  - [[sources/solidcraft-plugins-md-7830a1cc]], same bullet
    > Each problem has a severity, the field, what is wrong and how to fix it.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 6: check it"
    > `plugin check` runs the checks SolidCraft runs when it installs and runs a plugin, without running the plugin
- conditions: Docs and book at 7830a1cc (v0.66.0), captured 2026-12-17. In a folder, `tests/` and hidden files are left out. Also reports invalid icons and schema conditions.

## plugin-test-cases
`solidcraft-cli plugin test <folder|plugin.zip>` installs the package into a scratch plugins folder and runs the JSON cases in its `tests/` folder through `plugin.run`, `file.import` and `file.export`, each case naming the entry, its parameters or file, the grants and what to expect.
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Checking and testing a plugin", second bullet
    > checks the package, installs it into a scratch plugins folder with the app's installer, and runs its test cases, `tests/*.json`, through `plugin.run`, `file.import` and `file.export` with the app's limits.
  - [[sources/solidcraft-plugins-md-7830a1cc]], same bullet
    > A case names the entry, its parameters or file, the grants (default: everything the manifest asks for, stored in the scratch folder's grant store as an install stores them, see [Headless use](#headless-use)), and what to expect: an error kind, values in the reply, values `inspect.measure` gives, files written.
- conditions: Docs at 7830a1cc (v0.66.0). The doc gives no case schema; it points to book/src/dev/plugins.md. Each case gets its own temporary settings folder.

## require-cases-in-ci
`plugin test` runs an entry with no case once with its defaults when it needs nothing else and otherwise reports it as skipped, and only with `--require-cases` does a skipped entry fail the run, which the docs recommend for CI.
- status: checked
- basis: Two vendor documents at the same commit, first-hand, by the same maintainers, so one line of evidence; the community template's README and CI comment say the same from the outside (one author, second-hand on the CLI), and its CI runs the flag. The book's panel example shows entries that refuse their defaults and so need their own cases. Nothing run by us.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Checking and testing a plugin", second bullet
    > An entry with no case runs once with its defaults when it needs nothing else, and is reported as skipped otherwise. It exits with an error when a case fails, and with `--require-cases` also when an entry is skipped, in a folder or a `.zip` alike: use it in CI so an untested entry fails the run.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 7: test it", paragraph after the table
    > An entry with no case runs once with its fields' defaults, if it needs nothing else, and is skipped otherwise.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], sections "Check every push and publish releases" and "A plugin with a panel", paragraph on Job List's tests
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Check and test"
    > `--require-cases` fails an entry that has neither, so a new entry
    > cannot go untested.
  - [[sources/alpdmr-plugin-template-8eda628]], .github/workflows/ci.yml, comment before step "Test"
    > An entry without a case runs with its defaults; one whose
    > # defaults are not enough fails the run.
- conditions: Docs and book at 7830a1cc (v0.66.0), captured 2026-12-17; template at 8eda628, solidcraft-cli 0.55.0 in CI. None of them says whether a default run that fails counts as a failure or a skip.

## last-failure-readable
After a plugin run fails or is stopped by the host, the plugin's panels show the reason in a banner, and on its next run the plugin can read it with the `plugin.last_failure` command (listed in `runtime.commands`, no command group needed).
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Docked panels", last paragraph
    > On its next run the plugin can read that failure itself: the command `plugin.last_failure` answers `{"failure": {"entry", "at_ms", "message"}}`, or `{"failure": null}` when there is none. List it in `runtime.commands`; it needs no command group.
- conditions: Docs at 7830a1cc (v0.66.0). One failure per plugin, in memory only, forgotten when the app closes.

## limit-error-kinds
A plugin stopped by its limits fails with a structured error: `over_ceiling` when its manifest asks for more than the host allows, `exhausted` when a run used up its fuel, memory, host calls, stack, time or the 256 MiB design size.
- status: checked
- basis: Vendor reference, first-hand; the "Errors" section.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Errors", paragraph after the table
    > The structured kinds are `unsupported` (`reason`), `over_ceiling` (`limit` is `fuel`, `memory_mib`, `host_calls` or `deadline_ms`, with `requested` and `allowed`) and `exhausted` (`limit` is `fuel`, `memory_mib`, `host_calls`, `stack_kib`, `deadline_ms` or `design_mib`, with `allowed`).
- conditions: Docs at 7830a1cc (v0.66.0). Fuel used and left go to the debug log; script and MCP responses flatten importer errors to text.

## missing-grant-is-error
A call that needs a grant the plugin lacks fails with an error naming the plugin, the grant and how to approve it, never with a prompt; over MCP it is also data in `structuredContent.plugin_error`.
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Plugins as tools for agents", "A missing grant is an error, never a prompt"
    > fails with an error that names the plugin, the grant and how to approve it
  - [[sources/solidcraft-plugins-md-7830a1cc]], same bullet
    > Over MCP the result also carries it as data, `structuredContent.plugin_error`: `{plugin, grant, approve}`, or `{plugin, entry, refused_import}` and `{plugin, entry, refused_command}` for a read entry.
- conditions: Docs at 7830a1cc (v0.66.0).

## usage-for-anytime-results
A command can call `control.usage()` (in `craft:plugin/control@0.2.0`) to read fuel, host calls and guest time used and allowed, and stop a search early with its best result; reading it consumes no host call, while `control.progress` does.
- status: checked
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Reading usage during a command"
    > A command guest can call `control.usage()` to stop a search before exhausting its budget and return its best result.
  - [[sources/solidcraft-plugins-md-7830a1cc]], same section
    > Reading usage does not consume a host call, like `control.cancelled()`. `progress` does consume a host call.
- conditions: Docs at 7830a1cc (v0.66.0). Bindings must be regenerated against the current WIT to call it.

## precompile-for-cli
Before repeated CLI or headless runs, `solidcraft-cli plugin precompile <plugin>` compiles an installed plugin with Cranelift into the per-user cache, since otherwise a first call in a fresh cache uses the quick baseline compiler and the optimised code arrives later.
- status: checked
- basis: Vendor reference, first-hand; two sections.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Precompile for repeated CLI imports"
    > Run `solidcraft-cli plugin precompile <plugin>` with an installed plugin's name or id before repeated CLI or headless calls.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Importers", "First file of a new plugin version"
    > When nothing is cached yet, the first call compiles the component with Wasmtime's quick baseline compiler (Winch)
- conditions: Docs at 7830a1cc (v0.66.0). The cache is in the per-user cache folder (`plugin-compile`) and is safe to delete; a changed plugin gets its own entry.

## inspect-before-run
Running a plugin is two steps: `plugin.inspect` returns the manifest and content hash without instantiating the component, and `plugin.run` takes that exact hash, an exported entry name and JSON parameters.
- status: checked
- basis: Two vendor documents at the same commit, first-hand, by the same maintainers: the runtime reference, and the plugin test guide, which describes an experimental branch test build. Not observed by us.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Boundary and lifecycle", steps 2 and 3
    > `plugin.inspect` reads bounded bytes through the caller's existing file scope and returns
    > the manifest and content approval hash. It neither instantiates the component nor invokes
    > a manifest function.
    > [...]
    > The user reviews the package and explicitly calls `plugin.run` with that exact hash, an
    > exported entry and JSON parameters.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Inspect and run another package", first paragraph
    > `plugin.inspect` reads its static manifest and component bytes without executing
    > plugin code. Review the package, its command grants and limits before passing its
    > returned `approval` hash to `plugin.run`.
- conditions: SolidCraft commit 7830a1cc (v0.66.0), CLI/MCP; docs captured 2026-12-17. The hash is returned as `approval`.

## inspect-reports-limit-fit
`plugin.inspect` reports whether a package's requested limits fit the current host ceilings (`within_host_limits`, with an optional `limits_error`), so an over-budget request shows before any run.
- status: checked
- basis: Two vendor documents at the same commit, first-hand, by the same maintainers: the runtime reference, and the plugin test guide, which describes an experimental branch test build. Not observed by us.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Approve the package's actual request"
    > Its reply
    > contains the exact requested manifest limits, current `host_limits`, `within_host_limits`, and
    > an optional `limits_error`.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Explicitly allow a larger plugin budget", desktop step 1
    > Inspect the package with `plugin.inspect` and read `manifest.runtime.limits`, `host_limits`,
    > `within_host_limits` and any `limits_error`. This step does not execute code.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); docs captured 2026-12-17.

## run-reply-reports-usage
A finished `plugin.run` reply carries a `usage` object beside `result` and `messages`, with fuel consumed, host calls, peak memory and guest running time, each next to its limit.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source, with an example reply.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Approve the package's actual request", paragraph on the reply
    > A finished `plugin.run` also reports them in its reply, beside `result` and `messages`:
    > `"usage": {"fuel_consumed": 42261, "fuel_limit": 10000000, "host_calls": 3, "host_calls_limit": 256,
    > "memory_peak_bytes": 1114112, "memory_limit_bytes": 67108864, "running_ms": 12, "deadline_ms": 5000}`.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. A guest can read remaining fuel during a run through `craft:host/limits` (capability `host@0.1`).

## cli-debug-shows-fuel
In the CLI, `--debug` prints the run's consumed fuel, remaining fuel and fuel limit on stderr, from the `craft_plugin_wasm` debug log target.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Approve the package's actual request", paragraph on the debug log
    > the runtime writes consumed fuel, remaining fuel and the
    > configured fuel limit to the `craft_plugin_wasm` debug log target.
    > [...]
    > In the CLI, pass `--debug` to see these counters on stderr.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. Written only after an entry returns valid JSON.

## cli-plugin-limits-file
A headless CLI or `mcp --headless` process takes raised host ceilings from a JSON file passed with `--plugin-limits` (keys `max_fuel`, `max_memory_mib`, `max_host_calls`, `max_deadline_ms`); `--connect` and non-headless `mcp` refuse the flag because the desktop owns those preferences, set in Preferences > Plugins.
- status: checked
- basis: Two vendor documents at the same commit, first-hand, by the same maintainers, each with example commands: the runtime reference, and the plugin test guide, which describes an experimental branch test build. Not observed by us.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Change the host ceilings without rebuilding"
    > solidcraft-cli --plugin-limits plugin-limits.json run inspect-plugin.json --results
    > solidcraft-cli --plugin-limits plugin-limits.json mcp --headless --allow-path /path/to/plugins
    > [...]
    > `--connect` and non-headless `mcp`
    > refuse this flag because the connected desktop owns its preferences.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Explicitly allow a larger plugin budget", CLI steps 1 to 3
    > {"max_fuel": 200000000000, "max_memory_mib": 512, "max_host_calls": 2000, "max_deadline_ms": 120000}
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], same section, CLI step 3
    > Headless MCP uses the same flag with `mcp --headless`. For a connected desktop, change the
    > desktop preferences instead; the CLI refuses to override a connected application's policy.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); docs captured 2026-12-17. File at most 16 KiB; unknown keys, zero, fractional and out-of-range values are refused; missing keys keep the defaults.

## over-ceiling-vs-exhausted
A budget failure comes in two kinds: `over_ceiling` (the manifest requests more than the host allows; it names the Preferences field and `--plugin-limits` key to raise) and `exhausted` (the run used up its own requested budget; the author must raise the manifest request and get fresh approval); neither retries or commits a partial result.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Approve the package's actual request", paragraph on host failures
    > A failure never retries the component, raises its limits or commits
    > a partial transaction.
    > An `over_ceiling` error names the requested limit and its host ceiling, with the Preferences
    > field and `--plugin-limits` key to raise. An `exhausted` error names the invocation budget:
    > the author must increase the manifest request, obtain fresh content approval, and have the user
    > raise its host ceiling when necessary.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## first-run-slower-compile
A component's first call is compiled with Wasmtime's baseline compiler Winch, and later calls use Cranelift code compiled in the background and cached between sessions, so the first run of a new build is not representative of later timing.
- status: checked
- basis: The vendor's runtime reference, first-hand on its own compile path; one source. The consequence for timing is our reading; the source states only the compile order and caching.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Approve the package's actual request", paragraph on compilation
    > A component is compiled in memory: first with Winch, Wasmtime's baseline compiler, which compiles
    > a large component in about a second; after that call, again with Cranelift on one background thread,
    > whose faster code replaces it for later calls.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Approve the package's actual request", paragraph on the compile cache
    > Compiled components are kept between sessions in Wasmtime's own compilation cache
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. Fuel and epoch interruption are the same under both compilers, so fuel figures do not depend on it.

## execution-native-only
Plugins execute only in a native SolidCraft build on x86-64 or AArch64 with the engine's `plugins` feature: other native architectures keep the plugin commands but report no execution host, the browser build publishes the command descriptions but refuses execution, and a build with the feature off keeps metadata, inspection and the mesh query.
- status: checked
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Platforms and validation"
    > Native execution on x86-64 or AArch64 requires the engine's `plugins` Cargo feature.
    > Other native architectures retain the commands but report that no execution host is available. The browser build publishes the
    > same command descriptions but refuses execution without a native host. Turning off this feature
    > keeps metadata, inspection and the general mesh query available while excluding Wasmtime.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## approval-hash-covers-exact-content
The approval hash identifies the exact package content, so any change to the manifest, even whitespace, needs a new `plugin.inspect` and the new hash before `plugin.run` accepts it.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Inspect and run another package", after the run command
    > Changing even whitespace in the manifest requires inspecting and reviewing it again.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Troubleshooting", "Approval mismatch"
    > restore the bundled files, or inspect and review modified
    > package contents before using their new hash.
- conditions: SolidCraft commit 7830a1cc (v0.66.0). For a development loop this means inspect, then run, after every rebuild.

## cli-script-runs-plugin
A plugin can be run headless by a CLI script, a JSON array of `{"command", "params"}` objects, where `plugin.run` takes the package `path`, the `approval` hash, the `entry` name and the entry's `params`, run with `solidcraft-cli run <script>` (`--results`, `--json-out`, `--save`).
- status: checked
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
- status: checked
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
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "GUI behavior and current boundaries", first paragraph
    > Listing or enabling a package
    > never executes it. The CLI/MCP and standalone desktop command are the execution
    > entry points; this version has no dedicated plugin action panel or installer.
- conditions: SolidCraft commit 7830a1cc (v0.66.0), test build, where the guide names the CLI/MCP and the standalone desktop command as the only execution entry points; other docs at that commit (plugin-panels.md, plugin-runtime.md) not yet added and may differ.

## cli-ignores-gui-plugin-settings
The standalone CLI does not inherit the desktop app's plugin settings; its ceilings come from `--plugin-limits <file>` or the original defaults.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "GUI behavior and current boundaries", first paragraph
    > The CLI is a separate process and does not inherit the GUI's plugin settings.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Explicitly allow a larger plugin budget", CLI step 2
    > Missing
    > settings keys use the original ceilings; omitting the flag uses all original ceilings.
- conditions: SolidCraft commit 7830a1cc (v0.66.0).

## newer-capability-error
A plugin built for a newer capability than the host has is refused with a message of the form "needs commands 0.2; update SolidCraft or the plugin".
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Troubleshooting"
    > **"needs commands 0.2; update SolidCraft or the plugin":** the plugin was built for a newer
    > capability than this build has.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); the example is for commands 0.2 on a build without it.

## vendor-acceptance-test-shape
The vendor's acceptance test for its example command plugin checks, in one CLI session, the resulting body and volume after the run, after one Undo (no bodies), after Redo, after saving and reopening (no plugin execution), and renders a snapshot.
- status: checked
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us. The script itself is not in the source; only its checks and its PASS line are.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Run the Windows test distribution", step 4 and the table of checks
    > They inspect the exact bundled
    > component, run it, check the volume, undo once, redo, save and reopen the design,
    > and render an image.
- conditions: SolidCraft commit 7830a1cc (v0.66.0), example-box on the Windows test distribution (expected 600 mm3). A pattern a plugin's own end-to-end test could follow.

## importer-self-check-evaluate
An importer can check its own result inside the app: `evaluate.stage` appends its design bytes (at most 1 MiB per call, 256 MiB in all), and `evaluate.run` opens them in a private session and runs one of the read-only commands the app allows, at 7830a1cc `document.inspect`, `inspect.measure`, `model.edges`, `model.faces` and `timeline.roll_to`.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `evaluate` (lines 165-180)
    > Appends at most 1 MiB to the staged design (256 MiB in all). [...]
    > The app names the [...]
    > commands it allows (SolidCraft: document.inspect, inspect.measure, model.edges, model.faces [...]
    > and timeline.roll_to).
- conditions: commit 7830a1cc; needs capability `evaluate@0.2` with `formats@0.2`, although the `importer-plugin` world imports `evaluate` unconditionally.

## evaluate-failure-is-json-not-error
A command that fails inside `evaluate.run` comes back as a successful result holding `{"error": "..."}`, while a staged design the app cannot open fails the call itself, so an importer's self-check must inspect the JSON, not only the result's error branch.
- status: checked
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc. The advice in the second half is our inference from the two failure paths.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `evaluate` (lines 175-176)
    > A command that fails returns {"error": "..."}; a design the app [...]
    > can't open fails the call.
- conditions: commit 7830a1cc.

## solidcraft-cli-ships-with-app
`solidcraft-cli`, the tool that checks and tests plugins, comes with SolidCraft.
- status: checked
- basis: The template author's README, second-hand on what the app ships.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "What you need"
    > SolidCraft 0.50.0 or later. It comes with `solidcraft-cli`, which checks and tests plugins.
- conditions: SolidCraft 0.50.0 or later, as the README states it at 8eda628.

## solidcraft-cli-linux-release-tarball
For headless use, the template's CI downloads `solidcraft-cli` from the `tangency-labs/solidcraft` GitHub release `v<version>` as `solidcraft-cli-<version>-linux-x86_64.tar.gz` and extracts the `solidcraft-cli` binary from it.
- status: checked
- basis: The template's own workflow, first-hand for what it is set up to do; we have not seen it run, so the asset name is not confirmed to exist.
  - [[sources/alpdmr-plugin-template-8eda628]], .github/workflows/ci.yml, step "Get solidcraft-cli"
    > name="solidcraft-cli-$SOLIDCRAFT_VERSION-linux-x86_64"
    > gh release download "v$SOLIDCRAFT_VERSION" --repo tangency-labs/solidcraft --pattern "$name.tar.gz"
    > tar -xzf "$name.tar.gz" --strip-components=1 "$name/solidcraft-cli"
- conditions: SolidCraft 0.55.0, linux x86_64, GitHub Actions; template at 8eda628.

## plugin-test-runs-cases-on-real-design
`solidcraft-cli plugin test <package folder>` runs every case in the package's `tests/` against a real SolidCraft design, and an entry with no case runs once with its form's defaults when they are enough.
- status: checked
- basis: The template author's README, second-hand on the CLI's behaviour; not observed.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Check and test"
    > `plugin test` runs every
    > case in `tests/` against a real SolidCraft design. An entry with no case runs once with its form's
    > defaults, when they are enough
- conditions: As the README states it at 8eda628 (SolidCraft 0.50.0-0.55.0).

## test-case-file-format
Community plugins' `plugin test` cases are JSON files in the package's `tests/` folder, each naming an `entry` and its `params` (the template adds a `description`; Teardrop adds a `design` file from the same folder), with an `expect` that holds either a `reply` and a `model` (`body_count`, `total.volume_mm3`, and in Teardrop `bodies[].center_of_mass`) or an `error` kind and a `message`.
- status: checked
- basis: The test files of two community plugins by different authors, first-hand as files: the template's two cases and Teardrop's. Neither was run by us, so which keys the runner requires is not shown; that the CLI accepts these keys rests on each project's own CI or routine.
  - [[sources/alpdmr-plugin-template-8eda628]], tests/default-block.json
    > "reply": {"result": {"block": [40, 20, 10]}},
    > "model": {"body_count": 1, "total": {"volume_mm3": 8000}}
  - [[sources/alpdmr-plugin-template-8eda628]], tests/negative-length.json
    > "error": "invalid_input",
    > "message": "must be a number above 0"
  - [[sources/teardrop-holes-314b7d0]], `tests/teardrop-through.json`, `tests/diameter-from-picked-hole.json`
    > "design": "block.json", [...] "volume_mm3": 15160.951377451915
- conditions: Template at 8eda628 (solidcraft-cli 0.55.0); Teardrop at 314b7d0 (SolidCraft 0.53.0); captured 2026-12-17. In Teardrop, picks in `params` are given as `{"type": "face", "body", "point"}`, with or without `index`.

## test-reply-wraps-result
In a test case, the expected `reply` puts the JSON that `execute` returns under a `result` key: the template's entry returns `{"block": [...]}` and its case expects `{"result": {"block": [...]}}`.
- status: checked
- basis: Read from the template's code and its test case together; an inference about the CLI's reply shape, not observed in a run.
  - [[sources/alpdmr-plugin-template-8eda628]], src/lib.rs, `block` arm
    > Ok(json!({"block": [length, width, height]}).to_string())
  - [[sources/alpdmr-plugin-template-8eda628]], tests/default-block.json
    > "reply": {"result": {"block": [40, 20, 10]}},
- conditions: Template at 8eda628, solidcraft-cli 0.55.0.

## invalid-input-error-code
A plugin's `PluginError::InvalidInput(FieldFailure { field, reason })` is matched in a test case as `"error": "invalid_input"` with the `reason` as `"message"`.
- status: checked
- basis: Read from the template's code and its test case together; an inference about how the CLI names the error, not observed in a run.
  - [[sources/alpdmr-plugin-template-8eda628]], src/lib.rs, `number` and `invalid`
    > _ => Err(invalid(field, "must be a number above 0")),
    > [...] PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() })
  - [[sources/alpdmr-plugin-template-8eda628]], tests/negative-length.json
    > "error": "invalid_input",
- conditions: Template at 8eda628, WIT `craft:plugin@0.2.0`, solidcraft-cli 0.55.0.

## schema-minimum-not-enforced-before-execute
The template's negative-length case expects a length of -5, below the `input_schema`'s `minimum` of 0.1, to reach the plugin's code and be refused with the plugin's own message, so its author expects `plugin test` not to enforce the schema's `minimum` before calling `execute`; the plugin validates its inputs itself.
- status: checked
- basis: Read from three of the template's files together; an inference from what the test expects, not observed, and the host app may behave differently from the CLI.
  - [[sources/alpdmr-plugin-template-8eda628]], plugin.json, entry `block`
    > "length": {"type": "number", "title": "Length", "default": 40, "minimum": 0.1, "unit": "mm"},
  - [[sources/alpdmr-plugin-template-8eda628]], tests/negative-length.json
    > "params": {"length": -5, "width": 20, "height": 10},
    > [...] "message": "must be a number above 0"
  - [[sources/alpdmr-plugin-template-8eda628]], src/lib.rs, `number`
    > _ => Err(invalid(field, "must be a number above 0")),
- conditions: Template at 8eda628, solidcraft-cli 0.55.0; the interactive form in the app was not considered.

## check-then-test-require-cases
Teardrop's README checks the built plugin folder with `solidcraft-cli plugin check teardrop-holes` and then runs `solidcraft-cli plugin test teardrop-holes --require-cases`.
- status: checked
- basis: The plugin author's instructions, first-hand for this author's routine; we have not run them.
  - [[sources/teardrop-holes-314b7d0]], `README.md`, section "Build and test"
    > solidcraft-cli plugin check teardrop-holes solidcraft-cli plugin test teardrop-holes --require-cases
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## test-design-file-format
The designs Teardrop's tests run on are small saved design files in `tests/` (format `"solidcraft/76"`) built from features such as `box`, `shell`, `hole` and `cylinder`.
- status: checked
- basis: One community plugin's test designs, first-hand (one stored, three seen in the snapshot).
  - [[sources/teardrop-holes-314b7d0]], `tests/block.json`
    > "format": "solidcraft/76",
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## refusal-test-cases
A Teardrop test case can expect a refusal: `"expect": {"error": "invalid_input", "message": "<words>"}`, where the words are part of the plugin's message (e.g. "boss", "straight up or down").
- status: checked
- basis: One community plugin's test files compared by us with its code's messages, first-hand; that `message` matches a part of the text was our reading of the cases, since the code's messages are longer than the expected words, and the vendor's tutorial states it as the field's meaning at a later version. Not run by us.
  - [[sources/teardrop-holes-314b7d0]], `tests/vertical-refused.json`, `tests/convert-boss-refused.json`; `lib.rs`, `sketch_axes`, `convert`
    > "error": "invalid_input", "message": "straight up or down"
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 7: test it", case field table, row `expect.message`
    > Text the error contains.
- conditions: Teardrop on SolidCraft 0.53.0; book at 7830a1cc (v0.66.0). Captured 2026-12-17.

## partial-reply-expectations
Teardrop's test cases list only some of the reply's keys under `expect.reply.result`: in `convert-all-both-walls-picked.json` the result leaves out `diameter`, the first `features` item lists only `kind` and `diameter` (the code also returns `sketch`, `feature`, `dof` and `length`), and the second only `kind` (the code also returns `note`).
- status: checked
- basis: One community plugin's test files compared by us with what its code returns; first-hand. That the runner matches subsets follows only if these cases pass, which we have not run.
  - [[sources/teardrop-holes-314b7d0]], `tests/convert-all-both-walls-picked.json`; `lib.rs`, `cut` and `convert`
    > "kind": "converted", "diameter": 6 [...] "kind": "covered"
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## expectations-from-geometry
Teardrop's README says the expected volumes (and some centres of mass) of all its cases are worked out from the profile's geometry in `src/expected.py`, not taken from a run; the script itself computes them only for the 40 x 20 x 20 mm block design (three cases and their centres of mass), so only for those cases is it shown that a test cannot pass by recording whatever the plugin did.
- status: checked
- basis: The author's README for all cases (the author's account); the script, first-hand, for the block cases only, and `teardrop-through.json` matches it; the hollow, holed and boss cases rest on the README alone. The last part of the sentence is our inference from the script.
  - [[sources/teardrop-holes-314b7d0]], `README.md`, "Build and test"; `source/src/expected.py`
    > Each case checks the resulting volume, and some the centre of mass, against values worked out from the profile's geometry in `src/expected.py`, not taken from a run.
- conditions: 25 cases on four test designs, Teardrop 1.1.0. Captured 2026-12-17.

## host-tests-as-json-cases-in-package
Gridfinity keeps host tests as JSON files in `package/<id>/tests/`, each naming an `entry`, its `params`, optionally a `design` file to start from, and an `expect` of either the model (body count and/or total volume, with a `tolerance` in some cases) and optionally a `reply`, or an error (kind and message), and runs them with `solidcraft-cli plugin test package/<id>`.
- status: draft
- basis: One community plugin's README and its test files, first-hand for its own use; we did not run them.
  - [[sources/gridfinity-658edf9]], README.md, "Build", last paragraph
    > `solidcraft-cli plugin test package/gridfinity` runs each one on the real host and checks the body count and volume.
  - [[sources/gridfinity-658edf9]], `package/gridfinity/tests/bin-3x2x6.json`, `edit-height.json` (with `"design": "one-bin.sc"`), `edit-unknown-body.json` (expects `"error": "invalid_input"`)
- conditions: Test cases for SolidCraft 0.46.2 and later, per the README; 36 JSON cases in the snapshot's `package/gridfinity/tests` at Gridfinity 1.7.6 (5 stored in the extract), 2026-12-17.

## panel-events-tested-as-entries
A panel event is tested on the host like any entry: Gridfinity's test for its Settings form calls the `settings-change` entry with the event as `params` (`panel`, `event`, `path`, `row`, `value`).
- status: checked
- basis: One community plugin's test file, first-hand; not run by us.
  - [[sources/gridfinity-658edf9]], `package/gridfinity/tests/settings-change.json`
    > "params": {"panel": "parts", "event": "change", "path": "/settings/magnets", "row": null, "value": {"flag": true}},
- conditions: Gridfinity 1.7.6 on SolidCraft 0.53.0, 2026-12-17.

## manifest-ui-generated-and-checked-by-test
Gridfinity generates its panel and workspace declarations in Rust, prints them with `cargo run --example panel_ui` for `plugin.json`'s `runtime.ui`, and a unit test fails when the manifest's `runtime.ui` differs from the code or one of the panel's entries is missing from the manifest or has another effect; other entries, and form entries' schemas, are not checked.
- status: checked
- basis: One community plugin's example and test, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/examples/panel_ui.rs`; `plugin/src/panel.rs` lines 287-296 (`manifest_has_the_panel`)
    > assert_eq!(m["runtime"]["ui"], declarations());
    > [...] for (entry, effect) in super::entries() {
    >     assert!(entries.iter().any(|e| e["name"] == entry && e["effect"] == effect), "{entry}");
- conditions: Gridfinity 1.7.6, 2026-12-17. The same declarations are returned by the `describe` export (lib.rs `impl UiGuest`), so manifest and component agree by construction.

## plan-printed-as-script-for-debugging
Gridfinity can print the host commands an entry would run, as a SolidCraft command script, with `cargo run --example plan -- <entry> '<params json>'`, for timing and debugging outside the plugin.
- status: checked
- basis: One community plugin's example file and README, first-hand.
  - [[sources/gridfinity-658edf9]], `plugin/examples/plan.rs` lines 1-2
    > //! Print the commands an entry would run, as a SolidCraft script (for timing and debugging):
- conditions: Gridfinity 1.7.6, 2026-12-17. Symbolic steps (`@pattern`, `@created`) stay unresolved in the printed script.

## volumes-checked-against-reference-generator
Gridfinity's author reports that the volumes SolidCraft 0.41.0 gave for plugin runs match those of a separate reference generator (`gen/gridfinity.py`, which writes SolidCraft command scripts), that two shapes were compared from their STL exports instead, and that every shape was checked by measuring cross-sections of its STL export.
- status: checked
- basis: The author's README and their recorded volumes file; first-hand by the author, not repeated by us.
  - [[sources/gridfinity-658edf9]], README.md, "Layout"
    > `gen/gridfinity.py` the reference generator (writes SolidCraft command scripts; `gen/reference/`
    > holds its output); `gen/volumes.json` the volumes SolidCraft measured for the plugin's shapes,
    > which match the generator's
  - [[sources/gridfinity-658edf9]], `gen/volumes.json`, `note`
    > every shape here measured the same as 0.4.0 / gen/gridfinity.py to within 1e-6 mm3. half-4x4 and half-open-4x2 were compared from their STL exports instead.
  - [[sources/gridfinity-658edf9]], README.md, paragraph after the half-cells picture
    > Every shape was checked by exporting STL from SolidCraft and
    > measuring its cross-sections.
- conditions: Volumes recorded on SolidCraft 0.41.0, per the note; Gridfinity 1.7.6, 2026-12-17. Nothing says the generator writes the same command scripts as the plugin.

## command-entry-label-refused
`plugin check` refuses a command entry that has a `label` key, with an error that names the `extensions` field: "only an import or export slot claims file extensions and has a label"; only importer and exporter entries take `label` and `extensions`.
- status: checked
- basis: Our own experiment, first-hand, plus the host source it points to.
  - [[sources/exp-obtain-cli-and-app-2026-12-17]], section "Voronoi Cutouts"
    > error   runtime.entries.panel.extensions: only an import or export slot claims file extensions and has a label
  - [[sources/experiment-voronoi-cutouts-2026-12-17]], Text item 10 (the fix: the label moved to the ribbon slot's `label`, after which `plugin check` passed)
- conditions: solidcraft-cli 0.67.0 built from 641e72b7; the same check is at v0.66.0. 2026-12-17.

## cli-builds-from-source
`solidcraft-cli` can be built from the public upstream source with `cargo build -p solidcraft-cli`; the tree is all Rust, the pinned toolchain installs itself, and the plate-maker example then passes `plugin check` and `plugin test --require-cases`.
- status: draft
- basis: Our own experiment, first-hand.
  - [[sources/exp-obtain-cli-and-app-2026-12-17]], section "Routes to a CLI in the sandbox" and "Building and testing the official plate-maker example"
- conditions: upstream 641e72b7 (0.67.0), Rust 1.99.1, Linux x86_64, 4 cores and 15 GB RAM: about 35 minutes (34m59s) with `-j3`; a build at default parallelism, run beside `cargo install wasm-tools`, was killed (SIGKILL). 2026-12-17.

## pypi-wheel-downloads-cli-from-github
The `solidcraft` package on PyPI is pure Python and downloads `solidcraft-cli` from GitHub releases on first use, so it does not help where GitHub release downloads are blocked.
- status: checked
- basis: Our own experiment, first-hand: the wheel's file list and `solidcraft/_download.py`.
  - [[sources/exp-obtain-cli-and-app-2026-12-17]], section "Routes to a CLI in the sandbox"
- conditions: solidcraft 0.66.0 on PyPI, 2026-12-17.

## mcp-server-file-scope
The SolidCraft MCP server reads plugin packages only inside its allowed folders (the open design's folder, folders it opened or saved designs in, its recovery and scratch folders, and each `--allow-path DIR`), so `plugin.check` on another folder was refused, with the allowed folders listed and `--allow-path DIR` named as the way to add one.
- status: draft
- basis: Our own experiment, first-hand for `plugin.check`; the folder list and that `plugin.install` is scoped the same way come from the vendor's MCP doc as summarised in the record, not from a run.
  - [[sources/exp-obtain-cli-and-app-2026-12-17]], section "The SolidCraft app on the owner's Windows PC"
    > allow another folder with `--allow-path DIR`
- conditions: SolidCraft v0.66.0 on Windows, MCP server as configured in the Claude desktop app, 2026-12-17.

## mock-host-runs-plugins-without-solidcraft
A small wasmtime 48 host (`tools/mock-host`) can run a command plugin's component outside SolidCraft: it answers `commands::run` with mock replies (canned ones from a `--replies` file), counts the commands run, the host calls and the fuel used, and runs the `tests/*.json` cases as pass/fail without checking `expect.model`.
- status: checked
- basis: Our own experiment, first-hand: built and used on Voronoi Cutouts. Not compared against SolidCraft's own answers yet.
  - [[sources/experiment-voronoi-cutouts-2026-12-17]], Text items 4, 5 and 8
- conditions: wasmtime 48.0.11 (SolidCraft's `craft-plugin-wasm` pins wasmtime 48), 2026-12-17.

## wasmtime-48-error-not-anyhow
In wasmtime 48 the API returns `wasmtime::Error`, which does not implement `std::error::Error`, so a host using `anyhow::Result` with `?` fails to compile (E0277); use `wasmtime::{Result, bail, format_err}` and `wasmtime::error::Context`.
- status: checked
- basis: Our own compile error and fix, first-hand.
  - [[sources/experiment-voronoi-cutouts-2026-12-17]], Text item 4
- conditions: wasmtime 48.0.11, 2026-12-17.

## visual-preview-catches-geometry-bugs
Drawing what a geometry plugin sketched (the mock host's SVG) caught a bug unit tests passed over: holes silently dropped by a corner-rounding heuristic. A picture of the output is worth checking before any run in the app.
- status: checked
- basis: One experiment of ours, first-hand.
  - [[sources/experiment-voronoi-cutouts-2026-12-17]], Text item 7
- conditions: 2026-12-17.

## fillet-batch-and-exact-volumes-confirmed
In a real `plugin test` run, one `sketch.fillet` call rounded the 240 corners of a 40-hole panel, and the volumes the plugin computed by its own arithmetic for exact fillets matched SolidCraft's measured volumes within 1e-4.
- status: draft
- basis: Our own experiment, first-hand.
  - [[sources/experiment-voronoi-cutouts-2026-12-17]], Text item 10
- conditions: solidcraft-cli 0.67.0 (upstream 641e72b7), Linux x86_64, 2026-12-17.

## mcp-error-carries-last-log-lines
Over MCP, the error text of at least one failed plugin run carried the last lines the plugin logged, so the agent got the plugin's own log without asking for it: FDM Threads' `diagnostics` refusal went on with "The last lines the plugin logged before it stopped:" and a `warn:` line.
- status: draft
- basis: Our own experiment, first-hand, one plugin; the vendor's book describes the same for the app ([[claims/check-test-debug#failure-shows-last-three-log-lines]]).
  - [[sources/exp-plugin-ui-agent-survey-2026-12-17]], Text item 7, sweep
    > fdm90-threads.diagnostics | "FDM Threads: select the inside of a hole (or the outside of a shaft) first\nThe last lines the plugin logged before it stopped:\nwarn: selection:
- conditions: solidcraft-cli 0.67.0 over headless MCP, FDM Threads 2.9.3, 2026-12-17. One plugin seen; the full text in the raw sweep log (sources/raw/exp-plugin-ui-agent-survey-2026-12-17/runs/09-sweep.jsonl) ends with one `warn:` line.

## computer-use-clicks-ignored-by-app
In one session driving the desktop app through computer use, keyboard input reached SolidCraft 0.66.0 (Ctrl+, opened Preferences, S opened command search) but no injected mouse click had any effect, in Preferences or the main window, slow move, press and release included.
- status: checked
- basis: Our own experiment, first-hand, one session on one machine; the cause was not found. An earlier session on the same app did click ribbon buttons ([[claims/community-patterns#ribbon-group-button-opened-nothing]]), so this is not shown to hold always.
  - [[sources/exp-plugin-ui-agent-survey-2026-12-17]], Text item 9
    > but no injected mouse click had any effect, in Preferences or the main window, including slow move/press/release sequences.
- conditions: SolidCraft 0.66.0 on the owner's Windows PC, computer use, 2026-12-17 about 09:20-09:35 UTC; the session ended when the PC locked.
