//! The four entries: make a panel, cut a pattern into a face, and edit either in place.
//!
//! What a run leaves (principles 11 to 16 of docs/plugin-interface-principles.md):
//! - a panel: the body `Voronoi Panel N`, the sketches `… outline` and `… hole pattern`, the
//!   features `… plate` and `… holes`, all in the History folder `Voronoi Panel N`, and the
//!   parameter `VoronoiPanelN_thickness`;
//! - a cutout: the sketch `Voronoi Cutout N hole pattern` and the cut `Voronoi Cutout N holes` on
//!   the person's body (which keeps its name), in the folder `Voronoi Cutout N`, with the
//!   parameters `VoronoiCutoutN_x`, `_y` (where the pattern's centre is) and, for pockets,
//!   `_depth`.
//!
//! Width and height are not parameters: the cells are computed for one size, and a plate
//! stretched in the Parameters table would keep holes laid out for the old one. They change
//! through Edit, which redraws the pattern.
//!
//! Edit never deletes a feature. It changes the run's own features in place: the outline's
//! corners are moved (so faces keep their names), the hole pattern sketch gets new contents
//! (`sketch.replace`), the thickness or depth goes through its parameter. A Move, a fillet or a
//! hole the person added afterwards stays, as does anything they renamed. If the change makes
//! any feature fail, the run is refused and nothing changes.

use crate::craft::plugin::types::PluginError;
use crate::face;
use crate::host::{V3, cross, dot, invalid, mm, round3, round6, run, strings, unit, vec3};
use crate::settings::{self, CUT_FIELDS, NO_HOLE, NO_HOLE_WINDOW, PANEL_FIELDS, PATTERN_FIELDS};
use crate::store::{self, Design, Kind, Names};
use crate::voronoi::{self, Hole};
use serde_json::{Map, Value, json};

/// `sketch.fillet` takes at most this many corners per call.
const FILLET_BATCH: usize = 500;

// ---------------------------------------------------------------------------------------------
// Make a panel

pub fn panel(v: &Value) -> Result<Value, PluginError> {
    let s = settings::panel(v)?;
    let holes = voronoi::holes(&settings::panel_pattern(&s)?);
    // A plate with no holes is not what was asked for: say why instead of making it.
    if holes.is_empty() {
        return Err(invalid("cells", NO_HOLE));
    }
    let design = Design::read()?;
    no_open_sketch(&design)?;
    let saved = store::records(Kind::Panel)?;
    let names = Names::new(Kind::Panel, store::next_number(Kind::Panel, &saved, &design));
    let (w, h, t) = (f(&s, "width"), f(&s, "height"), f(&s, "thickness"));

    run("parameters.add", json!({"name": names.thickness, "expression": mm(t), "comment": names.comment("thickness")}))?;
    let outline = id_of(&run("sketch.create", json!({"plane": "XY", "name": names.outline}))?, "sketch")?;
    let (hw, hh) = (w / 2.0, h / 2.0);
    run("sketch.line", json!({"points": [[-hw, -hh], [hw, -hh], [hw, hh], [-hw, hh]], "closed": true}))?;
    run("sketch.finish", json!({}))?;
    let made = run("solid.extrude", json!({"sketch": outline, "distance": names.thickness, "name": names.plate, "body_name": names.name}))?;
    let plate = id_of(&made, "feature")?;
    let body = made["created_bodies"][0].as_str().ok_or_else(|| PluginError::Trap(format!("solid.extrude made no body: {made}")))?.to_string();

    let pattern = draw_pattern(json!("XY"), &holes, [0.0, 0.0], f(&s, "rounding"), &names.pattern)?;
    let cut = run("solid.extrude", json!({"sketch": pattern, "operation": "cut", "targets": [body], "through_all": true, "name": names.holes}))?;
    let holes_id = id_of(&cut, "feature")?;
    let folder = id_of(&run("timeline.group", json!({"name": names.name, "features": [outline, plate, pattern, holes_id]}))?, "group")?;

    let after = Design::read()?;
    let record = json!({
        "name": names.name,
        "settings": s,
        "body": body,
        "features": {"outline": outline, "plate": plate, "pattern": pattern, "holes": holes_id},
        "folder": folder,
        "parameters": {"thickness": {"name": names.thickness, "comment": names.comment("thickness")}},
        "pattern_counts": counts(&after, pattern),
    });
    store::save(Kind::Panel, names.n, record)?;
    let features = vec![names.outline.clone(), names.plate.clone(), names.pattern.clone(), names.holes.clone()];
    let params = json!({"thickness": names.thickness});
    let mut reply = panel_reply(&names.name, &body, features, Some(names.name.clone()), params, &s, &holes);
    reply["bbox"] = bbox(&body)?;
    reply["message"] = json!(format!(
        "Made {}: a {} × {} × {} mm plate with {}, the body {}; its sketches and features are in the History folder {}. Change its thickness with {} in Parameters, move it with Move/Copy, and change the rest with Edit Voronoi Panel.",
        names.name, round3(w), round3(h), round3(t), count(holes.len()), body, names.name, names.thickness
    ));
    Ok(reply)
}

