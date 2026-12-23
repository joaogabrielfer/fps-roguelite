//! Attacks. Every weapon is described in `data/weapons`, there is no code for a single weapon here.

use crate::data::{Attack, Data, Shape, Stat};
use crate::enemy::Enemy;
use crate::player::Input;
use crate::world::{Event, Hurt, Sim};
use crate::{DT, Rng, look_dir};
use glam::Vec3;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Arms {
    pub weapon: String,
    /// Shots left before a reload.
    pub loaded: u32,
    pub cooldown: f32,
    /// Time left until the attack that was started hits. The bool is the second attack.
    pub windup: Option<(f32, bool)>,
    pub reloading: f32,
    pub since_attack: f32,
    pub since_second: f32,
    /// The enemy on the end of the weapon.
    pub holding: Option<u32>,
    pub held_for: f32,
    /// Already hopped off the floor since the last landing.
    pub hopped: bool,
    want: [f32; 2],
}

impl Arms {
    pub fn new(weapon: &str, data: &Data) -> Self {
        Arms {
            weapon: weapon.into(),
            loaded: data.weapons.get(weapon).map_or(0, |w| w.magazine),
            cooldown: 0.0,
            windup: None,
            reloading: 0.0,
            since_attack: 9.0,
            since_second: 9.0,
            holding: None,
            held_for: 0.0,
            hopped: false,
            want: [9.0; 2],
        }
    }

    /// What stays of a weapon while it's on your back: its shells and its cooldown. A reload has to start again.
    pub fn put_away(mut self, data: &Data) -> Self {
        let fresh = Arms::new(&self.weapon, data);
        self = Arms { loaded: self.loaded.min(fresh.loaded), cooldown: self.cooldown, hopped: self.hopped, ..fresh };
        self
    }
}

/// Runs the weapon for one step. `pressed` holds the buttons that went down just now.
pub fn step(sim: &mut Sim, input: &Input, pressed: u8) {
    let data = sim.data.clone();
    let Some(w) = sim.weapon().cloned() else { return };
    let w = &w;
    let rate = sim.run.as_ref().map_or(1.0, |r| r.rate());
    let quick = sim.run.as_ref().is_some_and(|r| r.has(Stat::Handling)) && sim.player.sliding;
    let free = sim.run.as_ref().is_some_and(|r| r.has(Stat::Capacity)) && sim.rng.unit() < 0.1;
    let grace = data.movement.slide.hold_grace;
    let landed = sim.player.on_ground;
    let a = &mut sim.arms;
    a.hopped &= !landed;
    a.cooldown = (a.cooldown - DT).max(0.0);
    a.since_attack = (a.since_attack + DT).min(9.0);
    a.since_second = (a.since_second + DT).min(9.0);
    for (i, b) in [Input::ATTACK, Input::SECOND].into_iter().enumerate() {
        // The second attack needs a new press each time, the first repeats while held.
        let on = if i == 0 { input.has(b) } else { pressed & b != 0 };
        a.want[i] = if on { 0.0 } else { (a.want[i] + DT).min(9.0) };
    }

    if a.reloading > 0.0 {
        a.reloading -= if quick { 9.0 } else { DT };
        if a.reloading <= 0.0 {
            a.reloading = 0.0;
            a.loaded = w.magazine;
            sim.events.push(Event::Reloaded);
        }
    } else if w.magazine > 0
        && a.windup.is_none()
        && (a.loaded == 0 || pressed & Input::RELOAD != 0 && a.loaded < w.magazine)
    {
        a.reloading = w.reload;
        sim.events.push(Event::Reloading);
    }

    if sim.arms.holding.is_some() {
        hold(sim, &data, input.has(Input::SECOND));
        return;
    }

    let a = &mut sim.arms;
    if let Some((left, second)) = a.windup {
        let left = left - DT;
        if left > 0.0 {
            a.windup = Some((left, second));
            return;
        }
        a.windup = None;
        let def = if second { w.second.as_ref() } else { Some(&w.attack) };
        if let Some(def) = def {
            strike(sim, &data, def, second);
        }
        return;
    }
    if a.cooldown > 0.0 {
        return;
    }
    for second in [false, true] {
        let Some(def) = (if second { w.second.as_ref() } else { Some(&w.attack) }) else { continue };
        // Something that needs no shells can be done while the other hand loads.
        let busy = a.reloading > 0.0 && (def.cost > 0 || !second);
        if busy || a.want[second as usize] > grace || (w.magazine > 0 && a.loaded < def.cost) {
            continue;
        }
        a.want[second as usize] = 9.0;
        a.loaded -= if free { 0 } else { def.cost.min(a.loaded) };
        a.cooldown = def.cooldown / rate;
        a.windup = Some((def.windup, second));
        if second {
            a.since_second = 0.0
        } else {
            a.since_attack = 0.0
        }
        sim.events.push(Event::Attack { second });
        if def.windup <= 0.0 {
            sim.arms.windup = None;
            strike(sim, &data, def, second);
        }
        return;
    }
}

