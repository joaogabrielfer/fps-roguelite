//! The Entrudo: a barrel with a grudge, in a street that floods. The water stops at one height after the other and hurts.
//! It throws balls of wax. Hit one and it flies back. Each that breaks on the barrel lets some of the water out.

use super::{Kind, on_top};
use crate::DT;
use crate::collide::Brush;
use crate::data::{BlowKind, FloodDef};
use crate::enemy::{Ball, lob};
use crate::player::flat;
use crate::run::walk_again;
use crate::world::{Event, Hurt, Sim};
use glam::Vec3;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Flood {
    pub barrel: u32,
    /// Which height it is going to, and where the water is now.
    pub level: usize,
    pub height: f32,
    /// Seconds until it rises again.
    pub next: f32,
    /// Seconds until the next ball, and until those that belong to it.
    throw: f32,
    more: Vec<f32>,
    /// Seconds it is still open, and how much softer it is then.
    pub open: f32,
    pub soft: f32,
    /// Seconds until the water hurts you again, and how long you have stood in it.
    sting: f32,
    soak: f32,
    /// Balls that came back.
    pub got: u32,
}

pub(super) fn enter(sim: &mut Sim, d: &FloodDef) -> (Kind, Vec<u32>) {
    let id = sim.add_enemy(&d.barrel, d.at + Vec3::X * d.out, 0.0);
    let height = d.levels[0];
    let f = Flood { barrel: id, level: 0, height, next: d.every * 0.6, throw: 2.0, more: vec![], open: 0.0, soft: d.soft, sting: 0.0, soak: 0.0, got: 0 };
    (Kind::Flood(f), vec![id])
}

/// Puts the top of the water at this height.
fn fill(sim: &mut Sim, d: &FloodDef, height: f32) {
    let data = sim.data.clone();
    let Some(b) = data.maps[&sim.map].boxes.iter().find(|b| b.id == d.water) else { return };
    let size = b.size.with_y((height - b.at.y).max(0.01));
    let solid = std::sync::Arc::make_mut(&mut sim.solid);
    if let Some(i) = solid.brushes.iter().position(|b| b.id == d.water)
        && let Some(new) = Brush::new(crate::map::box_planes(b.at, size, b.yaw), &b.look, &b.id)
    {
        solid.brushes[i] = new;
    }
    on_top(sim, b.at, size);
}

/// When it's over the water runs off.
pub(super) fn dry(sim: &mut Sim) {
    let data = sim.data.clone();
    let Some(d) = data.maps[&sim.map].room.as_ref().and_then(|r| r.boss.as_ref()).and_then(|b| b.flood.as_ref()) else { return };
    if let Some(Kind::Flood(f)) = sim.run.as_mut().and_then(|r| r.boss.as_mut()).map(|b| &mut b.kind) {
        (f.level, f.open) = (0, 0.0);
    }
    fill(sim, d, d.levels[0]);
    walk_again(sim);
}

