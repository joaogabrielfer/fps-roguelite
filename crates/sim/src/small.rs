//! Small bosses: somebody big behind a double door or a red question mark, and the Gentleman, who only walks by.
//! At most one in an act. They leave something behind when they fall. The numbers are in `[small]` of night.toml.

use crate::DT;
use crate::data::{BlowKind, Data, DoorKind};
use crate::enemy::Act;
use crate::gifts::Gift;
use crate::nav::Field;
use crate::player::flat;
use crate::run::{Phase, Run, Stop};
use crate::world::{Event, Hurt, Sim};
use glam::Vec3;
use serde::Serialize;
use std::sync::Arc;

/// Whoever only walks doesn't climb higher than this.
const STEP: f32 = 0.5;

/// The one who is here.
#[derive(Clone, Debug, Serialize)]
pub struct Small {
    pub id: u32,
    pub kind: String,
    pub name: String,
    /// All the health there was.
    pub most: f32,
    /// Only walking by. Nobody is hurt until you start it.
    pub calm: bool,
    pub age: f32,
    /// Turning around with the arms out: how long already. Before `twirl[0]` seconds it's only the warning.
    pub twirl: Option<f32>,
    next: f32,
    /// Seconds since it fell.
    pub over: Option<f32>,
    /// What it leaves behind.
    #[serde(skip)]
    pays: Vec<Gift>,
    /// The way it takes, and where that ends.
    #[serde(skip)]
    way: Arc<Field>,
    #[serde(skip)]
    to: Vec3,
}
impl PartialEq for Small {
    fn eq(&self, o: &Small) -> bool {
        (self.id, self.calm, self.twirl, self.over) == (o.id, o.calm, o.twirl, o.over)
    }
}

/// Who waits behind a door like that. Kept until you're in the room.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Waits {
    kind: String,
    #[serde(skip)]
    pub(crate) pays: Vec<Gift>,
}

/// The act for the count. In the ash there is one every few rooms.
fn act(r: &Run) -> usize {
    r.place().act + if r.ash > 0 { 1 + r.ash as usize / 4 } else { 0 }
}
/// Whether another one may come in this act.
pub(crate) fn may(r: &Run) -> bool {
    !r.small_acts.contains(&act(r))
}

/// With the Thirteenth Chair everything they leave is Royal.
fn pay(r: &Run, all: Vec<Gift>) -> Vec<Gift> {
    if r.item("thirteenth_chair") { all.iter().map(|_| Gift::Best).collect() } else { all }
}

/// You went through a double door, one with a small skull, or one with a question mark. The next room is a normal one of the same act.
pub(crate) fn behind(sim: &mut Sim, door: DoorKind) {
    let data = sim.data.clone();
    let d = &data.night.small;
    let (somebody, any) = (sim.rng.unit(), sim.rng.next_u32() as usize);
    let half = sim.rng.unit() < 0.5;
    let Some(r) = &mut sim.run else { return };
    let now = act(r);
    r.small_acts.insert(now);
    if door == DoorKind::Double {
        let kind = d.who[now.min(d.who.len() - 1)].clone();
        r.waits = Some(Waits { kind, pays: vec![Gift::Part, Gift::Mask] });
        r.fuller = d.people;
        return;
    }
    let pays = vec![Gift::Royal, if half { Gift::Part } else { Gift::Mask }];
    if door == DoorKind::Small {
        r.waits = Some(Waits { kind: d.who[any % d.who.len()].clone(), pays });
        r.fuller = d.people;
    } else if somebody < d.unknown && !r.came {
        // Something special: the one who only walks by.
        r.comes = true;
    } else {
        // Nobody big. Only everybody, and it's yours already.
        r.fuller = d.crowd;
        r.gifts.extend(pays);
    }
}

