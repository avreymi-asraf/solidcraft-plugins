//! The pattern itself: a Voronoi diagram of seeds scattered over a rectangular window, each cell
//! shrunk to leave walls of an even thickness, its corners trimmed until a fillet of the chosen
//! radius fits every one of them. Pure geometry, no SolidCraft: `cargo test` runs it natively.
//!
//! Coordinates are millimetres in the window's own frame: the window is centred on the origin,
//! `width` along x and `height` along y. Every hole is a convex polygon, counter-clockwise.

pub type P = [f64; 2];

/// What the user chose, in mm (and a count, a seed and a number of relaxation passes).
#[derive(Clone, Debug)]
pub struct Pattern {
    pub width: f64,
    pub height: f64,
    pub wall: f64,
    pub cells: usize,
    pub seed: u64,
    pub relax: usize,
    pub rounding: f64,
}

/// One hole: its corner points before rounding, and its area after rounding.
#[derive(Clone, Debug)]
pub struct Hole {
    pub points: Vec<P>,
    pub area: f64,
}

/// The holes of `pattern`. Cells too small to hold a rounded hole are left solid.
pub fn holes(pattern: &Pattern) -> Vec<Hole> {
    let mut seeds = scatter(pattern.width, pattern.height, pattern.cells, pattern.seed);
    for _ in 0..pattern.relax {
        seeds = relaxed(&seeds, pattern.width, pattern.height);
    }
    cells(&seeds, pattern.width, pattern.height, pattern.wall)
        .into_iter()
        .filter_map(|cell| fit_rounding(cell, pattern.rounding))
        .map(|points| {
            let area = rounded_area(&points, pattern.rounding);
            Hole { points, area }
        })
        .filter(|hole| hole.area > MIN_HOLE_AREA)
        .collect()
}

/// The shortest straight stretch (mm) a side keeps between its two fillets; a side with less is
/// dropped, so no sketch line is left too short for SolidCraft's fillet to work with.
const MIN_STRAIGHT: f64 = 0.05;

/// A hole smaller than this (mm²) is not worth a cut.
const MIN_HOLE_AREA: f64 = 0.5;

/// `n` seeds spread uniformly over the window by a small deterministic generator, so a seed always
/// gives the same pattern, on every machine.
pub fn scatter(width: f64, height: f64, n: usize, seed: u64) -> Vec<P> {
    let mut state = seed ^ 0x9E37_79B9_7F4A_7C15;
    let mut next = move || {
        // splitmix64
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    };
    (0..n).map(|_| [(next() - 0.5) * width, (next() - 0.5) * height]).collect()
}

/// One pass of Lloyd's relaxation: every seed moves to the centroid of its cell, which evens out
/// the sizes of the cells.
pub fn relaxed(seeds: &[P], width: f64, height: f64) -> Vec<P> {
    cells(seeds, width, height, 0.0)
        .iter()
        .zip(seeds)
        .map(|(cell, seed)| if cell.len() >= 3 { centroid(cell) } else { *seed })
        .collect()
}

