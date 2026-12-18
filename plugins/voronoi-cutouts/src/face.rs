//! Where a cutout goes: the face picked, its plane, and the check that the pattern's window lies
//! on it. Every check looks before anything is built: a command that fails would fail the whole
//! run with SolidCraft's own words.

use crate::craft::plugin::types::PluginError;
use crate::host::{V3, dot, invalid, round3, run, scale, sub, unit, vec3};
use serde_json::{Value, json};

/// A flat face found from a pick: its body, its normal (out of the body), a point on its plane
/// and the face as `model.faces` describes it.
pub struct Face {
    pub body: String,
    pub normal: V3,
    pub point: V3,
    pub face: Value,
}

/// The flat face a pick names: by its index, or the face whose plane the point lies on. The
/// viewport's pick point lies on the drawn mesh, so it is put back onto the exact plane.
pub fn find(pick: &Value) -> Result<Face, PluginError> {
    let body = pick["body"].as_str().ok_or_else(|| invalid("face", "pick a face of a body"))?;
    // A face picked in the viewport has a point; one picked from the tree may have only its index.
    let point = vec3(&pick["point"]);
    if point.is_none() && pick["index"].as_u64().is_none() {
        return Err(invalid("face", "pick a flat face"));
    }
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
    Ok(Face { body: body.to_string(), normal, point: sub(point, scale(normal, off)), face: face.clone() })
}

/// The flat face of `body` that lies in the plane through `point` with this `normal`, if any.
pub fn on_plane(body: &str, point: V3, normal: V3) -> Result<Option<Value>, PluginError> {
    let faces = run("model.faces", json!({"body": body}))?;
    Ok(faces["faces"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|f| vec3(&f["plane_normal"]).map(unit).is_some_and(|n| dot(n, normal) > 1.0 - 1e-6))
        .filter(|f| off_plane(f, point).abs() < 1e-3)
        .max_by(|a, b| a["area"].as_f64().unwrap_or(0.0).total_cmp(&b["area"].as_f64().unwrap_or(0.0)))
        .cloned())
}

/// Refuse a window that is not on the face: the picked point outside the face's outer edge, or
/// the `width` × `height` window centred there crossing that edge. The edge comes from
/// `model.edges`: the body's edges named after the face, chained into loops, the largest one
/// the outer edge. Each edge is followed through its start, middle and end, so a curved edge is
/// checked as two chords. Holes already in the face are not checked: cutting over them is allowed.
/// `outside` is the refusal when the centre is off the face, `fix` ends the one for a window that
/// reaches past its edge: what to change for this door (a new pick, or the position parameters).
#[allow(clippy::too_many_arguments)]
pub fn holds_window(body: &str, face: &Value, origin: V3, x: V3, y: V3, width: f64, height: f64, outside: &str, fix: &str) -> Result<(), PluginError> {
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
    let (w, h) = (width / 2.0, height / 2.0);
    if !inside(&outer, [0.0, 0.0]) {
        return Err(invalid("face", outside));
    }
    let crosses = outer.iter().zip(outer.iter().cycle().skip(1)).any(|(&a, &b)| segment_meets_box(a, b, w, h));
    if crosses {
        return Err(invalid(
            "width",
            format!("the {} × {} mm window reaches past the face's edge: make it smaller, or {fix}", round3(width), round3(height)),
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


fn off_plane(face: &Value, point: V3) -> f64 {
    match (vec3(&face["plane_normal"]).map(unit), vec3(&face["centroid"])) {
        (Some(n), Some(c)) => dot(sub(point, c), n),
        _ => f64::INFINITY,
    }
}
