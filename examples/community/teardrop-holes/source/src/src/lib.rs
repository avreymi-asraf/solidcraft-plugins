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
