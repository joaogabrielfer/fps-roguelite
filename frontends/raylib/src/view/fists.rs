//! A weapon with a piece for each hand. They hit in turns, and the candle stands on the left one.
//! data/mounts.toml says which weapon that is: it has `left`.

use super::*;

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

/// The blows there are, and the one from below.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Blow {
    Right,
    Left,
    Hook,
    Smash,
    Clap,
    Lift,
    Launch,
}
impl Blow {
    fn of(w: &sim::data::Weapon, a: &sim::weapon::Arms, clap: bool) -> Blow {
        match w.row.get(a.blow).map(|b| b.how.as_str()) {
            Some("left") => Blow::Left,
            Some("hook") if clap => Blow::Clap,
            Some("hook") => Blow::Hook,
            Some("smash") => Blow::Smash,
            None if a.fist % 2 == 0 => Blow::Left,
            _ => Blow::Right,
        }
    }
    /// Seconds until it lands.
    fn lands(self, w: &sim::data::Weapon) -> f32 {
        let how = match self {
            Blow::Lift => return w.second.as_ref().map_or(0.09, |s| s.windup).max(0.03),
            Blow::Launch => return w.acts.get("launch").map_or(0.07, |a| a.windup).max(0.03),
            Blow::Right => "right",
            Blow::Left => "left",
            Blow::Hook => "hook",
            Blow::Smash => "smash",
            Blow::Clap => return w.acts.get("clap").map_or(0.13, |a| a.windup).max(0.03),
        };
        w.row.iter().position(|b| b.how == how).map_or(w.attack.windup, |i| w.blow(i).windup).max(0.03)
    }
    /// How hard it feels, 1 is a straight one.
    fn hard(self) -> f32 {
        match self {
            Blow::Right | Blow::Left => 1.0,
            Blow::Hook => 1.35,
            Blow::Clap => 1.3,
            Blow::Lift => 1.5,
            Blow::Launch => 1.8,
            Blow::Smash => 2.4,
        }
    }
}

/// How it gets from one place to the next: slow at both ends, faster and faster, or slower and slower.
#[derive(Clone, Copy)]
enum Goes {
    Soft,
    Faster,
    Slower,
}
/// Where something is after `t` seconds, on its way through these places.
fn along<T: Copy>(t: f32, from: T, keys: &[(f32, T, Goes)], mix: impl Fn(T, T, f32) -> T) -> T {
    let (mut at, mut start) = (from, 0.0);
    for &(end, to, goes) in keys {
        if t < end {
            let k = ((t - start) / (end - start).max(0.001)).clamp(0.0, 1.0);
            let k = match goes {
                Goes::Soft => soft(k),
                Goes::Faster => k * k,
                Goes::Slower => 1.0 - (1.0 - k) * (1.0 - k),
            };
            return mix(at, to, k);
        }
        (at, start) = (to, end);
    }
    at
}
fn soft(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}
fn fist(x: f32, y: f32, z: f32, pitch: f32, yaw: f32, roll: f32) -> Fist {
    Fist { at: Vec3::new(x, y, z), turn: Vec3::new(pitch, yaw, roll) }
}