/// A panel's reply: what it is, its body, features, folder and parameters by name, its settings,
/// and the calls that change it.
fn panel_reply(name: &str, body: &str, features: Vec<String>, folder: Option<String>, params: Value, s: &Value, holes: &[Hole]) -> Value {
    let (w, h, t) = (f(s, "width"), f(s, "height"), f(s, "thickness"));
    let open: f64 = holes.iter().map(|h| h.area).sum();
    let thickness = params["thickness"].clone();
    json!({
        "panel": name,
        "body": body,
        "features": features,
        "folder": folder,
        "parameters": params,
        "settings": s,
        "holes": holes.len(),
        "open_area_mm2": round3(open),
        "open_percent": round3(100.0 * open / (w * h)),
        "volume_mm3": round3((w * h - open) * t),
        "warnings": [],
        "next": [
            {"command": "parameters.change", "params": {"name": thickness, "expression": mm(t + 1.0)}, "does": "changes the plate's thickness; the panel follows"},
            {"command": "solid.move", "params": {"bodies": [body], "translate": [0, 0, 10]}, "does": "moves the panel; Edit keeps the move"},
            {"entry": "edit", "params": {"panel": name, "cells": 60}, "does": "changes the size, border or hole pattern: the panel is redrawn in place, and later features stay"},
        ],
    })
}

// ---------------------------------------------------------------------------------------------
// Edit a panel

/// A saved panel as the design has it now.
pub struct CurrentPanel {
    pub names: Names,
    pub record: Value,
    pub outline: u64,
    pub plate: u64,
    pub pattern: u64,
    pub holes: u64,
    /// The settings as the design has them: thickness from its parameter, size from the outline.
    pub settings: Value,
    /// The thickness parameter as the design names it now, if it is still there.
    pub thickness_param: Option<String>,
    pub outline_shape: Outline,
    /// Whether the hole pattern sketch was changed by hand since the plugin drew it.
    pub hand_edited: bool,
}

/// The panel an Edit names, read back from the design. Refused, in words, when it is gone.
pub fn current_panel(n: u64, record: Value, design: &Design) -> Result<CurrentPanel, PluginError> {
    let names = Names::new(Kind::Panel, n);
    let ids = ["outline", "plate", "pattern", "holes"].map(|k| record["features"][k].as_u64());
    let shown = [&names.outline, &names.plate, &names.pattern, &names.holes];
    let gone: Vec<&str> = ids.iter().zip(shown).filter(|(id, _)| id.is_none_or(|id| design.feature(id).is_none())).map(|(_, n)| n.as_str()).collect();
    if !gone.is_empty() {
        return Err(invalid(
            "panel",
            format!("{} is no longer whole in this design: {} {} deleted. Undo the delete, or make a new panel", names.name, gone.join(", "), if gone.len() == 1 { "was" } else { "were" }),
        ));
    }
    let [outline, plate, pattern, holes] = ids.map(|id| id.unwrap_or(0));
    let saved_param = record["parameters"]["thickness"]["name"].as_str().unwrap_or(&names.thickness).to_string();
    let param = design.param_of(&saved_param, &names.comment("thickness"));
    let thickness = match param.and_then(|p| p["value"].as_f64()) {
        Some(t) => t,
        None => plate_distance(plate, design)?.unwrap_or_else(|| f(&record["settings"], "thickness")),
    };
    let shape = read_outline(outline)?;
    let mut s = record["settings"].clone();
    s["thickness"] = json!(round6(thickness));
    if let Some([_, _, w, h]) = shape.rect {
        s["width"] = json!(round6(w));
        s["height"] = json!(round6(h));
    }
    let hand_edited = design.sketch(pattern).is_some_and(|sk| record["pattern_counts"] != json!([sk.2, sk.3]));
    Ok(CurrentPanel {
        thickness_param: param.and_then(|p| p["name"].as_str()).map(str::to_string),
        names,
        record,
        outline,
        plate,
        pattern,
        holes,
        settings: s,
        outline_shape: shape,
        hand_edited,
    })
}

