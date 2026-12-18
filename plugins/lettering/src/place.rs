//! Where a lettering's words are, kept in the design rather than in the plugin's memory: two
//! parameters for the spot (`Lettering1_x`, `Lettering1_y`) and, for straight words, one for
//! the direction (`Lettering1_direction`). The sketch's geometry is placed by expressions of
//! them, so a person or an agent moves the words by changing a parameter, and a stray drag in
//! the sketch can't fling them: every point there is fixed by its expression.
//!
//! On a flat face whose sketch axes lie along the design's axes (the faces of a box, a plate, a
//! wall), the two parameters are the design's own coordinates of the spot, named by axis:
//! `Lettering1_x` and `Lettering1_y` on a top face, `Lettering1_x` and `Lettering1_z` on a front
//! wall. Anywhere else (a round face, a slanted face) they are `Lettering1_across` and
//! `Lettering1_up`, measured in the lettering's own sketch.
//!
//! Edit reads the place back from here: from the parameters while the sketch still follows
//! them, else from the sketch itself (a person moved the words there, or the lettering was made
//! before these parameters existed).

use crate::build::MAX_CURVES;
use crate::craft::plugin::types::PluginError;
use crate::geom::{Plane, V2, V3, add, angle, at_angle, left, mul, sub, vec2, wrap};
use crate::host::{round6, run};
use crate::settings::{Line, Settings};
use crate::store::{Design, Names, find};
use serde_json::{Value, json};

/// Every key a place parameter can have, as in `Lettering1_<key>`.
pub const KEYS: [&str; 5] = ["x", "y", "z", "across", "up"];

/// A place parameter's name.
pub fn name(n: u64, key: &str) -> String {
    format!("Lettering{n}_{key}")
}

/// What a place parameter says, for its comment: "Lettering 1, x: …". The comment starts with
/// the lettering and the key, so a parameter a person renamed is found again by it.
fn prefix(n: u64, key: &str) -> String {
    format!("Lettering {n}, {key}:")
}

/// One sketch axis and the parameter that places along it: sketch coordinate = sign × (value −
/// offset).
#[derive(Clone, Debug)]
pub struct Axis {
    pub key: &'static str,
    sign: f64,
    offset: f64,
}

/// The two parameters' meaning on one lettering's sketch.
#[derive(Clone, Debug)]
pub struct Frame {
    pub axes: [Axis; 2],
    round: bool,
}

impl Frame {
    /// The frame for a sketch on `plane`; `round`: the sketch is on a plane touching a round face.
    pub fn of(plane: &Plane, round: bool) -> Frame {
        let world = |d: V3, o: V3| -> Option<Axis> {
            (0..3).find(|&k| (d[k].abs() - 1.0).abs() < 1e-9).map(|k| Axis { key: ["x", "y", "z"][k], sign: d[k].signum(), offset: o[k] })
        };
        if !round
            && let (Some(a), Some(b)) = (world(plane.x, plane.origin), world(plane.y, plane.origin))
        {
            return Frame { axes: [a, b], round };
        }
        let own = |key| Axis { key, sign: 1.0, offset: 0.0 };
        Frame { axes: [own("across"), own("up")], round }
    }

    /// The parameters' values for a spot in the sketch.
    pub fn values(&self, click: V2) -> [f64; 2] {
        // Hundredths of a millimetre: a click gives 42.053887, and the Parameters table should read 42.05.
        [0, 1].map(|i| ((self.axes[i].offset + self.axes[i].sign * click[i]) * 100.0).round() / 100.0)
    }

    /// The spot in the sketch for the parameters' values.
    pub fn click(&self, values: [f64; 2]) -> V2 {
        [0, 1].map(|i| self.axes[i].sign * (values[i] - self.axes[i].offset))
    }

