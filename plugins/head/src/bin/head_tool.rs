//! head-tool: the Head plugin's geometry on the build machine.
//!
//! - `head-tool script SETTINGS.json OUT.json [--n N] [--preview]` writes a `solidcraft-cli run`
//!   script that builds the head the plugin would (without its storage and folder).
//! - `head-tool landmarks SETTINGS.json` prints the face's 468 landmarks as built (life size,
//!   the head's frame), each field's ratio, and how many triangles folded.
//! - `head-tool code SETTINGS.json` prints the face code; `head-tool decode CODE` the fields.
//! - `head-tool averages` prints the average face's ratio for each measured field.
//! - `head-tool colors` prints the color of each skin, hair and eye color choice.
//! - `head-tool manifest` prints plugin.json, its forms made from the fields in `settings.rs`.

use plugin::face::{MEASURED, measure};
use plugin::plan::{Names, plan};
use plugin::settings::{Settings, decode};
use plugin::shape::Head;
use serde_json::{Value, json};

fn read_settings(path: &str) -> Settings {
    let text = if path == "-" { "{}".to_string() } else { std::fs::read_to_string(path).expect("read settings") };
    let v: Value = serde_json::from_str(&text).expect("settings JSON");
    match Settings::read(&v, None) {
        Ok(s) => s,
        Err(r) => {
            eprintln!("refused: {}: {}", r.field, r.reason);
            std::process::exit(2);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let flag = |name: &str| args.iter().position(|a| a == name);
    match args.get(1).map(String::as_str) {
        Some("script") => {
            let s = read_settings(&args[2]);
            let n = flag("--n").and_then(|i| args.get(i + 1)).and_then(|v| v.parse().ok()).unwrap_or(1);
            let preview = flag("--preview").is_some();
            let names = Names::new(n);
            let head = Head::new(&s);
            let p = plan(&head, &s, &names, preview);
            let mut cmds = vec![json!({"command": "parameters.add", "params": {"name": names.size, "expression": format!("{} mm", s.num("size")), "comment": names.size_comment()}})];
            for st in &p.steps {
                // The plugin joins split pieces here, seeing the design; a script cannot.
                if st.command != plugin::plan::GATHER {
                    cmds.push(json!({"command": st.command, "params": st.params}));
                }
            }
            cmds.push(json!({"command": "browser.visibility", "params": {"visible": false, "items": p.sketches}}));
            let bodies: Vec<&String> = p.bodies.iter().map(|(b, _)| b).collect();
            cmds.push(json!({"command": "body.edge_lines", "params": {"bodies": bodies, "show": false}}));
            cmds.push(json!({"command": "timeline.group", "params": {"name": names.group, "features": p.features}}));
            std::fs::write(&args[3], serde_json::to_string(&json!({"commands": cmds})).unwrap()).unwrap();
            eprintln!("{} commands ({} steps), camera {}", cmds.len(), p.steps.len(), p.camera);
        }
        Some("landmarks") => {
            let s = read_settings(&args[2]);
            let head = Head::new(&s);
            let pts: Vec<Value> = head.face.points.iter().map(|p| { let w = [p[0] / head.k, p[1] / head.k, p[2]]; json!([w[0], w[1], w[2]]) }).collect();
            let built: Vec<[f64; 3]> = head.face.points.iter().map(|p| [p[0] / head.k, p[1] / head.k, p[2]]).collect();
            let mut ratios = serde_json::Map::new();
            for (m, avg) in MEASURED.iter().zip(&head.face.average) {
                ratios.insert(m.key.into(), json!({"built": measure(m.key, &built), "average": avg}));
            }
            let crossing = head.crossing_fields().map(|(what, fields)| json!({"what": what, "fields": fields}));
            println!("{}", json!({"points": pts, "ratios": ratios, "folds": head.face.folds(), "crossing": crossing}));
        }
        Some("code") => println!("{}", read_settings(&args[2]).code()),
        Some("decode") => match decode(&args[2]) {
            Ok(fields) => {
                let m: serde_json::Map<String, Value> = fields.into_iter().map(|(k, v)| (k.to_string(), match v { plugin::settings::Val::Num(x) => json!(x), plugin::settings::Val::Pick(p) => json!(p) })).collect();
                println!("{}", Value::Object(m));
            }
            Err(r) => {
                eprintln!("refused: {}: {}", r.field, r.reason);
                std::process::exit(2);
            }
        },
        Some("manifest") => println!("{}", serde_json::to_string_pretty(&manifest()).unwrap()),
        Some("colors") => {
            let list = |l: &[plugin::settings::Choice]| -> Value { l.iter().map(|c| (c.key.to_string(), json!(c.color))).collect::<serde_json::Map<_, _>>().into() };
            println!("{}", json!({"skin": list(&plugin::settings::SKIN), "hair_color": list(&plugin::settings::HAIR_COLOR), "eye_color": list(&plugin::settings::EYE_COLOR)}));
        }
        Some("averages") => {
            let f = plugin::face::Face::average();
            let m: serde_json::Map<String, Value> = MEASURED.iter().zip(&f.average).map(|(m, a)| (m.key.to_string(), json!(a))).collect();
            println!("{}", Value::Object(m));
        }
        _ => {
            eprintln!("usage: head-tool script|landmarks|code|decode|averages|colors|manifest ...");
            std::process::exit(1);
        }
    }
}

/// Commands the plugin runs; the manifest allows exactly these.
const COMMANDS: [&str; 31] = [
    "appearance.assign", "body.edge_lines", "browser.visibility", "document.inspect", "parameters.add", "parameters.change", "parameters.list",
    "plugin.preview", "sketch.create", "sketch.line", "sketch.spline.fit_point", "solid.box", "solid.combine", "solid.cone", "solid.cylinder", "solid.dome", "solid.extrude",
    "solid.loft", "solid.mirror", "solid.move", "solid.remove", "solid.scale", "solid.sphere", "storage.get", "storage.patch", "timeline.delete",
    "timeline.dependents", "timeline.group", "timeline.move_to_group", "timeline.roll_to", "timeline.roll_to_end",
];

fn picture(field: &str, key: &str) -> Option<(&'static str, String)> {
    match field {
        "hair" | "beard" => Some(("x-solidcraft-image", format!("pictures/{field}/{key}.png"))),
        "skin" | "hair_color" | "eye_color" => Some(("x-solidcraft-swatch", format!("swatches/{field}/{key}.png"))),
        _ => None,
    }
}

/// When a field shows: (controller, values it shows for, or values it hides for).
fn visible_when(key: &str, edit: bool) -> Option<Value> {
    let (field, show, all): (&str, Vec<&str>, Vec<&str>) = match key {
        "eye_color" => ("eyes", vec!["whites"], vec!["dark", "whites"]),
        // Bald on top keeps the forehead bare whatever the hairline says.
        "hairline" => ("hair", vec!["buzz", "short", "medium", "long", "bun", "afro"], plugin::settings::HAIR.iter().map(|c| c.key).collect()),
        "ear_size" | "ears_out" => ("hair", vec!["none", "buzz", "short", "sides", "bun"], plugin::settings::HAIR.iter().map(|c| c.key).collect()),
        _ => return None,
    };
    let rule = json!({"field": field, "in": show});
    // In Edit the hook fills the controller; until it does, the field shows.
    Some(if edit { json!({"any": [{"not": {"field": field, "in": all}}, rule]}) } else { rule })
}

fn schema(edit: bool) -> Value {
    use plugin::settings::{FIELDS, Kind};
    let mut props = serde_json::Map::new();
    let mut section = "";
    let order: Vec<&plugin::settings::Field> = if edit {
        FIELDS.iter().filter(|f| f.key == "head").chain(FIELDS.iter().filter(|f| f.key != "head")).collect()
    } else {
        FIELDS.iter().filter(|f| f.key != "head").collect()
    };
    for f in order {
        let mut p = serde_json::Map::new();
        p.insert("title".into(), json!(f.title));
        p.insert("description".into(), json!(f.description));
        match f.kind {
            Kind::Text => {
                p.insert("type".into(), json!("string"));
                if f.key == "head" {
                    p.insert("minLength".into(), json!(1));
                    p.insert("x-solidcraft-choices".into(), json!("hook"));
                } else {
                    p.insert("maxLength".into(), json!(120));
                    if !edit {
                        p.insert("default".into(), json!(""));
                    }
                }
            }
            Kind::Choice => {
                p.insert("type".into(), json!("string"));
                let options: Vec<Value> = f
                    .choices
                    .iter()
                    .map(|c| {
                        let mut o = json!({"const": c.key, "title": c.title});
                        if !c.description.is_empty() {
                            o["description"] = json!(c.description);
                        }
                        if let Some((k, path)) = picture(f.key, c.key) {
                            o[k] = json!(path);
                        }
                        o
                    })
                    .collect();
                p.insert("oneOf".into(), Value::Array(options));
                if !edit {
                    p.insert("default".into(), json!(f.default_choice));
                }
            }
            _ => {
                p.insert("type".into(), json!("number"));
                p.insert("minimum".into(), json!(f.min));
                p.insert("maximum".into(), json!(f.max));
                if let Some(u) = f.unit {
                    p.insert("unit".into(), json!(u));
                }
                if !edit {
                    p.insert("default".into(), json!(f.default));
                }
            }
        }
        let heading = if f.key == "head" { "Head" } else { f.section };
        if heading != section {
            p.insert("x-solidcraft-section".into(), json!(heading));
            section = heading;
        }
        if let Some(rule) = visible_when(f.key, edit) {
            p.insert("x-solidcraft-visible-when".into(), rule);
        }
        props.insert(f.key.into(), Value::Object(p));
    }
    let mut s = json!({
        "type": "object",
        "title": if edit { "Edit Head" } else { "Add Head" },
        "description": if edit {
            "Changes a head in place. Change only what you want; a Move or other work added afterwards stays."
        } else {
            "A head and neck for a figure, one body per color, with a face set as differences from an average face or filled from a photo by a face code. Afterwards, change its height in Parameters or use Edit Head for the rest."
        },
        "x-solidcraft-icon": if edit { "icons/edit-head.svg" } else { "icons/head.svg" },
        "x-solidcraft-field-order": "declared",
        "x-solidcraft-submit-label": if edit { "Update head" } else { "Add head" },
        "properties": Value::Object(props),
    });
    if edit {
        s["required"] = json!(["head"]);
    }
    s
}

fn manifest() -> Value {
    json!({
        "id": "head",
        "name": "Head",
        "version": env!("CARGO_PKG_VERSION"),
        "description": "A head and neck for a small figure, with a face made to resemble someone: from fields, or from a photo with tools/face-from-photo. One body per color, ready for multi-color printing; each head stays editable.",
        "min_host_version": "0.67.0",
        "updates": {"github": "avreymi-asraf/solidcraft-plugins"},
        "capabilities": ["commands@0.2", "dialog@0.1", "storage@0.1"],
        "runtime": {
            "module": "plugin.wasm",
            "data_format": 1,
            "limits": {"fuel": 4000000000u64, "memory_mib": 64, "deadline_ms": 15000, "host_calls": 256},
            "commands": COMMANDS,
            "ribbon_groups": [{"label": "Head", "icon": "icons/head.svg", "entries": ["add", "edit"]}],
            "entries": [
                {"name": "add", "effect": "edit", "dialog_hook": true, "input_schema": schema(false)},
                {"name": "edit", "effect": "edit", "dialog_hook": true, "input_schema": schema(true)},
            ],
        },
    })
}
