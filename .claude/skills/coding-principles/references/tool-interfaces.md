# Tool Interfaces (CLI, REST, MCP)

Principles for designing standalone operational tools and services used by humans, systems, and AI agents.
For exploratory or notebook research code, use `code-as-tools` instead.

## The Three Modes

A tool can live on a spectrum between an ephemeral command and an always-on server:

- **CLI — tool mode:** runs on demand and exits. Best for local workflows, scripts, and shell-capable agents (zero daemon overhead, zero upfront context-window cost).
- **REST — server mode:** always-on HTTP service receiving requests from other apps, webhooks, or remote callers.
- **MCP — agent bridge (in between):** built specifically for AI agents. Runs either locally like a tool (over `stdio`) or remotely on the server (over HTTP).

Follow [ponytail.md](ponytail.md): **only build the interfaces you actually need today.** Do not force all three onto every project — instead, structure the core so adding another interface later is a thin adapter, never a rewrite.

## One Core, Thin Adapters

Keep tool logic, typed input/output schemas, validation, and error handling in one core layer independent of any transport.

- CLI, REST, and MCP are thin adapters over the same core functions and schemas.
- Never duplicate business logic, validation rules, or error explanations per interface.
- A caller moving between CLI, REST, and MCP should hit the exact same behavior.

## One Language Across All Three

Extend **"One concept, one name"** to every external interface:

- **Exact same tool names and exact same parameter names** across CLI, MCP, and REST.
- Keep tool parameters flat and explicit so one typed input model maps cleanly to all three surfaces.
- For REST, prefer RPC-style action endpoints (e.g. `POST /tools/<tool_name>` with a JSON body matching the tool's input schema) over nested resource URLs that split parameters across path, query, and body. Keep operational concerns (auth tokens, request IDs) in headers on the server and env vars on the CLI.
- For CLI, accept the canonical `snake_case` command and parameter names directly (optionally aliasing `kebab-case`) so an agent switching between MCP and CLI never has to translate names.

## Fewer, Stronger Tools

In general, build **fewer tools**:

- Prefer coarser, intent-based tools with clear parameters over narrow 1:1 wrappers around every underlying API endpoint.
- Eliminate unnecessary discovery tools when errors can surface valid options directly (e.g. an invalid voice/option error lists the valid choices inline).
- **MCP is only for dedicated tools:** expose only the small, high-signal subset an agent genuinely needs loaded in its context window. CLI and REST can carry the full surface (discovery, admin, bulk operations) without bloating agent context.
- Because all interfaces read from the same core, moving a tool into or out of MCP should be a single flag or config change.

## Agent-Native Ergonomics

Put agent-friendly behavior in the core so every interface benefits, especially the CLI:

- **Explain errors clearly:** state what failed, why, and how to fix it (valid values, expected format, missing config). Never dump raw tracebacks or cryptic status codes as the primary error.
- **`next_step` only when it contributes:** omit it by default. Include `next_step` only on real state transitions — a pagination cursor, an async follow-up command, an unmet prerequisite/auth fix, or a concrete recovery call. Never emit filler.
- **Clean CLI I/O:** write structured, parseable output to `stdout` (support `--json` or emit structured output when non-interactive), send logs strictly to `stderr`, and use predictable exit codes (`0` ok, `2` invalid input/usage, `3` auth/config missing, `1` runtime/upstream failure).

## Default Stack (Python)

Unless the project uses another language or mandates a different runtime:

- **Packaging (`uvx`):** package cleanly so the tool runs directly via `uvx` with no manual environment setup:
  - `uvx <pkg> <tool_name> --param val` — CLI tool mode (runs in-process against the core by default; optionally targets a running server via `--remote`).
  - `uvx <pkg> mcp` — local MCP server over `stdio`.
  - `uvx <pkg> serve` — persistent server mode.
  - Keep base dependencies lean and lazy-import heavy server or vendor SDKs so CLI invocations start fast.
- **Server engine (`FastAPI`):** when running as a live server, use **FastAPI** as the single engine — serving REST endpoints and mounting Streamable-HTTP MCP (e.g. `/mcp`) on the same app.
- **Schemas (`Pydantic`):** define input/output models once with Pydantic so OpenAPI (REST), JSON Schema (MCP), and CLI argument definitions stay strictly in sync.
- **Reference code:** see [standard-examples.md](standard-examples.md) for concrete standard implementations.
