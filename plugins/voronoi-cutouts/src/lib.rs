//! Voronoi Cutouts: organic lightening holes. `panel` makes a new plate with the pattern cut
//! through it; `cut` cuts the pattern into a flat face you pick. The dialog hook previews how many
//! holes the settings give and how much material they take away, before anything is built.

wit_bindgen::generate!({ path: "wit", world: "command-dialog-plugin" });

mod voronoi;

use craft::plugin::commands;
use craft::plugin::types::{FieldFailure, PluginError};
use serde_json::{Value, json};
use voronoi::{Hole, Pattern};

type V3 = [f64; 3];

/// `sketch.fillet` takes at most this many corners per call.
const FILLET_BATCH: usize = 500;
/// The most cells a pattern may have: each hole is one `sketch.line` call, and a run may make
/// 256 host calls under the app's default ceiling.
const MAX_CELLS: usize = 200;
/// What the dialog hook computes exactly: cells × (relaxation passes + 1).
const HOOK_CELL_PASSES: usize = 300;
/// Why a pattern has no holes, and what to change.
const NO_HOLE: &str = "no hole fits: make the plate larger, or the wall or corner rounding smaller";

struct Plugin;

impl exports::craft::plugin::entry::Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let params: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        let reply = match entry.as_str() {
            "panel" => panel(&params)?,
            "cut" => cut(&params)?,
            _ => return Err(invalid("entry", format!("no entry `{entry}`"))),
        };
        Ok(reply.to_string())
    }
}

impl exports::craft::plugin::dialog_provider::Guest for Plugin {
    /// While the dialog is open: under Cells, how many holes the settings give and how much of the
    /// area they open. Pure arithmetic, no commands, so it stays well inside the hook's budget.
    fn update_fields(entry: String, values: String) -> Result<String, PluginError> {
        let values: Value = serde_json::from_str(&values).map_err(|e| invalid("values", e))?;
        let values = if values.get("values").is_some_and(Value::is_object) { &values["values"] } else { &values };
        // The preview goes under Cells; a value it can't use gets its reason under its own field.
        let (field, hint) = match preview(&entry, values) {
            Ok(text) => ("cells".to_string(), text),
            Err(PluginError::InvalidInput(f)) => (f.field, f.reason),
            Err(_) => return Ok("{}".into()),
        };
        Ok(json!({field: {"hint": hint}}).to_string())
    }
}

/// The hint text for the current dialog values.
fn preview(entry: &str, v: &Value) -> Result<String, PluginError> {
    let (pattern, whole) = match entry {
        "panel" => {
            let plate = plate_size(v)?;
            let whole = plate.0 * plate.1;
            (pattern(v, plate.0 - 2.0 * plate.3, plate.1 - 2.0 * plate.3)?, whole)
        }
        _ => {
            let p = pattern(v, number(v, "width", 60.0)?, number(v, "height", 40.0)?)?;
            let whole = p.width * p.height;
            (p, whole)
        }
    };
    // The hook may burn at most 10 million instructions, about 300 cells × relaxation passes.
    // Past that the preview relaxes less, and says it is an estimate.
    let mut pattern = pattern;
    let full = pattern.relax;
    pattern.relax = pattern.relax.min((HOOK_CELL_PASSES / pattern.cells).saturating_sub(1));
    let about = if pattern.relax < full { "about " } else { "" };
    let holes = voronoi::holes(&pattern);
    if holes.is_empty() {
        return Err(invalid("cells", NO_HOLE));
    }
    let open: f64 = holes.iter().map(|h| h.area).sum();
    let of = if entry == "panel" { "plate" } else { "window" };
    let count = match holes.len() {
        1 => "1 hole".to_string(),
        n => format!("{n} holes"),
    };
    Ok(format!("{about}{count}, {about}{:.0} % of the {of} open", 100.0 * open / whole))
}