/// A new room: whoever waits here, or walks through.
pub(crate) fn enter(sim: &mut Sim) {
    let data = sim.data.clone();
    let d = &data.night.small;
    let Some(r) = &mut sim.run else { return };
    // You were faster out of the last one than what it left.
    if let Some(s) = r.small.take().filter(|s| s.over.is_some()) {
        r.gifts.extend(s.pays);
    }
    let waits = r.waits.take();
    r.passes = None;
    if r.place().kind != Stop::Room {
        return;
    }
    let now = act(r);
    if let Some(w) = waits {
        place(sim, &w.kind, false, w.pays);
        return;
    }
    let comes = std::mem::take(&mut r.comes);
    let once = !r.came;
    if !comes && (!may(r) || r.fights == 0) {
        return;
    }
    // Every act has one, if you brought the chair.
    if !comes && r.item("thirteenth_chair") && !r.place().ash {
        r.small_acts.insert(now);
        let kind = d.who[now.min(d.who.len() - 1)].clone();
        place(sim, &kind, false, vec![Gift::Royal]);
    } else if once && (comes || sim.rng.unit() < d.walks) {
        // Not at once: he comes in the middle of the fight.
        let [soon, late] = d.comes;
        let after = soon + (late - soon) * sim.rng.unit();
        if let Some(r) = &mut sim.run {
            r.passes = Some(after);
        }
    }
}

/// Waits for the middle of the fight, and then he walks in.
fn passes(sim: &mut Sim) {
    let Some(r) = &mut sim.run else { return };
    let Some(left) = &mut r.passes else { return };
    match r.phase {
        Phase::Fight => *left -= DT,
        Phase::Clear => *left = 0.0,
        _ => return,
    }
    // Before the last ones are gone, or he would come to an empty street.
    let left = sim.enemies.iter().filter(|e| e.alive()).count();
    let few = sim.run.as_ref().is_some_and(|r| r.phase == Phase::Fight && r.wave > 0 && r.wave_is_last(sim)) && (1..=3).contains(&left);
    let Some(r) = &mut sim.run else { return };
    if r.passes.is_some_and(|t| t > 0.0) && !few {
        return;
    }
    r.passes = None;
    let now = act(r);
    let who = sim.data.night.small.stroller.clone();
    if place(sim, &who, true, vec![Gift::Royal])
        && let Some(r) = &mut sim.run
    {
        r.came = true;
        r.small_acts.insert(now);
    }
}

/// Only he goes on walking while everything else stands still, or he bows. For the picture, not for the rules.
pub fn stroll(sim: &mut Sim, dt: f32, bows: bool) -> Option<Vec3> {
    let s = sim.run.as_ref()?.small.as_ref().filter(|s| s.calm)?;
    let (id, way, pace) = (s.id, s.way.clone(), sim.data.night.small.pace);
    let at = sim.enemy(id)?.pos;
    let dir = sim.run.as_ref()?.nav().0.next(&way, at, STEP).map(|n| flat(n - at).normalize_or_zero()).filter(|d| *d != Vec3::ZERO);
    let e = sim.enemy_mut(id)?;
    let dir = dir.unwrap_or_else(|| crate::look_dir(e.yaw, 0.0));
    let v = if bows { Vec3::ZERO } else { dir * pace };
    (e.vel, e.strolls, e.on_ground) = (v, Some(v), true);
    e.pos += v * dt;
    e.yaw += crate::angle_diff(crate::angles_to(dir).0, e.yaw) * (dt * 5.0).min(1.0);
    Some(dir)
}

/// Puts somebody into the room you're in, to try them out.
pub(crate) fn come(sim: &mut Sim, kind: &str) {
    let calm = kind == sim.data.night.small.stroller;
    if sim.in_run() && sim.data.enemies.get(kind).is_some_and(|e| e.small) {
        place(sim, kind, calm, vec![Gift::Royal]);
    }
}

