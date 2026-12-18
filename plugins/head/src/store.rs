//! What a head leaves in the design besides its features: its size parameter and a record of
//! its settings in the plugin's own storage, so Edit Head can list it and build it again. The
//! size lives in a parameter a person or an agent may change without the plugin; it is read back
//! from there, never from the record.
//!
//! A command that fails inside a plugin run fails the whole run, even when the plugin expects
//! the failure, so nothing here asks for a feature that may be gone: `Design` reads what the
//! design has once, and every check looks there.

use crate::craft::plugin::types::PluginError;
use crate::host::{invalid, run};
use crate::plan::Names;
use crate::settings::Settings;
use serde_json::{Map, Value, json};

/// The saved heads, by number.
pub fn heads() -> Result<Map<String, Value>, PluginError> {
    let got = run("storage.get", json!({}))?;
    let doc = if got["document"].is_object() { &got["document"] } else { &got["data"] };
    Ok(doc["heads"].as_object().cloned().unwrap_or_default())
}

pub fn save(n: u64, record: Value) -> Result<(), PluginError> {
    run("storage.patch", json!({"patch": {"heads": {n.to_string(): record}}}))?;
    Ok(())
}

/// What the design has now: its bodies, its features and its timeline folders.
pub struct Design {
    pub bodies: Vec<String>,
    features: Vec<(u64, String)>,
    folders: Vec<Folder>,
}

struct Folder {
    id: u64,
    name: String,
    features: Vec<u64>,
    parent: Option<u64>,
}

impl Design {
    pub fn read() -> Result<Design, PluginError> {
        let d = run("document.inspect", json!({"bodies": "names", "timeline": "summary"}))?;
        let list = |key: &str| d[key].as_array().cloned().unwrap_or_default();
        let bodies = list("bodies").iter().filter_map(|x| x.as_str().or_else(|| x["name"].as_str())).map(str::to_string).collect();
        let features = list("timeline").iter().filter_map(|f| Some((f["id"].as_u64()?, f["name"].as_str()?.to_string()))).collect();
        let folders = list("timeline_folders")
            .iter()
            .filter_map(|f| {
                Some(Folder {
                    id: f["id"].as_u64()?,
                    name: f["name"].as_str()?.to_string(),
                    features: f["features"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect(),
                    parent: f["parent"].as_u64(),
                })
            })
            .collect();
        Ok(Design { bodies, features, folders })
    }

    /// Whether the design has a feature of that name.
    pub fn has(&self, feature: &str) -> bool {
        self.features.iter().any(|(_, f)| f == feature)
    }

    pub fn has_body(&self, body: &str) -> bool {
        self.bodies.iter().any(|b| b == body)
    }

    /// The id of the timeline folder of that name.
    pub fn folder(&self, name: &str) -> Option<u64> {
        self.folders.iter().find(|f| f.name == name).map(|f| f.id)
    }

    /// Whether the history has a feature after the last of `own` (a person's move, join or other
    /// work done after the head).
    pub fn has_later(&self, own: &[String]) -> bool {
        let Some(last) = self.features.iter().rposition(|(_, n)| own.contains(n)) else { return false };
        self.features[last + 1..].iter().any(|(_, n)| !own.contains(n))
    }

    /// Whether the folder holds anything besides `own`: a feature or a folder a person put in it.
    pub fn holds_others(&self, folder: u64, own: &[String]) -> bool {
        let Some(f) = self.folders.iter().find(|f| f.id == folder) else { return false };
        let foreign = f.features.iter().any(|id| !self.features.iter().any(|(i, name)| i == id && own.contains(name)));
        foreign || self.folders.iter().any(|g| g.parent == Some(folder))
    }
}

/// The design's parameters, as `parameters.list` gives them.
pub fn parameters() -> Result<Vec<Value>, PluginError> {
    Ok(run("parameters.list", json!({}))?["parameters"].as_array().cloned().unwrap_or_default())
}

pub fn find<'a>(params: &'a [Value], name: &str) -> Option<&'a Value> {
    params.iter().find(|p| p["name"].as_str() == Some(name))
}

