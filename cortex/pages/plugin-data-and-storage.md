---
type: concept
status: developing
updated: 2026-12-17
aliases: [storage@0.1, user-storage@0.1, design storage, plugin data, per-user settings, storage.get, storage.patch]
---
# Plugin data and storage

## In short
A plugin keeps nothing in memory between runs: every invocation is a fresh instance ([[claims/plugin-contract#no-state-between-runs]]). What must last goes to one of two places. **Design storage** (`storage@0.1`) lives inside the design, is part of the run's undo step and is saved with the design ([[claims/plugin-contract#design-storage-setup]]). **User settings** (`user-storage@0.1`) live outside designs, per user, and add no undo step ([[claims/plugin-contract#user-storage-budget]]). The vendor docs at 7830a1cc (v0.66.0) describe both; Gridfinity, on 0.53.0, uses design storage in earnest.

## Design storage
- **Setup.** `storage@0.1`, a `runtime.data_format` number, and each `storage.*` command it calls listed in `runtime.commands`. Writes are accepted only from the plugin's own run and are part of that run's undo step ([[claims/plugin-contract#design-storage-setup]]).
- **Two routes.** The WIT has a `storage` interface that keeps files as bytes, read in 1 MiB chunks, with `cache` files a save may drop ([[claims/plugin-contract#storage-bytes-and-cache-files]]). Gridfinity uses neither the interface nor its import: it declares the capability and goes only through the `storage.get` and `storage.patch` commands ([[claims/plugin-contract#storage-used-through-commands]]). Both are described; only the command route is shown working, by one author on 0.53.0.
- **Patch semantics.** `storage.patch` merges into what is stored, and `null` removes a key, so replacing an item needs the old key nulled first ([[claims/plugin-contract#storage-patch-merges]]); Gridfinity learned this from a bug.
- **Formats.** When stored data has a lower format than the plugin's, the plugin is expected to convert and write it back; a higher one makes every write refused with "saved by a newer version of the plugin" ([[claims/plugin-contract#design-storage-format-migration]]). The `data_format` number is thus a schema version the author must keep.
- **Where it lives.** Under `plugins/<plugin-id>/` in the design container, kept byte for byte when the design is opened without the plugin ([[claims/plugin-contract#plugin-data-kept-in-design]]). Saving such a design as plain `.json` is refused ([[claims/plugin-contract#no-state-between-runs]]).
- **Size.** The main document at most 16 MiB, read in parts, since a command result is at most 1 MiB ([[claims/plugin-contract#design-storage-setup]]).
- **Not yet read by exporters** ([[claims/plugin-contract#exporter-gets-no-plugin-data]]).

The community use is to keep each part's settings in the design so an edit entry can rebuild it ([[claims/community-patterns#per-part-settings-kept-in-design-storage]], [[claims/community-patterns#plugin-settings-in-design-storage]]): the stand-in for persistent custom feature types, which the host's initial plugin boundary does not promise ([[claims/plugin-contract#plugin-emits-native-features-only]]).

## User settings
At most 128 keys and 64 KiB of compact JSON per plugin, written only by a non-read entry, outside the design and its undo history; a commit racing another run fails with `user_storage_conflict` and the whole call must be retried ([[claims/plugin-contract#user-storage-budget]]). A settings-only entry must therefore be `edit`, though it leaves the design unchanged ([[claims/plugin-contract#read-entry-cannot-write]]).

## Where the docs differ
The test guide at the same commit says persistent guest storage is not implemented and that nothing writes a design's plugin data yet ([[claims/plugin-contract#not-implemented-at-7830a1cc]], [[claims/plugin-contract#plugin-data-kept-in-design]]), while the plugin reference and the book describe `storage@0.1` writing it, and Gridfinity used it on 0.53.0. The test guide's "persistent guest storage" may mean guest memory kept between runs, which the runtime reference also rules out ([[claims/plugin-contract#no-state-between-runs]]); its "nothing writes it yet" cannot be read that way. See [[questions/test-guide-describes-which-build]].

## Related
- [[pages/panels-and-workspaces]]: panels rebuild their data from storage.
- [[pages/commands-effects-and-transactions]]: storage writes share the run's transaction.
- [[pages/pattern-edit-part-from-stored-settings]] — design storage used to remember how each part was made, so it can be edited.
- [[pages/pattern-panel-built-on-entries]] — design storage as the source a panel is rebuilt from, and panel settings kept in the design rather than in user settings.
