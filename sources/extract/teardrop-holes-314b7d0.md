---
type: source
kind: code
origin: "MarkusReichart (community plugin author)"
published: unknown
captured: 2026-12-17
location: "MarkusReichart/solidcraft-teardrop-holes@314b7d0; Workshop markusreichart/teardrop-holes; snapshot examples/community/teardrop-holes/ (source/ and package/)"
version: "v1.1.0, commit 314b7d0; built against craft:plugin@0.2.0 from SolidCraft 0.53.0"
read: full
route: file
licence: MIT
---
# Teardrop Holes v1.1.0 (community command plugin)

## Notes
**What it is and what it can establish:** The smallest real community command plugin in the snapshot: one Rust/WebAssembly component with one `edit` entry (`teardrop`), 13 host commands, a dialog hook (`dialog@0.1`) and a face-selection field. It cuts teardrop-profile holes into a body, either new holes from a picked flat face or by converting the wall of an existing round hole. It shows what one author shipped and released for SolidCraft 0.53: the manifest fields and schema extensions it uses, how its code calls host commands and treats their replies, how it sketches and cuts, and how its tests are written. It does not show that these are the intended ways, nor that every behaviour the code guards against (stale face indexes, mesh-offset pick points, the `values` wrapper in the hook) actually occurs in the host; the code's comments say they do, and some test cases exercise them.

**Where it got its information:** First-hand for what the plugin does (its own code, manifest, tests). Statements in the README and code comments about host behaviour (faces renumbered after a cut, viewport pick points lying on the mesh, `inspect.classify_points` taking at most 256 points) are the author's observations or reading of the host docs; they are not independently established here. The test expectations are computed from the geometry in `src/expected.py`, per the README, not taken from a run; we have not run the tests (no experiment of ours yet).

**Limits:** One author, one plugin, one host version (0.53.0, WIT 0.2.0). Code shows what works for this author at this version. The package `plugin.json` is byte-identical to `source/teardrop-holes/plugin.json` (checked with diff on 2026-12-17). The `.wasm` in the package was not rebuilt or compared against the source.

