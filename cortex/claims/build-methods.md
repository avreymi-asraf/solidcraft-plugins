---
type: claims
---
# Build methods and toolchains

Ways to build a SolidCraft plugin: languages, toolchains, templates, and what each takes.

## repo-gives-wit-not-guest-source
According to the test guide at 7830a1cc, the SolidCraft repository supplies the host WIT and synthetic host-test fixtures but neither the `example-box` guest source nor guest build instructions, which live in independently distributed packages.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us. The project's examples/SOURCES.md lists official examples from docs/book/plugin-examples at the same commit, so this statement may be stale or limited to example-box.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Build from source"
    > This checkout supplies the [host WIT](../crates/craft-plugin/wit/plugin.wit) and synthetic
    > host-test fixtures; it does not supply the guest source or build instructions.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "What you need", second paragraph
    > The independent guest
    > source, package instructions and test-distribution launchers live outside this repository;
- conditions: SolidCraft commit 7830a1cc (v0.66.0), as stated in this guide.
