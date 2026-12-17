---
type: method
status: stub
updated: 2026-12-17
aliases: [javascript route, typescript route, jco, jco componentize, componentize-js]
---
# Method: JavaScript or TypeScript with jco

## In short
The vendor names a JavaScript route in two sentences and shows nothing more. The runtime reference says a JavaScript plugin "works" with `jco componentize` provided its WASI features `stdio`, `random`, `clocks`, `http` and `fetch-event` are turned off ([[claims/build-methods#js-jco-with-wasi-features-off]]); the plugin reference says TypeScript bindings come from `jco types` ([[claims/build-methods#guest-binding-generators]]). A JavaScript guest imports `run` from `craft:plugin/commands@0.1.0` and exports `entry` ([[claims/build-methods#guest-imports-run-exports-entry]]).

That is all the cortex holds. **No build is recorded anywhere**: not in the vendor's docs (which state the method, they do not show a run), not in the three community plugins whose builds were read (the template, Teardrop Holes and Gridfinity, all Rust: [[claims/build-methods#rust-core-module-then-wasm-tools-component]]), and not by us. Until an experiment exists, this route is a claim of the vendor's, not a method.

## What is known
- The host's rule that decides it: no WASI is linked, and any import the host does not publish fails the component, even unused network imports ([[claims/plugin-contract#no-wasi-no-network]], [[claims/plugin-contract#no-wasi-no-network]]). No claim here says what `jco componentize` puts into a component. Our reading is that the vendor's instruction to turn the five WASI features off is aimed at exactly that rule, which would mean the features, left on, add WASI imports; whether turning them off removes every one is [[questions/does-jco-component-load-without-wasi]].
- The vendor allows any language that produces a component without unsupported imports, and names no third language shown to work ([[claims/build-methods#any-language-producing-clean-components]]).
- The vendor's JavaScript example names the 0.1 interfaces, while the current WIT at the same commit is 0.2.0; the host serves both ([[claims/plugin-contract#wit-0-2-and-0-1-both-served]]). Which a new plugin should target is [[questions/which-commands-capability-to-declare]].

## What is not known
- Whether a component from `jco componentize` with those features off really has no WASI import left, and so passes `plugin check` ([[questions/does-jco-component-load-without-wasi]]).
- Which jco version; none is named ([[claims/build-methods#js-jco-with-wasi-features-off]]).
- How TypeScript fits: `jco types` gives type declarations, but the docs say nothing about compiling TypeScript to the JavaScript `componentize` takes.
- Size and speed: if, as we expect but no source here says, the component carries a JavaScript engine, it is likely far larger than a Rust one (Rust components here are 0.16 to 0.79 MB, [[claims/build-methods#cargo-crate-shape]], [[claims/build-methods#rust-core-module-then-wasm-tools-component]]), and the host meters fuel and memory ([[claims/plugin-contract#default-invocation-budget]]). Whether a JS plugin fits the default budget is unknown. This is reasoning, not a finding.

## Open
- [[questions/does-jco-component-load-without-wasi]] — the experiment that would make this a method.
- [[questions/which-commands-capability-to-declare]] — 0.1 or 0.2 interfaces.

## Related
- [[pages/method-rust-wit-bindgen-wasm-tools]] — the route with working code behind it.
- [[pages/build-methods-compared]]
- [[pages/permissions-and-grants]] — the rule the five WASI switches have to satisfy: any WASI or network import is refused, even unused.
- [[pages/budgets-and-limits]] — the default fuel, memory and component size a JavaScript engine would have to fit.
- [[pages/capabilities-and-wit-versions]] — the shown JS guest names 0.1 interfaces; that page reads 0.2 as the version to target.
