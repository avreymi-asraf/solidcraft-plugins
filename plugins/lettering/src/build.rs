//! The five steps of a lettering: frame, line, words, relief, tidy. Add Lettering and Edit
//! Lettering both end in `build`, and the dialog's preview runs the same code on a scratch copy
//! of the design, so what the preview shows is what Run makes.
//!
//! A command that fails inside a plugin run fails the whole run with SolidCraft's own message,
//! even when the plugin expects the failure and catches it (measured on 0.67). So each step looks
//! before it acts and refuses in words that name the field to change: the face is found with
//! `model.faces` and `inspect.classify_points`, and words on a flat face are checked to lie on it
//! before they are raised or cut. What can't be checked first (letters crowding on a tight
//! curve) is left to SolidCraft's message.

use crate::craft::plugin::types::PluginError;
use crate::fonts;
use crate::geom::{Plane, V2, V3, add, angle, at_angle, dot, dot3, left, mul, sub, sub3, tidy, unit3, vec2, vec3, wrap};
use crate::host::{first, invalid, round6, run};
use crate::layout::{self, Band, Guide, Layout, Projected, Spot};
use crate::place::{self, Found, Position, num};
use crate::settings::{Curve, Line, Pick, Relief, Settings};
use crate::store::strings;
use crate::store::{self, Design, Names};
use serde_json::{Value, json};

/// The most outline curves one lettering's words may have. SolidCraft gives a plugin at most
/// 1 MiB from one command, and `sketch.inspect` takes about 600 bytes a curve (measured on 0.67:
/// 100 Latin letters, 1644 curves, 1.0 MB).
pub const MAX_CURVES: usize = 1400;

/// The most bodies a point alone is looked for in: a call each, of the 256 a run has.
const MAX_BODIES_SEARCHED: usize = 200;
/// Up to this many bodies, a point off every body is checked against each round face of each.
const FEW_BODIES: usize = 20;

/// Add Lettering: a new lettering, numbered after the ones the design has.
pub fn add_lettering(v: &Value) -> Result<Value, PluginError> {
    let s = Settings::read(v, None)?;
    if s.place.is_none() {
        return Err(invalid("place", "click the face the words go on"));
    }
    let design = Design::read()?;
    let saved = store::letterings()?;
    let params = store::parameters()?;
    let names = Names::new(store::next_number(&saved, &params, &design));
    let made = build(&names, &s, &params, &design, None)?;
    let s = Settings { place: Some(made.place.clone()), gap: made.gap.unwrap_or(s.gap), ..s };
    store::save(names.n, made.record(&s))?;
    Ok(made.reply(&s))
}

/// Edit Lettering: the fields given change, the rest stay; the lettering is built again in its
/// own place in the history, so features made after it (a fillet, a pattern) still come after.
pub fn edit_lettering(v: &Value) -> Result<Value, PluginError> {
    let mut v = v.clone();
    let saved = store::letterings()?;
    let (n, record) = store::chosen(&v["lettering"], &saved)?;
    let design = Design::read()?;
    let params = store::parameters()?;
    let names = Names::new(n).with_parameters(&params);
    if !design.has(&names.relief) || !design.has(&names.sketch) {
        return Err(invalid(
            "lettering",
            format!("{} is no longer in the design: its features were deleted or renamed. Add a new lettering instead", names.group),
        ));
    }
    let mut base = store::current_settings(&names, &record, &params);

    // Where the words are now is what the design says, not where the face was first clicked: the
    // place parameters, or the sketch when someone moved the words there (or the lettering was
    // made before it had place parameters). Only a new Move to pick changes it.
    let moving = moves(&v["place"]);
    let built = Settings::read(&json!({}), Some(&base))?;
    let plane = design.plane(&names.sketch).and_then(Plane::from_json);
    let (mut warnings, mut notes) = (Vec::new(), Vec::new());
    let mut spot = None;
    if !moving && let Some(plane) = &plane {
        match place::read(&names, &built, plane, design.has(&names.plane), &params, &design)? {
            Found::Parameters { click } => spot = Some(plane.world(click)),
            Found::Sketch { click, direction, had_parameters } => {
                spot = Some(plane.world(click));
                if let Some(d) = direction {
                    // The dialog (and SolidCraft, for a program) fills Direction with the value
                    // the lettering had: that is no change, so the turn made in the sketch stays.
                    match v["direction"].as_f64() {
                        Some(given) if wrap(given - built.direction).abs() < 1e-6 => {
                            v.as_object_mut().map(|o| o.remove("direction"));
                        }
                        Some(given) if wrap(given - d).abs() > 1e-6 => {
                            warnings.push(format!("The words had been turned to {}° in {} sketch; Edit turned them to the Direction given, {}°.", num(d), names.group, num(given)));
                        }
                        _ => {}
                    }
                    base["direction"] = json!(round6(d));
                }
                let saved = built.place.as_ref().and_then(|p| p.point).map(|pt| plane.point(pt));
                let moved = saved.is_none_or(|p| dot(sub(p, click), sub(p, click)).sqrt() > 1e-3);
                if had_parameters {
                    warnings.push(format!("The words had been moved in {} sketch, away from where its place parameters put them. Edit kept them where they were and set the parameters to match.", names.group));
                } else {
                    notes.push(format!(
                        "{} was made by an older version of Lettering. Edit gave it place parameters, set to where the words are now{}, so from now on it can be moved in the Parameters table.",
                        names.group,
                        if moved { " (the move made in its sketch is kept)" } else { "" }
                    ));
                }
            }
            Found::Saved { why } => warnings.extend(why),
        }
    }
    let mut s = Settings::read(&v, Some(&base))?;
    if !moving {
        s.place = s.place.map(|p| follow(p, design.plane(&names.sketch), &design));
        s.spot = spot;
        // Along a straight edge a moved spot is kept as it is: its distance from the edge becomes the Gap.
        s.keep_spot = spot.is_some() && s.line == Line::Edge && built.line == Line::Edge;
    }

    // Edit takes away only the lettering's own features. A feature a person built on them would
    // go too, so that is refused; anything a person put in the lettering's folder stays there.
    let own: Vec<String> = [&names.plane, &names.sketch, &names.relief].into_iter().filter(|f| design.has(f)).cloned().collect();
    let root = if design.has(&names.plane) { &names.plane } else { &names.sketch };
    let deps = run("timeline.dependents", json!({"feature": root}))?;
    let taken: Vec<String> = strings(&deps["deleted_with_it"]).into_iter().filter(|f| !own.contains(f)).collect();
    if !taken.is_empty() {
        let list = taken.join(", ");
        return Err(invalid(
            "lettering",
            format!("Edit builds {} again, and that would delete {list} too: it is built on the lettering. Change the words, size and depth in the Parameters table instead, or delete {list} first", names.group),
        ));
    }
    let would_fail = strings(&deps["would_fail"]);

    run("timeline.roll_to", json!({"feature": names.relief}))?;
    let folder = design.folder(&names.group);
    let keep = folder.filter(|id| design.holds_others(*id, &own));
    match (folder, keep) {
        (Some(id), None) => run("timeline.delete", json!({"groups": [id]}))?,
        _ => run("timeline.delete", json!({"features": own}))?,
    };
    let mut made = build(&names, &s, &params, &design, keep)?;
    run("timeline.roll_to_end", json!({}))?;
    if !would_fail.is_empty() {
        made.warnings.extend(failing(&would_fail)?);
    }
    warnings.append(&mut made.warnings);
    made.warnings = warnings;
    made.notes = notes;
    let s = Settings { place: Some(made.place.clone()), gap: made.gap.unwrap_or(s.gap), ..s };
    store::save(n, made.record(&s))?;
    Ok(made.reply(&s))
}

