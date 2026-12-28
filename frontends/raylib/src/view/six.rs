//! The revolver in your hand: the hammer, the cylinder, one shell after the other, looking closer, whom a shot has
//! found, and lines in the air for the shots that come from somewhere else.

use super::*;
use crate::mounted::Weapon;
use sim::revolver::HAND;

/// How long the line of a shot stays, and of one that comes from somewhere else.
const SMOKE: f32 = 0.30;
const LOOSE: f32 = 0.42;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Yours,
    Bounce,
    Echo,
}

/// What a shot leaves in the air.
struct Streak {
    from: Vec3,
    to: Vec3,
    age: f32,
    kind: Kind,
}

/// Only for the eyes.
#[derive(Default)]
pub(super) struct Six {
    /// How far the cylinder is turned, where it is going, and how far back the hammer is: 0 is down, 1 is back.
    pub roll: f32,
    goal: f32,
    pub cock: f32,
    cocked: bool,
    /// It has a ring to look through.
    ring: bool,
    /// How far it's open.
    pub open: f32,
    /// The same for a gun that breaks in the middle and stays like that until a kick loads it.
    pub broke: f32,
    /// How much it is held for emptying it at once.
    pub fans: f32,
    /// Twirling on your finger, in turns.
    pub spin: f32,
    turns: f32,
    /// 0 to 1: how closely you look, and how much time holds its breath with you.
    pub closer: f32,
    pub slow: f32,
    /// The last shell that went in, and how long ago.
    pub fed: f32,
    /// Falls after an opening: how long ago it opened.
    pub fell: f32,
    pub empties: u32,
    /// Seconds since the last kill of Dead Man's Hand counted.
    pub dealt: f32,
    /// Where the end of the barrel is for the world: to the right and up, 0.9 m ahead.
    pub tip: std::cell::Cell<(f32, f32)>,
    /// These are heard with the next step of the rules.
    click: bool,
    whirl: bool,
    ninth_ready: bool,
    /// The furthest hit of the shot with Long Nose that hasn't rung yet.
    nose: Option<f32>,
    streaks: Vec<Streak>,
    /// The next line comes from here and isn't one of yours.
    other: Option<(Vec3, Kind)>,
}

/// How high it is held to look through the middle of the ring.
const RING: f32 = -0.128;

/// Long Nose rings from this far away to this far, and rises this many half steps.
const NOSE_RING: (f32, f32, f32) = (6.0, 40.0, 7.0);

/// How loud and how high Long Nose rings for a hit this far away.
fn nose(dist: f32) -> (f32, f32) {
    let k = ((dist - NOSE_RING.0) / (NOSE_RING.1 - NOSE_RING.0)).clamp(0.0, 1.0);
    (k, 2f32.powf(NOSE_RING.2 * k / 12.0))
}

