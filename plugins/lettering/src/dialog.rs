//! The Edit Lettering dialog: lists the design's letterings and fills every field with the
//! chosen one's settings, the words, size and depth as the Parameters table has them now. The
//! hook only reads; Add Lettering needs none, its preview shows the result itself.

use crate::craft::plugin::types::PluginError;
use crate::place;
use crate::store::{self, Design, Names};
use serde_json::{Map, Value, json};

/// The fields the hook fills from a saved lettering. The picks (`place`, `edge`) stay empty:
/// left empty, the lettering keeps its face and edge.
const FIELDS: [&str; 16] = [
    "text", "size", "letter_spacing", "font", "style", "relief", "depth", "line", "direction", "radius", "position", "letters", "gap", "show_line", "line_width", "line_length",
];

pub fn update(entry: &str, values: &Value) -> Result<Value, PluginError> {
    if entry != "edit" {
        return Ok(json!({}));
    }
    let saved = store::letterings()?;
    let params = store::parameters()?;
    let design = Design::read()?;
    let mut choices = Vec::new();
    let mut live = Vec::new();
    for (n, record) in store::sorted(&saved) {
        let names = Names::new(n).with_parameters(&params);
        if !design.has(&names.relief) {
            continue;
        }
        let settings = store::current_settings(&names, record, &params);
        let words = settings["text"].as_str().unwrap_or("").replace('\n', " ");
        let words: String = if words.chars().count() > 40 { words.chars().take(39).chain(['…']).collect() } else { words };
        choices.push(json!({"const": names.group, "title": format!("{} · {}", names.group, words)}));
        live.push((names, settings));
    }
    let Some(last) = live.last() else {
        return Ok(json!({"lettering": {"hint": "This design has no lettering yet: add one with the Lettering button first."}}));
    };
    let wanted = store::number_of(&values["lettering"]);
    let (names, settings) = live.iter().find(|(names, _)| Some(names.n) == wanted).unwrap_or(last);
    let mut reply = Map::new();
    reply.insert("lettering".into(), json!({"choices": choices, "default": names.group}));
    // SolidCraft fills the first pick field with the face selected when the dialog opens, so
    // Move to can start filled. A hint under it says what that does; the preview shows it. (A
    // `value` that empties it would also undo every spot the person clicks: the hook is called
    // with the same values either way.)
    if values["place"].as_array().is_some_and(|a| !a.is_empty()) {
        reply.insert("place".into(), json!({"hint": "The words move to this spot. Clear it to keep them where they are."}));
    } else if let Some(at) = place::shown(names, &params, &design) {
        reply.insert("place".into(), json!({"hint": format!("Left empty, the words stay where they are: {at} in the Parameters table.")}));
    }
    for key in FIELDS {
        if let Some(v) = settings.get(key)
            && !v.is_null()
        {
            reply.insert(key.into(), json!({"default": v}));
        }
    }
    Ok(Value::Object(reply))
}