/// Whether an edit's `place` picks a new face ("Move to"); empty keeps the words where they are.
fn moves(place: &Value) -> bool {
    place.is_object() || place.as_array().is_some_and(|a| !a.is_empty())
}

/// A saved face pick, carried to where the face is now. The lettering's sketch follows its face
/// when the part changes (a taller box, a longer wall), so the saved point is dropped onto the
/// plane the sketch lies on now. A body that is gone, renamed, is found again by the point.
fn follow(mut p: Pick, plane: Option<&Value>, design: &Design) -> Pick {
    if let (Some(pt), Some(plane)) = (p.point, plane.and_then(Plane::from_json)) {
        p.point = Some(plane.world(plane.point(pt)));
    }
    if p.body.as_ref().is_some_and(|b| !design.bodies.contains(b)) {
        p.body = None;
        p.index = None;
    }
    p
}

/// The features among `names` that fail now, each as a warning.
fn failing(names: &[String]) -> Result<Vec<String>, PluginError> {
    let d = run("document.inspect", json!({"bodies": false, "timeline": "summary"}))?;
    Ok(d["timeline"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|f| f["name"].as_str().is_some_and(|n| names.iter().any(|x| x == n)) && !f["error"].is_null())
        .map(|f| {
            let error = f["error"].as_str().map(str::to_string).unwrap_or_else(|| f["error"].to_string());
            format!("{} fails since the edit: {error}", f["name"].as_str().unwrap_or("A later feature"))
        })
        .collect())
}

/// Builds a lettering at the timeline's current place. `into`: a folder of a person's to put it
/// in, when Edit found other things in its folder; else it gets a folder of its own.
fn build(names: &Names, s: &Settings, params: &[Value], design: &Design, into: Option<u64>) -> Result<Made, PluginError> {
    let pick = s.place.as_ref().ok_or_else(|| invalid("place", "click the face the words go on"))?;
    let face = Face::find(pick, design)?;
    let mut place = Pick { body: Some(face.body.clone()), index: Some(face.index), point: Some(face.point) };
    if s.relief == Relief::Cut && !face.flat {
        return Err(invalid("relief", "Cut through works on flat faces: on a round face choose Raised or Recessed"));
    }

    // The words, their size and depth are parameters, so they can be changed from the
    // Parameters table, or by an agent, without the plugin.
    ensure_text(&names.text, &s.text, params, &names.comment("text"))?;
    ensure_length(&names.size, s.size, params, &names.comment("size"))?;
    if s.relief != Relief::Cut {
        ensure_length(&names.depth, s.depth, params, &names.comment("depth"))?;
    }

    // 1. Frame: a sketch on the face, or on a plane touching a round face, facing out of it.
    let (plane, plane_feature) = face.sketch(names)?;
    let spot = Spot { click: plane.point(s.spot.unwrap_or(face.point)), right: plane.reading() };

    // 2. Line: the guide the words follow, as construction geometry.
    let layout = match s.line {
        Line::Straight => layout::straight(&spot, s),
        Line::Arc => layout::arc(&spot, s)?,
        Line::Circle => layout::circle(&spot, s)?,
        Line::Edge => {
            let curve = s.edge.as_ref().ok_or_else(|| invalid("edge", "pick the edge or sketch curve the words follow"))?;
            layout::along(&spot, s, project(curve, &spot)?)?
        }
    };

    // The place belongs to the design: parameters for where the words are (and which way
    // straight words read), and every point of the sketch fixed by an expression of them.
    let position = if layout.anchored {
        let frame = place::Frame::of(&plane, !face.flat);
        Some(place::ensure(names, &frame, layout.spot, place::what(s), layout.turns.then_some(s.direction), params)?)
    } else {
        place::forget(names, params)?;
        None
    };
    let anchor = position.as_ref().map(|p| Anchor::new(p, layout.spot, angle(spot.right)));
    let guide = draw_guide(&layout.guide, anchor.as_ref())?;

    // 3. Words: native text on the guide, and the line beside them when it is drawn.
    let (link, warnings) = words(names, s, guide.as_deref(), &layout, &spot, anchor.as_ref())?;
    let outline = word_points(&link)?;
    check_wrap(&outline, &layout.guide, s)?;
    let mut world: Vec<V3> = outline.iter().map(|(_, w)| *w).collect();
    let mut chosen = None;
    if let Some(band) = &layout.band {
        let drawn = draw_band(band, &outline, s, anchor.as_ref())?;
        world.extend(drawn.iter().map(|p| plane.world(*p)));
        if s.relief != Relief::Cut {
            chosen = Some(even_odd(&run("sketch.inspect", json!({}))?["profiles"]));
        }
    }
    if face.flat {
        face.check_fit(&world, s, layout.band.is_some()).map_err(|e| placed_by(e, s, position.as_ref()))?;
        // Saved with the lettering: the spot, when it lies on the face (a circle's centre may be
        // in a hole), so the record says where the words are.
        if let Some(at) = s.spot
            && face.holds(at)?
        {
            place.point = Some(at.map(round6));
        }
    }
    let look = camera(&world, &plane);
    let finished = run("sketch.finish", json!({}))?;
    let profiles = finished["profiles"].as_u64().unwrap_or(0);
    if profiles == 0 {
        return Err(invalid("text", "the words made no outlines to raise or cut: type letters the font can draw"));
    }

    // 4. Relief: raised, recessed or cut through.
    let mut warnings = warnings;
    warnings.extend(relief(names, s, &face, profiles, chosen)?);

    // 5. Tidy: one timeline folder, the sketch and plane out of sight.
    let mut features: Vec<String> = plane_feature.iter().cloned().collect();
    features.push(names.sketch.clone());
    features.push(names.relief.clone());
    let group = match into {
        Some(folder) => {
            run("timeline.move_to_group", json!({"features": features, "group": folder}))?;
            Some(folder)
        }
        None => run("timeline.group", json!({"name": names.group, "features": features}))?["group"].as_u64(),
    };
    let mut hidden = vec![names.sketch.clone()];
    hidden.extend(plane_feature);
    run("browser.visibility", json!({"visible": false, "items": hidden}))?;

    let mut parameters = json!({"text": names.text, "size": names.size});
    if s.relief != Relief::Cut {
        parameters["depth"] = json!(names.depth);
    }
    if let Some(p) = &position {
        for (key, name) in p.named() {
            parameters[key] = json!(name);
        }
    }
    Ok(Made {
        name: names.group.clone(),
        body: face.body.clone(),
        place,
        font: fonts::shown(&s.font).to_string(),
        features,
        group,
        parameters,
        position,
        gap: layout.gap.map(round6),
        warnings,
        notes: Vec::new(),
        look,
    })
}

