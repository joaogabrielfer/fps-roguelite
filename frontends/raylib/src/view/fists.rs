//! A weapon with a piece for each hand. They hit in turns, and the candle stands on the left one.
//! data/mounts.toml says which weapon that is: it has `left`.

use super::*;

/// How long a fist needs to come home, in seconds, and how long before it lands.
const HOME: f32 = 0.24;
const THROUGH: f32 = 0.045;

/// Where a fist is, seen from your eye or from its shoulder, and how it's turned: pitch, yaw, roll.
#[derive(Clone, Copy)]
pub(super) struct Fist {
    pub at: Vec3,
    pub turn: Vec3,
}
impl Fist {
    pub fn mat(&self) -> Mat4 {
        Mat4::from_rotation_translation(Quat::from_euler(EulerRot::YXZ, self.turn.y, self.turn.x, self.turn.z), self.at)
    }
    fn to(self, o: Fist, k: f32) -> Fist {
        Fist { at: self.at.lerp(o.at, k), turn: self.turn.lerp(o.turn, k) }
    }
    fn mirrored(self) -> Fist {
        Fist { at: self.at * Vec3::new(-1.0, 1.0, 1.0), turn: self.turn * Vec3::new(1.0, -1.0, -1.0) }
    }
}

/// When each of them last hit. Right, then left.
pub(super) struct Fists {
    seen: u32,
    age: [f32; 2],
    /// One is on its way: true for the one from below. Whoever is hit next was hit by it.
    out: Option<bool>,
}
impl Default for Fists {
    fn default() -> Fists {
        Fists { seen: 0, age: [9.0; 2], out: None }
    }
}

/// How far out a fist is, this long after it was thrown: back a little, all the way, and home again.
fn thrown(t: f32, windup: f32, pace: f32) -> f32 {
    let soft = |k: f32| k * k * (3.0 - 2.0 * k);
    let w = windup.max(0.02);
    if t < w {
        -0.22 * soft(t / w)
    } else if t < w + THROUGH {
        let k = (t - w) / THROUGH;
        -0.22 + 1.22 * (1.0 - (1.0 - k) * (1.0 - k))
    } else {
        1.0 - soft(((t - w - THROUGH - 0.03) / (HOME * pace)).clamp(0.0, 1.0))
    }
}

/// The same for a blow from below: down, up past your eyes, and home.
fn lifted(t: f32, windup: f32) -> (f32, f32) {
    let soft = |k: f32| k * k * (3.0 - 2.0 * k);
    let w = windup.max(0.02) + 0.03;
    let down = if t < w { soft(t / w) } else { 1.0 - ((t - w) / 0.05).min(1.0) };
    let up = if t < w { 0.0 } else if t < w + 0.08 { 1.0 - (1.0 - (t - w) / 0.08).powi(3) } else { 1.0 - soft(((t - w - 0.16) / 0.26).clamp(0.0, 1.0)) };
    (down, up)
}

impl View {
    /// Which hand it was, and how long ago.
    pub(super) fn fists(&mut self, sim: &Sim, dt: f32) {
        let (a, f) = (&sim.arms, &mut self.fists);
        f.age = f.age.map(|t| (t + dt).min(9.0));
        if a.fist != f.seen {
            f.seen = a.fist;
            // The first one is the right one.
            f.age[(a.fist + 1) as usize % 2] = a.since_attack;
        }
    }

    /// What you hear and feel of them. True if nobody else has to do anything about it.
    pub(super) fn fist_happens(&mut self, e: &Event, sim: &Sim, feel: &Feel, snd: &mut Sounds) -> bool {
        if !sim.weapon().is_some_and(|w| self.kit.pair(&w.model)) {
            return false;
        }
        match e {
            Event::Attack { second } => {
                self.fists.out = Some(*second);
                snd.play(if *second { "lift" } else { "fist" }, 1.0, 1.0);
                true
            }
            Event::Hit { at, .. } if sim.arms.since_attack.min(sim.arms.since_second) < 0.2 => {
                let Some(second) = self.fists.out.take() else { return false };
                snd.play(if second { "lifted" } else { "punch" }, 1.0, 1.0);
                self.freeze = self.freeze.max(feel.get("hit_stop", "sweet") / 1000.0);
                self.shake = self.shake.max(if second { 0.75 } else { 0.9 });
                self.rumble = (1.0, 0.12);
                if second {
                    self.kick += feel.get("recoil", "view") * 0.8;
                } else {
                    self.fov_extra += feel.get("perfect_sign", "kick") * 0.35;
                }
                for _ in 0..8 {
                    self.puff(*at, 6.0);
                    let b = self.bits.last_mut().unwrap();
                    (b.color, b.glow, b.size, b.left) = (hex("#ffd070"), true, b.size * 0.8, b.left * 0.5);
                }
                // The number and the blood are for everybody.
                false
            }
            _ => false,
        }
    }

