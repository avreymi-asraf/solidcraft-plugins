//! Persisted head records (`storage@0.1`), design inspection, and live parameter lookup.
//!
//! The design itself (parameters, bodies, timeline) is the source of truth: `Edit` reads the
//! live size back from the Parameters table (matching by name, or by comment if renamed).

use crate::craft::plugin::types::PluginError;
use crate::host::{invalid, run};
use crate::settings::Settings;
use crate::sidecar::display_part_name;
use serde_json::{Map, Value, json};

/// Consistent names for one head instance (`Head 1`, `Head 2`, ...).
#[derive(Clone, Debug)]
pub struct Names {
    pub n: u64,
    pub group: String,
    pub mesh_feature: String,
    pub size_feature: String,
    pub place_feature: String,
    pub size_param: String,
}

impl Names {
    pub fn new(n: u64) -> Names {
        Names {
            n,
            group: format!("Head {n}"),
            mesh_feature: format!("Head {n} mesh"),
            size_feature: format!("Head {n} size"),
            place_feature: format!("Head {n} place"),
            size_param: format!("Head{n}_size"),
        }
    }

    pub fn size_comment(&self) -> String {
        format!("Height of Head {}, chin to the top of the head", self.n)
    }

    pub fn body_name(&self, part_key: &str) -> String {
        format!("{} {}", self.group, display_part_name(part_key))
    }

    pub fn known_bodies(&self) -> Vec<String> {
        ["head_skin", "eye_white", "eye_dark", "brows", "hair", "beard", "glasses", "lips"]
            .into_iter()
            .map(|p| self.body_name(p))
            .collect()
    }
}

/// The saved heads, keyed by head number as text.
pub fn heads() -> Result<Map<String, Value>, PluginError> {
    let got = run("storage.get", json!({}))?;
    let doc = if got["document"].is_object() { &got["document"] } else { &got["data"] };
    Ok(doc["heads"].as_object().cloned().unwrap_or_default())
}

pub fn save(n: u64, record: Value) -> Result<(), PluginError> {
    run("storage.patch", json!({"patch": {"heads": {n.to_string(): record}}}))?;
    Ok(())
}

/// Snapshot of the design's bodies, timeline features, and timeline folders.
pub struct Design {
    pub bodies: Vec<String>,
    pub features: Vec<(u64, String)>,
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
        let bodies = list("bodies")
            .iter()
            .filter_map(|x| x.as_str().or_else(|| x["name"].as_str()))
            .map(str::to_string)
            .collect();
        let features = list("timeline")
            .iter()
            .filter_map(|f| Some((f["id"].as_u64()?, f["name"].as_str()?.to_string())))
            .collect();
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

    pub fn has(&self, feature: &str) -> bool {
        self.features.iter().any(|(_, f)| f == feature)
    }

    pub fn has_body(&self, body: &str) -> bool {
        self.bodies.iter().any(|b| b == body)
    }

    pub fn folder(&self, name: &str) -> Option<u64> {
        self.folders.iter().find(|f| f.name == name).map(|f| f.id)
    }

    pub fn has_later(&self, own: &[String]) -> bool {
        let Some(last) = self.features.iter().rposition(|(_, n)| own.contains(n)) else {
            return false;
        };
        self.features[last + 1..].iter().any(|(_, n)| !own.contains(n))
    }

    pub fn holds_others(&self, folder: u64, own: &[String]) -> bool {
        let Some(f) = self.folders.iter().find(|f| f.id == folder) else {
            return false;
        };
        let foreign = f.features.iter().any(|id| !self.features.iter().any(|(i, name)| i == id && own.contains(name)));
        foreign || self.folders.iter().any(|g| g.parent == Some(folder))
    }
}

pub fn parameters() -> Result<Vec<Value>, PluginError> {
    Ok(run("parameters.list", json!({}))?["parameters"].as_array().cloned().unwrap_or_default())
}