pub fn edit_panel(v: &Value) -> Result<Value, PluginError> {
    let saved = store::records(Kind::Panel)?;
    let (n, record) = store::chosen(Kind::Panel, &v["panel"], &saved)?;
    let design = Design::read()?;
    no_open_sketch(&design)?;
    let cur = current_panel(n, record, &design)?;
    let names = &cur.names;
    let s = settings::panel(&settings::overlay(&cur.settings, v, &PANEL_FIELDS))?;
    let changed = settings::changes(&cur.settings, &s, &PANEL_FIELDS);
    let body = body_of(&cur.record, cur.plate, &design)?;
    let mut warnings: Vec<String> = Vec::new();

    if !changed.is_empty() {
        suppressed(&design, &[cur.outline, cur.plate, cur.pattern, cur.holes], &mut warnings);
    }
    let redraw = PATTERN_FIELDS.iter().any(|k| changed.contains_key(*k));
    let resize = changed.contains_key("width") || changed.contains_key("height");
    let holes = voronoi::holes(&settings::panel_pattern(&s)?);
    if redraw && holes.is_empty() {
        return Err(invalid("cells", NO_HOLE));
    }
    let shape = &cur.outline_shape;
    let center = shape.rect.map(|r| [r[0], r[1]]).unwrap_or([0.0, 0.0]);
    if resize {
        let outline_name = feature_name(&design, cur.outline);
        let Some(rect) = shape.rect else {
            return Err(invalid(
                "width",
                format!("Edit can't change the size of {}: its outline was reshaped in the sketch {outline_name}. Change the shape there, or leave Width and Height as they are to change only the holes", names.name),
            ));
        };
        if shape.constrained {
            return Err(invalid(
                "width",
                format!("Edit can't change the size of {}: its outline in the sketch {outline_name} has dimensions or constraints that hold it. Change the size with them, or delete them first", names.name),
            ));
        }
        let (w, h) = (f(&s, "width") / 2.0, f(&s, "height") / 2.0);
        let (ow, oh) = (rect[2] / 2.0, rect[3] / 2.0);
        let moves: Vec<Value> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .iter()
            .map(|(sx, sy)| json!({"near": [center[0] + sx * ow, center[1] + sy * oh], "to": [center[0] + sx * w, center[1] + sy * h]}))
            .collect();
        run("sketch.edit", json!({"sketch": cur.outline}))?;
        run("sketch.move_points", json!({"moves": moves}))?;
        run("sketch.finish", json!({}))?;
    }
    if redraw {
        if cur.hand_edited {
            warnings.push(format!("The sketch {} had been changed by hand; Edit drew the hole pattern again, so those changes are gone (Undo brings them back)", feature_name(&design, cur.pattern)));
        }
        replace_pattern(cur.pattern, &format!("{} new hole pattern", names.name), &holes, center, f(&s, "rounding"))?;
    }
    let mut params = json!({"thickness": cur.thickness_param});
    if changed.contains_key("thickness") {
        let t = f(&s, "thickness");
        match &cur.thickness_param {
            Some(p) => {
                note_overwritten(&design, p, &mut warnings);
                run("parameters.change", json!({"name": p, "expression": mm(t)}))?;
            }
            None => {
                run("timeline.edit", json!({"feature": cur.plate, "set": {"extent": {"distance": mm(t)}}}))?;
                warnings.push(format!("{} has no thickness parameter any more, so the new thickness was set on its feature {}", names.name, feature_name(&design, cur.plate)));
                params["thickness"] = Value::Null;
            }
        }
    }

    let after = if changed.is_empty() { None } else { Some(refuse_new_failures(&design, Kind::Panel, &names.name)?) };
    let design_now = after.as_ref().unwrap_or(&design);
    let kept = later_features(&body, &[cur.plate, cur.holes])?;
    let mut record = cur.record.clone();
    record["settings"] = s.clone();
    record["body"] = json!(body);
    if redraw {
        record["pattern_counts"] = counts(design_now, cur.pattern);
    }
    if let Some(p) = &cur.thickness_param {
        record["parameters"]["thickness"]["name"] = json!(p);
    }
    store::save(Kind::Panel, n, record)?;

    let features: Vec<String> = [cur.outline, cur.plate, cur.pattern, cur.holes].iter().map(|id| feature_name(design_now, *id)).collect();
    let folder = design_now.folder_of(cur.holes).map(|(_, name)| name.to_string());
    if folder.is_none() {
        warnings.push(format!("{}'s features are in no History folder now; Edit leaves them where they are", names.name));
    }
    let mut reply = panel_reply(&names.name, &body, features, folder, params, &s, &holes);
    reply["bbox"] = bbox(&body)?;
    reply["changed"] = Value::Object(changed.clone());
    reply["kept"] = json!(kept);
    reply["warnings"] = json!(warnings);
    reply["message"] = json!(edit_message(&names.name, &changed, &kept));
    Ok(reply)
}

// ---------------------------------------------------------------------------------------------
// Cut a pattern into a face

