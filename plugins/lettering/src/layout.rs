//! Where the words go, as plain geometry in the lettering's sketch: the guide curve the words
//! follow, which way they read along it, which side of it they are on, and the line drawn
//! under them when the line is shown. No commands here; `build.rs` draws what this works out.
//!
//! How SolidCraft lays words on a path (measured on 0.67): at the path's middle they read in
//! the direction that runs towards +x of the sketch, whichever way the curve was drawn, and
//! `reverse` turns them round. `vertical_align: bottom` stands the letters on the path on their
//! "up" side, the left of the reading direction; `top` hangs them below it; `middle` centres
//! them on it; `align: center` centres them on the path's middle.

use crate::craft::plugin::types::PluginError;
use crate::geom::{V2, add, angle, dot, left, len, mul, sub, turn, unit};
use crate::host::invalid;
use crate::settings::{Settings, Side};

/// How far, at least, the guide of an arc or circle runs each way from the words' middle, in
/// degrees: nearly the whole circle, so long words keep curving instead of running off the end.
pub const HALF_SPAN: f64 = 179.0;

/// Room words need on the inside of a curve, in letter sizes: hanging or standing letters
/// reach about this far from the guide, ascenders and descenders included.
const INSIDE_ROOM: f64 = 1.35;

/// How far letters reach from the guide, in letter sizes: standing on it (from the bottom of
/// the descenders to the tops of the capitals), and hanging from it (capitals' tops to the
/// baseline; descenders reach further, but are few).
const STANDING_REACH: f64 = 1.25;
const HANGING_REACH: f64 = 1.0;

/// An average letter's width along the guide, in letter sizes.
const LETTER_WIDTH: f64 = 0.65;

/// The extra room between letters on the inside of a curve, in letter sizes, so that they are
/// as far apart halfway in as they would be on a straight line. `reach`: how far the letters
/// reach towards the centre, in letter sizes; 0 when they are on the outside.
fn spacing(guide_radius: f64, reach: f64, size: f64) -> f64 {
    let middle = guide_radius - reach * size / 2.0;
    if reach <= 0.0 || middle <= 0.0 {
        return 0.0;
    }
    (LETTER_WIDTH * (guide_radius / middle - 1.0)).min(2.0)
}

/// The spot the words are placed at: the click in the sketch's coordinates, and the direction
/// that reads left to right there for a person facing the face.
pub struct Spot {
    pub click: V2,
    pub right: V2,
}

impl Spot {
    fn up(&self) -> V2 {
        left(self.right)
    }
}

pub enum Guide {
    /// A straight construction line.
    Line { from: V2, to: V2 },
    /// A construction arc round `center`, its middle at `mid` degrees, `HALF_SPAN` each way.
    /// `center_point` ties its centre to a projected circle's centre, so it follows the edge.
    Arc { center: V2, center_point: Option<String>, radius: f64, mid: f64 },
    /// A projected curve (or its offset by `offset` towards `toward`), followed as it is.
    Curve { id: String, offset: f64, toward: V2 },
}

/// The line drawn under or over the words when `show_line` is on.
pub enum Band {
    /// A straight strip centred on `center` along `dir`; `length` 0 means as long as the words.
    Strip { center: V2, dir: V2, width: f64, length: f64 },
    /// A curved strip round `center`, centred on `mid` degrees.
    Sector { center: V2, radius: f64, width: f64, mid: f64, length: f64 },
    /// A whole ring.
    Ring { center: V2, center_point: Option<String>, radius: f64, width: f64 },
}

pub struct Layout {
    pub guide: Guide,
    pub reverse: bool,
    pub valign: &'static str,
    pub band: Option<Band>,
    /// Extra room between letters, in letter sizes: letters on the inside of a curve are set
    /// by their width along the guide, so their far ends crowd together without it.
    pub spacing: f64,
}

/// A curve the Edge line follows, as it lies in the lettering's sketch once projected there.
pub enum Projected {
    Line { from: V2, to: V2 },
    Circle { center: V2, center_point: Option<String>, radius: f64 },
    /// Anything else (a spline, an ellipse): followed as it is, centred on its middle.
    Other { id: String, from: V2, to: V2 },
}

/// The words along a straight line through the click, at `direction` degrees.
pub fn straight(spot: &Spot, s: &Settings) -> Layout {
    let (r, reverse) = reading(turn(spot.right, s.direction));
    let up = left(r);
    let (shift, valign) = beside_line(s);
    let base = add(spot.click, mul(up, shift));
    let h = guide_half(s.size);
    Layout {
        guide: Guide::Line { from: sub(base, mul(r, h)), to: add(base, mul(r, h)) },
        reverse,
        valign,
        band: s.show_line.then(|| Band::Strip { center: spot.click, dir: r, width: s.line_width, length: s.line_length }),
        spacing: 0.0,
    }
}

