---
type: claims
---
# Plugin kinds and contract

What the host's contract allows and refuses: plugin kinds, WIT worlds, manifest fields, commands, permissions and limits, and how the host's commands reply.

## runtime-commands-lists-every-call
Teardrop Holes 1.1.0 lists in `runtime.commands` exactly the 13 host commands its code calls, each fully qualified (e.g. `sketch.constraint.tangent`), read commands such as `inspect.measure` and `model.faces` included.
- status: draft
- basis: One community plugin's shipped manifest compared by us with the `run(...)` calls in its own code; first-hand for this plugin. It shows what this author declared, not that the host refuses an undeclared command.
  - [[sources/teardrop-holes-314b7d0]], `package/plugin.json`, `runtime.commands`; `lib.rs`, every `run("<command>", ...)` call (functions `update_fields`, `convert`, `picked_face`, `cut`, `exit_point`, `face_at`)
    > "commands": [ "inspect.classify_points", "inspect.measure", "model.faces", "sketch.arc.three_point", "sketch.constraint.equal", "sketch.constraint.horizontal", "sketch.constraint.tangent", "sketch.create", "sketch.dimension", "sketch.finish", "sketch.line", "sketch.solve", "solid.extrude" ]
- conditions: Teardrop Holes 1.1.0, commit 314b7d0, `min_host_version` 0.53.0, capability `commands@0.2`. Captured 2026-12-17.

## command-dialog-world-one-struct
A Rust command plugin with a dialog hook is generated with `wit_bindgen::generate!` for the world `command-dialog-plugin` and implements both `entry::Guest` (`execute`) and `dialog_provider::Guest` (`update_fields`) on one exported struct, with `dialog@0.1` beside `commands@0.2` in the manifest's `capabilities`.
- status: draft
- basis: One community plugin's code and manifest, first-hand for what it ships; one author's way, not shown to be the only one.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, top of file (the `generate!` line and the two `impl ... Guest for Plugin` blocks); `package/plugin.json`, `capabilities`
    > "capabilities": ["commands@0.2", "dialog@0.1"], [...] wit_bindgen::generate!({ path: "wit", world: "command-dialog-plugin" });
- conditions: craft:plugin@0.2.0 WIT from SolidCraft 0.53.0, wit-bindgen 0.63. Captured 2026-12-17.

## dialog-hook-reads-model-for-patch
Teardrop's dialog hook reads the face picks from the field values, calls the read command `model.faces` once per picked body, and returns a patch `{"diameter": {"value": d, "hint": ...}}` for one picked hole diameter, a hint alone for several, and `{}` when no picked face is a cylinder.
- status: draft
- basis: One community plugin's code, first-hand for what its hook does; whether the host applies the `value` is not shown here.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `update_fields`
    > [] => json!({}),
- conditions: `dialog@0.1`, entry `"dialog_hook": true`, SolidCraft 0.53.0. Captured 2026-12-17.

## dialog-hook-accepts-wrapped-values
Teardrop's dialog hook takes its input as the field values themselves, or as their `values` member when the input has no `faces` key and has a `values` key: the author guards against two input shapes.
- status: draft
- basis: One community plugin's code; first-hand for the guard. It does not show which shape the host sends to a command entry's hook, nor that the wrapped shape ever arrives.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `update_fields`, second line
    > let values = if values.get("faces").is_none() && values.get("values").is_some() { &values["values"] } else { &values };
- conditions: `dialog@0.1`, SolidCraft 0.53.0. Captured 2026-12-17.

## face-pick-reference-shape
A face pick reaches Teardrop as an object with `type`, `body`, `point` and, from the viewport, `index`; the plugin resolves it through `model.faces` by `index`, and a pick with no `index` (its test cases and scripts) by classifying `point` with `inspect.classify_points` and matching the face `name` returned.
- status: draft
- basis: One community plugin's code and its test cases, first-hand; the statement that viewport picks carry `index` is the author's comment.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `picked_face` and `face_at`; tests `teardrop-through.json` (no index) and `new-hole-mesh-pick.json` (with index)
    > A viewport pick names the face by its index; its [...] point lies on the drawn mesh, a little off a curved face, so the index decides. A pick without an [...] index (from a script) is found by its point, which must then lie on the exact face.
- conditions: selection field `{"version": 1, "accept": ["face"]}`, SolidCraft 0.53.0. Captured 2026-12-17.