**Left out:** Not stored below: the vendored host interface `source/src/wit/plugin.wit` (a copy of SolidCraft's WIT, belongs to the upstream docs source), `Cargo.lock`, `LICENSE` (MIT, 2026 Markus Reichart), the `.wasm` binary, and 18 of the 25 test cases plus 3 of the 4 test designs (`hollow.json`, `holed.json`, `frontback.json`); they follow the same format as the 6 cases and 1 design stored. Each stored file is preceded by a line `=== <path> ===`. The geometry of the teardrop profile itself (FDM printing knowledge) was not drawn into claims.

## Text
=== examples/community/teardrop-holes/package/plugin.json ===

{
  "id": "teardrop-holes",
  "name": "Teardrop Holes",
  "version": "1.1.0",
  "description": "Cuts horizontal holes with a teardrop or flat-topped teardrop profile, so they print without support.",
  "min_host_version": "0.53.0",
  "updates": {"github": "MarkusReichart/solidcraft-teardrop-holes"},
  "capabilities": ["commands@0.2", "dialog@0.1"],
  "runtime": {
    "module": "teardrop-holes.wasm",
    "commands": [
      "inspect.classify_points",
      "inspect.measure",
      "model.faces",
      "sketch.arc.three_point",
      "sketch.constraint.equal",
      "sketch.constraint.horizontal",
      "sketch.constraint.tangent",
      "sketch.create",
      "sketch.dimension",
      "sketch.finish",
      "sketch.line",
      "sketch.solve",
      "solid.extrude"
    ],
    "entries": [{
      "name": "teardrop",
      "effect": "edit",
      "dialog_hook": true,
      "input_schema": {
        "type": "object",
        "x-solidcraft-field-order": "declared",
        "required": ["faces"],
        "properties": {
          "faces": {
            "type": "array", "title": "Hole positions",
            "description": "Click a flat side face where a new hole starts (it goes straight into that face), or the wall of an existing round hole to turn it into a teardrop with the same diameter and length.",
            "minItems": 1,
            "x-solidcraft-selection": {"version": 1, "accept": ["face"]}
          },
          "diameter": {"type": "number", "title": "Diameter", "default": 5, "minimum": 0.1, "unit": "mm"},
          "shape": {
            "type": "string", "title": "Shape", "default": "teardrop",
            "oneOf": [
              {"const": "teardrop", "title": "Teardrop (pointed top)", "description": "For screw holes: nothing prints into the air."},
              {"const": "truncated", "title": "Flat-topped teardrop", "description": "For shafts and bearings: the point is cut off just above the circle."}
            ]
          },
          "flat_top": {
            "type": "number", "title": "Flat top above the circle", "default": 0.3, "minimum": 0, "unit": "mm",
            "description": "How far above the round hole the flat top lies; 0.2 to 0.4 mm suits most printers.",
            "x-solidcraft-visible-when": {"field": "shape", "eq": "truncated"}
          },
          "flat_bottom": {
            "type": "boolean", "title": "Flat bottom", "default": false,
            "description": "Also widen the bottom of the hole a little: lines at the overhang angle down to a flat bottom just below the circle, so the hole keeps its size where the printer squashes its lowest layers."
          },
          "bottom_gap": {
            "type": "number", "title": "Flat bottom below the circle", "default": 0.3, "minimum": 0, "unit": "mm",
            "description": "How far below the round hole the flat bottom lies; about one layer height (0.2 to 0.3 mm), twice that for layers of 0.1 mm.",
            "x-solidcraft-visible-when": {"field": "flat_bottom", "eq": true}
          },
          "extent": {
            "type": "string", "title": "Extent", "default": "next",
            "oneOf": [
              {"const": "next", "title": "Up to the next face", "description": "Through the wall the hole starts in, and no further. A converted hole keeps its length."},
              {"const": "all", "title": "Through all", "description": "Through everything behind the face, every wall. A converted hole goes on through everything along its axis."},
              {"const": "depth", "title": "Depth", "description": "A blind hole of the depth given. A converted hole is measured from its outer end, and never gets shorter."}
            ]
          },
          "depth": {
            "type": "number", "title": "Depth", "default": 10, "minimum": 0.01, "unit": "mm",
            "x-solidcraft-visible-when": {"field": "extent", "eq": "depth"}
          },
          "angle": {
            "type": "number", "title": "Overhang angle", "default": 45, "minimum": 20, "maximum": 70, "unit": "deg",
            "description": "The angle of the pointed top from horizontal; 45 degrees prints on almost every printer."
          },
          "up": {
            "type": "string", "title": "Print direction (up)", "default": "+Z",
            "oneOf": [
              {"const": "+Z", "title": "+Z"},
              {"const": "-Z", "title": "-Z"},
              {"const": "+Y", "title": "+Y"},
              {"const": "-Y", "title": "-Y"},
              {"const": "+X", "title": "+X"},
              {"const": "-X", "title": "-X"}
            ]
          }
        }
      },
      "slots": [{"kind": "ribbon", "name": "Model"}]
    }],
    "limits": {"fuel": 1000000000, "memory_mib": 32, "deadline_ms": 5000}
  }
}


=== examples/community/teardrop-holes/source/solidcraft-workshop.json ===

{
  "schema": 1,
  "id": "teardrop-holes",
  "name": "Teardrop Holes",
  "kind": "plugin",
  "version": "1.1.0",
  "licence": "MIT",
  "min_app_version": "0.53.0",
  "summary": "Horizontal holes that print without support: new teardrop holes, or existing round holes turned into teardrops.",
  "description": "README.md",
  "category": "mechanical",
  "tags": ["3d-printing", "holes", "teardrop", "overhang", "support-free"],
  "permissions": [
    "commands:inspect",
    "commands:model",
    "commands:sketch",
    "commands:solid"
  ],
  "files": [
    {"asset": "teardrop-holes-1.1.0.zip", "role": "package"},
    {"path": "docs/shapes.png", "role": "image"},
    {"path": "docs/shapes-iso.png", "role": "image"},
    {"path": "docs/convert-through-hole.png", "role": "image"}
  ]
}


=== examples/community/teardrop-holes/source/src/Cargo.toml ===

[package]
name = "teardrop-holes-src"
version = "0.1.0"
edition = "2024"

# A crate of its own, not part of any workspace around it.
[workspace]

[dependencies]
serde_json = "1"
wit-bindgen = "0.63"

[lib]
crate-type = ["cdylib"]

[profile.release]
opt-level = "s"
lto = true
strip = true


=== examples/community/teardrop-holes/source/.gitignore ===

src/target/
__pycache__/
*.zip


=== examples/community/teardrop-holes/source/src/src/lib.rs ===

//! Teardrop Holes: cuts horizontal holes whose top runs up to a point (or a flat top) at the
//! overhang angle, so an FDM printer never bridges the top of a round hole.

wit_bindgen::generate!({ path: "wit", world: "command-dialog-plugin" });

use craft::plugin::commands;
use craft::plugin::types::{FieldFailure, PluginError};
use exports::craft::plugin::entry::Guest;
use serde_json::{Value, json};

type V3 = [f64; 3];

struct Plugin;

impl exports::craft::plugin::dialog_provider::Guest for Plugin {
    /// While the dialog is open: show the diameter of the picked holes in the Diameter field.
    fn update_fields(_entry: String, values: String) -> Result<String, PluginError> {
        let values: Value = serde_json::from_str(&values).map_err(|e| invalid("values", e))?;
        let values = if values.get("faces").is_none() && values.get("values").is_some() { &values["values"] } else { &values };
        let mut diameters: Vec<f64> = Vec::new();
        let mut faces_of: Vec<(String, Value)> = Vec::new();
        for pick in values["faces"].as_array().into_iter().flatten() {
            let (Some(body), Some(index)) = (pick["body"].as_str(), pick["index"].as_u64()) else { continue };
            if !faces_of.iter().any(|(b, _)| b == body) {
                faces_of.push((body.to_string(), run("model.faces", json!({"body": body}))?));
            }
            let Some((_, faces)) = faces_of.iter().find(|(b, _)| b == body) else { continue };
            let face = faces["faces"].as_array().and_then(|f| f.iter().find(|f| f["index"].as_u64() == Some(index)));
            if let Some(r) = face.filter(|f| f["surface_type"] == "cylinder").and_then(|f| f["cylinder"]["radius"].as_f64()) {
                let d = (2.0 * r * 1000.0).round() / 1000.0;
                if !diameters.contains(&d) {
                    diameters.push(d);
                }
            }
        }
        let patch = match diameters.as_slice() {
            [] => json!({}),
            [d] => json!({"diameter": {"value": d, "hint": format!("Ø{} mm, from the picked hole; converted holes keep their own size", mm(*d))}}),
            many => {
                let list: Vec<String> = many.iter().map(|d| format!("Ø{}", mm(*d))).collect();
                json!({"diameter": {"hint": format!("Picked holes: {} mm; each keeps its own size", list.join(", "))}})
            }
        };
        Ok(patch.to_string())
    }
}

/// A length for a hint: no trailing zeros.
fn mm(v: f64) -> String {
    let s = format!("{v:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

impl Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let params: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        match entry.as_str() {
            "teardrop" => teardrop(&params),
            _ => Err(invalid("entry", format!("no entry `{entry}`"))),
        }
    }
}

/// The profile in the sketch plane (x across, y up), centred on the hole axis: arcs and
/// polylines that join end to end into one closed outline.
struct Profile {
    radius: f64,
    angle_deg: f64,
    /// Start, end and a point between them of each round part.
    arcs: Vec<([f64; 2], [f64; 2], [f64; 2])>,
    /// The straight parts, each from one arc's end to the next arc's start.
    lines: Vec<Poly>,
}

/// A run of lines between two arcs: slanted lines at the overhang angle, tangent to the arcs, and
/// between them either a point or a horizontal flat.
struct Poly {
    points: Vec<[f64; 2]>,
    /// The arcs (indices into `arcs`) its first and its last line touch.
    first_arc: usize,
    last_arc: usize,
    /// The flat's distance from the hole's axis, when it has one.
    flat: Option<f64>,
}

/// `flat_top`: None for a pointed top, else the flat top's height above the circle.
/// `flat_bottom`: None for a round bottom, else a flat bottom that far below the circle, reached by
/// lines at the overhang angle (the mirror of the flat top), so the hole keeps its height where the
/// printer flattens its lowest layers.
fn profile(radius: f64, angle_deg: f64, flat_top: Option<f64>, flat_bottom: Option<f64>) -> Profile {
    let t = angle_deg.to_radians();
    // Where the overhang lines touch the circle, and where they meet above it.
    let (tx, ty) = (radius * t.sin(), radius * t.cos());
    let apex = radius / t.cos();
    // The corner points between the tangent points above (or below, for `sign` -1), from right to
    // left, and the flat's height when there is one.
    let cap = |gap: Option<f64>, sign: f64| -> (Vec<[f64; 2]>, Option<f64>) {
        match gap {
            Some(gap) if radius + gap < apex => {
                let y = radius + gap;
                let x = (apex - y) / t.tan();
                (vec![[x, sign * y], [-x, sign * y]], Some(y))
            }
            _ => (vec![[0.0, sign * apex]], None),
        }
    };
    let right = [tx, ty];
    let left = [-tx, ty];
    let (corners, flat) = cap(flat_top, 1.0);
    let mut top = vec![right];
    top.extend(corners);
    top.push(left);
    let (arcs, lines) = match flat_bottom {
        None => (vec![(left, right, [0.0, -radius])], vec![Poly { points: top, first_arc: 0, last_arc: 0, flat }]),
        Some(_) => {
            let (low_left, low_right) = ([-tx, -ty], [tx, -ty]);
            let (corners, low_flat) = cap(flat_bottom, -1.0);
            let mut bottom = vec![low_left];
            bottom.extend(corners.into_iter().rev());
            bottom.push(low_right);
            (
                vec![(left, low_left, [-radius, 0.0]), (low_right, right, [radius, 0.0])],
                vec![
                    Poly { points: bottom, first_arc: 0, last_arc: 1, flat: low_flat },
                    Poly { points: top, first_arc: 1, last_arc: 0, flat },
                ],
            )
        }
    };
    Profile { radius, angle_deg, arcs, lines }
}

fn teardrop(p: &Value) -> Result<String, PluginError> {
    let faces = p["faces"].as_array().filter(|f| !f.is_empty()).ok_or_else(|| invalid("faces", "pick at least one point on a face"))?;
    let diameter = number(p, "diameter", 5.0)?;
    if diameter <= 0.0 {
        return Err(invalid("diameter", "the diameter must be greater than 0"));
    }
    let angle = number(p, "angle", 45.0)?;
    if !(20.0..=70.0).contains(&angle) {
        return Err(invalid("angle", "the overhang angle must be between 20 and 70 degrees"));
    }
    let flat_top = match p["shape"].as_str().unwrap_or("teardrop") {
        "teardrop" => None,
        "truncated" => {
            let gap = number(p, "flat_top", 0.3)?;
            if gap < 0.0 {
                return Err(invalid("flat_top", "the flat top cannot lie inside the circle"));
            }
            Some(gap)
        }
        other => return Err(invalid("shape", format!("unknown shape `{other}`"))),
    };
    let flat_bottom = match &p["flat_bottom"] {
        Value::Null | Value::Bool(false) => None,
        Value::Bool(true) => {
            let gap = number(p, "bottom_gap", 0.3)?;
            if gap < 0.0 {
                return Err(invalid("bottom_gap", "the flat bottom cannot lie inside the circle"));
            }
            Some(gap)
        }
        _ => return Err(invalid("flat_bottom", "expected true or false")),
    };
    let extent = match p["extent"].as_str().unwrap_or("next") {
        "next" => Extent::Next,
        "all" => Extent::All,
        "depth" => {
            let d = number(p, "depth", 10.0)?;
            if d <= 0.0 {
                return Err(invalid("depth", "the depth must be greater than 0"));
            }
            Extent::Depth(d)
        }
        other => return Err(invalid("extent", format!("unknown extent `{other}`"))),
    };
    let up = up_axis(p["up"].as_str().unwrap_or("+Z"))?;
    let shape = profile(diameter / 2.0, angle, flat_top, flat_bottom);

    // Every pick names its face by index, and each cut renumbers the faces, so all picks are read
    // before the first cut. What a cut needs of a face (its plane or its axis) stays where it is.
    let mut picks = Vec::new();
    for (i, face) in faces.iter().enumerate() {
        let field = format!("faces[{i}]");
        let body = face["body"].as_str().ok_or_else(|| invalid(&field, "pick a face of a body"))?;
        let point = vec3(&face["point"]).ok_or_else(|| invalid(&field, "the pick has no point on the face"))?;
        let picked = picked_face(body, face, point, &field)?;
        picks.push((field, body.to_string(), point, picked));
    }
    let mut made = Vec::new();
    let mut through: Vec<(V3, V3, f64)> = Vec::new();
    for (field, body, point, picked) in picks {
        let body = body.as_str();
        match picked["surface_type"].as_str() {
            Some("plane") => {
                // A new hole straight into the face, through the material behind it. The viewport's
                // pick point lies on the drawn mesh, so it is put back onto the exact plane.
                let normal = vec3(&picked["plane_normal"]).map(unit).ok_or_else(|| invalid(&field, "the face has no normal"))?;
                let on_plane = vec3(&picked["centroid"]).ok_or_else(|| invalid(&field, "the face has no centroid"))?;
                let off = dot(sub(point, on_plane), normal);
                if off.abs() > 0.5 {
                    return Err(invalid(&field, format!("{point:?} is {off:.3} mm off the picked face")));
                }
                let point = sub(point, scale(normal, off));
                let axis = scale(normal, -1.0);
                let (x, y) = sketch_axes(axis, up, &field)?;
                let end = match extent {
                    Extent::Next => End::To(exit_point(body, point, axis, &field)?),
                    Extent::All => End::All,
                    Extent::Depth(d) => End::Distance(d),
                };
                let mut hole = cut(body, point, x, y, &shape, end)?;
                hole["diameter"] = json!(diameter);
                hole["kind"] = json!("new");
                made.push(hole);
            }
            Some("cylinder") => {
                // Through all along an axis cuts every wall on it: a second wall of the same hole is done already.
                let line = axis_line(&picked);
                if matches!(extent, Extent::All) && line.is_some_and(|l| through.iter().any(|t| same_line(t, &l))) {
                    made.push(json!({"kind": "covered", "note": "this wall lies on the axis of a hole already cut through all"}));
                    continue;
                }
                made.push(convert(body, &picked, angle, flat_top, flat_bottom, up, extent, &field)?);
                if let (Extent::All, Some(l)) = (extent, line) {
                    through.push(l);
                }
            }
            other => {
                return Err(invalid(
                    &field,
                    format!("pick a flat face for a new hole, or the wall of a round hole to convert it (this face is {})", other.unwrap_or("of no known type")),
                ));
            }
        }
    }
    // Every sketch ends with no degree of freedom left (a wall already cut through all made none).
    let fully_defined = made.iter().all(|f| f.get("dof").is_none_or(|d| d == 0));
    Ok(json!({"holes": made.len(), "diameter": diameter, "fully_defined": fully_defined, "features": made}).to_string())
}

/// Turn the round hole whose wall is `wall` (an entry of `model.faces`) into a teardrop of the same
/// diameter and length: the circle stays, the cut adds the pointed top.
#[allow(clippy::too_many_arguments)]
fn convert(body: &str, wall: &Value, angle: f64, flat_top: Option<f64>, flat_bottom: Option<f64>, up: V3, extent: Extent, field: &str) -> Result<Value, PluginError> {
    let cylinder = &wall["cylinder"];
    let radius = cylinder["radius"].as_f64().filter(|r| *r > 0.0).ok_or_else(|| invalid(field, "the hole's radius is unknown"))?;
    let axis = vec3(&cylinder["axis"]).map(unit).ok_or_else(|| invalid(field, "the hole's axis is unknown"))?;
    let origin = vec3(&cylinder["origin"]).ok_or_else(|| invalid(field, "the hole's axis is unknown"))?;
    let centroid = vec3(&wall["centroid"]).ok_or_else(|| invalid(field, "the hole's wall has no centroid"))?;
    let area = wall["area"].as_f64().ok_or_else(|| invalid(field, "the hole's wall has no area"))?;
    // A whole round wall has its centroid on the axis, halfway along, and an area of
    // 2 pi r times its length. A wall cut open by another feature has neither.
    let off_axis = sub(sub(centroid, origin), scale(axis, dot(sub(centroid, origin), axis)));
    if norm(off_axis) > 1e-6 * radius.max(1.0) {
        return Err(invalid(field, "this round wall is not a whole circle (another feature cuts into it), so it cannot be converted"));
    }
    let length = area / (2.0 * std::f64::consts::PI * radius);
    // A hole has air on its axis; a boss or a round bar has material there.
    let probe = run("inspect.classify_points", json!({"body": body, "points": [centroid]}))?;
    if probe["results"][0]["class"] != "outside" {
        return Err(invalid(field, "this round face is the outside of a boss or bar, not the wall of a hole"));
    }
    let shape = profile(radius, angle, flat_top, flat_bottom);
    let (start, axis, end) = match extent {
        // The hole as long as it is.
        Extent::Next => (sub(centroid, scale(axis, length / 2.0)), axis, End::Distance(length)),
        // Along the hole's axis through everything, both ways from the middle of the hole.
        Extent::All => (centroid, axis, End::Both),
        // From the hole's outer end (the one farther from the body's middle) inwards, at least
        // as deep as the hole is.
        Extent::Depth(depth) => {
            let measured = run("inspect.measure", json!({"bodies": [body]}))?;
            let bbox = &measured["bodies"][0]["bbox"];
            let middle = match (vec3(&bbox["min"]), vec3(&bbox["max"])) {
                (Some(lo), Some(hi)) => scale([lo[0] + hi[0], lo[1] + hi[1], lo[2] + hi[2]], 0.5),
                _ => return Err(invalid(field, format!("{body} has no bounding box"))),
            };
            let a = sub(centroid, scale(axis, length / 2.0));
            let b = sub(centroid, scale(axis, -length / 2.0));
            let (entry, inwards) = if norm(sub(a, middle)) >= norm(sub(b, middle)) { (a, axis) } else { (b, scale(axis, -1.0)) };
            (entry, inwards, End::Distance(depth.max(length)))
        }
    };
    let (x, y) = sketch_axes(axis, up, field)?;
    let mut hole = cut(body, start, x, y, &shape, end)?;
    hole["diameter"] = json!(2.0 * radius);
    hole["length"] = json!(length);
    hole["kind"] = json!("converted");
    Ok(hole)
}

/// A round wall's axis as (a point on it, its unit direction, its radius).
fn axis_line(wall: &Value) -> Option<(V3, V3, f64)> {
    let c = &wall["cylinder"];
    Some((vec3(&c["origin"])?, unit(vec3(&c["axis"])?), c["radius"].as_f64()?))
}

/// Whether two round walls lie on one axis with one radius.
fn same_line(a: &(V3, V3, f64), b: &(V3, V3, f64)) -> bool {
    let parallel = norm(cross(a.1, b.1)) < 1e-9;
    let rel = sub(b.0, a.0);
    let apart = norm(sub(rel, scale(a.1, dot(rel, a.1))));
    parallel && apart < 1e-6 && (a.2 - b.2).abs() < 1e-6
}

/// The sketch's x and y axes for a hole along `axis`: y is "up" seen along the hole, and
/// x × y = `axis`, so the sketch's normal and the cut run along the hole.
fn sketch_axes(axis: V3, up: V3, field: &str) -> Result<(V3, V3), PluginError> {
    let y = sub(up, scale(axis, dot(up, axis)));
    if norm(y) < 0.05 {
        return Err(invalid(field, "this hole would point straight up or down; a round hole prints fine there, so no teardrop is needed"));
    }
    let y = unit(y);
    Ok((cross(y, axis), y))
}

/// The picked face, as `model.faces` describes it. A viewport pick names the face by its index; its
/// point lies on the drawn mesh, a little off a curved face, so the index decides. A pick without an
/// index (from a script) is found by its point, which must then lie on the exact face.
fn picked_face(body: &str, pick: &Value, point: V3, field: &str) -> Result<Value, PluginError> {
    let reply = run("model.faces", json!({"body": body}))?;
    let faces = reply["faces"].as_array().ok_or_else(|| PluginError::Trap("model.faces gave no faces".into()))?;
    let found = match pick["index"].as_u64() {
        Some(index) => faces.iter().find(|f| f["index"].as_u64() == Some(index)),
        None => {
            let name = face_at(body, point, field)?;
            faces.iter().find(|f| f["name"] == name.as_str())
        }
    };
    let face = found.cloned().ok_or_else(|| invalid(field, format!("{body} has no such face any more; pick it again")))?;
    // A stale index (the model changed since the pick) names another face: the point tells.
    if let (Some("cylinder"), Some(axis), Some(origin), Some(radius)) = (
        face["surface_type"].as_str(),
        vec3(&face["cylinder"]["axis"]).map(unit),
        vec3(&face["cylinder"]["origin"]),
        face["cylinder"]["radius"].as_f64(),
    ) {
        let rel = sub(point, origin);
        let from_axis = norm(sub(rel, scale(axis, dot(rel, axis))));
        if (from_axis - radius).abs() > 0.5_f64.max(0.2 * radius) {
            return Err(invalid(field, "the picked point is not on this round face; pick it again"));
        }
    }
    Ok(face)
}

/// Sketch the profile on the face at `origin` and cut it into `body`; returns the cut's reply.
fn cut(body: &str, origin: V3, x: V3, y: V3, shape: &Profile, end: End) -> Result<Value, PluginError> {
    let sketch = run("sketch.create", json!({"plane": {"origin": origin, "x_dir": x, "y_dir": y}}))?;
    let id = sketch["sketch"].clone();
    let mut arcs = Vec::new();
    for (arc_start, arc_end, arc_through) in &shape.arcs {
        let reply = run("sketch.arc.three_point", json!({"start": arc_start, "end": arc_end, "through": arc_through}))?;
        arcs.push(first_curve(&reply, "sketch.arc.three_point")?);
    }
    let mut polys = Vec::new();
    for poly in &shape.lines {
        let reply = run("sketch.line", json!({"points": poly.points}))?;
        let lines: Vec<String> = reply["curves"].as_array().into_iter().flatten().filter_map(|c| c.as_str().map(String::from)).collect();
        if lines.len() + 1 != poly.points.len() {
            return Err(PluginError::Trap(format!("sketch.line made {} lines for {} points", lines.len(), poly.points.len())));
        }
        polys.push(lines);
    }
    // Fully defined: the arcs' centre sits on the sketch origin (the sketch ties a centre drawn
    // there to it), their diameter is the hole's, each slanted line is tangent to its arc at the
    // overhang angle, and a flat is horizontal at its distance from the axis.
    run("sketch.dimension", json!({"entities": [arcs[0]], "type": "diameter", "value": 2.0 * shape.radius}))?;
    for other in &arcs[1..] {
        run("sketch.constraint.equal", json!({"a": arcs[0], "b": other}))?;
    }
    for (poly, lines) in shape.lines.iter().zip(&polys) {
        let (first, last) = (&lines[0], &lines[lines.len() - 1]);
        run("sketch.constraint.tangent", json!({"a": first, "b": arcs[poly.first_arc]}))?;
        run("sketch.constraint.tangent", json!({"a": last, "b": arcs[poly.last_arc]}))?;
        for line in [first, last] {
            run("sketch.dimension", json!({"entities": [line, "x"], "type": "angle", "value": shape.angle_deg}))?;
        }
        if let (Some(height), [_, flat, _]) = (poly.flat, lines.as_slice()) {
            run("sketch.constraint.horizontal", json!({"line": flat}))?;
            run("sketch.dimension", json!({"entities": [format!("{}.center", arcs[0]), flat], "type": "distance", "value": height}))?;
        }
    }
    let solved = run("sketch.solve", json!({}))?;
    let dof = solved["dof"].as_i64().unwrap_or(-1);
    run("sketch.finish", json!({}))?;
    let mut extrude = json!({"sketch": id, "operation": "cut", "targets": [body], "name": "Teardrop hole"});
    match end {
        End::Distance(d) => extrude["distance"] = json!(d),
        End::All => extrude["through_all"] = json!(true),
        End::Both => {
            extrude["through_all"] = json!(true);
            extrude["direction"] = json!("symmetric");
        }
        // To Object: the far side of the wall, carried on past its edges so the whole profile ends there.
        End::To(p) => {
            extrude["to"] = json!(p);
            extrude["extend_to_face"] = json!(true);
        }
    }
    let reply = run("solid.extrude", extrude)?;
    if reply["changed_bodies"].as_array().is_none_or(|b| b.is_empty()) {
        return Err(invalid("faces", format!("the hole at {origin:?} cuts nothing from {body} (is it a teardrop already?)")));
    }
    Ok(json!({"sketch": id, "feature": reply["feature"], "dof": dof}))
}

/// The first curve a sketch command made.
fn first_curve(reply: &Value, command: &str) -> Result<String, PluginError> {
    reply["curves"][0].as_str().map(String::from).ok_or_else(|| PluginError::Trap(format!("{command} made no curve")))
}

/// How far a hole goes.
#[derive(Clone, Copy)]
enum Extent {
    /// Through the wall it starts in, up to the first face where it leaves the material.
    Next,
    All,
    Depth(f64),
}

enum End {
    To(V3),
    All,
    /// Through everything on both sides of the sketch.
    Both,
    Distance(f64),
}

/// Points per classification call (the command takes at most 256).
const SAMPLES: usize = 256;

/// Where the line from `start` along `axis` first leaves `body`'s material: a point on that face.
///
/// It walks the line in windows of `SAMPLES` points, the first 0.02 mm apart, each next window with
/// twice the spacing, so a thin wall is found exactly and a thick one in a few calls; then it narrows
/// the step between the last point in the material and the first one outside it. A gap in the
/// material narrower than the spacing at that depth can be stepped over.
fn exit_point(body: &str, start: V3, axis: V3, field: &str) -> Result<V3, PluginError> {
    let measured = run("inspect.measure", json!({"bodies": [body]}))?;
    let bbox = &measured["bodies"][0]["bbox"];
    let (lo, hi) = (vec3(&bbox["min"]), vec3(&bbox["max"]));
    let reach = match (lo, hi) {
        (Some(lo), Some(hi)) => norm(sub(hi, lo)) + 1.0,
        _ => return Err(invalid(field, format!("{body} has no bounding box"))),
    };
    let at = |s: f64| [start[0] + axis[0] * s, start[1] + axis[1] * s, start[2] + axis[2] * s];
    // The first distance of `distances` that lies outside the material, with the one before it.
    let first_outside = |distances: &[f64]| -> Result<Option<usize>, PluginError> {
        let points: Vec<V3> = distances.iter().map(|&s| at(s)).collect();
        let reply = run("inspect.classify_points", json!({"body": body, "points": points}))?;
        let results = reply["results"].as_array().ok_or_else(|| PluginError::Trap("inspect.classify_points gave no results".into()))?;
        Ok(results.iter().position(|r| r["class"] == "outside"))
    };
    let (mut from, mut step) = (0.0_f64, 0.02_f64);
    while from < reach {
        let distances: Vec<f64> = (1..=SAMPLES).map(|k| from + step * k as f64).collect();
        if let Some(k) = first_outside(&distances)? {
            let (mut inside, mut outside) = (if k == 0 { from } else { distances[k - 1] }, distances[k]);
            if from == 0.0 && k == 0 {
                return Err(invalid(field, "there is no material behind this point to drill into"));
            }
            while outside - inside > 1e-7 {
                let width = (outside - inside) / (SAMPLES + 1) as f64;
                let finer: Vec<f64> = (1..=SAMPLES).map(|k| inside + width * k as f64).collect();
                match first_outside(&finer)? {
                    Some(j) => {
                        outside = finer[j];
                        if j > 0 {
                            inside = finer[j - 1];
                        }
                    }
                    None => inside = finer[SAMPLES - 1],
                }
            }
            return Ok(at((inside + outside) / 2.0));
        }
        from = distances[SAMPLES - 1];
        step *= 2.0;
    }
    Err(invalid(field, format!("the hole never leaves {body}")))
}

/// The name of `body`'s face at `point`.
fn face_at(body: &str, point: V3, field: &str) -> Result<String, PluginError> {
    let reply = run("inspect.classify_points", json!({"body": body, "points": [point]}))?;
    let hit = &reply["results"][0];
    if hit["class"] != "on" {
        return Err(invalid(field, format!("{point:?} is not on a face of {body}")));
    }
    let name = hit["face"].as_str().ok_or_else(|| invalid(field, "the face has no name"))?;
    Ok(name.to_string())
}

fn up_axis(name: &str) -> Result<V3, PluginError> {
    Ok(match name {
        "+Z" => [0.0, 0.0, 1.0],
        "-Z" => [0.0, 0.0, -1.0],
        "+Y" => [0.0, 1.0, 0.0],
        "-Y" => [0.0, -1.0, 0.0],
        "+X" => [1.0, 0.0, 0.0],
        "-X" => [-1.0, 0.0, 0.0],
        other => return Err(invalid("up", format!("unknown direction `{other}`"))),
    })
}

fn run(command: &str, args: Value) -> Result<Value, PluginError> {
    let reply = commands::run(command, &args.to_string())?;
    serde_json::from_str(&reply).map_err(|e| PluginError::Trap(format!("{command} replied with no JSON: {e}")))
}

fn number(p: &Value, key: &str, default: f64) -> Result<f64, PluginError> {
    match &p[key] {
        Value::Null => Ok(default),
        v => v.as_f64().filter(|n| n.is_finite()).ok_or_else(|| invalid(key, "expected a number")),
    }
}

fn vec3(v: &Value) -> Option<V3> {
    let a = v.as_array()?;
    match a.as_slice() {
        [x, y, z] => Some([x.as_f64()?, y.as_f64()?, z.as_f64()?]),
        _ => None,
    }
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}

fn unit(a: V3) -> V3 {
    scale(a, 1.0 / norm(a))
}

fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() })
}