/// A refusal of words that run off the face, when the design put them where they are (Edit read
/// the place back): it says which parameters did, and how to bring the words back.
fn placed_by(e: PluginError, s: &Settings, position: Option<&Position>) -> PluginError {
    match (e, s.spot, position) {
        (PluginError::InvalidInput(f), Some(_), Some(p)) => {
            let at: Vec<String> = (0..2).map(|i| format!("{} {} mm", p.names[i], num(p.values[i]))).collect();
            invalid(
                &f.field,
                format!("{}. They are where {} put them: change those in the Parameters table to bring them back onto the face, or click a spot on the face in Move to", f.reason, at.join(" and ")),
            )
        }
        (e, ..) => e,
    }
}

/// Writes sketch points as expressions of the lettering's place parameters, so the geometry
/// follows them and is fixed by them: moving a parameter moves the words, a drag can't.
struct Anchor {
    /// The spot, in the sketch, that the parameters stand for.
    click: V2,
    x: String,
    y: String,
    /// Straight words: the reading angle as an expression of the direction parameter, and its
    /// value now in degrees; the points turn with it about the spot.
    turn: Option<(String, f64)>,
}

impl Anchor {
    fn new(p: &Position, click: V2, base: f64) -> Anchor {
        let turn = p.direction.as_ref().map(|(name, d)| {
            let e = if base.abs() < 1e-9 { name.clone() } else if base > 0.0 { format!("{name} + {} deg", num(base)) } else { format!("{name} - {} deg", num(-base)) };
            (e, base + d)
        });
        Anchor { click, x: p.frame.expr(0, &p.names[0]), y: p.frame.expr(1, &p.names[1]), turn }
    }

    /// A sketch point as expressions.
    fn point(&self, p: V2) -> Value {
        let d = sub(p, self.click);
        match &self.turn {
            None => json!([plus(&self.x, d[0], ""), plus(&self.y, d[1], "")]),
            Some((th, deg)) => {
                let r = at_angle(*deg);
                let (a, b) = (dot(d, r), dot(d, left(r)));
                let (cos, sin) = (format!(" * cos({th})"), format!(" * sin({th})"));
                json!([plus(&plus(&self.x, a, &cos), -b, &sin), plus(&plus(&self.y, a, &sin), b, &cos)])
            }
        }
    }

    /// An angle in degrees: the direction parameter's expression for straight words.
    fn angle(&self, deg: f64) -> Value {
        match &self.turn {
            Some((th, _)) => json!(th),
            None => json!(round6(deg)),
        }
    }
}

/// `e` plus `k` mm (times `factor`, such as " * cos(…)"), left out when `k` is 0.
fn plus(e: &str, k: f64, factor: &str) -> String {
    if k.abs() < 5e-7 {
        e.to_string()
    } else if k > 0.0 {
        format!("{e} + {} mm{factor}", num(k))
    } else {
        format!("{e} - {} mm{factor}", num(-k))
    }
}

/// A point as the anchor writes it, or as plain numbers for words that follow a curve.
fn point(anchor: Option<&Anchor>, p: V2) -> Value {
    match anchor {
        Some(a) => a.point(p),
        None => json!(tidy(p)),
    }
}

/// What a build made, for the reply and the saved record.
struct Made {
    name: String,
    body: String,
    /// The face the words are on, as found: saved, so an edit finds it again.
    place: Pick,
    font: String,
    features: Vec<String>,
    group: Option<u64>,
    parameters: Value,
    /// The place parameters, when the words have a place of their own.
    position: Option<Position>,
    /// Along a straight edge, from a spot the design held: the gap there now.
    gap: Option<f64>,
    warnings: Vec<String>,
    /// What an edit did besides what was asked, that is no loss (an older lettering got its
    /// place parameters).
    notes: Vec<String>,
    /// A camera looking straight at the words.
    look: Option<Value>,
}

impl Made {
    fn record(&self, s: &Settings) -> Value {
        json!({"name": self.name, "settings": s.to_json(), "group": self.group, "features": self.features, "body": self.body, "font": self.font})
    }

    /// How to move the words, in plain words for a person and an agent alike.
    fn moving(&self) -> String {
        match &self.position {
            Some(p) => {
                let turn = p.direction.as_ref().map(|(name, _)| format!(", and {name} turns them")).unwrap_or_default();
                format!(
                    "To move {}, change {} and {} in the Parameters table (mm; their comments say what they measure){turn}. Or use Edit Lettering and click a spot in Move to.",
                    self.name, p.names[0], p.names[1]
                )
            }
            None => format!("{}'s words follow the edge they were set along: to move them, use Edit Lettering and click another spot in Move to.", self.name),
        }
    }

    /// One sentence that says what was made and where: the body changed, the folder and its
    /// features, and the parameters.
    fn message(&self, s: &Settings) -> String {
        let words = s.text.replace('\n', " ");
        let words: String = if words.chars().count() > 40 { words.chars().take(39).chain(['…']).collect() } else { words };
        let how = match s.relief {
            Relief::Raised => format!("raised {} mm", num(s.depth)),
            Relief::Recessed => format!("recessed {} mm", num(s.depth)),
            Relief::Cut => "cut through".to_string(),
        };
        let params: Vec<&str> = self.parameters.as_object().into_iter().flat_map(|m| m.values()).filter_map(Value::as_str).collect();
        format!(
            "{}: \"{words}\" {how} on {}. History folder {}: {}. Parameters: {}.",
            self.name,
            self.body,
            self.name,
            self.features.join(", "),
            params.join(", ")
        )
    }

