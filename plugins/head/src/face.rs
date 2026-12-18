//! The face: MediaPipe's canonical face mesh in millimeters of a life-size head, and the
//! differences that make it one person's face.
//!
//! Every photo-measured field is one ratio between landmarks of that mesh, the same ratio
//! `tools/face-from-photo` measures on the landmarks MediaPipe finds in a photo. A field of 10
//! asks for that ratio 10% above the average face's (the canonical mesh's); `eye_tilt` is in
//! degrees. Each field has its own deformation, chosen to move its own ratio and as little else
//! as it can, and `Face::new` solves them together so every ratio lands on its target.
//!
//! The head's frame: millimeters, X to the head's left (the viewer's right when it faces you),
//! Y from the face to the back of the head, Z up from the bottom of the chin. The face looks
//! toward -Y.

pub type V3 = [f64; 3];

/// The landmarks the ratios are made of (MediaPipe face mesh numbers).
pub mod lm {
    pub const FACE_R: usize = 234;
    pub const FACE_L: usize = 454;
    pub const NASION: usize = 168;
    pub const CHIN: usize = 152;
    pub const FOREHEAD_R: usize = 21;
    pub const FOREHEAD_L: usize = 251;
    pub const CHEEK_R: usize = 132;
    pub const CHEEK_L: usize = 361;
    pub const JAW_R: usize = 172;
    pub const JAW_L: usize = 397;
    pub const CHIN_R: usize = 176;
    pub const CHIN_L: usize = 400;
    pub const SUBNASALE: usize = 2;
    pub const NOSE_TIP: usize = 1;
    pub const ALA_R: usize = 129;
    pub const ALA_L: usize = 358;
    pub const EYE_OUT_R: usize = 33;
    pub const EYE_IN_R: usize = 133;
    pub const EYE_OUT_L: usize = 263;
    pub const EYE_IN_L: usize = 362;
    pub const LID_UP_R: usize = 159;
    pub const LID_DOWN_R: usize = 145;
    pub const LID_UP_L: usize = 386;
    pub const LID_DOWN_L: usize = 374;
    pub const BROW_R: [usize; 4] = [105, 66, 52, 65];
    pub const BROW_L: [usize; 4] = [334, 296, 282, 295];
    pub const MOUTH_R: usize = 61;
    pub const MOUTH_L: usize = 291;
    pub const LIP_TOP: usize = 0;
    pub const LIP_UP_IN: usize = 13;
    pub const LIP_DOWN_IN: usize = 14;
    pub const LIP_BOTTOM: usize = 17;
    pub const POGONION: usize = 199;
    pub const FOREHEAD_TOP: usize = 10;

    /// The face mesh's outer edge, round from the top of the forehead.
    pub const OUTLINE: [usize; 36] = [
        10, 338, 297, 332, 284, 251, 389, 356, 454, 323, 361, 288, 397, 365, 379, 378, 400, 377, 152, 148, 176, 149, 150, 136, 172, 58, 132, 93, 234, 127, 162, 21, 54, 103, 67, 109,
    ];
    /// The right eye's opening (the person's right: -X), round from the outer corner.
    pub const EYE_OPENING_R: [usize; 16] = [33, 7, 163, 144, 145, 153, 154, 155, 133, 173, 157, 158, 159, 160, 161, 246];
    /// The right brow: its upper edge outward to inward, then its lower edge back.
    pub const BROW_OUTLINE_R: [usize; 10] = [70, 63, 105, 66, 107, 55, 65, 52, 53, 46];
    /// The lips' outer edge, round from the right corner.
    pub const LIPS_OUTLINE: [usize; 20] = [61, 185, 40, 39, 37, 0, 267, 269, 270, 409, 291, 375, 321, 405, 314, 17, 84, 181, 91, 146];
}

/// The canonical mesh, as published by MediaPipe (Apache 2.0, see data/NOTICE.md).
const CANONICAL: &str = include_str!("../data/canonical_face_model.obj");