pub fn cut(v: &Value) -> Result<Value, PluginError> {
    let pick = v["face"].as_array().and_then(|a| a.first()).ok_or_else(|| invalid("face", "pick a flat face: click it where the pattern goes"))?;
    if pick["body"].as_str().is_none() {
        return Err(invalid("face", "pick a face of a body"));
    }
    let s = settings::cutout(v)?;
    let design = Design::read()?;
    let picked = pick["body"].as_str().unwrap_or("");
    if !design.bodies.iter().any(|b| b == picked) {
        return Err(invalid("face", format!("there is no body named {picked} in the design: pick the face again")));
    }
    no_open_sketch(&design)?;
    let found = face::find(pick)?;
    let (normal, origin, body) = (found.normal, found.point, found.body.clone());
    // The sketch faces out of the face, as one drawn on it by hand would (x × y is the outward
    // normal), so its x runs left to right as you look at the face; the cut goes the negative
    // way. y is "up": world Z, or world Y on a face that faces up or down.
    let up = if normal[2].abs() > 0.9 { [0.0, 1.0, 0.0] } else { [0.0, 0.0, 1.0] };
    let y = unit(sub3(up, scale3(normal, dot(up, normal))));
    let x = cross(y, normal);
    let (w, h) = (f(&s, "width"), f(&s, "height"));
    face::holds_window(&body, &found.face, origin, x, y, w, h, "the picked point is outside the face; pick a point on it", "pick nearer the middle of the face")?;
    let holes = voronoi::holes(&settings::cutout_pattern(&s)?);
    if holes.is_empty() {
        return Err(invalid("cells", NO_HOLE_WINDOW));
    }
    let saved = store::records(Kind::Cutout)?;
    let names = Names::new(Kind::Cutout, store::next_number(Kind::Cutout, &saved, &design));

    // Where the pattern sits is two parameters, so it moves without the plugin. The sketch's
    // origin is written over them: along a world axis when the face's direction is one.
    let (ax, xlabel) = axis(x, "left-right");
    let (ay, ylabel) = axis(y, "up-down");
    // Hundredths of a millimetre for the two the person will read in the Parameters table.
    let hundredths = |v: f64| (v * 100.0).round() / 100.0;
    let (px, py, d) = (hundredths(dot(origin, ax)), hundredths(dot(origin, ay)), dot(origin, normal));
    let xc = format!("{xlabel} of the centre of {}", names.name);
    let yc = format!("{ylabel} of the centre of {}", names.name);
    run("parameters.add", json!({"name": names.x, "expression": mm(px), "comment": xc}))?;
    run("parameters.add", json!({"name": names.y, "expression": mm(py), "comment": yc}))?;
    let mut params = json!({"x": names.x, "y": names.y, "depth": null});
    let mut comments = json!({"x": xc, "y": yc});
    let depth = s["extent"] == "depth";
    if depth {
        run("parameters.add", json!({"name": names.depth, "expression": mm(f(&s, "depth")), "comment": names.comment("depth")}))?;
        params["depth"] = json!(names.depth);
        comments["depth"] = json!(names.comment("depth"));
    }
    let at: Vec<String> = (0..3).map(|i| origin_term(ax[i], &names.x, ay[i], &names.y, normal[i] * d)).collect();
    let plane = json!({"origin": at, "x_dir": x.map(round12), "y_dir": y.map(round12)});
    let pattern = draw_pattern(plane, &holes, [0.0, 0.0], f(&s, "rounding"), &names.pattern)?;
    let mut extrude = json!({"sketch": pattern, "operation": "cut", "direction": "negative", "targets": [body], "name": names.holes});
    if depth {
        extrude["distance"] = json!(names.depth);
    } else {
        extrude["through_all"] = json!(true);
    }
    let holes_id = id_of(&run("solid.extrude", extrude)?, "feature")?;
    let folder = id_of(&run("timeline.group", json!({"name": names.name, "features": [pattern, holes_id]}))?, "group")?;

    let after = Design::read()?;
    let record = json!({
        "name": names.name,
        "settings": s,
        "body": body,
        "features": {"pattern": pattern, "holes": holes_id},
        "folder": folder,
        "parameters": params_record(&params, &comments),
        "pattern_counts": counts(&after, pattern),
    });
    store::save(Kind::Cutout, names.n, record)?;
    let mut reply = cutout_reply(&names.name, &body, vec![names.pattern.clone(), names.holes.clone()], Some(names.name.clone()), params, &s, &holes, [round6(px), round6(py)]);
    reply["message"] = json!(format!(
        "Cut {} into {}: {} in a {} × {} mm window, {}, in the History folder {}. Move it with {} and {} in Parameters{}; change the rest with Edit Voronoi Cutout.",
        names.name, body, count(holes.len()), round3(w), round3(h), if depth { format!("{} mm deep", round3(f(&s, "depth"))) } else { "through the body".into() },
        names.name, names.x, names.y, if depth { format!(", its depth with {}", names.depth) } else { String::new() }
    ));
    Ok(reply)
}

fn cutout_reply(name: &str, body: &str, features: Vec<String>, folder: Option<String>, params: Value, s: &Value, holes: &[Hole], at: [f64; 2]) -> Value {
    let open: f64 = holes.iter().map(|h| h.area).sum();
    let (w, h) = (f(s, "width"), f(s, "height"));
    let mut next = vec![json!({"command": "parameters.change", "params": {"name": params["x"], "expression": mm(at[0] + 5.0)}, "does": "moves the pattern 5 mm along the face; the holes follow"})];
    if !params["depth"].is_null() {
        next.push(json!({"command": "parameters.change", "params": {"name": params["depth"], "expression": mm(f(s, "depth") + 1.0)}, "does": "changes how deep the holes go"}));
    }
    next.push(json!({"entry": "edit-cutout", "params": {"cutout": name, "cells": 30}, "does": "changes the window's size, the extent or the hole pattern, in place"}));
    json!({
        "cutout": name,
        "body": body,
        "feature": features.last(),
        "features": features,
        "folder": folder,
        "parameters": params,
        "position": {"x": at[0], "y": at[1]},
        "settings": s,
        "holes": holes.len(),
        "open_area_mm2": round3(open),
        "open_percent": round3(100.0 * open / (w * h)),
        "warnings": [],
        "next": next,
    })
}

// ---------------------------------------------------------------------------------------------
// Edit a cutout

pub struct CurrentCutout {
    pub names: Names,
    pub record: Value,
    pub pattern: u64,
    pub holes: u64,
    pub settings: Value,
    /// The parameters as the design names them now (a renamed one is found by its comment).
    pub params: Map<String, Value>,
    /// The pattern sketch's plane now: its origin is the window's centre.
    pub origin: V3,
    pub x: V3,
    pub y: V3,
    pub hand_edited: bool,
}

