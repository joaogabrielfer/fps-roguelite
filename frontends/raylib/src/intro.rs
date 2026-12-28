//! Short intros before bosses and small bosses: a closer camera, one thing they do, and their name.
//! The rules hold everything still (see sim::intro); this only draws the moment.

use crate::gfx::{Finish, Loose, Paint, hex};
use crate::hud::{Hud, INK, PAPER};
use crate::print::turned;
use crate::view::Lens;
use glam::{EulerRot, Mat4, Quat};
use sim::boss::Kind;
use sim::enemy::Enemy;
use sim::intro::{Intro, Who};
use sim::{Sim, Vec3, angle_diff, angles_to};

fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

pub fn active(sim: &Sim) -> Option<&Intro> {
    sim.run.as_ref().filter(|r| sim::intro::on(r))?.intro.as_ref()
}

fn actor<'a>(sim: &'a Sim, who: Who) -> Option<&'a Enemy> {
    let r = sim.run.as_ref()?;
    let id = match who {
        Who::Judges => return r.boss.as_ref().and_then(|b| b.who.first()).and_then(|id| sim.enemy(*id)),
        Who::Entrudo => {
            let b = r.boss.as_ref()?;
            match &b.kind {
                Kind::Flood(f) => f.barrel,
                _ => *b.who.first()?,
            }
        }
        Who::King => {
            let b = r.boss.as_ref()?;
            match &b.kind {
                Kind::King(k) => k.king,
                _ => *b.who.first()?,
            }
        }
        Who::BigMouth | Who::Godmother | Who::Triplets => r.small.as_ref()?.id,
    };
    sim.enemy(id)
}

fn judges_center(sim: &Sim) -> Vec3 {
    let Some(b) = sim.run.as_ref().and_then(|r| r.boss.as_ref()) else { return Vec3::ZERO };
    let mut sum = Vec3::ZERO;
    let mut n = 0.0;
    for id in &b.who {
        if let Some(e) = sim.enemy(*id) {
            sum += e.pos;
            n += 1.0;
        }
    }
    if n > 0.0 { sum / n } else { Vec3::ZERO }
}

