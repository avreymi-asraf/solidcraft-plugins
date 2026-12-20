//! Dialog hook for Head 0.2.0.
//!
//! Validates `head_file` syntax and `size` range, returns a clear contextual hint (since desktop
//! dialog live previews run without folder grants and are disabled), and for Edit Head populates
//! the head dropdown and saved defaults (with the live size from the Parameters table).

use crate::craft::plugin::types::PluginError;
use crate::settings::normalize_head_file;
use crate::store::{self, Design, Names};
use serde_json::{Map, Value, json};

pub fn update(entry: &str, values: &Value) -> Result<Value, PluginError> {
    let mut reply = Map::new();
    let mut active_file = values["head_file"].as_str().unwrap_or("").trim().to_string();
    let mut active_size = values["size"].as_f64().unwrap_or(10.0);
    let mut active_mode = values["color_mode"].as_str().unwrap_or("u1_4color").to_string();

    if entry == "edit" {
        let saved = store::heads()?;
        let design = Design::read()?;
        let params = store::parameters()?;
        let live: Vec<(u64, &Value)> = store::sorted(&saved)
            .into_iter()
            .filter(|(n, _)| store::present(*n, &design))
            .collect();
        let Some(last) = live.last() else {
            return Ok(json!({
                "head": {"hint": "This design has no head yet: add one with the Head button first."}
            }));
        };
        let choices: Vec<Value> = live
            .iter()
            .map(|(n, _)| json!({"const": format!("Head {n}"), "title": format!("Head {n}")}))
            .collect();
        let wanted = store::number_of(&values["head"]);
        let (n, record) = live.iter().find(|(n, _)| Some(*n) == wanted).unwrap_or(last);
        reply.insert("head".into(), json!({"choices": choices, "default": format!("Head {n}")}));
        let names = Names::new(*n);
        let s = store::current_settings(&names, record, &params);
        if active_file.is_empty() {
            active_file = s.head_file.clone();
        }
        if values.get("size").is_none_or(Value::is_null) {
            active_size = s.size;
        }
        if values.get("color_mode").is_none_or(Value::is_null) {
            active_mode = s.color_mode.clone();
        }
        reply.insert("head_file".into(), json!({"default": s.head_file}));
        reply.insert("size".into(), json!({"default": s.size}));
        reply.insert("color_mode".into(), json!({"default": s.color_mode}));
        reply.insert("skin".into(), json!({"default": s.skin}));
        reply.insert("hair_color".into(), json!({"default": s.hair_color}));
        reply.insert("glasses_color".into(), json!({"default": s.glasses_color}));
        reply.insert("eye_color".into(), json!({"default": s.eye_color}));
    }

    let mode_label = if active_mode == "full" {
        "full-color mode"
    } else {
        "4-color Snapmaker U1 mode"
    };
    let action_label = if entry == "edit" { "Update head" } else { "Add head" };

    if !active_file.is_empty() {
        match normalize_head_file(&active_file) {
            Ok((stem, _obj)) => {
                let size_text = if (active_size - active_size.round()).abs() < 1e-6 {
                    format!("{}", active_size.round() as i64)
                } else {
                    format!("{active_size:.1}")
                };
                if !(2.0..=300.0).contains(&active_size) {
                    reply.insert(
                        "size".into(),
                        json!({"hint": format!("Size must be between 2 and 300 mm (got {size_text} mm).")}),
                    );
                }
                let hint = format!(
                    "Imports {stem}.obj at {size_text} mm in {mode_label}. Run {action_label} to build (file previews aren't supported)."
                );
                reply.insert("head_file".into(), json!({"hint": hint}));
            }
            Err(r) => {
                reply.insert("head_file".into(), json!({"hint": r.reason}));
            }
        }
    } else if entry == "add" {
        reply.insert(
            "head_file".into(),
            json!({"hint": "Enter a stem or .obj filename from your granted heads folder (for example harris-1 or harris-1.obj)."}),
        );
    }

    Ok(Value::Object(reply))
}
