---
type: claims
---
# Package, install and publish

How a plugin is packaged, installed, approved and published.

## package-is-folder-with-plugin-json
In the test distribution a plugin package is a folder (e.g. `plugins/example-box`) holding a `plugin.json` manifest and the compiled component, and `plugin.inspect` and `plugin.run` take that folder's path.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us. The component's file name inside the folder is not given.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Run the Windows test distribution", step 2
    > Open `plugins/example-box/plugin.json` in a text editor.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Inspect and run another package", the inspect script
    > [{"command":"plugin.inspect","params":{"path":"plugins/example-box"}}]
- conditions: SolidCraft commit 7830a1cc (v0.66.0), Windows test distribution.

## approval-hash-is-not-a-signature
The approval hash identifies a package's exact content only; it is not a publisher signature and does not show that a package is safe.
- status: draft
- basis: One vendor document (the plugin test guide), first-hand on the host it documents but describing an experimental branch test build; not observed by us.
  - [[sources/solidcraft-plugin-test-guide-7830a1cc]], "Inspect and run another package", first paragraph
    > The hash identifies exact content; it is
    > not a publisher signature or proof that a package is safe.
- conditions: SolidCraft commit 7830a1cc (v0.66.0).
