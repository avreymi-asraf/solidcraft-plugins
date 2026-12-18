//! The fields, read and checked in one place. The dialog, its preview, MCP tools and CLI scripts
//! all reach the plugin through `Settings::read`, so a refusal reads the same everywhere and names
//! the field to change. `FIELDS` is also what `plugin.json`'s forms are made from
//! (`head-tool manifest`), so the defaults, ranges and words here are the ones people see.

use serde_json::{Map, Value, json};

/// A field's place in the form, under one of these headings.
pub const SECTIONS: [&str; 9] = ["Face code", "Size", "Head shape", "Nose", "Eyes and brows", "Mouth and chin", "Ears and neck", "Hair and beard", "Colors"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// A difference from the average face, in percent (or degrees, `unit` "deg"); 0 is average.
    Difference,
    /// A length in millimeters.
    Length,
    /// A plain number.
    Number,
    /// One of `choices`.
    Choice,
    /// Free text.
    Text,
}

pub struct Choice {
    pub key: &'static str,
    pub title: &'static str,
    /// A color choice's color, `#rrggbb`.
    pub color: Option<&'static str>,
    pub description: &'static str,
}

const fn c(key: &'static str, title: &'static str, description: &'static str) -> Choice {
    Choice { key, title, color: None, description }
}

const fn color(key: &'static str, title: &'static str, hex: &'static str) -> Choice {
    Choice { key, title, color: Some(hex), description: "" }
}

pub struct Field {
    pub key: &'static str,
    pub title: &'static str,
    pub section: &'static str,
    pub kind: Kind,
    pub default: f64,
    pub min: f64,
    pub max: f64,
    pub unit: Option<&'static str>,
    pub description: &'static str,
    /// Whether a photo gives it (`tools/face-from-photo`).
    pub photo: bool,
    pub choices: &'static [Choice],
    pub default_choice: &'static str,
}

const fn diff(key: &'static str, title: &'static str, section: &'static str, min: f64, max: f64, photo: bool, description: &'static str) -> Field {
    Field { key, title, section, kind: Kind::Difference, default: 0.0, min, max, unit: None, description, photo, choices: &[], default_choice: "" }
}

const fn pick(key: &'static str, title: &'static str, section: &'static str, choices: &'static [Choice], default_choice: &'static str, photo: bool, description: &'static str) -> Field {
    Field { key, title, section, kind: Kind::Choice, default: 0.0, min: 0.0, max: 0.0, unit: None, description, photo, choices, default_choice }
}

pub const HAIR: [Choice; 8] = [
    c("none", "None", "A bald head."),
    c("buzz", "Buzz cut", "Very short hair, close to the head."),
    c("short", "Short", "Short hair above the ears."),
    c("sides", "Bald on top", "Hair round the sides and back only."),
    c("medium", "Medium", "Hair over the ears, down to the nape."),
    c("long", "Long", "Hair down past the neck."),
    c("bun", "Bun", "Hair drawn back into a bun."),
    c("afro", "Afro", "Full, round hair."),
];

pub const BEARD: [Choice; 6] = [
    c("none", "None", "No beard."),
    c("stubble", "Stubble", "A thin layer where a full beard grows."),
    c("mustache", "Mustache", "Above the upper lip."),
    c("goatee", "Goatee", "Round the mouth and on the chin."),
    c("short", "Short beard", "Cheeks, jaw, chin and mustache, kept short."),
    c("full", "Full beard", "Cheeks, jaw, chin and mustache, thick."),
];

pub const SKIN: [Choice; 6] = [
    color("porcelain", "Porcelain", "#f3d9c6"),
    color("light", "Light", "#e8bf9f"),
    color("medium", "Medium", "#d29c74"),
    color("tan", "Tan", "#b67a52"),
    color("brown", "Brown", "#8c5638"),
    color("dark", "Dark", "#5c3824"),
];

