//! You die. The camera leaves your eyes and flies around you while you fall, everything you held falls beside you, and your
//! candle goes out. If your neighbour had you, you go down on your knees instead. After that comes the sheet with the
//! numbers. It's only a picture: the rules have stopped already, and it's a copy of the game.

use crate::gfx::Finish;
use crate::hud::{Hud, INK};
use crate::print::turned;
use crate::sound::Sounds;
use crate::view::{Fallen, Lens, View};
use glam::{Quat, Vec3};
use sim::run::{End, Phase};
use sim::{Sim, angle_diff, angles_to};

/// Seconds of your fall until your back is on the ground, and until your knees are.
const LANDS: [f32; 2] = [0.62, 0.55];
/// How fast it goes: the blow, the air, and after that. The blow is only a moment.
const PACE: [f32; 3] = [0.06, 0.40, 0.85];
const BLOW: f32 = 0.10;
/// The candle goes out when it hits the ground, or a while after your knees do.
const DARK: [f32; 2] = [0.74, 1.35];
/// After this the numbers come, and the camera only drifts on.
const OVER: f32 = 3.0;
/// The camera needs so long to leave your eyes.
const LEAVES: f32 = 0.34;

pub struct Ending {
    /// Real seconds, and seconds of the fall.
    age: f32,
    fall: f32,
    pub sim: Sim,
    kneels: bool,
    eye: Vec3,
    look: (f32, f32),
    fov: f32,
    /// Where you stood, where you end up, and where whoever did it is.
    from: Vec3,
    to: Vec3,
    /// Where your face points at the end.
    yaw: f32,
    /// How long the way down is, if you were in the air.
    slow: f32,
    fists: bool,
    /// What was heard already.
    heard: [bool; 3],
    skipped: bool,
}

fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// Fast first, and then it settles.
fn out(x: f32) -> f32 {
    1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(3)
}
/// Falls from 1 to 0, and jumps once more, a little.
fn drop(t: f32) -> f32 {
    if t < 1.0 { 1.0 - t * t } else { (1.0 - ((t - 1.0) / 0.16 - 1.0).powi(2)).max(0.0) * 0.07 * (t < 1.32) as u8 as f32 }
}

impl Ending {
    /// None if you didn't die.
    pub fn new(sim: &Sim, view: &View, look: (f32, f32), fov: f32) -> Option<Ending> {
        let Phase::Over(end @ (End::Killed | End::Unmasked)) = sim.run.as_ref()?.phase else { return None };
        let kneels = end == End::Unmasked;
        let mut sim = sim.clone();
        sim.events.clear();
        // Nothing hangs in the air, and nobody goes on hitting you.
        sim.balls.clear();
        sim.teeth.clear();
        let from = sim.player.pos;
        let ahead = Vec3::new(-look.0.sin(), 0.0, -look.0.cos());
        let who = if kneels { sim.run.as_ref()?.neighbour.map(|n| n.at) } else { view.hurts.last().map(|h| h.0) };
        let towards = who.map_or(ahead, |w| (w - from).with_y(0.0).normalize_or(ahead));
        // Back, as far as there's room.
        let room = sim.solid.ray(from + Vec3::Y * 0.9, -towards, 3.6).0;
        let far = if kneels { 0.0 } else { (room - 1.9).clamp(0.0, 1.5) };
        let mut to = from - towards * far;
        let (down, floor) = sim.solid.ray(to + Vec3::Y * 0.9, Vec3::NEG_Y, 14.0);
        let deep = if floor.is_some() { down - 0.9 } else { 0.0 };
        to.y -= deep;
        (sim.player.vel, sim.player.sliding, sim.player.slamming) = (Vec3::ZERO, false, false);
        for e in &mut sim.enemies {
            e.vel = Vec3::ZERO;
        }
        let eye = sim.player.eye(&sim.data.movement);
        let fists = sim.weapon().is_some_and(|w| w.model == "gauntlets");
        Some(Ending { age: 0.0, fall: 0.0, kneels, eye, look, fov, from, to, yaw: angles_to(towards).0, slow: 1.0 + (deep.max(0.0) / 6.0).min(1.0), fists, heard: [false; 3], skipped: false, sim })
    }

