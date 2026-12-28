//! Whoever waits at the end of an act. What they all have in common is here: their health, the others who keep coming,
//! what they leave behind. How each fight goes is in its own file.

mod flood;
pub mod judges;
mod king;

pub use flood::Flood;
pub(crate) use flood::bat;
pub use judges::{Judges, rules};
pub use king::{Blow, King};

use crate::data::Room;
use crate::enemy::Act;
use crate::gifts::Gift;
use crate::player::flat;
use crate::run::{Phase, Run};
use crate::world::{Event, Sim};
use crate::{DT, Vec3};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Boss {
    pub name: String,
    /// Everybody whose health counts. The dead stay in the list.
    pub who: Vec<u32>,
    /// All of it together, now and at the start.
    pub health: f32,
    pub most: f32,
    /// Seconds since it began.
    pub age: f32,
    /// Seconds until somebody else comes.
    pub(crate) next: f32,
    /// Seconds since it was over.
    pub over: Option<f32>,
    /// It knows one more trick tonight.
    pub trick: bool,
    /// It can get up once more, and seconds since it did.
    pub(crate) again: bool,
    pub since_up: f32,
    /// Which round it is in, from 0, and how many there are.
    pub round: u32,
    pub rounds: u32,
    /// Seconds until it breaks free and the next round begins.
    pub freeing: Option<f32>,
    /// Seconds since it was last within reach of a fist, and whether you're far away.
    pub since_close: f32,
    pub far: bool,
    pub kind: Kind,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Judges(Judges),
    Flood(Flood),
    King(King),
}

/// Whoever waits in this room takes their place.
pub fn enter(sim: &mut Sim) {
    let data = sim.data.clone();
    let Some(d) = data.maps[&sim.map].room.as_ref().and_then(|r| r.boss.as_ref()) else { return };
    let Some(r) = &sim.run else { return };
    let trick = r.night.has("tricks") || r.night.knows.contains(&sim.map);
    let tougher = r.tough(&data) * data.night.bosses[r.night.long];
    let again = r.night.has("again");
    let (kind, who) = if let Some(j) = &d.judges {
        judges::enter(sim, j, trick)
    } else if let Some(f) = &d.flood {
        flood::enter(sim, f)
    } else if let Some(k) = &d.king {
        king::enter(sim, k)
    } else {
        return;
    };
    let mut most = 0.0;
    for e in &mut sim.enemies {
        e.health *= tougher;
        e.crowd = true;
        if who.contains(&e.id) {
            most += e.health;
        }
    }
    let rounds = d.rounds.max(1);
    let boss = Boss { name: d.name.clone(), who, health: most, most, age: 0.0, next: 0.0, over: None, trick, again, since_up: 9.0, round: 0, rounds, freeing: None, since_close: 0.0, far: false, kind };
    if let Some(r) = &mut sim.run {
        r.boss = Some(boss);
    }
}

/// How many of them are alive. None if this room has no such thing.
pub fn left(sim: &Sim) -> Option<usize> {
    let b = sim.run.as_ref()?.boss.as_ref()?;
    Some(b.who.iter().filter(|id| sim.enemy(**id).is_some_and(|e| e.alive())).count())
}

/// Nobody can die while the drums play, except the drums.
pub(crate) fn spares(sim: &Sim, id: u32) -> bool {
    match sim.run.as_ref().and_then(|r| r.boss.as_ref()).map(|b| &b.kind) {
        Some(Kind::King(k)) => k.silent.is_none() && !k.carts.contains(&id),
        _ => false,
    }
}
/// The King's drums are broken, and everybody watches.
pub fn quiet(sim: &Sim) -> bool {
    sim.run.as_ref().and_then(|r| r.boss.as_ref()).is_some_and(|b| b.over.is_none() && matches!(&b.kind, Kind::King(k) if k.silent.is_some()))
}
/// How much health it must have left at the end of a round.
pub(crate) fn floor_of(most: f32, rounds: u32, round: u32) -> f32 {
    if rounds <= 1 { 0.0 } else { most * (rounds - 1 - round.min(rounds - 1)) as f32 / rounds as f32 }
}

/// A hit on somebody big stops at the end of the round. This is what is left of it.
pub(crate) fn cap(sim: &Sim, id: u32, damage: f32) -> f32 {
    let Some(b) = sim.run.as_ref().and_then(|r| r.boss.as_ref()) else { return damage };
    if b.over.is_some() || b.round + 1 >= b.rounds || !b.who.contains(&id) {
        return damage;
    }
    let floor = floor_of(b.most, b.rounds, b.round);
    let Some(e) = sim.enemy(id).filter(|e| e.alive()) else { return damage };
    let others: f32 = b.who.iter().filter(|w| **w != id).filter_map(|w| sim.enemy(*w)).map(|e| if e.alive() { e.health.max(0.0) } else { 0.0 }).sum();
    let room = (floor - others).max(0.0);
    damage.min((e.health - room).max(0.0))
}