pub const HAIR_COLOR: [Choice; 8] = [
    color("black", "Black", "#1b1714"),
    color("dark_brown", "Dark brown", "#3a271b"),
    color("brown", "Brown", "#6a4529"),
    color("light_brown", "Light brown", "#9a6c43"),
    color("blond", "Blond", "#d0ad6a"),
    color("red", "Red", "#9c4422"),
    color("gray", "Gray", "#8f8b86"),
    color("white", "White", "#e6e2da"),
];

pub const EYES: [Choice; 2] = [
    c("dark", "Dark", "Each eye one dark shape: reads best on a small head."),
    c("whites", "Whites and iris", "White eyes with a colored iris: for a head of 20 mm or more."),
];

pub const EYE_COLOR: [Choice; 6] = [
    color("dark_brown", "Dark brown", "#2e1c12"),
    color("brown", "Brown", "#5b3a1e"),
    color("hazel", "Hazel", "#7a6230"),
    color("green", "Green", "#4f6b3a"),
    color("blue", "Blue", "#4a6f9a"),
    color("gray", "Gray", "#7c8790"),
];

pub const LIPS: [Choice; 3] = [
    c("skin", "Same as skin", "No lips body: the lips are part of the skin."),
    c("natural", "Natural", "Lips a little darker and redder than the skin."),
    c("red", "Red", "Red lips."),
];

