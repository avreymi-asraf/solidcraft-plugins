---
type: concept
status: developing
updated: 2026-12-17
aliases: [command plan, host-free planner, plan then run, runner]
---
# Plan as data, then run

## In short
Gridfinity (1.7.6, on SolidCraft 0.53.0) splits each entry in two. Host-free code turns the entry's params into a plain list of host commands, as JSON. A small runner in the guest then sends that list with `commands::run`, and fills in symbolic references (`@created`, `@last`, sketch and body names) from earlier replies as it goes ([[claims/community-patterns#plan-as-data-then-run]]). This is one author's design, read from their code. Neither the vendor nor a second community plugin is known to recommend it, and we have not built a plugin this way ourselves. Still, it is the clearest example the cortex holds of plugin code that can be tested without the host.

## What the split buys
Gridfinity's code shows three payoffs, each resting on that same single source:

- **Native tests.** The crate builds as both `cdylib` and `rlib`, and only the bindings and guest exports are tied to `wasm32`. All planning code therefore compiles and runs under plain `cargo test` ([[claims/build-methods#cdylib-plus-rlib-for-native-tests]]), and the build script runs those tests before it builds anything ([[claims/build-methods#build-script-tests-before-building]]). The runner itself sits in the wasm-only guest module, so these tests never exercise it.
- **A plan you can read.** `cargo run --example plan -- <entry> '<params>'` prints the commands an entry would run as a SolidCraft command script, which helps with timing and debugging outside the plugin. Symbolic steps stay unresolved in the printed script ([[claims/check-test-debug#plan-printed-as-script-for-debugging]]). The author also checked the plugin's volumes against a separate reference generator that writes command scripts ([[claims/check-test-debug#volumes-checked-against-reference-generator]]).
- **Checking before acting.** A plan is built, or refused with a message, before any command runs. The `edit` entry uses this: it builds and checks the new part's plan before deleting the old part, so settings that cannot be built leave the design unchanged ([[claims/community-patterns#validate-plan-before-destructive-edit]]).

Teardrop (1.1.0, SolidCraft 0.53.0) does not split its code this way. Each command is sent as JSON through one helper as the code reaches it ([[claims/build-methods#json-in-json-out-serde]]), and its checks come from host-side test cases with expected values worked out from geometry ([[claims/check-test-debug#expectations-from-geometry]]). Both approaches shipped. The split pays off most for a plugin whose output is a long, mostly fixed command sequence, as Gridfinity's parametric bins are. Teardrop's work depends on replies from the model it reads (see [[pages/pattern-robust-geometry-from-picks]]). That reasoning is ours; neither author says it.

## Where it stops holding
- It rests on one plugin at one version. The cortex holds no vendor statement for or against it.
- A plan whose later steps depend on what earlier steps return must either use symbolic references, which the runner fills in, or move back into guest code. Gridfinity uses references. How far that stretches is not recorded.
- Whether validating first is *needed* before a destructive edit depends on the host. The vendor's tutorial (v0.66.0) says a failed run keeps nothing, even when the guest caught the error ([[claims/plugin-contract#refusal-poisons-transaction]]). By that account a failed rebuild would also leave the old part in place. Validating first would then give a clearer refusal rather than protect the design. This is our reading across two host versions (0.53 and 0.66) and has not been tested.

## Related
- [[pages/pattern-edit-part-from-stored-settings]]: the edit entry that relies on checking the plan first.
- [[pages/pattern-staying-inside-budgets]]: the runner also counts host calls against the budget.
- [[pages/pattern-testable-layout-and-ci]]: the rest of how these repositories are arranged for testing.
- [[pages/commands-effects-and-transactions]] — commands as JSON data, which is what makes a plan of commands possible.
- [[pages/check-running-plugins-headless]] — a printed plan is a CLI script, run the way that page describes.
- [[pages/test-patterns-from-community-plugins]] — the printed plan as a debugging tool.