/// The words along an arc through the click: `direction` is their direction at the middle,
/// a positive radius arches them up (the centre below the words), a negative one bends them down.
pub fn arc(spot: &Spot, s: &Settings) -> Result<Layout, PluginError> {
    let bend = s.radius.signum();
    let radius = s.radius.abs();
    let (r, reverse) = reading(turn(spot.right, s.direction));
    let up = left(r);
    let center = sub(spot.click, mul(up, bend * radius));
    let (shift, valign) = beside_line(s);
    let guide_radius = radius + bend * shift;
    // How far the letters reach towards the centre: half of them when centred on the guide,
    // all of them when they hang or stand on the centre's side.
    let reach = match valign {
        "middle" => 0.5,
        "top" if bend > 0.0 => HANGING_REACH,
        "bottom" if bend < 0.0 => STANDING_REACH,
        _ => 0.0,
    };
    room(guide_radius, if reach > 0.0 { reach.max(0.6) * INSIDE_ROOM / STANDING_REACH } else { 0.0 }, s.size, "radius")?;
    Ok(Layout {
        guide: Guide::Arc { center, center_point: None, radius: guide_radius, mid: angle(mul(up, bend)) },
        reverse,
        valign,
        band: s.show_line.then(|| Band::Sector { center, radius, width: s.line_width, mid: angle(mul(up, bend)), length: s.line_length }),
        spacing: spacing(guide_radius, reach, s.size),
    })
}

/// The words round a circle centred on the click, their middle at `position` degrees (90 is the
/// top). They read clockwise over the top half and counter-clockwise under the bottom half, so
/// they always stand upright; Above puts them on the line's upper side as they read (outside
/// at the top, inside at the bottom), Below on its lower side.
pub fn circle(spot: &Spot, s: &Settings) -> Result<Layout, PluginError> {
    let ring = round_layout(spot, spot.click, None, s.radius, s.position, s.side, s)?;
    Ok(Layout {
        band: s.show_line.then(|| Band::Ring { center: spot.click, center_point: None, radius: s.radius, width: s.line_width }),
        ..ring
    })
}

/// The words along a projected edge or sketch curve, on the side of it that was clicked.
pub fn along(spot: &Spot, s: &Settings, curve: Projected) -> Result<Layout, PluginError> {
    match curve {
        Projected::Line { from, to } => {
            let (r, reverse) = reading(upright(spot, unit(sub(to, from))));
            let up = left(r);
            let foot = add(from, mul(r, dot(sub(spot.click, from), r)));
            let above = dot(sub(spot.click, foot), up) >= 0.0;
            let base = add(foot, mul(up, if above { s.gap } else { -s.gap }));
            let h = guide_half(s.size);
            Ok(Layout {
                guide: Guide::Line { from: sub(base, mul(r, h)), to: add(base, mul(r, h)) },
                reverse,
                valign: if above { "bottom" } else { "top" },
                band: None,
                spacing: 0.0,
            })
        }
        Projected::Circle { center, center_point, radius } => {
            let d = sub(spot.click, center);
            let toward = if len(d) > 1e-6 * radius.max(1.0) { unit(d) } else { spot.up() };
            let inside = len(d) < radius;
            // where the click is round the circle, as the person sees it (90 is the top)
            let position = angle([dot(toward, spot.right), dot(toward, spot.up())]);
            let upper = position.to_radians().sin() >= 0.0;
            // outside: the letters' side is "up" (above) on the top half; inside, the reverse
            let side = if inside == upper { Side::Below } else { Side::Above };
            round_layout(spot, center, center_point, radius, position, side, s)
        }
        Projected::Other { id, from, to } => {
            let r = upright(spot, unit(sub(to, from)));
            let mid = mul(add(from, to), 0.5);
            let above = dot(sub(spot.click, mid), left(r)) >= 0.0;
            Ok(Layout {
                guide: Guide::Curve { id, offset: s.gap, toward: spot.click },
                reverse: dot(spot.right, [1.0, 0.0]) < 0.0,
                valign: if above { "bottom" } else { "top" },
                band: None,
                spacing: 0.0,
            })
        }
    }
}