/// Where the camera stands for this intro: in front of the actor, as close as is still clear.
fn shot(sim: &Sim, intro: &Intro, from: Vec3) -> (Vec3, Vec3, f32) {
    let side = |dir: Vec3| Vec3::new(-dir.z, 0.0, dir.x);
    let free = |target: Vec3, dir: Vec3, side: Vec3, tries: &[(f32, f32, f32)]| -> Vec3 {
        for &(dist, off, up) in tries {
            let at = target + dir * dist + side * off + Vec3::Y * up;
            let to = target - at;
            let far = to.length();
            if far < 0.2 || sim.solid.inside(at, Vec3::splat(0.22)).is_some() {
                continue;
            }
            if sim.solid.ray(at, to / far, far.max(0.1)).1.is_none() {
                return at;
            }
        }
        target + dir * tries[0].0 + side * tries[0].1 + Vec3::Y * tries[0].2
    };
    match intro.who {
        Who::Judges => {
            let c = judges_center(sim);
            let target = c + Vec3::Y * 1.35;
            let dir = (from.with_y(target.y) - target).with_y(0.0).normalize_or(Vec3::Z);
            let s = side(dir);
            let tries = [(12.5, 1.0, -1.9), (11.4, 0.8, -1.7), (14.0, 1.2, -2.1), (12.5, -1.0, -1.9), (11.0, 0.0, -1.5)];
            (free(target, dir, s, &tries), target, 58.0)
        }
        Who::Entrudo => {
            let Some(e) = actor(sim, Who::Entrudo) else { return (from, from + sim.player.look(), 58.0) };
            let target = e.pos + Vec3::Y * 1.75;
            let dir = (from.with_y(target.y) - target).with_y(0.0).normalize_or(Vec3::Z);
            let s = side(dir);
            let tries = [(10.5, -2.0, 0.8), (9.2, -1.6, 0.6), (12.0, -2.2, 1.0), (10.5, 2.0, 0.8), (9.0, 0.0, 0.5)];
            (free(target, dir, s, &tries), target, 58.0)
        }
        Who::King => {
            let Some(e) = actor(sim, Who::King) else { return (from, from + sim.player.look(), 52.0) };
            let target = e.pos + Vec3::Y * 2.25;
            let dir = (from.with_y(target.y) - target).with_y(0.0).normalize_or(Vec3::Z);
            let s = side(dir);
            let tries = [(10.0, 2.6, -0.5), (8.8, 2.2, -0.4), (11.5, 2.8, -0.4), (10.0, -2.6, -0.5), (8.5, 1.4, -0.2)];
            (free(target, dir, s, &tries), target, 52.0)
        }
        Who::BigMouth => {
            let Some(e) = actor(sim, Who::BigMouth) else { return (from, from + sim.player.look(), 56.0) };
            let target = e.pos + Vec3::Y * 2.15;
            let dir = (from.with_y(target.y) - target).with_y(0.0).normalize_or(Vec3::Z);
            let s = side(dir);
            let tries = [(9.2, 0.8, -0.2), (8.0, 0.6, -0.1), (10.4, 1.0, 0.0), (9.2, -0.8, -0.2), (7.8, 0.0, -0.3)];
            (free(target, dir, s, &tries), target, 64.0)
        }
        Who::Godmother => {
            let Some(e) = actor(sim, Who::Godmother) else { return (from, from + sim.player.look(), 54.0) };
            let target = e.pos + Vec3::Y * 2.25;
            let dir = (from.with_y(target.y) - target).with_y(0.0).normalize_or(Vec3::Z);
            let s = side(dir);
            let tries = [(8.4, 1.0, -0.2), (7.4, 0.8, -0.1), (9.6, 1.1, 0.0), (8.4, -1.0, -0.2), (7.0, 0.0, -0.3)];
            (free(target, dir, s, &tries), target, 54.0)
        }
        Who::Triplets => {
            let Some(e) = actor(sim, Who::Triplets) else { return (from, from + sim.player.look(), 58.0) };
            let target = e.pos + Vec3::Y * 1.75;
            let dir = (from.with_y(target.y) - target).with_y(0.0).normalize_or(Vec3::Z);
            let s = side(dir);
            let tries = [(6.6, 0.35, -0.1), (5.7, 0.3, 0.0), (7.6, 0.5, 0.2), (6.6, -0.35, -0.1), (5.5, 0.0, -0.2)];
            (free(target, dir, s, &tries), target, 58.0)
        }
    }
}

/// The camera during an intro: your view eases closer to whoever is on stage.
pub fn lens(sim: &Sim, look: (f32, f32), base_fov: f32) -> Option<Lens> {
    let intro = active(sim)?;
    let m = sim.movement();
    let eye = sim.player.eye(m);
    let (shot_at, target, shot_fov) = shot(sim, intro, eye);
    let q = soft(intro.age / 0.72);
    // A slow push in while it holds, and a small kick if a ball of wax reaches the glass.
    let hold = soft((intro.age - 0.72) / 1.4);
    let mut at = target + (shot_at - target) * (1.0 - 0.055 * hold);
    let shake = match intro.who {
        Who::Entrudo => {
            let hit = (intro.age - 2.02).max(0.0);
            if intro.age >= 2.02 { (-hit * 8.0).exp() * 0.10 } else { 0.0 }
        }
        _ => 0.0,
    };
    if shake > 0.0 {
        at += Vec3::new((intro.age * 71.0).sin(), (intro.age * 53.0).sin(), (intro.age * 61.0).cos()) * shake;
    }
    let at = eye.lerp(at, q);
    let (yaw, pitch) = angles_to(target - at);
    let yaw = look.0 + angle_diff(yaw, look.0) * q;
    let pitch = look.1 + (pitch - look.1) * q;
    let fov = base_fov + (shot_fov - base_fov) * q - shake * 40.0;
    // Those who stand in a dark corner get more light on them.
    let bright = match intro.who {
        Who::Judges | Who::King | Who::BigMouth => 0.38,
        Who::Entrudo | Who::Godmother | Who::Triplets => 1.3,
    };
    Some(Lens {
        at,
        yaw,
        pitch,
        tilt: (0.018 * (intro.age * 1.9).sin() + 0.010 * (intro.age * 3.1).cos()) * q,
        fov,
        light: 1.0 + bright * q,
        fog: 1.0,
        you: false,
    })
}

