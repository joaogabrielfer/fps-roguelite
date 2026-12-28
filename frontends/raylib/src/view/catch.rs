//! The Wrecking Ball catches somebody: the claw flies off the handle on its cord, snaps shut around them, and the cord winds
//! around their body. When you let go it opens and comes home. Only the picture: the rules have them caught at once.

use super::*;
use super::hand::along;

/// Seconds until the claw is there, until it is shut and the cord is wound around them, and to come home.
const REACH: f32 = 0.09;
const WOUND: f32 = 0.26;
const HOME: f32 = 0.13;
/// How often the cord goes around them, and how thick it is there.
const TURNS: f32 = 3.0;
const THICK: f32 = 0.034;
/// The camera goes out once you've seen the claw shut, this long after the catch.
pub(super) const SEEN: f32 = 0.17;

/// Somebody the claw has, or had a moment ago. Or nobody, and it only snaps at the air.
struct Caught {
    enemy: Option<u32>,
    age: f32,
    /// Seconds since you let go.
    home: Option<f32>,
    /// The middle of them, which way their head is, and how wide and tall they are.
    at: Vec3,
    up: Vec3,
    size: (f32, f32),
}

#[derive(Default)]
pub(super) struct Catch(Option<Caught>, f32);

impl Catch {
    /// True at the moment the claw snaps shut.
    pub fn step(&mut self, sim: &Sim, dt: f32) -> bool {
        let claw = sim.weapon().and_then(|w| w.second.as_ref()).filter(|s| s.orbit > 0.0 && sim.run.as_ref().is_some_and(|r| r.weapon == sim.arms.weapon && r.part("wrecking_ball")));
        let on = sim.arms.holding.filter(|_| claw.is_some());
        let before = std::mem::replace(&mut self.1, sim.arms.since_second);
        if let Some(id) = on
            && self.0.as_ref().is_none_or(|c| c.enemy != Some(id) || c.home.is_some())
        {
            self.0 = Some(Caught { enemy: Some(id), age: 0.0, home: None, at: Vec3::ZERO, up: Vec3::Y, size: (0.7, 1.8) });
        } else if let Some(s) = claw.filter(|s| on.is_none() && self.0.is_none() && before <= s.windup && self.1 > s.windup) {
            // Nobody there. It flies out all the same.
            let (eye, look) = (sim.player.eye(&sim.data.movement), sim.player.look());
            let far = sim.solid.ray(eye, look, s.range * 0.8).0;
            self.0 = Some(Caught { enemy: None, age: 0.0, home: None, at: eye + look * far, up: Vec3::Y, size: (0.4, 1.0) });
        }
        let Some(c) = &mut self.0 else { return false };
        let was = c.age;
        c.age += dt;
        if let Some(e) = c.enemy.and_then(|id| sim.enemy(id)).filter(|_| c.home.is_none()) {
            let d = &sim.data.enemies[&e.kind];
            (c.at, c.up, c.size) = (e.middle(d), e.up(d), (d.width, d.height));
        }
        if on.is_none() && (c.enemy.is_some() || c.age > REACH + 0.05) {
            let t = c.home.unwrap_or(0.0) + dt;
            c.home = Some(t);
            if t > HOME {
                self.0 = None;
            }
            return false;
        }
        was < REACH && c.age >= REACH
    }

    /// Whether the claw is off the handle.
    pub fn out(&self) -> bool {
        self.0.is_some()
    }
    /// Where the claw is, and how much the cord still swings, for a cord that starts at `hand`.
    pub fn end(&self, hand: Vec3) -> Option<(Vec3, f32)> {
        let c = self.0.as_ref()?;
        let way = (hand - c.at).normalize_or(Vec3::Z);
        let there = c.at + way * c.size.0 * 0.5;
        Some(match c.home {
            Some(t) => (there.lerp(hand, (t / HOME).min(1.0).powi(2)), 0.6),
            None => (hand.lerp(there, (c.age / REACH).min(1.0)), 1.0 - (c.age / WOUND).min(1.0)),
        })
    }
}