    /// Sketch coordinate `i` as an expression of the parameter `param`.
    pub fn expr(&self, i: usize, param: &str) -> String {
        let Axis { sign, offset, .. } = self.axes[i];
        match (sign > 0.0, offset.abs() < 1e-9) {
            (true, true) => param.to_string(),
            (false, true) => format!("-{param}"),
            (true, false) if offset > 0.0 => format!("({param} - {} mm)", num(offset)),
            (true, false) => format!("({param} + {} mm)", num(-offset)),
            (false, false) => format!("({} mm - {param})", num(offset)),
        }
    }

    /// The comment of the parameter for axis `i`, saying in plain words what it measures.
    fn comment(&self, n: u64, i: usize, what: &str) -> String {
        let key = self.axes[i].key;
        let says = match (key, self.round) {
            ("across", true) => format!("how far round the face the {what} is from where Lettering {n} plane touches it, in mm"),
            ("up", true) => format!("how far the {what} is from where Lettering {n} plane touches the face, along the plane's y axis, in mm"),
            ("across", false) => format!("where the {what} is along Lettering {n} sketch's x axis, in mm from its origin"),
            ("up", false) => format!("where the {what} is along Lettering {n} sketch's y axis, in mm from its origin"),
            (k, _) => format!("{} of the {what}, in mm from the design's origin", k.to_uppercase()),
        };
        format!("{} {says}", prefix(n, key))
    }
}

/// A number as an expression reads it: up to 6 decimals, no trailing zeros.
pub fn num(x: f64) -> String {
    let s = format!("{:.6}", round6(x));
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

/// What a lettering's spot is, for the parameters' comments.
pub fn what(s: &Settings) -> &'static str {
    match s.line {
        Line::Straight if s.show_line => "middle of the drawn line",
        Line::Straight => "middle of the words",
        Line::Edge => "middle of the words' side next to the edge",
        Line::Arc => "middle of the arc the words follow",
        Line::Circle => "centre of the circle",
    }
}

/// The place parameters one build left: their names by key, their values, and the direction's.
pub struct Position {
    pub frame: Frame,
    pub names: [String; 2],
    pub values: [f64; 2],
    pub direction: Option<(String, f64)>,
}

impl Position {
    /// The reply's `parameters` entries: key → name.
    pub fn named(&self) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = (0..2).map(|i| (self.frame.axes[i].key.to_string(), self.names[i].clone())).collect();
        if let Some((name, _)) = &self.direction {
            out.push(("direction".into(), name.clone()));
        }
        out
    }

    /// The reply's `at`: key → value, in mm (and degrees for the direction).
    pub fn at(&self) -> Value {
        let mut at = serde_json::Map::new();
        for i in 0..2 {
            at.insert(self.frame.axes[i].key.into(), json!(self.values[i]));
        }
        if let Some((_, d)) = &self.direction {
            at.insert("direction".into(), json!(round6(*d)));
        }
        Value::Object(at)
    }
}

/// The lettering's place parameter for `key`: by its name, else by the start of the comment the
/// plugin gave it (so a renamed one is found again).
fn find_key<'a>(params: &'a [Value], n: u64, key: &str) -> Option<&'a Value> {
    let start = prefix(n, key);
    find(params, &name(n, key)).or_else(|| params.iter().find(|p| p["comment"].as_str().is_some_and(|c| c.starts_with(&start))))
}

/// Where a lettering is, as its place parameters say, for a hint: "Lettering1_x 50 mm and
/// Lettering1_y 30 mm".
pub fn shown(names: &Names, params: &[Value], design: &Design) -> Option<String> {
    let plane = design.plane(&names.sketch).and_then(Plane::from_json)?;
    let frame = Frame::of(&plane, design.has(&names.plane));
    let both: Vec<String> = frame
        .axes
        .iter()
        .map(|a| find_key(params, names.n, a.key).and_then(|p| Some(format!("{} {} mm", p["name"].as_str()?, num(p["value"].as_f64()?)))))
        .collect::<Option<_>>()?;
    Some(both.join(" and "))
}

/// Whether a parameter is used by something besides the lettering's own sketch and relief (a
/// person's expression, another feature), so it must not be deleted.
fn used_elsewhere(p: &Value, names: &Names) -> bool {
    let own = [format!("Feature:{}", names.sketch), format!("Feature:{}", names.relief)];
    p["used_by"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|u| !own.iter().any(|o| o == u))
}