/// The picture behind the name: a little more contrast, and none of the fight's speed lines.
pub fn polish(sim: &Sim, finish: &mut Finish) {
    if active(sim).is_none() {
        return;
    }
    finish.lines = 0.0;
    finish.edge[3] = 0.0;
    finish.contrast *= 1.05;
    finish.saturation *= 0.94;
    finish.film[1] += 0.14;
}

/// Their name, painted on once the action has begun.
pub fn draw(hud: &Hud, sim: &Sim) -> bool {
    let Some(i) = active(sim) else { return false };
    let at = i.seconds * 0.47;
    let t = i.age - at;
    if t < 0.0 {
        return true;
    }
    let gone = ((i.seconds - i.age) / 0.16).clamp(0.0, 1.0);
    let show = (t / 0.12).clamp(0.0, 1.0) * gone;
    let size = 1.0 + 1.1 * (1.0 - (t / 0.15).min(1.0)).powi(2) + 0.03 * t;
    let (x, y) = (hud.w * 0.5, hud.h * 0.74);
    let tall = hud.px(118.0);
    turned(x, y, -3.2, size, || {
        hud.print.number("Shrikhand", &i.name, x, y, tall, if t < 0.06 { [255, 250, 232] } else { PAPER }, INK, show);
    });
    // A short line under the name, like a marquee.
    let wide = hud.w * 0.24 * soft(t / 0.22) * gone;
    if wide > 1.0 {
        let u = hud.u as f32;
        for (dx, dy, c) in [(0.0, 0.0, INK), (1.2 * u, 1.6 * u, [242, 182, 50])] {
            hud.block(x - wide * 0.5 + dx, y + tall * 0.57 + dy, wide, 2.4 * u, c, 1.0);
        }
    }
    true
}

/// The King's float coasts to a stop during his intro.
pub fn float_offset(sim: &Sim) -> Vec3 {
    let Some(i) = active(sim) else { return Vec3::ZERO };
    if i.who != Who::King {
        return Vec3::ZERO;
    }
    let Some(d) = sim.data.maps.get(&sim.map).and_then(|m| m.room.as_ref()).and_then(|r| r.boss.as_ref()).and_then(|b| b.king.as_ref()) else {
        return Vec3::ZERO;
    };
    d.way.normalize_or_zero() * (1.8 * (1.0 - soft(i.age / 0.5)))
}

/// Everything that rides on the King's float stops with it, and keeps its place on it.
pub fn enemy_offset(sim: &Sim, e: &Enemy) -> Vec3 {
    let Some(i) = active(sim) else { return Vec3::ZERO };
    if i.who != Who::King {
        return Vec3::ZERO;
    }
    let Some(d) = sim.data.maps.get(&sim.map).and_then(|m| m.room.as_ref()).and_then(|r| r.boss.as_ref()).and_then(|b| b.king.as_ref()) else {
        return Vec3::ZERO;
    };
    if e.kind == d.king || e.kind == d.cart { float_offset(sim) } else { Vec3::ZERO }
}

/// Makes the barrel face the camera during its intro, so it spits at you and not at a wall.
pub fn face_camera(sim: &Sim, e: &Enemy, at: Vec3, eye: Vec3, yaw: f32) -> f32 {
    match active(sim) {
        Some(i) if i.who == Who::Entrudo && e.kind == "barrel" => angles_to(eye - at).0,
        _ => yaw,
    }
}