/// False if there is no way through this room for somebody who only walks.
fn place(sim: &mut Sim, kind: &str, calm: bool, pays: Vec<Gift>) -> bool {
    let data = sim.data.clone();
    let Some(room) = data.maps[&sim.map].room.as_ref() else { return false };
    let me = sim.player.pos;
    let mut doors = room.door.clone();
    doors.sort_by(|a, b| a.distance(me).total_cmp(&b.distance(me)));
    let Some(r) = &sim.run else { return false };
    let nav = r.nav().0;
    // The one who walks by comes out not too far away, so you see it, and has a long way without steps.
    let mut from = doors.last().copied();
    let (mut to, mut way) = (from.unwrap_or(me), Arc::default());
    if calm {
        from = None;
        for goal in doors.iter().rev() {
            let field = nav.field(nav.under(*goal), STEP);
            let there = |d: &Vec3| nav.under(*d).map(|c| field.at(c)).filter(|n| *n != u16::MAX && *n > 12);
            if let Some(d) = doors.iter().copied().filter(|d| there(d).is_some()).min_by(|a, b| (a.distance(me) - 18.0).abs().total_cmp(&(b.distance(me) - 18.0).abs())) {
                (from, to, way) = (Some(d), *goal, Arc::new(field));
                break;
            }
        }
    }
    let Some(from) = from else { return false };
    let def = &data.enemies[kind];
    let later = r.place().act > 0;
    let id = sim.add_enemy(kind, from + Vec3::Y * 0.05, crate::angles_to(flat(me - from)).0);
    let tough = sim.run.as_ref().map_or(1.0, |r| r.tough(&data) * data.night.small.tougher.get(r.place().act).copied().unwrap_or(1.0));
    let Some(e) = sim.enemy_mut(id) else { return false };
    e.health *= tough;
    (e.crowd, e.act) = (!calm, Act::Rest(1.0));
    e.strolls = calm.then_some(Vec3::ZERO);
    e.dress = (later && !def.dress.is_empty()) as u32;
    let most = e.health;
    let Some(r) = &mut sim.run else { return false };
    let pays = pay(r, pays);
    r.small = Some(Small { id, kind: kind.into(), name: def.name.clone(), most, calm, age: 0.0, twirl: None, next: 3.0, over: None, pays, way, to });
    sim.events.push(Event::Small { enemy: id, calm });
    true
}

/// Whether hitting this one while they take a breath only hurts them, and how much.
pub(crate) fn swallows(sim: &Sim, id: u32) -> Option<f32> {
    let s = sim.run.as_ref()?.small.as_ref().filter(|s| s.id == id)?;
    Some(s.most * sim.data.night.small.swallow)
}

/// One step. Runs after your weapon, so it sees what you did.
pub(crate) fn step(sim: &mut Sim) {
    passes(sim);
    let data = sim.data.clone();
    let d = &data.night.small;
    let Some(mut s) = sim.run.as_ref().and_then(|r| r.small.clone()) else { return };
    s.age += DT;
    let me = sim.player.clone();
    let Some(e) = sim.enemy(s.id).filter(|e| e.alive()).cloned() else {
        // A moment to look at what you did, then something is yours.
        let was = s.over.unwrap_or(0.0);
        let now = (was + DT).min(9.0);
        if s.over.is_none() {
            let pays = sim.run.as_ref().map_or(1.0, |r| r.pays(&data));
            let at = sim.enemy(s.id).map_or(me.pos, |e| e.pos);
            if !s.calm {
                sim.events.push(Event::SmallDown { at });
                crate::gifts::spill(sim, at + Vec3::Y * 1.6, (d.teeth as f32 * pays).round() as u32);
            }
        }
        s.over = Some(now);
        if let Some(r) = &mut sim.run {
            if was < 0.9 && now >= 0.9 && !s.calm {
                r.gifts.extend(std::mem::take(&mut s.pays));
            }
            r.small = Some(s);
        }
        return;
    };
    if s.calm {
        // You started it.
        if e.health < s.most {
            s.calm = false;
            (s.next, s.age) = (2.0, 0.0);
            if let Some(e) = sim.enemy_mut(s.id) {
                (e.strolls, e.crowd, e.act) = (None, true, Act::Rest(1.0));
            }
            sim.events.push(Event::Angry { enemy: s.id, at: e.pos });
        } else {
            let gone = flat(s.to - e.pos).length() < 1.6 && (s.to.y - e.pos.y).abs() < 2.5;
            let dir = sim.run.as_ref().and_then(|r| r.nav().0.next(&s.way, e.pos, STEP)).map_or(Vec3::ZERO, |n| flat(n - e.pos).normalize_or_zero());
            // Now and then a small bow.
            let bows = s.age % 7.0 > 5.8;
            if let Some(e) = sim.enemy_mut(s.id) {
                e.strolls = Some(if bows { Vec3::ZERO } else { dir * d.pace });
            }
            if gone || s.age > 90.0 {
                sim.enemies.retain(|e| e.id != s.id);
                if let Some(r) = &mut sim.run {
                    r.small = None;
                }
                return;
            }
        }
    } else if s.kind == d.stroller {
        turn(sim, &mut s, &e, &me, &data);
    }
    // Slams that shake the ground.
    if data.enemies[&s.kind].quake[0] > 0.0 {
        quake(sim, &s, &e, &me, &data);
    }
    if let Some(r) = &mut sim.run {
        r.small = Some(s);
    }
}

