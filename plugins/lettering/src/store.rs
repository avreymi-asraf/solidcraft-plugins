//! What a lettering leaves in the design besides its features: its names, its parameters and a
//! record of its settings in the plugin's own storage, so Edit Lettering can list it and build
//! it again. The words, size and depth live in parameters, which a person or an agent may change
//! without the plugin; they are read back from there, never from the record.
//!
//! A command that fails inside a plugin run fails the whole run, even when the plugin expects
//! the failure, so nothing here asks for a feature that may be gone: `Design` reads what the
//! design has once, and every check looks there.

use crate::craft::plugin::types::PluginError;
use crate::host::{invalid, run};
use serde_json::{Map, Value, json};

/// The names one lettering gives its timeline folder, features and parameters. Each carries the
/// lettering's number, so a second lettering never clashes with the first.
pub struct Names {
    pub n: u64,
    pub group: String,
    pub sketch: String,
    pub relief: String,
    pub plane: String,
    pub text: String,
    pub size: String,
    pub depth: String,
    /// Which way straight words read (`Lettering1_direction`); where the words are is in
    /// `place.rs`, by axis.
    pub direction: String,
}

impl Names {
    pub fn new(n: u64) -> Names {
        Names {
            n,
            group: format!("Lettering {n}"),
            sketch: format!("Lettering {n} sketch"),
            relief: format!("Lettering {n} relief"),
            plane: format!("Lettering {n} plane"),
            text: format!("Lettering{n}_text"),
            size: format!("Lettering{n}_size"),
            depth: format!("Lettering{n}_depth"),
            direction: format!("Lettering{n}_direction"),
        }
    }

    /// The comment each of the lettering's parameters is made with. It stays when a person
    /// renames the parameter in the Parameters table, and finds it again.
    pub fn comment(&self, key: &str) -> String {
        match key {
            "text" => format!("The words of Lettering {}", self.n),
            "size" => format!("Capital height of Lettering {}", self.n),
            "direction" => format!("Lettering {}, direction: which way the words read, in degrees: 0 left to right, 90 upward, 180 upside down", self.n),
            _ => format!("How far Lettering {} stands out or sinks in", self.n),
        }
    }

    /// These names with the parameters' names as the design has them now: a parameter a person
    /// renamed is found by its comment, so the lettering keeps using it.
    pub fn with_parameters(mut self, params: &[Value]) -> Names {
        for key in ["text", "size", "depth", "direction"] {
            let comment = self.comment(key);
            let name = match key {
                "text" => &mut self.text,
                "size" => &mut self.size,
                "direction" => &mut self.direction,
                _ => &mut self.depth,
            };
            if find(params, name).is_none()
                && let Some(found) = params.iter().find(|p| p["comment"].as_str() == Some(comment.as_str())).and_then(|p| p["name"].as_str())
            {
                *name = found.to_string();
            }
        }
        self
    }
}

/// The saved letterings, by number.
pub fn letterings() -> Result<Map<String, Value>, PluginError> {
    let got = run("storage.get", json!({}))?;
    let doc = if got["document"].is_object() { &got["document"] } else { &got["data"] };
    Ok(doc["letterings"].as_object().cloned().unwrap_or_default())
}

pub fn save(n: u64, record: Value) -> Result<(), PluginError> {
    run("storage.patch", json!({"patch": {"letterings": {n.to_string(): record}}}))?;
    Ok(())
}

/// What the design has now: its bodies, its features, its timeline folders and where each
/// sketch lies.
pub struct Design {
    pub bodies: Vec<String>,
    /// Each feature's id and name.
    features: Vec<(u64, String)>,
    folders: Vec<Folder>,
    /// Each sketch's plane, `{origin, x_dir, y_dir}`, by the sketch's name.
    planes: Vec<(String, Value)>,
    /// How many curves each sketch has, by its name.
    curves: Vec<(String, u64)>,
}

struct Folder {
    id: u64,
    name: String,
    features: Vec<u64>,
    parent: Option<u64>,
}

impl Design {
    pub fn read() -> Result<Design, PluginError> {
        let d = run("document.inspect", json!({"bodies": "names", "timeline": "summary", "sketch_counts": true}))?;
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
        let planes = list("sketches").iter().filter_map(|s| Some((s["name"].as_str()?.to_string(), s["plane"].clone()))).collect();
        let curves = list("sketches").iter().filter_map(|s| Some((s["name"].as_str()?.to_string(), s["curves"].as_u64()?))).collect();
        Ok(Design { bodies, features, folders, planes, curves })
    }

    /// Whether the design has a feature of that name.
    pub fn has(&self, feature: &str) -> bool {
        self.features.iter().any(|(_, f)| f == feature)
    }

    /// The id of the timeline folder of that name.
    pub fn folder(&self, name: &str) -> Option<u64> {
        self.folders.iter().find(|f| f.name == name).map(|f| f.id)
    }