/// Every field, in the form's order. Differences are percent above (+) or below (-) the average
/// face's; `eye_tilt` is in degrees.
pub const FIELDS: [Field; 35] = [
    Field { key: "face_code", title: "Face code", section: "Face code", kind: Kind::Text, default: 0.0, min: 0.0, max: 0.0, unit: None, description: "A code from the face-from-photo tool, such as H1-…: pasting it fills every field below. Leave it empty to set the fields yourself; a field you change after pasting keeps your value.", photo: false, choices: &[], default_choice: "" },
    Field { key: "size", title: "Head height", section: "Size", kind: Kind::Length, default: 7.0, min: 2.0, max: 300.0, unit: Some("mm"), description: "From the bottom of the chin to the top of the head, without hair. 7 mm suits a 5 cm figure.", photo: false, choices: &[], default_choice: "" },
    Field { key: "emphasis", title: "Emphasis", section: "Size", kind: Kind::Number, default: 1.0, min: 0.0, max: 3.0, unit: None, description: "How strongly the face differs from an average face: 1 is true to life, 2 doubles every difference (a caricature), 0 is the average face.", photo: false, choices: &[], default_choice: "" },
    diff("face_length", "Face length", "Head shape", -30.0, 30.0, true, "Length of the face (top of the nose to chin) against its width: above 0 longer and narrower."),
    diff("forehead_width", "Forehead width", "Head shape", -30.0, 30.0, true, "Width at the temples, against the face's width."),
    diff("cheek_width", "Cheek width", "Head shape", -20.0, 30.0, true, "Width of the face at the mouth, against its width at the cheekbones."),
    diff("jaw_width", "Jaw width", "Head shape", -40.0, 40.0, true, "Width at the corners of the jaw."),
    diff("chin_width", "Chin width", "Head shape", -40.0, 40.0, true, "Width of the chin: below 0 pointed, above 0 square."),
    diff("back_of_head", "Back of head", "Head shape", -30.0, 30.0, false, "How far the back of the head reaches behind the ears. A front photo does not show it."),
    diff("nose_length", "Nose length", "Nose", -30.0, 20.0, true, "From the top of the nose to its base, against the face's length."),
    diff("nose_width", "Nose width", "Nose", -40.0, 40.0, true, "Width of the nostrils, against the face's width."),
    diff("nose_out", "Nose sticks out", "Nose", -40.0, 50.0, true, "How far the tip stands out of the face. A front photo shows it only roughly."),
    diff("eye_gap", "Eye spacing", "Eyes and brows", -20.0, 25.0, true, "Distance between the eyes' centers, against the face's width."),
    diff("eye_size", "Eye width", "Eyes and brows", -30.0, 30.0, true, "Width of each eye, corner to corner."),
    diff("eye_open", "Eye opening", "Eyes and brows", -50.0, 60.0, true, "How open the eyes are, lid to lid."),
    Field { key: "eye_tilt", title: "Eye tilt", section: "Eyes and brows", kind: Kind::Difference, default: 0.0, min: -15.0, max: 15.0, unit: Some("deg"), description: "Degrees the outer corners rise (above 0) or fall (below 0), beyond the average face's.", photo: true, choices: &[], default_choice: "" },
    diff("brow_height", "Brow height", "Eyes and brows", -30.0, 40.0, true, "Height of the brows above the eyes."),
    diff("brow_thickness", "Brow thickness", "Eyes and brows", -50.0, 60.0, false, "How thick the brows are, top to bottom."),
    diff("mouth_width", "Mouth width", "Mouth and chin", -30.0, 30.0, true, "Corner to corner, against the face's width."),
    diff("lips", "Lip fullness", "Mouth and chin", -50.0, 50.0, true, "Height of the lips, top to bottom."),
    diff("chin_length", "Chin length", "Mouth and chin", -30.0, 20.0, true, "From the mouth to the bottom of the chin, against the face's length."),
    diff("chin_out", "Chin sticks out", "Mouth and chin", -20.0, 20.0, true, "How far forward the chin reaches. A front photo shows it only roughly."),
    diff("ear_size", "Ear size", "Ears and neck", -30.0, 40.0, false, "Size of the ears. Long hair hides them."),
    diff("ears_out", "Ears stick out", "Ears and neck", -60.0, 60.0, false, "How far the ears turn out from the head."),
    diff("neck_length", "Neck length", "Ears and neck", -50.0, 50.0, false, "Length of the neck below the chin."),
    diff("neck_width", "Neck width", "Ears and neck", -30.0, 30.0, false, "Thickness of the neck."),
    pick("hair", "Hair", "Hair and beard", &HAIR, "short", true, "The haircut. From a photo this is a guess: check it."),
    diff("hairline", "Hairline", "Hair and beard", -50.0, 50.0, true, "Height of the forehead to the hairline: above 0 a higher hairline."),
    pick("beard", "Beard", "Hair and beard", &BEARD, "none", true, "The beard, in the hair color. From a photo this is a guess: check it."),
    pick("hair_color", "Hair color", "Colors", &HAIR_COLOR, "dark_brown", true, "Hair, brows and beard."),
    pick("skin", "Skin", "Colors", &SKIN, "medium", true, "The color of the skin."),
    pick("eyes", "Eyes", "Colors", &EYES, "dark", false, "How the eyes are made."),
    pick("eye_color", "Eye color", "Colors", &EYE_COLOR, "brown", true, "The color of the irises."),
    pick("lips_color", "Lips", "Colors", &LIPS, "skin", false, "Lips as their own body, in their own color, or part of the skin."),
    Field { key: "head", title: "Head", section: "Face code", kind: Kind::Text, default: 0.0, min: 0.0, max: 0.0, unit: None, description: "The head to change, by its folder's name, such as \"Head 1\". The dialog chooses the newest; a program that leaves it out changes the newest too.", photo: false, choices: &[], default_choice: "" },
];

pub fn field(key: &str) -> Option<&'static Field> {
    FIELDS.iter().find(|f| f.key == key)
}

/// A refusal: the field and what to do.
#[derive(Debug, Clone)]
pub struct Refusal {
    pub field: String,
    pub reason: String,
}

fn refuse(field: &str, reason: impl ToString) -> Refusal {
    Refusal { field: field.into(), reason: reason.to_string() }
}

/// A field's value as read: a number or a choice.
#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    Num(f64),
    Pick(String),
}

/// What one head is made with: every field but `face_code` and `head`.
#[derive(Clone, Debug)]
pub struct Settings {
    pub values: Vec<(&'static str, Val)>,
}

fn show(x: f64) -> String {
    let r = (x * 1000.0).round() / 1000.0;
    if r == r.trunc() { format!("{}", r as i64) } else { format!("{r}") }
}

impl Settings {
    /// The defaults: an average face, 7 mm high, short dark brown hair.
    pub fn defaults() -> Settings {
        Settings {
            values: FIELDS
                .iter()
                .filter(|f| !matches!(f.kind, Kind::Text))
                .map(|f| (f.key, if f.kind == Kind::Choice { Val::Pick(f.default_choice.into()) } else { Val::Num(f.default) }))
                .collect(),
        }
    }

