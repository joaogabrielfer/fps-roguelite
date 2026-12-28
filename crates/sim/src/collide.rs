//! Moving boxes against solid shapes made of planes, the way Quake does it.
//! Any convex shape works, so maps from an editor such as TrenchBroom can be loaded later.

use glam::Vec3;

/// How far from a surface a move stops, so rounding never leaves you inside it.
const SKIN: f32 = 0.004;

#[derive(Clone, Copy, Debug)]
pub struct Plane {
    pub n: Vec3,
    pub d: f32,
}

#[derive(Clone, Debug)]
pub struct Brush {
    pub planes: Vec<Plane>,
    /// The first `faces` planes are real sides. The rest only stop boxes catching on sharp corners.
    pub faces: usize,
    pub min: Vec3,
    pub max: Vec3,
    pub look: String,
    /// False for walls you can't see, at the edge of a map.
    pub visible: bool,
    pub id: String,
    /// Landing on it throws you this many metres up.
    pub bounce: f32,
    pub bell: bool,
    /// Which of the things that move it belongs to, counted from 1. 0 for what stays where it is. See [`Solid::moved`].
    pub rides: usize,
    /// How little your feet hold here, from 0 to 1.
    pub slick: f32,
    /// Wood that breaks when somebody heavy slams on it.
    pub weak: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    /// How much of the move happened, 0 to 1.
    pub t: f32,
    pub n: Vec3,
    pub brush: usize,
    /// The move began inside something.
    pub stuck: bool,
}

impl Brush {
    pub fn new(mut planes: Vec<Plane>, look: &str, id: &str) -> Option<Brush> {
        let faces = planes.len();
        let corners = corners(&planes);
        if corners.len() < 4 {
            return None;
        }
        let min = corners.iter().fold(Vec3::INFINITY, |a, &b| a.min(b));
        let max = corners.iter().fold(Vec3::NEG_INFINITY, |a, &b| a.max(b));
        for (n, d) in [
            (Vec3::X, max.x),
            (Vec3::Y, max.y),
            (Vec3::Z, max.z),
            (Vec3::NEG_X, -min.x),
            (Vec3::NEG_Y, -min.y),
            (Vec3::NEG_Z, -min.z),
        ] {
            if !planes.iter().any(|p| p.n.dot(n) > 0.9999) {
                planes.push(Plane { n, d });
            }
        }
        Some(Brush { planes, faces, min, max, look: look.into(), visible: look != "invisible", id: id.into(), bounce: 0.0, bell: false, rides: 0, slick: 0.0, weak: false })
    }

    /// The height of the top at a point seen from above, if there is one and it isn't too steep to stand on.
    pub fn top(&self, x: f32, z: f32) -> Option<f32> {
        let (mut top, mut low, mut n) = (f32::MAX, f32::MIN, 0.0);
        for p in &self.planes {
            let left = p.d - p.n.x * x - p.n.z * z;
            if p.n.y.abs() < 1e-4 {
                if left < 0.0 {
                    return None;
                }
            } else if p.n.y > 0.0 && left / p.n.y < top {
                (top, n) = (left / p.n.y, p.n.y);
            } else if p.n.y < 0.0 {
                low = low.max(left / p.n.y);
            }
        }
        (top > low && n > 0.6).then_some(top)
    }

    /// The outline of one side, counter-clockwise seen from outside.
    pub fn polygon(&self, face: usize) -> Vec<Vec3> {
        let f = self.planes[face];
        let mut pts: Vec<Vec3> =
            corners(&self.planes[..self.faces]).into_iter().filter(|p| (p.dot(f.n) - f.d).abs() < 0.002).collect();
        if pts.len() < 3 {
            return vec![];
        }
        let mid = pts.iter().sum::<Vec3>() / pts.len() as f32;
        let u = (pts[0] - mid).normalize_or_zero();
        let v = f.n.cross(u);
        pts.sort_by(|a, b| {
            let ang = |p: &Vec3| libm::atan2f((*p - mid).dot(v), (*p - mid).dot(u));
            ang(a).total_cmp(&ang(b))
        });
        pts
    }
}

/// Points where three planes meet and no other plane cuts them off.
fn corners(planes: &[Plane]) -> Vec<Vec3> {
    let mut out: Vec<Vec3> = vec![];
    for i in 0..planes.len() {
        for j in i + 1..planes.len() {
            for k in j + 1..planes.len() {
                let (a, b, c) = (planes[i], planes[j], planes[k]);
                let det = a.n.dot(b.n.cross(c.n));
                if det.abs() < 1e-5 {
                    continue;
                }
                let p = (b.n.cross(c.n) * a.d + c.n.cross(a.n) * b.d + a.n.cross(b.n) * c.d) / det;
                if planes.iter().all(|q| p.dot(q.n) <= q.d + 0.001) && !out.iter().any(|q| q.distance(p) < 0.001) {
                    out.push(p);
                }
            }
        }
    }
    out
}