/// A new plate, `width` × `height` × `thickness`, centred on the origin of the XY plane, with the
/// pattern cut through it inside a solid border.
fn panel(v: &Value) -> Result<Value, PluginError> {
    let (width, height, thickness, border) = plate_size(v)?;
    let pattern = pattern(v, width - 2.0 * border, height - 2.0 * border)?;
    let holes = voronoi::holes(&pattern);
    // A plate with no holes is not what was asked for: say why instead of making it.
    if holes.is_empty() {
        return Err(invalid("cells", NO_HOLE));
    }

    let outline = run("sketch.create", json!({"plane": "XY"}))?;
    // No names for the sketches, features or body: SolidCraft refuses a feature name the design
    // already has, so a second panel (or the dialog's preview beside an earlier one) would fail.
    let (hw, hh) = (width / 2.0, height / 2.0);
    run("sketch.line", json!({"points": [[-hw, -hh], [hw, -hh], [hw, hh], [-hw, hh]], "closed": true}))?;
    run("sketch.finish", json!({}))?;
    let plate = run(
        "solid.extrude",
        json!({"sketch": outline["sketch"], "distance": thickness}),
    )?;
    let body = plate["created_bodies"][0]
        .as_str()
        .ok_or_else(|| PluginError::Trap(format!("solid.extrude made no body: {plate}")))?
        .to_string();

    let open: f64 = holes.iter().map(|h| h.area).sum();
    let sketch = sketch_holes(json!("XY"), &holes, pattern.rounding)?;
    run("solid.extrude", json!({"sketch": sketch, "operation": "cut", "targets": [body], "through_all": true}))?;
    Ok(json!({
        "body": body,
        "holes": holes.len(),
        "open_area_mm2": round3(open),
        "open_percent": round3(100.0 * open / (width * height)),
        "volume_mm3": round3((width * height - open) * thickness),
    }))
}

/// The pattern in a window centred on the picked point of a flat face, cut into the face's body
/// through all of it or to a depth.
fn cut(v: &Value) -> Result<Value, PluginError> {
    let pick = v["face"].as_array().and_then(|a| a.first()).ok_or_else(|| invalid("face", "pick a flat face"))?;
    let body = pick["body"].as_str().ok_or_else(|| invalid("face", "pick a face of a body"))?;
    // A face picked in the viewport has a point; one picked from the tree may have only its index.
    let point = vec3(&pick["point"]);
    if point.is_none() && pick["index"].as_u64().is_none() {
        return Err(invalid("face", "pick a flat face"));
    }
    let pattern = pattern(v, number(v, "width", 60.0)?, number(v, "height", 40.0)?)?;
    let through = match v["extent"].as_str().unwrap_or("all") {
        "all" => None,
        "depth" => Some(positive(v, "depth", 3.0)?),
        other => return Err(invalid("extent", format!("unknown extent `{other}`"))),
    };

    // The face's plane, from the body's own description of its faces. The viewport's pick point
    // lies on the drawn mesh, so it is put back onto the exact plane.
    let faces = run("model.faces", json!({"body": body}))?;
    let face = faces["faces"]
        .as_array()
        .and_then(|all| match pick["index"].as_u64() {
            Some(index) => all.iter().find(|f| f["index"].as_u64() == Some(index)),
            None => all.iter().filter(|f| !f["plane_normal"].is_null()).min_by(|a, b| {
                let p = point.unwrap_or_default();
                off_plane(a, p).abs().total_cmp(&off_plane(b, p).abs())
            }),
        })
        .ok_or_else(|| invalid("face", format!("{body} has no such face any more; pick it again")))?;
    let normal = vec3(&face["plane_normal"]).map(unit).ok_or_else(|| invalid("face", "pick a flat face"))?;
    // With no point, the pattern goes in the middle of the face.
    let point = point.or_else(|| vec3(&face["centroid"])).ok_or_else(|| invalid("face", "pick a flat face"))?;
    let off = off_plane(face, point);
    if off.abs() > 0.5 {
        return Err(invalid("face", format!("the picked point is {off:.3} mm off the face; pick it again")));
    }
    let origin = sub(point, scale(normal, off));

    // The sketch faces out of the face, as one drawn on it by hand would (x × y is the outward
    // normal), so its x runs left to right as you look at the face; the cut goes the negative way.
    // y is "up": world Z, or world Y on a face that faces up or down.
    let up = if normal[2].abs() > 0.9 { [0.0, 1.0, 0.0] } else { [0.0, 0.0, 1.0] };
    let y = unit(sub(up, scale(normal, dot(up, normal))));
    let x = cross(y, normal);
    face_holds_window(body, face, origin, x, y, &pattern)?;

    let holes = voronoi::holes(&pattern);
    if holes.is_empty() {
        return Err(invalid("cells", "no hole fits: make the window larger, or the wall or corner rounding smaller"));
    }
    let plane = json!({"origin": origin, "x_dir": x, "y_dir": y});
    let sketch = sketch_holes(plane, &holes, pattern.rounding)?;
    let mut extrude =
        json!({"sketch": sketch, "operation": "cut", "direction": "negative", "targets": [body]});
    match through {
        None => extrude["through_all"] = json!(true),
        Some(depth) => extrude["distance"] = json!(depth),
    }
    let made = run("solid.extrude", extrude)?;
    let open: f64 = holes.iter().map(|h| h.area).sum();
    Ok(json!({
        "body": body,
        "feature": made["feature"],
        "holes": holes.len(),
        "open_area_mm2": round3(open),
        "open_percent": round3(100.0 * open / (pattern.width * pattern.height)),
    }))
}

