//! The Gentleman walks by. In the middle of the fight everything stands still, your head turns to him, two crooked
//! pictures show who he is, and your head turns back to where you were. The rules wait as long as it takes, so nothing
//! can happen to you. It's only a picture: he walks in a copy of the game.

use crate::gfx::{Finish, Rgb};
use crate::hud::{Hud, INK, PAPER};
use crate::print::turned;
use crate::view::{Lens, View};
use glam::Vec3;
use sim::{Sim, angle_diff, angles_to};

/// A beat of his waltz, in seconds. Every cut is on one. The sound is `passing` in tools/sounds/mix.py.
const BEAT: f32 = 0.4;
/// Your head turns, he walks towards you, he bows, and your head turns back.
const TURNED: f32 = BEAT;
const BOWS: f32 = BEAT * 4.0;
const BACK: f32 = BEAT * 7.0;
const OVER: f32 = BEAT * 8.0;
/// How crooked the two pictures are.
const TILT: [f32; 2] = [0.25, -0.21];
const GOLD: Rgb = [255, 214, 110];

pub struct Passing {
    age: f32,
    /// Everything as it was, only he goes on.
    pub sim: Sim,
    who: u32,
    name: String,
    /// Your eye, where you looked, and how wide.
    eye: Vec3,
    look: (f32, f32),
    fov: f32,
    /// Where the camera stands for each of the two pictures.
    stands: [Vec3; 2],
    /// Where he is in the middle of the first one, and in the second.
    at: [Vec3; 2],
    /// Where you stand.
    feet: Vec3,
    /// The way he goes.
    dir: Vec3,
    tall: f32,
    /// The clock of everybody else.
    still: f32,
}

fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// The first of these places that he can be seen from.
fn free(sim: &Sim, from: Vec3, all: impl Iterator<Item = Vec3>) -> Vec3 {
    let mut best = (from, 0.0);
    for to in all {
        let d = to - from;
        let far = d.length();
        let (t, hit) = sim.solid.ray(from, d / far, far + 0.4);
        if hit.is_none() {
            return to;
        }
        // Everything is behind a wall: then as far away as there is room.
        let room = (t - 0.4).max(0.3);
        if room > best.1 {
            best = (from + d / far * room, room);
        }
    }
    best.0
}

impl Passing {
    /// None if he isn't here.
    pub fn new(sim: &Sim, view: &View, look: (f32, f32), fov: f32) -> Option<Passing> {
        let mut sim = sim.clone();
        let s = sim.run.as_ref()?.small.as_ref().filter(|s| s.calm)?;
        let (who, name) = (s.id, s.name.clone());
        let tall = sim.data.enemies[&s.kind].height;
        // Nobody else runs on the spot.
        sim.enemies.iter_mut().filter(|e| e.id != who).for_each(|e| e.vel = Vec3::ZERO);
        // He's a few steps into the street, not in the door.
        let mut dir = Vec3::Z;
        for _ in 0..30 {
            dir = sim::small::stroll(&mut sim, 1.0 / 30.0, false)?;
        }
        // Where he is halfway through the first picture, and at the second. Straight on, or as far as there's room.
        let (from, pace) = (sim.enemy(who)?.pos, sim.data.night.small.pace);
        let room = sim.solid.ray(from + Vec3::Y, dir, 6.0).0 - 1.0;
        let after = |seconds: f32| from + dir * (pace * seconds).min(room.max(0.0));
        let at = [after((BOWS - TURNED) * 0.5), after(BOWS - TURNED)];
        let side = Vec3::new(-dir.z, 0.0, dir.x);
        let round = |at: Vec3, all: &[(f32, f32, f32)]| free(&sim, at + Vec3::Y * tall * 0.6, all.iter().map(|(ahead, right, up)| at + dir * *ahead + side * *right + Vec3::Y * *up).collect::<Vec<_>>().into_iter());
        let stands = [
            // From the ground, and he comes closer.
            round(at[0], &[(4.4, 1.5, 0.4), (4.4, -1.5, 0.4), (3.4, 1.8, 0.4), (3.4, -1.8, 0.4), (1.5, 3.2, 0.4), (1.5, -3.2, 0.4)]),
            // As high as his chest, where his face comes down to.
            round(at[1], &[(3.9, -1.1, tall * 0.60), (3.9, 1.1, tall * 0.60), (3.4, -1.9, tall * 0.62), (3.4, 1.9, tall * 0.62), (2.0, -3.0, tall * 0.62), (2.0, 3.0, tall * 0.62)]),
        ];
        let eye = sim.player.eye(&sim.data.movement);
        Some(Passing { age: 0.0, who, name, eye, look, fov, stands, at, feet: sim.player.pos, dir, tall, still: view.time, sim })
    }

