//! Add Head and Edit Head for Head 0.2.0.
//!
//! Imports a pre-generated `.obj` mesh from the read-only `heads` folder via `file.insert_mesh`,
//! reads optional `<stem>.head.json` metadata via `files.read_file`, renames every imported body
//! to `Head N <part>`, scales parametrically via `HeadN_size`, places `Head 2+` cleanly beside
//! earlier heads, assigns colors (strictly ≤4 unique spool colors in `u1_4color` auto mode), hides
//! mesh edge lines, groups everything into one History folder `Head N`, and saves the record.

use crate::craft::plugin::types::PluginError;
use crate::host::{HEADS_GRANT, invalid, read_granted_file, round6, run};
use crate::settings::{self, Settings};
use crate::sidecar::{Sidecar, base_part_key, group_by_color, resolve_color, spool_colors_json};
use crate::store::{self, Design, Names};
use serde_json::{Value, json};

fn refusal(r: settings::Refusal) -> PluginError {
    invalid(&r.field, r.reason)
}

fn previewing() -> Result<bool, PluginError> {
    Ok(run("plugin.preview", json!({}))?["preview"].as_bool().unwrap_or(false))
}

/// Loads optional `<stem>.head.json` via `files.read_file`, falling back gracefully with a warning.
fn load_sidecar(stem: &str) -> Sidecar {
    let filename = format!("{stem}.head.json");
    match read_granted_file(&filename) {
        Ok(bytes) => match Sidecar::parse_bytes(&bytes) {
            Ok(sc) => sc,
            Err(err) => Sidecar::fallback_with_warning(format!(
                "Could not parse {filename} ({err}); using default colors and 10 mm reference height."
            )),
        },
        Err(_) => Sidecar::fallback_with_warning(format!(
            "No {filename} sidecar found in your heads folder; using default colors and 10 mm reference height. Run tools/face-from-photo to generate both files together."
        )),
    }
}

/// Calls `file.insert_mesh` directly (no 1 MiB WASM read-file limit on large OBJs).
fn insert_mesh(obj_file: &str, feature_name: &str) -> Result<Value, PluginError> {
    let grant_path = format!("grant:{HEADS_GRANT}/{obj_file}");
    run(
        "file.insert_mesh",
        json!({"path": grant_path, "units": "mm", "name": feature_name}),
    )
}

/// Computes a parametric X-offset factor (multiplied by `HeadN_size`) so Head 2+ sits cleanly
/// beside existing bodies in the design without overlapping.
fn compute_place_factor(design: &Design, size_mm: f64) -> Result<f64, PluginError> {
    if design.bodies.is_empty() {
        return Ok(0.0);
    }
    let measured = run("inspect.measure", json!({}))?;
    let mut max_x: Option<f64> = None;
    if let Some(bodies) = measured["bodies"].as_array() {
        for b in bodies {
            if let Some(x) = b["bbox"]["max"][0].as_f64().filter(|v| v.is_finite()) {
                max_x = Some(max_x.map_or(x, |cur| cur.max(x)));
            }
        }
    }
    let offset_mm = match max_x {
        Some(mx) => (mx + size_mm * 0.9).max(size_mm * 1.6),
        None => size_mm * 1.6,
    };
    Ok(round6((offset_mm / size_mm.max(0.1)).max(1.6)))
}

/// Adds a new head (`Head N`).
pub fn add_head(v: &Value) -> Result<Value, PluginError> {
    if v.get("head").is_some_and(|h| !h.is_null()) {
        return Err(invalid(
            "head",
            "Add Head creates a new head; to modify an existing one use Edit Head (entry `edit`) with {\"head\": \"Head N\"}.",
        ));
    }
    let s = Settings::read(v, None, true).map_err(refusal)?;
    let sidecar = load_sidecar(&s.stem);
    let preview = previewing()?;
    let design = Design::read()?;
    let saved = store::heads()?;
    let params = store::parameters()?;
    let names = Names::new(store::next_number(&saved, &params, &design));
    let place_factor = if saved.is_empty() && design.bodies.is_empty() {
        0.0
    } else {
        compute_place_factor(&design, s.size)?
    };
    let made = build_fresh(&names, &s, &sidecar, place_factor, None, None)?;
    if !preview {
        store::save(names.n, made.record(&s, place_factor))?;
    }
    Ok(made.reply(&s, preview, place_factor))
}