/// The thing the Entrudo is: how high it has shot up from the water.
fn barrel_lift(age: f32) -> f32 {
    let up = soft((age - 0.55) / 0.38);
    let down = soft((age - 2.06) / 0.42);
    1.35 * up * (1.0 - down)
}

/// What a one-piece thing does in its intro.
pub fn thing_pose(sim: &Sim, e: &Enemy) -> (f32, Vec3) {
    let Some(i) = active(sim) else { return (0.0, Vec3::ZERO) };
    if i.who != Who::Entrudo || e.kind != "barrel" {
        return (0.0, Vec3::ZERO);
    }
    let lift = barrel_lift(i.age);
    let sway = (i.age * 5.2).sin() * 0.06 * soft(i.age / 0.6);
    (lift, Vec3::new(sway, 0.0, sway * 0.6))
}

/// How a person stands during their intro. The same ordinary body, given one clear thing to do.
#[allow(clippy::too_many_arguments)]
pub fn pose(sim: &Sim, e: &Enemy, lean: &mut Vec3, lift: &mut f32, left: &mut (f32, f32), right: &mut (f32, f32), puffed: &mut f32, warn: &mut f32) {
    let Some(i) = active(sim) else { return };
    let age = i.age;
    let r = sim.run.as_ref().unwrap();
    match i.who {
        Who::Judges => {
            if !r.boss.as_ref().is_some_and(|b| b.who.contains(&e.id)) {
                return;
            }
            // All three put their signs up at the same moment.
            let up = soft((age - 1.55) / 0.22) * (1.0 - soft((age - 2.35) / 0.18));
            right.0 = right.0 * (1.0 - up) + 0.45 * up;
            right.1 = right.1 * (1.0 - up) + 2.35 * up;
            left.0 = left.0 * (1.0 - up) + 0.15 * up;
            left.1 = left.1 * (1.0 - up) - 0.10 * up;
            lean.x += -0.08 * up;
            *warn = warn.max(0.18 * up);
        }
        Who::King => {
            if !r.boss.as_ref().is_some_and(|b| b.who.contains(&e.id)) {
                return;
            }
            // He sits straight; one hand goes up to straighten the crown.
            let straight = soft((age - 1.32) / 0.35);
            let reach = soft((age - 1.05) / 0.28) * (1.0 - soft((age - 1.85) / 0.25));
            lean.z = lean.z * (1.0 - straight) + 0.13 * (1.0 - straight) + (age * 1.7).sin() * 0.015;
            lean.x = lean.x * (1.0 - straight) - 0.05 * (1.0 - straight);
            left.0 = left.0 * (1.0 - reach) + 0.22 * reach;
            left.1 = left.1 * (1.0 - reach) + 2.92 * reach;
            right.0 = right.0 * (1.0 - reach) + 0.65 * reach;
            right.1 = right.1 * (1.0 - reach) + 0.15 * reach;
        }
        Who::BigMouth => {
            if r.small.as_ref().is_none_or(|s| s.id != e.id) {
                return;
            }
            let inhale = soft((age - 0.22) / 1.35);
            *puffed = 1.0 + 0.22 * inhale + 0.012 * (age * 9.0).sin() * inhale;
            lean.x = lean.x * (1.0 - inhale) - 0.13 * inhale;
            lean.z += 0.02 * (age * 4.6).sin() * inhale;
            left.0 = left.0 * (1.0 - inhale) - 0.35 * inhale;
            left.1 = left.1 * (1.0 - inhale) + 0.55 * inhale;
            right.0 = right.0 * (1.0 - inhale) - 0.35 * inhale;
            right.1 = right.1 * (1.0 - inhale) + 0.55 * inhale;
            *warn = warn.max(0.18 * inhale);
        }
        Who::Godmother => {
            if r.small.as_ref().is_none_or(|s| s.id != e.id) {
                return;
            }
            let down = soft((age - 0.85) / 0.5);
            lean.x += 0.06 * down;
            *lift = *lift - 0.03 * down * sim.data.enemies[&e.kind].height;
        }
        Who::Triplets => {
            if r.small.as_ref().is_none_or(|s| s.id != e.id) {
                return;
            }
            // Three heads under one cloth, shoving to be the one who looks.
            let fight = soft((age - 0.18) / 0.35) * (1.0 - soft((age - 2.35) / 0.2));
            let a = (age * 9.4).sin();
            let b = (age * 12.7 + 1.1).sin();
            lean.y += 0.10 * a * fight;
            lean.z += 0.07 * b * fight;
            left.0 = left.0 * (1.0 - fight) + (0.35 + 0.55 * a) * fight;
            left.1 = left.1 * (1.0 - fight) + (1.35 + 0.35 * b) * fight;
            right.0 = right.0 * (1.0 - fight) + (0.35 - 0.55 * a) * fight;
            right.1 = right.1 * (1.0 - fight) + (1.35 - 0.35 * b) * fight;
        }
        Who::Entrudo => {}
    }
}