    /// Both of them. `outside` is seen from your shoulders, otherwise it's from your eye.
    pub(super) fn fist_pose(&self, w: &sim::data::Weapon, a: &sim::weapon::Arms, held: Vec3, outside: bool) -> [Fist; 2] {
        // Up in front of you, with the backs of your hands turned out.
        let rest = Fist { at: held, turn: if outside { Vec3::new(0.55, 0.30, -0.25) } else { Vec3::new(0.36, 0.16, -0.16) } };
        let hit = if outside { Fist { at: Vec3::new(-0.26, 0.02, -0.98), turn: Vec3::new(0.0, 0.10, 0.0) } } else { Fist { at: Vec3::new(0.045, -0.095, -1.22), turn: Vec3::new(0.05, 0.10, 0.10) } };
        let pace = (w.attack.cooldown / 0.30).clamp(0.3, 1.0);
        let out = self.fists.age.map(|t| thrown(t, w.attack.windup, pace));
        let mut both = [0, 1].map(|i| {
            let (mine, other) = (out[i], out[1 - i]);
            let mut f = rest.to(hit, mine);
            if i == 1 {
                // Lower, or the flame would be where you aim.
                f.at += Vec3::new(0.075, -0.105, 0.0) * mine.max(0.0);
            }
            // It goes out in an arc, and the other one draws back to be next.
            f.at.x += (mine.clamp(0.0, 1.0) * PI).sin() * 0.05;
            f.at += Vec3::new(0.012, -0.020, 0.050) * other.max(0.0);
            f
        });
        // The right one from below.
        if a.since_second < 0.7 {
            let (down, up) = lifted(a.since_second, w.second.as_ref().map_or(0.05, |s| s.windup));
            let low = if outside { Fist { at: Vec3::new(-0.06, -0.62, -0.40), turn: Vec3::new(-0.5, 0.2, 0.9) } } else { Fist { at: Vec3::new(0.17, -0.46, -0.66), turn: Vec3::new(-0.35, 0.15, 0.9) } };
            let high = if outside { Fist { at: Vec3::new(-0.24, 0.52, -0.62), turn: Vec3::new(1.45, 0.1, 2.6) } } else { Fist { at: Vec3::new(0.07, 0.085, -0.92), turn: Vec3::new(1.20, 0.05, 2.5) } };
            both[0] = both[0].to(low, down).to(high, up);
            both[1].at += Vec3::new(0.0, -0.045, 0.03) * up;
        }
        [both[0], both[1].mirrored()]
    }

    /// How you show them: both in front of your chest, one over the other.
    pub(super) fn fists_shown() -> [Mat4; 2] {
        let one = |x: f32, y: f32, turn: Vec3| Mat4::from_translation(Vec3::new(x, y, -0.56)) * Fist { at: Vec3::ZERO, turn }.mat() * Mat4::from_scale(Vec3::splat(1.25));
        [one(0.20, 1.24, Vec3::new(0.62, 0.55, -0.35)), one(-0.20, 1.16, Vec3::new(0.62, -0.55, 0.35))]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fist_never_jumps() {
        for pace in [0.3, 0.6, 1.0] {
            let step = |t: f32| (thrown(t + 0.001, 0.05, pace) - thrown(t, 0.05, pace)).abs();
            assert!((0..900).all(|i| step(i as f32 * 0.001) < 0.06));
            assert!(thrown(0.0, 0.05, pace) == 0.0 && thrown(0.098, 0.05, pace) == 1.0 && thrown(0.5, 0.05, pace) == 0.0);
        }
        let step = |t: f32| { let (a, b) = (lifted(t, 0.06), lifted(t + 0.001, 0.06)); (a.0 - b.0).abs().max((a.1 - b.1).abs()) };
        assert!((0..900).all(|i| step(i as f32 * 0.001) < 0.06));
        assert!(lifted(0.7, 0.06) == (0.0, 0.0));
    }
}
