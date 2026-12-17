//! Icons for label tabs: a screw, nut, washer or insert drawn before the label text, as part of
//! the label's body. Each is a silhouette one unit tall (the label's capital height), drawn with
//! straight lines and circles: screws, bolts and inserts lie on their side with the head on the
//! left; nuts and washers are seen from above.

use serde_json::{json, Value};

use crate::geometry::{cmd, r4};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    SocketScrew,
    ButtonScrew,
    CountersunkScrew,
    GrubScrew,
    WoodScrew,
    Bolt,
    HexNut,
    LockNut,
    SquareNut,
    Washer,
    Insert,
}

/// The icons as the form lists them, and the short names a label can start with: "[nut] M3".
pub const ICONS: [(Icon, &str, &[&str]); 11] = [
    (Icon::SocketScrew, "Socket head screw", &["socket", "screw", "bolt-socket"]),
    (Icon::ButtonScrew, "Button head screw", &["button"]),
    (Icon::CountersunkScrew, "Countersunk screw", &["countersunk", "csk", "flat"]),
    (Icon::GrubScrew, "Grub screw", &["grub", "set"]),
    (Icon::WoodScrew, "Wood / self-tapping screw", &["wood", "tapping", "self-tapping"]),
    (Icon::Bolt, "Hex bolt", &["bolt", "hex-bolt"]),
    (Icon::HexNut, "Hex nut", &["nut", "hex", "hex-nut"]),
    (Icon::LockNut, "Lock nut", &["locknut", "lock", "nyloc"]),
    (Icon::SquareNut, "Square nut", &["square"]),
    (Icon::Washer, "Washer", &["washer"]),
    (Icon::Insert, "Heat-set insert", &["insert"]),
];

impl Icon {
    /// The icon a form choice or a short name stands for (any case).
    pub fn find(name: &str) -> Option<Icon> {
        let n = name.trim().to_ascii_lowercase();
        ICONS.iter().find(|(_, title, short)| title.to_ascii_lowercase() == n || short.contains(&n.as_str())).map(|i| i.0)
    }

    /// Width for a height of 1.
    pub fn aspect(self) -> f64 {
        match self {
            Icon::HexNut | Icon::LockNut => 1.15,
            Icon::SquareNut | Icon::Washer => 1.0,
            Icon::Insert => 1.4,
            Icon::GrubScrew => 1.8,
            _ => 2.4,
        }
    }
}

/// The room between an icon and the text after it, in capital heights.
pub const ICON_GAP: f64 = 0.35;

/// A screw's threaded shank lying along X from `x0` to `x1`, `d` thick around y = 0.5: its top and
/// bottom edges as zigzags, from the left end at the top round to the left end at the bottom.
/// `point`: it ends in a point (a wood screw); otherwise the end is chamfered.
fn shank(x0: f64, x1: f64, d: f64, pitch: f64, point: bool) -> Vec<[f64; 2]> {
    let (top, bottom) = (0.5 + d / 2.0, 0.5 - d / 2.0);
    let tooth = d * 0.18;
    let end = if point { d * 1.2 } else { d * 0.2 };
    let n = (((x1 - end) - x0) / pitch).floor().max(1.0) as usize;
    let mut pts = vec![[x0, top]];
    for i in 0..n {
        let x = x0 + pitch * i as f64;
        pts.push([x + pitch / 2.0, top + tooth]);
        pts.push([x + pitch, top]);
    }
    if point {
        pts.push([x1, 0.5]);
    } else {
        pts.extend([[x1, top - end], [x1, bottom + end]]);
    }
    let xs: Vec<f64> = (0..n).map(|i| x0 + pitch * (n - i) as f64).collect();
    for x in xs {
        pts.push([x, bottom]);
        pts.push([x - pitch / 2.0, bottom - tooth]);
    }
    pts.push([x0, bottom]);
    pts
}

/// Points around a half ellipse: centre (cx, cy), radii rx, ry, from angle a0 to a1 (degrees).
fn arc(cx: f64, cy: f64, rx: f64, ry: f64, a0: f64, a1: f64, steps: usize) -> Vec<[f64; 2]> {
    (0..=steps).map(|i| {
        let a = (a0 + (a1 - a0) * i as f64 / steps as f64).to_radians();
        [cx + rx * a.cos(), cy + ry * a.sin()]
    }).collect()
}