export!(Plugin);


=== examples/community/teardrop-holes/source/src/expected.py ===

"""Expected volumes for the test cases, from the profile's geometry (not from a run).

Block: 40 x 20 x 20 mm = 16000 mm^3. A hole removes (profile area) x (depth).
Profile = circle + the part of the overhang triangle above the chord through the tangent points.
"""
import math


def area(r, angle_deg=45.0, flat_top=None, flat_bottom=None):
    """Profile area; a flat bottom adds the mirror image of a flat top's extra area below the circle."""
    a = _area(r, angle_deg, flat_top)
    if flat_bottom is not None:
        a += _area(r, angle_deg, flat_bottom) - math.pi * r * r
    return a


def _area(r, angle_deg=45.0, flat_top=None):
    t = math.radians(angle_deg)
    ty = r * math.cos(t)          # height of the tangent points
    half = r * math.sin(t)        # half the chord between them
    apex = r / math.cos(t)
    central = 2 * t               # the tangent points sit at 90 deg +- t, so the cap above the chord spans 2t
    cap = r * r / 2 * (central - math.sin(central))
    tri = half * (apex - ty)      # triangle chord-apex
    if flat_top is not None and r + flat_top < apex:
        y = r + flat_top
        x = (apex - y) / math.tan(t)
        tri -= x * (apex - y)     # remove the small triangle above the flat top
    return math.pi * r * r - cap + tri