fn strike(sim: &mut Sim, data: &Data, def: &Attack, second: bool) {
    let eye = sim.player.eye(&data.movement);
    let look = sim.player.look();
    match def.shape {
        Shape::Line => {
            let mut hits: Vec<(u32, f32, bool, f32)> = vec![];
            for _ in 0..def.pellets.max(1) {
                let dir = spread(look, def.spread, &mut sim.rng);
                let (reach, wall) = sim.solid.ray(eye, dir, def.range);
                let mut found = targets_on_line(&sim.enemies, data, eye, dir, reach, def.thickness);
                if !def.pierce {
                    found.truncate(1);
                }
                let end = if def.pierce { reach } else { found.first().map_or(reach, |f| f.1) };
                sim.events.push(Event::Line {
                    from: eye,
                    to: eye + dir * end,
                    wall: wall.filter(|_| end == reach).map(|h| h.n),
                    enemy: !found.is_empty(),
                    second,
                });
                if def.floor_hop > 0.0
                    && !sim.arms.hopped
                    && !sim.player.on_ground
                    && sim.player.vel.y < 0.0
                    && wall.is_some_and(|h| h.n.y > 0.6)
                {
                    sim.player.vel.y = def.floor_hop;
                    sim.player.slamming = false;
                    sim.arms.hopped = true;
                    sim.events.push(Event::FloorHop);
                }
                for (id, dist) in found {
                    let (k, sweet) = strength(def, dist);
                    match hits.iter_mut().find(|h| h.0 == id) {
                        Some(h) => {
                            h.1 += def.damage * k;
                            h.2 |= sweet;
                            h.3 += k;
                        }
                        None => hits.push((id, def.damage * k, sweet, k)),
                    }
                }
            }
            let pulls = sim.run.as_ref().is_some_and(|r| r.has(Stat::Reach));
            let bowls = sim.run.as_ref().is_some_and(|r| r.has(Stat::Shove));
            let hurt: Vec<u32> = hits.iter().map(|h| h.0).collect();
            let mut snapped = vec![];
            for (id, damage, sweet, k) in hits {
                let force = k / def.pellets.max(1) as f32;
                let (damage, crit) = crate::run::worth(sim, id, damage);
                let mut push = look * def.push * force + Vec3::Y * def.lift * force;
                if pulls && sim.enemy(id).is_some_and(|e| e.pos.distance(eye) > def.range * 0.75) {
                    push = Vec3::new(-look.x * 9.0, push.y.max(3.0), -look.z * 9.0);
                }
                sim.hurt(id, Hurt { damage, push, sweet, crit, knock: false });
                bowl(sim, id, bowls && force > 0.4);
                if sweet && def.snap > 0.0 {
                    snapped.extend(sim.enemy(id).map(|e| e.middle(&data.enemies[&e.kind])));
                }
            }
            snap(sim, data, def, &hurt, &snapped);
        }
        Shape::Cone => {
            let cos = libm::cosf((def.angle * 0.5).to_radians());
            let hits: Vec<u32> = sim
                .enemies
                .iter()
                .filter(|e| e.alive())
                .filter(|e| {
                    let d = &data.enemies[&e.kind];
                    let to = e.middle(d) - eye;
                    let l = to.length();
                    l < def.range + d.width * 0.5
                        && (l < 1.0 || to.dot(look) / l > cos)
                        && sim.solid.ray(eye, to / l.max(0.01), l).1.is_none()
                })
                .map(|e| e.id)
                .collect();
            let bowls = sim.run.as_ref().is_some_and(|r| r.has(Stat::Shove));
            for id in hits {
                let push = look * def.push + Vec3::Y * def.lift;
                let (damage, crit) = crate::run::worth(sim, id, def.damage);
                sim.hurt(id, Hurt { damage, push, sweet: false, crit, knock: true });
                bowl(sim, id, bowls);
            }
        }
        Shape::Grab => {
            let (reach, _) = sim.solid.ray(eye, look, def.range);
            let found = targets_on_line(&sim.enemies, data, eye, look, reach, def.thickness);
            let end = found.first().map_or(reach, |f| f.1);
            sim.events.push(Event::Line { from: eye, to: eye + look * end, wall: None, enemy: !found.is_empty(), second });
            if let Some(&(id, _)) = found.first() {
                sim.arms.holding = Some(id);
                sim.arms.held_for = 0.0;
                if let Some(e) = sim.enemy_mut(id) {
                    e.grabbed = true;
                    e.vel = Vec3::ZERO;
                }
                sim.events.push(Event::Caught { enemy: id });
            }
        }
    }
    if def.recoil > 0.0 && !sim.player.on_ground {
        sim.player.push(-look * def.recoil, def.recoil_cap);
    }
}