/// Both hands during a blow, right and left, each as if it was the right one. `w` is when it lands.
fn both(blow: Blow, t: f32, w: f32, rest: Fist, outside: bool) -> [Fist; 2] {
    use Goes::*;
    let off = |x: f32, y: f32, z: f32| Fist { at: rest.at + Vec3::new(x, y, z), ..rest };
    let go = |keys: &[(f32, Fist, Goes)]| along(t, rest, keys, Fist::to);
    // The one that waits comes up in front of you, and gives way when the other lands.
    let guard = |home: f32| go(&[(w, off(-0.03, 0.025, 0.07), Soft), (home, rest, Soft)]);
    match blow {
        Blow::Right | Blow::Left => {
            let left = blow == Blow::Left;
            let hit = match (outside, left) {
                (true, _) => fist(-0.26, 0.02, -1.00, 0.0, 0.10, 0.4),
                (false, false) => fist(0.030, -0.095, -1.24, 0.04, 0.10, 0.45),
                // Lower, or the flame would be where you aim.
                (false, true) => fist(0.110, -0.200, -1.16, 0.06, 0.12, 0.05),
            };
            let deep = Fist { at: hit.at + Vec3::new(-0.012, 0.006, -0.05), ..hit };
            let mine = go(&[(w * 0.45, Fist { at: rest.at + Vec3::new(0.05, -0.015, 0.15), turn: rest.turn + Vec3::new(0.10, -0.10, 0.0) }, Slower), (w, hit, Faster), (w + 0.07, deep, Slower), (w + 0.33, rest, Soft)]);
            let other = guard(w + 0.30);
            if left { [other, mine] } else { [mine, other] }
        }
        Blow::Hook => {
            // Far out to the side, through the middle, and past it.
            let mine = if outside {
                go(&[(w * 0.55, fist(0.42, 0.06, -0.42, 0.0, -0.75, 0.2), Slower), (w, fist(-0.16, 0.05, -0.92, 0.0, 0.75, 0.3), Faster), (w + 0.07, fist(-0.50, 0.02, -0.66, 0.0, 1.55, 0.3), Slower), (w + 0.13, fist(-0.48, 0.0, -0.62, 0.0, 1.5, 0.3), Soft), (w + 0.40, rest, Soft)])
            } else {
                go(&[(w * 0.55, fist(0.60, -0.10, -0.72, 0.05, -0.35, 0.1), Slower), (w, fist(0.10, -0.055, -1.05, 0.0, 0.95, 0.15), Faster), (w + 0.07, fist(-0.30, -0.075, -0.92, -0.05, 1.45, 0.2), Slower), (w + 0.13, fist(-0.31, -0.10, -0.90, -0.05, 1.45, 0.2), Soft), (w + 0.42, rest, Soft)])
            };
            [mine, go(&[(w, off(0.10, -0.06, 0.10), Soft), (w + 0.12, off(0.10, -0.06, 0.10), Soft), (w + 0.36, rest, Soft)])]
        }
        Blow::Smash => {
            let (up, hit, deep) = if outside {
                (fist(-0.20, 0.62, -0.10, 1.9, 0.12, 0.0), fist(-0.22, -0.10, -0.86, -0.45, 0.12, 0.0), fist(-0.22, -0.34, -0.74, -0.85, 0.12, 0.0))
            } else {
                (fist(0.125, 0.20, -0.74, 1.15, 0.10, 0.10), fist(0.105, -0.155, -1.10, -0.22, 0.12, 0.10), fist(0.110, -0.30, -1.00, -0.50, 0.12, 0.10))
            };
            let one = go(&[(w * 0.62, up, Slower), (w * 0.74, up, Soft), (w, hit, Faster), (w + 0.05, deep, Slower), (w + 0.19, deep, Soft), (w + 0.50, rest, Soft)]);
            [one, one]
        }
        Blow::Clap => {
            // Both fists come in from the sides and strike palm to palm in front of you.
            let open = if outside {
                fist(-0.42, 0.04, -0.50, 0.05, 0.35, 0.25)
            } else {
                Fist { at: rest.at + Vec3::new(0.16, -0.03, -0.06), turn: rest.turn + Vec3::new(0.04, -0.18, 0.32) }
            };
            let hit = if outside {
                fist(-0.10, 0.02, -0.93, 0.03, 0.05, 0.92)
            } else {
                fist(0.030, -0.105, -1.08, 0.04, 0.10, 1.02)
            };
            let deep = Fist { at: hit.at + Vec3::new(-0.022, 0.006, -0.018), ..hit };
            let one = go(&[(w * 0.55, open, Slower), (w, hit, Faster), (w + 0.07, deep, Soft), (w + 0.16, hit, Soft), (w + 0.50, rest, Soft)]);
            [one, one]
        }
        Blow::Lift => {
            // From your right hip and up, on the right all the way. The palm turns to you while it rises, as it does when you
            // really do this: the thumb ends up on the outside. The other way round it looks like somebody's left arm.
            let mine = if outside {
                go(&[(w * 0.6, fist(0.02, -0.58, -0.20, -0.2, 0.1, -1.3), Slower), (w, fist(-0.10, -0.10, -0.74, 0.7, 0.05, LIFT_ROLL), Faster), (w + 0.07, fist(-0.10, 0.62, -0.50, 1.55, 0.0, LIFT_ROLL), Slower), (w + 0.20, fist(-0.10, 0.60, -0.48, 1.55, 0.0, LIFT_ROLL), Soft), (w + 0.46, rest, Soft)])
            } else {
                go(&[(w * 0.6, fist(0.30, -0.50, -0.74, 0.20, 0.12, -1.5), Slower), (w, fist(0.20, -0.17, -1.00, 0.80, 0.10, LIFT_ROLL), Faster), (w + 0.07, fist(0.135, 0.085, -0.96, 1.22, 0.10, LIFT_ROLL), Slower), (w + 0.20, fist(0.135, 0.075, -0.96, 1.22, 0.10, LIFT_ROLL), Soft), (w + 0.46, rest, Soft)])
            };
            [mine, go(&[(w, off(0.05, -0.05, 0.06), Soft), (w + 0.2, off(0.05, -0.05, 0.06), Soft), (w + 0.42, rest, Soft)])]
        }
        Blow::Launch => {
            // One arm shoots straight ahead and drags the rest of you behind it.
            let hit = if outside {
                fist(-0.10, 0.0, -0.96, 0.02, 0.42, 0.2)
            } else {
                fist(0.045, -0.115, -1.20, 0.03, 0.10, 0.42)
            };
            let deep = Fist { at: hit.at + Vec3::new(0.0, 0.004, -0.06), ..hit };
            let mine = go(&[(w * 0.45, Fist { at: rest.at + Vec3::new(0.06, -0.02, 0.16), turn: rest.turn + Vec3::new(0.12, -0.10, 0.0) }, Slower), (w, hit, Faster), (w + 0.08, deep, Slower), (w + 0.34, rest, Soft)]);
            [mine, go(&[(w, off(0.08, -0.04, 0.06), Soft), (w + 0.22, off(0.08, -0.04, 0.06), Soft), (w + 0.44, rest, Soft)])]
        }
    }
}
/// How far the fist turns in a lift: nearly all the way round, so you see the fingers and the thumb.
const LIFT_ROLL: f32 = -2.55;