/// Each seed's Voronoi cell within the window, pulled back `gap / 2` from each neighbour so two
/// neighbouring holes are `gap` apart, and `gap / 2` from the window's edge, so a hole never
/// reaches the edge (a panel with no border stays in one piece). A cell that vanishes is an
/// empty list.
///
/// Seeds are bucketed in a grid of about one seed per square, and each cell is cut by the seeds
/// in rings of squares around its own, nearest rings first, until a ring is too far away to cut
/// it any more. That keeps the work linear in the number of seeds, which matters because the
/// dialog hook that previews the pattern has a budget of 10 million instructions.
pub fn cells(seeds: &[P], width: f64, height: f64, gap: f64) -> Vec<Vec<P>> {
    let (hw, hh) = ((width - gap) / 2.0, (height - gap) / 2.0);
    if hw <= 0.0 || hh <= 0.0 {
        return vec![Vec::new(); seeds.len()];
    }
    let window = vec![[-hw, -hh], [hw, -hh], [hw, hh], [-hw, hh]];
    let grid = Grid::new(seeds, width, height);
    seeds
        .iter()
        .enumerate()
        .map(|(i, &s)| {
            let mut cell = window.clone();
            let mut scratch = Vec::with_capacity(16);
            let mut near_seeds = Vec::with_capacity(16);
            let (ci, cj) = grid.square(s);
            // The squared distance from s to the cell's furthest corner.
            let mut reach = cell.iter().map(|&p| dist2(s, p)).fold(0.0, f64::max);
            for ring in 0..=grid.cols.max(grid.rows) {
                // Any seed in this ring is at least (ring - 1) squares away; a seed further
                // than twice the cell's reach can't cut it.
                let near = (ring as f64 - 1.0).max(0.0) * grid.size;
                if near * near > 4.0 * reach {
                    break;
                }
                near_seeds.clear();
                grid.ring(ci, cj, ring, &mut near_seeds);
                for &j in &near_seeds {
                    if j == i {
                        continue;
                    }
                    let o = seeds[j];
                    let d2 = dist2(s, o);
                    if (d2.sqrt() - gap) * (d2.sqrt() - gap) >= 4.0 * reach && d2.sqrt() > gap {
                        continue; // its bisector lies beyond the cell's furthest corner
                    }
                    let d = d2.sqrt();
                    if d < 1e-12 {
                        if j < i {
                            return Vec::new(); // two seeds on one spot: the later one gets no cell
                        }
                        continue;
                    }
                    // Keep the points nearer s than o, less half the gap: n·p <= c.
                    let n = [(o[0] - s[0]) / d, (o[1] - s[1]) / d];
                    let mid = [(o[0] + s[0]) / 2.0, (o[1] + s[1]) / 2.0];
                    clip_into(&cell, n, dot(n, mid) - gap / 2.0, &mut scratch);
                    std::mem::swap(&mut cell, &mut scratch);
                    reach = cell.iter().map(|&p| dist2(s, p)).fold(0.0, f64::max);
                    if cell.len() < 3 {
                        return Vec::new();
                    }
                }
            }
            cell
        })
        .collect()
}

/// Seeds bucketed by square.
struct Grid {
    size: f64,
    cols: usize,
    rows: usize,
    origin: P,
    buckets: Vec<Vec<usize>>,
}

impl Grid {
    fn new(seeds: &[P], width: f64, height: f64) -> Grid {
        let size = (width * height / seeds.len().max(1) as f64).sqrt().max(1e-9);
        let cols = ((width / size).ceil() as usize).max(1);
        let rows = ((height / size).ceil() as usize).max(1);
        let mut grid = Grid { size, cols, rows, origin: [-width / 2.0, -height / 2.0], buckets: vec![Vec::new(); cols * rows] };
        for (k, &s) in seeds.iter().enumerate() {
            let (i, j) = grid.square(s);
            grid.buckets[j * cols + i].push(k);
        }
        grid
    }

    fn square(&self, p: P) -> (usize, usize) {
        let i = ((p[0] - self.origin[0]) / self.size).floor().clamp(0.0, (self.cols - 1) as f64) as usize;
        let j = ((p[1] - self.origin[1]) / self.size).floor().clamp(0.0, (self.rows - 1) as f64) as usize;
        (i, j)
    }

