//! The King of the parade, on his float. While the drums play nobody dies, him included. Break the carts around him and
//! it gets quiet, for the first time in the night. Then he can bleed.

use super::Kind;
use crate::DT;
use crate::data::{BlowKind, KingDef};
use crate::enemy::{Act, Ball, lob};
use crate::player::flat;
use crate::world::{Event, Sim};
use glam::Vec3;
use serde::Serialize;

/// What he is about to do.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Blow {
    /// His staff on the floor. Whoever stands on something close is thrown up.
    Quake,
    /// Balls of fire, all around you.
    Fire,
    /// His hand, for whoever is on his float.
    Hand,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct King {
    pub king: u32,
    pub carts: Vec<u32>,
    /// How far along its way the float is, from -1 to 1, and which way it goes.
    pub along: f32,
    back: bool,
    /// How far around the float the drums are, in full turns.
    pub turn: f32,
    /// Seconds since it got quiet.
    pub silent: Option<f32>,
    /// What he does, and for how long he has been about to.
    pub blow: Option<(Blow, f32)>,
    pub(super) next: f32,
    count: u32,
    /// A cart that came back, which he only does once.
    returned: bool,
}

pub(super) fn enter(sim: &mut Sim, d: &KingDef) -> (Kind, Vec<u32>) {
    let king = sim.add_enemy(&d.king, d.seat, std::f32::consts::PI);
    let carts = (0..d.carts).map(|_| sim.add_enemy(&d.cart, d.seat.with_y(0.0), 0.0)).collect();
    let mut k = King { king, carts, along: 0.0, back: false, turn: 0.0, silent: None, blow: None, next: 3.0, count: 0, returned: false };
    place(sim, d, &mut k);
    (Kind::King(k), vec![king])
}

/// Puts the drums around the float.
fn place(sim: &mut Sim, d: &KingDef, k: &mut King) {
    let mid = d.seat.with_y(0.0) + d.way * k.along;
    let n = k.carts.len() as f32;
    for (i, id) in k.carts.iter().enumerate() {
        let a = (k.turn + i as f32 / n) * std::f32::consts::TAU;
        let (s, c) = libm::sincosf(a);
        if let Some(e) = sim.enemy_mut(*id).filter(|e| e.alive()) {
            let to = mid + Vec3::new(c * d.ring[0], 0.05, s * d.ring[1]);
            // It looks where it goes.
            e.yaw = crate::angles_to(Vec3::new(-s * d.ring[0], 0.0, c * d.ring[1])).0;
            (e.pos, e.vel) = (to, Vec3::ZERO);
        }
    }
}

/// The float drives on, with everybody who stands on it.
pub(super) fn drive(sim: &mut Sim) {
    let data = sim.data.clone();
    let Some(d) = data.maps[&sim.map].room.as_ref().and_then(|r| r.boss.as_ref()).and_then(|b| b.king.as_ref()) else { return };
    let Some(Kind::King(mut k)) = sim.run.as_ref().and_then(|r| r.boss.as_ref()).filter(|b| b.over.is_none() && b.freeing.is_none()).map(|b| b.kind.clone()) else { return };
    let long = d.way.length().max(0.1);
    // Slower when it's quiet, as if it had forgotten where it was going.
    let speed = if k.silent.is_some() { d.speed * 0.5 } else { d.speed };
    let was = k.along;
    // Every so often it drives to where you stand, so you can climb on and reach him.
    let def = data.maps[&sim.map].room.as_ref().and_then(|r| r.boss.as_ref());
    let come = def.is_some_and(|d| sim.run.as_ref().and_then(|r| r.boss.as_ref()).is_some_and(|b| b.over.is_none() && b.freeing.is_none() && b.since_close >= d.close_every * 0.5));
    if come && d.way.z.abs() > 0.01 {
        // Drive up to you and stop with the float's front edge beside you, so you can climb on.
        let pz = sim.player.pos.z;
        let cur = d.seat.z + d.way.z * k.along;
        let toward = if (pz - cur).abs() < 0.1 { 1.0 } else { (pz - cur).signum() };
        let target = (((pz - toward * 7.0) - d.seat.z) / d.way.z).clamp(-2.4, 2.4);
        let step = speed * 2.2 / long * DT;
        let d_along = target - k.along;
        if d_along.abs() > step {
            k.along += d_along.signum() * step;
        } else {
            k.along = target;
        }
        k.along = k.along.clamp(-2.4, 2.4);
        k.back = d_along > 0.0;
    } else {
        k.along += speed / long * DT * if k.back { -1.0 } else { 1.0 };
        if k.along.abs() >= 1.0 {
            (k.along, k.back) = (k.along.clamp(-1.0, 1.0), k.along > 0.0);
        }
    }
    let by = d.way * (k.along - was);
    crate::rails::carry(sim, 1, by, Some(k.king));
    k.turn = (k.turn + DT / d.round).fract();
    place(sim, d, &mut k);
    if let Some(b) = sim.run.as_mut().and_then(|r| r.boss.as_mut()) {
        b.kind = Kind::King(k);
    }
}

