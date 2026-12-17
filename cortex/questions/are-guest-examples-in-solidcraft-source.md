---
type: question
status: open
created: 2026-12-17
asked_by: a consolidate
description: official examples docs/book/plugin-examples guest source example-box test guide repository cargo xtask plugin-examples
---
# Does SolidCraft's source at 7830a1cc contain buildable guest examples, or only the WIT?

Two vendor documents at the same commit disagree. The book says Plate Maker and Box Importer are in `docs/book/plugin-examples` and are rebuilt with every WIT change (`cargo xtask plugin-examples`). The plugin test guide says the checkout supplies the host WIT and synthetic fixtures but no guest source or build instructions, which live outside the repository. It matters because a skill would point an agent to the official examples as the reference build.

## What we have
- [[claims/build-methods#official-examples-in-source-tree]] — the book's statement.
- [[claims/build-methods#repo-gives-wit-not-guest-source]] — the test guide's statement, about `example-box` and an experimental test build.
- [[claims/build-methods#any-language-producing-clean-components]] — the runtime reference also says examples and converters live outside the repository.

The conditions differ: the test guide speaks of `example-box` and a test distribution, the book of its own chapter's examples. Both may be true if the test guide is stale or speaks only of `example-box`.

## What would answer it
The SolidCraft repository tree at 7830a1cc (does `docs/book/plugin-examples` exist, and `cargo xtask plugin-examples`?). `examples/SOURCES.md` in this project lists official examples taken from `docs/book/plugin-examples` and `docs/plugin-examples` at 7830a1cc, which suggests the book is right; adding those examples as a code source would settle it.

## Searched
Nothing outside the cortex (2026-12-17).