/// How many times more a hit on this one does right now.
pub(crate) fn soft(sim: &Sim, id: u32) -> f32 {
    match sim.run.as_ref().and_then(|r| r.boss.as_ref()).map(|b| &b.kind) {
        Some(Kind::Flood(f)) if f.barrel == id && f.open > 0.0 => f.soft,
        _ => 1.0,
    }
}

/// How broken a leg of the judges' stand is, from 0 to 1. None if this isn't one.
pub fn leg_broken(sim: &Sim, id: u32) -> Option<f32> {
    let r = sim.run.as_ref()?;
    let b = r.boss.as_ref()?;
    let Kind::Judges(j) = &b.kind else { return None };
    if !j.legs.contains(&id) {
        return None;
    }
    let e = sim.enemy(id)?;
    let def = sim.data.enemies.get(&e.kind)?;
    let most = (def.health * r.tough(&sim.data) * sim.data.night.bosses[r.night.long]).max(0.01);
    Some((1.0 - e.health / most).clamp(0.0, 1.0))
}

/// A ball of yours came back to the one who threw it.
pub(crate) fn back(sim: &mut Sim, id: u32, at: Vec3) {
    let judges = sim.run.as_ref().and_then(|r| r.boss.as_ref()).is_some_and(|b| matches!(&b.kind, Kind::Judges(_)));
    if judges {
        judges::back(sim, id, at);
    }
}

/// Once the waves are over a few others keep coming, so the candle has something to burn on.
pub(crate) fn others(r: &mut Run, room: &Room, crowd: usize) {
    let (Some(b), Some(d)) = (&mut r.boss, &room.boss) else { return };
    if b.freeing.is_some() { return; }
    b.next -= DT;
    let quiet = matches!(&b.kind, Kind::King(k) if k.silent.is_some());
    if quiet || r.wave < room.wave.len() || !r.queue.is_empty() || crowd >= d.keep || b.next > 0.0 {
        return;
    }
    b.next = d.every;
    r.queue = d.who.iter().map(|(k, n)| (k.clone(), *n)).collect();
}

/// It's over: everyone else drops where they stand.
pub(crate) fn over(sim: &mut Sim) {
    let Some(b) = sim.run.as_mut().and_then(|r| r.boss.as_mut()) else { return };
    b.over = Some(0.0);
    if let Kind::Judges(j) = &mut b.kind {
        j.calm();
    }
    for e in sim.enemies.iter_mut().filter(|e| e.alive()) {
        (e.health, e.dead_for, e.act, e.grabbed) = (0.0, 0.0, Act::None, false);
    }
    sim.arms.holding = None;
    flood::dry(sim);
}

/// Before anybody moves: what carries people along.
pub(crate) fn before(sim: &mut Sim) {
    king::drive(sim);
}