pub(super) fn step(sim: &mut Sim, d: &KingDef, k: &mut King, fight: bool, trick: bool, wax: f32, round: u32, paused: bool, far: bool) {
    let data = sim.data.clone();
    if paused {
        return;
    }
    // Broken drums give wax too, because nothing else dies.
    let broke = sim.events.iter().filter(|e| matches!(e, Event::Kill { enemy, .. } if k.carts.contains(enemy))).count();
    if broke > 0 {
        if let Some(r) = &mut sim.run {
            r.wax = (r.wax + wax * 0.22 * broke as f32).min(r.most_wax);
        }
        for e in sim.enemies.iter_mut().filter(|e| e.alive() && e.id != k.king) {
            e.act = Act::Rest(1.6);
        }
    }
    let left = k.carts.iter().filter(|c| sim.enemy(**c).is_some_and(|e| e.alive())).count();
    if let Some(t) = &mut k.silent {
        *t = (*t + DT).min(999.0);
    } else if left == 0 {
        k.silent = Some(0.0);
        (k.blow, k.next) = (None, 3.2);
        sim.events.push(Event::Silence { on: true });
    }
    let Some(e) = sim.enemy(k.king).filter(|e| e.alive() && fight) else { return };
    let (at, health) = (e.pos, e.health);
    let def = &data.enemies[&d.king];

    // The street stops to watch.
    if k.silent.is_some() {
        for e in sim.enemies.iter_mut().filter(|e| e.alive() && e.id != k.king && !k.carts.contains(&e.id)) {
            e.act = Act::Rest(0.5);
        }
        // Once, he finds another drum.
        let most = sim.run.as_ref().and_then(|r| r.boss.as_ref()).map_or(1.0, |b| b.most);
        if trick && !k.returned && health < most * 0.5 {
            k.returned = true;
            let id = sim.add_enemy(&d.cart, d.seat.with_y(0.0), 0.0);
            let tough = sim.run.as_ref().map_or(1.0, |r| r.tough(&data));
            if let Some(e) = sim.enemy_mut(id) {
                (e.crowd, e.health) = (true, e.health * tough);
            }
            k.carts.push(id);
            (k.silent, k.blow, k.next) = (None, None, 2.0);
            place(sim, d, k);
            sim.events.push(Event::Silence { on: false });
            return;
        }
    }

    let me = sim.player.pos;
    let to = flat(me - at);
    let near = to.length() < d.hand[1] && (me.y - at.y).abs() < 2.6;
    let Some((blow, t)) = &mut k.blow else {
        k.next -= DT;
        if k.next <= 0.0 {
            k.count += 1;
            let blow = if near && !far { if k.count % 2 == 0 { Blow::Quake } else { Blow::Hand } } else if k.silent.is_some() && k.count % 3 == 0 && to.length() < d.quake[1] && !far { Blow::Quake } else { Blow::Fire };
            k.blow = Some((blow, 0.0));
            let what = if blow == Blow::Fire { BlowKind::Spit } else { BlowKind::Claw };
            sim.events.push(Event::Warn { enemy: k.king, what, at });
        }
        return;
    };
    *t += DT;
    let (blow, t) = (*blow, *t);
    let due = match blow {
        Blow::Quake => d.quake[0],
        Blow::Fire => d.fire[0],
        Blow::Hand => d.hand[0],
    };
    if t < due {
        return;
    }
    let rest = if k.silent.is_some() { d.angry } else { d.calm };
    (k.blow, k.next) = (None, if far { rest * 0.55 } else { rest });
    match blow {
        Blow::Hand => {
            sim.events.push(Event::Swing { enemy: k.king, hit: near });
            if near {
                let push = to.normalize_or(Vec3::Z) * 13.0;
                sim.shoved(push, 6.0);
                sim.harm(d.hand[2], at);
            }
        }
        Blow::Quake => {
            sim.events.push(Event::Quake { at, wide: d.quake[1] });
            // Everything he stands on shakes: jump, and it's nothing.
            if sim.player.on_ground && to.length() < d.quake[1] && (me.y - at.y).abs() < 7.0 {
                sim.shoved(Vec3::ZERO, 8.0);
                sim.harm(d.quake[2], at);
            }
        }
        Blow::Fire => {
            let from = at + Vec3::Y * def.height * 0.9 + to.normalize_or(Vec3::Z) * 0.8;
            let n = d.fire[1] as u32 + k.silent.is_some() as u32 + if far { 2 + round.min(1) } else { 0 };
            for i in 0..n.max(1) {
                let time = (to.length() / d.fire[2]).clamp(0.8, 2.5);
                let side = Vec3::new(to.z, 0.0, -to.x).normalize_or(Vec3::X) * (i as f32 - (n - 1) as f32 * 0.5) * 3.4;
                let goal = me + sim.player.ahead(time) * 0.75 + side;
                sim.balls.push(Ball { at: from, vel: lob(from, goal, d.fire[2]), damage: d.fire[3], burst: d.fire[4], age: 0.0, yours: false, home: None, wax: false });
            }
            sim.events.push(Event::Spat { enemy: k.king, at: from });
        }
    }
}