    /// How fast everything goes now.
    pub fn pace(&self) -> f32 {
        if self.age < BLOW { PACE[0] } else if self.fall < LANDS[self.kneels as usize] * self.slow * 1.05 { PACE[1] } else { PACE[2] }
    }

    pub fn step(&mut self, view: &mut View, snd: &mut Sounds, dt: f32) {
        self.age += dt;
        self.fall += dt * self.pace();
        let i = self.kneels as usize;
        // How far down, with 1 on the ground.
        let t = self.fall / (LANDS[i] * self.slow);
        let dark = self.fall / self.slow > DARK[i];
        for (n, now) in [t >= 1.0, t >= 1.22 && !self.kneels && !self.fists, dark].into_iter().enumerate() {
            if now && !self.heard[n] && !self.skipped {
                self.heard[n] = true;
                match n {
                    0 => {
                        snd.play("landed", 1.0, 0.72);
                        snd.play("crash", 0.55, 0.8);
                        view.thud(self.to, if self.kneels { 12 } else { 30 });
                    }
                    1 => snd.play("clang", 0.45, 0.9),
                    _ => snd.play("snuffed", 0.9, 0.9),
                }
            }
        }
        self.crowd(dt * self.pace().max(0.5));
        view.fallen = Some(self.body());
        self.sim.player.pos = self.from.lerp(self.to, soft(t));
    }

    /// They come a few steps closer to look, and stop around you.
    fn crowd(&mut self, dt: f32) {
        let me = self.to;
        let all: Vec<(u32, Vec3)> = self.sim.enemies.iter().filter(|e| e.alive()).map(|e| (e.id, e.pos)).collect();
        let kinds = self.sim.data.clone();
        for e in self.sim.enemies.iter_mut().filter(|e| e.alive() && !e.calm()) {
            if !e.on_ground {
                let (t, floor) = self.sim.solid.ray(e.pos + Vec3::Y * 0.3, Vec3::NEG_Y, 30.0);
                e.pos.y -= (dt * 6.0).min((t - 0.3).max(0.0));
                e.on_ground = floor.is_none() || t < 0.32;
                continue;
            }
            let d = (me - e.pos).with_y(0.0);
            let (far, wide) = (d.length(), kinds.enemies.get(&e.kind).map_or(1.0, |k| k.width));
            let to = d.normalize_or_zero();
            let free = all.iter().all(|(id, at)| *id == e.id || (*at - e.pos - to * 0.6).with_y(0.0).length() > 0.9);
            let goes = far > 2.1 + wide && far < 13.0 && free && e.down <= 0.0 && (me.y - e.pos.y).abs() < 0.6 && kinds.enemies.get(&e.kind).is_some_and(|k| k.speed > 0.0);
            e.vel = if goes { to * 1.1 } else { Vec3::ZERO };
            e.pos += e.vel * dt;
            if far < 13.0 {
                e.yaw += angle_diff(angles_to(d).0, e.yaw) * (dt * 5.0).min(1.0);
            }
        }
    }

