//! The head's shape, worked out in the plugin: the face mesh turned into horizontal sections, the
//! skull round the back, the neck and ears, and the outlines of eyes, brows, lips, hair and beard.
//!
//! All of it is life size ("face space": millimeters, chin at Z 0, the face toward -Y). `Head::w`
//! takes a face-space point to where it is built: the face is narrowed by its length factor, and
//! the neck's base stands on Z 0. A final Scale feature makes it the asked height.

use crate::face::{Face, MEASURED, V3, face_length, face_width, lm};
use crate::settings::Settings;

/// Height of a life-size head, chin to crown.
pub const H_LIFE: f64 = 230.0;
/// The highest section of the skin; a dome closes the crown above it.
pub const TOP: f64 = 160.0;
/// Where "Bald on top" hair ends: the skin keeps the crown above it.
pub const BALD_TOP: f64 = 166.0;
/// The average forehead, from the top of the nose to the hairline.
const FOREHEAD: f64 = 60.0;

pub type P2 = [f64; 2];

/// The front of the face as a height field: for each X and Z, how far forward (-Y) the face is.
struct Grid {
    x0: f64,
    z0: f64,
    step: f64,
    nx: usize,
    nz: usize,
    y: Vec<f64>,
}

impl Grid {
    fn new(points: &[V3], triangles: &[[usize; 3]]) -> Grid {
        let step = 1.0;
        let (mut xmin, mut xmax, mut zmin, mut zmax) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
        for p in points {
            xmin = xmin.min(p[0]);
            xmax = xmax.max(p[0]);
            zmin = zmin.min(p[2]);
            zmax = zmax.max(p[2]);
        }
        let x0 = (xmin - 3.0).floor();
        let z0 = (zmin - 3.0).floor();
        let nx = ((xmax + 3.0 - x0) / step) as usize + 2;
        let nz = ((zmax + 3.0 - z0) / step) as usize + 2;
        let mut y = vec![f64::NAN; nx * nz];
        for t in triangles {
            let (a, b, c) = (points[t[0]], points[t[1]], points[t[2]]);
            let den = (b[2] - c[2]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[2] - c[2]);
            if den.abs() < 1e-9 {
                continue;
            }
            let i0 = (((a[0].min(b[0]).min(c[0])) - x0) / step).floor().max(0.0) as usize;
            let i1 = ((((a[0].max(b[0]).max(c[0])) - x0) / step).ceil() as usize).min(nx - 1);
            let k0 = (((a[2].min(b[2]).min(c[2])) - z0) / step).floor().max(0.0) as usize;
            let k1 = ((((a[2].max(b[2]).max(c[2])) - z0) / step).ceil() as usize).min(nz - 1);
            for k in k0..=k1 {
                let z = z0 + k as f64 * step;
                for i in i0..=i1 {
                    let x = x0 + i as f64 * step;
                    let l1 = ((b[2] - c[2]) * (x - c[0]) + (c[0] - b[0]) * (z - c[2])) / den;
                    let l2 = ((c[2] - a[2]) * (x - c[0]) + (a[0] - c[0]) * (z - c[2])) / den;
                    let l3 = 1.0 - l1 - l2;
                    if l1 < -1e-6 || l2 < -1e-6 || l3 < -1e-6 {
                        continue;
                    }
                    let yy = l1 * a[1] + l2 * b[1] + l3 * c[1];
                    let cell = &mut y[k * nx + i];
                    if cell.is_nan() || yy < *cell {
                        *cell = yy;
                    }
                }
            }
        }
        let mut g = Grid { x0, z0, step, nx, nz, y };
        g.blur(1.8);
        g
    }

    /// A Gaussian blur that only averages cells the face covers.
    fn blur(&mut self, sigma: f64) {
        let r = (3.0 * sigma / self.step) as isize + 1;
        let k: Vec<f64> = (-r..=r).map(|i| (-0.5 * (i as f64 * self.step / sigma).powi(2)).exp()).collect();
        let (nx, nz) = (self.nx as isize, self.nz as isize);
        let mask: Vec<bool> = self.y.iter().map(|v| !v.is_nan()).collect();
        let mut v: Vec<f64> = self.y.iter().map(|v| if v.is_nan() { 0.0 } else { *v }).collect();
        let mut w: Vec<f64> = mask.iter().map(|&m| if m { 1.0 } else { 0.0 }).collect();
        for axis in 0..2 {
            let mut v2 = vec![0.0; v.len()];
            let mut w2 = vec![0.0; w.len()];
            for kz in 0..nz {
                for ix in 0..nx {
                    let (mut sv, mut sw) = (0.0, 0.0);
                    for (j, kk) in k.iter().enumerate() {
                        let d = j as isize - r;
                        let (x, z) = if axis == 0 { (ix + d, kz) } else { (ix, kz + d) };
                        if x < 0 || z < 0 || x >= nx || z >= nz {
                            continue;
                        }
                        let id = (z * nx + x) as usize;
                        sv += kk * v[id];
                        sw += kk * w[id];
                    }
                    let id = (kz * nx + ix) as usize;
                    v2[id] = sv;
                    w2[id] = sw;
                }
            }
            v = v2;
            w = w2;
        }
        for (i, m) in mask.iter().enumerate() {
            self.y[i] = if *m && w[i] > 1e-9 { v[i] / w[i] } else { f64::NAN };
        }
    }