pub fn current_cutout(n: u64, record: Value, design: &Design) -> Result<CurrentCutout, PluginError> {
    let names = Names::new(Kind::Cutout, n);
    let ids = ["pattern", "holes"].map(|k| record["features"][k].as_u64());
    let shown = [&names.pattern, &names.holes];
    let gone: Vec<&str> = ids.iter().zip(shown).filter(|(id, _)| id.is_none_or(|id| design.feature(id).is_none())).map(|(_, n)| n.as_str()).collect();
    if !gone.is_empty() {
        return Err(invalid(
            "cutout",
            format!("{} is no longer whole in this design: {} {} deleted. Undo the delete, or cut a new pattern", names.name, gone.join(", "), if gone.len() == 1 { "was" } else { "were" }),
        ));
    }
    let [pattern, holes] = ids.map(|id| id.unwrap_or(0));
    let mut params = Map::new();
    for key in ["x", "y", "depth"] {
        let saved = &record["parameters"][key];
        let (Some(name), Some(comment)) = (saved["name"].as_str(), saved["comment"].as_str()) else { continue };
        if let Some(p) = design.param_of(name, comment) {
            params.insert(key.into(), p.clone());
        }
    }
    let sketch = design.sketch(pattern).ok_or_else(|| PluginError::Trap(format!("no sketch {pattern} in document.inspect")))?;
    let plane = &sketch.1;
    let (origin, x, y) = match (vec3(&plane["origin"]), vec3(&plane["x_dir"]), vec3(&plane["y_dir"])) {
        (Some(o), Some(x), Some(y)) => (o, unit(x), unit(y)),
        _ => return Err(PluginError::Trap(format!("the hole pattern sketch has no plane: {plane}"))),
    };
    // The extent as the cut feature has it now, and the depth from its parameter.
    let def = run("timeline.inspect", json!({"feature": holes}))?;
    let extent = &def["definition"]["extent"];
    let mut s = record["settings"].clone();
    s["extent"] = json!(if extent["through_all"] == json!(true) { "all" } else { "depth" });
    if let Some(d) = params.get("depth").and_then(|p| p["value"].as_f64()) {
        s["depth"] = json!(round6(d));
    } else if s["extent"] == "depth"
        && let Some(d) = def["inputs"].as_array().and_then(|a| a.first()).and_then(|i| design.param(i["param"].as_str().unwrap_or(""))).and_then(|p| p["value"].as_f64())
    {
        s["depth"] = json!(round6(d));
    }
    let hand_edited = record["pattern_counts"] != json!([sketch.2, sketch.3]);
    Ok(CurrentCutout { names, record, pattern, holes, settings: s, params, origin, x, y, hand_edited })
}