    /// The reply an agent reads: what was made and where, the settings it was made with (so a
    /// caller sees what an edit kept and changed), and the calls that change it.
    fn reply(&self, s: &Settings) -> Value {
        let mut next = vec![
            json!({"command": "parameters.change", "params": {"name": self.parameters["text"], "expression": "'New words'"}, "does": "changes the words; the lettering follows"}),
            json!({"command": "parameters.change", "params": {"name": self.parameters["size"], "expression": format!("{} mm", round6(s.size * 1.5))}, "does": "changes the size of the letters"}),
        ];
        if let Some(p) = &self.position {
            let key = p.frame.axes[0].key;
            next.push(json!({"command": "parameters.change", "params": {"name": p.names[0], "expression": format!("{} mm", num(p.values[0] + 5.0))}, "does": format!("moves the words 5 mm along {key}; {} moves them along {}", p.names[1], p.frame.axes[1].key)}));
        }
        next.push(json!({"command": "lettering.edit", "params": {"lettering": self.name, "line": "circle", "radius": 30}, "does": "changes anything else (line, side, relief, spacing, font), or the face with `place` (Move to). MCP: call_command id `lettering.edit` with {approval, params: <these params>}; a script: plugin.run with entry edit and these params"}));
        json!({
            "lettering": self.name,
            "message": self.message(s),
            "body": self.body,
            "folder": self.name,
            "folder_id": self.group,
            "features": self.features,
            "parameters": self.parameters,
            "at": self.position.as_ref().map(Position::at),
            "moving": self.moving(),
            "font": self.font,
            "settings": s.to_json(),
            "warnings": self.warnings,
            "notes": self.notes,
            "next": next,
            "look": self.look.as_ref().map(|camera| json!({
                "camera": camera,
                "does": "a picture of the words, face on: MCP `screenshot` with this `camera`, or `solidcraft-cli snapshot <design> --camera '<camera as JSON>' --out look.png`",
            })),
        })
    }
}

/// The face the words go on: its body and index, its lasting name, the point on it the words are
/// centred on, and whether it is flat.
struct Face {
    body: String,
    index: u64,
    name: Option<String>,
    point: V3,
    flat: bool,
}

impl Face {
    /// The face a pick names. A pick from the dialog has the body, the face's index and the point
    /// clicked; a program may give only a point, or a body and index. The index is trusted when
    /// the point lies on that face (or there is no point); otherwise the face under the point is
    /// found, so an edit still finds its face after features before it changed the indices.
    fn find(p: &Pick, design: &Design) -> Result<Face, PluginError> {
        let bodies: Vec<String> = match &p.body {
            Some(b) if design.bodies.iter().any(|x| x == b) => vec![b.clone()],
            Some(b) => return Err(invalid("place", format!("there is no body named `{b}` in the design: pick the face again"))),
            None => design.bodies.clone(),
        };
        if bodies.is_empty() {
            return Err(invalid("place", "the design has no solid body to put words on"));
        }
        // A point alone is looked for in every body, a call each, and a run has 256 calls.
        if bodies.len() > MAX_BODIES_SEARCHED {
            return Err(invalid("place", format!("the design has {} bodies: name the face's body too (`body`), or pick the face in the dialog", bodies.len())));
        }
        let faces_of = |body: &str| -> Result<Vec<Value>, PluginError> { Ok(run("model.faces", json!({"body": body}))?["faces"].as_array().cloned().unwrap_or_default()) };
        let not_found = || -> PluginError {
            let of = if bodies.len() <= 3 { bodies.join(" or ") } else { "any body".to_string() };
            match p.point {
                Some(pt) => invalid("place", format!("[{}, {}, {}] is not on a face of {of}: pick the face again, or give a point on it", round6(pt[0]), round6(pt[1]), round6(pt[2]))),
                None => invalid("place", format!("{of} has no face {}: pick the face again", p.index.unwrap_or(0))),
            }
        };

        // The dialog's pick: its body and face index, trusted when the point lies on that face.
        if let (Some(i), Some(body)) = (p.index, &p.body)
            && let Some(f) = faces_of(body)?.iter().find(|f| f["index"].as_u64() == Some(i))
            && p.point.is_none_or(|pt| distance(f, pt) <= 0.5)
        {
            return Face::on(body, f, p.point);
        }
        let Some(pt) = p.point else { return Err(not_found()) };

        // The face the point lies on, exactly: a click on a flat face is.
        let mut inside = Vec::new();
        for body in &bodies {
            let c = &run("inspect.classify_points", json!({"body": body, "points": [pt]}))?["results"][0];
            match c["class"].as_str() {
                Some("on") => {
                    if let Some(f) = faces_of(body)?.iter().find(|f| f["name"] == c["face"]) {
                        return Face::on(body, f, Some(pt));
                    }
                }
                Some("inside") => inside.push(body),
                _ => {}
            }
        }

        // A click on a round face lies on its drawn mesh, a little off the true surface: inside a
        // body under a post's side, outside it in a bore. With many bodies only those it is in
        // are searched.
        let near: Vec<&String> = if bodies.len() <= FEW_BODIES { bodies.iter().collect() } else { inside };
        let mut nearest: Option<(f64, &String, Value)> = None;
        for body in near {
            for f in faces_of(body)?.into_iter().filter(|f| f["surface_type"].as_str() != Some("plane")) {
                let d = distance(&f, pt);
                if nearest.as_ref().is_none_or(|(best, _, _)| d < *best) {
                    nearest = Some((d, body, f));
                }
            }
        }
        match nearest {
            // On the face itself, not just on its surface: a point above a cylinder's top lies on
            // the same infinite cylinder.
            Some((d, body, f)) if d <= 0.5 && run("inspect.classify_points", json!({"body": body, "points": [snap(&f, pt)]}))?["results"][0]["class"].as_str() == Some("on") => {
                Face::on(body, &f, Some(pt))
            }
            _ => Err(not_found()),
        }
    }

    fn on(body: &str, f: &Value, point: Option<V3>) -> Result<Face, PluginError> {
        let flat = f["surface_type"].as_str() == Some("plane");
        let name = f["name"].as_str().map(str::to_string);
        let index = f["index"].as_u64().ok_or_else(|| PluginError::Trap(format!("model.faces gave a face with no index: {f}")))?;
        let point = match point {
            Some(pt) => pt,
            None => middle(body, f, flat, name.as_deref())?,
        };
        Ok(Face { body: body.to_string(), index, name, point: snap(f, point), flat })
    }

    /// Opens the lettering's sketch: on the face itself when it is flat (attached to it, so it
    /// follows the face when the part changes), else on a plane touching the round face at the
    /// point. Returns the sketch's plane and the plane feature, if one was made.
    fn sketch(&self, names: &Names) -> Result<(Plane, Option<String>), PluginError> {
        let on = json!({"face": self.point, "body": self.body, "index": self.index});
        let plane_feature = if self.flat {
            run("sketch.create", json!({"plane": on, "project_edges": false, "name": names.sketch}))?;
            None
        } else {
            run("construct.plane.tangent", json!({"face": on, "at": self.point, "name": names.plane}))?;
            run("sketch.create", json!({"plane": names.plane, "name": names.sketch}))?;
            Some(names.plane.clone())
        };
        let inspected = run("sketch.inspect", json!({}))?;
        let plane = Plane::from_json(&inspected["world_plane"])
            .or_else(|| Plane::from_json(&inspected["plane"]))
            .ok_or_else(|| PluginError::Trap(format!("sketch.inspect gave no plane: {inspected}")))?;
        Ok((plane, plane_feature))
    }

