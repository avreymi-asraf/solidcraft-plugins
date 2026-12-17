---
type: question
status: open
created: 2026-12-17
asked_by: a consolidate
description: jco componentize javascript typescript wasi features disabled stdio random clocks http fetch-event plugin check component size fuel
---
# Does a JavaScript component made with `jco componentize`, WASI features off, pass `plugin check` and run within the default budget?

The vendor says JavaScript "works" with `jco componentize` when `stdio`, `random`, `clocks`, `http` and `fetch-event` are off, and that TypeScript bindings come from `jco types`. No build is recorded by the vendor, by a community plugin, or by us. The host refuses any WASI or network import, even unused, so the whole route hangs on whether those five switches remove every one.

## What we have
- [[claims/build-methods#js-jco-with-wasi-features-off]] — the vendor's statement; no jco version.
- [[claims/build-methods#guest-binding-generators]] — `jco types` for TypeScript bindings.
- [[claims/build-methods#guest-imports-run-exports-entry]] — the JS guest imports `run` from `craft:plugin/commands@0.1.0` and exports `entry`.
- [[claims/build-methods#any-language-producing-clean-components]] — any language without unsupported imports; none named as shown.
- [[claims/plugin-contract#network-imports-refused-even-unused]], [[claims/plugin-contract#no-wasi-no-network]] — the rule the component must meet.
- [[claims/plugin-contract#default-guest-budget]] — 10 million fuel and 64 MiB by default, which a JS engine may exceed.

## What would answer it
An experiment: a minimal command plugin in TypeScript, bindings from `jco types` on the 7830a1cc WIT (both 0.1 and 0.2 worlds), compiled to JS and componentized with the five features off; inspect its imports with `wasm-tools component wit`; run `plugin check` and `plugin test` on v0.66.0; record jco and componentize-js versions, component size, and fuel used against the default budget. A community plugin in JavaScript, if one exists, would be a source to add first.

## Searched
Nothing outside the cortex (2026-12-17). The community plugins in `examples/community` already added are all Rust; code-maker, airfoil-sketch, autodesk-import, studio-showcase and fdm-toolkit have not been added and their languages are not known here.