impl View {
    /// Moves it along. `dt` is real time.
    pub(super) fn six(&mut self, sim: &Sim, dt: f32) {
        let s = &mut self.six;
        s.streaks.iter_mut().for_each(|t| t.age += dt);
        s.streaks.retain(|t| t.age < if t.kind == Kind::Yours { SMOKE } else { LOOSE });
        let Some(w) = sim.weapon().filter(|w| w.attack.head > 0.0) else {
            (s.closer, s.slow) = (ease(s.closer, 0.0, 14.0, dt), ease(s.slow, 0.0, 10.0, dt));
            return;
        };
        let a = &sim.arms;
        let step = TAU / w.magazine.max(1) as f32;
        (s.fed, s.fell, s.dealt) = (s.fed + dt, s.fell + dt, s.dealt + dt);
        let shot = a.since_attack.min(a.since_second);
        let fanning = a.six.fan.is_some();
        // A moment after a shot the hammer goes back and takes the cylinder along.
        let ready = a.loaded > 0 && a.reloading <= 0.0 && a.six.pick.is_none() && shot > if fanning { 0.03 } else { 0.13 };
        if ready && !s.cocked {
            s.goal += step;
            s.click = !fanning;
            s.ninth_ready = a.loaded == 1 && sim.run.as_ref().is_some_and(|r| r.part("seventh_chamber"));
        }
        s.cocked = ready;
        let to = match (a.six.pick, a.six.thumb) {
            // Slowly, with the cylinder: that is the whole feeling of it.
            (Some(t), _) => {
                let long = a.six.pull.max(0.05);
                let k = (t / long).min(1.0);
                k * k * (3.0 - 2.0 * k) * 1.15
            }
            (_, Some(k)) => 1.0 + 0.45 * k + if k >= 1.0 { 0.05 * (self.time * 40.0).sin() } else { 0.0 },
            _ => ready as u8 as f32,
        };
        // You look through the ring on this one, so it stays down and still for as long as you do.
        s.ring = sim.run.as_ref().is_some_and(|r| r.part("dead_eye"));
        let to = if s.ring && a.six.aiming { 0.0 } else { to };
        s.cock = if to < s.cock { ease(s.cock, to, 60.0, dt) } else { ease(s.cock, to, if a.six.pick.is_some() { 40.0 } else { 24.0 }, dt) };
        s.roll = ease(s.roll, s.goal, if fanning { 34.0 } else { 17.0 }, dt);
        if (s.goal - s.roll).abs() < 0.001 && s.goal > TAU * 8.0 {
            let whole = (s.goal / TAU).floor() * TAU;
            (s.goal, s.roll) = (s.goal - whole, s.roll - whole);
        }
        s.open = ease(s.open, (a.reloading > 0.0) as u8 as f32, if a.reloading > 0.0 { 20.0 } else { 26.0 }, dt);
        let round = if a.six.twirl > 0.0 {
            s.turns = (s.turns + dt * 2.6).max(0.05);
            s.turns
        } else {
            // It finishes the turn it is in.
            let end = s.turns.ceil();
            s.turns = (s.turns + dt * 4.0).min(end);
            if s.turns >= end {
                s.turns = 0.0;
            }
            s.turns
        };
        s.whirl |= round > 0.0 && (s.spin == 0.0 || round.floor() > s.spin.floor());
        s.spin = round;
        s.fans = ease(s.fans, fanning as u8 as f32, if fanning { 26.0 } else { 9.0 }, dt);
        s.closer = ease(s.closer, a.six.aiming as u8 as f32, if a.six.aiming { 13.0 } else { 17.0 }, dt);
        s.slow = ease(s.slow, 1.0 - sim::revolver::pace(sim), 12.0, dt);
    }

    /// How much closer you look: this many times.
    pub(super) fn zoom(&self) -> f32 {
        1.0 + 0.85 * self.six.closer
    }
    /// How much slower the mouse gets with it.
    pub fn calm_hand(&self) -> f32 {
        1.0 / self.zoom()
    }