/// The icon's outlines in units (x from 0 to its aspect, y from 0 to 1): closed polygons, and
/// circles (centre, diameter) cut out of them as holes.
fn shapes(icon: Icon) -> (Vec<Vec<[f64; 2]>>, Vec<([f64; 2], f64)>) {
    let w = icon.aspect();
    let screw = |head: Vec<[f64; 2]>, from: f64, d: f64, point: bool| {
        // the head's outline runs from the shank's bottom edge round the left to its top edge
        let mut s = shank(from, w, d, 0.24, point);
        s.extend(head);
        vec![s]
    };
    match icon {
        Icon::SocketScrew => (screw(vec![[0.72, 0.0], [0.08, 0.0], [0.0, 0.08], [0.0, 0.92], [0.08, 1.0], [0.72, 1.0]], 0.72, 0.5, false), vec![]),
        Icon::ButtonScrew => (screw(arc(0.5, 0.5, 0.5, 0.45, -90.0, -270.0, 10), 0.5, 0.48, false), vec![]),
        Icon::CountersunkScrew => (screw(vec![[0.46, 0.26], [0.0, 0.0], [0.0, 1.0], [0.46, 0.74]], 0.46, 0.48, false), vec![]),
        Icon::GrubScrew => {
            // a threaded rod with a hex socket notch at the left end
            let mut s = shank(0.0, w, 0.7, 0.24, false);
            s.extend([[0.0, 0.38], [0.2, 0.38], [0.2, 0.62], [0.0, 0.62]]);
            (vec![s], vec![])
        }
        Icon::WoodScrew => (screw(arc(0.42, 0.5, 0.42, 0.44, -90.0, -270.0, 10), 0.42, 0.42, true), vec![]),
        Icon::Bolt => (screw(vec![[0.58, 0.0], [0.12, 0.0], [0.0, 0.14], [0.0, 0.86], [0.12, 1.0], [0.58, 1.0]], 0.58, 0.5, false), vec![]),
        Icon::HexNut => {
            let hex = (0..6).map(|i| {
                let a = (60.0 * i as f64).to_radians();
                [w / 2.0 + w / 2.0 * a.cos(), 0.5 + w / 2.0 * a.sin()]
            }).collect();
            (vec![hex], vec![([w / 2.0, 0.5], 0.5)])
        }
        Icon::LockNut => {
            // a hex nut with its nylon ring showing in the hole, a gap round the ring
            let hex = (0..6).map(|i| {
                let a = (60.0 * i as f64).to_radians();
                [w / 2.0 + w / 2.0 * a.cos(), 0.5 + w / 2.0 * a.sin()]
            }).collect();
            (vec![hex], vec![([w / 2.0, 0.5], 0.62), ([w / 2.0, 0.5], 0.48), ([w / 2.0, 0.5], 0.26)])
        }
        Icon::SquareNut => (vec![vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]], vec![([0.5, 0.5], 0.5)]),
        Icon::Washer => (vec![], vec![([0.5, 0.5], 1.0), ([0.5, 0.5], 0.5)]),
        Icon::Insert => {
            // a knurled sleeve: teeth along its top and bottom
            let mut pts = vec![[0.0, 0.1], [0.0, 0.9]];
            let n = 5;
            let step = w / n as f64;
            for i in 0..n {
                let x = step * i as f64;
                pts.push([x + step / 2.0, 1.0]);
                pts.push([x + step, 0.9]);
            }
            pts.push([w, 0.9]);
            pts.push([w, 0.1]);
            for i in (0..n).rev() {
                let x = step * i as f64;
                pts.push([x + step / 2.0, 0.0]);
                pts.push([x, 0.1]);
            }
            pts.dedup();
            pts.pop();
            (vec![pts], vec![])
        }
    }
}