/// Makes or updates the place parameters for a build: values for `click` in `frame`, comments
/// that say what they measure now, and names by axis. A parameter a person renamed keeps their
/// name. When the words moved to a face with other axes (Move to), the parameters are renamed
/// to the new axes, so their names stay true; any left over are deleted unless something else
/// uses them. `direction`: straight words' direction, a parameter too.
pub fn ensure(names: &Names, frame: &Frame, click: V2, what: &str, direction: Option<f64>, params: &[Value]) -> Result<Position, PluginError> {
    let n = names.n;
    let values = frame.values(click);
    let have: Vec<(&str, &Value)> = KEYS.iter().filter_map(|k| find_key(params, n, k).map(|p| (*k, p))).collect();
    let wanted: Vec<&'static str> = frame.axes.iter().map(|a| a.key).collect();
    // Which existing parameter serves which axis: the same key first, then the same name, then
    // any left over.
    let mut taken = vec![false; have.len()];
    let mut pick: [Option<usize>; 2] = [None, None];
    for pass in 0..3 {
        for (i, key) in wanted.iter().enumerate() {
            if pick[i].is_some() {
                continue;
            }
            let j = have.iter().enumerate().position(|(j, (k, p))| {
                !taken[j]
                    && match pass {
                        0 => k == key,
                        1 => p["name"].as_str() == Some(name(n, key).as_str()),
                        _ => true,
                    }
            });
            if let Some(j) = j {
                taken[j] = true;
                pick[i] = Some(j);
            }
        }
    }
    let ours: Vec<String> = KEYS.iter().map(|k| name(n, k)).collect();
    let mut out = [String::new(), String::new()];
    for i in 0..2 {
        let comment = frame.comment(n, i, what);
        let default = name(n, wanted[i]);
        let expression = format!("{} mm", num(values[i]));
        match pick[i].map(|j| have[j].1) {
            None => {
                run("parameters.add", json!({"name": default, "expression": expression, "comment": comment}))?;
                out[i] = default;
            }
            Some(p) => {
                let current = p["name"].as_str().unwrap_or_default().to_string();
                // Renamed only from one of the plugin's own names, and only to a free one.
                let rename = (current != default && ours.contains(&current) && find(params, &default).is_none_or(|q| q["name"] == p["name"])).then(|| default.clone());
                let same = p["value"].as_f64().is_some_and(|v| (v - values[i]).abs() < 1e-9);
                let mut change = json!({"name": current, "expression": if same { p["expression"].clone() } else { json!(expression) }});
                if p["comment"].as_str() != Some(comment.as_str()) {
                    change["comment"] = json!(comment);
                }
                if let Some(new) = &rename {
                    change["new_name"] = json!(new);
                }
                if !same || rename.is_some() || change.get("comment").is_some() {
                    run("parameters.change", change)?;
                }
                out[i] = rename.unwrap_or(current);
            }
        }
    }
    for (j, (_, p)) in have.iter().enumerate() {
        if !taken[j] && !used_elsewhere(p, names) {
            run("parameters.change", json!({"delete": p["name"]}))?;
        }
    }
    let direction = match direction {
        Some(d) => Some((ensure_angle(names, d, params)?, d)),
        None => {
            forget_direction(names, params)?;
            None
        }
    };
    Ok(Position { frame: frame.clone(), names: out, values, direction })
}

/// Deletes the place parameters of a lettering that no longer has a place of its own (its words
/// follow a round edge or another curve now), unless something else uses them.
pub fn forget(names: &Names, params: &[Value]) -> Result<(), PluginError> {
    for key in KEYS {
        if let Some(p) = find_key(params, names.n, key)
            && !used_elsewhere(p, names)
        {
            run("parameters.change", json!({"delete": p["name"]}))?;
        }
    }
    forget_direction(names, params)
}