/// The end of a line cracks so hard that it also hurts everyone near those it hit there.
fn snap(sim: &mut Sim, data: &Data, def: &Attack, already: &[u32], places: &[Vec3]) {
    let mut done = already.to_vec();
    for &at in places {
        sim.events.push(Event::Snap { at, wide: def.snap });
        let near: Vec<(u32, Vec3)> = sim
            .enemies
            .iter()
            .filter(|e| e.alive() && !done.contains(&e.id))
            .filter_map(|e| {
                let d = &data.enemies[&e.kind];
                let to = e.middle(d) - at;
                (to.length() < def.snap + d.width * 0.5 && sim.solid.ray(at, to.normalize_or_zero(), to.length()).1.is_none()).then_some((e.id, to))
            })
            .collect();
        for (id, to) in near {
            done.push(id);
            let (damage, crit) = crate::run::worth(sim, id, def.damage * def.snap_damage);
            let push = to.normalize_or_zero() * def.push + Vec3::Y * def.lift;
            sim.hurt(id, Hurt { damage, push, sweet: false, crit, knock: false });
        }
    }
}

/// Somebody pushed hard enough to hurt whoever they fly into.
fn bowl(sim: &mut Sim, id: u32, yes: bool) {
    if let Some(e) = sim.enemy_mut(id).filter(|e| yes && e.thrown <= 0.0) {
        e.thrown = 20.0;
        e.thrown_fades = 1.0;
        e.thrown_hits.clear();
    }
}

