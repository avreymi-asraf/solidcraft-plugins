//! Add Head and Edit Head. Both end in `build`, which runs the plan of `plan.rs` and tidies up:
//! one timeline folder, the sketches out of sight, the size as a parameter, the settings saved.
//! The dialog's preview runs the same code on a scratch copy of the design (`plugin.preview`
//! says so), with the color-tidying booleans left out; in an Edit of a head with features after
//! it, the preview builds the head in full, so those features find all its bodies.
//!
//! A command that fails inside a plugin run fails the whole run with SolidCraft's own message,
//! so every check happens before the first command that changes the design: the fields are read
//! and checked, the face is solved and checked for folds, the names are checked to be free.

use crate::craft::plugin::types::PluginError;
use crate::face::MEASURED;
use crate::host::{invalid, round6, run};
use crate::plan::{GATHER, Names, Plan, plan};
use crate::settings::{self, Settings};
use crate::shape::{H_LIFE, Head};
use crate::store::{self, Design};
use serde_json::{Value, json};

fn refusal(r: settings::Refusal) -> PluginError {
    invalid(&r.field, r.reason)
}

/// Whether this run is the dialog's preview.
fn previewing() -> Result<bool, PluginError> {
    Ok(run("plugin.preview", json!({}))?["preview"].as_bool().unwrap_or(false))
}

/// Add Head: a new head, numbered after the ones the design has.
pub fn add_head(v: &Value) -> Result<Value, PluginError> {
    if v.get("head").is_some_and(|h| !h.is_null()) {
        return Err(invalid("head", "Add Head makes a new head; to change Head N use Edit Head (entry edit) with {\"head\": \"Head N\"}"));
    }
    let s = Settings::read(v, None).map_err(refusal)?;
    let preview = previewing()?;
    let design = Design::read()?;
    let saved = store::heads()?;
    let params = store::parameters()?;
    let names = Names::new(store::next_number(&saved, &params, &design));
    let made = build(&names, &s, preview, preview, None, None, &design.bodies)?;
    if !preview {
        store::save(names.n, made.record(&s))?;
    }
    Ok(made.reply(&s))
}

/// Edit Head: the fields given change, the rest stay; the head is built again in its own place
/// in the history, so features made after it (a move, a join) still come after.
pub fn edit_head(v: &Value) -> Result<Value, PluginError> {
    let saved = store::heads()?;
    let design = Design::read()?;
    let (n, record) = store::chosen(&v["head"], &saved, &design)?;
    let params = store::parameters()?;
    let mut names = Names::new(n);
    let size_param = store::size_parameter(&names, &params).and_then(|p| p["name"].as_str()).map(str::to_string);
    if let Some(p) = &size_param {
        names.size = p.clone();
    }
    let base = store::current_settings(&names, &record, &params);
    let s = Settings::read(v, Some(&base)).map_err(refusal)?;
    let preview = previewing()?;

    // Edit takes away only the head's own features. A feature a person built on them would go
    // too, so that is refused; anything a person put in the head's folder stays there.
    let own: Vec<String> = store::strings(&record["features"]).into_iter().filter(|f| design.has(f)).collect();
    let Some(first) = own.first() else {
        return Err(invalid("head", format!("{} is no longer in the design: add a new head instead", names.group)));
    };
    let deps = run("timeline.dependents", json!({"feature": first}))?;
    let taken: Vec<String> = store::strings(&deps["deleted_with_it"]).into_iter().filter(|f| !own.contains(f)).collect();
    if !taken.is_empty() {
        let list = taken.join(", ");
        return Err(invalid(
            "head",
            format!("Edit builds {} again, and that would delete {list} too: it is built on the head. Change the size in the Parameters table instead, or delete {list} first", names.group),
        ));
    }
    let last = own.last().cloned().unwrap_or_else(|| first.clone());
    // The quick preview's bodies are not quite the head's (the neck and ears stand apart), so a
    // feature after the head, such as a person's move of its bodies, would take only some of them
    // and leave the rest where the head was. With later features the preview builds it in full.
    let quick = preview && !design.has_later(&own);
    run("timeline.roll_to", json!({"feature": last}))?;
    let folder = design.folder(&names.group);
    let keep = folder.filter(|id| design.holds_others(*id, &own));
    match (folder, keep) {
        (Some(id), None) => run("timeline.delete", json!({"groups": [id]}))?,
        _ => run("timeline.delete", json!({"features": own}))?,
    };
    let made = build(&names, &s, preview, quick, keep, size_param.as_deref(), &design.bodies)?;
    run("timeline.roll_to_end", json!({}))?;
    if !preview {
        store::save(n, made.record(&s))?;
    }
    Ok(made.reply(&s))
}