    /// The seeds in the squares exactly `ring` squares (Chebyshev) from square (ci, cj). Only the
    /// squares inside the grid are visited, so a long thin window (one row of many squares) costs
    /// a few squares per ring, not the whole (2·ring + 1)² block.
    fn ring(&self, ci: usize, cj: usize, ring: usize, out: &mut Vec<usize>) {
        let (ci, cj, r) = (ci as i64, cj as i64, ring as i64);
        let (cols, rows) = (self.cols as i64, self.rows as i64);
        let mut take = |i: i64, j: i64| out.extend_from_slice(&self.buckets[(j * cols + i) as usize]);
        if r == 0 {
            take(ci, cj);
            return;
        }
        let (i0, i1) = ((ci - r).max(0), (ci + r).min(cols - 1));
        for j in [cj - r, cj + r] {
            if (0..rows).contains(&j) {
                (i0..=i1).for_each(|i| take(i, j));
            }
        }
        let (j0, j1) = ((cj - r + 1).max(0), (cj + r - 1).min(rows - 1));
        for i in [ci - r, ci + r] {
            if (0..cols).contains(&i) {
                (j0..=j1).for_each(|j| take(i, j));
            }
        }
    }
}

/// The part of convex polygon `poly` where `n·p <= c` (Sutherland–Hodgman against one line).
#[cfg(test)]
fn clip(poly: &[P], n: P, c: f64) -> Vec<P> {
    let mut out = Vec::new();
    clip_into(poly, n, c, &mut out);
    out
}

/// [`clip`] into a buffer the caller keeps, so the hot loop allocates nothing.
fn clip_into(poly: &[P], n: P, c: f64, out: &mut Vec<P>) {
    out.clear();
    for k in 0..poly.len() {
        let a = poly[k];
        let b = poly[(k + 1) % poly.len()];
        let (da, db) = (dot(n, a) - c, dot(n, b) - c);
        if da <= 0.0 {
            out.push(a);
        }
        if (da < 0.0 && db > 0.0) || (da > 0.0 && db < 0.0) {
            let t = da / (da - db);
            out.push([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]);
        }
    }
}

/// The polygon whose corners, each rounded with a fillet of `radius`, make the largest rounded
/// hole inside the convex polygon `poly`; `None` when no such hole fits. That rounded hole is the
/// polygon shrunk by `radius` and grown back by a disc of `radius`, so its straight sides are the
/// sides of `poly` that survive the shrinking; the sides that vanish are dropped, and the
/// surviving ones are extended until they meet. The sharp polygon can reach past `poly` where a
/// side was dropped, but the fillets stay inside it: every fillet fits, with no side to spare.
pub fn fit_rounding(mut poly: Vec<P>, radius: f64) -> Option<Vec<P>> {
    drop_degenerate(&mut poly);
    if poly.len() < 3 {
        return None;
    }
    if radius <= 0.0 {
        return Some(poly);
    }
    let sides = sides(&poly);
    let core = inset(&poly, radius)?;
    // A side survives when the shrunk polygon keeps a stretch of it, not just a point.
    let kept: Vec<(P, f64)> = sides
        .iter()
        .filter(|&&(n, c)| {
            let on: Vec<&P> = core.iter().filter(|&&q| (dot(n, q) - (c - radius)).abs() < 1e-7).collect();
            on.len() >= 2 && on.windows(2).any(|w| dist2(*w[0], *w[1]) > MIN_STRAIGHT * MIN_STRAIGHT)
        })
        .copied()
        .collect();
    if kept.len() < 3 {
        return None;
    }
    // Intersect the kept sides, starting from a square far larger than the polygon.
    let big = poly.iter().map(|p| p[0].abs().max(p[1].abs())).fold(0.0, f64::max) * 10.0 + 10.0;
    let mut out = vec![[-big, -big], [big, -big], [big, big], [-big, big]];
    let mut scratch = Vec::new();
    for (n, c) in kept {
        clip_into(&out, n, c, &mut scratch);
        std::mem::swap(&mut out, &mut scratch);
    }
    drop_degenerate(&mut out);
    (out.len() >= 3).then_some(out)
}

/// The sides of a counter-clockwise convex polygon as half-planes n·p <= c, n the outward unit normal.
fn sides(poly: &[P]) -> Vec<(P, f64)> {
    (0..poly.len())
        .map(|k| {
            let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
            let len = dist2(a, b).sqrt();
            let n = [(b[1] - a[1]) / len, (a[0] - b[0]) / len];
            (n, dot(n, a))
        })
        .collect()
}

