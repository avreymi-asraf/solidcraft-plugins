---
type: concept
status: developing
updated: 2026-12-17
aliases: [permissions, grants, command_groups, files permission, grant paths, network, WASI, clock, input_folder, consent]
---
# Permissions and grants

## In short
A plugin starts with nothing beyond the open design: no network ever, no WASI, no file access, no commands outside its list ([[claims/plugin-contract#no-wasi-no-network]], [[claims/plugin-contract#empty-file-scope-by-default]], [[claims/plugin-contract#commands-listed-exactly]]). Folders and command groups are asked for in the manifest and given by the user, and an ask alone grants nothing ([[claims/plugin-contract#empty-file-scope-by-default]], [[claims/plugin-contract#sensitive-command-groups]]); wall time comes with the `clock` permission in the manifest, and the claims say nothing of a user grant for it ([[claims/plugin-contract#clock-fixed-without-permission]]). The rules are the vendor docs' at 7830a1cc (v0.66.0): the no-network rule is stated by four documents, most others by one to three (each claim says which); none has been observed by us. The one place the docs differ is whether a grant can be given at all in the build the test guide describes ([[questions/test-guide-describes-which-build]]).

## What no plugin gets
- **Network and WASI.** The host links neither. A component that merely imports sockets, HTTP or fetch is refused before instantiation, even if it never calls them, and `net` in the manifest is refused ([[claims/plugin-contract#no-wasi-no-network]]). For a toolchain this means building without WASI imports (see [[claims/build-methods#build-wasm32-unknown-unknown-not-wasi]]).
- **Ambient files.** Commands a plugin runs have an empty file scope; even a feature that names an external font gets no file access ([[claims/plugin-contract#empty-file-scope-by-default]]).

## What can be asked for

| Ask | Where | What it gives | Notes |
|---|---|---|---|
| Command groups `file`, `doc`, `app`, `plugin` | `runtime.permissions.command_groups` | Commands that reach past the open design | A listed grouped command without its group makes the manifest refused; at run time the user's grant is needed too ([[claims/plugin-contract#sensitive-command-groups]]) |
| Named folders | `runtime.permissions.files` | Read or write a user-picked folder through the `files` interface, by name and relative path; the plugin never learns where it is, though a `file` or `doc` command's reply can name the full path ([[claims/plugin-contract#files-permission-named-folders]]) | `grant:<name>/<path>` in a `file` or `doc` command's parameters is replaced by the absolute path ([[claims/plugin-contract#grant-path-syntax]]); any command but a known input reader needs the folder with both read and write ([[claims/plugin-contract#grant-path-needs-read-and-write]]) |
| `clock` | `runtime.permissions` | Wall time | Without it the clock still links but returns a fixed epoch ([[claims/plugin-contract#clock-fixed-without-permission]]) |
| `input_folder` | importers only | Other files beside the imported one | [[claims/plugin-contract#importer-sibling-files-need-input-folder]] |
| `folders@0.1` | capability | Read-only, chunked access to directory fields of the input | No write operation ([[claims/plugin-contract#folders-capability-read-only]]); a dialog field can grant a folder for one run ([[claims/dialogs-and-inputs#read-folder-for-one-run]]) |

## How file writes behave
Writes go to temporary sibling files and replace their targets only after the guest succeeds and the app commits; a trap or refusal leaves the targets untouched, but publishing several files is not atomic ([[claims/plugin-contract#file-writes-staged-until-commit]]). Reading a file that does not exist returns `invalid-input` without failing the run, so an entry can create its file on first use ([[claims/plugin-contract#missing-file-is-invalid-input]]). A missing subfolder is different: we saw TopOpt's entries refused with `permission denied` and "create the folder first" while a subfolder below its granted folder did not exist, and run once it had been made by hand ([[claims/plugin-contract#granted-folder-subfolder-must-exist]]; one plugin, solidcraft-cli 0.67.0). Our reasoning: a plugin that writes below its grant should not count on the subfolder being there, and its refusal should tell the user which folder to make. A read entry cannot write at all ([[claims/plugin-contract#read-entry-cannot-write]]).

## Granting, and consent to run
Grants are given at install, from the review screen or `plugin.install`'s `approve` object, and nothing is granted without it ([[claims/package-publish#grants-need-explicit-approve]], [[claims/package-publish#install-ui-shows-requests]]). A grant is not consent to run: every run still needs the content hash `plugin.inspect` returned, which covers the exact manifest and component bytes, so any change, even whitespace, needs a fresh inspect ([[claims/plugin-contract#consent-hash-covers-exact-bytes]], [[claims/package-publish#grants-are-not-run-consent]]). The hash identifies content and is not a signature ([[claims/package-publish#approval-hash-is-not-a-signature]]). A missing grant is an error, never a prompt ([[claims/check-test-debug#missing-grant-is-error]]); dialog previews run without any grant ([[claims/dialogs-and-inputs#preview-runs-without-grants]]); test cases get every requested grant unless told otherwise ([[claims/check-test-debug#test-grants-default-all-requested]]).

## Where the docs differ
The test guide says the same rule for command groups but adds that its build "has no grant UI, so such commands are refused" ([[claims/plugin-contract#command-groups-need-user-grant]]), and lists custom panels and persistent guest storage as not implemented ([[claims/plugin-contract#not-implemented-at-7830a1cc]]). The plugin reference, the runtime reference, the book and the install claims of the same commit describe an install review that grants groups and folders. The test guide's own scope is a branch test distribution, so the likeliest reading is that it describes an older or narrower host than the rest of the docs; until a build of v0.66.0 is tried, a skill should treat grouped commands and folders as working through install and say that one vendor document disagrees.

## Open
- [[questions/test-guide-describes-which-build]]

## Related
- [[pages/budgets-and-limits]]: budgets are the other thing the user approves at install.
- [[pages/install-approval-and-grants]] — where grants are actually given: the review, the dry run and `approve`. The two pages overlap on grants versus consent to run; this one says what can be asked for, that one how it is granted.
- [[pages/method-rust-wit-bindgen-wasm-tools]] — the no-WASI rule here is why the Rust route builds for `wasm32-unknown-unknown`.
- [[pages/method-typescript-jco]] — the same rule is what the JavaScript route has to meet by turning five WASI features off.
- [[pages/publish-solidcraft-workshop]] — the Workshop's `permissions` list does not name the same things as the manifest's permissions.
