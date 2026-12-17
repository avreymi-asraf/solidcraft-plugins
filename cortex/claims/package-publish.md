---
type: claims
---
# Package, install and publish

How a plugin is packaged, installed and published, and what the install step reviews.

## install-review-before-code-runs
What a plugin offers is shown at install review before any of its code runs: file-format slots are declared in the manifest (kind, extensions, label, options, needs_plugin_data), and a panel plugin's static `ui-provider.describe()` declarations are read at install time so the approval screen can list them.
- status: draft
- basis: One source, first-hand: the WIT contract itself, read at commit 7830a1cc. How the host reads `describe()` without running an entry is not said.
  - [[sources/solidcraft-plugin-wit-7830a1cc]], header comment (lines 8-10) and `ui-provider` (lines 405-406)
    > A plugin [...]
    > declares its slots in its manifest (kind, extensions, label, options, needs_plugin_data), so [...]
    > the install review shows them before any of its code runs [...]
    > Static declarations are read at install time, [...]
    > so the approval screen can list them without running any entry.
- conditions: commit 7830a1cc.