    /// What happened, for this weapon. True if nobody else has to do anything about it.
    pub(super) fn six_happens(&mut self, e: &Event, sim: &Sim, feel: &Feel, snd: &mut Sounds) -> bool {
        if sim.weapon().is_none_or(|w| w.attack.head <= 0.0) {
            return false;
        }
        match e {
            Event::Echo { at } => {
                self.six.other = Some((*at, Kind::Echo));
                snd.play("echoed", 0.8, 1.0);
            }
            Event::Ricochet { at } => {
                self.six.other = Some((*at, Kind::Bounce));
                snd.play("bounced", 1.0, 1.0);
                for _ in 0..7 {
                    self.puff(*at, 4.5);
                    let b = self.bits.last_mut().unwrap();
                    (b.color, b.glow, b.size) = (hex("#ffc860"), true, b.size * 0.6);
                }
            }
            Event::Line { from, to, wall, .. } => {
                let other = self.six.other.take();
                match other {
                    Some((at, kind)) => self.six.streaks.push(Streak { from: at, to: *to, age: 0.0, kind }),
                    None => {
                        self.six_nose(snd);
                        if sim.run.as_ref().is_some_and(|r| r.part("long_nose")) {
                            self.six.nose = Some(0.0);
                        }
                        let p = &sim.player;
                        let right = Vec3::new(p.yaw.cos(), 0.0, -p.yaw.sin());
                        let (x, y) = self.six.tip.get();
                        let hand = *from + p.look() * 0.9 + right * x + right.cross(p.look()) * y;
                        self.six.streaks.push(Streak { from: hand, to: *to, age: 0.0, kind: Kind::Yours });
                        self.cracks.push(Crack { to: *to, age: 0.0, whip: false, side: 0.0 });
                        let fan = sim.arms.six.fan.is_some();
                        // While you slide nothing kicks, and that is something to feel.
                        let still = p.sliding && !fan;
                        let k = if still { 0.15 } else if fan { 0.55 } else { 1.0 };
                        snd.play("heavy", if fan { 0.72 } else { 1.0 }, if fan { 1.08 } else { 1.0 });
                        if sim::revolver::last_shot(sim) {
                            snd.play("ninth_shot", 1.0, 1.0);
                        }
                        self.weapon_kick = feel.get("recoil", "weapon") * if still { 0.6 } else if fan { 0.8 } else { 1.35 };
                        self.kick = (self.kick + feel.get("recoil", "view") * 1.2 * k).min(feel.get("recoil", "view") * 2.4);
                        self.shake = self.shake.max(0.85 * k);
                        self.rumble = (0.9, 0.10);
                    }
                }
                if let Some(n) = wall {
                    for _ in 0..4 {
                        self.puff(*to + *n * 0.05, 2.4);
                    }
                }
            }
            // The shot itself is heard with its line.
            Event::Attack { .. } => {
                self.six.cock = 0.0;
                self.six.cocked = false;
            }
            Event::Reloading => {
                snd.play("opened", 1.0, 1.0);
                (self.six.fell, self.six.fed) = (0.0, 9.0);
                self.susan.spin();
                self.six.empties = sim.weapon().map_or(0, |w| w.magazine - sim.arms.loaded.min(w.magazine));
            }
            Event::Loaded => {
                self.six.fed = 0.0;
                self.six.goal += TAU / sim.weapon().map_or(6, |w| w.magazine).max(1) as f32;
                let full = sim.weapon().map_or(1.0, |w| sim.arms.loaded as f32 / w.magazine.max(1) as f32);
                // A little higher with each, so you hear how many are in.
                snd.play("chamber", 1.0, 0.92 + 0.22 * full);
            }
            Event::Reloaded | Event::Closed => {
                self.susan.spin();
                snd.play("shut", 1.0, 1.0);
            }
            Event::Closer { on } => snd.play(if *on { "inhale" } else { "exhale" }, 1.0, 1.0),
            Event::Cocking => {
                (self.six.cock, self.six.cocked) = (0.0, false);
                snd.play("pull", 1.0, 1.0);
            }
            Event::Marked { .. } => {
                self.six.goal += TAU / sim.weapon().map_or(6, |w| w.magazine).max(1) as f32;
                snd.play("marked", 1.0, 1.0);
            }
            Event::Cocked => snd.play("ready", 1.0, 1.0),
            Event::Hand { count } => {
                self.six.dealt = 0.0;
                if *count == HAND {
                    snd.play("aces", 1.0, 1.0);
                } else if *count > HAND {
                    snd.play("take_royal", 0.7, 1.0);
                    self.freeze = self.freeze.max(0.05);
                    self.shake = self.shake.max(1.0);
                } else if *count > 0 {
                    snd.play("flip", 0.8, 0.9 + 0.08 * *count as f32);
                }
            }
            _ => return false,
        }
        true
    }

    /// The clicks between the shots: the hammer goes back, or the gun goes once around.
    pub(super) fn six_clicks(&mut self, snd: &mut Sounds) {
        if std::mem::take(&mut self.six.click) {
            snd.play("cock", 0.9, 1.0);
        }
        if std::mem::take(&mut self.six.whirl) {
            snd.play("twirl", 0.9, 1.0);
        }
        if std::mem::take(&mut self.six.ninth_ready) {
            snd.play("ninth_ready", 1.0, 1.0);
        }
    }