/// What a head does during the intro, as extra yaw, pitch and roll on top of its small idle movement.
pub fn head_turn(sim: &Sim, e: &Enemy) -> (f32, f32, f32) {
    let Some(i) = active(sim) else { return (0.0, 0.0, 0.0) };
    let age = i.age;
    let r = sim.run.as_ref().unwrap();
    match i.who {
        Who::King if r.boss.as_ref().is_some_and(|b| b.who.contains(&e.id)) => {
            // Slowly turns his head to you, and his crown straightens with it.
            let turn = 0.72 * (1.0 - soft((age - 0.28) / 0.95));
            let straight = soft((age - 1.32) / 0.30);
            let roll = -0.24 * (1.0 - straight) + 0.025 * (age * 4.4).sin() * straight;
            (turn, -0.04 * (1.0 - turn / 0.72), roll)
        }
        Who::Godmother if r.small.as_ref().is_some_and(|s| s.id == e.id) => {
            let turn = 0.85 * (1.0 - soft((age - 0.18) / 0.85));
            let down = soft((age - 0.85) / 0.5);
            (turn, 0.09 * down, 0.03 * (age * 3.2).sin())
        }
        Who::BigMouth if r.small.as_ref().is_some_and(|s| s.id == e.id) => {
            let inhale = soft((age - 0.22) / 1.35);
            (-0.02 * (age * 3.1).sin(), -0.11 * inhale, 0.015 * (age * 4.0).sin() * inhale)
        }
        _ => (0.0, 0.0, 0.0),
    }
}

/// The three heads of the Triplets come apart from one another for their quarrel.
/// Gives each head's matrix and which existing head model it is.
pub fn triplet_heads(sim: &Sim, e: &Enemy, head: Mat4, big: Vec3) -> Option<Vec<(Mat4, usize)>> {
    let i = active(sim)?;
    if i.who != Who::Triplets || sim.run.as_ref()?.small.as_ref().is_none_or(|s| s.id != e.id) {
        return None;
    }
    let age = i.age;
    let fight = soft((age - 0.12) / 0.35);
    let a = (age * 9.4).sin() * fight;
    let b = (age * 12.7 + 1.1).sin() * fight;
    let squash = big / Vec3::new(big.x.max(0.01), 1.0, big.z.max(0.01)).max(Vec3::ONE);
    let place = |off: Vec3, turn: Quat, scl: f32| head * Mat4::from_translation(off) * Mat4::from_quat(turn) * Mat4::from_scale(Vec3::splat(scl) * squash);
    let center = place(
        Vec3::new(0.0 + 0.02 * a, 0.02 - 0.05 * b.abs(), 0.02 + 0.06 * a),
        Quat::from_euler(EulerRot::YXZ, 0.10 * a, 0.16 * b, 0.06 * (age * 3.2).sin()),
        0.80,
    );
    let left = place(
        Vec3::new(-0.44 - 0.08 * a.max(0.0), -0.20 + 0.05 * a.max(0.0), -0.10 + 0.14 * (age * 4.4).sin() * fight),
        Quat::from_euler(EulerRot::YXZ, 0.28 * (age * 7.6).sin() + 0.16, 0.08 * b, 8.0f32.to_radians() - 0.25 * b),
        0.70,
    );
    let right = place(
        Vec3::new(0.45 + 0.08 * b.max(0.0), -0.18 + 0.05 * b.max(0.0), -0.08 - 0.14 * (age * 4.4).sin() * fight),
        Quat::from_euler(EulerRot::YXZ, -0.28 * (age * 8.2 + 0.7).sin() - 0.16, -0.08 * a, -7.0f32.to_radians() + 0.25 * a),
        0.70,
    );
    // Center is head_1 (kind 1), left is head_0 (kind 0), right is head_2 (kind 2).
    Some(vec![(center, 1), (left, 0), (right, 2)])
}

