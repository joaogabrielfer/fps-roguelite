//! The Tailwhip going around you as you turn.

use super::*;

/// How long the air still shows where it went.
const STAYS: f32 = 0.22;
/// How quickly the tail follows your turn, in parts a second, and how far behind it can hang, in radians.
const FOLLOWS: f32 = 15.0;
const BEHIND: f32 = 1.1;
/// The least time between two swishes.
const SWISH: f32 = 0.24;

struct Sweep {
    from: f32,
    to: f32,
    range: f32,
    age: f32,
}

#[derive(Default)]
pub(super) struct Tails {
    sweeps: Vec<Sweep>,
    /// Where it lies while it's out: yaw and pitch, how far away its end is, and since when.
    out: Option<([f32; 2], f32, f32)>,
    /// How far it hangs behind you, to the left.
    lag: f32,
    quiet: f32,
}

impl Tails {
    /// It went from here to there. True if that needs a swish.
    pub(super) fn add(&mut self, from: f32, to: f32, range: f32) -> bool {
        self.sweeps.push(Sweep { from, to, range, age: 0.0 });
        let loud = self.quiet <= 0.0;
        if loud {
            self.quiet = SWISH;
        }
        loud
    }
    pub(super) fn animate(&mut self, sim: &Sim, dt: f32) {
        self.quiet -= dt;
        let p = &sim.player;
        let far = sim.arms.tail.as_ref().and_then(|t| t.def.as_ref()).map(|d| {
            let from = p.eye(&sim.data.movement);
            (d.range * 0.8).min((sim.solid.ray(from, p.look(), d.range).0 - 0.2).max(0.8))
        });
        self.out = far.map(|far| {
            let (mut at, was, since) = self.out.unwrap_or(([p.yaw, p.pitch], far, 0.0));
            let k = 1.0 - (-FOLLOWS * dt).exp();
            self.lag = sim::angle_diff(at[0], p.yaw).clamp(-BEHIND, BEHIND) * (1.0 - k);
            at = [p.yaw + self.lag, at[1] + (p.pitch - at[1]) * k];
            (at, was + (far - was) * k, since + dt)
        });
        for s in &mut self.sweeps {
            s.age += dt;
        }
        self.sweeps.retain(|s| s.age < STAYS);
    }
    pub(super) fn clear(&mut self) {
        *self = Tails::default();
    }
    /// Where the end of the tail is while it's out, and how far it bends to the right on its way there, up to 1.
    pub(super) fn end(&self, eye: Vec3) -> Option<(Vec3, f32)> {
        let ([yaw, pitch], far, since) = self.out?;
        // Lying still it flicks a little, like a cat's.
        let calm = 1.0 - (self.lag.abs() * 5.0).min(1.0);
        let flick = ((since * 2.3).sin() * 0.05 + (since * 5.9).sin().powi(5) * 0.03) * calm;
        let dir = look_dir(yaw + flick, pitch - 0.07 + (since * 1.7).sin() * 0.02 * calm);
        Some((eye + dir * far, (self.lag * 3.0).clamp(-1.0, 1.0) + flick * 4.0))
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