/// Words round a circle: centre, radius, the words' middle at `position` degrees in the
/// person's view, and the side of the line they are on.
fn round_layout(spot: &Spot, center: V2, center_point: Option<String>, radius: f64, position: f64, side: Side, s: &Settings) -> Result<Layout, PluginError> {
    // Clockwise over the top half (including the very sides), counter-clockwise below.
    let upper = position.to_radians().sin() >= -1e-12;
    let tangent = |pos: f64| {
        let out = turn(spot.right, pos);
        if upper { [out[1], -out[0]] } else { left(out) }
    };
    // Keep the reading direction off the sketch's vertical, where SolidCraft's choice of way
    // would hang on rounding.
    let mut position = position;
    if tangent(position)[0].abs() < 1e-7 {
        position += if upper { -1e-4 } else { 1e-4 };
    }
    let r = tangent(position);
    let out = turn(spot.right, position);
    // Reading clockwise, "up" points away from the centre; counter-clockwise, towards it.
    let up_is_out = upper;
    let shift = side.sign() * if s.show_line { s.line_width / 2.0 + s.gap } else { s.gap };
    let guide_radius = radius + if up_is_out { shift } else { -shift };
    let letters_inside = (side == Side::Above) != up_is_out;
    room(guide_radius, if letters_inside { INSIDE_ROOM } else { 0.0 }, s.size, if s.line == crate::settings::Line::Edge { "size" } else { "radius" })?;
    let reach = match (letters_inside, side) {
        (false, _) => 0.0,
        (true, Side::Above) => STANDING_REACH,
        (true, Side::Below) => HANGING_REACH,
    };
    Ok(Layout {
        guide: Guide::Arc { center, center_point, radius: guide_radius, mid: angle(out) },
        reverse: r[0] < 0.0,
        valign: if side == Side::Above { "bottom" } else { "top" },
        band: None,
        spacing: spacing(guide_radius, reach, s.size),
    })
}

/// Shift of the guide from the line, and the alignment, for straight and arc lines: with no
/// line shown the words are centred on the click; with one, they sit above or below it.
fn beside_line(s: &Settings) -> (f64, &'static str) {
    if s.show_line {
        (s.side.sign() * (s.line_width / 2.0 + s.gap), if s.side == Side::Above { "bottom" } else { "top" })
    } else {
        (0.0, "middle")
    }
}

/// The reading direction kept off the sketch's vertical, and whether SolidCraft must be told to
/// reverse the words to read that way.
fn reading(r: V2) -> (V2, bool) {
    let r = if r[0].abs() < 1e-7 { turn(r, if r[1] > 0.0 { -1e-4 } else { 1e-4 }) } else { r };
    (r, r[0] < 0.0)
}

/// `t` or its opposite, whichever reads left to right (or upwards, on a vertical) for the person.
fn upright(spot: &Spot, t: V2) -> V2 {
    let x = dot(t, spot.right);
    if x < -1e-9 || (x.abs() <= 1e-9 && dot(t, spot.up()) < 0.0) { mul(t, -1.0) } else { t }
}

/// Half the length of a straight guide: well past the ends of any likely words.
fn guide_half(size: f64) -> f64 {
    (size * 60.0).max(100.0)
}