/// Edits an existing head in place.
/// - If `head_file` is unchanged and all recorded bodies exist, updates `HeadN_size` and/or
///   appearances directly without rebuilding timeline features (zero churn!).
/// - If `head_file` changed (or bodies are missing), checks `timeline.dependents`, rolls to the
///   head's last feature, deletes only its own group/features, rebuilds in place (preserving
///   existing `HeadN_size` name and placement offset), and rolls back to end so downstream
///   `Move/Copy` features remain intact!
pub fn edit_head(v: &Value) -> Result<Value, PluginError> {
    let saved = store::heads()?;
    let design = Design::read()?;
    let (n, record) = store::chosen(&v["head"], &saved, &design)?;
    let params = store::parameters()?;
    let mut names = Names::new(n);
    let size_param_name = store::size_parameter(&names, &params)
        .and_then(|p| p["name"].as_str())
        .map(str::to_string);
    if let Some(p) = &size_param_name {
        names.size_param = p.clone();
    }
    let base = store::current_settings(&names, &record, &params);
    let size_explicitly_given = v.get("size").is_some_and(|x| !x.is_null());
    let s = Settings::read(v, Some(&base), true).map_err(refusal)?;
    let sidecar = load_sidecar(&s.stem);
    let preview = previewing()?;
    let place_factor = record["place_factor"].as_f64().filter(|x| x.is_finite()).unwrap_or(0.0);

    let old_obj = base.obj_file.clone();
    let old_parts: Vec<(String, String)> = record["part_map"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| Some((p["part"].as_str()?.to_string(), p["body"].as_str()?.to_string())))
        .collect();
    let all_bodies_present = !old_parts.is_empty() && old_parts.iter().all(|(_, b)| design.has_body(b));
    let same_file = old_obj.eq_ignore_ascii_case(&s.obj_file);

    // Fast non-destructive path: only size and/or colors changed.
    if same_file && all_bodies_present {
        if size_explicitly_given || size_param_name.is_none() {
            upsert_size_param(&names, &params, size_param_name.as_deref(), s.size)?;
        }
        let mut warnings = sidecar.warnings.clone();
        let mut resolved_bodies = Vec::with_capacity(old_parts.len());
        for (part_key, body_name) in &old_parts {
            let color = resolve_color(part_key, &sidecar, &s);
            resolved_bodies.push((part_key.clone(), body_name.clone(), color));
        }
        let groups = apply_colors_and_edges(&resolved_bodies, &s, &mut warnings)?;
        let features = store::strings(&record["features"]);
        let group = record["group"].as_u64().or_else(|| design.folder(&names.group));
        let made = Made {
            names,
            group,
            features,
            bodies: resolved_bodies,
            spool_groups: groups,
            warnings,
            obj_file: s.obj_file.clone(),
        };
        if !preview {
            store::save(n, made.record(&s, place_factor))?;
        }
        return Ok(made.reply(&s, preview, place_factor));
    }

    // Full in-place rebuild path (swapping head_file or recovering missing bodies).
    let own: Vec<String> = store::strings(&record["features"]).into_iter().filter(|f| design.has(f)).collect();
    let Some(first) = own.first() else {
        return Err(invalid("head", format!("{} is no longer in the design: add a new head instead.", names.group)));
    };
    let deps = run("timeline.dependents", json!({"feature": first}))?;
    let taken: Vec<String> = store::strings(&deps["deleted_with_it"]).into_iter().filter(|f| !own.contains(f)).collect();
    if !taken.is_empty() {
        let list = taken.join(", ");
        return Err(invalid(
            "head",
            format!(
                "Edit rebuilds {}, which would delete downstream feature(s) {list}. Change the size in Parameters instead, or delete {list} first.",
                names.group
            ),
        ));
    }
    let has_later = design.has_later(&own);
    let last = own.last().cloned().unwrap_or_else(|| first.clone());
    run("timeline.roll_to", json!({"feature": last}))?;
    let folder = design.folder(&names.group);
    let keep = folder.filter(|id| design.holds_others(*id, &own));
    match (folder, keep) {
        (Some(id), None) => run("timeline.delete", json!({"groups": [id]}))?,
        _ => run("timeline.delete", json!({"features": own}))?,
    };
    let mut made = build_fresh(&names, &s, &sidecar, place_factor, keep, size_param_name.as_deref())?;
    if has_later && !old_parts.is_empty() {
        let new_names: Vec<&str> = made.bodies.iter().map(|(_, b, _)| b.as_str()).collect();
        let old_names: Vec<&str> = old_parts.iter().map(|(_, b)| b.as_str()).collect();
        let dropped: Vec<String> = old_parts
            .iter()
            .filter(|(_, old_b)| !new_names.contains(&old_b.as_str()))
            .map(|(_, old_b)| old_b.clone())
            .collect();
        let added: Vec<String> = made
            .bodies
            .iter()
            .filter(|(_, new_b, _)| !old_names.contains(&new_b.as_str()))
            .map(|(_, new_b, _)| new_b.clone())
            .collect();
        if !dropped.is_empty() {
            made.warnings.push(format!(
                "Swapping to {} removed {}; check any later feature that referenced them.",
                s.obj_file,
                dropped.join(", ")
            ));
        }
        if !added.is_empty() {
            made.warnings.push(format!(
                "Swapping to {} added {}; update any later Move/Copy or feature if it should include them.",
                s.obj_file,
                added.join(", ")
            ));
        }
    }
    run("timeline.roll_to_end", json!({}))?;
    if !preview {
        store::save(n, made.record(&s, place_factor))?;
    }
    Ok(made.reply(&s, preview, place_factor))
}