/// Where your head goes with it: up, to the left, and tipped, in degrees.
fn head(blow: Blow, t: f32, w: f32) -> Vec3 {
    use Goes::*;
    let v = Vec3::new;
    let (back, hit, home) = match blow {
        Blow::Right => (v(0.0, -0.7, 0.5), v(0.5, 1.3, -1.5), 0.26),
        Blow::Left => (v(0.0, 0.7, -0.5), v(0.5, -1.3, 1.5), 0.26),
        Blow::Hook => (v(0.2, -2.0, 1.6), v(-0.3, 3.2, -3.4), 0.34),
        Blow::Smash => (v(3.4, 0.0, 0.0), v(-5.0, 0.0, 0.0), 0.44),
        Blow::Clap => (v(-0.2, 0.0, 0.0), v(1.2, 0.0, 0.0), 0.34),
        Blow::Lift => (v(-2.6, -0.5, 0.6), v(4.2, 0.6, -1.2), 0.40),
        Blow::Launch => (v(0.6, 0.2, 0.0), v(-1.4, -0.3, 0.0), 0.36),
    };
    along(t, Vec3::ZERO, &[(w * 0.7, back, Slower), (w + 0.035, hit, Faster), (w + 0.09, hit * 0.9, Soft), (w + 0.09 + home, Vec3::ZERO, Soft)], Vec3::lerp)
}

/// The blow that is going on, and the one before it, each with its age.
pub(super) struct Fists {
    seen: (u32, f32),
    now: (Blow, f32),
    was: (Blow, f32),
    /// One is on its way. Whoever is hit next was hit by it.
    out: Option<Blow>,
    /// It landed: seconds since then.
    hit: f32,
    /// How much faster One-Two makes the blows right now.
    pace: f32,
    /// Seconds since the dead arms copied a blow.
    pub(super) copy: f32,
}
impl Default for Fists {
    fn default() -> Fists {
        Fists { seen: (0, 9.0), now: (Blow::Right, 9.0), was: (Blow::Right, 9.0), out: None, hit: 9.0, pace: 1.0, copy: 9.0 }
    }
}
/// The hands need this long to leave what they did before.
const LEAVES: f32 = 0.05;