    /// False when it's over.
    pub fn step(&mut self, view: &mut View, dt: f32) -> bool {
        self.age += dt;
        view.time += dt;
        view.still = Some(self.still);
        self.walk(dt, self.age >= BOWS);
        // Your candle is wherever the camera is, a little to the side, so there's always light on his face.
        let first = self.age < TURNED || self.age >= BACK;
        let i = (self.age >= BOWS) as usize;
        let side = Vec3::new(-self.dir.z, 0.0, self.dir.x);
        let head = self.head();
        self.sim.player.pos = if first { self.feet } else { self.stands[i].lerp(head, 0.35) + side * [1.3, -1.2][i] - Vec3::Y * [0.9, 1.5][i] };
        if self.age >= OVER {
            view.still = None;
        }
        self.age < OVER
    }
    /// He goes on in a straight line. For the second picture he has turned to you, because he bows to you.
    fn walk(&mut self, dt: f32, bows: bool) {
        let (dir, to, pace) = (self.dir, angles_to(self.stands[1] - self.at[1]).0, self.sim.data.night.small.pace);
        let at = self.at[1];
        let Some(e) = self.sim.enemy_mut(self.who) else { return };
        let v = if bows { Vec3::ZERO } else { dir * pace };
        (e.vel, e.strolls, e.on_ground) = (v, Some(v), true);
        (e.pos, e.yaw) = if bows { (at, to) } else { (e.pos + v * dt, angles_to(dir).0) };
    }
    /// For when you've seen him before.
    pub fn skip(&mut self) {
        self.age = self.age.max(BACK);
    }

    fn head(&self) -> Vec3 {
        let at = self.sim.enemy(self.who).map_or(self.eye, |e| e.pos);
        // Bowing brings his head forward and down.
        let lean = 0.5 * soft((self.age - BOWS) / 0.25);
        let ahead = if self.age >= BOWS { (self.stands[1] - self.at[1]).with_y(0.0).normalize_or_zero() } else { self.dir };
        at + ahead * lean.sin() * self.tall * 0.8 + Vec3::Y * lean.cos() * self.tall * 0.84
    }

    pub fn lens(&self) -> Lens {
        let to = |from: Vec3, at: Vec3| angles_to(at - from);
        let head = self.head();
        let him = to(self.eye, head - Vec3::Y * self.tall * 0.2);
        // Your head turns fast and stops hard. At the end it's the other way round.
        let turning = |q: f32| {
            let k = 1.0 - (1.0 - q.clamp(0.0, 1.0)).powi(3);
            let yaw = self.look.0 + angle_diff(him.0, self.look.0) * k;
            Lens { at: self.eye, yaw, pitch: self.look.1 + (him.1 - self.look.1) * k, tilt: TILT[1] * 0.6 * k, fov: self.fov * (1.0 - 0.45 * k), light: 1.0 + 0.5 * k, fog: 1.0, you: false }
        };
        if self.age < TURNED {
            return turning(self.age / TURNED);
        }
        if self.age >= BACK {
            return turning(1.0 - soft((self.age - BACK) / (OVER - BACK)));
        }
        let i = (self.age >= BOWS) as usize;
        let from = [TURNED, BOWS][i];
        let q = (self.age - from) / ([BOWS, BACK][i] - from);
        // It never stands completely still, and it lands hard in every picture.
        let lands = (-(self.age - from) * 16.0).exp();
        let side = Vec3::new(-self.dir.z, 0.0, self.dir.x);
        let at = self.stands[i] + side * [0.35, -0.22][i] * (q - 0.5);
        let aim = if i == 0 { head - Vec3::Y * self.tall * 0.14 } else { head };
        let (yaw, pitch) = to(at, aim);
        Lens { at, yaw, pitch: pitch + lands * 0.05, tilt: TILT[i] * (1.0 + 0.10 * q + 0.35 * lands), fov: [88.0, 72.0][i] * (1.0 - 0.05 * q + 0.10 * lands), light: 2.6, fog: 1.3, you: false }
    }

