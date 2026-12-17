//! Plane and circle arithmetic. A point in a sketch is [x, y] in mm, in the world [x, y, z].
//! Angles are degrees, counter-clockwise, as SolidCraft's commands take them.

use serde_json::Value;

pub type V2 = [f64; 2];
pub type V3 = [f64; 3];

pub fn add(a: V2, b: V2) -> V2 {
    [a[0] + b[0], a[1] + b[1]]
}

pub fn sub(a: V2, b: V2) -> V2 {
    [a[0] - b[0], a[1] - b[1]]
}

pub fn mul(a: V2, k: f64) -> V2 {
    [a[0] * k, a[1] * k]
}

pub fn dot(a: V2, b: V2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

pub fn len(a: V2) -> f64 {
    dot(a, a).sqrt()
}

pub fn unit(a: V2) -> V2 {
    let n = len(a);
    if n > 0.0 { mul(a, 1.0 / n) } else { a }
}

/// `a` turned a quarter turn counter-clockwise: the left side of a direction, which is "up" for
/// words that read along it.
pub fn left(a: V2) -> V2 {
    [-a[1], a[0]]
}

/// `a` turned counter-clockwise by `deg` degrees.
pub fn turn(a: V2, deg: f64) -> V2 {
    let (s, c) = deg.to_radians().sin_cos();
    [a[0] * c - a[1] * s, a[0] * s + a[1] * c]
}

/// The direction of `a`, in degrees.
pub fn angle(a: V2) -> f64 {
    a[1].atan2(a[0]).to_degrees()
}

/// The unit direction at `deg` degrees.
pub fn at_angle(deg: f64) -> V2 {
    let (s, c) = deg.to_radians().sin_cos();
    [c, s]
}

/// `deg` brought into (-180, 180].
pub fn wrap(deg: f64) -> f64 {
    let d = deg.rem_euclid(360.0);
    if d > 180.0 { d - 360.0 } else { d }
}

/// Coordinates rounded to a nanometre, so a vertical line is drawn exactly vertical and -0 is 0.
pub fn tidy(a: V2) -> V2 {
    let r = |x: f64| {
        let y = (x * 1e6).round() / 1e6;
        if y == 0.0 { 0.0 } else { y }
    };
    [r(a[0]), r(a[1])]
}

pub fn sub3(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn dot3(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross3(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub fn unit3(a: V3) -> V3 {
    let n = dot3(a, a).sqrt();
    if n > 0.0 { [a[0] / n, a[1] / n, a[2] / n] } else { a }
}

pub fn vec3(v: &Value) -> Option<V3> {
    let a = v.as_array()?;
    let p = [a.first()?.as_f64()?, a.get(1)?.as_f64()?, a.get(2)?.as_f64()?];
    p.iter().all(|x| x.is_finite()).then_some(p)
}

pub fn vec2(v: &Value) -> Option<V2> {
    let a = v.as_array()?;
    let p = [a.first()?.as_f64()?, a.get(1)?.as_f64()?];
    p.iter().all(|x| x.is_finite()).then_some(p)
}

/// A sketch's plane in the world, as `sketch.inspect` reports it. SolidCraft orients a sketch on
/// a face so that its normal (x × y) points out of the part, and on a tangent plane likewise.
pub struct Plane {
    pub origin: V3,
    pub x: V3,
    pub y: V3,
}

impl Plane {
    pub fn from_json(v: &Value) -> Option<Plane> {
        Some(Plane { origin: vec3(&v["origin"])?, x: unit3(vec3(&v["x_dir"])?), y: unit3(vec3(&v["y_dir"])?) })
    }

    pub fn normal(&self) -> V3 {
        unit3(cross3(self.x, self.y))
    }

    /// A world point in the sketch's coordinates (dropped onto the plane).
    pub fn point(&self, p: V3) -> V2 {
        let d = sub3(p, self.origin);
        [dot3(d, self.x), dot3(d, self.y)]
    }

    /// A sketch point in the world.
    pub fn world(&self, p: V2) -> V3 {
        let [x, y] = p;
        [0, 1, 2].map(|i| self.origin[i] + self.x[i] * x + self.y[i] * y)
    }

    /// A world direction in the sketch's coordinates, as a unit vector.
    pub fn dir(&self, d: V3) -> V2 {
        unit([dot3(d, self.x), dot3(d, self.y)])
    }

    /// The direction words read in, left to right, for a person looking at the face from
    /// outside and standing upright: on a wall "up" is the world's +Z; on a face that looks up
    /// the words read as seen from above (+Y up), on one that looks down as seen from below
    /// (-Y up). These are SolidCraft's own sketch axes on the faces of a box.
    pub fn reading(&self) -> V2 {
        let n = self.normal();
        let up = if n[2] > 0.9 {
            [0.0, 1.0, 0.0]
        } else if n[2] < -0.9 {
            [0.0, -1.0, 0.0]
        } else {
            [0.0, 0.0, 1.0]
        };
        self.dir(cross3(up, n))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: V2, b: V2) -> bool {
        (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9
    }

    /// The reading direction on each face of a box matches SolidCraft's own sketch x axis there
    /// (from `sketch.inspect` on 0.67), so plain labels need no turn at all.
    #[test]
    fn reading_on_box_faces_follows_the_app() {
        let faces = [
            // (x_dir, y_dir) as SolidCraft makes them on top, front, back, left, right, bottom
            ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            ([0.0, -1.0, 0.0], [0.0, 0.0, 1.0]),
            ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
            ([1.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
        ];
        for (x, y) in faces {
            let plane = Plane { origin: [0.0; 3], x, y };
            assert!(close(plane.reading(), [1.0, 0.0]), "{x:?} {y:?} reads {:?}", plane.reading());
        }
    }

    /// On a chamfer facing up and to the front (normal (0, -1, 1)/√2), words read along the
    /// chamfer's level line, world +X, whatever axes the sketch has.
    #[test]
    fn reading_on_a_slope() {
        let s = std::f64::consts::FRAC_1_SQRT_2;
        let level = Plane { origin: [0.0; 3], x: [1.0, 0.0, 0.0], y: [0.0, s, s] };
        assert!(close(level.reading(), [1.0, 0.0]), "{:?}", level.reading());
        // the same plane with its axes a quarter turn round: +X is then the sketch's -y
        let turned = Plane { origin: [0.0; 3], x: [0.0, s, s], y: [-1.0, 0.0, 0.0] };
        assert!(close(turned.reading(), [0.0, -1.0]), "{:?}", turned.reading());
    }

    #[test]
    fn turning_and_wrapping() {
        assert!(close(turn([1.0, 0.0], 90.0), [0.0, 1.0]));
        assert!(close(left([0.0, 1.0]), [-1.0, 0.0]));
        assert_eq!(wrap(270.0), -90.0);
        assert_eq!(wrap(-180.0), 180.0);
        assert_eq!(tidy([-1e-12, 2.0000000001]), [0.0, 2.0]);
    }
}