## model-faces-reply-fields
As Teardrop reads it, `model.faces {"body": ...}` replies `{"faces": [...]}`, each face with `index`, `name`, `surface_type` (`"plane"`, `"cylinder"`, ...), `centroid` and `area`, plus `plane_normal` for a plane and `cylinder.radius`, `cylinder.axis`, `cylinder.origin` for a cylinder.
- status: draft
- basis: Inferred from the fields one community plugin's code reads; first-hand for the code, not a statement of the full reply (other fields may exist).
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `picked_face`, `convert`, `axis_line` and the `Some("plane")` branch of `teardrop`
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## open-sketch-implicit-target
In Teardrop, the sketch commands after `sketch.create` (`sketch.arc.three_point`, `sketch.line`, `sketch.dimension`, `sketch.constraint.*`, `sketch.solve`, `sketch.finish`) name no sketch: they act on the sketch just created, and only `solid.extrude` takes the sketch id that `sketch.create` returned.
- status: draft
- basis: One community plugin's code, first-hand; it shows the calls the author makes, not the host's documented rule.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `cut`
    > let sketch = run("sketch.create", json!({"plane": {"origin": origin, "x_dir": x, "y_dir": y}}))?; [...] let mut extrude = json!({"sketch": id, "operation": "cut", "targets": [body], "name": "Teardrop hole"});
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## sketch-solve-reports-dof
`sketch.solve {}` replies with a `dof` count, which Teardrop uses to report in its result whether every sketch it made was fully defined.
- status: draft
- basis: One community plugin's code; first-hand for the use, and its test cases assert `fully_defined: true`.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `cut` (`solved["dof"]`) and the end of `teardrop`
    > let fully_defined = made.iter().all(|f| f.get("dof").is_none_or(|d| d == 0));
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## extrude-cut-arguments
Teardrop's `solid.extrude` cut takes `sketch`, `operation: "cut"`, `targets` and `name`, and one end condition: `distance`, `through_all: true`, `through_all` with `direction: "symmetric"`, or `to` (a point) with `extend_to_face: true`.
- status: draft
- basis: One community plugin's code, first-hand for the arguments it sends; its test cases cover each end condition.
  - [[sources/teardrop-holes-314b7d0]], `lib.rs`, `cut`, the `match end` block
    > extrude["to"] = json!(p); extrude["extend_to_face"] = json!(true);
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.

## one-run-one-undo-step
According to its README, one run of Teardrop is one undo step however many holes it cuts, and each hole appears in the timeline as a sketch and a cut named "Teardrop hole".
- status: draft
- basis: The plugin author's README, describing the host's behaviour with this plugin; not observed by us.
  - [[sources/teardrop-holes-314b7d0]], `README.md`, section "Use"
    > One run is one undo step; each hole is a sketch and a cut named "Teardrop hole" in the timeline.
- conditions: `"effect": "edit"` entry, SolidCraft 0.53. Captured 2026-12-17.

## ribbon-slot-model
Teardrop places its entry with `"slots": [{"kind": "ribbon", "name": "Model"}]`, and its README tells users to start it from Model › Plugins › Teardrop Holes.
- status: draft
- basis: One community plugin's manifest and README, first-hand for the declaration; the menu path is the author's statement.
  - [[sources/teardrop-holes-314b7d0]], `package/plugin.json`, `entries[0].slots`; `README.md`, section "Use"
    > "slots": [{"kind": "ribbon", "name": "Model"}] [...] **Model › Plugins › Teardrop Holes**
- conditions: SolidCraft 0.53. Captured 2026-12-17.

## input-schema-extensions-used
Teardrop's input schema uses `x-solidcraft-field-order: "declared"`, `x-solidcraft-selection` on the face array, `x-solidcraft-visible-when` with `{"field", "eq"}` to show a field only for one value of another, `unit` (`"mm"`, `"deg"`), and `oneOf` lists of `{const, title, description}` for choices.
- status: draft
- basis: One community plugin's shipped manifest, first-hand; it shows the extensions this author relied on, not the full set.
  - [[sources/teardrop-holes-314b7d0]], `package/plugin.json`, `entries[0].input_schema`
    > "x-solidcraft-visible-when": {"field": "shape", "eq": "truncated"}
- conditions: SolidCraft 0.53.0. Captured 2026-12-17.