BLOCK = 40 * 20 * 20
if __name__ == "__main__":
    a = area(2.5)
    print("teardrop d5 45 through 40:", a, BLOCK - a * 40)
    b = area(4.0, flat_top=0.3)
    print("truncated d8 0.3 depth 12:", b, BLOCK - b * 12)
    c = area(3.0, angle_deg=30)
    print("teardrop d6 30deg, two holes through 20 (+Y face):", c, BLOCK - 2 * c * 20)
    print("check r5 45:", area(5.0))


def centroid_y(r, angle_deg=45.0, flat_top=None, flat_bottom=None, n=200000):
    """Height of the profile's centroid above the hole axis, from a fine polygon."""
    t = math.radians(angle_deg)
    apex = r / math.cos(t)

    def arc(a0, a1):
        return [(r * math.cos(a0 + (a1 - a0) * i / n), r * math.sin(a0 + (a1 - a0) * i / n)) for i in range(n + 1)]

    def cap(gap, sign):            # from right to left above (sign 1), from left to right below (sign -1)
        if gap is not None and r + gap < apex:
            y = r + gap
            x = (apex - y) / math.tan(t)
            return [(sign * x, sign * y), (-sign * x, sign * y)]
        return [(0.0, sign * apex)]

    if flat_bottom is None:
        pts = arc(math.pi / 2 + t, math.pi / 2 - t + 2 * math.pi)   # left tangent point down round to the right one
    else:
        pts = arc(math.pi / 2 + t, 3 * math.pi / 2 - t) + cap(flat_bottom, -1) + arc(3 * math.pi / 2 + t, 5 * math.pi / 2 - t)
    pts += cap(flat_top, 1)
    a = cy = 0.0
    for (x0, y0), (x1, y1) in zip(pts, pts[1:] + pts[:1]):
        c = x0 * y1 - x1 * y0
        a += c
        cy += (y0 + y1) * c
    return cy / (3 * a)


