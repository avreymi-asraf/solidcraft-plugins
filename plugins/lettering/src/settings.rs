//! The dialog's fields, read and checked in one place. The dialog, its preview, MCP tools and
//! CLI scripts all reach the plugin through `Settings::read`, so a refusal reads the same
//! everywhere and names the field to change. The defaults here match `plugin.json`.

use crate::craft::plugin::types::PluginError;
use crate::geom::{V3, vec3};
use crate::host::{invalid, round6};
use serde_json::{Map, Value, json};

pub const DEFAULT_TEXT: &str = "Text";
const DEFAULT_SIZE: f64 = 6.0;
const DEFAULT_DEPTH: f64 = 1.0;
const DEFAULT_RADIUS: f64 = 30.0;
const DEFAULT_POSITION: f64 = 90.0;
const DEFAULT_GAP: f64 = 1.0;
const DEFAULT_LINE_WIDTH: f64 = 1.0;
/// The most letters one lettering takes. Long words also meet SolidCraft's limit on what a
/// plugin can read back at once (see `build::MAX_CURVES`), which comes first for most fonts.
pub const MAX_LETTERS: usize = 200;
/// The largest radius an arc or circle takes: past it the words hardly bend, and the arc's centre
/// lies further away than SolidCraft's sketch takes.
const MAX_RADIUS: f64 = 10_000.0;
/// The largest gap, line length and the like: 100 m.
const MAX_LENGTH: f64 = 100_000.0;

/// The shape of the line the words follow.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Line {
    Straight,
    Arc,
    Circle,
    Edge,
}

/// Which side of the line the words are on: standing on it, or hanging from it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Side {
    Above,
    Below,
}

