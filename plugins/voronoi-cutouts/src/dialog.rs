//! While a dialog is open: under Cells, how many holes the settings give and how much of the
//! area they open; in the Edit dialogs, the list of panels or cutouts to choose from, every field
//! filled with the chosen one's settings as the design has them now. The hook has 10 million
//! instructions, so the preview relaxes the pattern less on big ones and says it is an estimate.

use crate::craft::plugin::types::PluginError;
use crate::make;
use crate::settings::{self, CUT_FIELDS, NO_HOLE, NO_HOLE_WINDOW, PANEL_FIELDS};
use crate::store::{self, Design, Kind, Names};
use crate::voronoi;
use serde_json::{Map, Value, json};

/// What the dialog hook computes exactly: cells × (relaxation passes + 1).
const HOOK_CELL_PASSES: usize = 300;

pub fn update(entry: &str, values: &Value) -> Result<Value, PluginError> {
    match entry {
        "panel" => Ok(hint(Kind::Panel, values)),
        "cut" => Ok(hint(Kind::Cutout, values)),
        "edit" => edit(Kind::Panel, values),
        "edit-cutout" => edit(Kind::Cutout, values),
        _ => Ok(json!({})),
    }
}

/// The preview under Cells, or a value's problem under its own field.
fn hint(kind: Kind, values: &Value) -> Value {
    match preview(kind, values) {
        Ok(text) => json!({"cells": {"hint": text}}),
        Err(PluginError::InvalidInput(f)) => json!({f.field: {"hint": f.reason}}),
        Err(_) => json!({}),
    }
}

fn preview(kind: Kind, v: &Value) -> Result<String, PluginError> {
    let (mut pattern, whole, of) = match kind {
        Kind::Panel => {
            let s = settings::panel(v)?;
            (settings::panel_pattern(&s)?, s["width"].as_f64().unwrap_or(1.0) * s["height"].as_f64().unwrap_or(1.0), "plate")
        }
        Kind::Cutout => {
            let s = settings::cutout(v)?;
            let p = settings::cutout_pattern(&s)?;
            let whole = p.width * p.height;
            (p, whole, "window")
        }
    };
    let full = pattern.relax;
    pattern.relax = pattern.relax.min((HOOK_CELL_PASSES / pattern.cells).saturating_sub(1));
    let about = if pattern.relax < full { "about " } else { "" };
    let holes = voronoi::holes(&pattern);
    if holes.is_empty() {
        return Err(crate::host::invalid("cells", if kind == Kind::Panel { NO_HOLE } else { NO_HOLE_WINDOW }));
    }
    let open: f64 = holes.iter().map(|h| h.area).sum();
    let count = match holes.len() {
        1 => "1 hole".to_string(),
        n => format!("{n} holes"),
    };
    Ok(format!("{about}{count}, {about}{:.0} % of the {of} open", 100.0 * open / whole))
}

/// The Edit dialog: the choice of what to change, and every field filled from it.
fn edit(kind: Kind, values: &Value) -> Result<Value, PluginError> {
    let field = kind.field();
    let saved = store::records(kind)?;
    let design = Design::read()?;
    let mut choices = Vec::new();
    let mut live = Vec::new();
    for (n, record) in store::sorted(&saved) {
        let ids: Vec<u64> = record["features"].as_object().into_iter().flatten().filter_map(|(_, id)| id.as_u64()).collect();
        if ids.is_empty() || ids.iter().any(|id| design.feature(*id).is_none()) {
            continue;
        }
        let name = Names::new(kind, n).name;
        let s = &record["settings"];
        let title = format!("{name} · {} × {} mm, {} cells", num(&s["width"]), num(&s["height"]), num(&s["cells"]));
        choices.push(json!({"const": name, "title": title}));
        live.push((n, record.clone()));
    }
    let Some(last) = live.last() else {
        return Ok(json!({field: {"hint": format!("This design has no {} yet: make one with the {} button first.", kind.noun(), kind.button())}}));
    };
    // SolidCraft refuses a value outside the hook's choices with its own words. A program may
    // name one by its number ("2"), or one that isn't there: let it through, so the entry
    // takes "2" and refuses the rest in plain words, listing what the design has.
    if let Some(given) = values[field].as_str()
        && !given.trim().is_empty()
        && !choices.iter().any(|c| c["const"].as_str() == Some(given))
    {
        choices.push(json!({"const": given, "title": given}));
    }
    let wanted = store::number_of(kind, &values[field]);
    let (n, record) = live.iter().find(|(n, _)| Some(*n) == wanted).unwrap_or(last).clone();
    let mut reply = Map::new();
    let (current, hand_edited, fields): (Value, bool, &[&str]) = match kind {
        Kind::Panel => {
            let c = make::current_panel(n, record, &design)?;
            (c.settings, c.hand_edited, &PANEL_FIELDS)
        }
        Kind::Cutout => {
            let c = make::current_cutout(n, record, &design)?;
            (c.settings, c.hand_edited, &CUT_FIELDS)
        }
    };
    let mut chosen = json!({"choices": choices, "default": Names::new(kind, n).name});
    if hand_edited {
        chosen["hint"] = json!("Its hole pattern sketch was changed by hand: a change to the pattern draws it again, and those changes go.");
    }
    reply.insert(field.into(), chosen);
    for key in fields {
        if let Some(v) = current.get(*key)
            && !v.is_null()
        {
            reply.insert((*key).into(), json!({"default": v}));
        }
    }
    let merged = settings::overlay(&current, values, fields);
    match preview(kind, &merged) {
        Ok(text) => {
            reply.entry("cells").or_insert_with(|| json!({}))["hint"] = json!(text);
        }
        Err(PluginError::InvalidInput(f)) => {
            reply.entry(f.field.clone()).or_insert_with(|| json!({}))["hint"] = json!(f.reason);
        }
        Err(_) => {}
    }
    Ok(Value::Object(reply))
}

fn num(v: &Value) -> String {
    match v.as_f64() {
        Some(x) if x.fract() == 0.0 => format!("{x:.0}"),
        Some(x) => format!("{x}"),
        None => "?".into(),
    }
}
