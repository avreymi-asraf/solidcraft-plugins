---
type: concept
status: developing
updated: 2026-12-17
aliases: [input schema, entry dialog, plugin form, x-solidcraft annotations, dialog fields]
---
# Entry forms: how an `input_schema` becomes a dialog

## In short
A SolidCraft plugin draws no UI. Each entry's `input_schema` in `plugin.json` is the whole description of its form, and the host draws the dialog from it ([[claims/plugin-contract#plugin-ships-no-ui-code]], [[claims/plugin-contract#input-schema-is-the-dialog]]). Plain JSON Schema gets you a working form: titles, defaults, limits and units. For anything richer (field order, labelled choices, fields that come and go, viewport picks, folder access) you use the host's own `x-solidcraft-*` annotations, and the reference gives each of them exact and strict rules. Almost everything here rests on the vendor's reference and tutorial at commit 7830a1cc (v0.66.0). Two community plugins, built against 0.53, show the same annotations in use. Nothing here has been run by us yet.

## The baseline: plain JSON Schema
The vendor's tutorial says the host draws one field per property, using its `title`, `default`, limits and `unit`, and hands the values to the plugin as a JSON string ([[claims/plugin-contract#input-schema-is-the-dialog]]). Each command entry has a `name`, an `effect` and an `input_schema` that must be an object schema ([[claims/plugin-contract#runtime-block-fields]]). If you skip the annotations, two defaults will surprise you:

