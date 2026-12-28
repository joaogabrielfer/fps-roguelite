//! Your body, bent at the hips and the knees. It's made in one piece, so standing it can't do more than lean. Here every
//! corner of it follows a line through the middle of each leg, and the robe hangs between the two.

use super::{Model, Palette, material};
use crate::gfx::{Mat4, Mesh, Shape};
use glam::{Quat, Vec3};

/// From here on up it doesn't bend, and half of it is a knee.
const HIP: f32 = 0.95;
const STEPS: usize = 24;

/// Angles are radians. 0 is straight, more brings the chest back or the leg forward.
#[derive(Clone, Copy)]
pub struct Bend {
    /// Where the hips are.
    pub hips: (f32, f32),
    pub chest: f32,
    /// Thigh and shin, left and right.
    pub legs: [(f32, f32); 2],
    /// Nothing goes below the ground.
    flat: bool,
}

pub const STANDS: Bend = Bend { hips: (HIP, 0.0), chest: 0.0, legs: [(0.0, 0.0); 2], flat: false };
/// One leg first, the other one under you, and you lean back.
pub const SLIDES: Bend = Bend { hips: (0.24, 0.10), chest: 0.62, legs: [(1.98, 0.42), (1.38, 1.50)], flat: true };
pub const KNEELS: Bend = Bend { hips: (0.52, 0.05), chest: -0.34, legs: [(0.16, -1.42), (-0.02, -1.50)], flat: true };
/// On your back, one knee still up.
pub const LIES: Bend = Bend { hips: (0.20, 0.0), chest: 1.50, legs: [(2.02, 0.86), (1.42, 1.60)], flat: true };

/// Both feet at once, in the air: first the knees at your chest, then everything stretched out behind the kick.
pub const TUCKS: Bend = Bend { hips: (1.02, 0.10), chest: 0.34, legs: [(2.18, 0.42), (2.06, 0.30)], flat: false };
pub const KICKS: Bend = Bend { hips: (1.10, -0.22), chest: 1.02, legs: [(1.70, 1.62), (1.58, 1.50)], flat: false };
/// On your hands: hips high, chest down, legs up and bent a little.
pub const HANDS: Bend = Bend { hips: (0.94, 0.0), chest: -3.02, legs: [(-3.12, -2.62), (-3.00, -2.38)], flat: false };

fn soft(a: f32, b: f32, x: f32) -> f32 {
    let q = ((x - a) / (b - a)).clamp(0.0, 1.0);
    q * q * (3.0 - 2.0 * q)
}

impl Bend {
    /// Somewhere between two of them.
    pub fn to(self, b: Bend, k: f32) -> Bend {
        let m = |a: f32, b: f32| a + (b - a) * k;
        let leg = |i: usize| (m(self.legs[i].0, b.legs[i].0), m(self.legs[i].1, b.legs[i].1));
        Bend { hips: (m(self.hips.0, b.hips.0), m(self.hips.1, b.hips.1)), chest: m(self.chest, b.chest), legs: [leg(0), leg(1)], flat: b.flat && k > 0.0 }
    }
    /// Where everything above the hips goes: the chest, the arms, the head and the belt.
    pub fn top(&self) -> Mat4 {
        Mat4::from_translation(Vec3::new(0.0, self.hips.0, self.hips.1)) * Mat4::from_rotation_x(self.chest) * Mat4::from_translation(Vec3::NEG_Y * HIP)
    }
    /// The middle of a leg at every step from the hip to the foot, and how it's turned there.
    fn line(&self, (thigh, shin): (f32, f32)) -> [(Vec3, f32); STEPS + 1] {
        let mut out = [(Vec3::new(0.0, self.hips.0, self.hips.1), self.chest); STEPS + 1];
        for i in 1..=STEPS {
            let t = i as f32 / STEPS as f32;
            let a = self.chest + (thigh - self.chest) * soft(0.0, 0.30, t) + (shin - thigh) * soft(0.40, 0.66, t);
            out[i] = (out[i - 1].0 + Quat::from_rotation_x(a) * Vec3::NEG_Y * (HIP / STEPS as f32), a);
        }
        out
    }
    /// Where a corner of the straight body goes, and which way it looks then. `flap` moves the hem.
    fn put(&self, lines: &[[(Vec3, f32); STEPS + 1]; 2], p: Vec3, n: Vec3, flap: f32) -> (Vec3, Vec3) {
        if p.y >= HIP {
            let m = self.top();
            return (m.transform_point3(p), m.transform_vector3(n));
        }
        let t = ((HIP - p.y) / HIP).clamp(0.0, 1.0) * STEPS as f32;
        let i = (t as usize).min(STEPS - 1);
        // The hem is above and below the leg, not at the end of it: closer to it the further down.
        let thin = 1.0 - 0.35 * soft(0.3, 1.0, t / STEPS as f32) * (self.legs[1].0.abs().min(1.0));
        let one = |l: &[(Vec3, f32); STEPS + 1]| {
            let (a, b) = (l[i], l[i + 1]);
            let (at, turn) = (a.0.lerp(b.0, t - i as f32), Quat::from_rotation_x(a.1 + (b.1 - a.1) * (t - i as f32)));
            (at + turn * Vec3::new(p.x, 0.0, p.z * thin), turn * n)
        };
        let (l, r) = (one(&lines[0]), one(&lines[1]));
        let k = soft(-0.13, 0.13, p.x);
        let (mut at, n) = (l.0.lerp(r.0, k), l.1.lerp(r.1, k).normalize_or(Vec3::Y));
        let low = t / STEPS as f32;
        at += Vec3::new((p.x * 9.0 + flap).sin(), ((p.x + p.z) * 11.0 + flap * 1.7).sin().max(-0.2), (p.z * 8.0 + flap).cos()) * 0.055 * low * low * (flap != 0.0) as u8 as f32;
        if self.flat {
            // Pressed on the ground instead of into it, and still in the same order.
            at.y = if at.y < 0.05 { 0.05 / (1.0 + (0.05 - at.y) * 6.0) } else { at.y };
        }
        (at, n)
    }
}