    pub(super) fn loosely(&self) -> Loosely {
        Loosely { open: self.six.open, broke: self.six.broke, roll: self.six.roll, cock: self.six.cock }
    }

    /// How it is held right now, on top of what every weapon does.
    pub(super) fn six_pose(&self, a: &sim::weapon::Arms, apart: bool, susan: bool, at: &mut Vec3, turn: &mut Vec3) {
        let s = &self.six;
        // Open: up in front of you and on its side, so you look into the chambers. With the candle on it, upright.
        let o = s.open;
        *at += Vec3::new(-0.055, 0.050, 0.030) * o;
        // The Lazy Susan stays level, so that you look down on its table.
        *turn += if susan { Vec3::new(0.50, 0.14, 0.0) } else { Vec3::new(0.42, 0.34, if apart { -0.52 } else { -0.10 }) } * o;
        // Every shell pushes it down a little.
        let fed = (-s.fed * 16.0).exp() * o;
        at.y -= 0.013 * fed;
        turn.x -= 0.05 * fed;
        // The whole cylinder at once: low at your hip and leaning over, and every shot throws the barrel up.
        let f = s.fans;
        *at += Vec3::new(-0.050, -0.012, 0.055) * f;
        turn.z += 0.38 * f;
        turn.y += 0.07 * f;
        // Before a shot that finds somebody it comes up and is held tighter and tighter.
        if a.six.pick.is_some() {
            let k = s.cock.min(1.0);
            *at += Vec3::new(-0.045, 0.030, 0.020) * k;
            turn.x += 0.05 * k;
            turn.z += (self.time * 47.0).sin() * 0.006 * k;
        }
        if let Some(k) = a.six.thumb {
            at.z += 0.030 * k;
            turn.x += 0.06 * k;
        }
        // Along the barrel.
        let c = s.closer;
        let high = if s.ring { RING } else { -0.138 };
        *at = at.lerp(Vec3::new(0.0, high + 0.4 * self.weapon_kick * 0.1, -0.56), c);
        *turn *= 1.0 - if s.ring { 0.96 } else { 0.75 } * c;
    }