    /// The face's Y at (x, z), or None off the face.
    fn at(&self, x: f64, z: f64) -> Option<f64> {
        let fx = (x - self.x0) / self.step;
        let fz = (z - self.z0) / self.step;
        let (i, k) = (fx.floor(), fz.floor());
        if i < 0.0 || k < 0.0 || i as usize + 1 >= self.nx || k as usize + 1 >= self.nz {
            return None;
        }
        let (i, k) = (i as usize, k as usize);
        let (tx, tz) = (fx - i as f64, fz - k as f64);
        let q = [self.y[k * self.nx + i], self.y[k * self.nx + i + 1], self.y[(k + 1) * self.nx + i], self.y[(k + 1) * self.nx + i + 1]];
        if q.iter().any(|v| v.is_nan()) {
            return None;
        }
        Some((q[0] * (1.0 - tx) + q[1] * tx) * (1.0 - tz) + (q[2] * (1.0 - tx) + q[3] * tx) * tz)
    }
}

/// Behind the face, by height: how far the skull reaches past the face's edge, the Y of its
/// widest point, the Y of the back of the head, and how full the back is (0.5 round, more boxy).
const SKULL: [(f64, f64, f64, f64, f64); 15] = [
    (0.0, 0.5, -76.0, -74.0, 0.50),
    (3.0, 1.0, -66.0, -62.0, 0.50),
    (6.0, 2.0, -54.0, -48.0, 0.50),
    (14.0, 3.0, -41.0, -31.0, 0.50),
    (24.0, 4.0, -30.0, -12.0, 0.50),
    (34.0, 4.0, -18.0, 6.0, 0.50),
    (46.0, 3.0, -8.0, 26.0, 0.48),
    (60.0, 2.0, -2.0, 44.0, 0.48),
    (72.0, 1.5, 2.0, 64.0, 0.52),
    (85.0, 1.2, 4.0, 82.0, 0.55),
    (100.0, 1.0, 6.0, 92.0, 0.56),
    (118.0, 1.0, 8.0, 98.0, 0.56),
    (135.0, 1.5, 9.0, 100.0, 0.56),
    (150.0, 3.0, 10.0, 99.0, 0.56),
    (165.0, 8.0, 11.0, 96.0, 0.56),
];

fn skull_at(z: f64) -> (f64, f64, f64, f64) {
    let t = &SKULL;
    if z <= t[0].0 {
        return (t[0].1, t[0].2, t[0].3, t[0].4);
    }
    for w in t.windows(2) {
        let (a, b) = (w[0], w[1]);
        if z <= b.0 {
            let s = (z - a.0) / (b.0 - a.0);
            return (a.1 + s * (b.1 - a.1), a.2 + s * (b.2 - a.2), a.3 + s * (b.3 - a.3), a.4 + s * (b.4 - a.4));
        }
    }
    let l = t[t.len() - 1];
    (l.1, l.2, l.3, l.4)
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// A closed curve through these points, smoothed by Catmull-Rom (`n` points a span).
fn catmull_closed(p: &[V3], n: usize) -> Vec<V3> {
    let m = p.len();
    let mut out = Vec::with_capacity(m * n);
    for i in 0..m {
        let (p0, p1, p2, p3) = (p[(i + m - 1) % m], p[i], p[(i + 1) % m], p[(i + 2) % m]);
        for s in 0..n {
            let t = s as f64 / n as f64;
            let (t2, t3) = (t * t, t * t * t);
            let mut q = [0.0; 3];
            for k in 0..3 {
                q[k] = 0.5 * (2.0 * p1[k] + (-p0[k] + p2[k]) * t + (2.0 * p0[k] - 5.0 * p1[k] + 4.0 * p2[k] - p3[k]) * t2 + (-p0[k] + 3.0 * p1[k] - 3.0 * p2[k] + p3[k]) * t3);
            }
            out.push(q);
        }
    }
    out
}

/// The convex hull of points (counter-clockwise, seen from above).
fn hull(points: &[P2]) -> Vec<P2> {
    let mut p: Vec<P2> = points.to_vec();
    p.sort_by(|a, b| a[0].partial_cmp(&b[0]).unwrap().then(a[1].partial_cmp(&b[1]).unwrap()));
    p.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9);
    if p.len() < 3 {
        return p;
    }
    let cross = |o: P2, a: P2, b: P2| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
    let mut lower: Vec<P2> = Vec::new();
    for &q in &p {
        while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], q) <= 0.0 {
            lower.pop();
        }
        lower.push(q);
    }
    let mut upper: Vec<P2> = Vec::new();
    for &q in p.iter().rev() {
        while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], q) <= 0.0 {
            upper.pop();
        }
        upper.push(q);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