/// Refuses a guide circle too small for the letters that stand inside it.
fn room(guide_radius: f64, inward: f64, size: f64, field: &str) -> Result<(), PluginError> {
    let need = inward * size;
    if guide_radius <= need.max(0.05) {
        let fix = if field == "radius" {
            format!("make the radius larger (about {:.1} mm more), the words smaller, or put them on the other side of the line", need - guide_radius + size * 0.2)
        } else {
            "make the words smaller, or put them outside the curve".to_string()
        };
        return Err(invalid(field, format!("the curve is too tight for {size} mm letters on its inside: {fix}")));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;
    use serde_json::json;

    fn settings(extra: serde_json::Value) -> Settings {
        let mut v = json!({"place": [{"type": "face", "body": "Body1", "point": [0, 0, 0]}]});
        for (k, x) in extra.as_object().unwrap() {
            v[k] = x.clone();
        }
        Settings::read(&v, None).unwrap()
    }

    const SPOT: Spot = Spot { click: [10.0, 20.0], right: [1.0, 0.0] };

    /// Plain words: a horizontal guide through the click, centred on it, read as drawn.
    #[test]
    fn straight_words_centre_on_the_click() {
        let l = straight(&SPOT, &settings(json!({})));
        let Guide::Line { from, to } = l.guide else { panic!() };
        assert!((from[1] - 20.0).abs() < 1e-9 && (to[1] - 20.0).abs() < 1e-9);
        assert!(((from[0] + to[0]) / 2.0 - 10.0).abs() < 1e-9);
        assert_eq!((l.reverse, l.valign), (false, "middle"));
    }

    /// Words reading right to left are upside down on purpose: SolidCraft must reverse them.
    #[test]
    fn straight_words_read_any_way() {
        assert!(straight(&SPOT, &settings(json!({"direction": 180}))).reverse);
        assert!(!straight(&SPOT, &settings(json!({"direction": 90}))).reverse);
        assert!(straight(&SPOT, &settings(json!({"direction": 135}))).reverse);
        assert!(!straight(&SPOT, &settings(json!({"direction": 300}))).reverse);
    }

    /// With the line shown, the guide moves off it by half its width plus the gap.
    #[test]
    fn shown_line_moves_the_words_off_it() {
        let l = straight(&SPOT, &settings(json!({"show_line": true, "line_width": 2, "gap": 1, "letters": "below"})));
        let Guide::Line { from, .. } = l.guide else { panic!() };
        assert!((from[1] - 18.0).abs() < 1e-9, "{from:?}");
        assert_eq!(l.valign, "top");
    }

    /// An arch: centre below the click, the words' middle at the top of the guide circle.
    #[test]
    fn arc_arches_up_and_smiles_down() {
        let l = arc(&SPOT, &settings(json!({"line": "arc", "radius": 40}))).unwrap();
        let Guide::Arc { center, radius, mid, .. } = l.guide else { panic!() };
        assert!((center[0] - 10.0).abs() < 1e-9 && (center[1] + 20.0).abs() < 1e-9 && (radius - 40.0).abs() < 1e-9);
        assert!((mid - 90.0).abs() < 1e-6 && !l.reverse);
        let l = arc(&SPOT, &settings(json!({"line": "arc", "radius": -40}))).unwrap();
        let Guide::Arc { center, mid, .. } = l.guide else { panic!() };
        assert!((center[1] - 60.0).abs() < 1e-9 && (mid + 90.0).abs() < 1e-6 && !l.reverse);
    }

    /// Round a circle: outside at the top reads clockwise standing on it; at the bottom the
    /// words still read left to right, and Above then means inside the circle.
    #[test]
    fn circle_words_stay_upright() {
        let top = circle(&SPOT, &settings(json!({"line": "circle", "radius": 30, "position": 90}))).unwrap();
        let Guide::Arc { radius, mid, .. } = top.guide else { panic!() };
        assert!((radius - 31.0).abs() < 1e-9 && (mid - 90.0).abs() < 1e-6);
        assert_eq!((top.reverse, top.valign), (false, "bottom"));
        let bottom = circle(&SPOT, &settings(json!({"line": "circle", "radius": 30, "position": 270}))).unwrap();
        let Guide::Arc { radius, mid, .. } = bottom.guide else { panic!() };
        assert!((radius - 29.0).abs() < 1e-9 && (mid + 90.0).abs() < 1e-6);
        assert_eq!((bottom.reverse, bottom.valign), (false, "bottom"));
        // the very sides: no sign left to rounding
        for pos in [0.0, 180.0] {
            let side = circle(&SPOT, &settings(json!({"line": "circle", "radius": 30, "position": pos}))).unwrap();
            let Guide::Arc { mid, .. } = side.guide else { panic!() };
            assert!((mid - pos).abs() < 1e-3 || (mid + 360.0 - pos).abs() < 1e-3, "{pos} {mid}");
        }
    }

    /// Inside a small circle there is no room for big letters: refused with the fix.
    #[test]
    fn tight_circle_is_refused() {
        let s = settings(json!({"line": "circle", "radius": 5, "size": 6, "letters": "below"}));
        assert!(circle(&SPOT, &s).is_err());
        let s = settings(json!({"line": "circle", "radius": 5, "size": 6}));
        assert!(circle(&SPOT, &s).is_ok());
    }

    /// Along a straight edge, the words go on the clicked side, centred on the click's foot.
    #[test]
    fn along_an_edge_takes_the_clicked_side() {
        let s = settings(json!({"line": "edge", "edge": [{"type": "edge", "body": "Body1", "point": [0, 0, 0]}], "gap": 2}));
        let above = along(&SPOT, &s, Projected::Line { from: [0.0, 0.0], to: [100.0, 0.0] }).unwrap();
        let Guide::Line { from, to } = above.guide else { panic!() };
        assert!((from[1] - 2.0).abs() < 1e-9 && ((from[0] + to[0]) / 2.0 - 10.0).abs() < 1e-9);
        assert_eq!(above.valign, "bottom");
        // an edge drawn right to left above the click: words hang below it, still upright
        let below = along(&SPOT, &s, Projected::Line { from: [100.0, 40.0], to: [0.0, 40.0] }).unwrap();
        let Guide::Line { from, .. } = below.guide else { panic!() };
        assert!((from[1] - 38.0).abs() < 1e-9 && !below.reverse);
        assert_eq!(below.valign, "top");
    }

    /// Inside a round rim the words run just inside it, centred where the click is.
    #[test]
    fn inside_a_rim() {
        let s = settings(json!({"line": "edge", "edge": [{"type": "edge", "body": "Body1", "point": [0, 0, 0]}], "gap": 2}));
        let l = along(&SPOT, &s, Projected::Circle { center: [10.0, 0.0], center_point: None, radius: 30.0 }).unwrap();
        let Guide::Arc { radius, mid, .. } = l.guide else { panic!() };
        assert!((radius - 28.0).abs() < 1e-9 && (mid - 90.0).abs() < 1e-3);
        assert_eq!(l.valign, "top");
    }
}