/// The canonical mesh in the head's frame: life size, face toward -Y, chin at Z 0.
pub fn canonical() -> (Vec<V3>, Vec<[usize; 3]>) {
    let mut points = Vec::with_capacity(468);
    let mut triangles = Vec::with_capacity(898);
    for line in CANONICAL.lines() {
        let mut t = line.split_whitespace();
        match t.next() {
            Some("v") => {
                let v: Vec<f64> = t.filter_map(|a| a.parse().ok()).collect();
                points.push([10.0 * v[0], -10.0 * (v[2] + 3.8), 10.0 * (v[1] + 9.40)]);
            }
            Some("f") => {
                let f: Vec<usize> = t.filter_map(|a| a.split('/').next()?.parse::<usize>().ok()).collect();
                triangles.push([f[0] - 1, f[1] - 1, f[2] - 1]);
            }
            _ => {}
        }
    }
    (points, triangles)
}

/// How a field's number turns into its ratio.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// Percent above the average face's ratio.
    Percent,
    /// Degrees added to the average face's angle.
    Degrees,
}

/// A face field measured on landmarks: its key, how its number reads, and the most a field (times
/// the emphasis) may ask for, below and above the average, beyond which the mesh would fold.
pub struct Measured {
    pub key: &'static str,
    pub kind: Kind,
    pub reach: (f64, f64),
}

/// The fields a photo gives, in the order the face is shaped.
pub const MEASURED: [Measured; 17] = [
    Measured { key: "face_length", kind: Kind::Percent, reach: (-35.0, 35.0) },
    Measured { key: "forehead_width", kind: Kind::Percent, reach: (-30.0, 30.0) },
    Measured { key: "cheek_width", kind: Kind::Percent, reach: (-20.0, 30.0) },
    Measured { key: "jaw_width", kind: Kind::Percent, reach: (-40.0, 40.0) },
    Measured { key: "chin_width", kind: Kind::Percent, reach: (-45.0, 50.0) },
    Measured { key: "nose_length", kind: Kind::Percent, reach: (-30.0, 22.0) },
    Measured { key: "chin_length", kind: Kind::Percent, reach: (-30.0, 22.0) },
    Measured { key: "eye_gap", kind: Kind::Percent, reach: (-22.0, 30.0) },
    Measured { key: "eye_size", kind: Kind::Percent, reach: (-35.0, 35.0) },
    Measured { key: "eye_tilt", kind: Kind::Degrees, reach: (-15.0, 15.0) },
    Measured { key: "eye_open", kind: Kind::Percent, reach: (-60.0, 70.0) },
    Measured { key: "brow_height", kind: Kind::Percent, reach: (-30.0, 40.0) },
    Measured { key: "nose_width", kind: Kind::Percent, reach: (-40.0, 45.0) },
    Measured { key: "nose_out", kind: Kind::Percent, reach: (-50.0, 60.0) },
    Measured { key: "mouth_width", kind: Kind::Percent, reach: (-35.0, 30.0) },
    Measured { key: "lips", kind: Kind::Percent, reach: (-60.0, 55.0) },
    Measured { key: "chin_out", kind: Kind::Percent, reach: (-20.0, 20.0) },
];

fn mean(p: &[V3], ids: &[usize], k: usize) -> f64 {
    ids.iter().map(|&i| p[i][k]).sum::<f64>() / ids.len() as f64
}

/// Face width: across the face at the cheekbones, between the face's side edges.
pub fn face_width(p: &[V3]) -> f64 {
    p[lm::FACE_L][0] - p[lm::FACE_R][0]
}

/// Face length: from the top of the nose (between the eyes) to the bottom of the chin.
pub fn face_length(p: &[V3]) -> f64 {
    p[lm::NASION][2] - p[lm::CHIN][2]
}

