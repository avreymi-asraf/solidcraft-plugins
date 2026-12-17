---
type: claims
---
# Plugin kinds and contract

What the host's contract asks of a plugin: manifest fields, entries, commands, capabilities, errors, limits.

## command-plugin-manifest-shape
A minimal Rust command plugin's `plugin.json` (as the community template ships it) declares the capability `commands@0.2` and, under `runtime`, the `module` file, the `commands` it may run, its `entries` (each with a `name`, an `effect` and a JSON-Schema `input_schema` that becomes its form) and `limits` of fuel, memory and deadline.
- status: draft
- basis: One community template's manifest, a working starting point by its author; not the vendor's statement of which fields are required.
  - [[sources/alpdmr-plugin-template-8eda628]], plugin.json
    > "capabilities": ["commands@0.2"],
    > [...] "limits": {"fuel": 1000000000, "memory_mib": 32, "deadline_ms": 5000}
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Make it yours" table
    > The manifest: id, name, version, the commands the plugin may run, and its entries with their forms.
- conditions: Template at commit 8eda628, built against SolidCraft 0.55.0's WIT, `min_host_version` 0.50.0; entry `effect` is `edit`; captured 2026-12-17.

## plugin-id-format
A plugin's `id` is up to 64 lowercase letters, digits and `-`, not starting or ending with `-`.
- status: draft
- basis: The template author's README, second-hand on a host rule; not checked against the vendor's docs or code.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Start your plugin", step 2
    > up to 64 lowercase letters, digits and `-`, not starting or ending
    > with `-`, such as `gear-maker`
- conditions: As the README states it at commit 8eda628 (SolidCraft 0.50.0-0.55.0).

## run-commands-must-be-listed
Every SolidCraft command a plugin runs through `commands::run` must be listed in its manifest under `runtime.commands`.
- status: draft
- basis: The template author says so twice (code comment and README); second-hand on a host rule, and no failure message is shown.
  - [[sources/alpdmr-plugin-template-8eda628]], src/lib.rs, comment in the `block` arm
    > Every command
    > // a plugin runs must be listed in plugin.json under `runtime.commands`.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Make it yours", "To add an entry" step 2
    > List every SolidCraft command it runs in `runtime.commands`.
- conditions: Capability `commands@0.2`, world `command-plugin`; template at 8eda628.

## execute-receives-entry-and-form-json
A command plugin exports one function, `execute(entry, params)`: SolidCraft calls it with the entry's name from `plugin.json` and the form's values as a JSON string, and the plugin returns a JSON string or a `plugin-error`.
- status: draft
- basis: The template's own code, which uses the generated bindings for this signature, and its doc comment; first-hand for what the code does.
  - [[sources/alpdmr-plugin-template-8eda628]], src/lib.rs, module comment and `impl Guest for Plugin`
    > SolidCraft calls `execute` with an entry's name, from plugin.json, and the
    > //! values of its form as JSON.
    > [...] fn execute(entry: String, params: String) -> Result<String, PluginError> {
- conditions: Rust with wit-bindgen 0.63, world `command-plugin` of WIT package `craft:plugin@0.2.0` copied from SolidCraft 0.55.0; template at 8eda628.

## entry-button-in-model-tab
Every entry gets a button in the Model tab's Plugins group, and an entry's `slots` (for example `{"kind": "ribbon", "name": "Surface"}`) add a button in another ribbon tab.
- status: draft
- basis: The template author's README, second-hand on host behaviour.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Make it yours", after "To add an entry"
    > Every entry gets a button in the Model tab's **Plugins** group. To give it a button in another
    > tab too, such as Surface, add `"slots": [{"kind": "ribbon", "name": "Surface"}]` to the entry.
- conditions: As the README states it at commit 8eda628 (SolidCraft 0.50.0-0.55.0).

## min-host-version-refuses-older-hosts
Raising `min_host_version` in `plugin.json` makes older SolidCraft versions refuse the plugin instead of failing on it.
- status: draft
- basis: The template author's README, second-hand on host behaviour; not observed.
  - [[sources/alpdmr-plugin-template-8eda628]], README.md, "Newer SolidCraft versions", step 2
    > Raise `min_host_version` in `plugin.json`, so older SolidCraft versions refuse the plugin
    > instead of failing on it.
- conditions: As the README states it at commit 8eda628.