- **Order.** Required fields come first, in the order of the `required` array. Optional fields follow in alphabetical order. The order you wrote the properties in is used only when the root schema sets `"x-solidcraft-field-order": "declared"` ([[claims/dialogs-and-inputs#dialog-field-order-default]]). Section headings follow field order, so a form with sections in practice needs `declared`. Teardrop sets it ([[claims/plugin-contract#input-schema-extensions-used]]).
- **Choices.** A string `enum` shows its raw values in the dropdown. To show words and still receive the value, write the options as `oneOf` items of `{"const", "title"}` ([[claims/dialogs-and-inputs#oneof-for-labelled-choices]]). Teardrop does this, and adds a `description` to each option ([[claims/plugin-contract#input-schema-extensions-used]]).

A number field with `"unit": "mm"` is more than a label. The host treats it as a length: it shows the value in the design's units and accepts typed arithmetic and units such as `1/4 in`, while the plugin still receives millimetres ([[claims/dialogs-and-inputs#mm-unit-is-a-length-field]]). The plugin therefore never converts units for such a field.

## Fields that depend on other fields
Conditions are data, not code. There is no expression language. A condition has exactly one of five forms: `{"field","eq"}`, `{"field","in"}`, `all`, `any` or `not`, over sibling scalar properties. A malformed condition, a non-scalar controller or a dependency cycle makes the plugin refuse to load, not just the field ([[claims/dialogs-and-inputs#conditions-have-five-forms]]). Choice options (`x-solidcraft-when`) and conditional defaults (`x-solidcraft-defaults`) use the same five forms.

There are two kinds of condition, and they behave very differently at run time ([[claims/dialogs-and-inputs#visible-when-removes-key]]):

| | `x-solidcraft-visible-when` false | `x-solidcraft-enabled-when` false |
|---|---|---|
| Row | hidden | shown, greyed |
| Key in the params | **removed**, even when a script supplied it | kept and sent |
| Required? | no | as declared |

So the code of an entry with a `visible-when` field has to cope with that key being absent, even when the schema marks it required. Teardrop uses `visible-when` with the `eq` form to show a field for only one value of another field ([[claims/plugin-contract#input-schema-extensions-used]]).

## Picks from the viewport
A field that takes viewport picks is an array with `"x-solidcraft-selection": {"version": 1, "accept": [...]}`, and the annotation must have exactly those two keys. The reference is strict here. An unknown version or category, a keyword it does not allow on the property (it names `uniqueItems` and a detailed `items` schema), or any other array field leaves the dialog's **Run** button off. The exceptions are the reserved names `bodies`, `body_ids`, `selection`, `target` and `targets`, which work without the annotation ([[claims/dialogs-and-inputs#selection-field-annotation]]). An agent writing a schema should treat "Run stays off" as a schema error.

What a pick looks like once it arrives is known only from one community plugin. In Teardrop, a face pick is an object with `type`, `body`, `point` and, when it comes from the viewport, an `index`. A pick from a script or test case has no `index` ([[claims/plugin-contract#face-pick-reference-shape]]). Teardrop's author also writes that every cut renumbers faces, so the plugin resolves all picks before its first edit ([[claims/community-patterns#resolve-all-picks-before-editing]]). This is one author's account at 0.53, and the reference does not say it. Still, it is the safe pattern for any multi-pick edit.

## Folder fields, shared definitions and icons
- **Read access for one run.** A top-level string field with `"format": "directory"` and `"x-solidcraft-grant": "read"` grants read access to the folder the user picks, for that one run. The plugin reads it through the `folders` interface (`folders@0.1`, world `command-with-folders` or `importer-with-folders`), using the property key as the grant name. Scripts, the CLI and MCP gain no permission from the field: there the path must already be covered by an approval given at install ([[claims/dialogs-and-inputs#read-folder-for-one-run]]). So the grant comes from the dialog alone: an agent calling the entry gets no access from the field.
- **Shared fields.** A top-level `$defs` with `{"$ref": "#/$defs/<name>"}` lets several entries share a field. Keys written beside the `$ref` override the definition ([[claims/dialogs-and-inputs#shared-defs]]).
- **Icons.** An entry or option icon (`x-solidcraft-icon`) must be an SVG in the package that passes a narrow subset: a 64×64 viewBox, absolute paths, palette role colours or `currentColor`, and no text, raster images, `<use>` or styles. A refused image does not fail the plugin. It is logged and left out, so the entry shows the generic icon, and a `oneOf` dropdown whose options do not all have a valid picture falls back to showing only the titles. `plugin.check` reports invalid images ([[claims/dialogs-and-inputs#icon-svg-subset]], with its conditions). Since the plugin still loads, run the check rather than trust the dialog to show the fault.

## The schema is not a validator for the plugin
Which callers get the schema enforced before the plugin's code runs is not settled: the template's test case expects `plugin test` to pass an out-of-range value through, ([[claims/check-test-debug#schema-minimum-not-enforced-before-execute]]), while Gridfinity's README says script settings are checked against the form and the vendor says MCP arguments are checked strictly ([[claims/plugin-contract#script-params-validated-against-schema]], [[claims/dialogs-and-inputs#plugin-entries-are-strict-mcp-tools]]); see [[questions/is-input-schema-enforced-before-execute]]. Scripts and agents reach the same entry by other paths (see [[pages/entry-placement-and-agent-use]]), and a hidden field's key is removed whatever the caller sent ([[claims/dialogs-and-inputs#visible-when-removes-key]]). The three community plugins read here write their code as if the form guaranteed nothing. The template falls back to the schema's own defaults when a field is missing or null, and refuses a non-positive number with `invalid-input` naming the field ([[claims/community-patterns#plugin-validates-and-defaults-in-code]]). Teardrop, by our reading of its code, reports user mistakes as `invalid_input` naming the field, or the individual pick ([[claims/community-patterns#invalid-input-names-the-pick]], a draft not yet checked against the code). Gridfinity's edit form goes further: it gives fields sentinel values that mean "keep what the part has", so a script that leaves a field out changes nothing there ([[claims/community-patterns#keep-sentinels-in-edit-form]]). These are three authors' choices, not a host rule. They agree, they fit how the host treats hidden fields, and they are safe whatever the open question turns out to say, so we recommend this pattern; that is our reasoning.

## Where it stops holding
- The annotation rules are the reference at 7830a1cc (v0.66.0). The community plugins ran on 0.53. Teardrop's shipped manifest uses `declared`, `selection`, `visible-when` and `oneOf` ([[claims/plugin-contract#input-schema-extensions-used]]), so its author relied on them at 0.53; that they behaved as the 0.66.0 reference describes is not shown. It does not show that the stricter rules (for example, Run off for extra keywords) applied at 0.53.
- None of this has been observed by us. A first experiment should build one form that uses each annotation and record what the dialog does.

## Related
- [[pages/dialog-hooks-and-live-preview]]: what can change a form while it is open, and how its preview runs.
- [[pages/entry-placement-and-agent-use]]: where the form opens from, when no form opens at all, and the same schema as an agent tool's arguments.
- [[claims/plugin-contract#forms-open-another-entry-form]]: with `forms@0.1`, one entry can open another entry's form already filled in. An `"additionalProperties": true` schema lets hidden values such as an id come back when the user applies the form.
- [[pages/pattern-validate-inputs-and-refuse-clearly]] — why every community plugin validates in code although the schema states bounds; this page's "not a validator" section is the contract side of it.
- [[pages/pattern-robust-geometry-from-picks]] — what one plugin does with the picks a selection field delivers.
- [[pages/pattern-edit-part-from-stored-settings]] — a form prefilled from stored settings, with keep-sentinels.
