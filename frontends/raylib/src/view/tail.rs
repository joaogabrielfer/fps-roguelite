//! The Tailwhip going around you as you turn.

use super::*;

/// How long the air still shows where it went.
const STAYS: f32 = 0.22;
/// The tail hangs this far behind your turn, in seconds.
const BEHIND: f32 = 0.05;

struct Sweep {
    from: f32,
    to: f32,
    range: f32,
    age: f32,
}

#[derive(Default)]
pub(super) struct Tails {
    sweeps: Vec<Sweep>,
}

impl Tails {
    pub(super) fn add(&mut self, from: f32, to: f32, range: f32) {
        self.sweeps.push(Sweep { from, to, range, age: 0.0 });
    }
    pub(super) fn animate(&mut self, dt: f32) {
        for s in &mut self.sweeps {
            s.age += dt;
        }
        self.sweeps.retain(|s| s.age < STAYS);
    }
    pub(super) fn clear(&mut self) {
        self.sweeps.clear();
    }
    /// It isn't going around right now.
    pub(super) fn is_calm(&self) -> bool {
        self.end(Vec3::ZERO).is_none()
    }
    /// Where the end of the tail is, and which way it goes: 1 to the left, -1 to the right.
    pub(super) fn end(&self, eye: Vec3) -> Option<(Vec3, f32)> {
        self.sweeps.last().filter(|s| s.age < 0.12)?;
        let s = self.sweeps.iter().find(|s| s.age <= BEHIND + 0.12 * 0.5)?;
        Some((eye + look_dir(s.to, -0.05) * s.range * 0.8, sim::angle_diff(s.to, s.from).signum()))
    }

    /// A torn stripe in the air where the tail went.
    pub(super) fn draw(&self, eye: Vec3, l: &mut Loose) {
        for s in &self.sweeps {
            let left = (1.0 - s.age / STAYS).powi(2);
            let turn = sim::angle_diff(s.to, s.from);
            let steps = (turn.abs() / 0.10).ceil().max(1.0) as usize;
            for (k, far, wide) in [(0.0, 0.80, 0.34), (0.4, 0.70, 0.12), (0.7, 0.60, 0.06)] {
                let at = |i: usize| eye + look_dir(s.from + turn * i as f32 / steps as f32, -0.05 - 0.02 * k) * s.range * far;
                for i in 0..steps {
                    l.thread(at(i), at(i + 1), wide, eye, hex(if k == 0.0 { "#8fb27a" } else { "#e0b040" }), left * (0.42 - 0.2 * k));
                }
            }
        }
    }
}