    fn body(&self) -> Fallen {
        let i = self.kneels as usize;
        let t = self.fall / (LANDS[i] * self.slow);
        let along = self.from.lerp(self.to, soft(t)).with_y(self.to.y);
        let high = (self.from.y - self.to.y).max(0.0) * drop(t).min(1.0);
        let turn = self.look.0 + angle_diff(self.yaw, self.look.0) * out(t * 2.0);
        let q = Quat::from_rotation_y(turn);
        let dark = soft((self.fall / self.slow - DARK[i]) / 0.12);
        // Where the two things land, from where you end up: to the side and behind your head.
        let (hand, held) = (q * Vec3::new(0.34, 1.12, -0.55), Quat::from_rotation_y(turn));
        let toss = |from: Vec3, to: Vec3, up: f32, t: f32| {
            let k = t.min(1.0);
            let way = self.from.lerp(self.to, soft(t)).with_y(self.from.y) + from;
            let end = self.to + q * to;
            way.lerp(end, k * k * 0.4 + k * 0.6).with_y(end.y + (way.y - end.y) * (1.0 - k * k).max(0.0) + up * 4.0 * k * (1.0 - k) + drop(t.max(1.0)) * 0.9 * (t >= 1.0) as u8 as f32)
        };
        if self.kneels {
            let down = soft(t);
            // Your hands go up to where the mask was, and sink again.
            let shame = soft((t - 0.6) / 0.8) * (1.0 - 0.35 * soft((t - 2.6) / 2.0));
            let sag = soft((t - 1.0) / 2.5);
            let wt = t / 0.95;
            return Fallen {
                down,
                kneels: true,
                feet: along + Vec3::Y * high,
                floor: self.to.y,
                yaw: turn,
                tilt: 0.05 * sag,
                nod: -0.75 * soft((t - 0.5) / 1.2),
                arms: [(1.95 * shame, -0.24 * shame + 0.12), (1.88 * shame, -0.24 * shame + 0.12)],
                weapon: Some((toss(hand, Vec3::new(0.78, 0.07, -0.42), 0.05, wt), held * Quat::from_rotation_y(-0.9 * soft(wt)) * Quat::from_rotation_z(-1.45 * soft(wt)))),
                candle: (toss(q * Vec3::new(-0.34, 1.0, -0.55), Vec3::new(-0.62, 0.02, -0.75), 0.0, wt), Quat::from_rotation_y(turn)),
                out: dark,
                limp: soft((t - 0.7) / 0.6),
            };
        }
        // Thrown off your feet: up first, then your back hits the ground, and the arms a moment later.
        let hop = 0.62 * 4.0 * t.min(1.0) * (1.0 - t.min(1.0)) + if t > 1.0 { drop(t) } else { 0.0 };
        let late = soft((t - 0.95) / 0.35);
        let wild = (t.min(1.0) * std::f32::consts::PI).sin();
        let wt = t / 1.22;
        let ct = t / 1.18;
        Fallen {
            down: out(t * 0.92 + 0.04),
            kneels: false,
            feet: along + Vec3::Y * (high + hop),
            floor: self.to.y,
            yaw: turn,
            tilt: 0.10 * wild,
            nod: 0.55 * wild - 0.30 * late,
            arms: [(-0.5 * wild + 0.12 * late, 0.5 + 1.5 * wild + 0.75 * late), (0.7 * wild - 0.10 * late, 0.4 + 1.9 * wild + 1.25 * late)],
            weapon: Some((
                toss(hand, Vec3::new(1.25, 0.07, 0.95), 0.75, wt),
                held * Quat::from_rotation_y(-5.2 * soft(wt)) * Quat::from_rotation_x(4.0 * (1.0 - soft(wt)) * wild) * Quat::from_rotation_z(-1.45 * soft(wt)),
            )),
            candle: (
                toss(q * Vec3::new(-0.34, 1.0, -0.55), Vec3::new(-1.05, 0.10, 0.55), 0.55, ct) + q * Vec3::new(-0.35, 0.0, 0.12) * out((ct - 1.0) / 1.4),
                Quat::from_rotation_y(turn + 0.5 + 0.9 * out((ct - 1.0) / 1.4)) * Quat::from_rotation_z(1.50 * soft(ct) + 6.28 * soft(ct)),
            ),
            out: dark,
            limp: soft((wt - 0.7) / 0.4),
        }
    }

    /// The numbers may come.
    pub fn done(&self) -> bool {
        self.skipped || self.age > OVER
    }
    pub fn skip(&mut self) {
        self.skipped = true;
        // Everything has landed.
        self.age = self.age.max(OVER);
        self.fall = self.fall.max(3.0 * self.slow);
    }