    /// Whether the folder holds anything besides `own`: a feature or a folder a person put in it.
    pub fn holds_others(&self, folder: u64, own: &[String]) -> bool {
        let Some(f) = self.folders.iter().find(|f| f.id == folder) else { return false };
        let foreign = f.features.iter().any(|id| !self.features.iter().any(|(i, name)| i == id && own.contains(name)));
        foreign || self.folders.iter().any(|g| g.parent == Some(folder))
    }

    /// The plane a sketch lies on now.
    pub fn plane(&self, sketch: &str) -> Option<&Value> {
        self.planes.iter().find(|(name, _)| name == sketch).map(|(_, plane)| plane)
    }

    /// How many curves a sketch has now.
    pub fn curves(&self, sketch: &str) -> Option<u64> {
        self.curves.iter().find(|(name, _)| name == sketch).map(|(_, n)| *n)
    }
}

/// The design's parameters, as `parameters.list` gives them.
pub fn parameters() -> Result<Vec<Value>, PluginError> {
    Ok(run("parameters.list", json!({}))?["parameters"].as_array().cloned().unwrap_or_default())
}

pub fn find<'a>(params: &'a [Value], name: &str) -> Option<&'a Value> {
    params.iter().find(|p| p["name"].as_str() == Some(name))
}

/// The first number after the saved letterings whose names are all free in the design.
pub fn next_number(saved: &Map<String, Value>, params: &[Value], design: &Design) -> u64 {
    let mut n = saved.keys().filter_map(|k| k.parse::<u64>().ok()).max().unwrap_or(0) + 1;
    loop {
        let names = Names::new(n);
        let taken = [&names.text, &names.size, &names.depth, &names.direction].iter().any(|p| find(params, p).is_some())
            || crate::place::KEYS.iter().any(|k| find(params, &crate::place::name(n, k)).is_some())
            || [&names.sketch, &names.relief, &names.plane].iter().any(|f| design.has(f))
            || design.folder(&names.group).is_some();
        if !taken {
            return n;
        }
        n += 1;
    }
}

/// The lettering a `lettering` field names: "Lettering 2", "2" or 2.
pub fn number_of(v: &Value) -> Option<u64> {
    match v {
        Value::Number(n) => n.as_u64(),
        Value::String(s) => s.trim().trim_start_matches("Lettering").trim().parse().ok(),
        _ => None,
    }
}

/// The saved lettering a `lettering` field names, with its number; refused with the names the
/// design has when there is no such lettering.
pub fn chosen(v: &Value, saved: &Map<String, Value>) -> Result<(u64, Value), PluginError> {
    let have: Vec<String> = sorted(saved).iter().map(|(n, _)| format!("Lettering {n}")).collect();
    let listed = if have.is_empty() { "the design has no lettering yet: add one first".to_string() } else { format!("the design has {}", have.join(", ")) };
    let n = match v {
        Value::Null => return Err(invalid("lettering", format!("name the lettering to change; {listed}"))),
        v => number_of(v).ok_or_else(|| invalid("lettering", format!("`{}` is not a lettering's name; {listed}", text_of(v))))?,
    };
    match saved.get(&n.to_string()) {
        Some(rec) => Ok((n, rec.clone())),
        None => Err(invalid("lettering", format!("there is no Lettering {n}; {listed}"))),
    }
}

/// The saved letterings in number order.
pub fn sorted(saved: &Map<String, Value>) -> Vec<(u64, &Value)> {
    let mut out: Vec<(u64, &Value)> = saved.iter().filter_map(|(k, v)| Some((k.parse().ok()?, v))).collect();
    out.sort_by_key(|(n, _)| *n);
    out
}

/// The strings in a JSON list, such as a reply's feature names.
pub fn strings(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect()
}

fn text_of(v: &Value) -> String {
    v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string())
}

/// A saved lettering's settings with the words, size and depth as the design's parameters have
/// them now.
pub fn current_settings(names: &Names, record: &Value, params: &[Value]) -> Value {
    let mut settings = record["settings"].clone();
    if !settings.is_object() {
        settings = json!({});
    }
    // Saved before Letter spacing existed (0.1.0): none.
    if settings.get("letter_spacing").is_none() {
        settings["letter_spacing"] = json!(0);
    }
    if let Some(p) = find(params, &names.text)
        && let Some(t) = p["text"].as_str()
    {
        settings["text"] = json!(t);
    }
    for (key, name) in [("size", &names.size), ("depth", &names.depth)] {
        if let Some(x) = find(params, name).and_then(|p| p["value"].as_f64()) {
            settings[key] = json!(x);
        }
    }
    // Straight words turn with their direction parameter.
    if settings["line"].as_str().is_none_or(|l| l == "straight")
        && let Some(x) = find(params, &names.direction).and_then(|p| p["value"].as_f64())
    {
        settings["direction"] = json!(crate::host::round6(x.rem_euclid(360.0)));
    }
    settings
}