def com_z(r, depth, holes=1, **kw):
    """Block centre z = 10; holes centred at z = 10."""
    removed = area(r, **kw) * depth * holes
    return (BLOCK * 10 - removed * (10 + centroid_y(r, **kw))) / (BLOCK - removed)


if __name__ == "__main__":
    print("com z case1:", com_z(2.5, 40))
    print("com z case2:", com_z(4.0, 12, flat_top=0.3))
    print("com z case3:", com_z(3.0, 20, holes=2, angle_deg=30))
    print("com z r5 proto:", com_z(5.0, 40))


=== examples/community/teardrop-holes/source/README.md ===

# Teardrop Holes for SolidCraft

Horizontal round holes print badly: the top of the circle is a near-flat overhang, so the printer
bridges it and the filament sags. A teardrop hole runs its top up to a point at the overhang angle
(45° by default), so nothing prints into the air. This plugin cuts such holes into a body, or turns
existing round holes into teardrops.

![Three teardrop holes: pointed at 45°, flat-topped, pointed at 60°](docs/shapes.png)

## Use

**Model › Plugins › Teardrop Holes**, then click where the holes go:

- **A flat side face:** a new hole goes straight into the face at the point you clicked.
- **The wall of an existing round hole:** the hole becomes a teardrop with the same diameter and
  axis. The Diameter field shows the picked hole's diameter.

