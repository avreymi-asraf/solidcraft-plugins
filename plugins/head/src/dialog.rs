//! The forms' hook. Add Head: a pasted face code fills every field (as defaults, so a field the
//! person changed keeps their value), and a hint under Emphasis names any difference the head
//! cannot take that far. Edit Head: lists the design's heads and fills every field with the
//! chosen one's settings, the size as the Parameters table has it now. The hook only reads.

use crate::craft::plugin::types::PluginError;
use crate::face::MEASURED;
use crate::settings::{self, Val, decode};
use crate::store::{self, Design};
use crate::plan::Names;
use serde_json::{Map, Value, json};

fn val(v: &Val) -> Value {
    match v {
        Val::Num(x) => json!(x),
        Val::Pick(p) => json!(p),
    }
}

pub fn update(entry: &str, values: &Value) -> Result<Value, PluginError> {
    let mut reply = Map::new();
    if entry == "edit" {
        let saved = store::heads()?;
        let design = Design::read()?;
        let params = store::parameters()?;
        let live: Vec<(u64, &Value)> = store::sorted(&saved).into_iter().filter(|(n, _)| store::present(*n, &design)).collect();
        let Some(last) = live.last() else {
            return Ok(json!({"head": {"hint": "This design has no head yet: add one with the Head button first."}}));
        };
        let choices: Vec<Value> = live.iter().map(|(n, _)| json!({"const": format!("Head {n}"), "title": format!("Head {n}")})).collect();
        let wanted = store::number_of(&values["head"]);
        let (n, record) = live.iter().find(|(n, _)| Some(*n) == wanted).unwrap_or(last);
        reply.insert("head".into(), json!({"choices": choices, "default": format!("Head {n}")}));
        let names = Names::new(*n);
        let s = store::current_settings(&names, record, &params);
        for (k, v) in &s.values {
            reply.insert((*k).into(), json!({"default": val(v)}));
        }
    }
    // A face code fills the fields it holds.
    let code = values["face_code"].as_str().unwrap_or("").trim();
    if !code.is_empty() {
        match decode(code) {
            Ok(fields) => {
                let n = fields.len();
                for (k, v) in fields {
                    reply.insert(k.into(), json!({"default": val(&v)}));
                }
                reply.insert("face_code".into(), json!({"hint": format!("This code filled {n} fields below. A field you change keeps your value.")}));
            }
            Err(r) => {
                reply.insert("face_code".into(), json!({"hint": r.reason}));
            }
        }
    }
    // Differences that, times the emphasis, go past what the head takes.
    let e = values["emphasis"].as_f64().unwrap_or(1.0);
    let mut capped = Vec::new();
    for m in MEASURED.iter() {
        let v = values[m.key].as_f64().unwrap_or(0.0);
        if v * e < m.reach.0 || v * e > m.reach.1 {
            capped.push(settings::field(m.key).map(|f| f.title).unwrap_or(m.key).to_string());
        }
    }
    if !capped.is_empty() {
        reply.insert("emphasis".into(), json!({"hint": format!("At this emphasis the head stops short of what {} ask for: it takes them as far as it can.", capped.join(", "))}));
    }
    Ok(Value::Object(reply))
}