    pub fn lens(&self) -> Lens {
        let i = self.kneels as usize;
        let me = self.from.lerp(self.to, soft(self.fall / (LANDS[i] * self.slow)));
        // What it looks at: your chest, and later all of you.
        let q = (self.age / OVER).min(1.0) + (self.age - OVER).max(0.0) * 0.012;
        let turn = Quat::from_rotation_y(self.yaw);
        let mid = if self.kneels { me + Vec3::Y * (1.15 - 0.35 * soft(q * 2.0)) } else { me + turn * Vec3::Z * 0.55 * soft(q * 2.5) + Vec3::Y * (1.1 - 0.85 * soft(q * 2.2)) };
        // Around you, and up. The angle is from where your face points.
        let (a, far, up, tilt) = if self.kneels {
            (0.75 - 1.15 * q, 3.2 - 0.9 * soft(q), 0.05 + 0.75 * soft(q), 0.20 - 0.34 * soft(q))
        } else {
            (0.85 + 1.9 * soft(q * 0.95), 3.5 - 0.7 * soft(q), 0.35 * (1.0 - q) + 2.6 * soft((q - 0.30) / 0.75), -0.34 + 0.60 * soft(q))
        };
        let side = Quat::from_rotation_y(self.yaw + a) * Vec3::NEG_Z * far + Vec3::Y * up;
        let d = side.normalize();
        // Never inside a wall, and never under the ground.
        let room = self.sim.solid.ray(mid, d, side.length() + 0.3).0 - 0.3;
        let mut at = mid + d * side.length().min(room.max(0.6));
        at.y = at.y.max(me.y + 0.22);
        // It leaves your eyes fast.
        let k = out((self.age - BLOW) / LEAVES);
        let at = self.eye.lerp(at, k);
        let (yaw, pitch) = angles_to(mid - at);
        let hit = (-(self.age - BLOW).max(0.0) * 7.0).exp() * (self.age < 1.0) as u8 as f32;
        // The ground shakes when you hit it.
        let since = self.fall - LANDS[i] * self.slow;
        let shakes = if since > 0.0 && !self.skipped { (-since * 8.0).exp() * 0.028 } else { 0.0 };
        let turned = soft((self.age - BLOW) / (LEAVES * 0.75));
        Lens {
            at,
            yaw: self.look.0 + angle_diff(yaw, self.look.0) * turned,
            pitch: self.look.1 + (pitch - self.look.1) * turned + 0.22 * hit * (1.0 - turned) + shakes * (self.age * 71.0).sin(),
            tilt: tilt * k + 0.25 * hit * (1.0 - k) + shakes * (self.age * 57.0).sin(),
            fov: self.fov + (78.0 - self.fov) * k + 14.0 * hit,
            light: 1.0 + 0.7 * k - 0.85 * self.dark(),
            fog: 1.0 + 0.4 * k,
            you: k > 0.25,
        }
    }
    fn dark(&self) -> f32 {
        soft((self.fall / self.slow - DARK[self.kneels as usize]) / 0.5)
    }

    /// A flash of the blow, and then the colours go with the light.
    pub fn polish(&self, f: &mut Finish) {
        let hit = (1.0 - self.age / 0.16).max(0.0);
        let (gone, dark) = (soft(self.age / 1.2), self.dark());
        f.saturation *= 1.0 - 0.30 * gone - 0.30 * dark;
        f.contrast *= 1.0 + 0.10 * gone + 0.35 * hit;
        f.film[1] += 0.3 * gone;
        f.lines = 0.0;
        f.edge[3] *= 0.3;
        let tint = if self.kneels { [0.86, 0.96, 1.16] } else { [1.18, 0.88, 0.84] };
        for (w, k) in f.wash.iter_mut().zip(tint) {
            *w *= (1.0 + (k - 1.0) * gone) * (1.0 + 0.8 * hit);
        }
    }

    /// Two torn strips of ink, as crooked as the picture.
    pub fn draw(&self, hud: &Hud) {
        let on = soft((self.age - BLOW) / 0.25) * (1.0 - soft((self.age - OVER) / 0.3));
        if on <= 0.0 {
            return;
        }
        let high = hud.h * 0.105 * on;
        for (y, k) in [(0.0, 1.0f32), (hud.h, -1.0)] {
            turned(hud.w * 0.5, y, if self.kneels { 1.8 } else { -2.4 }, 1.0, || {
                let long = hud.w * 1.2;
                hud.block(hud.w * 0.5 - long * 0.5, y + if k > 0.0 { -hud.h * 0.3 } else { -high }, long, hud.h * 0.3 + high, INK, 1.0);
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fall_ends_on_the_ground_and_stays_there() {
        assert!((drop(0.0) - 1.0).abs() < 1e-4 && drop(1.0).abs() < 1e-3 && drop(2.0) == 0.0);
        assert!((100..132).all(|i| (0.0..0.08).contains(&drop(i as f32 / 100.0))));
        // The candle is dark, and you lie there, before the numbers come.
        for i in 0..2 {
            let air = LANDS[i] * 1.05;
            let real = BLOW + air / PACE[1] + (DARK[i] - air).max(0.0) / PACE[2];
            assert!(real < OVER, "{real}");
        }
    }
}