    /// Whether a point lies on this face (not past its edge, in a hole or under something on it).
    fn holds(&self, p: V3) -> Result<bool, PluginError> {
        let c = &run("inspect.classify_points", json!({"body": self.body, "points": [p.map(round6)]}))?["results"][0];
        Ok(c["class"].as_str() == Some("on") && (self.name.is_none() || c["face"].as_str() == self.name.as_deref()))
    }

    /// Refuses words (and their drawn line, when `drawn`) that run past the face's edge or over
    /// a hole, naming the change that brings them back for this kind of line.
    fn check_fit(&self, points: &[V3], s: &Settings, drawn: bool) -> Result<(), PluginError> {
        if points.is_empty() {
            return Ok(());
        }
        let sample: Vec<V3> = spread(points, 256);
        // No `face` here: with one, a point under something raised on the face (inside the part)
        // is refused as a bad parameter, which fails the whole run.
        let reply = run("inspect.classify_points", json!({"body": self.body, "points": sample}))?;
        let results = reply["results"].as_array().cloned().unwrap_or_default();
        let off = results
            .iter()
            .filter(|r| r["class"].as_str() != Some("on") || (self.name.is_some() && r["face"].is_string() && r["face"].as_str() != self.name.as_deref()))
            .count();
        if off > 0 {
            let what = if drawn { "the words and their line run" } else { "the words run" };
            let (field, fix) = match s.line {
                Line::Edge if s.gap > s.size => ("gap", "bring the words nearer the edge (Gap), make them smaller (Size) or shorter, or click another spot along the edge"),
                Line::Circle if s.gap > s.size => ("gap", "bring the words nearer the circle (Gap), make the circle smaller (Radius), or click nearer the middle of the face"),
                Line::Circle => ("radius", "make the circle smaller (Radius), the words smaller (Size) or shorter, or click nearer the middle of the face"),
                Line::Edge => ("size", "make the words smaller (Size) or shorter, bring them nearer the edge (Gap), or click another spot along the edge"),
                _ if drawn && s.line_length > 0.0 => ("line_length", "make the line shorter (Line length), the words smaller (Size) or shorter, or click nearer the middle of the face"),
                _ => ("size", "make the words smaller (Size) or shorter, or click nearer the middle of the face"),
            };
            return Err(invalid(
                field,
                format!("{what} off the face ({off} of {} points checked lie past its edge, over a hole or under something raised on it): {fix}", results.len()),
            ));
        }
        Ok(())
    }
}

/// A point on a face picked with no point: the middle of a flat face when that lies on it (not
/// in a hole), else the point SolidCraft gives for picking it.
fn middle(body: &str, f: &Value, flat: bool, name: Option<&str>) -> Result<V3, PluginError> {
    let pick = vec3(&f["point"]).ok_or_else(|| PluginError::Trap(format!("model.faces gave a face with no point: {f}")))?;
    let Some(centroid) = vec3(&f["centroid"]).filter(|_| flat) else { return Ok(pick) };
    let c = &run("inspect.classify_points", json!({"body": body, "points": [centroid]}))?["results"][0];
    Ok(if c["class"].as_str() == Some("on") && (name.is_none() || c["face"].as_str() == name) { centroid } else { pick })
}

/// The point moved onto the face's true surface: a click on a round face's drawn mesh lies a
/// little inside it.
fn snap(f: &Value, p: V3) -> V3 {
    let norm = |v: V3| dot3(v, v).sqrt();
    let along = |o: V3, d: V3, k: f64| -> V3 { [o[0] + d[0] * k, o[1] + d[1] * k, o[2] + d[2] * k] };
    match f["surface_type"].as_str() {
        Some("plane") => match (vec3(&f["plane_normal"]), vec3(&f["centroid"])) {
            (Some(n), Some(c)) => {
                let n = unit3(n);
                along(p, n, -dot3(sub3(p, c), n))
            }
            _ => p,
        },
        Some("cylinder") => {
            let c = &f["cylinder"];
            match (vec3(&c["origin"]), vec3(&c["axis"]), c["radius"].as_f64()) {
                (Some(o), Some(a), Some(r)) => {
                    let a = unit3(a);
                    let foot = along(o, a, dot3(sub3(p, o), a));
                    let out = sub3(p, foot);
                    let d = norm(out);
                    if d > 1e-9 { along(foot, out, r / d) } else { p }
                }
                _ => p,
            }
        }
        Some("sphere") => match (vec3(&f["sphere"]["center"]), f["sphere"]["radius"].as_f64()) {
            (Some(c), Some(r)) => {
                let out = sub3(p, c);
                let d = norm(out);
                if d > 1e-9 { along(c, out, r / d) } else { p }
            }
            _ => p,
        },
        _ => p,
    }
}

/// At most `n` of the points, spread evenly through the list.
fn spread(points: &[V3], n: usize) -> Vec<V3> {
    if points.len() <= n {
        return points.iter().map(|p| p.map(round6)).collect();
    }
    (0..n).map(|i| points[i * points.len() / n].map(round6)).collect()
}

/// How far `p` is from the face's surface, in mm; infinite for a kind of face with no formula.
fn distance(face: &Value, p: V3) -> f64 {
    let norm = |v: V3| dot3(v, v).sqrt();
    match face["surface_type"].as_str() {
        Some("plane") => match (vec3(&face["plane_normal"]), vec3(&face["centroid"])) {
            (Some(n), Some(c)) => dot3(sub3(p, c), unit3(n)).abs(),
            _ => f64::INFINITY,
        },
        Some("cylinder") => {
            let c = &face["cylinder"];
            match (vec3(&c["origin"]), vec3(&c["axis"]), c["radius"].as_f64()) {
                (Some(o), Some(a), Some(r)) => {
                    let a = unit3(a);
                    let d = sub3(p, o);
                    let along = dot3(d, a);
                    (norm([d[0] - a[0] * along, d[1] - a[1] * along, d[2] - a[2] * along]) - r).abs()
                }
                _ => f64::INFINITY,
            }
        }
        Some("sphere") => match (vec3(&face["sphere"]["center"]), face["sphere"]["radius"].as_f64()) {
            (Some(c), Some(r)) => (norm(sub3(p, c)) - r).abs(),
            _ => f64::INFINITY,
        },
        Some("cone") => {
            let c = &face["cone"];
            match (vec3(&c["apex"]), vec3(&c["axis"]), c["half_angle_deg"].as_f64()) {
                (Some(apex), Some(a), Some(half)) => {
                    let a = unit3(a);
                    let d = sub3(p, apex);
                    let h = dot3(d, a);
                    let r = norm([d[0] - a[0] * h, d[1] - a[1] * h, d[2] - a[2] * h]);
                    let t = half.to_radians();
                    (r * t.cos() - h * t.sin()).abs()
                }
                _ => f64::INFINITY,
            }
        }
        _ => f64::INFINITY,
    }
}

