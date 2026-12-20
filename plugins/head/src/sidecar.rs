//! Optional `<stem>.head.json` v2 sidecar parser and color resolver.
//!
//! Enforces strict ≤4 unique spool colors in `u1_4color` mode when using auto colors (merging
//! `lips` into `head_skin`'s color if both exist in the `.obj`). If the sidecar is missing or
//! unreadable, falls back gracefully to a safe default palette with a warning.

use crate::settings::{Settings, choice_hex};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

pub const DEFAULT_SKIN_HEX: &str = "#d29c74";
pub const DEFAULT_WHITE_HEX: &str = "#f3f1ec";
pub const DEFAULT_DARK_HEX: &str = "#1d1a18";
pub const DEFAULT_HAIR_HEX: &str = "#3a271b";
pub const DEFAULT_LIPS_HEX: &str = "#b86b5e";
pub const DEFAULT_IRIS_HEX: &str = "#3a271b";

#[derive(Clone, Debug)]
pub struct Sidecar {
    pub size_mm: f64,
    pub u1_skin: String,
    pub u1_white: String,
    pub u1_dark: String,
    pub u1_hair: String,
    pub body_colors_u1: BTreeMap<String, String>,
    pub body_colors_full: BTreeMap<String, String>,
    pub hair_color_trait: String,
    pub warnings: Vec<String>,
}

impl Default for Sidecar {
    fn default() -> Self {
        Self {
            size_mm: 10.0,
            u1_skin: DEFAULT_SKIN_HEX.into(),
            u1_white: DEFAULT_WHITE_HEX.into(),
            u1_dark: DEFAULT_DARK_HEX.into(),
            u1_hair: DEFAULT_HAIR_HEX.into(),
            body_colors_u1: BTreeMap::new(),
            body_colors_full: BTreeMap::new(),
            hair_color_trait: String::new(),
            warnings: Vec::new(),
        }
    }
}

fn norm_hex(s: &str) -> Option<String> {
    let t = s.trim();
    if t.len() == 7 && t.starts_with('#') && t[1..].bytes().all(|b| b.is_ascii_hexdigit()) {
        Some(t.to_ascii_lowercase())
    } else {
        None
    }
}

fn read_hex_map(v: &Value) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    if let Some(obj) = v.as_object() {
        for (k, val) in obj {
            if let Some(h) = val.as_str().and_then(norm_hex) {
                out.insert(k.clone(), h);
            }
        }
    }
    out
}

impl Sidecar {
    pub fn parse_bytes(bytes: &[u8]) -> Result<Sidecar, String> {
        let v: Value = serde_json::from_slice(bytes).map_err(|e| format!("invalid JSON: {e}"))?;
        if !v.is_object() {
            return Err("sidecar JSON must be an object".into());
        }
        let mut sc = Sidecar::default();
        if let Some(sz) = v["size_mm"].as_f64().filter(|x| x.is_finite() && *x > 0.1) {
            sc.size_mm = sz;
        }
        let u1 = &v["u1_colors"];
        if let Some(h) = u1["skin"].as_str().and_then(norm_hex) {
            sc.u1_skin = h;
        }
        if let Some(h) = u1["white"].as_str().and_then(norm_hex) {
            sc.u1_white = h;
        }
        if let Some(h) = u1["dark"].as_str().and_then(norm_hex) {
            sc.u1_dark = h;
        }
        if let Some(h) = u1["hair"].as_str().and_then(norm_hex) {
            sc.u1_hair = h;
        }
        sc.body_colors_u1 = read_hex_map(&v["body_colors"]["u1_4color"]);
        sc.body_colors_full = read_hex_map(&v["body_colors"]["full"]);
        if let Some(hc) = v["traits"]["hair_color"].as_str() {
            sc.hair_color_trait = hc.to_string();
        }
        if let Some(arr) = v["warnings"].as_array() {
            for w in arr {
                if let Some(s) = w.as_str() {
                    if !s.trim().is_empty() {
                        sc.warnings.push(s.to_string());
                    }
                }
            }
        }
        Ok(sc)
    }

    pub fn fallback_with_warning(msg: String) -> Sidecar {
        let mut sc = Sidecar::default();
        sc.warnings.push(msg);
        sc
    }
}