impl View {
    /// The claw and the cord around them, out in the world. `hand` is where the cord comes from.
    pub(super) fn caught(&self, g: &Gfx, hand: Vec3, loose: &mut Loose) {
        let (Some(c), Some((at, _))) = (&self.catch.0, self.catch.end(hand)) else { return };
        let (wide, tall) = c.size;
        let way = (c.at - hand).normalize_or(Vec3::NEG_Z);
        // The three fingers, wide open on the way and shut around them. On the way home they are nearly shut.
        let shut = if c.home.is_some() { 0.75 } else { ((c.age - REACH) / 0.07).clamp(0.0, 1.0) };
        let size = (wide * 2.5).clamp(1.5, 3.4) * if c.home.is_some() { 0.6 } else { 1.0 };
        let front = Mat4::from_translation(at - way * 0.10) * along(way, Vec3::Y);
        if let Some((_, m)) = self.kit.models.get("on_claw_finger").and_then(|m| m.first()) {
            for i in 0..3 {
                let turn = Mat4::from_rotation_z(i as f32 * TAU / 3.0) * Mat4::from_translation(Vec3::Y * 0.05 * size);
                g.draw(m, front * turn * Mat4::from_rotation_x(0.75 - 1.05 * shut) * Mat4::from_scale(Vec3::splat(size)));
            }
        }
        if c.home.is_some() || c.enemy.is_none() {
            return;
        }
        // Around and around, from the side the claw is on, wide at first and then tight.
        let k = ((c.age - REACH) / (WOUND - REACH)).clamp(0.0, 1.0);
        let k = 1.0 - (1.0 - k) * (1.0 - k);
        if k <= 0.0 {
            return;
        }
        let x = (-way - c.up * (-way).dot(c.up)).normalize_or(Vec3::X);
        let z = c.up.cross(x);
        let n = 54;
        let point = |i: usize| {
            let t = i as f32 / n as f32;
            let a = t * TURNS * TAU;
            let r = wide * (0.56 + 0.45 * (1.0 - k) + 0.03 * (a * 0.5).sin());
            c.at + c.up * tall * (0.13 - 0.24 * t) + (x * a.cos() + z * a.sin()) * r
        };
        for i in 0..(n as f32 * k) as usize {
            loose.stick(point(i), point(i + 1), THICK, THICK, if i % 2 == 0 { [104, 60, 34] } else { [78, 42, 26] }, Paint::Plain);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::{Command, Input};
    use sim::gifts::Thing;

    #[test]
    fn the_claw_flies_out_shuts_once_and_comes_home() {
        let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        let mut s = Sim::new(std::sync::Arc::new(sim::Data::load(root).unwrap()), "grey_room", 3).unwrap();
        s.enemies.clear();
        s.step(&Input::default(), &[Command::Weapon("whip".into()), Command::Try { what: Thing::Part("wrecking_ball".into()), rank: 0 }]);
        (0..60).for_each(|_| s.step(&Input::default(), &[]));
        let look = s.player.look();
        s.enemies.push(Enemy::new(900, "dummy", &s.data.enemies["dummy"], s.player.pos + look * 4.0, 0.0));
        let mut c = Catch::default();
        let (mut shuts, mut far) = (0, 0.0f32);
        for i in 0..120 {
            s.step(&Input { yaw: s.player.yaw, buttons: if i < 80 { Input::SECOND } else { 0 }, ..Default::default() }, &[]);
            shuts += c.step(&s, 1.0 / 120.0) as u32;
            if let Some((at, _)) = c.end(s.player.pos) {
                far = far.max(at.distance(s.player.pos));
            }
        }
        assert_eq!(shuts, 1);
        assert!(far > 2.0, "it never got there: {far}");
        assert!(!c.out(), "it didn't come home");
    }
}