You can pick several faces in one go, and mix new and existing holes. One run is one undo step;
each hole is a sketch and a cut named "Teardrop hole" in the timeline.

| Field | What it does |
|---|---|
| Diameter | Size of new holes; filled in from a picked hole |
| Shape | Pointed teardrop, or flat-topped |
| Flat top above the circle | Flat-topped shape only; 0.2 to 0.4 mm suits most printers |
| Flat bottom | Also widen the bottom: lines at the overhang angle down to a flat just below the circle |
| Flat bottom below the circle | With Flat bottom only; about one layer height, twice that for 0.1 mm layers |
| Extent | Up to the next face, Through all, or a Depth |
| Overhang angle | Slope of the top from horizontal, 20° to 70° |
| Print direction (up) | Which world axis points up on the print bed |

**Pointed or flat-topped?** Use the pointed teardrop for screw holes, where a thread only passes
through. For a shaft or a bearing that must be guided exactly, use the flat-topped shape: the point
is cut off just above the circle, which keeps the fit and saves height.

**Flat bottom** is for holes that must keep their size up and down: the printer squashes the
lowest layers of a hole a little, so its bottom comes out flat and the hole too low. The option
mirrors the flat top below the circle (same angle, a flat about one layer height below it), which
leaves room for that. A gap at least as big as the point's height gives a pointed bottom instead.

