//! What a run leaves besides its features: its names, its parameters, and a record of its
//! settings in the plugin's own storage, so Edit can list it and change it later.
//!
//! The design is the source of truth. A record keeps the ids of the features a run made (ids
//! stay when a person renames a feature) and the settings the pattern was computed with; the
//! thickness, depth and position are read back from the design's parameters, the panel's size
//! from its outline sketch.

use crate::craft::plugin::types::PluginError;
use crate::host::{invalid, run};
use serde_json::{Map, Value, json};

/// The two kinds of thing a run makes.
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// A new plate, a body of its own.
    Panel,
    /// Holes cut into a face of a person's body.
    Cutout,
}

impl Kind {
    /// "Voronoi Panel" or "Voronoi Cutout": the start of every name a run of this kind gives.
    pub fn word(self) -> &'static str {
        match self {
            Kind::Panel => "Voronoi Panel",
            Kind::Cutout => "Voronoi Cutout",
        }
    }
    /// The key of this kind's records in storage, and the edit field that names one.
    pub fn key(self) -> &'static str {
        match self {
            Kind::Panel => "panels",
            Kind::Cutout => "cutouts",
        }
    }
    pub fn field(self) -> &'static str {
        match self {
            Kind::Panel => "panel",
            Kind::Cutout => "cutout",
        }
    }
    /// What a person calls it in a sentence.
    pub fn noun(self) -> &'static str {
        match self {
            Kind::Panel => "Voronoi panel",
            Kind::Cutout => "Voronoi cutout",
        }
    }
    /// The ribbon button that makes one.
    pub fn button(self) -> &'static str {
        match self {
            Kind::Panel => "Voronoi Panel",
            Kind::Cutout => "Voronoi Cutout",
        }
    }
}

/// The names one run gives its body, sketches, features, folder and parameters. Each carries the
/// run's number, so a second run never clashes with the first.
pub struct Names {
    pub kind: Kind,
    pub n: u64,
    /// "Voronoi Panel 1": the folder's name, and a panel's body's.
    pub name: String,
    /// A panel's outline sketch and the plate extruded from it.
    pub outline: String,
    pub plate: String,
    /// The sketch of the holes, and the cut made from it.
    pub pattern: String,
    pub holes: String,
    /// Parameter names: `VoronoiPanel1_thickness`, `VoronoiCutout1_depth`, `_x`, `_y`.
    pub thickness: String,
    pub depth: String,
    pub x: String,
    pub y: String,
}

impl Names {
    pub fn new(kind: Kind, n: u64) -> Names {
        let name = format!("{} {n}", kind.word());
        let prefix = format!("{}{n}", kind.word().replace(' ', ""));
        Names {
            kind,
            n,
            outline: format!("{name} outline"),
            plate: format!("{name} plate"),
            pattern: format!("{name} hole pattern"),
            holes: format!("{name} holes"),
            thickness: format!("{prefix}_thickness"),
            depth: format!("{prefix}_depth"),
            x: format!("{prefix}_x"),
            y: format!("{prefix}_y"),
            name,
        }
    }

    /// The feature names a run of this kind gives, in timeline order.
    pub fn features(&self) -> Vec<&String> {
        match self.kind {
            Kind::Panel => vec![&self.outline, &self.plate, &self.pattern, &self.holes],
            Kind::Cutout => vec![&self.pattern, &self.holes],
        }
    }

    pub fn parameters(&self) -> Vec<&String> {
        match self.kind {
            Kind::Panel => vec![&self.thickness],
            Kind::Cutout => vec![&self.depth, &self.x, &self.y],
        }
    }

    /// The comment a parameter is made with. It stays when a person renames the parameter in the
    /// Parameters table, so the parameter is found again by it.
    pub fn comment(&self, key: &str) -> String {
        match key {
            "thickness" => format!("Thickness of the plate of {}", self.name),
            "depth" => format!("How deep the holes of {} go", self.name),
            _ => format!("Position of the centre of {}", self.name),
        }
    }
}

/// The saved runs of one kind, by number.
pub fn records(kind: Kind) -> Result<Map<String, Value>, PluginError> {
    let got = run("storage.get", json!({}))?;
    let doc = if got["document"].is_object() { &got["document"] } else { &got["data"] };
    Ok(doc[kind.key()].as_object().cloned().unwrap_or_default())
}

pub fn save(kind: Kind, n: u64, record: Value) -> Result<(), PluginError> {
    run("storage.patch", json!({"patch": {kind.key(): {n.to_string(): record}}}))?;
    Ok(())
}

/// What the design holds now, from one `document.inspect`.
pub struct Design {
    pub bodies: Vec<String>,
    /// Each feature: id, name, and its error when it fails.
    pub features: Vec<Feature>,
    /// Each timeline folder: id, name, the feature ids in it.
    pub folders: Vec<(u64, String, Vec<u64>)>,
    /// Each sketch: id, plane `{origin, x_dir, y_dir}`, and how many points and curves it has.
    pub sketches: Vec<(u64, Value, u64, u64)>,
    pub params: Vec<Value>,
    /// The sketch open for editing, if any.
    pub open_sketch: bool,
}

pub struct Feature {
    pub id: u64,
    pub name: String,
    pub error: Option<String>,
    pub suppressed: bool,
}