/// The Gentleman turns, arms out. They pass over whoever slides, and under whoever is high enough.
fn turn(sim: &mut Sim, s: &mut Small, e: &crate::enemy::Enemy, me: &crate::player::Player, data: &Data) {
    let [warns, long, speed, reach, damage, every] = data.night.small.twirl;
    let fight = !matches!(sim.run.as_ref().map(|r| &r.phase), Some(crate::run::Phase::Arriving(_)));
    let half_gone = e.health < s.most * 0.5;
    let Some(t) = s.twirl else {
        s.next -= DT;
        let near = flat(me.pos - e.pos).length() < 16.0;
        if s.next <= 0.0 && near && fight && matches!(e.act, Act::None | Act::Rest(_)) && e.down <= 0.0 {
            s.twirl = Some(0.0);
            sim.events.push(Event::Warn { enemy: s.id, what: BlowKind::Claw, at: e.pos });
        }
        return;
    };
    let t = t + DT;
    s.twirl = Some(t);
    let dir = flat(me.pos + me.ahead(0.3) - e.pos).normalize_or_zero();
    let going = t >= warns;
    if let Some(e) = sim.enemy_mut(s.id) {
        e.act = Act::Rest(0.4);
        // It can't change its mind quickly.
        let was = e.strolls.unwrap_or(Vec3::ZERO);
        e.strolls = Some(if going { was + (dir * speed * if half_gone { 1.3 } else { 1.0 } - was) * (3.0 * DT) } else { Vec3::ZERO });
    }
    if going {
        let feet = me.pos.y - e.pos.y;
        let high = me.half(sim.movement()).y * 2.0;
        let far = flat(me.pos - e.pos).length();
        // The arms are this high over the ground.
        let hit = far < reach && feet < data.night.small.arms[1] && feet + high > data.night.small.arms[0];
        // Once is enough. After that you're on your way.
        if hit && sim.run.as_ref().is_some_and(|r| r.since_hurt > 1.2) {
            let before = sim.run.as_ref().map_or(0.0, |r| r.health);
            sim.harm(damage, e.pos);
            if sim.run.as_ref().is_some_and(|r| r.health < before) {
                sim.shoved(-dir * 14.0, 5.0);
            }
        }
        // Whoever stands in the way flies.
        let others: Vec<(u32, Vec3)> = sim.enemies.iter().filter(|o| o.id != s.id && o.alive() && o.since_ram > 1.0 && flat(o.pos - e.pos).length() < reach * 0.8 && (o.pos.y - e.pos.y).abs() < 1.5).map(|o| (o.id, flat(o.pos - e.pos).normalize_or(Vec3::X))).collect();
        for (id, to) in others {
            sim.hurt(id, Hurt { damage: damage * 1.5, push: to * 12.0 + Vec3::Y * 5.0, knock: true, ..Default::default() });
            if let Some(o) = sim.enemy_mut(id) {
                o.since_ram = 0.0;
                o.fling();
            }
        }
    }
    if t > warns + long * if half_gone { 1.35 } else { 1.0 } {
        s.twirl = None;
        s.next = every * if half_gone { 0.6 } else { 1.0 };
        if let Some(e) = sim.enemy_mut(s.id) {
            // Dizzy.
            (e.strolls, e.act) = (None, Act::Rest(2.0));
        }
    }
}

/// When its head comes down the ground shakes: jump, and it's nothing.
fn quake(sim: &mut Sim, s: &Small, e: &crate::enemy::Enemy, me: &crate::player::Player, data: &Data) {
    let [wide, damage] = data.enemies[&s.kind].quake;
    if !sim.events.iter().any(|x| matches!(x, Event::Swing { enemy, .. } if *enemy == s.id)) {
        return;
    }
    sim.events.push(Event::Quake { at: e.pos, wide });
    if me.on_ground && flat(me.pos - e.pos).length() < wide && (me.pos.y - e.pos.y).abs() < 3.0 {
        sim.shoved(Vec3::ZERO, 8.0);
        sim.harm(damage, e.pos);
    }
}