/// The small face that looks out below the Godmother's giant head.
pub fn small_face(sim: &Sim, e: &Enemy, base: Mat4, _big: Vec3) -> Option<(Mat4, usize)> {
    let i = active(sim)?;
    if i.who != Who::Godmother || sim.run.as_ref()?.small.as_ref().is_none_or(|s| s.id != e.id) {
        return None;
    }
    let q = soft((i.age - 0.72) / 0.62);
    if q <= 0.0 {
        return None;
    }
    let at = Vec3::new(0.0, 1.02 - 0.12 * q, -0.30 - 0.32 * q);
    let turn = Quat::from_euler(EulerRot::YXZ, 0.35 * (1.0 - q), 0.04 * (i.age * 5.0).sin(), 0.06 * (i.age * 4.2).sin());
    let m = base * Mat4::from_scale_rotation_translation(Vec3::splat(0.34 + 0.07 * q), turn, at);
    Some((m, 0))
}

/// Things that only the picture does during an intro: lamps, bubbles, wax, flags in the wind.
pub fn effects(sim: &Sim, eye: Vec3, loose: &mut Loose) {
    let Some(i) = active(sim) else { return };
    let age = i.age;
    match i.who {
        Who::Judges => judges_lamps(sim, age, loose),
        Who::Entrudo => entrudo_water(sim, age, eye, loose),
        Who::BigMouth => big_mouth_wind(sim, age, eye, loose),
        _ => {}
    }
}

fn judges_lamps(sim: &Sim, age: f32, loose: &mut Loose) {
    let Some(room) = sim.data.maps.get(&sim.map).and_then(|m| m.room.as_ref()) else { return };
    let Some(j) = room.boss.as_ref().and_then(|b| b.judges.as_ref()) else { return };
    let Some(b) = sim.data.maps[&sim.map].boxes.iter().find(|b| b.id == j.stand) else { return };
    let top = b.at + Vec3::Y * b.size.y;
    for k in 0..9 {
        let x = -6.0 + k as f32 * 1.5;
        let at = top + Vec3::new(x, 0.38, 2.2 - 0.22);
        let light_at = 0.32 + k as f32 * 0.115;
        if age < light_at {
            // Still dark: cover the lamp that is always bright in the model.
            loose.orb(at, 0.17, 0.0, hex("#140d13"), Paint::Flat);
        } else {
            let grow = soft((age - light_at) / 0.14);
            let flick = 1.0 + 0.07 * (age * 17.0 + k as f32 * 2.1).sin();
            loose.orb(at + Vec3::Y * 0.03, (0.10 + 0.06 * grow) * flick, 0.0, hex("#ffd98a"), Paint::Glow);
            loose.orb(at, 0.055 * grow, 0.0, hex("#fff2c8"), Paint::Glow);
        }
    }
}