/// Strips SolidCraft's automatic duplicate suffix `" (2)"`, `" (3)"`, etc. from an imported body name.
pub fn base_part_key(raw_body: &str) -> &str {
    let trimmed = raw_body.trim();
    if let Some(open) = trimmed.rfind(" (") {
        let rest = &trimmed[open + 2..];
        if let Some(num) = rest.strip_suffix(')') {
            if !num.is_empty() && num.bytes().all(|b| b.is_ascii_digit()) {
                return &trimmed[..open];
            }
        }
    }
    trimmed
}

/// User-facing body part suffix matching `docs/plugin-interface-principles.md`.
pub fn display_part_name(part_key: &str) -> String {
    match part_key {
        "head_skin" => "skin".into(),
        "eye_white" => "eye whites".into(),
        "eye_dark" => "eyes dark".into(),
        "brows" => "brows".into(),
        "hair" => "hair".into(),
        "beard" => "beard".into(),
        "glasses" => "glasses".into(),
        "lips" => "lips".into(),
        other => other.replace('_', " "),
    }
}

fn light_hair_key(key: &str) -> bool {
    matches!(key, "white" | "gray")
}

/// Resolves the hex color for a single body part key (e.g. `"head_skin"`, `"lips"`),
/// applying user swatch overrides and `u1_4color` vs `full` rules.
pub fn resolve_color(part_key: &str, sc: &Sidecar, s: &Settings) -> String {
    let is_u1 = s.color_mode == "u1_4color";
    let skin_override = choice_hex("skin", &s.skin);
    let hair_override = choice_hex("hair_color", &s.hair_color);
    let glasses_override = choice_hex("glasses_color", &s.glasses_color);
    let eye_override = if is_u1 { None } else { choice_hex("eye_color", &s.eye_color) };

    let skin_hex = skin_override
        .map(str::to_string)
        .or_else(|| {
            if is_u1 {
                sc.body_colors_u1.get("head_skin").cloned()
            } else {
                sc.body_colors_full.get("head_skin").cloned().or_else(|| sc.body_colors_u1.get("head_skin").cloned())
            }
        })
        .unwrap_or_else(|| sc.u1_skin.clone());

    let white_hex = if is_u1 {
        sc.body_colors_u1.get("eye_white").cloned().unwrap_or_else(|| sc.u1_white.clone())
    } else {
        sc.body_colors_full.get("eye_white").cloned().unwrap_or_else(|| sc.u1_white.clone())
    };

    let dark_hex = sc.u1_dark.clone();

    let hair_hex = hair_override
        .map(str::to_string)
        .or_else(|| {
            if is_u1 {
                sc.body_colors_u1.get("hair").cloned()
            } else {
                sc.body_colors_full.get("hair").cloned().or_else(|| sc.body_colors_u1.get("hair").cloned())
            }
        })
        .unwrap_or_else(|| sc.u1_hair.clone());

    let effective_hair_light = if s.hair_color != "auto" {
        light_hair_key(&s.hair_color)
    } else {
        light_hair_key(&sc.hair_color_trait)
    };

    match part_key {
        "head_skin" => skin_hex,
        // Strictly share skin color in U1 4-color mode so total spools stay ≤4 even when lips exist in the OBJ.
        "lips" => {
            if is_u1 {
                skin_hex
            } else {
                sc.body_colors_full.get("lips").cloned().unwrap_or_else(|| DEFAULT_LIPS_HEX.into())
            }
        }
        "eye_white" => white_hex,
        "eye_dark" => {
            if is_u1 {
                sc.body_colors_u1.get("eye_dark").cloned().unwrap_or(dark_hex)
            } else {
                eye_override
                    .map(str::to_string)
                    .or_else(|| sc.body_colors_full.get("eye_dark").cloned())
                    .unwrap_or_else(|| DEFAULT_IRIS_HEX.into())
            }
        }
        "hair" => hair_hex,
        "beard" => hair_override
            .map(str::to_string)
            .or_else(|| {
                if is_u1 {
                    sc.body_colors_u1.get("beard").cloned()
                } else {
                    sc.body_colors_full.get("beard").cloned().or_else(|| sc.body_colors_u1.get("beard").cloned())
                }
            })
            .unwrap_or(hair_hex),
        "brows" => {
            if let Some(h) = hair_override {
                if is_u1 && effective_hair_light { dark_hex } else { h.to_string() }
            } else if is_u1 {
                sc.body_colors_u1
                    .get("brows")
                    .cloned()
                    .unwrap_or_else(|| if effective_hair_light { dark_hex } else { hair_hex })
            } else {
                sc.body_colors_full
                    .get("brows")
                    .cloned()
                    .or_else(|| sc.body_colors_u1.get("brows").cloned())
                    .unwrap_or(hair_hex)
            }
        }
        "glasses" => glasses_override
            .map(str::to_string)
            .or_else(|| {
                if is_u1 {
                    sc.body_colors_u1.get("glasses").cloned()
                } else {
                    sc.body_colors_full.get("glasses").cloned().or_else(|| sc.body_colors_u1.get("glasses").cloned())
                }
            })
            .unwrap_or(dark_hex),
        _ => {
            let map = if is_u1 { &sc.body_colors_u1 } else { &sc.body_colors_full };
            map.get(part_key).cloned().unwrap_or(dark_hex)
        }
    }
}

