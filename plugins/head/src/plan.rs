//! The commands that build one head, in order. The plugin runs them one by one; `head-tool
//! script` writes the same list as a `solidcraft-cli run` script, so the geometry can be tried
//! without the app.
//!
//! The head is built life size (230 mm, chin to crown) at the origin, where SolidCraft's booleans
//! are at home, and a final Scale makes it the asked height, driven by the `HeadN_size`
//! parameter. It ends as a few bodies, one per color, that do not overlap: skin, hair (with
//! brows and beard), eyes (or eye whites and irises) and, if asked, lips.

use crate::face::V3;
use crate::settings::{self, Settings};
use crate::shape::{self, BeardRegion, H_LIFE, Head, P2, TOP, BALD_TOP};
use serde_json::{Value, json};

/// The names one head gives its folder, features, bodies and parameter.
#[derive(Clone, Debug)]
pub struct Names {
    pub n: u64,
    pub group: String,
    pub size: String,
}

impl Names {
    pub fn new(n: u64) -> Names {
        Names { n, group: format!("Head {n}"), size: format!("Head{n}_size") }
    }
    pub fn of(&self, part: &str) -> String {
        format!("{} {part}", self.group)
    }
    /// The comment the size parameter is made with; a renamed parameter is found by it.
    pub fn size_comment(&self) -> String {
        format!("Height of {}, chin to the top of the head", self.group)
    }
    /// Every body name a head of this number may use on its way (copies included), to check that
    /// none is taken before building.
    pub fn bodies(&self) -> Vec<String> {
        let mut out = Vec::new();
        for part in ["skin", "neck", "ear", "eyeball", "eye", "iris", "eye opening", "brow", "brow cut", "lips", "lips cut", "hair", "hair front cut", "hair side cut", "bun", "beard", "beard region", "mouth opening", "eyes", "eye whites", "irises", "brows"] {
            let b = self.of(part);
            out.push(format!("{b} (2)"));
            out.push(b);
        }
        out
    }
}

pub struct Step {
    pub command: &'static str,
    pub params: Value,
}

/// What a plan makes: its steps, and what the reply and the tidy-up need to know.
pub struct Plan {
    pub steps: Vec<Step>,
    /// Every feature and sketch made, for the timeline folder.
    pub features: Vec<String>,
    /// The sketches, to hide.
    pub sketches: Vec<String>,
    /// The bodies left at the end, with their color.
    pub bodies: Vec<(String, String)>,
    /// A camera looking at the head, three-quarter from the front.
    pub camera: Value,
}

fn r5(x: f64) -> f64 {
    (x * 1e5).round() / 1e5
}

fn pt3(p: V3) -> Value {
    json!([r5(p[0]), r5(p[1]), r5(p[2])])
}

fn pts2(points: &[P2]) -> Value {
    Value::Array(points.iter().map(|q| json!([r5(q[0]), r5(q[1])])).collect())
}

struct B<'a> {
    head: &'a Head,
    steps: Vec<Step>,
    features: Vec<String>,
    sketches: Vec<String>,
}

impl B<'_> {
    fn add(&mut self, command: &'static str, params: Value) {
        if let Some(name) = params.get("name").and_then(Value::as_str) {
            if command == "sketch.create" {
                self.sketches.push(name.to_string());
            }
            self.features.push(name.to_string());
        }
        self.steps.push(Step { command, params });
    }

    /// A horizontal section through face-space height z, as a closed spline.
    fn section(&mut self, name: String, z: f64, ring: &[P2]) {
        let h = self.head;
        let pts: Vec<P2> = ring.iter().map(|q| [q[0] / h.k, q[1] / h.k]).collect();
        self.add("sketch.create", json!({"plane": "XY", "offset": r5(z + h.neck_length), "name": name}));
        self.add("sketch.spline.fit_point", json!({"points": pts2(&pts), "periodic": true}));
    }

    /// A front-view outline (face-space x, z) as a sketch on a plane in front of the face; the
    /// sketch's own axes run along X and down Z.
    fn front_sketch(&mut self, name: String, outline: &[P2], smooth: bool) {
        let h = self.head;
        let pts: Vec<P2> = outline.iter().map(|q| [q[0] / h.k, -(q[1] + h.neck_length)]).collect();
        self.add("sketch.create", json!({"plane": "XZ", "offset": -FRONT, "name": name}));
        if smooth {
            self.add("sketch.spline.fit_point", json!({"points": pts2(&pts), "periodic": true}));
        } else {
            self.add("sketch.line", json!({"points": pts2(&pts), "closed": true}));
        }
    }

    /// A prism from in front of the face back to face-space Y `back`, from a front sketch.
    fn front_prism(&mut self, sketch: &str, body: String, back: f64) {
        let d = back / self.head.k + FRONT;
        self.add("solid.extrude", json!({"sketch": sketch, "distance": r5(d), "direction": "positive", "operation": "new", "body_name": body.clone(), "name": body}));
    }

    fn combine(&mut self, name: String, target: &str, tools: &[String], operation: &str, keep: bool) {
        let mut p = json!({"target": target, "tools": tools, "operation": operation, "name": name});
        if keep {
            p["keep_tools"] = json!(true);
        }
        self.add("solid.combine", p);
    }
}