impl View {
    /// Which blow it is, and for how long.
    pub(super) fn fists(&mut self, sim: &Sim, dt: f32) {
        let Some(w) = sim.weapon() else { return };
        let (a, f) = (&sim.arms, &mut self.fists);
        for t in [&mut f.now.1, &mut f.was.1, &mut f.hit, &mut f.copy] {
            *t = (*t + dt).min(9.0);
        }
        f.pace = a.quick.clamp(0.25, 4.0);
        let clap = sim.run.as_ref().is_some_and(|r| r.part("clap"));
        let new = if a.fist != f.seen.0 {
            Some((Blow::of(w, a, clap), a.since_attack))
        } else if a.since_second < f.seen.1 {
            Some((if a.launch { Blow::Launch } else { Blow::Lift }, a.since_second))
        } else {
            None
        };
        f.seen = (a.fist, a.since_second);
        if let Some(new) = new {
            (f.was, f.now) = (f.now, new);
        }
    }

    /// Seconds until a blow lands, at the pace it is being thrown.
    fn lands(&self, w: &sim::data::Weapon, b: Blow) -> f32 {
        b.lands(w) / self.fists.pace.max(0.1)
    }

    /// Where your head goes with a blow, in degrees.
    pub(super) fn fist_head(&self, sim: &Sim, feel: &Feel) -> Vec3 {
        let Some(w) = sim.weapon().filter(|w| self.kit.pair(&w.model)) else { return Vec3::ZERO };
        let one = |(b, t): (Blow, f32)| head(b, t, self.lands(w, b));
        one(self.fists.was).lerp(one(self.fists.now), soft(self.fists.now.1 / LEAVES)) * feel.get("recoil", "view") / 2.2
    }

    /// What you hear and feel of them. True if nobody else has to do anything about it.
    pub(super) fn fist_happens(&mut self, e: &Event, sim: &Sim, feel: &Feel, snd: &mut Sounds) -> bool {
        let Some(w) = sim.weapon().filter(|w| self.kit.pair(&w.model)) else { return false };
        let clap = sim.run.as_ref().is_some_and(|r| r.part("clap"));
        let one_two = sim.run.as_ref().is_some_and(|r| r.part("one_two"));
        match e {
            Event::CopyHands { .. } => {
                self.fists.copy = 0.0;
                snd.play("punch", 0.62, 1.18);
                true
            }
            Event::Attack { second } => {
                let blow = if *second { if sim.arms.launch { Blow::Launch } else { Blow::Lift } } else { Blow::of(w, &sim.arms, clap) };
                self.fists.out = Some(blow);
                match blow {
                    Blow::Lift => snd.play("lift", 1.0, 1.0),
                    Blow::Launch => snd.play("heavy", 1.0, 0.82),
                    Blow::Smash => snd.play("lift", 0.9, 0.72),
                    Blow::Clap => snd.play("swing", 0.85, 1.3),
                    Blow::Hook => snd.play("fist", 1.0, 0.80),
                    _ => snd.play("fist", 1.0, 1.0),
                }
                true
            }
            Event::Hit { at, .. } if sim.arms.since_attack.min(sim.arms.since_second) < 0.35 => {
                let Some(blow) = self.fists.out.take() else { return false };
                let k = blow.hard();
                match blow {
                    Blow::Lift => snd.play("lifted", 1.0, 1.0),
                    Blow::Launch => snd.play("smash", 1.0, 0.82),
                    Blow::Smash => snd.play("smash", 1.0, 1.0),
                    Blow::Clap => snd.play("clang", 1.0, 1.2),
                    Blow::Hook => snd.play("punch", 1.0, 0.88),
                    _ => snd.play("punch", 1.0, 1.0),
                }
                if one_two {
                    let pitch = 0.94 + 0.055 * sim.arms.two.min(10) as f32;
                    snd.play("drum", 0.72, pitch);
                }
                self.fists.hit = 0.0;
                // Everything holds still while the fist is in there.
                self.freeze = self.freeze.max(feel.get("hit_stop", "kill") / 1000.0 * (0.55 + 0.55 * k));
                self.shake = self.shake.max(0.6 + 0.45 * k);
                self.rumble = ((0.6 + 0.2 * k).min(1.0), 0.08 + 0.05 * k);
                self.fov_extra += feel.get("perfect_sign", "kick") * if blow == Blow::Smash { -0.7 } else { 0.35 * k };
                for _ in 0..(6.0 + 5.0 * k) as usize {
                    self.puff(*at, 5.0 + 2.5 * k);
                    let b = self.bits.last_mut().unwrap();
                    (b.color, b.glow, b.size, b.left) = (hex("#ffd070"), true, b.size * 0.8, b.left * 0.5);
                }
                if blow == Blow::Smash {
                    // Dust runs out over the ground from under them.
                    let foot = Vec3::new(at.x, sim.player.pos.y.min(at.y - 0.4) + 0.12, at.z);
                    for i in 0..18 {
                        self.puff(foot, 1.0);
                        let b = self.bits.last_mut().unwrap();
                        let (s, c) = (i as f32 / 18.0 * TAU).sin_cos();
                        (b.vel, b.color, b.size) = (Vec3::new(s * 8.5, 1.1, c * 8.5), hex(if i % 3 == 0 { "#c9a888" } else { "#6e5a5c" }), b.size * 1.3);
                    }
                }
                // The number and the blood are for everybody.
                false
            }
            _ => false,
        }
    }