    pub fn num(&self, key: &str) -> f64 {
        match self.values.iter().find(|(k, _)| *k == key) {
            Some((_, Val::Num(x))) => *x,
            _ => 0.0,
        }
    }

    pub fn pick(&self, key: &str) -> &str {
        match self.values.iter().find(|(k, _)| *k == key) {
            Some((_, Val::Pick(s))) => s,
            _ => "",
        }
    }

    fn set(&mut self, key: &'static str, v: Val) {
        if let Some(slot) = self.values.iter_mut().find(|(k, _)| *k == key) {
            slot.1 = v;
        }
    }

    /// A difference field times the emphasis: what the head is built with.
    pub fn effective(&self, key: &str) -> f64 {
        self.num(key) * self.num("emphasis")
    }

    /// Reads the fields a run was given over `base` (the defaults, or a saved head's settings for
    /// Edit). A face code fills the fields the run did not give; a field given wins over the code.
    pub fn read(v: &Value, base: Option<&Settings>) -> Result<Settings, Refusal> {
        let mut s = base.cloned().unwrap_or_else(Settings::defaults);
        if !v.is_object() && !v.is_null() {
            return Err(refuse("params", "give the fields as a JSON object, such as {\"size\": 7}"));
        }
        let given = |key: &str| v.get(key).filter(|x| !x.is_null());
        let unknown: Vec<&String> = v.as_object().map(|o| o.keys().filter(|k| field(k).is_none() && !k.starts_with('_')).collect()).unwrap_or_default();
        if let Some(k) = unknown.first() {
            let near: Vec<&str> = FIELDS.iter().map(|f| f.key).filter(|f| f.contains(k.as_str()) || k.contains(*f)).collect();
            let hint = if near.is_empty() { String::new() } else { format!(" Did you mean {}?", near.join(" or ")) };
            return Err(refuse(k, format!("`{k}` is not a field of Head.{hint} The fields are listed in the form and in plugin.json")));
        }
        if let Some(code) = given("face_code") {
            let text = code.as_str().ok_or_else(|| refuse("face_code", "a face code is text, such as \"H1-…\" from the face-from-photo tool"))?;
            if !text.trim().is_empty() {
                for (key, val) in decode(text)? {
                    if given(key).is_none() {
                        s.set(key, val);
                    }
                }
            }
        }
        for f in FIELDS.iter().filter(|f| !matches!(f.kind, Kind::Text)) {
            let Some(x) = given(f.key) else { continue };
            match f.kind {
                Kind::Choice => {
                    let t = x.as_str().map(str::trim).unwrap_or("");
                    let found = f.choices.iter().find(|c| c.key.eq_ignore_ascii_case(t) || c.title.eq_ignore_ascii_case(t));
                    match found {
                        Some(c) => s.set(f.key, Val::Pick(c.key.into())),
                        None => {
                            let keys: Vec<&str> = f.choices.iter().map(|c| c.key).collect();
                            return Err(refuse(f.key, format!("{} has no choice `{}`: choose one of {}", f.title, x.as_str().unwrap_or(&x.to_string()), keys.join(", "))));
                        }
                    }
                }
                _ => {
                    let n = x.as_f64().or_else(|| x.as_str().and_then(|t| t.trim().trim_end_matches("mm").trim().parse().ok()));
                    let Some(n) = n.filter(|n| n.is_finite()) else {
                        return Err(refuse(f.key, format!("{} takes a number, such as {}", f.title, show(f.default))));
                    };
                    if n < f.min || n > f.max {
                        let unit = match f.kind {
                            Kind::Length => " mm",
                            Kind::Difference if f.unit == Some("deg") => " degrees",
                            _ => "",
                        };
                        let what = if f.kind == Kind::Difference { " (0 is the average face)" } else { "" };
                        return Err(refuse(f.key, format!("{} is {}{unit}: use a number from {} to {}{unit}{what}", f.title, show(n), show(f.min), show(f.max))));
                    }
                    s.set(f.key, Val::Num(n));
                }
            }
        }
        Ok(s)
    }