impl Side {
    /// +1 for words above the line, -1 below.
    pub fn sign(self) -> f64 {
        if self == Side::Above { 1.0 } else { -1.0 }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Relief {
    Raised,
    Recessed,
    Cut,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Style {
    Regular,
    Bold,
    Italic,
    BoldItalic,
}

impl Style {
    pub fn bold(self) -> bool {
        matches!(self, Style::Bold | Style::BoldItalic)
    }
    pub fn italic(self) -> bool {
        matches!(self, Style::Italic | Style::BoldItalic)
    }
}

/// A face or an edge picked in the viewport, or given by a program: the body, the face's or
/// edge's index in it, and the point picked.
#[derive(Clone, Debug)]
pub struct Pick {
    pub body: Option<String>,
    pub index: Option<u64>,
    pub point: Option<V3>,
}

/// The curve the words follow, for the Edge line: an edge of a body or a curve of a sketch.
#[derive(Clone, Debug)]
pub enum Curve {
    Edge(Pick),
    Sketch { sketch: Value, id: String },
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub text: String,
    /// The face; `None` only when editing a lettering without picking a new face.
    pub place: Option<Pick>,
    pub size: f64,
    /// Extra mm between the letters, beyond what the font and the line give them.
    pub spacing: f64,
    /// An installed font's family, or "" for the built-in Liberation Sans.
    pub font: String,
    pub style: Style,
    pub relief: Relief,
    pub depth: f64,
    pub line: Line,
    pub direction: f64,
    /// Arc: negative bends the words down, like a smile. Circle: the circle's radius.
    pub radius: f64,
    pub position: f64,
    pub edge: Option<Curve>,
    pub side: Side,
    pub gap: f64,
    pub show_line: bool,
    pub line_width: f64,
    /// 0: as long as the words.
    pub line_length: f64,
    /// Where the words are, in the world, when the design holds it (Edit reads it back from the
    /// parameters or the sketch): the middle of the words, of their drawn line, of the arc, or
    /// the circle's centre. `None`: where the face was clicked. Not a field.
    pub spot: Option<V3>,
    /// Along a straight edge: `spot` is where the words stand, not a click to set them beside
    /// the edge from, so a move away from the edge is kept and becomes the Gap.
    pub keep_spot: bool,
}

impl Settings {
    /// The settings in `given`, with each missing field taken from `base` (a lettering's saved
    /// settings, when editing) and then from the defaults.
    pub fn read(given: &Value, base: Option<&Value>) -> Result<Settings, PluginError> {
        let mut merged = base.and_then(Value::as_object).cloned().unwrap_or_default();
        if let Some(given) = given.as_object() {
            for (k, v) in given {
                // An empty pick keeps the saved one: "Move to" and "Edge" left empty in Edit.
                let empty_pick = matches!(k.as_str(), "place" | "edge") && v.as_array().is_some_and(Vec::is_empty);
                if !v.is_null() && !empty_pick {
                    merged.insert(k.clone(), v.clone());
                }
            }
        }
        let v = Value::Object(merged);

        let text = read_text(&v)?;
        let place = match &v["place"] {
            Value::Null => None,
            p => Some(read_pick(p, "place", "face")?),
        };
        let size = positive(&v, "size", DEFAULT_SIZE, "the height of capital letters")?;
        let spacing = number(&v, "letter_spacing", 0.0)?;
        if spacing < -size / 2.0 {
            return Err(invalid("letter_spacing", format!("must be at least -{} mm, half the Size: any closer and the letters run into each other", round6(size / 2.0))));
        }
        if spacing >= MAX_LENGTH {
            return Err(invalid("letter_spacing", "must be below 100 m"));
        }
        let font = match &v["font"] {
            Value::Null => String::new(),
            Value::String(s) => crate::fonts::family(s.trim()).to_string(),
            _ => return Err(invalid("font", "expected an installed font's name, such as \"Liberation Sans\"")),
        };
        let style = choice(&v, "style", &[("regular", Style::Regular), ("bold", Style::Bold), ("italic", Style::Italic), ("bold_italic", Style::BoldItalic)], Style::Regular)?;
        let relief = choice(&v, "relief", &[("raised", Relief::Raised), ("recessed", Relief::Recessed), ("cut", Relief::Cut)], Relief::Raised)?;
        let depth = positive(&v, "depth", DEFAULT_DEPTH, "how far the letters stand out or sink in")?;
        let line = choice(&v, "line", &[("straight", Line::Straight), ("arc", Line::Arc), ("circle", Line::Circle), ("edge", Line::Edge)], Line::Straight)?;
        let direction = number(&v, "direction", 0.0)?;
        let radius = number(&v, "radius", DEFAULT_RADIUS)?;
        let position = number(&v, "position", DEFAULT_POSITION)?;
        let side = choice(&v, "letters", &[("above", Side::Above), ("below", Side::Below)], Side::Above)?;
        let gap = number(&v, "gap", DEFAULT_GAP)?;
        if !(0.0..MAX_LENGTH).contains(&gap) {
            return Err(invalid("gap", "must be 0 mm or more, and below 100 m"));
        }
        let show_line = match &v["show_line"] {
            Value::Null => false,
            b => b.as_bool().ok_or_else(|| invalid("show_line", "expected true or false"))?,
        };
        let line_width = positive(&v, "line_width", DEFAULT_LINE_WIDTH, "the width of the line drawn under the words")?;
        let line_length = number(&v, "line_length", 0.0)?;
        if line_length != 0.0 && !(0.01..MAX_LENGTH).contains(&line_length) {
            return Err(invalid("line_length", "must be 0 (as long as the words), or between 0.01 mm and 100 m"));
        }
        let edge = match (&v["edge"], line) {
            (Value::Null, Line::Edge) => {
                return Err(invalid("edge", "Along an edge needs the edge the words follow: click an edge of the part or a sketch curve in Edge, or choose another Line"));
            }
            (Value::Null, _) => None,
            (e, _) => Some(read_curve(e)?),
        };
        match line {
            Line::Arc | Line::Circle if radius.abs() > MAX_RADIUS => {
                return Err(invalid("radius", "must be at most 10 m either way; for words that hardly bend, choose Straight"));
            }
            Line::Arc if radius.abs() < 0.1 => {
                return Err(invalid("radius", "must be at least 0.1 mm either way: positive arches the words up, negative bends them down like a smile"));
            }
            Line::Circle if radius < 0.1 => {
                return Err(invalid("radius", "must be at least 0.1 mm: it is the circle's radius"));
            }
            _ => {}
        }
        if style.bold() && crate::fonts::family(&font).is_empty() {
            return Err(invalid("style", "the built-in Liberation Sans has no bold face: choose Regular or Italic, or a font with a bold face in Font, such as Arial or Segoe UI"));
        }
        if relief == Relief::Cut && show_line && line == Line::Circle {
            return Err(invalid("show_line", "a ring cut through the part would cut its middle out: turn the line off, or choose Raised or Recessed"));
        }
        Ok(Settings {
            text,
            place,
            size,
            spacing,
            font,
            style,
            relief,
            depth,
            line,
            direction: direction.rem_euclid(360.0),
            radius,
            position: position.rem_euclid(360.0),
            edge,
            side,
            gap,
            show_line: show_line && line != Line::Edge,
            line_width,
            line_length,
            spot: None,
            keep_spot: false,
        })
    }

    /// The settings as the dialog's fields, to save with the lettering and to fill the Edit
    /// Lettering dialog.
    pub fn to_json(&self) -> Value {
        let mut m = Map::new();
        m.insert("text".into(), json!(self.text));
        if let Some(p) = &self.place {
            m.insert("place".into(), json!([pick_json(p, "face")]));
        }
        m.insert("size".into(), json!(round6(self.size)));
        m.insert("letter_spacing".into(), json!(round6(self.spacing)));
        m.insert("font".into(), json!(crate::fonts::shown(&self.font)));
        m.insert("style".into(), json!(match self.style {
            Style::Regular => "regular",
            Style::Bold => "bold",
            Style::Italic => "italic",
            Style::BoldItalic => "bold_italic",
        }));
        m.insert("relief".into(), json!(match self.relief {
            Relief::Raised => "raised",
            Relief::Recessed => "recessed",
            Relief::Cut => "cut",
        }));
        m.insert("depth".into(), json!(round6(self.depth)));
        m.insert("line".into(), json!(match self.line {
            Line::Straight => "straight",
            Line::Arc => "arc",
            Line::Circle => "circle",
            Line::Edge => "edge",
        }));
        m.insert("direction".into(), json!(round6(self.direction)));
        m.insert("radius".into(), json!(round6(self.radius)));
        m.insert("position".into(), json!(round6(self.position)));
        if let Some(c) = &self.edge {
            m.insert("edge".into(), json!([match c {
                Curve::Edge(p) => pick_json(p, "edge"),
                Curve::Sketch { sketch, id } => json!({"type": "external_sketch_curve", "sketch": sketch, "id": id}),
            }]));
        }
        m.insert("letters".into(), json!(if self.side == Side::Above { "above" } else { "below" }));
        m.insert("gap".into(), json!(round6(self.gap)));
        m.insert("show_line".into(), json!(self.show_line));
        m.insert("line_width".into(), json!(round6(self.line_width)));
        m.insert("line_length".into(), json!(round6(self.line_length)));
        Value::Object(m)
    }
}

fn read_text(v: &Value) -> Result<String, PluginError> {
    let text = match &v["text"] {
        Value::Null => DEFAULT_TEXT.to_string(),
        Value::String(s) => s.replace("\r\n", "\n").replace(['\r', '\t'], " "),
        _ => return Err(invalid("text", "expected the words as text")),
    };
    if text.trim().is_empty() {
        return Err(invalid("text", "type the words to put on the part"));
    }
    let n = text.chars().count();
    if n > MAX_LETTERS {
        return Err(invalid("text", format!("is {n} letters long; one lettering takes at most {MAX_LETTERS}: split it into several")));
    }
    if text.chars().any(|c| c.is_control() && c != '\n') {
        return Err(invalid("text", "holds control characters; type plain words (a new line is fine)"));
    }
    Ok(text)
}

/// A pick: `[{"type": "face", "body": "Body1", "index": 0, "point": [x, y, z]}]` as the dialog
/// sends it, or the object alone.
fn read_pick(v: &Value, field: &str, what: &str) -> Result<Pick, PluginError> {
    let item = match v {
        Value::Array(a) if a.len() == 1 => &a[0],
        Value::Array(a) if a.is_empty() => return Err(invalid(field, format!("pick a {what}"))),
        Value::Array(_) => return Err(invalid(field, format!("pick one {what}, not several"))),
        o => o,
    };
    if !item.is_object() {
        return Err(invalid(field, format!("pick a {what}: {{\"type\": \"{what}\", \"body\": \"Body1\", \"point\": [x, y, z]}}")));
    }
    if let Some(t) = item["type"].as_str()
        && t != what
    {
        return Err(invalid(field, format!("pick a {what}, not a {t}")));
    }
    let body = match &item["body"] {
        Value::Null => None,
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        _ => return Err(invalid(field, "`body` must be a body's name, such as \"Body1\"")),
    };
    let index = match &item["index"] {
        Value::Null => None,
        i => Some(i.as_u64().ok_or_else(|| invalid(field, format!("`index` must be the {what}'s index, a whole number")))?),
    };
    let point = match &item["point"] {
        Value::Null => None,
        p => Some(vec3(p).ok_or_else(|| invalid(field, "`point` must be [x, y, z] in mm"))?),
    };
    if point.is_none() && (body.is_none() || index.is_none()) {
        return Err(invalid(field, format!("give the {what}'s `point` [x, y, z], or its `body` and `index`")));
    }
    Ok(Pick { body, index, point })
}

fn read_curve(v: &Value) -> Result<Curve, PluginError> {
    let item = match v {
        Value::Array(a) if a.len() == 1 => &a[0],
        Value::Array(a) if a.is_empty() => return Err(invalid("edge", "pick the edge or sketch curve the words follow")),
        Value::Array(_) => return Err(invalid("edge", "pick one edge or sketch curve, not several")),
        o => o,
    };
    let kind = item["type"].as_str().unwrap_or(if item["sketch"].is_null() { "edge" } else { "sketch_curve" });
    match kind {
        "edge" => Ok(Curve::Edge(read_pick(item, "edge", "edge")?)),
        "external_sketch_curve" | "sketch_curve" => {
            let id = item["id"].as_str().or_else(|| item["curve"].as_str());
            match (&item["sketch"], id) {
                (s @ (Value::Number(_) | Value::String(_)), Some(id)) => Ok(Curve::Sketch { sketch: s.clone(), id: id.into() }),
                _ => Err(invalid("edge", "a sketch curve needs its `sketch` (id or name) and the curve's `id`, such as \"l1\"")),
            }
        }
        other => Err(invalid("edge", format!("pick an edge or a sketch curve, not a {other}"))),
    }
}

fn pick_json(p: &Pick, what: &str) -> Value {
    let mut m = Map::new();
    m.insert("type".into(), json!(what));
    if let Some(b) = &p.body {
        m.insert("body".into(), json!(b));
    }
    if let Some(i) = p.index {
        m.insert("index".into(), json!(i));
    }
    if let Some(pt) = p.point {
        m.insert("point".into(), json!(pt.map(round6)));
    }
    Value::Object(m)
}

fn number(v: &Value, key: &str, default: f64) -> Result<f64, PluginError> {
    match &v[key] {
        Value::Null => Ok(default),
        n => n.as_f64().filter(|n| n.is_finite()).ok_or_else(|| invalid(key, "expected a number")),
    }
}

fn positive(v: &Value, key: &str, default: f64, what: &str) -> Result<f64, PluginError> {
    let n = number(v, key, default)?;
    if n > 0.0 && n < 100_000.0 {
        Ok(n)
    } else {
        Err(invalid(key, format!("must be above 0 mm and below 100 m: {what}")))
    }
}

fn choice<T: Copy>(v: &Value, key: &str, options: &[(&str, T)], default: T) -> Result<T, PluginError> {
    match &v[key] {
        Value::Null => Ok(default),
        Value::String(s) => options.iter().find(|(name, _)| name.eq_ignore_ascii_case(s.trim())).map(|(_, t)| *t).ok_or_else(|| {
            let names: Vec<&str> = options.iter().map(|(n, _)| *n).collect();
            invalid(key, format!("`{s}` is not one of {}", names.join(", ")))
        }),
        _ => Err(invalid(key, "expected one of the listed choices, as text")),
    }
}