fn forget_direction(names: &Names, params: &[Value]) -> Result<(), PluginError> {
    if let Some(p) = find(params, &names.direction)
        && !used_elsewhere(p, names)
    {
        run("parameters.change", json!({"delete": p["name"]}))?;
    }
    Ok(())
}

fn ensure_angle(names: &Names, deg: f64, params: &[Value]) -> Result<String, PluginError> {
    let comment = names.comment("direction");
    let expression = format!("{} deg", num(deg));
    match find(params, &names.direction) {
        Some(p) => {
            let same = p["value"].as_f64().is_some_and(|v| wrap(v - deg).abs() < 1e-9);
            if !same || p["comment"].as_str() != Some(comment.as_str()) {
                let e = if same { p["expression"].clone() } else { json!(expression) };
                run("parameters.change", json!({"name": names.direction, "expression": e, "comment": comment}))?;
            }
        }
        None => {
            run("parameters.add", json!({"name": names.direction, "expression": expression, "comment": comment}))?;
        }
    }
    Ok(names.direction.clone())
}

/// Where the words are now, as Edit finds it.
pub enum Found {
    /// From the place parameters, which the sketch still follows.
    Parameters { click: V2 },
    /// From the sketch, which no longer follows the parameters (or never had them: a lettering
    /// made before 0.2.0). `direction`: straight words' direction there.
    Sketch { click: V2, direction: Option<f64>, had_parameters: bool },
    /// Not found: the words follow a round edge or another curve, or the sketch is too big to
    /// read. `why` says so when it is worth a warning.
    Saved { why: Option<String> },
}

/// Finds where a lettering's words are now: `s` is the lettering as it was built (its saved
/// settings with the parameters' values), `plane` its sketch's plane now.
pub fn read(names: &Names, s: &Settings, plane: &Plane, round: bool, params: &[Value], design: &Design) -> Result<Found, PluginError> {
    let frame = Frame::of(plane, round);
    let sketch = format!("Feature:{}", names.sketch);
    let follows = |p: &Value| p["used_by"].as_array().is_some_and(|u| u.iter().any(|x| x.as_str() == Some(sketch.as_str())));
    let found: Vec<Option<&Value>> = frame.axes.iter().map(|a| find_key(params, names.n, a.key)).collect();
    let had_parameters = found.iter().any(Option::is_some);
    let direction_follows = s.line != Line::Straight || find(params, &names.direction).is_some_and(follows);
    if let [Some(a), Some(b)] = found[..]
        && follows(a)
        && follows(b)
        && direction_follows
        && let (Some(x), Some(y)) = (a["value"].as_f64(), b["value"].as_f64())
    {
        return Ok(Found::Parameters { click: frame.click([x, y]) });
    }
    match design.curves(&names.sketch) {
        Some(c) if c as usize <= MAX_CURVES + 64 => {}
        _ => {
            return Ok(Found::Saved {
                why: Some(format!("{} sketch has too many curves to read back, so Edit put the words at the place it saved", names.group)),
            });
        }
    }
    let inspected = run("sketch.inspect", json!({"sketch": names.sketch}))?;
    Ok(match from_sketch(&inspected, s, plane) {
        Some((click, direction)) => Found::Sketch { click, direction, had_parameters },
        None => Found::Saved { why: None },
    })
}