/// How deep somebody may be in a wall to come out at its side.
const NEAR_SIDE: f32 = 0.7;

#[derive(Clone, Debug, Default)]
pub struct Solid {
    pub brushes: Vec<Brush>,
    /// How far everything that moves is from where the map has it. The first is number 1 of [`Brush::rides`].
    pub moved: Vec<Vec3>,
}

impl Solid {
    /// How far this one is from where the map has it.
    pub fn off(&self, b: &Brush) -> Vec3 {
        if b.rides == 0 { Vec3::ZERO } else { self.moved.get(b.rides - 1).copied().unwrap_or_default() }
    }
    /// Moves a box with half-size `half` from `from` by `delta`. `half` of zero is a ray.
    pub fn trace(&self, from: Vec3, delta: Vec3, half: Vec3) -> Hit {
        let still = from;
        let reach = half + Vec3::splat(0.05);
        let mut best = Hit { t: 1.0, n: Vec3::ZERO, brush: usize::MAX, stuck: false };
        for (i, b) in self.brushes.iter().enumerate() {
            let from = still - self.off(b);
            let to = from + delta;
            let (lo, hi) = (from.min(to) - reach, from.max(to) + reach);
            if b.min.cmpgt(hi).any() || b.max.cmplt(lo).any() {
                continue;
            }
            let (mut enter, mut leave) = (-1.0f32, 1.0f32);
            let mut n = Vec3::ZERO;
            let (mut starts_out, mut ends_out, mut missed) = (false, false, false);
            for p in &b.planes {
                let d = p.d + p.n.abs().dot(half);
                let d1 = from.dot(p.n) - d;
                let d2 = to.dot(p.n) - d;
                starts_out |= d1 > 0.0;
                ends_out |= d2 > 0.0;
                if d1 > 0.0 && (d2 >= SKIN || d2 >= d1) {
                    missed = true;
                    break;
                }
                if d1 <= 0.0 && d2 <= 0.0 {
                    continue;
                }
                if d1 > d2 {
                    let t = ((d1 - SKIN) / (d1 - d2)).max(0.0);
                    if t > enter {
                        enter = t;
                        n = p.n;
                    }
                } else {
                    leave = leave.min((d1 + SKIN) / (d1 - d2));
                }
            }
            if missed {
                continue;
            }
            if !starts_out {
                best.stuck = true;
                if !ends_out {
                    return Hit { t: 0.0, n: Vec3::Y, brush: i, stuck: true };
                }
                continue;
            }
            if enter < leave && enter > -1.0 && enter < best.t {
                best = Hit { t: enter, n, brush: i, stuck: best.stuck };
            }
        }
        best
    }

    /// Whether a box at `at` overlaps something, and what.
    pub fn inside(&self, at: Vec3, half: Vec3) -> Option<usize> {
        self.brushes.iter().position(|b| b.planes.iter().all(|p| (at - self.off(b)).dot(p.n) - p.d - p.n.abs().dot(half) < -0.001))
    }

    /// Out of whatever a box is in: the shortest way to a side, if it's near and free there. Otherwise a bit upwards, again and
    /// again. Only upwards took people over the roofs and down behind the houses, where nobody gets out.
    pub fn out(&self, at: Vec3, half: Vec3) -> Vec3 {
        let deep = |b: &Brush, p: &Plane, at: Vec3| p.d + p.n.abs().dot(half) - (at - self.off(b)).dot(p.n);
        // Every side of everything it is in, or nothing if it's free.
        let ways = |at: Vec3| -> Vec<Vec3> {
            let of = |b: &Brush| b.planes.iter().map(|p| (deep(b, p, at), p.n)).filter(|w| w.0 < NEAR_SIDE).map(|w| w.1 * (w.0 + 0.002)).collect::<Vec<_>>();
            self.brushes.iter().filter(|b| b.planes.iter().all(|p| deep(b, p, at) >= 0.0)).flat_map(of).collect()
        };
        let free = |at: Vec3| !self.brushes.iter().any(|b| b.planes.iter().all(|p| deep(b, p, at) >= 0.0));
        // In a corner it takes two: out of one wall, then out of the other.
        let one = ways(at);
        let two = one.iter().filter(|a| !free(at + **a)).flat_map(|a| ways(at + *a).into_iter().map(move |b| *a + b));
        let all = one.iter().copied().chain(two).filter(|w| free(at + *w));
        all.min_by(|a, b| a.length_squared().total_cmp(&b.length_squared())).map_or(at + Vec3::Y * 0.05, |w| at + w)
    }

    /// Distance to the first solid thing along `dir`, up to `max`.
    pub fn ray(&self, from: Vec3, dir: Vec3, max: f32) -> (f32, Option<Hit>) {
        let h = self.trace(from, dir * max, Vec3::ZERO);
        if h.t < 1.0 { (h.t * max, Some(h)) } else { (max, None) }
    }
}