/// Refuse a window that is not on the face: the picked point outside the face's outer edge, or
/// the `width` × `height` window centred there crossing that edge. The edge comes from
/// `model.edges`: the body's edges named after the face, chained into loops, the largest one
/// the outer edge. Each edge is followed through its start, middle and end, so a curved edge is
/// checked as two chords. Holes already in the face are not checked: cutting over them is allowed.
fn face_holds_window(body: &str, face: &Value, origin: V3, x: V3, y: V3, pattern: &Pattern) -> Result<(), PluginError> {
    let Some(name) = face["name"].as_str() else { return Ok(()) };
    let edges = run("model.edges", json!({"body": body}))?;
    let to2 = |p: V3| -> [f64; 2] {
        let d = sub(p, origin);
        [dot(d, x), dot(d, y)]
    };
    let mut pieces: Vec<[[f64; 2]; 3]> = edges["edges"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| e["name"].as_str().is_some_and(|n| n.split('|').any(|f| f == name)))
        .filter_map(|e| Some([to2(vec3(&e["start"])?), to2(vec3(&e["mid"])?), to2(vec3(&e["end"])?)]))
        .collect();
    if pieces.is_empty() {
        return Ok(()); // nothing to check against
    }
    let outer = outer_loop(&mut pieces);
    let (w, h) = (pattern.width / 2.0, pattern.height / 2.0);
    if !inside(&outer, [0.0, 0.0]) {
        return Err(invalid("face", "the picked point is outside the face; pick a point on it"));
    }
    let crosses = outer.iter().zip(outer.iter().cycle().skip(1)).any(|(&a, &b)| segment_meets_box(a, b, w, h));
    if crosses {
        return Err(invalid(
            "width",
            format!("the {} × {} mm window reaches past the face's edge: make it smaller, or pick nearer the middle of the face", round3(pattern.width), round3(pattern.height)),
        ));
    }
    Ok(())
}

/// Chain edges (start, middle, end) into closed loops by their shared ends; the loop that
/// encloses the most area, as a polygon.
fn outer_loop(pieces: &mut Vec<[[f64; 2]; 3]>) -> Vec<[f64; 2]> {
    let scale = pieces.iter().flatten().map(|p| p[0].abs().max(p[1].abs())).fold(1.0, f64::max);
    let near = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).abs().max((a[1] - b[1]).abs()) <= 1e-6 * scale;
    let mut best: Vec<[f64; 2]> = Vec::new();
    let mut best_area = -1.0;
    while let Some(first) = pieces.pop() {
        let mut poly = vec![first[0], first[1]];
        let mut end = first[2];
        while !near(end, poly[0]) {
            let Some(k) = pieces.iter().position(|e| near(e[0], end) || near(e[2], end)) else { break };
            let e = pieces.swap_remove(k);
            let e = if near(e[0], end) { e } else { [e[2], e[1], e[0]] };
            poly.extend([e[0], e[1]]);
            end = e[2];
        }
        let area = poly.iter().zip(poly.iter().cycle().skip(1)).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f64>().abs() / 2.0;
        if area > best_area {
            (best, best_area) = (poly, area);
        }
    }
    best
}

/// Whether `p` is inside the polygon (even-odd rule).
fn inside(poly: &[[f64; 2]], p: [f64; 2]) -> bool {
    let mut odd = false;
    for (a, b) in poly.iter().zip(poly.iter().cycle().skip(1)) {
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
            odd = !odd;
        }
    }
    odd
}

/// Whether segment a–b touches the box |x| <= w, |y| <= h (Liang–Barsky).
fn segment_meets_box(a: [f64; 2], b: [f64; 2], w: f64, h: f64) -> bool {
    let d = [b[0] - a[0], b[1] - a[1]];
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (p, q) in [(-d[0], a[0] + w), (d[0], w - a[0]), (-d[1], a[1] + h), (d[1], h - a[1])] {
        if p == 0.0 {
            if q < 0.0 {
                return false;
            }
        } else {
            let t = q / p;
            if p < 0.0 { t0 = t0.max(t) } else { t1 = t1.min(t) }
        }
    }
    t0 <= t1
}

