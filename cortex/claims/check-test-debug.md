---
type: claims
---
# Check, test and debug

How a plugin is checked, tested and debugged: `solidcraft-cli plugin check`, `plugin test`, the test-case format, and diagnosing failures.

## plugin-check-static-install-checks
`solidcraft-cli plugin check <folder|zip>` runs the checks SolidCraft makes at install and run without running the plugin: the manifest and its size, the permissions, the limits against the app's ceilings, and that the component can be linked (its world and its WIT version).
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 6: check it"
    > `plugin check` runs the checks SolidCraft runs when it installs and runs a plugin, without running the plugin
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## plugin-check-gives-fix-and-exit-code
`plugin check` prints each problem with how to fix it, exits with an error when there is one, and with `--json` prints the same as data (the reply of the `plugin.check` command, which MCP clients can also call).
- status: draft
- basis: The vendor's own tutorial, first-hand, with an example error and its fix line. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 6: check it"
    > Each problem comes with how to fix it, and the command exits with an error when there is one
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. On a folder, `tests/` and hidden files are left out, as they are from the `.zip`.

## plugin-test-uses-real-installer-and-limits
`solidcraft-cli plugin test` first checks the package as `plugin check` does, installs it into a scratch folder with SolidCraft's own installer, and runs each case on a new session through the same `plugin.run` (or `file.import` for an importer) the app uses, under its real limits, without installing anything for the user.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 7: test it", paragraph after the output
    > Each case then runs on a new session, through the same `plugin.run` (or, for an importer, `file.import`) the app uses, with its real limits.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## test-case-json-format
A plugin test case is one JSON file in the package's `tests` folder with `entry`, optional `params`, an optional `design` or `file` from `tests`, optional `grants`, and an `expect` block (`error`, `message`, `reply`, `model`, `files`, `tolerance`).
- status: draft
- basis: The vendor's own tutorial, first-hand (case field table and three worked cases). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 7: test it", case field table
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. A design saved in `tests` as `.json` is not read as a case.

## test-expect-model-uses-inspect-measure
A test's `expect.model` compares values that `inspect.measure` gives for the resulting design, as `solidcraft-cli eval` prints them, such as `body_count` and `total.volume_mm3`.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 7: test it", table row `expect.model`
    > Values `inspect.measure` gives for the resulting design, as `solidcraft-cli eval` prints them
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## test-expect-reply-shape-by-kind
In a test, `expect.reply` for a command entry matches `{"result": <what the entry returned>}`, and for an importer matches `file.import`'s reply with `bodies`, `features`, `errors` and `loss_report`.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 7: test it", table row `expect.reply`
    > `plugin.run`'s is `{"result": <what the entry returned>}`; `file.import`'s has `bodies`, `features`, `errors` and the `loss_report`.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## test-expected-error-kinds
A test's `expect.error` names the kind of failure: `permission_denied`, `command_failed`, `limit_exceeded` (or more exactly `exhausted` or `over_ceiling`), `invalid_input`, `unsupported`, `trap`, `cancelled`, or `any`.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 7: test it", table row `expect.error`
    > `limit_exceeded` (or, more exactly, `exhausted` when a budget ran out and `over_ceiling` when the app refused it before it ran)
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## test-matching-partial-objects-full-arrays
In test expectations an expected object needs only the keys listed, an expected array must match every item, and numbers may differ by `expect.tolerance` (relative, or absolute below 1; default 1e-6).
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 7: test it", paragraph after the table
    > An expected object needs only the keys you list; an array needs every item.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## untested-entry-smoke-run-or-skip
`plugin test` runs an entry that has no case once with its fields' defaults if it needs nothing else and otherwise skips it, and `--require-cases` makes a skipped entry fail the run.
- status: draft
- basis: The vendor's own tutorial, first-hand, stated in the test step and again in the CI section; the panel example shows entries (`edit`, `update`) that refuse their defaults and so need their own cases. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 7: test it", paragraph after the table
    > An entry with no case runs once with its fields' defaults, if it needs nothing else, and is skipped otherwise.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Check every push and publish releases"
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "A plugin with a panel", paragraph on Job List's tests
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17. The chapter does not say whether a default run that fails counts as a failure or a skip.

## test-grants-default-all-requested
A test case's `grants` default to everything the manifest asks for, as Install approves it, and `"grants": {}` makes a call that needs a command group or folder fail with `permission_denied`, which is how a refusal is tested.
- status: draft
- basis: The vendor's own tutorial, first-hand (case table and Permissions section). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 7: test it", table row `grants`
    > Default: everything the manifest asks for, as Install approves it.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Permissions", last paragraph
    > with `"grants": {}`, a call that needs a group or folder fails with `permission_denied`.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## test-the-folder-not-the-zip
`plugin test` given a `.zip` runs only the cases inside that `.zip`, and a release `.zip` leaves `tests/` out, so tests are run on the package folder.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 7: test it", last paragraph
    > the `.zip` from Step 8 leaves them out, so test the folder.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## plugin-test-out-dir-and-json
`plugin test --out DIR` keeps each case's resulting design and log for inspection, `--json` prints pass or fail per case as data, and the command exits with an error when a case fails.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 7: test it", last paragraph
    > `--out DIR` keeps each case's resulting design and log for a closer look
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## cli-commands-and-exec-to-explore
`solidcraft-cli commands` lists every SolidCraft command with its parameters, and `solidcraft-cli exec <id> '{...}'` tries one on an empty design, which is how a plugin author learns what `commands::run` will do.
- status: draft
- basis: The vendor's own tutorial, first-hand. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Step 4: write the component", paragraph after the code
    > `solidcraft-cli commands` lists every command with its parameters, and `solidcraft-cli exec <id> '{...}'` tries one on an empty design.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## exhausted-names-budget-keeps-nothing
A run that goes past its fuel, memory, host calls, stack or deadline stops with `exhausted`, whose message names the budget and its size, and nothing it did is kept.
- status: draft
- basis: The vendor's own tutorial, first-hand (Limits section and troubleshooting row). Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Limits", paragraph after the table
    > ("it used all 100000 fuel it asks for and was stopped"), and nothing it did is kept.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## failure-shows-last-three-log-lines
When a plugin run fails, SolidCraft shows the last three lines the plugin logged, the first 200 characters of each, and a `trap` failure says where it happened and ends with those lines.
- status: draft
- basis: The vendor's own tutorial, first-hand, in the troubleshooting table and the panic section. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Show a panic's message"
    > When a run fails, SolidCraft shows the last three lines the plugin logged (the first 200 characters of each)
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "When something goes wrong", row `trap`
    > the message says where, and ends with the last lines the plugin logged
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), captured 2026-12-17.

## panic-hook-surfaces-panic-message
A Rust plugin's panic shows up only as a `trap` unless the plugin logs it, so the book's pattern is a panic hook (`std::panic::set_hook` calling `log::log(Level::Error, ...)`) installed first in the exported function, after which the failure ends with the panic's file, line and message.
- status: draft
- basis: The vendor's own tutorial, first-hand, with the hook's code. Nothing run by us.
  - [[sources/solidcraft-book-writing-a-plugin-7830a1cc]], section "Show a panic's message"
    > A panic stops the plugin before it can return an error, so the failure says only that it trapped.
- conditions: SolidCraft book at commit 7830a1cc (v0.66.0), Rust, captured 2026-12-17. In an importer or exporter the hook goes first in the function SolidCraft calls.