/// What a build made, for the reply and the saved record.
struct Made {
    names: Names,
    plan: Plan,
    group: Option<u64>,
    warnings: Vec<String>,
    preview: bool,
    head_size: (f64, f64),
}

/// `quick`: the preview's plan, without the booleans that only tidy the colors. `before`: the
/// bodies the design had before this run, which are never taken for pieces.
fn build(names: &Names, s: &Settings, preview: bool, quick: bool, into: Option<u64>, size_param: Option<&str>, before: &[String]) -> Result<Made, PluginError> {
    let head = Head::new(s);
    if head.face.folds() > 0 {
        // The fields furthest toward their ends are the ones to name.
        let e = s.num("emphasis");
        let mut far: Vec<(&str, f64, f64)> = MEASURED
            .iter()
            .map(|m| {
                let v = s.num(m.key);
                let end = if v * e >= 0.0 { m.reach.1 } else { -m.reach.0 };
                (m.key, v, (v * e).abs() / end.max(1e-9))
            })
            .filter(|f| f.1 != 0.0)
            .collect();
        far.sort_by(|a, b| b.2.total_cmp(&a.2));
        let title = |k: &str| settings::field(k).map(|x| x.title).unwrap_or("Emphasis");
        let emphasis = if e > 1.0 { ", or lower Emphasis" } else { "" };
        let (field, reason) = match far.as_slice() {
            [] => ("emphasis", "the face folds over itself: lower Emphasis".to_string()),
            [(k, v, _)] => (*k, format!("the face folds over itself with {} at {}: make it smaller{emphasis}", title(k), round6(*v))),
            [(k, v, _), (k2, v2, _), ..] => (*k, format!("the face folds over itself with {} at {} and {} at {} together: make one of them smaller{emphasis}", title(k), round6(*v), title(k2), round6(*v2))),
        };
        return Err(invalid(field, reason));
    }
    if let Some((what, fields)) = head.crossing_fields() {
        let e = s.num("emphasis");
        let field = fields.iter().copied().max_by(|a, b| (s.num(a) * e).abs().total_cmp(&(s.num(b) * e).abs())).unwrap_or("emphasis");
        let titles: Vec<&str> = fields.iter().map(|f| settings::field(f).map(|x| x.title).unwrap_or(f)).collect();
        let (last, rest) = titles.split_last().unwrap_or((&"", &[]));
        let list = if rest.is_empty() { last.to_string() } else { format!("{} or {last}", rest.join(", ")) };
        let emphasis = if e > 1.0 { ", or lower Emphasis" } else { "" };
        return Err(invalid(field, format!("with these differences {what}: make {list} smaller{emphasis}")));
    }
    let mut warnings = Vec::new();
    let e = s.num("emphasis");
    for m in MEASURED.iter() {
        let asked = s.num(m.key) * e;
        if asked < m.reach.0 || asked > m.reach.1 {
            let title = settings::field(m.key).map(|f| f.title).unwrap_or(m.key);
            let unit = if m.key == "eye_tilt" { " degrees" } else { "%" };
            let most = if asked < m.reach.0 { m.reach.0 } else { m.reach.1 };
            warnings.push(format!("{title} times Emphasis asks for {}{unit}; the head is built with {}{unit}, the most it takes", round6(asked), most));
        }
    }
    if s.pick("eyes") == "whites" && s.num("size") < 15.0 {
        warnings.push(format!("Whites and iris on a head {} mm high gives irises under 0.5 mm across: Dark eyes print better below 15 mm", s.num("size")));
    }
    if shape_hides_ears(s) {
        warnings.push("The hair covers the ears, so the head has none".into());
    }

    // The size parameter: added, or set again (a renamed one keeps its name).
    let params = store::parameters()?;
    let expression = format!("{} mm", round6(s.num("size")));
    match size_param.and_then(|p| store::find(&params, p)) {
        Some(p) => {
            let name = p["name"].as_str().unwrap_or(&names.size).to_string();
            if p["value"].as_f64().is_none_or(|v| (v - s.num("size")).abs() > 1e-9) {
                run("parameters.change", json!({"name": name, "expression": expression}))?;
            }
        }
        None => {
            run("parameters.add", json!({"name": names.size, "expression": expression, "comment": names.size_comment()}))?;
        }
    }

    let mut p = plan(&head, s, names, quick);
    let mut joined = Vec::new();
    for step in &p.steps {
        if step.command == GATHER {
            joined = gather(&store::strings(&step.params["bodies"]), before)?;
        } else {
            run(step.command, step.params.clone())?;
        }
    }
    p.features.extend(joined);
    run("browser.visibility", json!({"visible": false, "items": p.sketches}))?;
    let bodies: Vec<&String> = p.bodies.iter().map(|(b, _)| b).collect();
    run("body.edge_lines", json!({"bodies": bodies, "show": false}))?;
    let group = match into {
        Some(folder) => {
            run("timeline.move_to_group", json!({"features": p.features, "group": folder}))?;
            Some(folder)
        }
        None => run("timeline.group", json!({"name": names.group, "features": p.features}))?["group"].as_u64(),
    };
    let scale = s.num("size") / H_LIFE;
    let (w, _) = head.face_size();
    Ok(Made { names: names.clone(), plan: p, group, warnings, preview, head_size: (w * scale, (H_LIFE + head.neck_length) * scale) })
}