    /// The shells: empty ones fall out when it opens, and new ones come up from your belt one after the other.
    pub(super) fn six_shells(&self, sim: &Sim, w: &sim::data::Weapon, wear: &Weapon, gun: Mat4, unit: f32, l: &mut Loose) {
        let (a, s) = (&sim.arms, &self.six);
        let susan = sim.run.as_ref().is_some_and(|r| r.part("lazy_susan"));
        let place = gun * self.loosely().moves(wear, "Cylinder", true);
        let mid = wear.places.get("Cylinder").map_or(Vec3::ZERO, |p| Vec3::from(p.hand));
        let shell = |l: &mut Loose, tail: Vec3, way: Vec3, full: bool| {
            let way = way.normalize_or(Vec3::NEG_Z) * unit;
            round(l, tail, tail + way * 0.006, 0.0140 * unit, 0.0140 * unit, hex("#6e4c20"), Paint::Plain);
            round(l, tail + way * 0.006, tail + way * 0.046, 0.0118 * unit, 0.0118 * unit, hex("#8f6a30"), Paint::Plain);
            if full {
                round(l, tail + way * 0.046, tail + way * 0.066, 0.0112 * unit, 0.0040 * unit, hex("#77757f"), Paint::Plain);
            }
        };
        if susan {
            // They stand on its table, see `armed`. Only the empty ones that it throws off are drawn here.
            let table = gun * Mat4::from_translation(mid);
            for (at, turn) in self.susan.empties() {
                shell(l, table.transform_point3(at), table.transform_vector3(turn * Vec3::Y), false);
            }
            return;
        }
        // The Merry-Go-Round is wider.
        let (r, back) = if sim.run.as_ref().is_some_and(|r| r.part("merry_go_round")) { (0.050, 0.0665) } else { (0.0400, 0.0615) };
        let chamber = |i: u32| {
            let t = i as f32 / w.magazine.max(1) as f32 * TAU;
            mid + Vec3::new(t.sin() * r, t.cos() * r, back)
        };
        // You can see which ones are empty.
        if s.open > 0.05 {
            let out = place.transform_vector3(Vec3::Z).normalize_or(Vec3::Z) * unit;
            for i in a.loaded..w.magazine {
                let at = place.transform_point3(chamber(i));
                round(l, at - out * 0.010, at + out * 0.0050, 0.0130 * unit, 0.0130 * unit, [14, 9, 14], Paint::Plain);
            }
        }
        if s.fell < 0.60 && a.reloading > 0.0 {
            let up = gun.transform_vector3(Vec3::Y).normalize_or(Vec3::Y);
            for i in 0..s.empties.min(12) {
                let t = (s.fell - 0.07 - 0.012 * i as f32).max(0.0);
                let odd = i as f32 * 2.4;
                let from = place.transform_point3(chamber(i));
                let way = place.transform_vector3(Vec3::Z).normalize_or(Vec3::Z);
                let down = Vec3::Y * -2.6 * t * t;
                let at = from + (way * 0.55 * t + up * 0.0 + Vec3::new(odd.sin(), 0.0, odd.cos()) * 0.10 * t + down) * unit;
                let spin = Quat::from_axis_angle(Vec3::new(odd.cos(), 0.3, odd.sin()).normalize_or(Vec3::X), t * (9.0 + i as f32));
                shell(l, at, spin * -way, false);
            }
        }
        if a.reloading > 0.0 && w.by_one > 0.0 && s.open > 0.5 && a.loaded < w.magazine {
            // The next one is on its way, and in when it counts.
            let k = 1.0 - (a.reloading / w.by_one).fract();
            if a.reloading < w.by_one * (w.magazine - a.loaded) as f32 {
                let k = ((k - 0.15) / 0.85).clamp(0.0, 1.0);
                let k = k * k * (3.0 - 2.0 * k);
                let to = place.transform_point3(chamber(a.loaded));
                let way = place.transform_vector3(Vec3::NEG_Z).normalize_or(Vec3::NEG_Z);
                let from = gun.transform_point3(Vec3::new(0.10, -0.34, 0.20));
                let by = to - way * 0.11 * unit;
                let at = from.lerp(by, (k * 1.45).min(1.0)).lerp(to, ((k - 0.62) / 0.38).clamp(0.0, 1.0));
                shell(l, at, way.lerp(Vec3::Y * 0.4 + way, 1.0 - k), true);
            }
        }
    }

    /// Lines in the world: thin smoke behind yours, light for a bounce, and a pale one for an echo.
    pub(super) fn streaks(&self, eye: Vec3, l: &mut Loose) {
        for s in &self.six.streaks {
            let long = if s.kind == Kind::Yours { SMOKE } else { LOOSE };
            let k = 1.0 - s.age / long;
            let way = s.to - s.from;
            let far = way.length();
            if far < 0.5 {
                continue;
            }
            let c = match s.kind {
                Kind::Yours => [214, 200, 186],
                Kind::Bounce => [255, 196, 88],
                Kind::Echo => [150, 214, 208],
            };
            // It drifts up a little and comes apart from the back.
            let from = s.from + way * ((1.0 - k) * if s.kind == Kind::Yours { 0.35 } else { 0.8 }).min(0.95) + Vec3::Y * s.age * 0.25;
            l.thread(from, s.to + Vec3::Y * s.age * 0.15, if s.kind == Kind::Yours { 0.022 + s.age * 0.10 } else { 0.05 }, eye, c, k * if s.kind == Kind::Yours { 0.45 } else { 0.95 });
            if s.kind != Kind::Yours && s.age < 0.10 {
                l.cube(s.from, 0.10 * (1.0 - s.age * 8.0).max(0.2), self.time * 9.0, c, Paint::Glow);
            }
        }
    }
    pub(super) fn six_calm(&mut self) {
        self.six = Six::default();
    }