/// The ratio (or angle) a field is about, measured on landmarks. `tools/face-from-photo`
/// measures the same on a photo's landmarks.
pub fn measure(key: &str, p: &[V3]) -> f64 {
    use lm::*;
    let w = face_width(p);
    let l = face_length(p);
    let x = |i: usize| p[i][0];
    let y = |i: usize| p[i][1];
    let z = |i: usize| p[i][2];
    match key {
        "face_length" => l / w,
        "forehead_width" => (x(FOREHEAD_L) - x(FOREHEAD_R)) / w,
        "cheek_width" => (x(CHEEK_L) - x(CHEEK_R)) / w,
        "jaw_width" => (x(JAW_L) - x(JAW_R)) / w,
        "chin_width" => (x(CHIN_L) - x(CHIN_R)) / w,
        "nose_length" => (z(NASION) - z(SUBNASALE)) / l,
        "nose_width" => (x(ALA_L) - x(ALA_R)) / w,
        "nose_out" => ((y(ALA_R) + y(ALA_L)) / 2.0 - y(NOSE_TIP)) / w,
        "eye_gap" => ((x(EYE_OUT_L) + x(EYE_IN_L)) / 2.0 - (x(EYE_OUT_R) + x(EYE_IN_R)) / 2.0) / w,
        "eye_size" => ((x(EYE_IN_R) - x(EYE_OUT_R)) + (x(EYE_OUT_L) - x(EYE_IN_L))) / (2.0 * w),
        "eye_open" => ((z(LID_UP_R) - z(LID_DOWN_R)) + (z(LID_UP_L) - z(LID_DOWN_L))) / (2.0 * l),
        "eye_tilt" => {
            let r = (z(EYE_OUT_R) - z(EYE_IN_R)).atan2(x(EYE_IN_R) - x(EYE_OUT_R));
            let le = (z(EYE_OUT_L) - z(EYE_IN_L)).atan2(x(EYE_OUT_L) - x(EYE_IN_L));
            (r + le).to_degrees() / 2.0
        }
        "brow_height" => {
            let brows = (mean(p, &BROW_R, 2) + mean(p, &BROW_L, 2)) / 2.0;
            let eyes = (z(LID_UP_R) + z(LID_DOWN_R) + z(LID_UP_L) + z(LID_DOWN_L)) / 4.0;
            (brows - eyes) / l
        }
        "mouth_width" => (x(MOUTH_L) - x(MOUTH_R)) / w,
        "lips" => ((z(LIP_TOP) - z(LIP_UP_IN)) + (z(LIP_DOWN_IN) - z(LIP_BOTTOM))) / l,
        "chin_length" => ((z(LIP_UP_IN) + z(LIP_DOWN_IN)) / 2.0 - z(CHIN)) / l,
        "chin_out" => ((y(FACE_R) + y(FACE_L)) / 2.0 - y(POGONION)) / w,
        _ => f64::NAN,
    }
}

/// The ratio a field's number asks for, given the average face's.
pub fn target(kind: Kind, average: f64, value: f64) -> f64 {
    match kind {
        Kind::Percent => average * (1.0 + value / 100.0),
        Kind::Degrees => average + value,
    }
}

/// The number a ratio gives, the inverse of `target`.
pub fn value_of(kind: Kind, average: f64, ratio: f64) -> f64 {
    match kind {
        Kind::Percent => 100.0 * (ratio / average - 1.0),
        Kind::Degrees => ratio - average,
    }
}

fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 1 within `inner` of 0, falling smoothly to 0 at `outer`.
fn plateau(v: f64, inner: f64, outer: f64) -> f64 {
    1.0 - smoothstep(inner, outer, v.abs())
}

/// A tent: 0 at `a`, 1 at `b`, 0 at `c`, linear between.
fn tent(z: f64, a: f64, b: f64, c: f64) -> f64 {
    if z <= a || z >= c {
        0.0
    } else if z <= b {
        (z - a) / (b - a)
    } else {
        (c - z) / (c - b)
    }
}

