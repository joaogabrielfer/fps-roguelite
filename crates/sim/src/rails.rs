//! Things on rails: floats you can push, and the King's, which drives by itself. Whoever stands on one rides along.
//! One that is fast enough runs people over.

use crate::DT;
use crate::data::RailDef;
use crate::player::flat;
use crate::world::{Event, Hurt, Sim};
use glam::Vec3;
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Where one is on its way, and how fast.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Cart {
    /// Metres from where the map has it, along its way.
    pub at: f32,
    pub speed: f32,
    /// Seconds until somebody can be hit by it again.
    hit: BTreeMap<u32, f32>,
}

/// Moves one of them, with everybody who stands on it. `also` rides along whatever it does.
pub(crate) fn carry(sim: &mut Sim, which: usize, by: Vec3, also: Option<u32>) {
    let data = sim.data.clone();
    let rides = |at: Vec3, half: Vec3| {
        let h = sim.solid.trace(at, Vec3::NEG_Y * 0.12, half);
        h.t < 1.0 && sim.solid.brushes.get(h.brush).is_some_and(|b| b.rides == which)
    };
    let m = &data.movement;
    let me = sim.player.on_ground && rides(sim.player.middle(m), sim.player.half(m));
    let on: Vec<u32> = sim
        .enemies
        .iter()
        .filter(|e| {
            let def = &data.enemies[&e.kind];
            Some(e.id) == also || !def.fixed() && e.on_ground && rides(e.middle(def), Vec3::new(def.width, def.height, def.width) * 0.5)
        })
        .map(|e| e.id)
        .collect();
    let solid = Arc::make_mut(&mut sim.solid);
    if solid.moved.len() < which {
        solid.moved.resize(which, Vec3::ZERO);
    }
    solid.moved[which - 1] += by;
    // It takes you along, or pushes you if you're in its way. Never into a wall.
    let half = sim.player.half(m);
    if me || sim.solid.inside(sim.player.middle(m), half - Vec3::splat(0.03)).is_some() {
        let free = sim.solid.trace(sim.player.middle(m), by, half);
        sim.player.pos += if me && !free.stuck { by * free.t } else { by };
    }
    for id in on {
        if let Some(e) = sim.enemy_mut(id) {
            e.pos += by;
        }
    }
}

/// The floats of this map, on their rails.
fn all(sim: &Sim) -> Vec<RailDef> {
    sim.map_def().room.as_ref().map(|r| r.rail.clone()).unwrap_or_default()
}

/// Before anybody moves.
pub(crate) fn before(sim: &mut Sim) {
    let defs = all(sim);
    if defs.is_empty() {
        sim.carts.clear();
        return;
    }
    sim.carts.resize(defs.len(), Cart::default());
    let data = sim.data.clone();
    let m = &data.movement;
    // Run into one and it goes the way you went.
    let (mid, half, vel) = (sim.player.middle(m), sim.player.half(m), sim.player.vel);
    let h = sim.solid.trace(mid, flat(vel) * DT * 1.5 + flat(vel).normalize_or_zero() * 0.06, half);
    if h.t < 1.0 && h.n.y.abs() < 0.5
        && let Some(i) = sim.solid.brushes.get(h.brush).map(|b| b.rides).filter(|r| *r > 0)
    {
        push(&mut sim.carts[i - 1], &defs[i - 1], -h.n * flat(vel).dot(-h.n).max(0.0), true, &mut sim.events);
    }
    for (i, d) in defs.iter().enumerate() {
        let long = d.way.length().max(0.1);
        let c = &mut sim.carts[i];
        if c.speed == 0.0 {
            continue;
        }
        let was = c.at;
        c.at += c.speed * DT;
        c.speed -= c.speed.clamp(-d.drag * DT, d.drag * DT);
        if c.at.abs() > long {
            c.at = c.at.clamp(-long, long);
            let hard = c.speed.abs();
            c.speed *= -0.25;
            if hard > 3.0 {
                let at = d.mid + d.way / long * c.at;
                sim.events.push(Event::Buffer { at, speed: hard });
            }
        }
        let by = d.way / long * (c.at - was);
        carry(sim, i + 1, by, None);
        run_over(sim, d, i);
    }
}