    /// Both of them `ago` seconds before now. `outside` is seen from your shoulders, otherwise it's from your eye.
    fn fists_at(&self, w: &sim::data::Weapon, held: Vec3, outside: bool, ago: f32) -> [Fist; 2] {
        // Up in front of you, with the backs of your hands turned out.
        let rest = Fist { at: held, turn: if outside { Vec3::new(0.55, 0.30, -0.25) } else { Vec3::new(0.36, 0.16, -0.16) } };
        let one = |(b, t): (Blow, f32)| both(b, (t - ago).max(0.0), self.lands(w, b), rest, outside);
        let (was, now) = (one(self.fists.was), one(self.fists.now));
        let k = soft((self.fists.now.1 - ago) / LEAVES);
        [was[0].to(now[0], k), was[1].to(now[1], k).mirrored()]
    }
    pub(super) fn fist_pose(&self, w: &sim::data::Weapon, held: Vec3, outside: bool) -> [Fist; 2] {
        self.fists_at(w, held, outside, 0.0)
    }

    /// How much of a lift it is right now: the arm comes from right under the fist then.
    pub(super) fn from_below(&self) -> f32 {
        let one = |(b, t): (Blow, f32)| if b == Blow::Lift { soft(t / 0.05) * (1.0 - soft((t - 0.30) / 0.22)) } else { 0.0 };
        let k = soft(self.fists.now.1 / LEAVES);
        one(self.fists.was) * (1.0 - k) + one(self.fists.now) * k
    }