fn entrudo_water(sim: &Sim, age: f32, eye: Vec3, loose: &mut Loose) {
    let Some(e) = actor(sim, Who::Entrudo) else { return };
    // Around the barrel, wherever it stands.
    let mid = e.pos;
    let water = 0.055;
    let boil = 0.35 + 0.65 * soft(age / 0.7);
    // The square fills with dark, sluggish water that starts to boil.
    let n = 14;
    let half = 8.5;
    let wave = |x: f32, z: f32| 0.035 * (x * 0.7 + age * 2.6).sin() + 0.025 * (z * 0.9 - age * 2.1).sin();
    let pt = |i: usize, j: usize| mid + Vec3::new(-half + i as f32 / n as f32 * half * 2.0, wave(-half + i as f32 / n as f32 * half * 2.0, -half + j as f32 / n as f32 * half * 2.0), -half + j as f32 / n as f32 * half * 2.0);
    for j in 0..n {
        for i in 0..n {
            let q = [pt(i, j), pt(i + 1, j), pt(i + 1, j + 1), pt(i, j + 1)];
            let c = if (i + j) % 2 == 0 { hex("#23455c") } else { hex("#1f3d52") };
            loose.quad(q, c, Paint::Metal);
            loose.quad([q[3], q[2], q[1], q[0]], c, Paint::Metal);
        }
    }
    // Bubbles come up all over the water, thickest around the barrel.
    for k in 0..70 {
        let a = k as f32 * 2.39996 + age * 0.35;
        let far = 1.4 + ((k * 37 + 11) % 23) as f32 * 0.30;
        let speed = 0.65 + ((k * 7 + 3) % 5) as f32 * 0.16;
        let cycle = (age * speed + k as f32 * 0.137).fract();
        let grow = (cycle / 0.82).min(1.0);
        let rise = cycle * 0.36;
        let at = Vec3::new(mid.x + a.cos() * far, water + 0.04 + rise, mid.z + a.sin() * far);
        let r = (0.05 + ((k * 13) % 4) as f32 * 0.03) * (0.35 + 0.9 * grow) * boil;
        loose.orb(at, r, age * 3.0 + k as f32, hex("#a8d2de"), Paint::Glow);
    }
    // Rings on the water where the barrel left it.
    let lift = barrel_lift(age);
    let (rise, fall) = (soft((age - 0.26) / 0.35), (age - 0.7).max(0.0));
    if rise > 0.0 {
        for k in 0..4 {
            let t = ((fall * (0.6 + k as f32 * 0.2)) % 1.0).max(0.0);
            let rad = 1.25 + t * (2.6 + k as f32 * 0.5);
            let alpha = 0.55 * (1.0 - t) * rise;
            let n = 30;
            for m in 0..n {
                let a0 = m as f32 / n as f32 * std::f32::consts::TAU + k as f32;
                let a1 = (m + 1) as f32 / n as f32 * std::f32::consts::TAU + k as f32;
                let p0 = Vec3::new(mid.x + a0.cos() * rad, water + 0.06, mid.z + a0.sin() * rad);
                let p1 = Vec3::new(mid.x + a1.cos() * rad, water + 0.06, mid.z + a1.sin() * rad);
                loose.thread(p0, p1, 0.035 + 0.03 * (1.0 - t), eye, hex("#d7ecf0"), alpha);
            }
        }
    }
    // The ball of wax, from its mouth to the glass.
    let start = 1.38;
    let fly = 0.62;
    let t = (age - start) / fly;
    if t >= -0.04 && t <= 1.35 {
        let dir = (eye.with_y(0.0) - e.pos.with_y(0.0)).normalize_or(Vec3::Z);
        let from = e.pos + Vec3::Y * (1.35 + lift) + dir * 1.12;
        let to_eye = eye - from;
        let target = eye - to_eye.normalize_or_zero() * 1.55;
        let q = t.clamp(0.0, 1.0);
        let at = from.lerp(target, q) + Vec3::Y * (0.30 * (q * std::f32::consts::PI).sin());
        let fade = 1.0 - ((t - 1.02) / 0.28).clamp(0.0, 1.0);
        if fade > 0.0 {
            let r = (0.10 + 0.095 * q) * fade.sqrt();
            loose.orb(at, r, age * 5.5, hex("#f0e0b0"), Paint::Glow);
            loose.orb(at - dir * 0.12, r * 0.55, age * 6.1, hex("#c9a76a"), Paint::Plain);
        }
    }
}