/// The spot (and straight words' direction) a lettering's sketch shows now, from its text and
/// the guide the text follows, worked back the way the layout made them.
fn from_sketch(inspected: &Value, s: &Settings, plane: &Plane) -> Option<(V2, Option<f64>)> {
    let link = inspected["links"].as_array()?.iter().find(|l| l["kind"].as_str() == Some("text"))?;
    let source = &link["source"];
    let path = source["style"]["path"].as_str().filter(|p| !p.is_empty());
    let curve = path.and_then(|id| inspected["curves"].as_array()?.iter().find(|c| c["id"].as_str() == Some(id)));
    let right = plane.reading();
    let base = angle(right);
    // The words' anchor and reading angle (degrees): the text's own point, or the middle of the
    // straight guide it follows (0.1 letterings).
    let straight_anchor = || -> Option<(V2, f64)> {
        match curve {
            None => Some((vec2(&source["at"])?, source["angle"].as_f64().unwrap_or(0.0).to_degrees())),
            Some(c) if c["type"].as_str() == Some("line") => {
                let (a, b) = (vec2(&c["start_at"])?, vec2(&c["end_at"])?);
                let along = angle(sub(b, a));
                // A line reads either way: the way nearer the saved direction.
                let near = if wrap(along - (base + s.direction)).abs() <= 90.0 { along } else { along + 180.0 };
                Some((mul(add(a, b), 0.5), near))
            }
            _ => None,
        }
    };
    match s.line {
        Line::Straight => {
            let (at, reads) = straight_anchor()?;
            let shift = if s.show_line { s.side.sign() * (s.line_width / 2.0 + s.gap) } else { 0.0 };
            let up = left(at_angle(reads));
            Some((sub(at, mul(up, shift)), Some(wrap(reads - base).rem_euclid(360.0))))
        }
        Line::Edge => {
            // A straight edge's words: where they stand. Round an edge or along another curve,
            // they follow it.
            let (at, _) = straight_anchor()?;
            Some((at, None))
        }
        Line::Arc => {
            let c = curve.filter(|c| c["type"].as_str() == Some("arc"))?;
            let center = vec2(&c["center_at"])?;
            let bend = s.radius.signum();
            let up = left(at_angle(base + s.direction));
            Some((add(center, mul(up, bend * s.radius.abs())), None))
        }
        Line::Circle => {
            let c = curve.filter(|c| matches!(c["type"].as_str(), Some("arc" | "circle")))?;
            Some((vec2(&c["center_at"])?, None))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plane(o: V3, x: V3, y: V3) -> Plane {
        Plane { origin: o, x, y }
    }

    /// On a box's faces the parameters are the design's coordinates; elsewhere the sketch's.
    #[test]
    fn frames_follow_the_design_axes() {
        let top = Frame::of(&plane([0.0, 0.0, 10.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]), false);
        assert_eq!((top.axes[0].key, top.axes[1].key), ("x", "y"));
        assert_eq!(top.values([50.0, 30.0]), [50.0, 30.0]);
        assert_eq!((top.expr(0, "L_x"), top.expr(1, "L_y")), ("L_x".into(), "L_y".into()));
        // the back wall: x is -X, so X 50 is sketch x -50
        let back = Frame::of(&plane([0.0, 60.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]), false);
        assert_eq!((back.axes[0].key, back.axes[1].key), ("x", "z"));
        assert_eq!(back.values([-50.0, 5.0]), [50.0, 5.0]);
        assert_eq!(back.click([50.0, 5.0]), [-50.0, 5.0]);
        assert_eq!(back.expr(0, "L_x"), "-L_x");
        // the right wall: its origin is at X 100, which doesn't matter for Y
        let right = Frame::of(&plane([100.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]), false);
        assert_eq!((right.axes[0].key, right.axes[1].key), ("y", "z"));
        // a plane touching a cylinder: the sketch's own axes
        let round = Frame::of(&plane([0.0, -20.0, 30.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]), true);
        assert_eq!((round.axes[0].key, round.axes[1].key), ("across", "up"));
        assert_eq!(round.values([3.0, 4.0]), [3.0, 4.0]);
        let off = Frame { axes: [Axis { key: "y", sign: -1.0, offset: 7.5 }, Axis { key: "z", sign: 1.0, offset: -2.0 }], round: false };
        assert_eq!((off.expr(0, "P"), off.expr(1, "Q")), ("(7.5 mm - P)".into(), "(Q + 2 mm)".into()));
        assert_eq!(off.click(off.values([1.25, -3.5])), [1.25, -3.5]);
    }

    #[test]
    fn numbers_read_cleanly() {
        assert_eq!((num(50.0), num(-0.0000001), num(2.5), num(1.0 / 3.0)), ("50".into(), "0".into(), "2.5".into(), "0.333333".into()));
    }
}