    /// The settings as JSON, every field.
    pub fn to_json(&self) -> Value {
        let mut m = Map::new();
        for (k, v) in &self.values {
            m.insert((*k).into(), match v {
                Val::Num(x) => json!(x),
                Val::Pick(p) => json!(p),
            });
        }
        Value::Object(m)
    }

    /// The face code for these settings (the face, hair, beard and colors; not size or emphasis).
    pub fn code(&self) -> String {
        encode(self)
    }
}

const DIGITS: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// The fields a face code holds, in its order.
pub fn code_fields() -> Vec<&'static Field> {
    FIELDS.iter().filter(|f| matches!(f.kind, Kind::Difference)).chain(FIELDS.iter().filter(|f| f.kind == Kind::Choice)).collect()
}

/// One digit per field: a difference in steps of 2 (1 for degrees) round 0 at digit 31, a choice
/// by its place in the list. Then a check digit.
fn encode(s: &Settings) -> String {
    let mut digits = Vec::new();
    for f in code_fields() {
        let d = if f.kind == Kind::Choice {
            f.choices.iter().position(|c| c.key == s.pick(f.key)).unwrap_or(0)
        } else {
            let step = if f.unit == Some("deg") { 1.0 } else { 2.0 };
            ((s.num(f.key) / step).round() + 31.0).clamp(0.0, 61.0) as usize
        };
        digits.push(d);
    }
    let check = digits.iter().enumerate().map(|(i, d)| (i + 1) * d).sum::<usize>() % 62;
    digits.push(check);
    let body: String = digits.iter().map(|&d| DIGITS[d] as char).collect();
    let groups: Vec<String> = body.as_bytes().chunks(6).map(|c| String::from_utf8_lossy(c).into_owned()).collect();
    format!("H1-{}", groups.join("-"))
}

/// The fields a face code gives, or a refusal that says what is wrong with it.
pub fn decode(code: &str) -> Result<Vec<(&'static str, Val)>, Refusal> {
    let t: String = code.chars().filter(|ch| !ch.is_whitespace() && *ch != '-').collect();
    let Some(body) = t.strip_prefix("H1") else {
        return Err(refuse("face_code", "a face code starts with H1-: copy the whole code the face-from-photo tool printed"));
    };
    let fields = code_fields();
    if body.len() != fields.len() + 1 {
        return Err(refuse("face_code", format!("this face code has {} characters after H1 where it should have {}: copy the whole code again", body.len(), fields.len() + 1)));
    }
    let mut digits = Vec::new();
    for ch in body.bytes() {
        match DIGITS.iter().position(|&d| d == ch) {
            Some(d) => digits.push(d),
            None => return Err(refuse("face_code", format!("`{}` cannot be in a face code: copy the whole code again", ch as char))),
        }
    }
    let check = digits.pop().unwrap_or(0);
    if digits.iter().enumerate().map(|(i, d)| (i + 1) * d).sum::<usize>() % 62 != check {
        return Err(refuse("face_code", "this face code has a typo (its check digit does not match): copy the whole code again"));
    }
    let mut out = Vec::new();
    for (f, d) in fields.into_iter().zip(digits) {
        if f.kind == Kind::Choice {
            let Some(c) = f.choices.get(d) else {
                return Err(refuse("face_code", "this face code was made for another version of Head: make it again with the face-from-photo tool"));
            };
            out.push((f.key, Val::Pick(c.key.into())));
        } else {
            let step = if f.unit == Some("deg") { 1.0 } else { 2.0 };
            let v = ((d as f64) - 31.0) * step;
            out.push((f.key, Val::Num(v.clamp(f.min, f.max))));
        }
    }
    Ok(out)
}