pub(super) fn step(sim: &mut Sim, d: &FloodDef, f: &mut Flood, fight: bool, trick: bool, _round: u32, paused: bool, far: bool, come: bool) {
    let data = sim.data.clone();
    if paused {
        return;
    }
    // The water, a bit slower down than up.
    let goal = d.levels[f.level];
    if (f.height - goal).abs() > 0.001 {
        if fight {
            f.height += (goal - f.height).clamp(-d.rise * 0.7 * DT, d.rise * DT);
            fill(sim, d, f.height);
            if (f.height - goal).abs() <= 0.001 {
                walk_again(sim);
            }
        } else {
            // It was over: only the picture still runs off.
            f.height = (f.height - d.rise * DT).max(goal);
        }
    }
    let Some(e) = sim.enemy(f.barrel) else { return };
    let (alive, mid) = (e.alive(), e.middle(&data.enemies[&e.kind]));
    if !fight || !alive {
        return;
    }
    f.open = (f.open - DT).max(0.0);

    // It drifts around on the water. Every so often it comes to where you stand, so every weapon reaches it.
    let age = sim.run.as_ref().and_then(|r| r.boss.as_ref()).map_or(0.0, |b| b.age);
    let (s, c) = libm::sincosf(age / d.round * std::f32::consts::TAU);
    let orbit = d.at.with_y(0.0) + Vec3::new(c, 0.0, s) * d.out;
    let play = sim.player.pos;
    let (at, float, speed) = if come {
        let toward = d.at.with_y(0.0) + flat(play - d.at).clamp_length_max(19.0);
        let high = f.height.max(d.at.y).max(play.y);
        (toward, high, d.come)
    } else {
        (orbit, f.height.max(d.at.y), 4.0)
    };
    if let Some(e) = sim.enemy_mut(f.barrel) {
        let to = (at.with_y(float) - e.pos).clamp_length_max(speed * DT);
        e.pos += to;
        e.vel = Vec3::ZERO;
    }

    f.next -= DT;
    if f.next <= 0.0 {
        f.next = d.every;
        if f.level + 1 < d.levels.len() {
            f.level += 1;
            sim.events.push(Event::Rising { to: d.levels[f.level] });
        }
    }

    // Whoever stands in it for a while. Out with the next jump and it's nothing. The barrel floats on it, so whoever
    // has to stand close to hit gets more time, and it hurts them less.
    f.sting = (f.sting - DT).max(0.0);
    let wet = f.height > d.levels[0] + 0.3 && sim.player.pos.y < f.height + 0.15;
    let stands = wet && sim.player.on_ground;
    let near = sim.weapon().is_some_and(|w| w.magazine == 0);
    let (dry, hurts) = if near { (d.dry * d.near[0], d.hurts * d.near[1]) } else { (d.dry, d.hurts) };
    f.soak = if stands { f.soak + DT } else { (f.soak - DT * 2.0).max(0.0) };
    if stands && f.soak > dry && f.sting <= 0.0 {
        f.sting = d.again;
        let from = sim.player.pos - Vec3::Y;
        sim.events.push(Event::Wet { at: sim.player.pos });
        sim.harm(hurts, from);
    }

    // Balls of wax.
    let mut now = 0;
    f.more.retain_mut(|t| {
        *t -= DT;
        now += (*t <= 0.0) as u32;
        *t > 0.0
    });
    f.throw -= DT;
    let ready = 0.75;
    let gap = if far { d.far_throw } else { d.throws };
    if f.throw <= ready && f.throw + DT > ready && f.open <= 0.0 {
        sim.events.push(Event::Warn { enemy: f.barrel, what: BlowKind::Spit, at: mid });
        if let Some(e) = sim.enemy_mut(f.barrel) {
            e.act = crate::enemy::Act::Wind(0.0);
        }
    }
    if f.throw <= 0.0 {
        f.throw = gap;
        if f.open <= 0.0 {
            now += 1 + far as u32;
            let many = if trick { d.many } else { 1 };
            if many > 1 {
                f.more.extend((1..many).map(|i| i as f32 * 0.28));
            }
        }
        if let Some(e) = sim.enemy_mut(f.barrel) {
            e.act = crate::enemy::Act::None;
        }
    }
    for _ in 0..now {
        let to = flat(sim.player.pos - mid);
        let from = mid + to.normalize_or(Vec3::X) * 1.2 + Vec3::Y * 0.8;
        let time = (to.length() / d.fast).clamp(0.4, 2.0);
        let goal = sim.player.pos + Vec3::Y * 0.9 + sim.player.ahead(time) * 0.6;
        sim.balls.push(Ball { at: from, vel: lob(from, goal, d.fast), damage: d.damage, burst: d.burst, age: 0.0, yours: false, home: Some(f.barrel), wax: true });
        sim.events.push(Event::Spat { enemy: f.barrel, at: from });
    }

    // One came back.
    let back = sim.events.iter().filter(|e| matches!(e, Event::Back { enemy, .. } if *enemy == f.barrel)).count();
    for _ in 0..back {
        f.got += 1;
        f.level = f.level.saturating_sub(1);
        (f.next, f.open) = (d.every, d.open);
        sim.events.push(Event::Drains { to: d.levels[f.level] });
        sim.hurt(f.barrel, Hurt { damage: d.back, ..Default::default() });
    }
}

/// An attack of yours went past this ball, or over it: it flies back to whoever threw it.
pub(crate) fn bat(sim: &mut Sim, from: Vec3, look: Vec3, reach: f32, wide: f32) {
    let mut back = vec![];
    for b in sim.balls.iter_mut().filter(|b| b.home.is_some() && !b.yours) {
        let to = b.at - from;
        let along = to.dot(look);
        if along > -0.5 && along < reach + 1.0 && (to - look * along.max(0.0)).length() < wide.max(to.length() * 0.09) {
            (b.yours, b.age) = (true, 0.0);
            back.push(b.at);
        }
    }
    sim.events.extend(back.into_iter().map(|at| Event::Returned { at }));
}