/// An enemy is on the end of the weapon. It hangs in front of you, and letting go throws it where you look.
fn hold(sim: &mut Sim, data: &Data, button: bool) {
    let Some(id) = sim.arms.holding else { return };
    let def = sim.weapon().and_then(|w| w.second.clone()).unwrap_or_default();
    let shove = sim.run.as_ref().map_or(1.0, |r| 1.0 + r.get(Stat::Shove));
    sim.arms.held_for += DT;
    let eye = sim.player.eye(&data.movement);
    let look = sim.player.look();
    let mine = sim.player.vel;
    let done = !button || sim.arms.held_for > def.hold;
    let Some(e) = sim.enemy_mut(id).filter(|e| e.alive()) else {
        sim.arms.holding = None;
        return;
    };
    let kind = &data.enemies[&e.kind];
    let middle = e.middle(kind);
    let away = middle - eye;
    if done || away.length() > def.range * 1.6 {
        // Never into the floor, and never straight up.
        let (yaw, pitch) = crate::angles_to(look);
        let dir = look_dir(yaw, pitch.clamp(-0.15, 0.7));
        // `push` already has the cards in it. Running at somebody throws harder than backing off.
        let hard = def.push + def.own_speed * mine.dot(dir).max(0.0);
        e.grabbed = false;
        e.vel = (dir * hard + Vec3::Y * def.lift) / kind.weight;
        e.down = 1.4;
        e.on_ground = false;
        e.thrown = def.throw_damage * (hard * shove / def.push.max(0.1)).clamp(1.0, 1.8);
        e.thrown_fades = def.throw_fades;
        e.thrown_hits.clear();
        sim.arms.holding = None;
        sim.arms.cooldown = def.cooldown;
        sim.events.push(Event::Threw { enemy: id });
        let (damage, crit) = crate::run::worth(sim, id, def.damage);
        sim.hurt(id, Hurt { damage, push: Vec3::ZERO, sweet: false, crit, knock: true });
    } else {
        // Pulled along instead of put there, so walls stop them and a quick turn swings them around.
        let goal = eye + look_dir(sim.player.yaw, sim.player.pitch.clamp(-0.25, 0.6)) * def.reel - Vec3::Y * 0.25;
        let e = sim.enemy_mut(id).unwrap();
        let want = (goal - middle) * def.drag / kind.weight + mine;
        e.vel = want.clamp_length_max(26.0);
        e.on_ground = false;
    }
}

/// How much of the damage arrives at a distance, and whether it was the sweet spot.
pub fn strength(def: &Attack, dist: f32) -> (f32, bool) {
    if def.sweet_from.is_some_and(|s| dist >= s) {
        return (def.sweet_damage, true);
    }
    if dist < def.close_until {
        return (def.close_damage, false);
    }
    match def.fade_from {
        Some(f) if dist > f && def.range > f => (1.0 - 0.8 * (dist - f) / (def.range - f), false),
        _ => (1.0, false),
    }
}

fn spread(dir: Vec3, degrees: f32, rng: &mut Rng) -> Vec3 {
    if degrees <= 0.0 {
        return dir;
    }
    let (yaw, pitch) = crate::angles_to(dir);
    let r = rng.unit().sqrt() * degrees.to_radians() * 0.5;
    let (s, c) = libm::sincosf(rng.range(0.0, std::f32::consts::TAU));
    look_dir(yaw + r * s / libm::cosf(pitch).max(0.2), pitch + r * c)
}

/// Living enemies touched by a thick line, nearest first, with the distance to the near side.
pub fn targets_on_line(list: &[Enemy], data: &Data, from: Vec3, dir: Vec3, reach: f32, thick: f32) -> Vec<(u32, f32)> {
    let mut out: Vec<(u32, f32)> = list
        .iter()
        .filter(|e| e.alive())
        .filter_map(|e| {
            let d = &data.enemies[&e.kind];
            let r = d.width * 0.5;
            let lying = e.down > 0.0 && e.on_ground;
            let top = if lying { r } else { (d.height - r).max(r) };
            let (dist, along) = line_to_post(from, dir, reach, e.pos + Vec3::Y * r, e.pos + Vec3::Y * top);
            let limit = r + thick;
            (dist <= limit).then(|| (e.id, (along - (limit * limit - dist * dist).max(0.0).sqrt()).max(0.0)))
        })
        .collect();
    out.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    out
}

/// Closest distance between a line and an upright segment, and how far along the line that is.
fn line_to_post(from: Vec3, dir: Vec3, reach: f32, a: Vec3, b: Vec3) -> (f32, f32) {
    let post = b - a;
    let w = from - a;
    let (bb, cc) = (dir.dot(post), post.dot(post).max(1e-6));
    let (d, e) = (dir.dot(w), post.dot(w));
    let den = cc - bb * bb;
    let mut s = if den.abs() < 1e-6 { 0.0 } else { (bb * e - cc * d) / den };
    s = s.clamp(0.0, reach);
    let t = ((bb * s + e) / cc).clamp(0.0, 1.0);
    s = (post * t - w).dot(dir).clamp(0.0, reach);
    ((from + dir * s).distance(a + post * t), s)
}