impl Design {
    pub fn read() -> Result<Design, PluginError> {
        let d = run("document.inspect", json!({"bodies": "names", "timeline": "summary", "sketch_counts": true}))?;
        let list = |key: &str| d[key].as_array().cloned().unwrap_or_default();
        let bodies = list("bodies").iter().filter_map(|x| x.as_str().or_else(|| x["name"].as_str())).map(str::to_string).collect();
        let features = list("timeline")
            .iter()
            .filter_map(|f| {
                let error = match &f["error"] {
                    Value::Null => None,
                    Value::String(s) => Some(s.clone()),
                    e => Some(e.to_string()),
                };
                Some(Feature { id: f["id"].as_u64()?, name: f["name"].as_str()?.to_string(), error, suppressed: f["suppressed"] == json!(true) })
            })
            .collect();
        let folders = list("timeline_folders")
            .iter()
            .filter_map(|f| Some((f["id"].as_u64()?, f["name"].as_str()?.to_string(), f["features"].as_array()?.iter().filter_map(Value::as_u64).collect())))
            .collect();
        let sketches = list("sketches")
            .iter()
            .filter_map(|s| Some((s["id"].as_u64()?, s["plane"].clone(), s["points"].as_u64().unwrap_or(0), s["curves"].as_u64().unwrap_or(0))))
            .collect();
        Ok(Design { bodies, features, folders, sketches, params: list("params"), open_sketch: !d["active_sketch"].is_null() })
    }

    pub fn has(&self, feature: &str) -> bool {
        self.features.iter().any(|f| f.name == feature)
    }

    pub fn feature(&self, id: u64) -> Option<&Feature> {
        self.features.iter().find(|f| f.id == id)
    }

    pub fn folder_named(&self, name: &str) -> bool {
        self.folders.iter().any(|(_, n, _)| n == name)
    }

    /// The folder that holds a feature now, by id and name.
    pub fn folder_of(&self, feature: u64) -> Option<(u64, &str)> {
        self.folders.iter().find(|(_, _, fs)| fs.contains(&feature)).map(|(id, name, _)| (*id, name.as_str()))
    }

    pub fn sketch(&self, id: u64) -> Option<&(u64, Value, u64, u64)> {
        self.sketches.iter().find(|s| s.0 == id)
    }

    pub fn param(&self, name: &str) -> Option<&Value> {
        self.params.iter().find(|p| p["name"].as_str() == Some(name))
    }

    /// A parameter by its name, or, when a person renamed it, by its comment.
    pub fn param_of(&self, name: &str, comment: &str) -> Option<&Value> {
        self.param(name).or_else(|| self.params.iter().find(|p| p["comment"].as_str() == Some(comment) && p["model"] != json!(true)))
    }

    /// The features that fail now, by id.
    pub fn failing(&self) -> Vec<(u64, String, String)> {
        self.features.iter().filter_map(|f| Some((f.id, f.name.clone(), f.error.clone()?))).collect()
    }
}

/// The first number after the saved runs whose names are all free in the design.
pub fn next_number(kind: Kind, saved: &Map<String, Value>, design: &Design) -> u64 {
    let mut n = saved.keys().filter_map(|k| k.parse::<u64>().ok()).max().unwrap_or(0) + 1;
    loop {
        let names = Names::new(kind, n);
        let taken = names.parameters().iter().any(|p| design.param(p).is_some())
            || names.features().iter().any(|f| design.has(f))
            || design.folder_named(&names.name)
            || design.bodies.contains(&names.name);
        if !taken {
            return n;
        }
        n += 1;
    }
}

/// The number in a name such as "Voronoi Panel 2", "2" or 2.
pub fn number_of(kind: Kind, v: &Value) -> Option<u64> {
    match v {
        Value::Number(n) => n.as_u64(),
        Value::String(s) => {
            let s = s.trim();
            let rest = if s.len() >= kind.word().len() && s[..kind.word().len()].eq_ignore_ascii_case(kind.word()) { &s[kind.word().len()..] } else { s };
            rest.trim().parse().ok()
        }
        _ => None,
    }
}

/// The saved runs in number order.
pub fn sorted(saved: &Map<String, Value>) -> Vec<(u64, &Value)> {
    let mut out: Vec<(u64, &Value)> = saved.iter().filter_map(|(k, v)| Some((k.parse().ok()?, v))).collect();
    out.sort_by_key(|(n, _)| *n);
    out
}

/// The saved run that the edit field names, with its number; refused, listing what the design
/// has, when there is no such run.
pub fn chosen(kind: Kind, v: &Value, saved: &Map<String, Value>) -> Result<(u64, Value), PluginError> {
    let have: Vec<String> = sorted(saved).iter().map(|(n, _)| format!("{} {n}", kind.word())).collect();
    let listed = if have.is_empty() {
        format!("this design has no {} yet: make one with {} first", kind.noun(), kind.button())
    } else {
        format!("this design has {}", have.join(", "))
    };
    let field = kind.field();
    let n = match v {
        Value::Null => return Err(invalid(field, format!("name the {} to change; {listed}", kind.noun()))),
        Value::String(s) if s.trim().is_empty() => return Err(invalid(field, format!("name the {} to change; {listed}", kind.noun()))),
        v => number_of(kind, v).ok_or_else(|| invalid(field, format!("\"{}\" is not the name of a {}; {listed}", v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string()), kind.noun())))?,
    };
    match saved.get(&n.to_string()) {
        Some(rec) => Ok((n, rec.clone())),
        None => Err(invalid(field, format!("there is no {} {n}; {listed}", kind.word()))),
    }
}