    /// A hit of the shot that just went off. Long Nose keeps the furthest one for its ring.
    pub(super) fn six_hit(&mut self, at: Vec3, sim: &Sim) {
        if let Some(far) = &mut self.six.nose {
            *far = far.max(at.distance(sim.player.eye(&sim.data.movement)));
        }
    }

    /// Long Nose rings once for the furthest hit of the shot.
    pub(super) fn six_nose(&mut self, snd: &mut Sounds) {
        if let Some(far) = self.six.nose.take().filter(|d| *d > 0.0) {
            let (loud, pitch) = nose(far);
            if loud > 0.0 {
                snd.play("nose_ring", loud, pitch);
            }
        }
    }
}

/// Something turned, with eight sides and both ends closed.
fn round(l: &mut Loose, a: Vec3, b: Vec3, ra: f32, rb: f32, c: Rgb, paint: Paint) {
    let way = (b - a).normalize_or(Vec3::Z);
    let x = way.any_orthonormal_vector();
    let y = way.cross(x);
    let at = |i: usize| {
        let t = i as f32 / 8.0 * TAU;
        x * t.cos() + y * t.sin()
    };
    for i in 0..8 {
        let (p, q) = (at(i), at(i + 1));
        l.quad([a + p * ra, a + q * ra, b + q * rb, b + p * rb], c, paint);
        l.tri([a, a + q * ra, a + p * ra], c, paint);
        l.tri([b, b + p * rb, b + q * rb], c, paint);
    }
}

/// Pieces of the weapon that aren't where they were made: the open cylinder, how far it turned, and the hammer.
pub(super) struct Loosely {
    pub open: f32,
    pub broke: f32,
    pub roll: f32,
    pub cock: f32,
}
impl Loosely {
    /// Closed, with the hammer down.
    pub fn rest() -> Loosely {
        Loosely { open: 0.0, broke: 0.0, roll: 0.0, cock: 0.0 }
    }
    /// Moves one piece, or everything that sits in one place.
    pub fn moves(&self, w: &Weapon, name: &str, place: bool) -> Mat4 {
        let bare = &w.bare;
        let has = |o: &crate::mounted::Opens| if place { &o.places } else { &o.pieces }.iter().any(|n| n == name);
        let mut m = Mat4::IDENTITY;
        if has(&bare.opens) {
            let at = Vec3::from(bare.opens.at);
            m *= around(at, Mat4::from_rotation_z(self.open * 1.75) * Mat4::from_rotation_x(self.broke * -0.62));
        }
        if has(&bare.cocks) {
            let at = Vec3::from(bare.cocks.at);
            m *= around(at, Mat4::from_rotation_x((self.cock * 0.62).min(0.95)));
        }
        let turns = bare.turns.iter().any(|n| n == name) || place && has(&bare.opens);
        if turns && let Some(p) = w.places.get("Cylinder") {
            m *= around(Vec3::from(p.hand), Mat4::from_rotation_z(self.roll));
        }
        m
    }
}
pub(super) fn around(at: Vec3, m: Mat4) -> Mat4 {
    Mat4::from_translation(at) * m * Mat4::from_translation(-at)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_nose_rings_clearer_and_higher_with_distance() {
        let (close_loud, close_pitch) = nose(5.0);
        let (far_loud, far_pitch) = nose(40.0);
        let (mid_loud, mid_pitch) = nose(23.0);
        assert_eq!((close_loud, close_pitch), (0.0, 1.0));
        assert_eq!(far_loud, 1.0);
        assert!((mid_loud - 0.5).abs() < 1e-6 && mid_pitch > 1.0 && mid_pitch < far_pitch);
        let half_steps = 12.0 * far_pitch.log2();
        assert!((half_steps - 7.0).abs() < 1e-4, "{half_steps}");
        assert_eq!(nose(100.0).0, 1.0);
    }
}