fn upsert_size_param(names: &Names, params: &[Value], existing: Option<&str>, size_mm: f64) -> Result<(), PluginError> {
    let expr = format!("{} mm", round6(size_mm));
    match existing.and_then(|p| store::find(params, p)) {
        Some(p) => {
            let pname = p["name"].as_str().unwrap_or(&names.size_param);
            if p["value"].as_f64().is_none_or(|cur| (cur - size_mm).abs() > 1e-9) {
                run("parameters.change", json!({"name": pname, "expression": expr}))?;
            }
        }
        None => {
            run(
                "parameters.add",
                json!({"name": names.size_param, "expression": expr, "comment": names.size_comment()}),
            )?;
        }
    }
    Ok(())
}

fn apply_colors_and_edges(
    bodies: &[(String, String, String)],
    s: &Settings,
    warnings: &mut Vec<String>,
) -> Result<Vec<(String, Vec<String>)>, PluginError> {
    let pairs: Vec<(String, String)> = bodies.iter().map(|(_, b, c)| (b.clone(), c.clone())).collect();
    let groups = group_by_color(&pairs);
    for (hex, body_list) in &groups {
        run("appearance.assign", json!({"bodies": body_list, "color": hex}))?;
    }
    if s.color_mode == "u1_4color" && groups.len() > 4 {
        warnings.push(format!(
            "Assigned {} unique colors because of explicit color overrides (Snapmaker U1 supports 4 spools per head). Set glasses_color to auto or switch color_mode to full.",
            groups.len()
        ));
    }
    let all_names: Vec<&str> = bodies.iter().map(|(_, b, _)| b.as_str()).collect();
    if !all_names.is_empty() {
        run("body.edge_lines", json!({"bodies": all_names, "show": false}))?;
    }
    Ok(groups)
}