/// The convex polygon shrunk by `d` on every side, or `None` when nothing is left.
pub fn inset(poly: &[P], d: f64) -> Option<Vec<P>> {
    let mut out = poly.to_vec();
    let mut scratch = Vec::new();
    for (n, c) in sides(poly) {
        clip_into(&out, n, c - d, &mut scratch);
        std::mem::swap(&mut out, &mut scratch);
        if out.len() < 3 {
            return None;
        }
    }
    (area(&out) > 1e-9).then_some(out)
}

/// Remove repeated points and points on a straight run, which a fillet can't round.
fn drop_degenerate(poly: &mut Vec<P>) {
    let mut k = 0;
    while poly.len() >= 3 && k < poly.len() {
        let next = (k + 1) % poly.len();
        if dist2(poly[k], poly[next]) < 1e-8 || half_turn_tan(poly, k).abs() < 5e-5 {
            poly.remove(k);
            k = 0;
        } else {
            k += 1;
        }
    }
}

/// How far the outline turns at corner `k` (radians, 0 for straight on, below π for a convex corner).
fn turn(poly: &[P], k: usize) -> f64 {
    let n = poly.len();
    let (a, v, b) = (poly[(k + n - 1) % n], poly[k], poly[(k + 1) % n]);
    let e1 = [v[0] - a[0], v[1] - a[1]];
    let e2 = [b[0] - v[0], b[1] - v[1]];
    (e1[0] * e2[1] - e1[1] * e2[0]).atan2(dot(e1, e2))
}

/// tan(φ/2) for the turn φ at corner `k`, without trigonometry: sin φ / (1 + cos φ).
fn half_turn_tan(poly: &[P], k: usize) -> f64 {
    let n = poly.len();
    let (a, v, b) = (poly[(k + n - 1) % n], poly[k], poly[(k + 1) % n]);
    let e1 = [v[0] - a[0], v[1] - a[1]];
    let e2 = [b[0] - v[0], b[1] - v[1]];
    let cross = e1[0] * e2[1] - e1[1] * e2[0];
    cross / (dist2(a, v).sqrt() * dist2(v, b).sqrt() + dot(e1, e2))
}

/// The area of the polygon once every corner has a fillet of `radius`: each fillet takes
/// r²·(tan(φ/2) − φ/2) off a corner that turns by φ.
pub fn rounded_area(poly: &[P], radius: f64) -> f64 {
    let lost: f64 = (0..poly.len()).map(|k| {
        let phi = turn(poly, k);
        radius * radius * ((phi / 2.0).tan() - phi / 2.0)
    }).sum();
    area(poly) - if radius > 0.0 { lost } else { 0.0 }
}