pub fn edit_cutout(v: &Value) -> Result<Value, PluginError> {
    let saved = store::records(Kind::Cutout)?;
    let (n, record) = store::chosen(Kind::Cutout, &v["cutout"], &saved)?;
    let design = Design::read()?;
    no_open_sketch(&design)?;
    let cur = current_cutout(n, record, &design)?;
    let names = &cur.names;
    let s = settings::cutout(&settings::overlay(&cur.settings, v, &CUT_FIELDS))?;
    let mut changed = settings::changes(&cur.settings, &s, &CUT_FIELDS);
    // A depth given for a cut through all changes nothing the design shows: say so, keep it.
    if s["extent"] == "all" {
        changed.remove("depth");
    }
    let body = body_of(&cur.record, cur.holes, &design)?;
    let mut warnings: Vec<String> = Vec::new();
    let pname = |key: &str| cur.params.get(key).and_then(|p| p["name"].as_str()).map(str::to_string);

    if !changed.is_empty() {
        suppressed(&design, &[cur.pattern, cur.holes], &mut warnings);
    }
    let redraw = PATTERN_FIELDS.iter().any(|k| changed.contains_key(*k));
    let holes = voronoi::holes(&settings::cutout_pattern(&s)?);
    if redraw && holes.is_empty() {
        return Err(invalid("cells", NO_HOLE_WINDOW));
    }
    let grows = f(&s, "width") > f(&cur.settings, "width") + 1e-9 || f(&s, "height") > f(&cur.settings, "height") + 1e-9;
    if grows {
        let normal = cross(cur.x, cur.y);
        if let Some(face) = face::on_plane(&body, cur.origin, normal)? {
            let move_it = match (pname("x"), pname("y")) {
                (Some(x), Some(y)) => format!("move it nearer the middle with {x} and {y} in Parameters"),
                _ => "move it nearer the middle of the face".to_string(),
            };
            face::holds_window(&body, &face, cur.origin, cur.x, cur.y, f(&s, "width"), f(&s, "height"), &format!("the pattern's centre is off the face: {move_it}"), &move_it)?;
        }
    }
    if redraw {
        if cur.hand_edited {
            warnings.push(format!("The sketch {} had been changed by hand; Edit drew the hole pattern again, so those changes are gone (Undo brings them back)", feature_name(&design, cur.pattern)));
        }
        replace_pattern(cur.pattern, &format!("{} new hole pattern", names.name), &holes, [0.0, 0.0], f(&s, "rounding"))?;
    }

    let mut params = json!({"x": pname("x"), "y": pname("y"), "depth": null});
    let mut record = cur.record.clone();
    let depth_param = pname("depth");
    let deep = s["extent"] == "depth";
    if changed.contains_key("extent") || (deep && changed.contains_key("depth")) {
        let d = f(&s, "depth");
        if deep {
            // The depth goes through its parameter: the old one if it is still there, else a new one.
            let name = match &depth_param {
                Some(p) => {
                    if changed.contains_key("depth") {
                        note_overwritten(&design, p, &mut warnings);
                        run("parameters.change", json!({"name": p, "expression": mm(d)}))?;
                    }
                    p.clone()
                }
                None => {
                    let name = if design.param(&names.depth).is_none() { names.depth.clone() } else { format!("{}_{}", names.depth, design.params.len()) };
                    run("parameters.add", json!({"name": name, "expression": mm(d), "comment": names.comment("depth")}))?;
                    record["parameters"]["depth"] = json!({"name": name, "comment": names.comment("depth")});
                    name
                }
            };
            if changed.contains_key("extent") {
                run("timeline.edit", json!({"feature": cur.holes, "set": {"extent": {"through_all": false, "distance": name}}}))?;
            }
            params["depth"] = json!(name);
        } else {
            // The cut keeps a distance it no longer uses: a plain one, so the depth parameter is
            // free, and goes unless something else uses it (it would do nothing now).
            run("timeline.edit", json!({"feature": cur.holes, "set": {"extent": {"through_all": true, "distance": mm(d)}}}))?;
            if let Some(p) = &depth_param {
                let list = run("parameters.list", json!({"filter": "user"}))?;
                let used = list["parameters"].as_array().into_iter().flatten().find(|q| q["name"].as_str() == Some(p.as_str())).is_some_and(|q| !strings(&q["used_by"]).is_empty());
                if used {
                    warnings.push(format!("{p} is still used elsewhere in the design, so it stays, though {} no longer uses it", names.name));
                    params["depth"] = json!(p);
                } else {
                    run("parameters.change", json!({"delete": p}))?;
                    record["parameters"].as_object_mut().map(|m| m.remove("depth"));
                }
            }
        }
    } else if let Some(p) = &depth_param
        && deep
    {
        params["depth"] = json!(p);
    }

    let after = if changed.is_empty() { None } else { Some(refuse_new_failures(&design, Kind::Cutout, &names.name)?) };
    let design_now = after.as_ref().unwrap_or(&design);
    record["settings"] = s.clone();
    record["body"] = json!(body);
    if redraw {
        record["pattern_counts"] = counts(design_now, cur.pattern);
    }
    for key in ["x", "y"] {
        if let Some(p) = pname(key) {
            record["parameters"][key]["name"] = json!(p);
        }
    }
    store::save(Kind::Cutout, n, record)?;

    let at = [round6(dot(cur.origin, axis(cur.x, "").0)), round6(dot(cur.origin, axis(cur.y, "").0))];
    let features: Vec<String> = [cur.pattern, cur.holes].iter().map(|id| feature_name(design_now, *id)).collect();
    let folder = design_now.folder_of(cur.holes).map(|(_, name)| name.to_string());
    let kept = later_features(&body, &[cur.holes]).unwrap_or_default();
    let mut reply = cutout_reply(&names.name, &body, features, folder, params, &s, &holes, at);
    reply["changed"] = Value::Object(changed.clone());
    reply["warnings"] = json!(warnings);
    reply["kept"] = json!(kept);
    reply["message"] = json!(edit_message(&names.name, &changed, &kept));
    Ok(reply)
}

// ---------------------------------------------------------------------------------------------
// Shared steps