/// Joins back into each body the pieces a cut split it into ("<body> (1)" and on, new in this
/// run), so the head keeps exactly its named bodies. Returns the features it made.
fn gather(bodies: &[String], before: &[String]) -> Result<Vec<String>, PluginError> {
    let now = Design::read()?.bodies;
    let mut made = Vec::new();
    for body in bodies {
        let prefix = format!("{body} (");
        let pieces: Vec<&String> = now
            .iter()
            // A piece is a body the cut made: not one that was there before, and not one of the
            // plan's own (the mirrored ear, "Head 1 ear (2)", stays apart in the preview).
            .filter(|n| n.strip_prefix(&prefix).and_then(|r| r.strip_suffix(')')).is_some_and(|k| k.parse::<u32>().is_ok()) && !before.contains(n) && !bodies.contains(n))
            .collect();
        if !pieces.is_empty() {
            let name = format!("{body} pieces");
            run("solid.combine", json!({"target": body, "tools": pieces, "operation": "join", "touching": "one_body", "name": name}))?;
            made.push(name);
        }
    }
    Ok(made)
}

fn shape_hides_ears(s: &Settings) -> bool {
    crate::shape::hair_style(s.pick("hair")).is_some_and(|h| h.covers_ears)
}

impl Made {
    fn record(&self, s: &Settings) -> Value {
        json!({
            "name": self.names.group,
            "settings": s.to_json(),
            "group": self.group,
            "features": self.plan.features,
            "bodies": self.plan.bodies.iter().map(|(b, _)| b).collect::<Vec<_>>(),
        })
    }

    /// The reply an agent reads: what was made, the settings it was made with (so a caller sees
    /// what an edit kept and changed), and the calls that change it.
    fn reply(&self, s: &Settings) -> Value {
        let size = s.num("size");
        let what = |b: &str| b.strip_prefix(&format!("{} ", self.names.group)).unwrap_or(b).to_string();
        let bodies: Vec<Value> = self.plan.bodies.iter().map(|(b, c)| json!({"body": b, "part": what(b), "color": c})).collect();
        json!({
            "head": self.names.group,
            "preview": self.preview,
            "bodies": bodies,
            "folder": self.group,
            "features": self.plan.features.len(),
            "parameters": {"size": self.names.size},
            "size": {"head_height_mm": round6(size), "face_width_mm": round6(self.head_size.0), "with_neck_mm": round6(self.head_size.1)},
            "settings": s.to_json(),
            "face_code": s.code(),
            "warnings": self.warnings,
            "next": [
                {"command": "parameters.change", "params": {"name": self.names.size, "expression": format!("{} mm", round6(size * 1.5))}, "does": "makes the head larger or smaller; the head follows"},
                {"command": "head.edit", "params": {"head": self.names.group, "hair": "long", "nose_length": 10}, "does": "changes anything else, in the head's own place in the history. MCP: call_command id `head.edit` with {approval, params: <these params>}; a script: plugin.run with entry edit and these params"},
                {"does": "fills the face from a photo: python tools/face-from-photo/face_from_photo.py photo.jpg prints the fields and a face code to pass as face_code"}
            ],
            "look": {
                "camera": self.plan.camera,
                "does": "a picture of the head, three-quarter from the front: MCP `screenshot` with this `camera`, or `solidcraft-cli snapshot <design> --camera '<camera as JSON>' --out look.png`",
            },
        })
    }
}