    /// The light a fist draws through the air. `to` puts the space of the poses where it belongs, `unit` is a metre.
    pub(super) fn fist_light(&self, w: &sim::data::Weapon, held: Vec3, outside: bool, to: [Mat4; 2], unit: f32, l: &mut Loose) {
        let (blow, t) = self.fists.now;
        let lands = self.lands(w, blow);
        // It's there when the fist is fast, and gone a moment after it landed.
        let fades = 1.0 - ((t - lands - 0.02) / 0.10).clamp(0.0, 1.0);
        if t < lands * 0.6 || fades <= 0.0 {
            return;
        }
        const N: usize = 9;
        let (long, wide): (f32, f32) = match blow {
            Blow::Right | Blow::Left => (0.045, 0.010),
            Blow::Hook => (0.095, 0.016),
            Blow::Clap => (0.085, 0.020),
            Blow::Lift => (0.100, 0.015),
            Blow::Launch => (0.110, 0.014),
            Blow::Smash => (0.110, 0.014),
        };
        let long = long.min(t - lands * 0.55);
        for hand in 0..2 {
            let mine = match blow {
                Blow::Left => hand == 1,
                Blow::Clap | Blow::Smash => true,
                _ => hand == 0,
            };
            if !mine {
                continue;
            }
            // Three thin lines behind the knuckles, not one broad sheet.
            for (off, thick, less) in [(-0.075, 0.55, 0.72), (0.0, 1.0, 1.0), (0.070, 0.65, 0.84)] {
                let edge = |i: usize| {
                    let q = i as f32 / N as f32;
                    let f = self.fists_at(w, held, outside, long * less * q)[hand];
                    let m = to[hand] * f.mat();
                    let across = if matches!(blow, Blow::Hook | Blow::Clap) { Vec3::Y } else { Vec3::X };
                    let thin = wide * thick * (1.0 - q).powf(0.7) * fades * unit;
                    let (at, side) = (m.transform_point3(across * off + Vec3::new(0.0, 0.02, 0.02)), m.transform_vector3(across).normalize_or_zero());
                    (at + side * thin, at - side * thin)
                };
                for i in 0..N {
                    let ((a, b), (c, d)) = (edge(i), edge(i + 1));
                    let ink = hex(if i < 2 { "#fff0c0" } else if i < 5 { "#e8a050" } else { "#8a4030" });
                    for t in [[a, b, c], [b, d, c]] {
                        l.tri(t, ink, Paint::Glow);
                        l.tri([t[0], t[2], t[1]], ink, Paint::Glow);
                    }
                }
            }
        }
    }

    /// The flash where a fist landed: how far it is, from 0 to 1. None if there is none.
    pub(super) fn fist_flash(&self) -> Option<(f32, f32)> {
        (self.fists.hit < 0.11).then(|| (self.fists.hit / 0.11, self.fists.now.0.hard()))
    }

    /// How far your body turns with it, seen from outside: to the left, and forward.
    pub(super) fn fist_body(&self, w: &sim::data::Weapon) -> (f32, f32) {
        let one = |(b, t): (Blow, f32)| {
            let h = head(b, t, self.lands(w, b));
            (h.y * if matches!(b, Blow::Hook) { 0.22 } else { 0.30 }, h.x * if b == Blow::Smash { 0.075 } else { 0.03 })
        };
        let (a, b, k) = (one(self.fists.was), one(self.fists.now), soft(self.fists.now.1 / LEAVES));
        (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k)
    }

    /// How you show them: both in front of your chest, one over the other.
    pub(super) fn fists_shown() -> [Mat4; 2] {
        let one = |x: f32, y: f32, turn: Vec3| Mat4::from_translation(Vec3::new(x, y, -0.56)) * Fist { at: Vec3::ZERO, turn }.mat() * Mat4::from_scale(Vec3::splat(1.25));
        [one(0.20, 1.08, Vec3::new(0.62, 0.55, -0.35)), one(-0.20, 1.00, Vec3::new(0.62, -0.55, 0.35))]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fist_never_jumps_and_always_comes_home() {
        let rest = fist(0.33, -0.27, -0.78, 0.36, 0.16, -0.16);
        for outside in [false, true] {
            for (blow, w) in [(Blow::Right, 0.07), (Blow::Left, 0.07), (Blow::Hook, 0.11), (Blow::Clap, 0.13), (Blow::Smash, 0.20), (Blow::Lift, 0.09), (Blow::Launch, 0.07)] {
                for i in 0..900 {
                    let t = i as f32 * 0.001;
                    let (a, b) = (both(blow, t, w, rest, outside), both(blow, t + 0.001, w, rest, outside));
                    for h in 0..2 {
                        assert!(a[h].at.distance(b[h].at) < 0.075, "{blow:?} {outside} {t}: {}", a[h].at.distance(b[h].at));
                        assert!(a[h].turn.distance(b[h].turn) < 0.16, "{blow:?} {outside} {t} turns {}", a[h].turn.distance(b[h].turn));
                    }
                    assert!(head(blow, t, w).distance(head(blow, t + 0.001, w)) < 0.6, "{blow:?} {t}");
                }
                assert!(both(blow, 0.9, w, rest, outside).iter().all(|f| f.at.distance(rest.at) < 0.001));
            }
        }
    }
}