fn ensure_text(name: &str, text: &str, params: &[Value], comment: &str) -> Result<(), PluginError> {
    // Quoted, so words that look like an expression ("A + B") stay words.
    let quoted = format!("'{}'", text.replace('\'', "''"));
    match store::find(params, name) {
        Some(p) if p["text"].as_str() == Some(text) => Ok(()),
        Some(_) => run("parameters.change", json!({"name": name, "expression": quoted})).map(|_| ()),
        None => run("parameters.add", json!({"name": name, "unit": "text", "expression": quoted, "comment": comment})).map(|_| ()),
    }
}

fn ensure_length(name: &str, mm: f64, params: &[Value], comment: &str) -> Result<(), PluginError> {
    let expression = format!("{} mm", round6(mm));
    match store::find(params, name) {
        // Same value: keep it, and any expression a person wrote there (say `H / 10`).
        Some(p) if p["value"].as_f64().is_some_and(|x| (x - mm).abs() < 1e-9) => Ok(()),
        Some(_) => run("parameters.change", json!({"name": name, "expression": expression})).map(|_| ()),
        None => run("parameters.add", json!({"name": name, "expression": expression, "comment": comment})).map(|_| ()),
    }
}

/// Brings the picked edge or sketch curve into the lettering's sketch (linked, as construction)
/// and reads back what it became there.
fn project(curve: &Curve, spot: &Spot) -> Result<Projected, PluginError> {
    let refer = match curve {
        Curve::Edge(p) => {
            let point = match (p.point, &p.body, p.index) {
                (Some(pt), _, _) => pt,
                (None, Some(body), Some(i)) => {
                    let edges = run("model.edges", json!({"body": body}))?;
                    edges["edges"]
                        .as_array()
                        .and_then(|all| all.iter().find(|e| e["index"].as_u64() == Some(i)))
                        .and_then(|e| vec3(&e["mid"]))
                        .ok_or_else(|| invalid("edge", format!("{body} has no edge {i} any more: pick the edge again")))?
                }
                _ => return Err(invalid("edge", "give the edge's `point` [x, y, z], or its `body` and `index`")),
            };
            let mut r = json!({"edge": point});
            if let Some(b) = &p.body {
                r["body"] = json!(b);
            }
            r
        }
        Curve::Sketch { sketch, id } => json!({"sketch": sketch, "curve": id}),
    };
    let reply = run("sketch.project", json!({"refs": [refer], "construction": true}))?;
    let id = reply["created"]["curves"]
        .as_array()
        .and_then(|a| a.first())
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("edge", "that edge or curve is already the face's border here, or lies edge-on to the face: pick another"))?
        .to_string();
    let inspected = run("sketch.inspect", json!({}))?;
    let c = inspected["curves"]
        .as_array()
        .and_then(|all| all.iter().find(|c| c["id"].as_str() == Some(id.as_str())))
        .cloned()
        .ok_or_else(|| PluginError::Trap(format!("projected curve {id} is not in the sketch")))?;
    let ends = (vec2(&c["start_at"]), vec2(&c["end_at"]));
    Ok(match (c["type"].as_str(), ends) {
        (Some("line"), (Some(from), Some(to))) => Projected::Line { from, to },
        (Some("circle" | "arc"), _) => Projected::Circle {
            center: vec2(&c["center_at"]).ok_or_else(|| PluginError::Trap(format!("no centre for {id}")))?,
            center_point: c["center"].as_str().map(str::to_string),
            radius: c["radius"].as_f64().ok_or_else(|| PluginError::Trap(format!("no radius for {id}")))?,
        },
        (_, (Some(from), Some(to))) => Projected::Other { id, from, to },
        _ => Projected::Other { id, from: spot.click, to: add(spot.click, spot.right) },
    })
}

/// Draws the guide the words follow, as construction geometry fixed where it is: by the place
/// parameters, or by the centre of the edge it follows. Straight words have none.
fn draw_guide(g: &Guide, anchor: Option<&Anchor>) -> Result<Option<String>, PluginError> {
    match g {
        Guide::Free { .. } => Ok(None),
        Guide::Arc { center, center_point, radius, mid, span } => {
            let start = add(*center, mul(at_angle(mid - span / 2.0), *radius));
            let end = add(*center, mul(at_angle(mid + span / 2.0), *radius));
            let (c, a, b) = match center_point {
                // round an edge: its ends fixed from the edge's centre, so it follows the edge
                Some(id) => {
                    let from = |p: V2| {
                        let d = sub(p, *center);
                        json!([plus(&format!("{id}.x"), d[0], ""), plus(&format!("{id}.y"), d[1], "")])
                    };
                    (json!(id), from(start), from(end))
                }
                None => (point(anchor, *center), point(anchor, start), point(anchor, end)),
            };
            first(&run("sketch.arc.center_point", json!({"center": c, "start": a, "end": b, "construction": true}))?, "curves").map(Some)
        }
        Guide::Curve { id, offset, toward } => {
            if *offset <= 0.0 {
                return Ok(Some(id.clone()));
            }
            let r = run("sketch.offset", json!({"curves": [id], "distance": offset, "side": tidy(*toward), "construction": true, "chain": false}))?;
            r["created"]["curves"]
                .as_array()
                .and_then(|a| a.first())
                .and_then(Value::as_str)
                .map(|c| Some(c.to_string()))
                .ok_or_else(|| PluginError::Trap(format!("sketch.offset made no curve: {r}")))
        }
    }
}