fn build_fresh(
    names: &Names,
    s: &Settings,
    sidecar: &Sidecar,
    place_factor: f64,
    into: Option<u64>,
    existing_size_param: Option<&str>,
) -> Result<Made, PluginError> {
    let mut warnings = sidecar.warnings.clone();
    let inserted = insert_mesh(&s.obj_file, &names.mesh_feature)?;
    let raw_bodies = store::strings(&inserted["created_bodies"]);
    if raw_bodies.is_empty() {
        return Err(invalid(
            "head_file",
            format!("head_file `{}` imported no bodies: regenerate it with tools/face-from-photo.", s.obj_file),
        ));
    }

    let params = store::parameters()?;
    upsert_size_param(names, &params, existing_size_param, s.size)?;

    let mut features = vec![names.mesh_feature.clone()];
    let mut bodies: Vec<(String, String, String)> = Vec::with_capacity(raw_bodies.len());
    for raw in &raw_bodies {
        let part_key = base_part_key(raw).to_string();
        let target = names.body_name(&part_key);
        if raw != &target {
            run("body.rename", json!({"body": raw, "name": target}))?;
        }
        let color = resolve_color(&part_key, sidecar, s);
        bodies.push((part_key, target, color));
    }

    let body_names: Vec<String> = bodies.iter().map(|(_, b, _)| b.clone()).collect();
    let scale_expr = format!("{} / {} mm", names.size_param, round6(sidecar.size_mm));
    run(
        "solid.scale",
        json!({"bodies": body_names, "factor": scale_expr, "origin": [0, 0, 0], "name": names.size_feature}),
    )?;
    features.push(names.size_feature.clone());

    if place_factor.abs() > 1e-6 {
        let tx = format!("{} * {}", round6(place_factor), names.size_param);
        run(
            "solid.move",
            json!({"bodies": body_names, "translate": [tx, 0, 0], "name": names.place_feature}),
        )?;
        features.push(names.place_feature.clone());
    }

    let spool_groups = apply_colors_and_edges(&bodies, s, &mut warnings)?;

    let group = match into {
        Some(folder) => {
            run("timeline.move_to_group", json!({"features": features, "group": folder}))?;
            Some(folder)
        }
        None => run("timeline.group", json!({"name": names.group, "features": features}))?["group"].as_u64(),
    };

    Ok(Made {
        names: names.clone(),
        group,
        features,
        bodies,
        spool_groups,
        warnings,
        obj_file: s.obj_file.clone(),
    })
}

struct Made {
    names: Names,
    group: Option<u64>,
    features: Vec<String>,
    bodies: Vec<(String, String, String)>, // (part_key, renamed_body, hex_color)
    spool_groups: Vec<(String, Vec<String>)>,
    warnings: Vec<String>,
    obj_file: String,
}

impl Made {
    fn record(&self, s: &Settings, place_factor: f64) -> Value {
        let part_map: Vec<Value> = self
            .bodies
            .iter()
            .map(|(part, body, color)| json!({"part": part, "body": body, "color": color}))
            .collect();
        json!({
            "name": self.names.group,
            "settings": s.to_json(),
            "group": self.group,
            "features": self.features,
            "bodies": self.bodies.iter().map(|(_, b, _)| b).collect::<Vec<_>>(),
            "part_map": part_map,
            "place_factor": place_factor,
        })
    }

    fn reply(&self, s: &Settings, preview: bool, place_factor: f64) -> Value {
        let body_names: Vec<&str> = self.bodies.iter().map(|(_, b, _)| b.as_str()).collect();
        let tx = place_factor * s.size;
        let ty = 0.0;
        let tz = s.size * 0.55;
        let dist = (s.size * 2.4).max(8.0);
        let front_cam = json!({"target": [round6(tx), round6(ty), round6(tz)], "yaw": 0.0, "pitch": 0.06, "distance": round6(dist)});
        let tq_cam = json!({"target": [round6(tx), round6(ty), round6(tz)], "yaw": 0.52, "pitch": 0.12, "distance": round6(dist)});
        json!({
            "head": self.names.group,
            "folder": self.names.group,
            "folder_id": self.group,
            "bodies": body_names,
            "size_parameter": self.names.size_param,
            "size_mm": round6(s.size),
            "color_mode": s.color_mode,
            "spool_colors": spool_colors_json(&self.spool_groups),
            "head_file": self.obj_file,
            "preview": preview,
            "features": self.features,
            "settings": s.to_json(),
            "camera": {
                "front": front_cam,
                "three_quarter": tq_cam,
            },
            "warnings": self.warnings,
            "next": [
                {
                    "command": "parameters.change",
                    "params": {"name": self.names.size_param, "expression": format!("{} mm", round6(s.size * 1.5))},
                    "does": "Resizes the head live; the mesh scales proportionally."
                },
                {
                    "command": "head.edit",
                    "params": {"head": self.names.group, "color_mode": "u1_4color", "skin": "auto"},
                    "does": "Changes colors, size, or head_file in place while keeping later Move/Copy features."
                }
            ]
        })
    }
}