/// One sketch on `plane` holding every hole as a closed outline, moved by `offset`, its corners
/// rounded; returns the sketch's id. One `sketch.line` per hole, and the fillets in batches.
fn draw_pattern(plane: Value, holes: &[Hole], offset: [f64; 2], rounding: f64, name: &str) -> Result<u64, PluginError> {
    let made = run("sketch.create", json!({"plane": plane, "name": name}))?;
    let mut corners = Vec::new();
    for hole in holes {
        let points: Vec<[f64; 2]> = hole.points.iter().map(|p| [p[0] + offset[0], p[1] + offset[1]]).collect();
        let reply = run("sketch.line", json!({"points": points, "closed": true}))?;
        let lines: Vec<&str> = reply["curves"].as_array().or_else(|| reply["created"]["curves"].as_array()).into_iter().flatten().filter_map(Value::as_str).collect();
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
    id_of(&made, "sketch")
}

/// Gives the hole pattern sketch new contents, in place: the features built on it, its plane,
/// name and place in the History stay. The new holes are drawn in a sketch of their own first,
/// copied over with `sketch.replace`, and that sketch is deleted.
fn replace_pattern(sketch: u64, scratch: &str, holes: &[Hole], offset: [f64; 2], rounding: f64) -> Result<(), PluginError> {
    let fresh = draw_pattern(json!("XY"), holes, offset, rounding, scratch)?;
    run("sketch.replace", json!({"sketch": sketch, "from": fresh}))?;
    run("timeline.delete", json!({"feature": fresh}))?;
    Ok(())
}

/// After an edit: if a feature fails that worked before, refuse, so the run changes nothing.
fn refuse_new_failures(before: &Design, kind: Kind, name: &str) -> Result<Design, PluginError> {
    let after = Design::read()?;
    let was: Vec<u64> = before.failing().iter().map(|(id, _, _)| *id).collect();
    let now: Vec<(u64, String, String)> = after.failing().into_iter().filter(|(id, _, _)| !was.contains(id)).collect();
    if now.is_empty() {
        return Ok(after);
    }
    let list: Vec<String> = now.iter().map(|(_, n, _)| n.clone()).collect();
    let it = if now.len() == 1 { "it is" } else { "they are" };
    let only = match kind {
        Kind::Panel => "change only the thickness, in Parameters",
        Kind::Cutout => "change only the depth or the position, in Parameters",
    };
    Err(invalid(
        kind.field(),
        format!(
            "Edit would break {list}: {it} built on the holes or outline of {name} and would no longer build after this change. Nothing was changed. Delete or change {list} first, or {only}",
            list = list.join(", ")
        ),
    ))
}

/// The body a run's feature made or changed, as the design names it now: the saved name, or,
/// when a person renamed it, the body whose features include `feature`.
fn body_of(record: &Value, feature: u64, design: &Design) -> Result<String, PluginError> {
    if let Some(b) = record["body"].as_str()
        && design.bodies.iter().any(|x| x == b)
        && run("model.body_features", json!({"body": b}))?["bodies"].as_array().into_iter().flatten().any(|e| has_feature(e, feature))
    {
        return Ok(b.to_string());
    }
    let all = run("model.body_features", json!({}))?;
    all["bodies"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|e| has_feature(e, feature))
        .and_then(|e| e["body"].as_str())
        .map(str::to_string)
        .ok_or_else(|| invalid("body", format!("the body {} was made on is no longer in the design: undo its delete, or make a new one", record["name"].as_str().unwrap_or("this"))))
}

fn has_feature(entry: &Value, feature: u64) -> bool {
    entry["features"].as_array().into_iter().flatten().any(|f| f["id"].as_u64() == Some(feature))
}

/// The person's features that change `body` after the run's own: kept by an Edit.
fn later_features(body: &str, own: &[u64]) -> Result<Vec<String>, PluginError> {
    let r = run("model.body_features", json!({"body": body}))?;
    let list: Vec<(u64, String)> = r["bodies"][0]["features"].as_array().into_iter().flatten().filter_map(|f| Some((f["id"].as_u64()?, f["name"].as_str()?.to_string()))).collect();
    let last_own = list.iter().rposition(|(id, _)| own.contains(id));
    Ok(match last_own {
        Some(i) => list[i + 1..].iter().map(|(_, n)| n.clone()).collect(),
        None => Vec::new(),
    })
}

/// The panel's outline, read back from its sketch: a plain rectangle `[cx, cy, w, h]` when it
/// still is one (a person may have moved or resized it there), and whether anything holds it.
pub struct Outline {
    pub rect: Option<[f64; 4]>,
    pub constrained: bool,
}

fn read_outline(sketch: u64) -> Result<Outline, PluginError> {
    let s = run("sketch.inspect", json!({"sketch": sketch}))?;
    let constrained = s["constraints"].as_array().is_some_and(|a| !a.is_empty());
    let lines: Vec<([f64; 2], [f64; 2])> = s["curves"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| c["construction"] != json!(true))
        .filter_map(|c| {
            if c["type"].as_str() != Some("line") {
                return Some(([f64::NAN; 2], [f64::NAN; 2]));
            }
            Some((pt2(&c["start_at"])?, pt2(&c["end_at"])?))
        })
        .collect();
    let rect = (lines.len() == 4 && lines.iter().all(|(a, b)| a[0].is_finite() && ((a[0] - b[0]).abs() < 1e-6) != ((a[1] - b[1]).abs() < 1e-6))).then(|| {
        let xs: Vec<f64> = lines.iter().flat_map(|(a, b)| [a[0], b[0]]).collect();
        let ys: Vec<f64> = lines.iter().flat_map(|(a, b)| [a[1], b[1]]).collect();
        let (x0, x1) = (xs.iter().cloned().fold(f64::INFINITY, f64::min), xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max));
        let (y0, y1) = (ys.iter().cloned().fold(f64::INFINITY, f64::min), ys.iter().cloned().fold(f64::NEG_INFINITY, f64::max));
        [(x0 + x1) / 2.0, (y0 + y1) / 2.0, x1 - x0, y1 - y0]
    });
    // Every end on the box's edge, else it is not that rectangle.
    let rect = rect.filter(|r| {
        lines.iter().flat_map(|(a, b)| [*a, *b]).all(|p| ((p[0] - r[0]).abs() - r[2] / 2.0).abs() < 1e-6 && ((p[1] - r[1]).abs() - r[3] / 2.0).abs() < 1e-6)
    });
    Ok(Outline { rect, constrained })
}

/// The plate's thickness from its feature, when its parameter is gone.
fn plate_distance(plate: u64, design: &Design) -> Result<Option<f64>, PluginError> {
    let def = run("timeline.inspect", json!({"feature": plate}))?;
    Ok(def["inputs"].as_array().and_then(|a| a.first()).and_then(|i| design.param(i["param"].as_str()?)).and_then(|p| p["value"].as_f64()))
}

