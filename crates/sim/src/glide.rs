//! The three pieces built on top of the old gear: Flayed Kite, Bone Stilts and Pallbearers.
//! All numbers are in `data/items.toml`.

use crate::data::Movement;
use crate::items::much;
use crate::player::{Input, flat};
use crate::run::Run;
use crate::world::{Event, Sim};
use crate::{DT, look_dir};
use glam::Vec3;

/// What these pieces remember from one step to the next.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// The kite is open and holding you.
    pub gliding: bool,
    /// Pallbearers: the way you are being carried, how far is left, how high, and how fast.
    pub carry: Option<Carry>,
}

#[derive(Clone, Debug)]
pub struct Carry {
    pub dir: Vec3,
    pub left: f32,
    pub high: f32,
    pub speed: f32,
}

impl Run {
    /// Bone Stilts: nobody can grab your ankles.
    pub fn ankles_safe(&self) -> bool {
        self.item("bone_stilts")
    }
}

/// A new room: nothing is carrying you, and the kite is folded.
pub(crate) fn enter(sim: &mut Sim) {
    if let Some(r) = &mut sim.run {
        r.glide = State::default();
    }
}

/// Before you move: the kite, the carry, and the height of Bone Stilts.
pub(crate) fn before(sim: &mut Sim, input: &Input, pressed: u8, m: &mut Movement) {
    let data = sim.data.clone();
    let Some(r) = &mut sim.run else {
        sim.player.lift = 0.0;
        sim.player.no_slide = false;
        return;
    };
    let stilt = r.item("bone_stilts");
    sim.player.lift = if stilt { much(&data, "bone_stilts", 0) } else { 0.0 };
    sim.player.no_slide = stilt;

    // Pallbearers: the crowd carries you where you look. Jump to get off.
    if let Some(carry) = r.glide.carry.clone() {
        let p = &mut sim.player;
        if pressed & Input::JUMP != 0 {
            r.glide.carry = None;
            let speed = flat(p.vel).length().max(carry.speed);
            p.vel = carry.dir * speed + Vec3::Y * m.jump.speed;
            (p.on_ground, p.sliding, p.slamming) = (false, false, false);
            p.peak = p.pos.y;
            p.since_ground = 9.0;
            sim.events.push(Event::Jump { from_slide: false, perfect: false });
            return;
        }
        let dir = flat(look_dir(input.yaw, 0.0)).normalize_or(carry.dir);
        let speed = carry.speed;
        let left = carry.left - speed * DT;
        let rise = ((carry.high - p.pos.y) * 12.0).clamp(-8.0, 8.0);
        p.vel = Vec3::new(dir.x * speed, rise, dir.z * speed);
        (p.on_ground, p.sliding, p.slamming) = (false, false, false);
        p.since_ground = 9.0;
        p.peak = p.pos.y.max(p.peak);
        m.air.gravity = 0.0;
        if left <= 0.0 {
            r.glide.carry = None;
        } else if let Some(c) = &mut r.glide.carry {
            c.dir = dir;
            c.left = left;
        }
        return;
    }

    // Flayed Kite: hold jump while falling, and you fly.
    if !r.item("flayed_kite") {
        r.glide.gliding = false;
        return;
    }
    let p = &mut sim.player;
    let open = input.has(Input::JUMP) && !input.has(Input::SLIDE) && !p.on_ground && !p.slamming;
    if !open {
        r.glide.gliding = false;
        return;
    }
    // It only opens while you are going down. Once open it stays while you hold jump.
    if !r.glide.gliding && p.vel.y > 0.0 {
        return;
    }
    r.glide.gliding = true;
    let speed = p.vel.length();
    // Too slow and looking up does nothing: it levels you out, and you still come down.
    let pitch = if input.pitch > 0.0 && speed < much(&data, "flayed_kite", 6) { 0.0 } else { input.pitch };
    let look = look_dir(input.yaw, pitch);
    if speed > 0.01 {
        // Turn your way toward where you look, keeping the speed you had.
        let dir = p.vel / speed;
        let rate = (much(&data, "flayed_kite", 1) * DT).clamp(0.0, 1.0);
        let want = dir.lerp(look, rate);
        if want.length_squared() > 1e-8 {
            p.vel = want.normalize() * speed;
        }
    }
    // Looking down dives and gives speed, up to the most the kite can take.
    if input.pitch < 0.0 {
        let cap = much(&data, "flayed_kite", 3).max(speed);
        if speed < cap {
            let down = (-input.pitch / 1.55).clamp(0.0, 1.0);
            p.vel += look * (much(&data, "flayed_kite", 2) * down * DT);
            let now = p.vel.length();
            if now > cap {
                p.vel *= cap / now;
            }
        }
    }
    // A little air always takes some of it away, so you always come down.
    let drag = (1.0 - much(&data, "flayed_kite", 4) * DT).clamp(0.0, 1.0);
    p.vel *= drag;
    // Height never comes from nothing: the kite never rises above the highest point you reached.
    let g = much(&data, "flayed_kite", 0);
    let up = (2.0 * g * (p.peak - p.pos.y).max(0.0)).sqrt();
    if p.vel.y > up {
        p.vel.y = up;
    }
    m.air.gravity = g;
}

/// After you moved: holding Ctrl over people hands you to Pallbearers.
pub(crate) fn catch(sim: &mut Sim, input: &Input) {
    let data = sim.data.clone();
    if !sim.run.as_ref().is_some_and(|r| r.item("pallbearers") && r.glide.carry.is_none()) || !input.has(Input::SLIDE) {
        return;
    }
    let feet = sim.player.pos;
    if sim.player.on_ground || sim.player.vel.y > -2.0 {
        return;
    }
    let s = &data.movement.slam;
    let landing = sim.enemies.iter().filter(|e| e.alive() && !e.grabbed).any(|e| {
        let d = &data.enemies[&e.kind];
        let side = e.beside(d, feet);
        let high = if e.tip.is_some_and(|t| t.landed) { d.width } else { d.height };
        let above = feet.y - (e.pos.y + high);
        side < d.width * 0.5 + s.reach && above < 0.4 && above > -high * 0.8
    });
    if !landing {
        return;
    }
    let around = much(&data, "pallbearers", 0);
    let mut count = 0u32;
    let mut high = 0.0f32;
    for e in sim.enemies.iter().filter(|e| e.alive() && !e.grabbed) {
        let d = &data.enemies[&e.kind];
        let to = flat(e.pos - feet);
        if to.length() < around && (e.pos.y - feet.y).abs() < 2.6 {
            count += 1;
            high = high.max(e.pos.y + d.height);
        }
    }
    if count == 0 {
        return;
    }
    let most = much(&data, "pallbearers", 4).max(1.0) as u32;
    let count = count.min(most);
    let high = high.max(feet.y) + much(&data, "pallbearers", 2);
    let dir = flat(look_dir(input.yaw, 0.0)).normalize_or(Vec3::NEG_Z);
    let left = count as f32 * much(&data, "pallbearers", 1);
    let speed = much(&data, "pallbearers", 3);
    if let Some(r) = &mut sim.run {
        r.glide.carry = Some(Carry { dir, left, high, speed });
    }
    let p = &mut sim.player;
    p.vel.y = 0.0;
    (p.on_ground, p.sliding, p.slamming) = (false, false, false);
    p.since_ground = 9.0;
    let at = p.pos;
    sim.events.push(Event::Carried { at });
}
