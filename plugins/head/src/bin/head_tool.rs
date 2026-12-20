//! head-tool: generates `plugin.json` directly from `src/settings.rs` and prints color tables.
//! Runs on the build machine, never inside SolidCraft.

use plugin::settings::{Choice, FIELDS, Kind};
use serde_json::{Map, Value, json};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("manifest") => println!("{}", serde_json::to_string_pretty(&manifest()).unwrap()),
        Some("colors") => {
            let list = |l: &[Choice]| -> Value {
                l.iter()
                    .filter_map(|c| Some((c.key.to_string(), json!(c.color?))))
                    .collect::<Map<_, _>>()
                    .into()
            };
            println!(
                "{}",
                json!({
                    "skin": list(&plugin::settings::SKIN),
                    "hair_color": list(&plugin::settings::HAIR_COLOR),
                    "glasses_color": list(&plugin::settings::GLASSES_COLOR),
                    "eye_color": list(&plugin::settings::EYE_COLOR),
                })
            );
        }
        _ => {
            eprintln!("usage: head-tool manifest | colors");
            std::process::exit(1);
        }
    }
}

/// Exact commands invoked by Head 0.2.0.
const COMMANDS: [&str; 20] = [
    "appearance.assign",
    "body.edge_lines",
    "body.rename",
    "document.inspect",
    "file.insert_mesh",
    "inspect.measure",
    "parameters.add",
    "parameters.change",
    "parameters.list",
    "plugin.preview",
    "solid.move",
    "solid.scale",
    "storage.get",
    "storage.patch",
    "timeline.delete",
    "timeline.dependents",
    "timeline.group",
    "timeline.move_to_group",
    "timeline.roll_to",
    "timeline.roll_to_end",
];

fn swatch_path(field: &str, key: &str) -> Option<String> {
    if key == "auto" {
        return None;
    }
    match field {
        "skin" | "hair_color" | "glasses_color" | "eye_color" => {
            Some(format!("swatches/{field}/{key}.png"))
        }
        _ => None,
    }
}

fn schema(edit: bool) -> Value {
    let mut props = Map::new();
    let mut section = "";
    for f in FIELDS.iter() {
        if !edit && f.key == "head" {
            continue;
        }
        let mut p = Map::new();
        p.insert("title".into(), json!(f.title));
        p.insert("description".into(), json!(f.description));
        match f.kind {
            Kind::Text => {
                p.insert("type".into(), json!("string"));
                if f.key == "head" {
                    p.insert("minLength".into(), json!(1));
                    p.insert("x-solidcraft-choices".into(), json!("hook"));
                } else {
                    p.insert("minLength".into(), json!(1));
                    p.insert("maxLength".into(), json!(160));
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
                        if let Some(path) = swatch_path(f.key, c.key) {
                            o["x-solidcraft-swatch"] = json!(path);
                        }
                        o
                    })
                    .collect();
                p.insert("oneOf".into(), Value::Array(options));
                if !edit {
                    p.insert("default".into(), json!(f.default_choice));
                }
            }
            Kind::Length => {
                p.insert("type".into(), json!("number"));
                p.insert("minimum".into(), json!(f.min));
                p.insert("maximum".into(), json!(f.max));
                if let Some(u) = f.unit {
                    p.insert("unit".into(), json!(u));
                }
                if !edit {
                    p.insert("default".into(), json!(f.default_num));
                }
            }
        }
        if f.section != section {
            p.insert("x-solidcraft-section".into(), json!(f.section));
            section = f.section;
        }
        if f.key == "eye_color" {
            let rule = json!({"field": "color_mode", "eq": "full"});
            p.insert(
                "x-solidcraft-visible-when".into(),
                if edit {
                    json!({"any": [{"not": {"field": "color_mode", "in": ["u1_4color", "full"]}}, rule]})
                } else {
                    rule
                },
            );
        }
        props.insert(f.key.into(), Value::Object(p));
    }

    let mut s = json!({
        "type": "object",
        "title": if edit { "Edit Head" } else { "Add Head" },
        "description": if edit {
            "Updates an existing head's size, colors, or mesh file in place. Later Move/Copy features stay intact."
        } else {
            "Imports a pre-generated figurine head (.obj + optional .head.json) from your granted heads folder as named bodies. Scales live with HeadN_size and defaults to 4-color Snapmaker U1 spools."
        },
        "x-solidcraft-icon": if edit { "icons/edit-head.svg" } else { "icons/head.svg" },
        "x-solidcraft-field-order": "declared",
        "x-solidcraft-preview": false,
        "x-solidcraft-submit-label": if edit { "Update head" } else { "Add head" },
        "additionalProperties": false,
        "properties": Value::Object(props),
    });
    if edit {
        s["required"] = json!(["head"]);
    } else {
        s["required"] = json!(["head_file"]);
    }
    s
}

fn manifest() -> Value {
    json!({
        "id": "head",
        "name": "Head",
        "version": env!("CARGO_PKG_VERSION"),
        "description": "Imports realistic multi-body figurine heads generated by tools/face-from-photo (.obj + optional .head.json) as named SolidCraft bodies with live HeadN_size scaling and Snapmaker U1 4-color support.",
        "min_host_version": "0.67.0",
        "updates": {"github": "avreymi-asraf/solidcraft-plugins"},
        "capabilities": ["commands@0.2", "dialog@0.1", "storage@0.1"],
        "runtime": {
            "module": "plugin.wasm",
            "data_format": 2,
            "limits": {"fuel": 400000000u64, "memory_mib": 64, "deadline_ms": 10000, "host_calls": 256},
            "commands": COMMANDS,
            "permissions": {
                "command_groups": ["file"],
                "files": [
                    {"name": "heads", "read": true, "write": false}
                ]
            },
            "ribbon_groups": [
                {"label": "Head", "icon": "icons/head.svg", "entries": ["add", "edit"]}
            ],
            "entries": [
                {"name": "add", "effect": "edit", "dialog_hook": true, "input_schema": schema(false)},
                {"name": "edit", "effect": "edit", "dialog_hook": true, "input_schema": schema(true)},
            ],
        },
    })
}
