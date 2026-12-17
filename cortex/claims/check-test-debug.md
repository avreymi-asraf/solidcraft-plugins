---
type: claims
---
# Check, test and debug

How a plugin is checked before install, tested, and diagnosed when it fails: `plugin check`, `plugin test`, error kinds, failure reports, budgets.

## plugin-check-static
`solidcraft-cli plugin check <folder|plugin.zip>` (command `plugin.check`) validates a package without running it, through the installer's reader and limits, the manifest, permissions, limits and the component against its world and the app's WIT version, and reports each problem with its severity, field and fix.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Checking and testing a plugin", first bullet
    > `plugin.check` (`solidcraft-cli plugin check <folder|plugin.zip>`) checks a package without running it, through the code Install and a call use: the installer's reader and limits, the manifest, the permissions (`net` is refused), the limits against the app's ceilings, and the component against its world
  - [[sources/solidcraft-plugins-md-7830a1cc]], same bullet
    > Each problem has a severity, the field, what is wrong and how to fix it.
- conditions: Docs at 7830a1cc (v0.66.0). In a folder, `tests/` and hidden files are left out. Also reports invalid icons and schema conditions.

## plugin-test-cases
`solidcraft-cli plugin test <folder|plugin.zip>` installs the package into a scratch plugins folder and runs the JSON cases in its `tests/` folder through `plugin.run`, `file.import` and `file.export`, each case naming the entry, its parameters or file, the grants and what to expect.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Checking and testing a plugin", second bullet
    > checks the package, installs it into a scratch plugins folder with the app's installer, and runs its test cases, `tests/*.json`, through `plugin.run`, `file.import` and `file.export` with the app's limits.
  - [[sources/solidcraft-plugins-md-7830a1cc]], same bullet
    > A case names the entry, its parameters or file, the grants (default: everything the manifest asks for, stored in the scratch folder's grant store as an install stores them, see [Headless use](#headless-use)), and what to expect: an error kind, values in the reply, values `inspect.measure` gives, files written.
- conditions: Docs at 7830a1cc (v0.66.0). The doc gives no case schema; it points to book/src/dev/plugins.md. Each case gets its own temporary settings folder.

## require-cases-in-ci
`plugin test` runs an entry with no case once with its defaults when it needs nothing else and otherwise reports it as skipped, and only with `--require-cases` does a skipped entry fail the run, which the doc recommends for CI.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Checking and testing a plugin", second bullet
    > An entry with no case runs once with its defaults when it needs nothing else, and is reported as skipped otherwise. It exits with an error when a case fails, and with `--require-cases` also when an entry is skipped, in a folder or a `.zip` alike: use it in CI so an untested entry fails the run.
- conditions: Docs at 7830a1cc (v0.66.0).

## zip-tests-folder
When `plugin test` is given a `.zip`, its cases are the `tests/` folder inside the zip, so a zip built without `tests/` has no cases.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Checking and testing a plugin", second bullet
    > a `.zip`'s are the `tests/` folder it holds, so a `.zip` made without one has none.
- conditions: Docs at 7830a1cc (v0.66.0).

## last-failure-readable
After a plugin run fails or is stopped by the host, the plugin's panels show the reason in a banner, and on its next run the plugin can read it with the `plugin.last_failure` command (listed in `runtime.commands`, no command group needed).
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Docked panels", last paragraph
    > On its next run the plugin can read that failure itself: the command `plugin.last_failure` answers `{"failure": {"entry", "at_ms", "message"}}`, or `{"failure": null}` when there is none. List it in `runtime.commands`; it needs no command group.
- conditions: Docs at 7830a1cc (v0.66.0). One failure per plugin, in memory only, forgotten when the app closes.

## limit-error-kinds
A plugin stopped by its limits fails with a structured error: `over_ceiling` when its manifest asks for more than the host allows, `exhausted` when a run used up its fuel, memory, host calls, stack, time or the 256 MiB design size.
- status: draft
- basis: Vendor reference, first-hand; the "Errors" section.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Errors", paragraph after the table
    > The structured kinds are `unsupported` (`reason`), `over_ceiling` (`limit` is `fuel`, `memory_mib`, `host_calls` or `deadline_ms`, with `requested` and `allowed`) and `exhausted` (`limit` is `fuel`, `memory_mib`, `host_calls`, `stack_kib`, `deadline_ms` or `design_mib`, with `allowed`).
- conditions: Docs at 7830a1cc (v0.66.0). Fuel used and left go to the debug log; script and MCP responses flatten importer errors to text.

## missing-grant-is-error
A call that needs a grant the plugin lacks fails with an error naming the plugin, the grant and how to approve it, never with a prompt; over MCP it is also data in `structuredContent.plugin_error`.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Plugins as tools for agents", "A missing grant is an error, never a prompt"
    > fails with an error that names the plugin, the grant and how to approve it
  - [[sources/solidcraft-plugins-md-7830a1cc]], same bullet
    > Over MCP the result also carries it as data, `structuredContent.plugin_error`: `{plugin, grant, approve}`, or `{plugin, entry, refused_import}` and `{plugin, entry, refused_command}` for a read entry.
- conditions: Docs at 7830a1cc (v0.66.0).

## usage-for-anytime-results
A command can call `control.usage()` (in `craft:plugin/control@0.2.0`) to read fuel, host calls and guest time used and allowed, and stop a search early with its best result; reading it consumes no host call, while `control.progress` does.
- status: draft
- basis: Vendor reference, first-hand.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Reading usage during a command"
    > A command guest can call `control.usage()` to stop a search before exhausting its budget and return its best result.
  - [[sources/solidcraft-plugins-md-7830a1cc]], same section
    > Reading usage does not consume a host call, like `control.cancelled()`. `progress` does consume a host call.
- conditions: Docs at 7830a1cc (v0.66.0). Bindings must be regenerated against the current WIT to call it.

## precompile-for-cli
Before repeated CLI or headless runs, `solidcraft-cli plugin precompile <plugin>` compiles an installed plugin with Cranelift into the per-user cache, since otherwise a first call in a fresh cache uses the quick baseline compiler and the optimised code arrives later.
- status: draft
- basis: Vendor reference, first-hand; two sections.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Precompile for repeated CLI imports"
    > Run `solidcraft-cli plugin precompile <plugin>` with an installed plugin's name or id before repeated CLI or headless calls.
  - [[sources/solidcraft-plugins-md-7830a1cc]], "Importers", "First file of a new plugin version"
    > When nothing is cached yet, the first call compiles the component with Wasmtime's quick baseline compiler (Winch)
- conditions: Docs at 7830a1cc (v0.66.0). The cache is in the per-user cache folder (`plugin-compile`) and is safe to delete; a changed plugin gets its own entry.