/// A closed curve, resampled to `n` points at equal angles round `center`, starting straight
/// in front (-Y) and going toward +X. The curve must be star-shaped round the center.
fn by_angle(curve: &[P2], center: P2, n: usize) -> Vec<P2> {
    let m = curve.len();
    (0..n)
        .map(|j| {
            let phi = std::f64::consts::TAU * j as f64 / n as f64;
            let d = [phi.sin(), -phi.cos()];
            // The ray from the center meets the curve: the farthest crossing.
            let mut best: Option<f64> = None;
            for i in 0..m {
                let (a, b) = (curve[i], curve[(i + 1) % m]);
                let e = [b[0] - a[0], b[1] - a[1]];
                let den = d[0] * e[1] - d[1] * e[0];
                if den.abs() < 1e-12 {
                    continue;
                }
                let w = [a[0] - center[0], a[1] - center[1]];
                let t = (w[0] * e[1] - w[1] * e[0]) / den;
                let u = (w[0] * d[1] - w[1] * d[0]) / den;
                if t > 0.0 && (-1e-9..=1.0 + 1e-9).contains(&u) {
                    best = Some(best.map_or(t, |b: f64| b.max(t)));
                }
            }
            let t = best.unwrap_or(1.0);
            [center[0] + t * d[0], center[1] + t * d[1]]
        })
        .collect()
}

/// Each point of a closed curve moved outward (away from the area it encloses) by `t(point)`.
fn offset(curve: &[P2], t: &dyn Fn(P2) -> f64) -> Vec<P2> {
    let m = curve.len();
    let area: f64 = (0..m).map(|i| curve[i][0] * curve[(i + 1) % m][1] - curve[(i + 1) % m][0] * curve[i][1]).sum();
    let sign = if area > 0.0 { 1.0 } else { -1.0 };
    (0..m)
        .map(|i| {
            let (a, b) = (curve[(i + m - 1) % m], curve[(i + 1) % m]);
            let tan = [b[0] - a[0], b[1] - a[1]];
            let l = (tan[0] * tan[0] + tan[1] * tan[1]).sqrt().max(1e-9);
            // Counter-clockwise curves have their outside on the right of the way they run.
            let n = [sign * tan[1] / l, -sign * tan[0] / l];
            let d = t(curve[i]);
            [curve[i][0] + d * n[0], curve[i][1] + d * n[1]]
        })
        .collect()
}

/// The hair's styles: thickness on top, at the sides and at the back (mm, life size), how low
/// the hair's shell reaches, and the side hairline, front to back, as (Y, Z) points.
pub struct HairStyle {
    pub top: f64,
    pub side: f64,
    pub back: f64,
    pub low: f64,
    pub covers_ears: bool,
    pub bald_top: bool,
    pub bun: bool,
}

pub fn hair_style(key: &str) -> Option<HairStyle> {
    let s = |top, side, back, low, covers_ears| HairStyle { top, side, back, low, covers_ears, bald_top: false, bun: false };
    Some(match key {
        "buzz" => s(2.0, 1.6, 2.0, 54.0, false),
        "short" => s(10.0, 5.0, 7.0, 54.0, false),
        "sides" => HairStyle { bald_top: true, ..s(5.0, 5.0, 6.0, 54.0, false) },
        "medium" => s(13.0, 10.0, 13.0, 22.0, true),
        "long" => s(13.0, 11.0, 15.0, -45.0, true),
        "bun" => HairStyle { bun: true, ..s(6.0, 4.0, 5.0, 54.0, false) },
        "afro" => s(34.0, 28.0, 32.0, 46.0, true),
        _ => return None,
    })
}

/// Beard styles: thickness (mm, life size) and which part of the face it covers.
#[derive(Clone, Copy, PartialEq)]
pub enum BeardRegion {
    Full,
    Goatee,
    Mustache,
}

pub fn beard_style(key: &str) -> Option<(f64, BeardRegion)> {
    Some(match key {
        "stubble" => (1.2, BeardRegion::Full),
        "mustache" => (4.0, BeardRegion::Mustache),
        "goatee" => (5.0, BeardRegion::Goatee),
        "short" => (4.0, BeardRegion::Full),
        "full" => (10.0, BeardRegion::Full),
        _ => return None,
    })
}

