# Cortex profile

> What this cortex is. Read before any operation. Where this file and the `cortex` skill differ on a name or a place, this file wins.

## 1. What this cortex is for
> Draft from the owner's project instructions (2026-12-17), waiting for the owner to confirm or rewrite.

Purpose, in the owner's words: "Learn and explore how to develop plugins for SolidCraft. The goal is to understand and devise one or more methods for developing plugins for SolidCraft. The final deliverable consists of several skills (guides/modules) that explain how to do this. The approach involves hands-on experimentation with everything, followed by documenting the results."

Research questions:
1. What kinds of SolidCraft plugin exist (command, panel, importer, exporter, shader, theme), and when is each the right one?
2. What methods (languages, toolchains, templates) can build a working plugin, and what does each cost to set up and maintain?
3. How is a plugin checked, tested, packaged, installed and published, and what fails along the way?
4. What do the host's contracts allow and refuse: the WIT worlds, manifest fields, commands, permissions and limits?
5. What do working community plugins do that the docs do not say?

In scope: anything that changes how a skill tells an agent to build, test or ship a SolidCraft plugin. Out of scope: SolidCraft's internals beyond the plugin boundary, CAD modelling technique, and Workshop popularity.

## 2. Sources
| Kind | What it is worth here |
|---|---|
| doc (upstream SolidCraft docs, RFCs, WIT) | The vendor's statement of the contract. Authoritative on what is intended at its commit; may lag or lead the released app. Stored per commit. |
| code (an example or community plugin, at a commit) | What one author did and shipped. It shows something works for them at that version; it does not show it is the intended way. |
| experiment (our own build, check, test or run) | We observed it. The extract's text is the record: commands, versions, output. Strongest basis for "this works / this fails". |
| statement (the owner, or a named person) | What they told us, with the date. |

Quotes: a claim quotes its source when the wording is a contract (a manifest field, a WIT signature, an error message, a limit); otherwise only when the wording matters.
Where they live: `../sources/raw/`, `../sources/extract/<source-id>.md`. Docs and code are versioned by commit: the source id ends with the short commit, e.g. `solidcraft-plugins-md-7830a1cc`. The snapshots in `../reference/` and `../examples/` are the raw originals for docs and code at the commits listed in `../examples/SOURCES.md`.

## 3. Claims
New here means: something an agent building its first SolidCraft plugin would not guess and that changes what it does: a requirement, a limit, a failure and its cause, a working pattern. Generic Rust or WebAssembly knowledge is not new.
Conditions: a claim names the SolidCraft version or commit and the date when they are known and matter; they are optional otherwise. A claim from an experiment should carry them, with the toolchain versions and the OS (owner, 2026-12-17).

## 4. Pages
Page types: method (a way to build a plugin, end to end), concept (a part of the contract: manifest, worlds, permissions, limits, testing), finding (something an experiment showed), comparison (methods or plugin kinds side by side).
Areas of the index: plugin kinds and contract; build methods and toolchains; check, test and debug; package, install and publish; patterns from community plugins; look and feel (added 2026-12-17 for the design-language work).

## 5. Moments
`verify`: at the end of every `add`.
`consolidate`: when about 15 claims sit in no page, and always before a skill (the deliverable) is written or revised from the cortex.