fn big_mouth_wind(sim: &Sim, age: f32, eye: Vec3, loose: &mut Loose) {
    let Some(e) = actor(sim, Who::BigMouth) else { return };
    let mouth = e.pos + Vec3::Y * 2.35;
    let pull = soft((age - 0.12) / 1.1);
    if pull <= 0.0 {
        return;
    }
    // Every garland in the street bends and reaches towards its mouth.
    let cols = ["#d8402f", "#f2b632", "#3f8f86", "#f0dcae", "#6b3379", "#6b8fc0"].map(hex);
    let prop = &sim.map_def().prop;
    for p in prop.iter().filter(|p| p.model == "bunting") {
        let n = 22;
        let at = |k: usize| {
            let t = k as f32 / n as f32;
            p.at.lerp(p.to, t) - Vec3::Y * (t * std::f32::consts::PI).sin() * 0.9
        };
        for k in 0..n {
            let (q0, q1) = (at(k), at(k + 1));
            let mid = (q0 + q1) * 0.5;
            let base_tip = mid - Vec3::Y * 0.42;
            let to = (mouth - base_tip).normalize_or(Vec3::Z);
            let reach = pull * (0.9 + 0.5 * (age * 9.0 - k as f32 * 0.7).sin().abs());
            let side = to.cross(Vec3::Y).normalize_or(Vec3::X);
            let tip = base_tip + to * reach * 1.35 + side * (age * 14.0 - k as f32 * 0.6).sin() * 0.10 * pull;
            let c = cols[k % cols.len()];
            loose.tri([q0, q1, tip], c, Paint::Plain);
            loose.tri([q1, q0, tip], c, Paint::Plain);
        }
    }
    // Loose pennants all through the air, dragged in towards its mouth.
    let axis = (eye - mouth).normalize_or(Vec3::Z);
    let right = Vec3::Y.cross(axis).normalize_or(Vec3::X);
    let up = axis.cross(right);
    for k in 0..46 {
        let a = k as f32 * 2.39996 + 0.6;
        let seed = ((k * 37 + 5) % 19) as f32 / 19.0;
        let depth = 1.0 + seed * 5.2;
        let r0 = 1.1 + ((k * 11 + 3) % 13) as f32 * 0.34;
        let cycle = (age * (0.55 + seed * 0.25) + k as f32 * 0.163).fract();
        let radius = r0 * (1.0 - 0.56 * cycle);
        let pos = mouth + axis * (depth - 0.45 * cycle) + (right * a.cos() + up * a.sin()) * radius;
        let to = (mouth - pos).normalize_or(-axis);
        let side = to.cross(up).normalize_or(right);
        let flutter = (age * 14.0 + k as f32 * 1.7).sin();
        let q0 = pos + side * 0.21 + to * 0.16;
        let q1 = pos - side * 0.21 + to * 0.16;
        let tip = pos - to * (0.34 + 0.16 * seed) + side * (0.13 * flutter) + up * (0.07 * (age * 11.0 + k as f32).sin());
        let c = cols[k % cols.len()];
        loose.tri([q0, q1, tip], c, Paint::Plain);
        loose.tri([q1, q0, tip], c, Paint::Plain);
    }
    // Air dragged in from all around.
    for k in 0..34 {
        let a = k as f32 * 2.39996 + age * 0.4;
        let r = 8.0 + ((k * 17) % 11) as f32 * 0.9;
        let phase = (age * (0.85 + ((k * 5) % 3) as f32 * 0.2) + k as f32 * 0.19).fract();
        let from = mouth + Vec3::new(a.cos(), 0.16 + 0.10 * ((k * 3) % 4) as f32, a.sin()) * r * (1.0 - phase * 0.82);
        let to = mouth + Vec3::new(a.cos(), 0.5, a.sin()) * 0.8;
        let dir = (to - from).normalize_or(Vec3::Z);
        loose.thread(from, from + dir * (0.8 + 0.5 * ((k * 7) % 4) as f32), 0.045, eye, hex("#e7e0cc"), 0.30 * pull);
    }
}