/// A face: the canonical mesh moved so that each measured field's ratio is what was asked.
pub struct Face {
    /// The mesh's points, where the canonical mesh has them.
    pub rest: Vec<V3>,
    /// The mesh's points, moved.
    pub points: Vec<V3>,
    pub triangles: Vec<[usize; 3]>,
    /// Each measured field's ratio on the average face.
    pub average: Vec<f64>,
}

impl Face {
    /// The average face.
    pub fn average() -> Face {
        let (rest, triangles) = canonical();
        let average = MEASURED.iter().map(|m| measure(m.key, &rest)).collect();
        Face { points: rest.clone(), rest, triangles, average }
    }

    /// The face with these field values (already times the emphasis and within reach), by key.
    /// `face_length` is left to the head's proportions (`Face::length_factor`): it stretches the
    /// whole head, so the mesh keeps the average face's length to width.
    pub fn new(values: &dyn Fn(&str) -> f64) -> Face {
        let mut face = Face::average();
        // The head is drawn narrower by the length factor, which steepens every slant: the eyes'
        // tilt is asked for as it will be seen.
        let k = Face::length_factor(values("face_length"));
        let targets: Vec<f64> = MEASURED
            .iter()
            .zip(&face.average)
            .map(|(m, &avg)| {
                let t = target(m.kind, avg, values(m.key));
                if m.key == "eye_tilt" { (t.to_radians().tan() / k).atan().to_degrees() } else { t }
            })
            .collect();
        for _pass in 0..4 {
            let mut worst: f64 = 0.0;
            for (k, m) in MEASURED.iter().enumerate() {
                if m.key == "face_length" {
                    continue;
                }
                let goal = targets[k];
                let now = measure(m.key, &face.points);
                worst = worst.max((now - goal).abs());
                if (now - goal).abs() < 1e-7 {
                    continue;
                }
                face.solve(m.key, goal);
            }
            if worst < 1e-6 {
                break;
            }
        }
        face
    }

    /// How much longer than wide the head is drawn: the `face_length` ratio over the average's.
    pub fn length_factor(value: f64) -> f64 {
        1.0 + value / 100.0
    }

    /// Moves the mesh by one field's deformation, as far as makes its ratio `goal` (secant steps
    /// on a deformation that is close to linear in its amount).
    fn solve(&mut self, key: &str, goal: f64) {
        let start = self.points.clone();
        let f = |face: &Face| measure(key, &face.points) - goal;
        let (mut a0, mut f0) = (0.0, f(self));
        let mut a1 = 1.0;
        self.points = start.clone();
        self.deform(key, a1);
        let mut f1 = f(self);
        for _ in 0..12 {
            if (f1 - f0).abs() < 1e-14 {
                break;
            }
            let a2 = a1 - f1 * (a1 - a0) / (f1 - f0);
            a0 = a1;
            f0 = f1;
            a1 = a2;
            self.points = start.clone();
            self.deform(key, a1);
            f1 = f(self);
            if f1.abs() < 1e-9 {
                break;
            }
        }
    }