/// Somebody or something pushes it: this fast at least.
fn push(c: &mut Cart, d: &RailDef, v: Vec3, body: bool, events: &mut Vec<Event>) {
    let dir = d.way.normalize_or(Vec3::Z);
    let along = v.dot(dir) * d.light;
    if along.abs() < 0.4 {
        return;
    }
    let was = c.speed;
    if body {
        // It can't be faster than you because of that.
        if along.abs() > (c.speed * along.signum()).max(0.0) {
            c.speed = along;
        }
    } else {
        c.speed = (c.speed + along).clamp(-d.most, d.most);
    }
    if (c.speed - was).abs() > 2.0 {
        events.push(Event::Shoved { at: d.mid + dir * c.at, speed: c.speed.abs() });
    }
}

/// People in front of it.
fn run_over(sim: &mut Sim, d: &RailDef, i: usize) {
    let dir = d.way.normalize_or(Vec3::Z);
    let c = &mut sim.carts[i];
    c.hit.retain(|_, t| {
        *t -= DT;
        *t > 0.0
    });
    let speed = c.speed;
    if speed.abs() < d.from {
        return;
    }
    let mid = d.mid + dir * c.at;
    let hit = c.hit.clone();
    let data = sim.data.clone();
    let half = d.size * 0.5 + Vec3::splat(0.15);
    let who: Vec<(u32, Vec3)> = sim
        .enemies
        .iter()
        .filter(|e| e.alive() && !hit.contains_key(&e.id))
        .filter(|e| {
            let def = &data.enemies[&e.kind];
            let to = (e.middle(def) - mid - Vec3::Y * d.size.y * 0.5).abs();
            !def.fixed() && to.x < half.x + def.width * 0.5 && to.z < half.z + def.width * 0.5 && e.pos.y < mid.y + d.size.y * 0.8
        })
        .map(|e| (e.id, e.pos))
        .collect();
    for (id, at) in who {
        sim.carts[i].hit.insert(id, 0.5);
        let side = flat(at - mid).normalize_or_zero();
        let push = dir * speed * 1.2 + side * 3.0 + Vec3::Y * 6.0;
        sim.hurt(id, Hurt { damage: speed.abs() * d.damage, push, knock: true, crash: true, ..Default::default() });
        if let Some(e) = sim.enemy_mut(id).filter(|e| !e.thrown) {
            e.fling();
        }
    }
}

/// After your weapon: a hit on one sends it off.
pub(crate) fn step(sim: &mut Sim) {
    let defs = all(sim);
    if defs.is_empty() {
        return;
    }
    let lines: Vec<(Vec3, Vec3)> = sim
        .events
        .iter()
        .filter_map(|e| match e {
            Event::Line { from, to, .. } => Some((*from, *to)),
            _ => None,
        })
        .collect();
    // So does a slam next to it.
    if let Some(fall) = sim.events.iter().find_map(|e| match e {
        Event::Land { fall, slam: true, .. } => Some(*fall),
        _ => None,
    }) {
        let me = sim.player.pos;
        for (c, d) in sim.carts.iter_mut().zip(&defs) {
            let to = d.mid + d.way.normalize_or(Vec3::Z) * c.at - me;
            let near = to.abs() - d.size * 0.5;
            if near.x < 2.5 && near.z < 2.5 && me.y < d.mid.y + 1.0 {
                push(c, d, flat(to).normalize_or_zero() * fall * 0.6, false, &mut sim.events);
            }
        }
    }
    let mut pushed = vec![false; defs.len()];
    for (from, to) in lines {
        let dir = (to - from).normalize_or_zero();
        let (_, hit) = sim.solid.ray(from, dir, from.distance(to) + 0.4);
        let Some(i) = hit.and_then(|h| sim.solid.brushes.get(h.brush)).map(|b| b.rides).filter(|r| *r > 0) else { continue };
        // Many pellets are one push.
        if !std::mem::replace(&mut pushed[i - 1], true) {
            push(&mut sim.carts[i - 1], &defs[i - 1], flat(dir) * defs[i - 1].hit, false, &mut sim.events);
        }
    }
}