/// Places the words on the guide, in the font chosen. SolidCraft draws a letter the font lacks
/// as a box and only warns; the plugin refuses instead, naming the letters and fonts that have
/// them. Returns the text's link and SolidCraft's other warnings.
fn words(names: &Names, s: &Settings, guide: Option<&str>, layout: &Layout, spot: &Spot, anchor: Option<&Anchor>) -> Result<(String, Vec<String>), PluginError> {
    let mut args = json!({
        "text_expression": names.text,
        "align": "center",
        "vertical_align": layout.valign,
        "height": names.size,
        "font": s.font,
        "bold": s.style.bold(),
        "italic": s.style.italic(),
        "letter_spacing": letter_spacing(layout.spacing, s.spacing, &names.size),
    });
    match (&layout.guide, guide) {
        // Straight words stand at a point and read at an angle, both following the parameters.
        (Guide::Free { at, angle }, _) => {
            args["at"] = point(anchor, *at);
            args["angle"] = match anchor {
                Some(a) => a.angle(*angle),
                None => json!(round6(*angle)),
            };
        }
        (_, Some(path)) => {
            args["at"] = json!(tidy(spot.click));
            args["path"] = json!(path);
            args["reverse"] = json!(layout.reverse);
        }
        (_, None) => return Err(PluginError::Trap("a guide curve was expected".into())),
    }
    let reply = run("sketch.text", args)?;
    let link = reply["link"].as_str().ok_or_else(|| PluginError::Trap(format!("sketch.text gave no link: {reply}")))?.to_string();
    let curves = reply["curves"].as_array().map_or(0, Vec::len);
    if curves > MAX_CURVES {
        return Err(invalid(
            "text",
            format!("is too long for one lettering: its letters make {curves} outline curves, and SolidCraft lets a plugin read back about {MAX_CURVES} at once (some 80 Latin letters). Split the words into two letterings, or use fewer letters"),
        ));
    }
    let warnings: Vec<String> = reply["warnings"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect();
    let lacks: Vec<String> = warnings.iter().filter_map(|w| fonts::missing(w)).collect();
    if !lacks.is_empty() {
        let letters = lacks.join(", ");
        return Err(invalid(
            "font",
            format!("{} has no letters for {letters}: choose an installed font that has them in Font ({})", fonts::shown(&s.font), fonts::advice(&letters)),
        ));
    }
    Ok((link, warnings))
}

/// The extra room between letters, as SolidCraft's `letter_spacing` takes it: what a curve needs
/// (`auto`, in letter sizes, so it follows the Size parameter) plus what the person asked for, in mm.
fn letter_spacing(auto: f64, extra: f64, size: &str) -> Value {
    let auto = (auto > 1e-4).then(|| format!("{auto:.4} * {size}"));
    let extra = (extra.abs() > 1e-9).then(|| round6(extra));
    match (auto, extra) {
        (Some(a), Some(e)) if e < 0.0 => json!(format!("{a} - {}", -e)),
        (Some(a), Some(e)) => json!(format!("{a} + {e}")),
        (Some(a), None) => json!(a),
        (None, Some(e)) => json!(e),
        (None, None) => json!(0),
    }
}

/// Draws the shown line: a strip under straight words, a curved strip under arched words, a
/// ring for a circle. Its length follows the words unless one is given. Returns points along
/// its outline, in the sketch, for the check that it lies on the face.
fn draw_band(band: &Band, outline: &[(V2, V3)], s: &Settings, anchor: Option<&Anchor>) -> Result<Vec<V2>, PluginError> {
    let words: Vec<V2> = outline.iter().map(|(p, _)| *p).collect();
    let round = |center: V2, r: f64, from: f64, span: f64| -> Vec<V2> { (0..=16).map(|i| add(center, mul(at_angle(from + span * i as f64 / 16.0), r))).collect() };
    match band {
        Band::Strip { center, dir, width, length } => {
            let (mid, length) = if *length > 0.0 {
                (*center, *length)
            } else {
                let ts: Vec<f64> = words.iter().map(|p| dot(sub(*p, *center), *dir)).collect();
                match bounds(&ts) {
                    Some((lo, hi)) => (add(*center, mul(*dir, (lo + hi) / 2.0)), hi - lo + s.size),
                    None => (*center, 3.0 * s.size),
                }
            };
            let (h, w) = (mul(*dir, length / 2.0), mul(left(*dir), width / 2.0));
            let corners = [sub(sub(mid, h), w), sub(add(mid, h), w), add(add(mid, h), w), add(sub(mid, h), w)].map(tidy);
            run("sketch.line", json!({"points": corners.map(|c| point(anchor, c)), "closed": true}))?;
            Ok(corners.to_vec())
        }
        Band::Sector { center, radius, width, mid, length } => {
            let inner = radius - width / 2.0;
            if inner <= 0.0 {
                return Err(invalid("line_width", format!("is wider than the arc's radius allows: make it less than {:.1} mm", 2.0 * radius)));
            }
            let (mid, span) = if *length > 0.0 {
                (*mid, (length / radius).to_degrees())
            } else {
                let angles: Vec<f64> = words.iter().map(|p| wrap(angle(sub(*p, *center)) - mid)).collect();
                match bounds(&angles) {
                    Some((lo, hi)) => (mid + (lo + hi) / 2.0, hi - lo + (s.size / radius).to_degrees()),
                    None => (*mid, (3.0 * s.size / radius).to_degrees()),
                }
            };
            let span = span.min(359.0);
            let outer = radius + width / 2.0;
            let arc = |r: f64| -> Result<String, PluginError> {
                let start = add(*center, mul(at_angle(mid - span / 2.0), r));
                let end = add(*center, mul(at_angle(mid + span / 2.0), r));
                first(&run("sketch.arc.center_point", json!({"center": point(anchor, *center), "start": point(anchor, start), "end": point(anchor, end)}))?, "curves")
            };
            let (a, b) = (arc(outer)?, arc(inner)?);
            run("sketch.line", json!({"points": [format!("{a}.start"), format!("{b}.start")]}))?;
            run("sketch.line", json!({"points": [format!("{a}.end"), format!("{b}.end")]}))?;
            let mut points = round(*center, outer, mid - span / 2.0, span);
            points.extend(round(*center, inner, mid - span / 2.0, span));
            Ok(points)
        }
        Band::Ring { center, center_point, radius, width } => {
            let inner = radius - width / 2.0;
            if inner <= 0.0 {
                return Err(invalid("line_width", format!("is wider than the circle allows: make it less than {:.1} mm", 2.0 * radius)));
            }
            let c = match center_point {
                Some(id) => json!(id),
                None => point(anchor, *center),
            };
            // A circle's radius stays free unless dimensioned: dimensioned, the ring can't be dragged.
            for r in [radius + width / 2.0, inner] {
                let circle = first(&run("sketch.circle.center", json!({"center": c, "radius": r}))?, "curves")?;
                run("sketch.dimension", json!({"entities": [circle], "type": "radius", "value": format!("{} mm", num(r)), "scale_sketch": false}))?;
            }
            let mut points = round(*center, radius + width / 2.0, 0.0, 360.0);
            points.extend(round(*center, inner, 0.0, 360.0));
            Ok(points)
        }
    }
}

/// The points of the words' outlines, in the sketch and in the world, from `sketch.inspect`.
fn word_points(link: &str) -> Result<Vec<(V2, V3)>, PluginError> {
    let inspected = run("sketch.inspect", json!({}))?;
    Ok(inspected["points"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|p| p["link"].as_str() == Some(link))
        .filter_map(|p| Some((vec2(&p["at"])?, vec3(&p["world"])?)))
        .collect())
}

/// A camera that looks straight at the words (and their line), framing them, in the form MCP's
/// `screenshot {camera}` and `solidcraft-cli snapshot --camera` take: so an agent can see what
/// it made. Yaw 0 looks along +Y and pitch π/2 straight down, as SolidCraft's `view.apply` has
/// them.
fn camera(points: &[V3], plane: &Plane) -> Option<Value> {
    if points.is_empty() {
        return None;
    }
    let lo = [0, 1, 2].map(|i| points.iter().map(|p| p[i]).fold(f64::INFINITY, f64::min));
    let hi = [0, 1, 2].map(|i| points.iter().map(|p| p[i]).fold(f64::NEG_INFINITY, f64::max));
    let span = sub3(hi, lo);
    let n = plane.normal();
    let pitch = n[2].clamp(-1.0, 1.0).asin();
    let yaw = if n[0].abs() + n[1].abs() < 1e-9 { 0.0 } else { (-n[0]).atan2(-n[1]) };
    let target = [0, 1, 2].map(|i| round6((lo[i] + hi[i]) / 2.0));
    Some(json!({
        "target": target,
        "yaw": round6(yaw),
        "pitch": round6(pitch),
        "distance": round6(dot3(span, span).sqrt().max(10.0) * 1.5),
    }))
}

/// Refuses words longer than the arc or circle they follow: past its end they would run on round
/// and cross each other. Their outline must leave an opening of at least a letter's height
/// between the words' two ends.
fn check_wrap(outline: &[(V2, V3)], guide: &Guide, s: &Settings) -> Result<(), PluginError> {
    let Guide::Arc { center, radius, .. } = guide else { return Ok(()) };
    let mut angles: Vec<f64> = outline.iter().map(|(p, _)| angle(sub(*p, *center)).rem_euclid(360.0)).collect();
    if angles.len() < 2 {
        return Ok(());
    }
    angles.sort_by(f64::total_cmp);
    let opening = angles.windows(2).map(|w| w[1] - w[0]).fold(angles[0] + 360.0 - angles[angles.len() - 1], f64::max);
    if opening >= (s.size / radius.max(1e-6)).to_degrees().min(180.0) {
        return Ok(());
    }
    let (field, fix) = match s.line {
        Line::Circle => ("radius", "make the circle bigger (Radius), or the words smaller (Size) or shorter"),
        Line::Arc => ("radius", "make the arc wider (a larger Radius), the words smaller (Size) or shorter, or choose Straight"),
        _ => ("size", "make the words smaller (Size) or shorter"),
    };
    let what = if s.line == Line::Arc { "arc" } else { "circle" };
    Err(invalid(field, format!("the words are longer than the {what} they follow, so they would run all the way round and cross: {fix}")))
}

fn bounds(xs: &[f64]) -> Option<(f64, f64)> {
    let lo = xs.iter().cloned().fold(f64::INFINITY, f64::min);
    let hi = xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    (lo.is_finite() && hi > lo).then_some((lo, hi))
}

/// The regions inside an even number of the sketch's loops, as profile indices: a drawn ring
/// raises as a ring and the words inside it stay words. (SolidCraft's own "all" raises every
/// region but a letter's inside, so it would fill the ring's middle.)
fn even_odd(profiles: &Value) -> Vec<u64> {
    let list = profiles.as_array().cloned().unwrap_or_default();
    let loop_of = |v: &Value| -> Vec<String> {
        let mut ids: Vec<String> = v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect();
        ids.sort();
        ids
    };
    let outer: Vec<Vec<String>> = list.iter().map(|p| loop_of(&p["curves"])).collect();
    // The region a region sits in: the one that has the region's outline as a hole.
    let mut parent: Vec<Option<usize>> = vec![None; list.len()];
    for (i, p) in list.iter().enumerate() {
        for hole in p["holes"].as_array().into_iter().flatten() {
            let hole = loop_of(hole);
            if let Some(j) = outer.iter().position(|o| *o == hole) {
                parent[j] = Some(i);
            }
        }
    }
    let depth = |mut j: usize| -> usize {
        let mut d = 0;
        while let Some(p) = parent[j] {
            d += 1;
            j = p;
            if d > list.len() {
                break;
            }
        }
        d
    };
    (0..list.len()).filter(|&j| depth(j) % 2 == 0).map(|j| list[j]["index"].as_u64().unwrap_or(j as u64)).collect()
}

/// Raises, sinks or cuts the sketch's profiles: `chosen` ones, or all. Returns SolidCraft's
/// warning, if any.
///
/// A flat face takes a plain extrude: on SolidCraft 0.67 an emboss of turned or curved words
/// leaves the face so that the next emboss on it fails ("a vertex tolerance over 1 mm"), and a
/// second lettering on the same face is the common case. A round face takes an emboss, which
/// wraps the words onto it.
fn relief(names: &Names, s: &Settings, face: &Face, profiles: u64, chosen: Option<Vec<u64>>) -> Result<Vec<String>, PluginError> {
    let mut args = json!({"sketch": names.sketch, "targets": [face.body], "name": names.relief});
    let command = if face.flat {
        match s.relief {
            Relief::Raised => {
                args["operation"] = json!("join");
                args["distance"] = json!(names.depth);
            }
            Relief::Recessed => {
                args["operation"] = json!("cut");
                args["direction"] = json!("negative");
                args["distance"] = json!(names.depth);
            }
            Relief::Cut => {
                // Through the wall under the words and no further: on a hollow part, To Next
                // stops where the material ends, so the far wall stays whole.
                args["operation"] = json!("cut");
                args["direction"] = json!("negative");
                args["to_next"] = json!(true);
                // Every profile, the letters' insides too: an O cut through leaves no loose middle.
                args["profiles"] = json!((0..profiles).collect::<Vec<u64>>());
            }
        }
        "solid.extrude"
    } else {
        args["depth"] = json!(names.depth);
        args["mode"] = json!(if s.relief == Relief::Raised { "emboss" } else { "deboss" });
        args["face"] = json!(face.point);
        "solid.emboss"
    };
    if let Some(chosen) = chosen
        && s.relief != Relief::Cut
    {
        args["profiles"] = json!(chosen);
    }
    let reply = run(command, args)?;
    if reply["created_bodies"].as_array().is_some_and(|a| !a.is_empty()) {
        return Err(match s.relief {
            Relief::Cut => invalid("relief", "cutting these words through splits the part into pieces: make the words smaller, move them, or choose Recessed"),
            _ => invalid("depth", "the letters go right through the part at this depth and leave loose pieces: make Depth less than the part is thick, or choose Cut through"),
        });
    }
    Ok(reply["warning"].as_str().map(str::to_string).into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ring (two circles) round the words "HO": the ring, H and the O raise; the ring's middle
    /// and the O's inside don't. Profiles as SolidCraft 0.67's `sketch.inspect` gives them.
    #[test]
    fn a_ring_raises_as_a_ring() {
        let profiles = json!([
            {"index": 0, "curves": ["c1"], "holes": [["c2"]]},
            {"index": 1, "curves": ["c2"], "holes": [["l1", "l2"], ["n1", "n2"]]},
            {"index": 2, "curves": ["l2", "l1"], "holes": []},
            {"index": 3, "curves": ["n1", "n2"], "holes": [["n3", "n4"]]},
            {"index": 4, "curves": ["n4", "n3"], "holes": []}
        ]);
        assert_eq!(even_odd(&profiles), vec![0, 2, 3]);
    }
}