/// One step. Runs after your weapon, so it sees what you did.
pub fn step(sim: &mut Sim) {
    let data = sim.data.clone();
    let Some(d) = data.maps[&sim.map].room.as_ref().and_then(|r| r.boss.as_ref()) else { return };
    let Some(mut b) = sim.run.as_ref().and_then(|r| r.boss.clone()) else { return };
    let fight = sim.run.as_ref().is_some_and(|r| r.phase == Phase::Fight);
    b.age += DT;
    b.since_up = (b.since_up + DT).min(9.0);
    if fight && let Some(left) = b.freeing {
        if left <= DT {
            b.freeing = None;
            b.round = (b.round + 1).min(b.rounds.saturating_sub(1));
        } else {
            b.freeing = Some(left - DT);
        }
    }
    // Is it close enough to hit by itself, or far away?
    let p = sim.player.pos;
    let (mut close, mut far) = (false, true);
    for id in &b.who {
        let Some(e) = sim.enemy(*id).filter(|e| e.alive()) else { continue };
        let to = e.pos - p;
        if flat(to).length() <= d.close && to.y.abs() <= d.close * 1.5 {
            close = true;
        }
        if flat(to).length() <= d.far {
            far = false;
        }
    }
    b.far = fight && far && b.who.iter().any(|id| sim.enemy(*id).is_some_and(|e| e.alive()));
    b.since_close = if !fight || close { 0.0 } else { (b.since_close + DT).min(999.0) };
    if let Some(t) = &mut b.over {
        // A moment to look at what you did, then something is yours.
        let before = *t;
        *t = (*t + DT).min(9.0);
        if before < 1.7
            && *t >= 1.7
            && !d.drop.is_empty()
            && let Some(r) = &mut sim.run
        {
            r.gifts.push_back(Gift::Drop(d.drop.clone()));
        }
    }

    // Not yet.
    let alive = b.who.iter().any(|id| sim.enemy(*id).is_some_and(|e| e.alive()));
    if fight && !alive && b.again {
        (b.again, b.since_up) = (false, 0.0);
        let part = sim.run.as_ref().and_then(|r| r.night.much(&data, "again")).unwrap_or(0.4);
        let each = b.most * part / b.who.len().max(1) as f32;
        let mut at = Vec3::ZERO;
        for e in sim.enemies.iter_mut().filter(|e| b.who.contains(&e.id)) {
            (e.health, e.dead_for, e.down) = (each, 0.0, 0.0);
            at = e.pos;
        }
        b.health = b.most * part;
        b.round = (0..b.rounds).rev().find(|r| b.rounds <= 1 || b.health > floor_of(b.most, b.rounds, *r)).unwrap_or(0);
        b.freeing = None;
        sim.events.push(Event::GotUp { at });
    }

    // What you did to them comes back as wax.
    let now: f32 = b.who.iter().filter_map(|id| sim.enemy(*id)).map(|e| e.health.max(0.0)).sum();
    let hurt = (b.health - now).max(0.0);
    b.health = now;
    // A round is over when it can lose no more. Then it breaks free for a moment.
    if fight && b.over.is_none() && b.freeing.is_none() && b.round + 1 < b.rounds && now <= floor_of(b.most, b.rounds, b.round) + (b.most * 1e-4).max(0.001) {
        b.freeing = Some(d.free);
        let mut at = Vec3::ZERO;
        let mut n = 0.0;
        for e in sim.enemies.iter().filter(|e| e.alive() && b.who.contains(&e.id)) {
            at += e.pos + Vec3::Y * data.enemies[&e.kind].height * 0.5;
            n += 1.0;
        }
        let at = if n > 0.0 { at / n } else { p };
        sim.events.push(Event::BreaksFree { at, round: b.round });
    }
    if let Some(r) = &mut sim.run {
        r.wax = (r.wax + hurt / b.most.max(1.0) * d.wax).min(r.most_wax);
        // The others look at it.
        r.boss = Some(b.clone());
    }
    let paused = b.freeing.is_some();
    let mut kind = b.kind.clone();
    match (&mut kind, &d.judges, &d.flood, &d.king) {
        (Kind::Judges(j), Some(jd), ..) => {
            let come = b.since_close + jd.jump >= d.close_every;
            judges::step(sim, jd, j, fight && !paused, b.round, b.far, come)
        }
        (Kind::Flood(f), _, Some(fd), _) => {
            let come = b.since_close >= d.close_every * 0.65;
            flood::step(sim, fd, f, fight, b.trick, b.round, paused, b.far, come)
        }
        (Kind::King(k), .., Some(kd)) => king::step(sim, kd, k, fight, b.trick, d.wax, b.round, paused, b.far),
        _ => {}
    }
    b.kind = kind;
    if let Some(r) = &mut sim.run {
        r.boss = Some(b);
    }
}

/// Whoever is inside this box now stands on top of it.
pub(crate) fn on_top(sim: &mut Sim, at: Vec3, size: Vec3) {
    let top = at.y + size.y;
    let wide = sim.data.movement.body.width;
    let inside = |p: Vec3, wide: f32| {
        let to = (p - at).abs();
        to.x < (size.x + wide) * 0.5 && to.z < (size.z + wide) * 0.5 && p.y < top
    };
    // Under an awning there is no room for that, so you come out beside it.
    let solid = &sim.solid;
    let free = |p: Vec3, half: Vec3| {
        let fits = |p: Vec3| solid.inside(p + Vec3::Y * (half.y + 0.01), half).is_none();
        let around = (0..160).map(|i| Vec3::new((i as f32 * 2.4).cos(), 0.0, (i as f32 * 2.4).sin()) * (i as f32 * 0.04));
        around.map(|o| p + o).find(|p| fits(*p)).unwrap_or(p)
    };
    if inside(sim.player.pos, wide) {
        sim.player.pos = free(sim.player.pos.with_y(top + 0.02), sim.player.half(&sim.data.movement));
        sim.player.vel.y = sim.player.vel.y.max(0.0);
    }
    for e in &mut sim.enemies {
        let d = &sim.data.enemies[&e.kind];
        if !d.fixed() && inside(e.pos, d.width) {
            e.pos = free(e.pos.with_y(top + 0.02), Vec3::new(d.width, d.height, d.width) * 0.5);
        }
    }
}

/// For the number that tells games apart.
pub(crate) fn print(b: &Boss, add: &mut impl FnMut(Vec3)) {
    add(Vec3::new(b.health, b.next, b.age));
    add(Vec3::new(b.round as f32, b.freeing.unwrap_or(-1.0), b.since_close));
    match &b.kind {
        Kind::Judges(j) => {
            add(Vec3::from_slice(&j.fill));
            add(Vec3::new(j.peace, j.far_next, j.waves.len() as f32));
        }
        Kind::Flood(f) => add(Vec3::new(f.height, f.next, f.open)),
        Kind::King(k) => add(Vec3::new(k.along, k.next, k.turn)),
    }
}