/// One head's shape, from its settings.
pub struct Head {
    pub face: Face,
    grid: Grid,
    /// The face's outer edge, smoothed, in face space.
    edge: Vec<V3>,
    /// The length factor: X and Y are divided by it.
    pub k: f64,
    /// The back of the head's factor.
    back: f64,
    /// The neck: its length below the chin and its width factor.
    pub neck_length: f64,
    neck_width: f64,
    pub ear_size: f64,
    pub ear_turn: f64,
    pub brow_thickness: f64,
    pub hairline: f64,
}

impl Head {
    pub fn new(s: &Settings) -> Head {
        let eff = |key: &str| {
            let v = s.effective(key);
            match MEASURED.iter().find(|m| m.key == key) {
                Some(m) => v.clamp(m.reach.0, m.reach.1),
                None => v,
            }
        };
        let face = Face::new(&|key| eff(key));
        let grid = Grid::new(&face.points, &face.triangles);
        let edge = catmull_closed(&lm::OUTLINE.iter().map(|&i| face.points[i]).collect::<Vec<_>>(), 4);
        let pct = |key: &str, lo: f64, hi: f64| 1.0 + (s.effective(key).clamp(lo, hi)) / 100.0;
        Head {
            k: Face::length_factor(eff("face_length")),
            back: pct("back_of_head", -45.0, 45.0),
            neck_length: 70.0 * pct("neck_length", -75.0, 75.0),
            neck_width: pct("neck_width", -45.0, 45.0),
            ear_size: pct("ear_size", -45.0, 60.0),
            ear_turn: 25.0 * pct("ears_out", -90.0, 90.0),
            brow_thickness: pct("brow_thickness", -75.0, 90.0),
            hairline: face.points[lm::NASION][2] + FOREHEAD * pct("hairline", -60.0, 60.0),
            face,
            grid,
            edge,
        }
    }

    /// Where a face-space point is built (life size; the final Scale makes it the asked height).
    pub fn w(&self, p: V3) -> V3 {
        [p[0] / self.k, p[1] / self.k, p[2] + self.neck_length]
    }

    pub fn p(&self, i: usize) -> V3 {
        self.face.points[i]
    }

    /// The face's Y at (x, z), or None off the face.
    pub fn front_y(&self, x: f64, z: f64) -> Option<f64> {
        self.grid.at(x, z)
    }

    /// Where the face's edge crosses height z on the +X side: (x, y).
    pub fn crossing(&self, z: f64) -> P2 {
        let m = self.edge.len();
        let mut best: Option<P2> = None;
        for i in 0..m {
            let (a, b) = (self.edge[i], self.edge[(i + 1) % m]);
            if (a[2] - z) * (b[2] - z) <= 0.0 && (a[2] - b[2]).abs() > 1e-12 {
                let t = (z - a[2]) / (b[2] - a[2]);
                let x = lerp(a[0], b[0], t);
                if x >= 0.0 && best.is_none_or(|q| x > q[0]) {
                    best = Some([x, lerp(a[1], b[1], t)]);
                }
            }
        }
        best.unwrap_or([1.0, -60.0])
    }

    /// The skull behind the face at height z: extra width, Y of the widest point, back, fullness.
    fn skull(&self, z: f64) -> (f64, f64, f64, f64) {
        let (extra, yc, yback, full) = skull_at(z);
        let f = self.back;
        (extra, if yc > 0.0 { yc * f } else { yc }, if yback > 0.0 { yback * f } else { yback }, full)
    }

    /// The heights of the skin's sections, set by the face's own landmarks so they follow the
    /// lips and nose wherever the fields moved them.
    pub fn levels(&self) -> Vec<f64> {
        let z = |i: usize| self.p(i)[2];
        let chin = z(lm::CHIN);
        let low = z(lm::LIP_BOTTOM);
        let mouth = (z(lm::LIP_UP_IN) + z(lm::LIP_DOWN_IN)) / 2.0;
        let up = z(lm::LIP_TOP);
        let sub = z(lm::SUBNASALE);
        let tip = z(lm::NOSE_TIP);
        let nasion = z(lm::NASION);
        // The lowest is a third of the way up the chin: a dome below it rounds the chin off
        // and ends at the chin's lowest point.
        let mut out = vec![];
        for f in [0.3, 0.56, 0.8] {
            out.push(lerp(chin, low, f));
        }
        out.extend([low, lerp(low, mouth, 0.5), mouth, lerp(mouth, up, 0.5), up]);
        out.extend([sub, lerp(sub, tip, 0.5), tip]);
        for f in [0.3, 0.65] {
            out.push(lerp(tip, nasion, f));
        }
        out.extend([nasion, lerp(nasion, TOP, 0.5), TOP]);
        out
    }

