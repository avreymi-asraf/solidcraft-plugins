---
type: claims
---
# Check, test and debug

How a plugin is checked, tested and debugged, and what fails along the way.

## importer-self-check-evaluate
An importer can check its own result inside the app: `evaluate.stage` appends its design bytes (at most 1 MiB per call, 256 MiB in all), and `evaluate.run` opens them in a private session and runs one of the read-only commands the app allows, at 7830a1cc `document.inspect`, `inspect.measure`, `model.edges`, `model.faces` and `timeline.roll_to`.
- status: draft
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `evaluate` (lines 165-180)
    > Appends at most 1 MiB to the staged design (256 MiB in all). [...]
    > The app names the [...]
    > commands it allows (SolidCraft: document.inspect, inspect.measure, model.edges, model.faces [...]
    > and timeline.roll_to).
- conditions: commit 7830a1cc; needs capability `evaluate@0.2` with `formats@0.2`, although the `importer-plugin` world imports `evaluate` unconditionally.

## evaluate-failure-is-json-not-error
A command that fails inside `evaluate.run` comes back as a successful result holding `{"error": "..."}`, while a staged design the app cannot open fails the call itself, so an importer's self-check must inspect the JSON, not only the result's error branch.
- status: draft
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc. The advice in the second half is our inference from the two failure paths.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], interface `evaluate` (lines 175-176)
    > A command that fails returns {"error": "..."}; a design the app [...]
    > can't open fails the call.
- conditions: commit 7830a1cc.