/// Groups resolved `(body_name, hex)` pairs by hex color for compact `spool_colors` reporting
/// and minimal `appearance.assign` calls.
pub fn group_by_color(bodies: &[(String, String)]) -> Vec<(String, Vec<String>)> {
    let mut order: Vec<String> = Vec::new();
    let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (name, hex) in bodies {
        let h = hex.to_ascii_lowercase();
        if !map.contains_key(&h) {
            order.push(h.clone());
        }
        map.entry(h).or_default().push(name.clone());
    }
    order.into_iter().map(|h| {
        let list = map.remove(&h).unwrap_or_default();
        (h, list)
    }).collect()
}

pub fn spool_colors_json(groups: &[(String, Vec<String>)]) -> Value {
    let mut arr = Vec::with_capacity(groups.len());
    for (color, bodies) in groups {
        let mut obj = Map::new();
        obj.insert("color".into(), json!(color));
        obj.insert("bodies".into(), json!(bodies));
        arr.push(Value::Object(obj));
    }
    Value::Array(arr)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_sidecar() -> Sidecar {
        let raw = r##"{
            "version": 2,
            "name": "frost-2",
            "obj": "frost-2.obj",
            "size_mm": 10.0,
            "color_mode": "u1_4color",
            "bodies": ["head_skin", "eye_white", "eye_dark", "brows", "hair", "beard", "glasses", "lips"],
            "u1_colors": {"skin": "#c99778", "white": "#f3f1ec", "dark": "#1d1a18", "hair": "#5a3a22"},
            "body_colors": {
                "u1_4color": {
                    "head_skin": "#c99778", "eye_white": "#f3f1ec", "eye_dark": "#1d1a18",
                    "brows": "#5a3a22", "hair": "#5a3a22", "beard": "#5a3a22", "glasses": "#1d1a18"
                },
                "full": {
                    "head_skin": "#c99778", "eye_white": "#f3f1ec", "eye_dark": "#4a6f9a",
                    "brows": "#5a3a22", "hair": "#5a3a22", "beard": "#5a3a22", "glasses": "#1d1a18", "lips": "#b46558"
                }
            },
            "traits": {"hair_color": "brown"},
            "metrics": {"tris": 12000},
            "warnings": []
        }"##;
        Sidecar::parse_bytes(raw.as_bytes()).unwrap()
    }

    #[test]
    fn u1_merges_lips_and_stays_at_four_spools() {
        let sc = sample_sidecar();
        let s = Settings::read(&json!({"head_file": "frost-2"}), None, true).unwrap();
        let parts = ["head_skin", "eye_white", "eye_dark", "brows", "hair", "beard", "glasses", "lips"];
        let pairs: Vec<(String, String)> = parts.iter().map(|p| (format!("Head 1 {}", display_part_name(p)), resolve_color(p, &sc, &s))).collect();
        let groups = group_by_color(&pairs);
        assert_eq!(groups.len(), 4);
        let skin = pairs.iter().find(|(n, _)| n == "Head 1 skin").unwrap().1.clone();
        let lips = pairs.iter().find(|(n, _)| n == "Head 1 lips").unwrap().1.clone();
        assert_eq!(skin, lips);
    }

    #[test]
    fn full_mode_keeps_lips_and_eye_color_override() {
        let sc = sample_sidecar();
        let s = Settings::read(&json!({"head_file": "frost-2", "color_mode": "full", "eye_color": "green"}), None, true).unwrap();
        assert_eq!(resolve_color("lips", &sc, &s), "#b46558");
        assert_eq!(resolve_color("eye_dark", &sc, &s), "#4f6b3a");
    }

    #[test]
    fn strips_duplicate_suffix() {
        assert_eq!(base_part_key("head_skin (2)"), "head_skin");
        assert_eq!(base_part_key("eye_white (12)"), "eye_white");
        assert_eq!(base_part_key("glasses"), "glasses");
    }
}