    /// The skin's section at height z (face space): a closed curve of (x, y), starting at the
    /// middle of the face and going round toward +X, the back, -X.
    pub fn ring(&self, z: f64) -> Vec<P2> {
        let right = self.half_ring(z);
        let mut ring = right.clone();
        for q in right[1..right.len() - 1].iter().rev() {
            ring.push([-q[0], q[1]]);
        }
        ring
    }

    /// A section for a dome's rim (the chin's and the crown's): the section's hull, at equal
    /// angles from the front toward +X. A dome needs an outline it sees all of from its middle,
    /// which narrow jaws and short skulls would not give.
    pub fn dome_ring(&self, z: f64) -> Vec<P2> {
        let h = hull(&self.ring(z));
        let center = [0.0, h.iter().map(|q| q[1]).sum::<f64>() / h.len() as f64];
        by_angle(&h, center, 36)
    }

    /// Where the fields pushed the face past what a face can be: landmarks that must stay in
    /// this order from the chin up (the mouth below the nose, the lids apart, the brows above
    /// the eyes), with the fields that move them, most to blame first. None when all is well.
    pub fn crossing_fields(&self) -> Option<(&'static str, Vec<&'static str>)> {
        let z = |i: usize| self.p(i)[2];
        let checks: [(f64, f64, f64, &'static str, &'static [&'static str]); 9] = [
            (z(lm::CHIN), z(lm::LIP_BOTTOM), 6.0, "the lower lip reaches the chin", &["chin_length", "lips"]),
            (z(lm::LIP_BOTTOM), z(lm::LIP_DOWN_IN), 1.0, "the lower lip turns inside out", &["lips"]),
            (z(lm::LIP_UP_IN), z(lm::LIP_TOP), 1.0, "the upper lip turns inside out", &["lips"]),
            (z(lm::LIP_TOP), z(lm::SUBNASALE), 3.0, "the upper lip has no room below the nose", &["lips", "nose_length", "chin_length"]),
            (z(lm::SUBNASALE), z(lm::NOSE_TIP), 1.0, "the nose's tip drops below its base", &["nose_length", "nose_out"]),
            (z(lm::NOSE_TIP), z(lm::NASION), 15.0, "the nose has no length left", &["nose_length"]),
            (z(lm::LID_DOWN_R), z(lm::LID_UP_R), 0.8, "the eyelids close through each other", &["eye_open", "eye_size"]),
            (z(lm::LID_UP_R), z(lm::BROW_R[2]), 3.0, "the brows reach down into the eyes", &["brow_height", "eye_open", "eye_size"]),
            (z(lm::NASION), TOP, 10.0, "the face reaches past the top of the head", &["nose_length", "chin_length"]),
        ];
        checks.iter().find(|(lo, hi, gap, _, _)| hi - lo < *gap).map(|(_, _, _, what, fields)| (*what, fields.to_vec()))
    }

    /// The +X half of a section, from the middle of the face to the middle of the back.
    fn half_ring(&self, z: f64) -> Vec<P2> {
        let n_front: usize = 9;
        let (xb, yb) = {
            let c = self.crossing(z);
            (c[0], c[1])
        };
        let (extra, yc, yback, full) = self.skull(z);
        // The face, sampled finely, up to just inside its edge.
        let x_end = 0.94 * xb;
        let mut fine: Vec<P2> = Vec::new();
        for i in 0..=80 {
            let x = x_end * i as f64 / 80.0;
            match self.grid.at(x, z) {
                Some(y) => fine.push([x, y]),
                None => break,
            }
        }
        if fine.len() < 8 {
            // Off the face (below the chin or above the forehead): the skull alone.
            let y0 = self.grid.at(0.0, z).unwrap_or(yb);
            fine = (0..=8).map(|i| {
                let x = xb * i as f64 / 8.0 * 0.94;
                [x, lerp(y0, yb, (i as f64 / 8.0).powi(2))]
            }).collect();
        }
        // Points along it at equal arc length.
        let mut s = vec![0.0];
        for w in fine.windows(2) {
            let d = ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt();
            s.push(s.last().unwrap() + d);
        }
        let total = *s.last().unwrap();
        let mut front = Vec::new();
        let mut j = 0;
        for k in 0..=n_front {
            let target = total * k as f64 / n_front as f64;
            while j + 1 < s.len() - 1 && s[j + 1] < target {
                j += 1;
            }
            let t = if s[j + 1] > s[j] { ((target - s[j]) / (s[j + 1] - s[j])).clamp(0.0, 1.0) } else { 0.0 };
            front.push([lerp(fine[j][0], fine[j + 1][0], t), lerp(fine[j][1], fine[j + 1][1], t)]);
        }
        front[0][0] = 0.0;
        let end = *front.last().unwrap();
        // The face's direction at its end, over its last 4 mm.
        let back_i = fine.iter().rposition(|q| q[0] <= end[0] - 4.0).unwrap_or(0);
        let tan = {
            let a = fine[back_i];
            let d = [end[0] - a[0], end[1] - a[1]];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-9);
            [d[0] / l, d[1] / l]
        };
        let a = (xb + extra).max(end[0] + 0.5);
        let len = ((a - end[0]).powi(2) + (yc - end[1]).powi(2)).sqrt() + 4.0;
        let mut out = front;
        // The side: a Hermite curve from the face's end to the skull's widest point.
        for k in 1..=3 {
            let s = k as f64 / 4.0;
            let (h00, h10, h01, h11) = (2.0 * s * s * s - 3.0 * s * s + 1.0, s * s * s - 2.0 * s * s + s, -2.0 * s * s * s + 3.0 * s * s, s * s * s - s * s);
            out.push([
                h00 * end[0] + h10 * tan[0] * len + h01 * a + h11 * 0.0,
                h00 * end[1] + h10 * tan[1] * len + h01 * yc + h11 * len,
            ]);
        }
        out.push([a, yc]);
        // The back: a cubic Bezier round to the middle of the back.
        let (p0, c0, c1, p1) = ([a, yc], [a, yc + full * (yback - yc)], [full * a, yback], [0.0, yback]);
        for k in 1..=4 {
            let s = k as f64 / 5.0;
            let (b0, b1, b2, b3) = ((1.0 - s).powi(3), 3.0 * (1.0 - s).powi(2) * s, 3.0 * (1.0 - s) * s * s, s * s * s);
            out.push([b0 * p0[0] + b1 * c0[0] + b2 * c1[0] + b3 * p1[0], b0 * p0[1] + b1 * c0[1] + b2 * c1[1] + b3 * p1[1]]);
        }
        out.push(p1);
        out
    }

    /// The middle of a section, for a dome's face point.
    pub fn ring_center(&self, z: f64) -> P2 {
        let r = self.ring(z);
        let n = r.len() as f64;
        [0.0, r.iter().map(|q| q[1]).sum::<f64>() / n]
    }

    /// The neck: base center, top center (face space) and radii.
    pub fn neck(&self) -> (V3, V3, f64, f64) {
        ([0.0, 26.0, -self.neck_length], [0.0, 0.0, 90.0], 60.0 * self.neck_width, 52.0 * self.neck_width)
    }

    /// The neck's section at height z (face space), as a circle's points.
    fn neck_ring(&self, z: f64) -> Vec<P2> {
        let (base, top, r0, r1) = self.neck();
        let t = ((z - base[2]) / (top[2] - base[2])).clamp(0.0, 1.0);
        let (cy, r) = (lerp(base[1], top[1], t), lerp(r0, r1, t));
        (0..24).map(|i| {
            let a = std::f64::consts::TAU * i as f64 / 24.0;
            [r * a.sin(), cy - r * a.cos()]
        }).collect()
    }

    /// The right ear's center (face space), on the side of the head.
    pub fn ear_center(&self) -> V3 {
        let z = 100.0;
        let (extra, _, _, _) = self.skull(z);
        [self.crossing(z)[0] + extra - 1.5, 10.0, z]
    }

    /// An eye's center (the +X eye; the other is its mirror image), face space.
    pub fn eye_center(&self) -> V3 {
        let (o, i) = (self.p(lm::EYE_OUT_L), self.p(lm::EYE_IN_L));
        let (x, z) = ((o[0] + i[0]) / 2.0, (o[2] + i[2]) / 2.0);
        [x, self.grid.at(x, z).unwrap_or((o[1] + i[1]) / 2.0), z]
    }

    /// The +X eye's opening, as (x, z) points (face space).
    pub fn eye_opening(&self) -> Vec<P2> {
        lm::EYE_OPENING_R.iter().map(|&i| {
            let q = self.p(i);
            [-q[0], q[2]]
        }).collect()
    }

    pub fn eye_width(&self) -> f64 {
        self.p(lm::EYE_OUT_L)[0] - self.p(lm::EYE_IN_L)[0]
    }

    /// The +X brow's outline (x, z), thickened or thinned about its middle line.
    pub fn brow_outline(&self) -> Vec<P2> {
        let ids = lm::BROW_OUTLINE_R;
        let n = ids.len() / 2;
        let q: Vec<P2> = ids.iter().map(|&i| [-self.p(i)[0], self.p(i)[2]]).collect();
        let mut out = q.clone();
        for j in 0..n {
            let (u, d) = (j, ids.len() - 1 - j);
            let mid = [(q[u][0] + q[d][0]) / 2.0, (q[u][1] + q[d][1]) / 2.0];
            for idx in [u, d] {
                out[idx] = [mid[0] + (q[idx][0] - mid[0]) * self.brow_thickness, mid[1] + (q[idx][1] - mid[1]) * self.brow_thickness];
            }
        }
        out
    }

    /// The lips' outer edge (x, z).
    pub fn lips_outline(&self) -> Vec<P2> {
        lm::LIPS_OUTLINE.iter().map(|&i| [self.p(i)[0], self.p(i)[2]]).collect()
    }

    /// How far back from the face's front a color region's cutter reaches, behind these
    /// outline points: the frontmost face point among them, plus `depth`.
    pub fn back_of(&self, outline: &[P2], depth: f64) -> f64 {
        let mut ymin = f64::MAX;
        for q in outline {
            if let Some(y) = self.grid.at(q[0], q[1]) {
                ymin = ymin.min(y);
            }
        }
        if ymin == f64::MAX { -60.0 } else { ymin + depth }
    }

    /// The hair's shell sections: the skin's sections (and the neck's, low down) grown by the
    /// hair's thickness, their hull taken so the face's hollows don't fold them. The cutters take
    /// away what lies over the face and below the hairline.
    pub fn hair_sections(&self, st: &HairStyle) -> Vec<(f64, Vec<P2>)> {
        let n_levels = if st.low < 0.0 { 9 } else { 6 };
        let mut out = Vec::new();
        for i in 0..n_levels {
            let z = lerp(st.low, TOP, i as f64 / (n_levels - 1) as f64);
            let mut pts: Vec<P2> = Vec::new();
            if z >= 1.0 {
                pts.extend(self.ring(z));
            }
            let (base, top, _, _) = self.neck();
            if z < top[2] - 4.0 && z > base[2] {
                pts.extend(self.neck_ring(z));
            }
            let h = hull(&pts);
            let center = [0.0, h.iter().map(|q| q[1]).sum::<f64>() / h.len() as f64];
            let ymid = center[1];
            let grown = offset(&h, &|q: P2| {
                let backness = ((q[1] - ymid) / 80.0).clamp(-1.0, 1.0);
                if backness > 0.0 { lerp(st.side, st.back, backness) } else { st.side }
            });
            let h2 = hull(&grown);
            out.push((z, by_angle(&h2, center, 32)));
        }
        out
    }

    /// The front hair cutter's outline (x, z): everything inside it, in front of `hair_cut_y`,
    /// loses its hair: the face below the hairline, the temples' lower part.
    pub fn hair_front_cut(&self, st: &HairStyle) -> Vec<P2> {
        // Bald on top: no hair over the forehead, wherever the hairline field says.
        let zh = if st.bald_top { self.hairline.max(BALD_TOP + 6.0) } else { self.hairline };
        // The temples' hair comes down to `zt` at the side of the forehead.
        let zt = (zh - 34.0).clamp(132.0, 168.0);
        let xs = self.crossing(zt.min(170.0))[0];
        let xt = 0.72 * xs;
        let side = self.crossing(100.0)[0] + 60.0 + st.side;
        let mut right: Vec<P2> = Vec::new();
        // The forehead's hairline, rising a little toward its corners.
        for i in 0..=6 {
            let u = i as f64 / 6.0;
            right.push([xt * u, zh + 5.0 * u * u]);
        }
        // Down the side of the forehead to the temple, then out past the side of the head.
        for i in 1..=4 {
            let u = i as f64 / 4.0;
            let e = u * u * (3.0 - 2.0 * u);
            right.push([xt + (xs + 3.0 - xt) * u, zh + 5.0 + (zt - zh - 5.0) * e]);
        }
        right.push([side, zt - 2.0]);
        right.push([side, -200.0]);
        // A closed outline: from the middle of the hairline round the right, the bottom, the left.
        let mut out = right.clone();
        out.extend(right[1..].iter().rev().map(|q| [-q[0], q[1]]));
        out
    }

    /// How far back the front cutter reaches: just in front of the ears.
    pub fn hair_cut_y(&self) -> f64 {
        -8.0
    }

    /// The side hairline's cutter (y, z): everything below it, at any X, loses its hair.
    pub fn hair_side_cut(&self, st: &HairStyle) -> Vec<P2> {
        let far = 400.0;
        let e = self.ear_center();
        let ear_top = e[2] + 31.0 * self.ear_size * 0.97;
        let mut pts: Vec<P2> = vec![[-far, 104.0]];
        if st.covers_ears {
            // Down over where the ears are, behind the cheek: to the jaw for medium hair and an
            // afro, past the chin for long hair; the nape at the back.
            let nape = if st.low < 0.0 { st.low + 12.0 } else { st.low + 14.0 };
            let side = if st.low < 0.0 { st.low + 20.0 } else { (st.low + 40.0).max(62.0) };
            pts.extend([[-8.0, 104.0], [-2.0, side + 22.0], [6.0, side], [60.0, nape + 6.0], [far, nape]]);
        } else {
            pts.extend([[-12.0, 104.0], [-6.0, ear_top - 6.0], [6.0, ear_top + 2.0], [24.0, ear_top], [34.0, e[2] - 10.0], [60.0, 70.0], [far, 62.0]]);
        }
        pts.push([far, -far]);
        pts.push([-far, -far]);
        pts
    }

    /// Where the bun sits and its radii (face space).
    pub fn bun(&self) -> (V3, [f64; 3]) {
        ([0.0, 92.0 * self.back, 172.0], [30.0, 26.0, 28.0])
    }

    /// The beard's shell sections: the skin's sections grown by the beard's thickness.
    pub fn beard_sections(&self, t: f64, region: BeardRegion) -> Vec<(f64, Vec<P2>)> {
        let sub = self.p(lm::SUBNASALE)[2];
        let (lo, hi, n) = match region {
            BeardRegion::Mustache => (self.p(lm::LIP_TOP)[2] - 8.0, sub + 6.0, 4),
            BeardRegion::Goatee => (2.0, sub + 6.0, 7),
            BeardRegion::Full => (2.0, 116.0, 8),
        };
        (0..n)
            .map(|i| {
                let z = lerp(lo, hi, i as f64 / (n - 1) as f64);
                let h = hull(&self.ring(z));
                let center = [0.0, h.iter().map(|q| q[1]).sum::<f64>() / h.len() as f64];
                let grown = offset(&h, &|_| t);
                (z, by_angle(&hull(&grown), center, 36))
            })
            .collect()
    }

    /// How far back the beard reaches (face-space Y): in front of the ears and of the hair's
    /// cut, so the three never share a volume.
    pub fn beard_back(&self) -> f64 {
        -12.0
    }

    /// The beard's region seen from the front (x, z): a closed outline.
    pub fn beard_region(&self, region: BeardRegion) -> Vec<P2> {
        let sub = self.p(lm::SUBNASALE)[2];
        let corner = self.p(lm::MOUTH_L);
        let mx = corner[0];
        let mz = corner[2];
        let top_lip = self.p(lm::LIP_TOP)[2];
        let chin_w = self.p(lm::CHIN_L)[0];
        let side = self.crossing(108.0)[0];
        let right: Vec<P2> = match region {
            BeardRegion::Full => vec![
                [0.0, sub - 1.2],
                [11.0, sub - 1.6],
                [mx + 2.0, sub - 3.0],
                [mx + 9.0, mz + 10.0],
                [0.55 * side + 0.45 * (mx + 9.0), 86.0],
                [side - 8.0, 108.0],
                [side + 40.0, 108.0],
                [side + 40.0, -40.0],
            ],
            BeardRegion::Goatee => vec![
                [0.0, sub - 1.2],
                [11.0, sub - 1.6],
                [mx + 3.0, sub - 3.0],
                [mx + 6.0, mz],
                [chin_w + 8.0, 14.0],
                [chin_w + 6.0, -40.0],
            ],
            BeardRegion::Mustache => vec![
                [0.0, sub - 1.2],
                [11.0, sub - 1.6],
                [mx + 3.0, sub - 3.5],
                [mx + 6.5, mz - 1.0],
                [mx + 2.0, mz - 4.0],
                [0.5 * mx, top_lip - 1.0],
                [0.0, top_lip - 1.5],
            ],
        };
        let mut out = right.clone();
        let last = if region == BeardRegion::Mustache { right.len() - 1 } else { right.len() };
        for q in right[1..last].iter().rev() {
            out.push([-q[0], q[1]]);
        }
        out
    }

    /// The mouth's opening in a beard (x, z): the lips' outline, a little larger.
    pub fn mouth_opening(&self) -> Vec<P2> {
        let lips = self.lips_outline();
        let c = [0.0, lips.iter().map(|q| q[1]).sum::<f64>() / lips.len() as f64];
        // Below the beard's top edge (just under the nose) with room to spare, so the opening
        // and the beard's outline never touch.
        let top = self.p(lm::SUBNASALE)[2] - 3.5;
        let side = |x: f64| if x > 1e-9 { 1.0 } else if x < -1e-9 { -1.0 } else { 0.0 };
        lips.iter().map(|q| [c[0] + (q[0] - c[0]) * 1.12 + side(q[0]) * 1.0, (c[1] + (q[1] - c[1]) * 1.35).min(top)]).collect()
    }

    /// A summary for checks: the face's width and length as built (mm, life size).
    pub fn face_size(&self) -> (f64, f64) {
        (face_width(&self.face.points) / self.k, face_length(&self.face.points))
    }
}