/// One sketch on `plane` holding every hole as a closed outline, its corners rounded; returns
/// the sketch's id. One `sketch.line` per hole, and the fillets in batches.
fn sketch_holes(plane: Value, holes: &[Hole], rounding: f64) -> Result<Value, PluginError> {
    let made = run("sketch.create", json!({"plane": plane}))?;
    let mut corners = Vec::new();
    for hole in holes {
        let reply = run("sketch.line", json!({"points": hole.points, "closed": true}))?;
        let lines: Vec<&str> = reply["curves"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        if lines.len() != hole.points.len() {
            return Err(PluginError::Trap(format!("sketch.line made {} lines for a closed outline of {} points", lines.len(), hole.points.len())));
        }
        corners.extend(lines.iter().map(|l| format!("{l}.end")));
    }
    if rounding > 0.0 {
        for batch in corners.chunks(FILLET_BATCH) {
            run("sketch.fillet", json!({"points": batch, "radius": rounding}))?;
        }
    }
    run("sketch.finish", json!({}))?;
    Ok(made["sketch"].clone())
}

/// Width, height, thickness and border of a panel.
fn plate_size(v: &Value) -> Result<(f64, f64, f64, f64), PluginError> {
    let width = positive(v, "width", 120.0)?;
    let height = positive(v, "height", 80.0)?;
    let thickness = positive(v, "thickness", 3.0)?;
    let border = number(v, "border", 6.0)?;
    if border < 0.0 {
        return Err(invalid("border", "must be 0 or more"));
    }
    if 2.0 * border >= width.min(height) {
        return Err(invalid("border", "leaves no room for holes: make it less than half the plate's smaller side"));
    }
    Ok((width, height, thickness, border))
}

/// The pattern settings shared by both entries, in a window of `width` × `height`.
fn pattern(v: &Value, width: f64, height: f64) -> Result<Pattern, PluginError> {
    if !(width > 0.0 && height > 0.0) {
        return Err(invalid("width", "must be a number above 0"));
    }
    let wall = positive(v, "wall", 2.5)?;
    let cells = number(v, "cells", 40.0)?;
    if !(1.0..=MAX_CELLS as f64).contains(&cells) || cells.fract() != 0.0 {
        return Err(invalid("cells", format!("must be a whole number from 1 to {MAX_CELLS}")));
    }
    let seed = number(v, "seed", 1.0)?;
    if seed < 0.0 || seed.fract() != 0.0 {
        return Err(invalid("seed", "must be a whole number, 0 or more"));
    }
    let relax = number(v, "relax", 3.0)?;
    if !(0.0..=20.0).contains(&relax) || relax.fract() != 0.0 {
        return Err(invalid("relax", "must be a whole number from 0 to 20"));
    }
    let rounding = number(v, "rounding", 1.5)?;
    if rounding < 0.0 {
        return Err(invalid("rounding", "must be 0 or more"));
    }
    Ok(Pattern { width, height, wall, cells: cells as usize, seed: seed as u64, relax: relax as usize, rounding })
}

fn run(command: &str, args: Value) -> Result<Value, PluginError> {
    let reply = commands::run(command, &args.to_string())?;
    serde_json::from_str(&reply).map_err(|e| PluginError::Trap(format!("{command} replied with no JSON: {e}")))
}

fn number(v: &Value, key: &str, default: f64) -> Result<f64, PluginError> {
    match &v[key] {
        Value::Null => Ok(default),
        n => n.as_f64().filter(|n| n.is_finite()).ok_or_else(|| invalid(key, "expected a number")),
    }
}

fn positive(v: &Value, key: &str, default: f64) -> Result<f64, PluginError> {
    let n = number(v, key, default)?;
    if n > 0.0 { Ok(n) } else { Err(invalid(key, "must be a number above 0")) }
}

fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() })
}

fn round3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

fn off_plane(face: &Value, point: V3) -> f64 {
    match (vec3(&face["plane_normal"]).map(unit), vec3(&face["centroid"])) {
        (Some(n), Some(c)) => dot(sub(point, c), n),
        _ => f64::INFINITY,
    }
}

fn vec3(v: &Value) -> Option<V3> {
    let a = v.as_array()?;
    Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?, a.get(2)?.as_f64()?])
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn unit(a: V3) -> V3 {
    let n = dot(a, a).sqrt();
    if n > 0.0 { scale(a, 1.0 / n) } else { a }
}

export!(Plugin);
