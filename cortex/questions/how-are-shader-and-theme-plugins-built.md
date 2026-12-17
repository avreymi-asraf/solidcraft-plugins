---
type: question
status: open
created: 2026-12-17
asked_by: a consolidate
description: shader plugin theme plugin WGSL solidcraft-theme/1 shaders@0.1 themes@0.1 no runtime build package
---
# How is a shader or theme plugin written, checked and packaged, given it has no WebAssembly component?

The reference says theme plugins (`themes@0.1`) and shader plugins (`shaders@0.1`) need no runtime: a theme ships `solidcraft-theme/1` files, a shader a WGSL file the host checks, wraps and limits. The profile's first research question names both kinds, and none of the build methods here applies to them. The cortex holds nothing else on them.

## What we have
- [[claims/plugin-contract#runtimeless-kinds]] — no runtime for either kind; a screen drawn by a shader alone also has none.

## What would answer it
Sources not yet added: `reference/solidcraft-docs/plugin-shaders.md` and `plugin-themes.md` (vendor docs at 7830a1cc), and `examples/official/shaders`. Then an experiment: build, check and install one shader and one theme on v0.66.0.

## Searched
Nothing outside the cortex (2026-12-17); the leads above are in this project and wait for `add`.