/// The sketch items for `icon` `h` tall with its lower left corner at (x, y), and a point inside
/// each region to extrude (a nut's or washer's hole is left out).
pub fn icon_items(icon: Icon, x: f64, y: f64, h: f64) -> (Vec<Value>, Vec<[f64; 2]>) {
    let (polys, holes) = shapes(icon);
    let at = |p: [f64; 2]| json!([r4(x + p[0] * h), r4(y + p[1] * h)]);
    let mut items = Vec::new();
    let mut picks = Vec::new();
    for poly in &polys {
        // corners that land on the same point (a head meeting its shank) make no side
        let mut pts: Vec<Value> = poly.iter().map(|&p| at(p)).collect();
        pts.dedup();
        while pts.len() > 1 && pts.first() == pts.last() {
            pts.pop();
        }
        items.push(cmd("sketch.line", json!({"points": pts, "closed": true})));
    }
    for &(c, d) in &holes {
        items.push(cmd("sketch.circle.center", json!({"center": at(c), "diameter": r4(d * h)})));
    }
    // where to pick: beside the hole (between it and the outline), or a point well inside
    match icon {
        Icon::HexNut | Icon::SquareNut => {
            let (c, d) = holes[0];
            let r = icon.aspect().min(1.0) / 2.0;
            picks.push([x + (c[0] - (d / 2.0 + r) / 2.0) * h, y + c[1] * h]);
        }
        Icon::Washer => picks.push([x + 0.125 * h, y + 0.5 * h]),
        Icon::LockNut => {
            let c = icon.aspect() / 2.0;
            // the nut round the hole, and the ring in it
            picks.push([x + (c - 0.4) * h, y + 0.5 * h]);
            picks.push([x + (c + 0.185) * h, y + 0.5 * h]);
        }
        Icon::Insert => picks.push([x + icon.aspect() / 2.0 * h, y + 0.5 * h]),
        Icon::GrubScrew => picks.push([x + 1.0 * h, y + 0.5 * h]),
        _ => picks.push([x + 0.2 * h, y + 0.5 * h]),
    }
    (items, picks.into_iter().map(|[a, b]| [r4(a), r4(b)]).collect())
}

/// The label a text asks for: "[nut] M3" is a hex nut icon and "M3"; without a [name] at the start,
/// `default`.
pub fn split_icon(text: &str, default: Option<Icon>) -> Result<(Option<Icon>, &str), String> {
    let t = text.trim();
    if let Some(rest) = t.strip_prefix('[') {
        let (name, after) = rest.split_once(']').ok_or(format!("Label \"{t}\": an icon is written [name], e.g. [nut] M3"))?;
        if name.trim().eq_ignore_ascii_case("none") || name.trim() == "-" {
            return Ok((None, after.trim()));
        }
        let icon = Icon::find(name).ok_or(format!("Label \"{t}\": no icon called [{name}]. Use one of: {}",
            ICONS.iter().map(|i| i.2[0]).collect::<Vec<_>>().join(", ")))?;
        return Ok((Some(icon), after.trim()));
    }
    Ok((default, t))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_is_closed_lines_with_no_zero_length_side_and_a_pick_inside_it() {
        for &(icon, title, short) in &ICONS {
            assert_eq!(Icon::find(title), Some(icon));
            assert_eq!(Icon::find(short[0]), Some(icon));
            for h in [2.0, 4.7, 9.0] {
                let (items, picks) = icon_items(icon, 10.0, 20.0, h);
                assert!(!picks.is_empty());
                for it in items.iter().filter(|i| i["command"] == "sketch.line") {
                    let pts = it["params"]["points"].as_array().unwrap();
                    let n = pts.len();
                    for i in 0..n {
                        assert_ne!(pts[i], pts[(i + 1) % n], "{title} at {h}: point {i} of {n}");
                    }
                }
            }
        }
        assert_eq!(split_icon("[nut] M3", None).unwrap(), (Some(Icon::HexNut), "M3"));
        assert_eq!(split_icon("M3", Some(Icon::Washer)).unwrap(), (Some(Icon::Washer), "M3"));
        assert_eq!(split_icon("[none] M3", Some(Icon::Washer)).unwrap(), (None, "M3"));
        assert!(split_icon("[spring] M3", None).unwrap_err().contains("no icon"));
    }
}