pub fn area(poly: &[P]) -> f64 {
    (0..poly.len())
        .map(|k| {
            let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum::<f64>()
        / 2.0
}

fn centroid(poly: &[P]) -> P {
    let (mut cx, mut cy, mut a2) = (0.0, 0.0, 0.0);
    for k in 0..poly.len() {
        let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
        let cross = a[0] * b[1] - b[0] * a[1];
        cx += (a[0] + b[0]) * cross;
        cy += (a[1] + b[1]) * cross;
        a2 += cross;
    }
    if a2.abs() < 1e-12 { poly[0] } else { [cx / (3.0 * a2), cy / (3.0 * a2)] }
}

fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn dist2(a: P, b: P) -> f64 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pattern() -> Pattern {
        Pattern { width: 100.0, height: 60.0, wall: 2.0, cells: 40, seed: 7, relax: 3, rounding: 1.5 }
    }

    #[test]
    fn same_seed_same_holes_and_walls_hold() {
        let p = pattern();
        let a = holes(&p);
        let b = holes(&p);
        assert_eq!(a.len(), b.len());
        assert!(a.len() > 30, "most cells should become holes, got {}", a.len());
        // Every hole lies inside the window, and any two holes are at least `wall` apart
        // (convex polygons: checked on their corner points against the other's edges).
        for h in &a {
            let core = inset(&h.points, p.rounding).unwrap();
            // Half a wall clear of the window's edge.
            let (x, y) = (50.0 - p.wall / 2.0 - p.rounding, 30.0 - p.wall / 2.0 - p.rounding);
            assert!(core.iter().all(|q| q[0].abs() <= x + 1e-6 && q[1].abs() <= y + 1e-6));
            assert!(area(&h.points) > 0.0, "counter-clockwise");
        }
        for (i, h) in a.iter().enumerate() {
            for g in &a[i + 1..] {
                // Rounded holes are their cores grown by the radius: cores 2r further apart.
                let (hc, gc) = (inset(&h.points, p.rounding).unwrap(), inset(&g.points, p.rounding).unwrap());
                for (x, y) in [(&hc, &gc), (&gc, &hc)] {
                    for q in x.iter() {
                        // A dropped side of under MIN_STRAIGHT can cost the wall a few hundredths of a mm.
                        assert!(distance_to_polygon(*q, y) >= p.wall + 2.0 * p.rounding - 0.05);
                    }
                }
            }
        }
    }

    #[test]
    fn every_corner_has_room_for_its_fillet() {
        let p = pattern();
        for h in holes(&p) {
            let n = h.points.len();
            for k in 0..n {
                let t = |i: usize| p.rounding * (turn(&h.points, i) / 2.0).tan();
                let len = dist2(h.points[k], h.points[(k + 1) % n]).sqrt();
                assert!(t(k) + t((k + 1) % n) <= len + 1e-6, "edge {k} of {:?}", h.points);
            }
        }
    }

    #[test]
    fn rounded_area_of_a_square_matches_the_formula() {
        // A 10 mm square with r = 2 corners loses (4 − π)·r² in all.
        let sq = vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        let expected = 100.0 - (4.0 - std::f64::consts::PI) * 4.0;
        assert!((rounded_area(&sq, 2.0) - expected).abs() < 1e-9);
    }

    #[test]
    fn grid_search_gives_the_same_cells_as_checking_every_seed() {
        // The last two are long strips: one row of many grid squares.
        for (w, h, n, seed) in [(90.0, 40.0, 1, 1), (90.0, 40.0, 2, 3), (90.0, 40.0, 17, 5), (90.0, 40.0, 150, 9), (1000.0, 4.0, 1, 2), (1000.0, 4.0, 200, 4)] {
            let seeds = scatter(w, h, n, seed);
            let fast = cells(&seeds, w, h, 2.0);
            // The window less half the gap all round.
            let (x, y) = (w / 2.0 - 1.0, h / 2.0 - 1.0);
            for (i, cell) in fast.iter().enumerate() {
                let mut slow = vec![[-x, -y], [x, -y], [x, y], [-x, y]];
                for (j, &o) in seeds.iter().enumerate() {
                    if j != i && slow.len() >= 3 {
                        let s = seeds[i];
                        let d = dist2(s, o).sqrt();
                        let nrm = [(o[0] - s[0]) / d, (o[1] - s[1]) / d];
                        slow = clip(&slow, nrm, dot(nrm, [(o[0] + s[0]) / 2.0, (o[1] + s[1]) / 2.0]) - 1.0);
                    }
                }
                if slow.len() < 3 {
                    slow.clear();
                }
                assert!((area(cell) - area(&slow)).abs() < 1e-9, "cell {i} of {n}");
            }
        }
    }

    fn distance_to_polygon(q: P, poly: &[P]) -> f64 {
        (0..poly.len())
            .map(|k| {
                let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
                let ab = [b[0] - a[0], b[1] - a[1]];
                let t = (dot([q[0] - a[0], q[1] - a[1]], ab) / dot(ab, ab)).clamp(0.0, 1.0);
                dist2(q, [a[0] + t * ab[0], a[1] + t * ab[1]]).sqrt()
            })
            .fold(f64::INFINITY, f64::min)
    }
}