    /// The street steps back behind him: fewer colours, darker edges, and a smear while your head turns.
    pub fn polish(&self, f: &mut Finish) {
        let turning = if self.age < TURNED { (self.age / TURNED * std::f32::consts::PI).sin() } else { ((self.age - BACK) / (OVER - BACK)).clamp(0.0, 1.0).sqrt() * (1.0 - (self.age - BACK) / (OVER - BACK)).max(0.0) * 1.6 };
        let turning = turning.clamp(0.0, 1.0);
        let on = soft(self.age / TURNED) * (1.0 - soft((self.age - BACK) / (OVER - BACK)));
        f.hush = [turning * 0.95, 0.0];
        f.lines = turning * 0.8;
        f.edge[3] = 0.0;
        f.saturation *= 1.0 - 0.45 * on;
        f.contrast *= 1.0 + 0.06 * on;
        f.film[1] += 0.25 * on;
        for (w, k) in f.wash.iter_mut().zip([1.12, 0.94, 0.90]) {
            *w *= 1.0 + (k - 1.0) * on;
        }
    }

    pub fn draw(&self, hud: &Hud) {
        let on = soft(self.age / TURNED) * (1.0 - soft((self.age - BACK) / (OVER - BACK) * 1.6));
        if on > 0.0 {
            // Two torn strips of ink, as crooked as the picture.
            let i = (self.age >= BOWS) as usize;
            let high = hud.h * 0.115 * on;
            for (y, k) in [(0.0, 1.0), (hud.h, -1.0f32)] {
                turned(hud.w * 0.5, y, [-3.2, 2.6][i], 1.0, || {
                    let long = hud.w * 1.2;
                    hud.block(hud.w * 0.5 - long * 0.5, y + if k > 0.0 { -hud.h * 0.3 } else { -high }, long, hud.h * 0.3 + high, INK, 1.0);
                });
            }
        }
        // His name lands on the beat, a little after the picture.
        let t = self.age - BOWS - BEAT * 0.5;
        if t < 0.0 || self.age > BACK + 0.12 {
            return;
        }
        let size = 1.0 + 1.5 * (1.0 - (t / 0.11).min(1.0)).powi(2) + 0.03 * t;
        let (x, y) = (hud.w * 0.5, hud.h * 0.70);
        let tall = hud.px(108.0);
        turned(x, y, -4.5, size, || {
            hud.print.number("Shrikhand", &self.name, x, y, tall, if t < 0.06 { [255, 250, 232] } else { PAPER }, INK, 1.0);
        });
        if t > 0.22 {
            turned(x, y, -4.5, 1.0, || {
                let s = "Leave him alone, or hit him for what he carries";
                hud.say_mid(s, x, y + tall * 0.56, 2, GOLD);
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cuts_are_on_the_beat_and_in_order() {
        let all = [TURNED, BOWS, BACK, OVER];
        assert!(all.windows(2).all(|w| w[0] < w[1]));
        assert!(all.iter().all(|t| (t / BEAT).fract() < 1e-4 || (t / BEAT).fract() > 0.9999));
    }
}