pub fn find<'a>(params: &'a [Value], name: &str) -> Option<&'a Value> {
    params.iter().find(|p| p["name"].as_str() == Some(name))
}

/// Finds the head's size parameter by its name or, if renamed in the Parameters table, by comment.
pub fn size_parameter<'a>(names: &Names, params: &'a [Value]) -> Option<&'a Value> {
    find(params, &names.size_param).or_else(|| {
        let comment = names.size_comment();
        params.iter().find(|p| p["comment"].as_str() == Some(comment.as_str()))
    })
}

/// First head number whose names are all free in the design.
pub fn next_number(saved: &Map<String, Value>, params: &[Value], design: &Design) -> u64 {
    let mut n = saved.keys().filter_map(|k| k.parse::<u64>().ok()).max().unwrap_or(0) + 1;
    loop {
        let names = Names::new(n);
        let taken = find(params, &names.size_param).is_some()
            || design.folder(&names.group).is_some()
            || names.known_bodies().iter().any(|b| design.has_body(b))
            || [&names.mesh_feature, &names.size_feature, &names.place_feature].iter().any(|f| design.has(f));
        if !taken {
            return n;
        }
        n += 1;
    }
}

/// Parses a `head` selector: `"Head 2"`, `"2"`, or `2`.
pub fn number_of(v: &Value) -> Option<u64> {
    match v {
        Value::Number(n) => n.as_u64(),
        Value::String(s) => s.trim().trim_start_matches("Head").trim().parse().ok(),
        _ => None,
    }
}

pub fn sorted(saved: &Map<String, Value>) -> Vec<(u64, &Value)> {
    let mut out: Vec<(u64, &Value)> = saved.iter().filter_map(|(k, v)| Some((k.parse().ok()?, v))).collect();
    out.sort_by_key(|(n, _)| *n);
    out
}

pub fn present(n: u64, design: &Design) -> bool {
    let names = Names::new(n);
    design.has(&names.mesh_feature) || design.has_body(&names.body_name("head_skin"))
}

/// Resolves the requested head (or newest live head if omitted); refuses clearly if missing.
pub fn chosen(v: &Value, saved: &Map<String, Value>, design: &Design) -> Result<(u64, Value), PluginError> {
    let live: Vec<(u64, &Value)> = sorted(saved).into_iter().filter(|(n, _)| present(*n, design)).collect();
    let have: Vec<String> = live.iter().map(|(n, _)| format!("Head {n}")).collect();
    let listed = if have.is_empty() {
        "the design has no head yet: add one with Add Head first".to_string()
    } else {
        format!("the design has {}", have.join(", "))
    };
    let n = match v {
        Value::Null => match live.last() {
            Some((n, _)) => *n,
            None => return Err(invalid("head", listed)),
        },
        Value::String(s) if s.trim().is_empty() => match live.last() {
            Some((n, _)) => *n,
            None => return Err(invalid("head", listed)),
        },
        v => number_of(v).ok_or_else(|| {
            let shown = v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string());
            invalid("head", format!("`{shown}` is not a head name (use e.g. \"Head 1\"); {listed}"))
        })?,
    };
    match saved.get(&n.to_string()) {
        Some(rec) if present(n, design) => Ok((n, rec.clone())),
        Some(_) => Err(invalid(
            "head",
            format!("Head {n} is no longer in the design (its features were deleted or renamed). Add a new head instead; {listed}"),
        )),
        None => Err(invalid("head", format!("there is no Head {n}; {listed}"))),
    }
}

/// Saved settings merged with the live size value currently in the Parameters table.
pub fn current_settings(names: &Names, record: &Value, params: &[Value]) -> Settings {
    let mut s = Settings::read(&record["settings"], None, false).unwrap_or_else(|_| Settings::defaults());
    if let Some(mm) = size_parameter(names, params).and_then(|p| p["value"].as_f64()).filter(|x| x.is_finite() && (2.0..=300.0).contains(x)) {
        s.size = mm;
    }
    s
}

pub fn strings(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect()
}