    /// One field's deformation by amount `a` (millimeters, or a scale step), from where the
    /// points are now. The regions each moves are fixed on the canonical mesh, so a region keeps
    /// its points however far earlier fields moved them.
    fn deform(&mut self, key: &str, a: f64) {
        use lm::*;
        let rest = &self.rest;
        let p = &mut self.points;
        let rz = |i: usize| rest[i][2];
        // Eye centers, now.
        let eye_c = |p: &[V3], out: usize, inn: usize| [(p[out][0] + p[inn][0]) / 2.0, 0.0, (p[out][2] + p[inn][2]) / 2.0];
        let rest_eye = |out: usize, inn: usize| [(rest[out][0] + rest[inn][0]) / 2.0, (rest[out][2] + rest[inn][2]) / 2.0];
        // Around an eye (on the canonical mesh): the lids and the skin round them, never past
        // the middle of the face.
        let eye_region = |q: V3, ex: f64, ez: f64, sx: f64, sz: f64, fade: f64| {
            if q[0] * ex <= 0.0 {
                return 0.0;
            }
            let d = (((q[0] - ex) / sx).powi(2) + ((q[2] - ez) / sz).powi(2)).sqrt();
            (1.0 - smoothstep(1.0, fade, d)) * smoothstep(3.0, 10.0, q[0].abs())
        };
        let (er, el) = (rest_eye(EYE_OUT_R, EYE_IN_R), rest_eye(EYE_OUT_L, EYE_IN_L));
        let (cr, cl) = (eye_c(p, EYE_OUT_R, EYE_IN_R), eye_c(p, EYE_OUT_L, EYE_IN_L));
        let z_nasion = rz(NASION);
        let z_sub = rz(SUBNASALE);
        let z_mouth = (rz(LIP_UP_IN) + rz(LIP_DOWN_IN)) / 2.0;
        let z_chin = rz(CHIN);
        let mouth_now = (p[LIP_UP_IN][2] + p[LIP_DOWN_IN][2]) / 2.0;
        match key {
            "forehead_width" => {
                for (q, r) in p.iter_mut().zip(rest) {
                    q[0] *= 1.0 + a * 0.01 * smoothstep(126.0, 150.0, r[2]);
                }
            }
            "cheek_width" | "jaw_width" | "chin_width" => {
                let (k0, k1, k2, k3) = (rz(CHIN_R), rz(JAW_R), rz(CHEEK_R), rz(FACE_R));
                for (q, r) in p.iter_mut().zip(rest) {
                    let w = match key {
                        "cheek_width" => tent(r[2], k1, k2, k3),
                        "jaw_width" => tent(r[2], k0, k1, k2),
                        _ => {
                            if r[2] <= k0 {
                                1.0
                            } else {
                                tent(r[2], k0 - 1.0, k0, k1)
                            }
                        }
                    };
                    q[0] *= 1.0 + a * 0.01 * w;
                }
            }
            "nose_length" => {
                // The bottom of the nose moves down by `a` mm; the bridge above the eyes stays,
                // the upper lip takes up the difference.
                for (q, r) in p.iter_mut().zip(rest) {
                    let z = r[2];
                    let f = if z >= 110.0 || z <= z_mouth {
                        0.0
                    } else if z >= z_sub {
                        (110.0 - z) / (110.0 - z_sub)
                    } else {
                        (z - z_mouth) / (z_sub - z_mouth)
                    };
                    q[2] -= a * f * plateau(r[0], 25.0, 50.0);
                }
                let _ = z_nasion;
            }
            "chin_length" => {
                // The mouth moves up by `a` mm; the bottom of the nose and of the chin stay.
                for (q, r) in p.iter_mut().zip(rest) {
                    let z = r[2];
                    let f = if z >= z_sub || z <= z_chin {
                        0.0
                    } else if z >= z_mouth {
                        (z_sub - z) / (z_sub - z_mouth)
                    } else {
                        (z - z_chin) / (z_mouth - z_chin)
                    };
                    q[2] += a * f * plateau(r[0], 35.0, 70.0);
                }
            }
            "eye_gap" => {
                for (q, r) in p.iter_mut().zip(rest) {
                    let w = eye_region(*r, er[0], er[1], 15.0, 9.0, 2.0) + eye_region(*r, el[0], el[1], 15.0, 9.0, 2.0);
                    q[0] += a * r[0].signum() * w;
                }
            }
            "eye_size" => {
                for (q, r) in p.iter_mut().zip(rest) {
                    let (c, w) = if r[0] < 0.0 { (cr, eye_region(*r, er[0], er[1], 15.0, 9.0, 2.0)) } else { (cl, eye_region(*r, el[0], el[1], 15.0, 9.0, 2.0)) };
                    q[0] += a * 0.01 * (q[0] - c[0]) * w;
                }
            }
            "eye_tilt" => {
                for (q, r) in p.iter_mut().zip(rest) {
                    let (c, w) = if r[0] < 0.0 { (cr, eye_region(*r, er[0], er[1], 15.0, 9.0, 2.0)) } else { (cl, eye_region(*r, el[0], el[1], 15.0, 9.0, 2.0)) };
                    q[2] += a * 0.01 * (q[0] - c[0]) * c[0].signum() * w;
                }
            }
            "eye_open" => {
                for (q, r) in p.iter_mut().zip(rest) {
                    let (c, w) = if r[0] < 0.0 { (cr, eye_region(*r, er[0], er[1], 14.0, 6.0, 2.2)) } else { (cl, eye_region(*r, el[0], el[1], 14.0, 6.0, 2.2)) };
                    q[2] += a * 0.01 * (q[2] - c[2]) * w;
                }
            }
            "brow_height" => {
                let br = [mean(rest, &BROW_R, 0), mean(rest, &BROW_R, 2)];
                let bl = [mean(rest, &BROW_L, 0), mean(rest, &BROW_L, 2)];
                for (q, r) in p.iter_mut().zip(rest) {
                    let w = eye_region(*r, br[0], br[1], 24.0, 7.0, 2.2) + eye_region(*r, bl[0], bl[1], 24.0, 7.0, 2.2);
                    q[2] += a * w;
                }
            }
            "nose_width" => {
                for (q, r) in p.iter_mut().zip(rest) {
                    let w = plateau(r[0], 20.0, 34.0) * (1.0 - smoothstep(100.0, 125.0, r[2])) * smoothstep(58.0, 70.0, r[2]);
                    q[0] += a * 0.01 * q[0] * w;
                }
            }
            "nose_out" => {
                let tip = rest[NOSE_TIP];
                for (q, r) in p.iter_mut().zip(rest) {
                    let dz = r[2] - tip[2];
                    let sz = if dz > 0.0 { 42.0 } else { 11.0 };
                    let d2 = (r[0] / 16.5).powi(2) + (dz / sz).powi(2);
                    let w = 1.0 - smoothstep(0.0, 1.0, d2);
                    q[1] -= a * w;
                }
            }
            "mouth_width" => {
                for (q, r) in p.iter_mut().zip(rest) {
                    let w = plateau(r[0], 28.0, 46.0) * plateau(r[2] - z_mouth, 12.0, 22.0);
                    q[0] += a * 0.01 * q[0] * w;
                }
            }
            "lips" => {
                for (q, r) in p.iter_mut().zip(rest) {
                    let w = plateau(r[0], 27.0, 37.0) * plateau(r[2] - z_mouth, 11.0, 18.0);
                    q[2] += a * 0.01 * (q[2] - mouth_now) * w;
                }
            }
            "chin_out" => {
                for (q, r) in p.iter_mut().zip(rest) {
                    let w = (1.0 - smoothstep(25.0, 52.0, r[2])) * plateau(r[0], 30.0, 64.0);
                    q[1] -= a * w;
                }
            }
            _ => {}
        }
    }

    /// Triangles that face the front and turned over (seen from the front) when the face moved:
    /// a face that asks for too much folds, and the head would come out torn.
    pub fn folds(&self) -> usize {
        let area = |p: &[V3], t: &[usize; 3]| {
            let (a, b, c) = (p[t[0]], p[t[1]], p[t[2]]);
            (b[0] - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (b[2] - a[2])
        };
        let normal_y = |p: &[V3], t: &[usize; 3]| {
            let (a, b, c) = (p[t[0]], p[t[1]], p[t[2]]);
            let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            n[1] / (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-12)
        };
        self.triangles
            .iter()
            .filter(|t| {
                let before = area(&self.rest, t);
                before.abs() > 1e-3 && normal_y(&self.rest, t).abs() > 0.3 && before * area(&self.points, t) <= 0.0
            })
            .count()
    }
}