/// A warning when an edit writes over an expression a person put in a parameter.
fn note_overwritten(design: &Design, name: &str, warnings: &mut Vec<String>) {
    if let Some(p) = design.param(name)
        && let Some(e) = p["expression"].as_str()
        && e.trim().parse::<f64>().is_err()
        && !e.trim().trim_end_matches("mm").trim().chars().all(|c| c.is_ascii_digit() || c == '.' || c == '-')
    {
        warnings.push(format!("{name} was the expression \"{e}\"; Edit set it to a plain value"));
    }
}

fn edit_message(name: &str, changed: &Map<String, Value>, kept: &[String]) -> String {
    if changed.is_empty() {
        return format!("Nothing to change: {name} already has these settings.");
    }
    let what: Vec<String> = changed.iter().map(|(k, v)| format!("{} {} → {}", crate::host::title(k), show(&v["from"]), show(&v["to"]))).collect();
    let mut m = format!("Changed {name} in place: {}.", what.join(", "));
    if !kept.is_empty() {
        m.push_str(&format!(" Kept the later changes to its body: {}.", kept.join(", ")));
    }
    m
}

fn show(v: &Value) -> String {
    match v {
        Value::String(s) if s == "all" => "through all".into(),
        Value::String(s) => s.clone(),
        Value::Number(n) => n.as_f64().map(|x| format!("{}", round3(x))).unwrap_or_else(|| n.to_string()),
        other => other.to_string(),
    }
}

/// The run's parameters with their comments, as saved: a renamed one is found by its comment.
fn params_record(params: &Value, comments: &Value) -> Value {
    let mut out = Map::new();
    for (k, name) in params.as_object().into_iter().flatten().filter(|(_, n)| !n.is_null()) {
        out.insert(k.clone(), json!({"name": name, "comment": comments[k]}));
    }
    Value::Object(out)
}

/// Where a body is now: its bounding box, in mm. A Move made with the standard tools shows here.
fn bbox(body: &str) -> Result<Value, PluginError> {
    let m = run("inspect.measure", json!({"bodies": [body]}))?;
    let b = &m["bodies"][0]["bbox"];
    let r = |v: &Value| vec3(v).map(|p| p.map(round6));
    Ok(json!({"min": r(&b["min"]), "max": r(&b["max"])}))
}

/// A warning for each of the run's features that is suppressed: an edit changes it, and nothing
/// shows until it is unsuppressed.
fn suppressed(design: &Design, ids: &[u64], warnings: &mut Vec<String>) {
    for f in ids.iter().filter_map(|id| design.feature(*id)).filter(|f| f.suppressed) {
        warnings.push(format!("{} is suppressed, so the change does not show until you unsuppress it", f.name));
    }
}

/// A sketch's points and curves: a hand edit changes them.
fn counts(design: &Design, sketch: u64) -> Value {
    design.sketch(sketch).map(|s| json!([s.2, s.3])).unwrap_or(Value::Null)
}

fn no_open_sketch(design: &Design) -> Result<(), PluginError> {
    if design.open_sketch {
        return Err(invalid("sketch", "a sketch is open for editing: finish it first, then run this again"));
    }
    Ok(())
}

fn feature_name(design: &Design, id: u64) -> String {
    design.feature(id).map(|f| f.name.clone()).unwrap_or_else(|| format!("feature {id}"))
}

/// A world axis when `v` lies along one (with the sign that makes the parameter that axis's
/// coordinate), else `v`; and the words for a parameter's comment.
fn axis(v: V3, along: &str) -> (V3, String) {
    for (i, name) in ["X", "Y", "Z"].iter().enumerate() {
        if (v[i].abs() - 1.0).abs() < 1e-9 {
            let mut e = [0.0; 3];
            e[i] = 1.0;
            return (e, format!("{name} coordinate"));
        }
    }
    (v, format!("Position along the face, {along},"))
}

/// One coordinate of the sketch's origin, over the position parameters: `a·x + b·y + c mm`.
fn origin_term(a: f64, x: &str, b: f64, y: &str, c: f64) -> String {
    let mut terms: Vec<String> = Vec::new();
    for (k, name) in [(a, x), (b, y)] {
        if k.abs() < 1e-12 {
            continue;
        }
        let k = round12(k);
        terms.push(if k == 1.0 { name.to_string() } else if k == -1.0 { format!("-{name}") } else { format!("{k} * {name}") });
    }
    let c = round12(c);
    if c != 0.0 || terms.is_empty() {
        terms.push(format!("{c} mm"));
    }
    terms.join(" + ").replace("+ -", "- ")
}

fn round12(x: f64) -> f64 {
    let r = (x * 1e12).round() / 1e12;
    if r == 0.0 { 0.0 } else { r }
}

fn count(n: usize) -> String {
    if n == 1 { "1 hole".into() } else { format!("{n} holes") }
}

fn f(s: &Value, key: &str) -> f64 {
    s[key].as_f64().unwrap_or(0.0)
}

fn id_of(reply: &Value, key: &str) -> Result<u64, PluginError> {
    reply[key].as_u64().ok_or_else(|| PluginError::Trap(format!("expected `{key}` in the reply: {reply}")))
}

fn pt2(v: &Value) -> Option<[f64; 2]> {
    let a = v.as_array()?;
    Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?])
}

fn sub3(a: V3, b: V3) -> V3 {
    crate::host::sub(a, b)
}

fn scale3(a: V3, k: f64) -> V3 {
    crate::host::scale(a, k)
}
