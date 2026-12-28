//! The Loose Screw on the shotgun. It starts sunk into the lock, and every shot turns it out a bit. When it goes off in
//! your face it flies off the gun, another one drops into the hole, and three quick pulls screw it in.
//! Only the picture: the rules just count the turns.

use super::*;

/// Shots until it goes off, minus the one that does it.
const MOST: f32 = 7.0;
/// How far it comes out in all, along its own axis, and how far one turn of its thread takes it. In the weapon's size.
const TRAVEL: f32 = 0.106;
const THREAD: f32 = 0.0261;
/// A new one: when the old one is gone, when the new one lands in the hole, and when it is all the way in.
const GONE: f32 = 0.36;
const LANDS: f32 = 0.56;
const IN: f32 = 1.16;
/// From how high the new one drops, and the pulls it takes to get it in.
const HIGH: f32 = 0.42;
const PULLS: f32 = 3.0;
/// The last part of a reload, in seconds, screws it back in.
const RELOAD: f32 = 0.42;

pub(super) struct Screw {
    /// How many turns it is out, in the picture.
    out: f32,
    /// Seconds since it went off. Long ago means there is one in it.
    pub gone: f32,
    pulls: u32,
    closing: bool,
    say: Vec<(&'static str, f32, f32)>,
}

impl Default for Screw {
    fn default() -> Screw {
        Screw { out: 0.0, gone: 9.0, pulls: 0, closing: false, say: vec![] }
    }
}

/// How far in the new one is, 0 to 1: a few quick pulls, each fast and then slower.
fn pulled(t: f32) -> f32 {
    let q = ((t - LANDS) / (IN - LANDS)).clamp(0.0, 1.0) * PULLS;
    let k = ((q.fract() / 0.72).min(1.0) - 1.0).powi(3) + 1.0;
    ((q.floor() + if q < PULLS { k } else { 0.0 }) / PULLS).min(1.0)
}

impl Screw {
    /// It went off in your face.
    pub fn bursts(&mut self) {
        *self = Screw { gone: 0.0, out: MOST, ..Screw::default() };
        self.say.push(("pop", 0.9, 0.7));
    }

    pub fn step(&mut self, arms: &sim::weapon::Arms, dt: f32) {
        let was = self.gone;
        // Whoever shoots again already doesn't wait for it.
        let hurry = if self.gone < IN && arms.screw > 0 { 4.0 } else { 1.0 };
        self.gone = (self.gone + dt * hurry).min(9.0);
        if was < LANDS && self.gone >= LANDS {
            self.say.push(("clang", 0.35, 1.7));
        }
        let pull = if (LANDS..IN).contains(&self.gone) { ((self.gone - LANDS) / (IN - LANDS) * PULLS) as u32 + 1 } else { 0 };
        if pull > self.pulls {
            self.say.push(("spur_spin", 0.8, 0.95 + 0.14 * pull as f32));
        }
        self.pulls = pull;
        if was < IN && self.gone >= IN {
            self.say.push(("shut", 0.7, 1.25));
            self.out = 0.0;
        }
        let turns = arms.screw as f32;
        // A reload turns it back in, right at the end.
        let closing = arms.reloading > 0.0 && arms.reloading < RELOAD && turns > 0.0;
        if closing && !self.closing {
            self.say.push(("spur_spin", 0.8, 1.2));
        }
        self.closing = closing;
        let goal = if closing { turns * (arms.reloading / RELOAD).powi(2) } else { turns };
        self.out = ease(self.out, goal, 22.0, dt);
    }

    /// How loose it is, 0 to 1, for the rattling and the steam. An empty hole steams the most.
    pub fn loose(&self) -> f32 {
        if self.gone < LANDS {
            1.0
        } else if self.gone < IN {
            0.4 * (1.0 - pulled(self.gone))
        } else {
            self.out / MOST
        }
    }

    /// How hard the gun is jolted right now: when the new one lands, and with every pull.
    pub fn jolt(&self) -> f32 {
        if !(LANDS..IN + 0.2).contains(&self.gone) {
            return 0.0;
        }
        let t = (self.gone - LANDS) % ((IN - LANDS) / PULLS);
        (-t * 16.0).exp()
    }

    /// Where it is now, from the hole it belongs into: `at` and `turn` are how it stands there.
    pub fn sits(&self, at: Vec3, turn: Quat, time: f32) -> (Vec3, Quat) {
        let way = turn * Vec3::Y;
        // The thread really runs in the hole: this far up is this much of a turn.
        let out = |out: f32, more: f32| {
            let up = -TRAVEL * (1.0 - out);
            (at + way * (up + more), turn * Quat::from_rotation_y(-up / THREAD * TAU))
        };
        let t = self.gone;
        if t < GONE {
            // Off, up and past your ear, head over heels.
            let fly = way * (1.9 * t) + Vec3::new(-0.55 * t, 1.1 * t - 1.6 * t * t, 0.25 * t);
            return (at + fly, Quat::from_euler(EulerRot::XYZ, 15.0 * t, 5.0 * t, 8.0 * t) * turn);
        }
        if t < LANDS {
            let k = (t - GONE) / (LANDS - GONE);
            let (on, face) = out(1.0, HIGH * (1.0 - k * k));
            return (on, face * Quat::from_rotation_y((1.0 - k) * 9.0));
        }
        if t < IN {
            return out(1.0 - pulled(t), 0.0);
        }
        // The looser, the more it rattles in its hole.
        let loose = self.out / MOST;
        let (on, face) = out(loose, 0.0);
        let shake = (time * (36.0 + 70.0 * loose)).sin();
        (on + turn * Vec3::X * shake * 0.0045 * loose, face * Quat::from_rotation_z(shake * 0.05 * loose * loose))
    }

    pub fn sounds(&mut self, snd: &mut Sounds) {
        self.say.drain(..).for_each(|(name, loud, pitch)| snd.play(name, loud, pitch));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_comes_out_shot_by_shot_and_a_new_one_goes_all_the_way_in() {
        let data = sim::Data::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))).unwrap();
        let mut arms = sim::weapon::Arms::new("shotgun", &data);
        let mut s = Screw::default();
        let high = |s: &Screw| s.sits(Vec3::ZERO, Quat::IDENTITY, 0.0).0.y;
        let mut last = high(&s);
        assert!((last + TRAVEL).abs() < 0.001, "it doesn't start all the way in: {last}");
        for turn in 1..=7 {
            arms.screw = turn;
            (0..60).for_each(|_| s.step(&arms, 1.0 / 60.0));
            assert!(high(&s) > last + 0.010, "turn {turn}");
            last = high(&s);
        }
        assert!(last.abs() < 0.001, "the last turn nearly has it out: {last}");
        // It goes off. No jumps from one picture to the next once the new one is in the hole.
        arms.screw = 0;
        s.bursts();
        let mut before = None;
        while s.gone < IN + 0.4 {
            s.step(&arms, 1.0 / 120.0);
            if s.gone > GONE + 0.02 {
                let now = s.sits(Vec3::ZERO, Quat::IDENTITY, 0.0).0;
                assert!(before.is_none_or(|b: Vec3| b.distance(now) < 0.05), "it jumps at {}", s.gone);
                before = Some(now);
            }
        }
        assert!((high(&s) + TRAVEL).abs() < 0.001 && s.loose() < 0.01);
    }
}