/// The head's size parameter as the design has it now: by its name, or, renamed in the
/// Parameters table, by its comment.
pub fn size_parameter<'a>(names: &Names, params: &'a [Value]) -> Option<&'a Value> {
    find(params, &names.size).or_else(|| {
        let comment = names.size_comment();
        params.iter().find(|p| p["comment"].as_str() == Some(comment.as_str()))
    })
}

/// The first number after the saved heads whose names are all free in the design.
pub fn next_number(saved: &Map<String, Value>, params: &[Value], design: &Design) -> u64 {
    let mut n = saved.keys().filter_map(|k| k.parse::<u64>().ok()).max().unwrap_or(0) + 1;
    loop {
        let names = Names::new(n);
        let taken = find(params, &names.size).is_some()
            || design.folder(&names.group).is_some()
            || names.bodies().iter().any(|b| design.has_body(b))
            || [names.of("skin"), names.of("section 1"), names.of("size")].iter().any(|f| design.has(f));
        if !taken {
            return n;
        }
        n += 1;
    }
}

/// The head a `head` field names: "Head 2", "2" or 2.
pub fn number_of(v: &Value) -> Option<u64> {
    match v {
        Value::Number(n) => n.as_u64(),
        Value::String(s) => s.trim().trim_start_matches("Head").trim().parse().ok(),
        _ => None,
    }
}

/// The saved heads in number order.
pub fn sorted(saved: &Map<String, Value>) -> Vec<(u64, &Value)> {
    let mut out: Vec<(u64, &Value)> = saved.iter().filter_map(|(k, v)| Some((k.parse().ok()?, v))).collect();
    out.sort_by_key(|(n, _)| *n);
    out
}

/// Whether a saved head is still in the design (its skin's loft is there).
pub fn present(n: u64, design: &Design) -> bool {
    design.has(&Names::new(n).of("skin"))
}

/// The saved head a `head` field names, with its number; the newest when it names none; refused
/// with the heads the design has when there is no such head.
pub fn chosen(v: &Value, saved: &Map<String, Value>, design: &Design) -> Result<(u64, Value), PluginError> {
    let live: Vec<(u64, &Value)> = sorted(saved).into_iter().filter(|(n, _)| present(*n, design)).collect();
    let have: Vec<String> = live.iter().map(|(n, _)| format!("Head {n}")).collect();
    let listed = if have.is_empty() { "the design has no head yet: add one with Add Head first".to_string() } else { format!("the design has {}", have.join(", ")) };
    let n = match v {
        Value::Null => match live.last() {
            Some((n, _)) => *n,
            None => return Err(invalid("head", listed)),
        },
        Value::String(s) if s.trim().is_empty() => match live.last() {
            Some((n, _)) => *n,
            None => return Err(invalid("head", listed)),
        },
        v => number_of(v).ok_or_else(|| invalid("head", format!("`{}` is not a head's name; {listed}", v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string()))))?,
    };
    match saved.get(&n.to_string()) {
        Some(rec) if present(n, design) => Ok((n, rec.clone())),
        Some(_) => Err(invalid("head", format!("Head {n} is no longer in the design: its features were deleted or renamed. Add a new head instead; {listed}"))),
        None => Err(invalid("head", format!("there is no Head {n}; {listed}"))),
    }
}

/// A saved head's settings, with the size as the design's parameter has it now.
pub fn current_settings(names: &Names, record: &Value, params: &[Value]) -> Settings {
    let saved = &record["settings"];
    let mut s = Settings::read(saved, None).unwrap_or_else(|_| Settings::defaults());
    if let Some(mm) = size_parameter(names, params).and_then(|p| p["value"].as_f64()) {
        let v = json!({"size": mm});
        if let Ok(with) = Settings::read(&v, Some(&s)) {
            s = with;
        }
    }
    s
}

/// The strings in a JSON list, such as a reply's feature names.
pub fn strings(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect()
}
