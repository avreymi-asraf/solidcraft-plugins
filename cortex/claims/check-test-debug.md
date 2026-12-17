---
type: claims
---
# Check, test and debug

How a plugin is checked and run during development, what the host reports, and how failures show.

## inspect-before-run
Running a plugin is two steps: `plugin.inspect` returns the manifest and content hash without instantiating the component, and `plugin.run` takes that exact hash, an exported entry name and JSON parameters.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Boundary and lifecycle", steps 2 and 3
    > `plugin.inspect` reads bounded bytes through the caller's existing file scope and returns
    > the manifest and content approval hash. It neither instantiates the component nor invokes
    > a manifest function.
    > [...]
    > The user reviews the package and explicitly calls `plugin.run` with that exact hash, an
    > exported entry and JSON parameters.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## inspect-reports-limit-fit
`plugin.inspect` reports whether a package's requested limits fit the current host ceilings (`within_host_limits`, with an optional `limits_error`), so an over-budget request shows before any run.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Approve the package's actual request"
    > Its reply
    > contains the exact requested manifest limits, current `host_limits`, `within_host_limits`, and
    > an optional `limits_error`.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.

## run-reply-reports-usage
A finished `plugin.run` reply carries a `usage` object beside `result` and `messages`, with fuel consumed, host calls, peak memory and guest running time, each next to its limit.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source, with an example reply.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Approve the package's actual request", paragraph on the reply
    > A finished `plugin.run` also reports them in its reply, beside `result` and `messages`:
    > `"usage": {"fuel_consumed": 42261, "fuel_limit": 10000000, "host_calls": 3, "host_calls_limit": 256,
    > "memory_peak_bytes": 1114112, "memory_limit_bytes": 67108864, "running_ms": 12, "deadline_ms": 5000}`.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. A guest can read remaining fuel during a run through `craft:host/limits` (capability `host@0.1`).

## cli-debug-shows-fuel
In the CLI, `--debug` prints the run's consumed fuel, remaining fuel and fuel limit on stderr, from the `craft_plugin_wasm` debug log target.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Approve the package's actual request", paragraph on the debug log
    > the runtime writes consumed fuel, remaining fuel and the
    > configured fuel limit to the `craft_plugin_wasm` debug log target.
    > [...]
    > In the CLI, pass `--debug` to see these counters on stderr.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. Written only after an entry returns valid JSON.

## cli-plugin-limits-file
A headless CLI or `mcp --headless` process takes raised host ceilings from a JSON file passed with `--plugin-limits` (keys `max_fuel`, `max_memory_mib`, `max_host_calls`, `max_deadline_ms`); `--connect` and non-headless `mcp` refuse the flag because the desktop owns those preferences.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source, with example commands.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Change the host ceilings without rebuilding"
    > solidcraft-cli --plugin-limits plugin-limits.json run inspect-plugin.json --results
    > solidcraft-cli --plugin-limits plugin-limits.json mcp --headless --allow-path /path/to/plugins
    > [...]
    > `--connect` and non-headless `mcp`
    > refuse this flag because the connected desktop owns its preferences.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. File at most 16 KiB; unknown keys, zero, fractional and out-of-range values are refused; missing keys keep the defaults.

## over-ceiling-vs-exhausted
A budget failure comes in two kinds: `over_ceiling` (the manifest requests more than the host allows; it names the Preferences field and `--plugin-limits` key to raise) and `exhausted` (the run used up its own requested budget; the author must raise the manifest request and get fresh approval); neither retries or commits a partial result.
- status: draft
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
- status: draft
- basis: The vendor's runtime reference, first-hand on its own compile path; one source. The consequence for timing is our reading; the source states only the compile order and caching.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Approve the package's actual request", paragraph on compilation
    > A component is compiled in memory: first with Winch, Wasmtime's baseline compiler, which compiles
    > a large component in about a second; after that call, again with Cranelift on one background thread,
    > whose faster code replaces it for later calls.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Approve the package's actual request", paragraph on the compile cache
    > Compiled components are kept between sessions in Wasmtime's own compilation cache
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17. Fuel and epoch interruption are the same under both compilers, so fuel figures do not depend on it.

## execution-native-only
Plugins execute only in a native SolidCraft build on x86-64 or AArch64 with the engine's `plugins` feature; other architectures and the browser build keep inspection and metadata but refuse execution.
- status: draft
- basis: The vendor's runtime reference, first-hand; one source.
  - [[sources/solidcraft-plugin-runtime-7830a1cc]], "Platforms and validation"
    > Native execution on x86-64 or AArch64 requires the engine's `plugins` Cargo feature.
    > Other native architectures retain the commands but report that no execution host is available. The browser build publishes the
    > same command descriptions but refuses execution without a native host.
- conditions: SolidCraft commit 7830a1cc (v0.66.0); doc captured 2026-12-17.