/// Not a SolidCraft command: the step where build.rs joins the pieces a cut split a body into.
pub const GATHER: &str = "head.gather";

/// How far in front of the face (Y, mm) the front sketches lie.
const FRONT: f64 = 300.0;

/// The color a choice field names.
pub fn color_of(key: &str, choice: &str) -> String {
    let list: &[settings::Choice] = match key {
        "skin" => &settings::SKIN,
        "hair_color" => &settings::HAIR_COLOR,
        "eye_color" => &settings::EYE_COLOR,
        _ => &[],
    };
    list.iter().find(|c| c.key == choice).and_then(|c| c.color).unwrap_or("#888888").to_string()
}

/// Lips a little darker and redder than the skin, or red.
fn lips_color(s: &Settings) -> String {
    if s.pick("lips_color") == "red" {
        return "#a8232e".into();
    }
    let skin = color_of("skin", s.pick("skin"));
    let v = |i: usize| u8::from_str_radix(&skin[1 + 2 * i..3 + 2 * i], 16).unwrap_or(128) as f64;
    let (r, g, b) = (v(0) * 0.86, v(1) * 0.62, v(2) * 0.62);
    format!("#{:02x}{:02x}{:02x}", r as u8, g as u8, b as u8)
}

/// The plan for one head. `preview` leaves out the booleans that only tidy the colors (the
/// dialog's preview shows the same shape and colors, the neck, ears, eyes and beard as bodies of
/// their own over the skin, in about half the time).
pub fn plan(head: &Head, s: &Settings, names: &Names, preview: bool) -> Plan {
    let mut b = B { head, steps: Vec::new(), features: Vec::new(), sketches: Vec::new() };
    let nm = |p: &str| names.of(p);
    let w = |p: V3| head.w(p);
    let skin = nm("skin");
    let hair_style = shape::hair_style(s.pick("hair"));
    let beard = shape::beard_style(s.pick("beard"));
    let ears = !hair_style.as_ref().is_some_and(|h| h.covers_ears);
    let whites = s.pick("eyes") == "whites";
    let lips = s.pick("lips_color") != "skin";

    // 1. The skin: one loft through the face's sections, a dome for the crown and one under the
    // chin, the neck and the ears.
    let levels = head.levels();
    let mut sections = Vec::new();
    for (i, &z) in levels.iter().enumerate() {
        let name = nm(&format!("section {}", i + 1));
        // The lowest and the highest carry the domes.
        let ring = if i == 0 || i + 1 == levels.len() { head.dome_ring(z) } else { head.ring(z) };
        b.section(name.clone(), z, &ring);
        sections.push(json!({"sketch": name}));
    }
    b.add("solid.loft", json!({"sections": sections, "operation": "new", "body_name": skin, "name": nm("skin"), "continuity": ["g1", "g1"]}));
    let top_c = head.ring_center(TOP);
    b.add("solid.dome", json!({"face": pt3(w([0.0, top_c[1], TOP])), "height": r5(H_LIFE - TOP), "body": skin, "name": nm("crown")}));
    let z0 = levels[0];
    let low_c = head.ring_center(z0);
    b.add("solid.dome", json!({"face": pt3(w([0.0, low_c[1], z0])), "height": r5((z0 - head.p(crate::face::lm::CHIN)[2]).max(0.5)), "body": skin, "name": nm("under the chin")}));
    let (base, top, r0, r1) = head.neck();
    let (wb, wt) = (w(base), w(top));
    let d = [wt[0] - wb[0], wt[1] - wb[1], wt[2] - wb[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let neck = nm("neck");
    b.add("solid.cone", json!({"radius": r5(r0 / head.k), "top_radius": r5(r1 / head.k), "height": r5(len), "base": pt3(wb), "axis": [r5(d[0] / len), r5(d[1] / len), r5(d[2] / len)], "operation": "new", "body_name": neck, "name": neck}));
    let mut joined = vec![neck.clone()];
    if ears {
        let ear = nm("ear");
        let c = w(head.ear_center());
        // Made at the origin, sized and turned there, then moved to its place: SolidCraft's
        // check refuses some ellipsoids turned about a point far from the origin.
        b.add("solid.sphere", json!({"radius": 1, "center": [0, 0, 0], "operation": "new", "body_name": ear, "name": ear}));
        let es = head.ear_size;
        b.add("solid.scale", json!({"bodies": [ear], "factors": [r5(9.0 * es), r5(17.0 * es), r5(31.0 * es)], "origin": [0, 0, 0], "name": nm("ear size")}));
        // Tilted back 15 degrees, turned out from the head.
        let (a1, a2) = ((-15.0f64).to_radians(), head.ear_turn.to_radians());
        let rx = [[1.0, 0.0, 0.0], [0.0, a1.cos(), -a1.sin()], [0.0, a1.sin(), a1.cos()]];
        let rz = [[a2.cos(), -a2.sin(), 0.0], [a2.sin(), a2.cos(), 0.0], [0.0, 0.0, 1.0]];
        let mut r = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                r[i][j] = (0..3).map(|k| rz[i][k] * rx[k][j]).sum();
            }
        }
        let m: Vec<Value> = (0..3).map(|i| json!([r[i][0], r[i][1], r[i][2], 0.0])).collect();
        b.add("solid.move", json!({"bodies": [ear], "matrix": m, "name": nm("ear turn")}));
        b.add("solid.move", json!({"bodies": [ear], "translate": pt3(c), "name": nm("ear place")}));
        b.add("solid.mirror", json!({"bodies": [ear], "plane": "YZ", "body_names": [format!("{ear} (2)")], "name": nm("ears")}));
        joined.push(ear.clone());
        joined.push(format!("{ear} (2)"));
    }
    if !preview {
        b.combine(nm("join"), &skin, &joined, "join", false);
    }

    // 2. The eyes: an eyeball bulging out of the face, cut to the eye's opening.
    let eye = if whites { nm("eye whites") } else { nm("eyes") };
    let ec = head.eye_center();
    let r_ball = 12.0;
    b.add("solid.sphere", json!({"radius": r_ball, "center": pt3(w([ec[0], ec[1] + r_ball - 1.8, ec[2]])), "operation": "new", "body_name": eye, "name": nm("eyeball")}));
    let opening = nm("eye opening");
    b.front_sketch(opening.clone(), &head.eye_opening(), true);
    b.front_prism(&opening, nm("eye cut"), ec[1] + 20.0);
    b.combine(nm("eye shape"), &eye, &[nm("eye cut")], "intersect", false);
    let mut eye_bodies = vec![eye.clone()];
    let iris = nm("irises");
    if whites {
        // The iris reaches 3 mm into the eyeball, so the white stays one piece behind it.
        let wc = w([ec[0], -FRONT, ec[2]]);
        b.add("solid.cylinder", json!({"radius": r5(0.205 * head.eye_width() / head.k), "height": r5((FRONT + ec[1] + 3.0) / head.k), "base": pt3(wc), "axis": [0, 1, 0], "operation": "new", "body_name": iris, "name": iris}));
        b.combine(nm("iris shape"), &iris, &[eye.clone()], "intersect", true);
        b.combine(nm("eye white"), &eye, &[iris.clone()], "cut", true);
        eye_bodies.push(iris.clone());
    }
    // The other eye: the mirror image, joined to this one (two pieces, one body).
    let copies: Vec<String> = eye_bodies.iter().map(|e| format!("{e} (2)")).collect();
    b.add("solid.mirror", json!({"bodies": eye_bodies, "plane": "YZ", "body_names": copies, "name": nm("other eye")}));
    for e in &eye_bodies {
        b.combine(format!("{e} together"), e, &[format!("{e} (2)")], "join", false);
        if let Some(last) = b.steps.last_mut() {
            last.params["touching"] = json!("one_body");
        }
    }

    // 3. Brows and lips: the skin inside their outlines, as bodies of their own.
    let brow = nm("brows");
    let mut cutters: Vec<String> = Vec::new();
    {
        let outline = head.brow_outline();
        let back = head.back_of(&outline, 14.0);
        b.front_sketch(nm("brow outline"), &outline, true);
        b.front_prism(&nm("brow outline"), brow.clone(), back);
        b.front_prism(&nm("brow outline"), nm("brow cut"), back);
        b.combine(nm("brow shape"), &brow, &[skin.clone()], "intersect", true);
        b.add("solid.mirror", json!({"bodies": [brow, nm("brow cut")], "plane": "YZ", "body_names": [format!("{brow} (2)"), format!("{} (2)", nm("brow cut"))], "name": nm("other brow")}));
        b.combine(nm("brows together"), &brow, &[format!("{brow} (2)")], "join", false);
        if let Some(last) = b.steps.last_mut() {
            last.params["touching"] = json!("one_body");
        }
        cutters.extend([nm("brow cut"), format!("{} (2)", nm("brow cut"))]);
    }
    if lips {
        let outline = head.lips_outline();
        let back = head.back_of(&outline, 12.0);
        b.front_sketch(nm("lips outline"), &outline, true);
        b.front_prism(&nm("lips outline"), nm("lips"), back);
        b.front_prism(&nm("lips outline"), nm("lips cut"), back);
        b.combine(nm("lips shape"), &nm("lips"), &[skin.clone()], "intersect", true);
        cutters.push(nm("lips cut"));
    }

    // 4. Hair: a shell round the skull, cut along the hairline. The two cutters, joined, are also
    // what the skin keeps: so skin and hair meet on the cutters' flat faces and never overlap.
    let hair = nm("hair");
    let keep = nm("hair front cut");
    if let Some(st) = &hair_style {
        let mut secs = Vec::new();
        let mut levels = head.hair_sections(st);
        if st.bald_top {
            let top_ring = levels.last().map(|(_, r)| r.clone()).unwrap_or_default();
            levels.retain(|(z, _)| *z < TOP - 1.0);
            levels.push((BALD_TOP + 2.0, top_ring));
        }
        for (i, (z, ring)) in levels.iter().enumerate() {
            let name = nm(&format!("hair section {}", i + 1));
            b.section(name.clone(), *z, ring);
            secs.push(json!({"sketch": name}));
        }
        let cont = if st.bald_top { json!(["g0", "g0"]) } else { json!(["g0", "g1"]) };
        b.add("solid.loft", json!({"sections": secs, "operation": "new", "body_name": hair, "name": nm("hair shell"), "continuity": cont}));
        if !st.bald_top {
            let c = head.ring_center(TOP);
            b.add("solid.dome", json!({"face": pt3(w([0.0, c[1], TOP])), "height": r5(H_LIFE - TOP + st.top), "body": hair, "name": nm("hair crown")}));
        }
        let front = nm("hairline");
        b.front_sketch(front.clone(), &head.hair_front_cut(st), false);
        b.front_prism(&front, keep.clone(), head.hair_cut_y());
        let side = nm("hair side line");
        let line: Vec<P2> = head.hair_side_cut(st).iter().map(|q| [q[0] / head.k, q[1] + head.neck_length]).collect();
        b.add("sketch.create", json!({"plane": "YZ", "offset": -FRONT, "name": side}));
        b.add("sketch.line", json!({"points": pts2(&line), "closed": true}));
        b.add("solid.extrude", json!({"sketch": side, "distance": 2.0 * FRONT, "direction": "positive", "operation": "new", "body_name": nm("hair side cut"), "name": nm("hair side cut")}));
        let mut cuts = vec![keep.clone(), nm("hair side cut")];
        if st.bald_top {
            // The crown stays skin: everything above the band's top.
            let crown = nm("bald crown");
            let z = w([0.0, 0.0, BALD_TOP])[2];
            b.add("solid.box", json!({"corner": [-400, -400, r5(z)], "length": 800, "width": 800, "height": 400, "operation": "new", "body_name": crown, "name": crown}));
            cuts.push(crown);
        }
        b.combine(nm("haircut"), &hair, &cuts, "cut", true);
        b.combine(nm("below the hair"), &keep, &cuts[1..], "join", false);
        if st.bun {
            let (c, r) = head.bun();
            let bun = nm("bun");
            b.add("solid.sphere", json!({"radius": 1, "center": pt3(w(c)), "operation": "new", "body_name": bun, "name": bun}));
            b.add("solid.scale", json!({"bodies": [bun], "factors": [r5(r[0] / head.k), r5(r[1] / head.k), r5(r[2])], "origin": pt3(w(c)), "name": nm("bun size")}));
            b.combine(nm("bun on"), &hair, &[bun], "join", false);
        }
    }

    // 5. Beard: a shell over the lower face, cut to the beard's outline and round the mouth.
    let beard_body = nm("beard");
    if let Some((t, region)) = beard {
        let mut secs = Vec::new();
        let rings = head.beard_sections(t, region);
        for (i, (z, ring)) in rings.iter().enumerate() {
            let name = nm(&format!("beard section {}", i + 1));
            b.section(name.clone(), *z, ring);
            secs.push(json!({"sketch": name}));
        }
        b.add("solid.loft", json!({"sections": secs, "operation": "new", "body_name": beard_body, "name": nm("beard shell")}));
        if region != BeardRegion::Mustache {
            let z = rings[0].0;
            let c = head.ring_center(z);
            b.add("solid.dome", json!({"face": pt3(w([0.0, c[1], z])), "height": r5(t + 2.0), "body": beard_body, "name": nm("beard under the chin")}));
        }
        let region_sketch = nm("beard outline");
        b.front_sketch(region_sketch.clone(), &head.beard_region(region), false);
        b.front_prism(&region_sketch, nm("beard region"), head.beard_back());
        b.combine(nm("beard trim"), &beard_body, &[nm("beard region")], "intersect", false);
        let mouth = nm("mouth outline");
        b.front_sketch(mouth.clone(), &head.mouth_opening(), true);
        // Through the whole beard, so the skin round the mouth stays joined to the rest.
        b.front_prism(&mouth, nm("mouth opening"), head.beard_back() + 5.0);
        b.combine(nm("mouth free"), &beard_body, &[nm("mouth opening")], "cut", false);
    }

    // 6. Colors that do not overlap: the skin gives up what the eyes, brows, lips and beard take,
    // and keeps only what lies below the hair.
    let mut tools = vec![eye.clone()];
    if whites {
        tools.push(iris.clone());
    }
    tools.extend(cutters.iter().cloned());
    if beard.is_some() {
        tools.push(beard_body.clone());
    }
    if !preview {
        b.combine(nm("colors"), &skin, &tools, "cut", true);
        if hair_style.is_some() {
            b.combine(nm("under the hair"), &skin, &[keep.clone()], "intersect", false);
        }
        if !cutters.is_empty() {
            b.add("solid.remove", json!({"bodies": cutters, "name": nm("cutters away")}));
        }
    } else {
        // The preview shows the brows and lips in their colors too, so the skin makes room for
        // them (one cut, the cutters used up); the eyes and beard stand out of it as they are.
        if !cutters.is_empty() {
            b.combine(nm("colors"), &skin, &cutters, "cut", false);
        }
        if hair_style.is_some() {
            b.add("solid.remove", json!({"bodies": [keep.clone()], "name": nm("cutters away")}));
        }
    }

    // 7. One body per color, named for what it is.
    let mut bodies: Vec<(String, String)> = vec![(skin.clone(), color_of("skin", s.pick("skin")))];
    let hair_color = color_of("hair_color", s.pick("hair_color"));
    if hair_style.is_some() {
        bodies.push((hair.clone(), hair_color.clone()));
    }
    if beard.is_some() {
        bodies.push((beard_body.clone(), hair_color.clone()));
    }
    bodies.push((brow.clone(), hair_color.clone()));
    if whites {
        bodies.push((eye.clone(), "#f2efe8".into()));
        bodies.push((iris.clone(), color_of("eye_color", s.pick("eye_color"))));
    } else {
        bodies.push((eye.clone(), "#1d1a18".into()));
    }
    if lips {
        bodies.push((nm("lips"), lips_color(s)));
    }
    if preview {
        // The preview's parts are separate bodies; they take their colors as they are.
        for part in joined.iter() {
            bodies.push((part.clone(), color_of("skin", s.pick("skin"))));
        }
    }

    // A cut that splits a body leaves pieces named "<body> (1)" and on; the plugin joins them
    // back into their body here, where it can see what the design has (see build.rs).
    let all: Vec<String> = bodies.iter().map(|(n, _)| n.clone()).collect();
    b.steps.push(Step { command: GATHER, params: json!({"bodies": all}) });

    // 8. The asked height, from the parameter; a second head stands beside the first.
    b.add("solid.scale", json!({"bodies": all, "factor": format!("{} / {} mm", names.size, H_LIFE), "origin": [0, 0, 0], "name": nm("size")}));
    let size = s.num("size");
    let offset = (names.n as f64 - 1.0) * 1.7;
    if names.n > 1 {
        b.add("solid.move", json!({"bodies": all, "translate": [format!("{} * {}", r5(offset), names.size), 0, 0], "name": nm("place")}));
    }
    for (body, color) in &bodies {
        b.add("appearance.assign", json!({"bodies": [body], "color": color}));
    }
    let scale = size / H_LIFE;
    let camera = json!({
        "target": [r5(offset * size), 0, r5((head.neck_length + 0.5 * H_LIFE) * scale)],
        "yaw": 0.55,
        "pitch": 0.12,
        "distance": r5(3.6 * size),
    });
    Plan { steps: b.steps, features: b.features, sketches: b.sketches, bodies, camera }
}
