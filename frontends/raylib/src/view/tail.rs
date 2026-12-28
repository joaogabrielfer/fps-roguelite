//! The Tailwhip's cord sweeping around you as you turn.

use super::*;

/// How long a sweep stays on screen after it happened.
const STAYS: f32 = 0.30;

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
        if self.sweeps.len() > 24 {
            self.sweeps.remove(0);
        }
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

    /// The arch the tail passed through, drawn in the air at chest height.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw(&self, sim: &Sim, feet: Vec3, time: f32, eye: Vec3, _k: f32, loose: &mut Loose) {
        if self.sweeps.is_empty() {
            return;
        }
        let p = &sim.player;
        let at = feet;
        let y = at.y + sim.data.movement.body.eye - 0.32 + if p.low { sim.data.movement.body.slide_eye - sim.data.movement.body.eye } else { 0.0 };
        for s in &self.sweeps {
            let left = 1.0 - s.age / STAYS;
            let delta = sim::angle_diff(s.to, s.from);
            if delta.abs() < 0.01 {
                continue;
            }
            let steps = ((delta.abs() / 0.08).ceil() as usize).clamp(2, 28);
            let far = s.range * 0.72;
            let mut last = Vec3::new(at.x, y, at.z) + look_dir(s.from, 0.0) * far;
            for i in 1..=steps {
                let t = i as f32 / steps as f32;
                let yaw = s.from + delta * t;
                let now = Vec3::new(at.x, y, at.z) + look_dir(yaw, 0.0) * far;
                let f = left * (0.35 + 0.65 * t);
                loose.thread(last, now, 0.035 + 0.05 * t, eye, hex("#e2a85a"), f * 0.8);
                loose.thread(last - Vec3::Y * 0.035, now - Vec3::Y * 0.035, 0.018, eye, hex("#7a3a24"), f * 0.55);
                last = now;
            }
            loose.orb(last, 0.09 * (0.4 + 0.6 * left), time * 8.0, hex("#ffd070"), Paint::Glow);
        }
    }
}