/// The body in this shape.
pub fn body(m: &Model, p: &Palette, b: Bend, flap: f32) -> Mesh {
    let looks: Vec<_> = m.materials.iter().map(|n| material(n, p)).collect();
    let lines = [b.line(b.legs[0]), b.line(b.legs[1])];
    let mut s = Shape::default();
    for (at, n, open, k) in &m.corners {
        let (at, n) = b.put(&lines, *at, *n, flap);
        s.corner_of_model(at, n, looks[*k].0, *open, looks[*k].1);
    }
    s.build()
}

/// From standing to something else, in as many pictures as a movement needs, and the last one a few times with the robe
/// in the wind.
pub struct Moves {
    from: Bend,
    to: Bend,
    start: Mesh,
    all: Vec<Mesh>,
    winds: Vec<Mesh>,
}
impl Moves {
    pub fn new(m: &Model, p: &Palette, to: Bend, steps: usize, winds: usize) -> Moves {
        Moves::between(m, p, STANDS, to, steps, winds)
    }
    pub fn between(m: &Model, p: &Palette, from: Bend, to: Bend, steps: usize, winds: usize) -> Moves {
        Moves {
            from,
            to,
            start: body(m, p, from, 0.0),
            all: (1..=steps).map(|i| body(m, p, from.to(to, i as f32 / steps as f32), 0.0)).collect(),
            winds: (0..winds).map(|i| body(m, p, to, 1.0 + i as f32 * 2.1)).collect(),
        }
    }
    /// None while it hasn't begun. `beat` picks the wind.
    pub fn at(&self, k: f32, beat: usize) -> Option<(&Mesh, Bend)> {
        let n = self.all.len();
        let i = (k * n as f32).round() as usize;
        if i == 0 {
            return None;
        }
        let mesh = if i >= n && !self.winds.is_empty() { &self.winds[beat % self.winds.len()] } else { &self.all[i.min(n) - 1] };
        Some((mesh, self.from.to(self.to, i.min(n) as f32 / n as f32)))
    }
    /// The nearest picture even at the start, for a move that comes straight out of another pose.
    pub fn nearest(&self, k: f32, beat: usize) -> Option<(&Mesh, Bend)> {
        let n = self.all.len();
        let i = (k.clamp(0.0, 1.0) * n as f32).round() as usize;
        if i == 0 {
            return Some((&self.start, self.from));
        }
        let mesh = if i >= n && !self.winds.is_empty() { &self.winds[beat % self.winds.len()] } else { &self.all[i.min(n) - 1] };
        Some((mesh, self.from.to(self.to, i.min(n) as f32 / n as f32)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standing_changes_nothing_and_legs_keep_their_length() {
        let lines = [STANDS.line(STANDS.legs[0]), STANDS.line(STANDS.legs[1])];
        for p in [Vec3::new(0.2, 0.1, -0.1), Vec3::new(-0.2, 0.5, 0.1), Vec3::new(0.0, 1.3, 0.1)] {
            assert!(STANDS.put(&lines, p, Vec3::X, 0.0).0.distance(p) < 1e-3);
        }
        for b in [SLIDES, KNEELS, LIES] {
            for leg in b.legs {
                let l = b.line(leg);
                let long: f32 = l.windows(2).map(|w| w[0].0.distance(w[1].0)).sum();
                assert!((long - HIP).abs() < 1e-3);
                // The feet are close to the ground, not deep in it and not in the air.
                assert!((-0.20..0.30).contains(&l[STEPS].0.y), "{}", l[STEPS].0.y);
            }
            // And nothing you see is in it.
            let lines = [b.line(b.legs[0]), b.line(b.legs[1])];
            for i in 0..400 {
                let p = Vec3::new((i % 9) as f32 * 0.1 - 0.4, (i / 9) as f32 * 0.021, ((i * 7) % 9) as f32 * 0.08 - 0.32);
                assert!(b.put(&lines, p, Vec3::X, 0.0).0.y > 0.0);
            }
        }
    }
}