**Extent** for a new hole: *Up to the next face* cuts through the wall the hole starts in and stops
where it leaves the material, so a hole in one side of a hollow box does not go through the
opposite side. *Through all* cuts through every wall behind the face. *Depth* makes a blind hole.

For an existing hole, *Up to the next face* keeps its length, *Through all* carries the teardrop on
along its axis through everything (opening a teardrop hole in the opposite wall too), and *Depth* is
measured from the hole's outer end and never makes the hole shorter.

![An existing through hole turned into a teardrop](docs/convert-through-hole.png)

The plugin refuses a vertical hole (it prints fine round), the outside of a round boss or bar, and a
round wall that another feature cuts open.

## Install

In SolidCraft 0.53 or later: **File › Plugins… › Install from URL…** and paste
`MarkusReichart/solidcraft-teardrop-holes`, or download `teardrop-holes-<version>.zip` from the
latest release and use **Install plugin…**. The plugin asks for no folders, no network and no
command groups. SolidCraft offers new releases on the plugin's card.

## Build and test

The plugin is a Rust WebAssembly component built against SolidCraft's plugin interface
(`src/wit/plugin.wit`, `craft:plugin@0.2.0` from SolidCraft 0.53.0).

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-tools
cd src
cargo build --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/teardrop_holes_src.wasm -o ../teardrop-holes/teardrop-holes.wasm
cd ..
solidcraft-cli plugin check teardrop-holes
solidcraft-cli plugin test teardrop-holes --require-cases
```

The package for a release is a zip of `teardrop-holes/plugin.json` and
`teardrop-holes/teardrop-holes.wasm` at its top level, named `teardrop-holes-<version>.zip`.

`teardrop-holes/tests/` holds 25 cases on four test designs (a block, a hollow box, a hollow box
with holes and a boss). Each case checks the resulting volume, and some the centre of mass, against
values worked out from the profile's geometry in `src/expected.py`, not taken from a run.

## How it works

The profile is exact: a 270° arc (for 45°) below, two tangent lines at the overhang angle up to the
point, or a horizontal line for the flat top. It is sketched on a plane square to the hole's axis,
with the sketch's y axis set to "up" as seen along the hole, and cut with Extrude.

Each sketch is fully defined (no degree of freedom left): the arc's centre sits on the sketch
origin, a diameter dimension sizes it, each slanted line is tangent to the arc with an angle
dimension to the sketch's x axis, and a flat is horizontal with a distance dimension from the
centre. With a flat bottom, the two arcs are equal.

- *Up to the next face* walks the hole's axis with `inspect.classify_points` (0.02 mm steps at
  first, then coarser) until it leaves the material, narrows the exit to 1e-7 mm and extrudes to
  that face. A gap in the material narrower than the step at that depth can be stepped over.
- An existing hole's wall comes from `model.faces`: its axis and radius, and its length from the
  wall's area (2πr × length). All picked faces are read before the first cut, because each cut
  renumbers the faces.
- The dialog hook (`dialog@0.1`) fills in the Diameter field from the picked holes.

The dimensions hold the numbers from the dialog. You can edit them in the sketch afterwards: a
flat's distance is measured from the centre, so change it along with the diameter. For a converted
hole, run the plugin again rather than editing, since the original round hole stays as it was.

## Licence

MIT, see [LICENSE](LICENSE).


=== examples/community/teardrop-holes/source/teardrop-holes/tests/block.json ===

{
  "format": "solidcraft/76",
  "name": "block",
  "units": "mm",
  "params": [],
  "features": [
    {
      "id": 1,
      "name": "Box1",
      "suppressed": false,
      "body_names": [
        "Body1"
      ],
      "param_names": [
        "d1",
        "d2",
        "d3"
      ],
      "type": "box",
      "corner": [0.0, 0.0, 0.0],
      "length": "40",
      "width": "20",
      "height": "20",
      "operation": "new_body"
    }
  ],
  "next_id": 2,
  "reserved_body_names": [
    "Body1"
  ],
  "next_component_color_index": 0
}


=== examples/community/teardrop-holes/source/teardrop-holes/tests/teardrop-through.json ===

{
  "entry": "teardrop",
  "design": "block.json",
  "params": {
    "faces": [
      {
        "type": "face",
        "body": "Body1",
        "point": [
          0,
          10,
          10
        ]
      }
    ],
    "diameter": 5,
    "shape": "teardrop",
    "extent": "all",
    "angle": 45,
    "up": "+Z"
  },
  "expect": {
    "reply": {
      "result": {
        "holes": 1,
        "diameter": 5,
        "fully_defined": true
      }
    },
    "model": {
      "body_count": 1,
      "total": {
        "volume_mm3": 15160.951377451915
      },
      "bodies": [
        {
          "name": "Body1",
          "center_of_mass": [
            20,
            10,
            9.990283333207119
          ]
        }
      ]
    }
  }
}


=== examples/community/teardrop-holes/source/teardrop-holes/tests/vertical-refused.json ===

{
  "entry": "teardrop",
  "design": "block.json",
  "params": {
    "faces": [{"type": "face", "body": "Body1", "point": [20, 10, 20]}],
    "diameter": 5, "up": "+Z"
  },
  "expect": {
    "error": "invalid_input",
    "message": "straight up or down"
  }
}


=== examples/community/teardrop-holes/source/teardrop-holes/tests/convert-boss-refused.json ===

{
  "entry": "teardrop",
  "design": "holed.json",
  "params": {
    "faces": [
      {
        "type": "face",
        "body": "Body1",
        "point": [
          20,
          8,
          17
        ]
      }
    ],
    "shape": "teardrop",
    "angle": 45,
    "up": "+Z"
  },
  "expect": {
    "error": "invalid_input",
    "message": "boss"
  }
}


=== examples/community/teardrop-holes/source/teardrop-holes/tests/convert-all-both-walls-picked.json ===

{
  "entry": "teardrop",
  "design": "holed.json",
  "params": {
    "faces": [
      {
        "type": "face",
        "body": "Body1",
        "index": 11,
        "point": [
          1.5,
          20,
          17
        ]
      },
      {
        "type": "face",
        "body": "Body1",
        "index": 12,
        "point": [
          38.5,
          20,
          17
        ]
      }
    ],
    "shape": "teardrop",
    "extent": "all",
    "angle": 45,
    "up": "+Z"
  },
  "expect": {
    "reply": {
      "result": {
        "holes": 2,
        "features": [
          {
            "kind": "converted",
            "diameter": 6
          },
          {
            "kind": "covered"
          }
        ],
        "fully_defined": true
      }
    },
    "model": {
      "body_count": 1,
      "total": {
        "volume_mm3": 21228.977871437823
      }
    }
  }
}


=== examples/community/teardrop-holes/source/teardrop-holes/tests/new-hole-mesh-pick.json ===

{
  "entry": "teardrop",
  "design": "hollow.json",
  "params": {
    "faces": [
      {
        "type": "face",
        "body": "Body1",
        "index": 2,
        "point": [
          0.01,
          20,
          20
        ]
      }
    ],
    "diameter": 10,
    "shape": "teardrop",
    "extent": "next",
    "angle": 45,
    "up": "+Z"
  },
  "expect": {
    "reply": {
      "result": {
        "holes": 1,
        "fully_defined": true
      }
    },
    "model": {
      "body_count": 1,
      "total": {
        "volume_mm3": 20976.285413235575
      }
    }
  }
}


=== examples/community/teardrop-holes/source/teardrop-holes/tests/diameter-from-picked-hole.json ===

{
  "entry": "teardrop",
  "design": "holed.json",
  "params": {
    "faces": [
      {
        "type": "face",
        "body": "Body1",
        "index": 11,
        "point": [
          1.5,
          20,
          17
        ]
      },
      {
        "type": "face",
        "body": "Body1",
        "index": 3,
        "point": [
          30,
          0,
          30
        ]
      }
    ],
    "shape": "teardrop",
    "extent": "next",
    "angle": 45,
    "up": "+Z"
  },
  "expect": {
    "reply": {
      "result": {
        "holes": 2,
        "diameter": 6,
        "fully_defined": true
      }
    },
    "model": {
      "body_count": 1,
      "total": {
        "volume_mm3": 21144.1548697909
      }
    }
  }
}
