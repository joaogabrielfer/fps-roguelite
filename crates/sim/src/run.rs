//! A run: rooms, the candle, level-ups and the Neighbour. Without one, a game is only practice.

use crate::data::{Movement, Stat, Weapon};
use crate::enemy::Ball;
use crate::nav::{Field, Nav};
use crate::player::flat;
use crate::world::{Event, Hurt, Sim, Timed};
use crate::{DT, map};
use glam::Vec3;
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::Arc;

/// A level-up choice. `rank` is 0 for Worn, 1 for Fine, 2 for Royal.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Card {
    pub stat: Stat,
    pub rank: usize,
}
pub const RANKS: [&str; 3] = ["Worn", "Fine", "Royal"];

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// Seconds until the first enemies.
    Arriving(f32),
    Fight,
    /// Everyone is dead and the exits are open.
    Clear,
    Over(End),
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum End {
    Killed,
    /// The Neighbour took the mask off.
    Unmasked,
    Won,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Neighbour {
    /// Between the feet. Walks through everything.
    pub at: Vec3,
    pub age: f32,
}

#[derive(Clone, Debug)]
pub struct Run {
    pub weapon: String,
    /// The first is 0.
    pub room: u32,
    pub phase: Phase,
    /// Seconds played, without the pauses.
    pub time: f32,
    pub health: f32,
    pub most_health: f32,
    pub shield: f32,
    pub since_hurt: f32,
    /// 0 to `most_wax`. 1 is a normal full candle.
    pub wax: f32,
    pub most_wax: f32,
    pub neighbour: Option<Neighbour>,
    pub kills: u32,
    pub level: u32,
    /// Kills towards the next level, and how many it takes.
    pub got: u32,
    pub need: u32,
    /// The choice on the table. The game waits for it.
    pub cards: Vec<Card>,
    pub taken: Vec<Card>,
    /// Level-ups still to be chosen after this one.
    owed: u32,
    five: bool,
    raised: BTreeMap<Stat, f32>,
    /// What a Royal card added, by what it raises.
    royal: Vec<Stat>,
    pub since_perfect: f32,
    pub since_kill: f32,
    sure_crit: bool,
    wave: usize,
    /// Who still has to come out.
    queue: Vec<(String, u32)>,
    next_out: f32,
    /// The weapon and the body with every card counted in.
    pub gear: Arc<Weapon>,
    pub legs: Arc<Movement>,
    nav: Arc<Nav>,
    field: Arc<Field>,
}

impl Run {
    pub fn get(&self, s: Stat) -> f32 {
        self.raised.get(&s).copied().unwrap_or(0.0)
    }
    pub fn has(&self, s: Stat) -> bool {
        self.royal.contains(&s)
    }
    /// Time stands still while you choose, and when it's over.
    pub fn waits(&self) -> bool {
        !self.cards.is_empty() || matches!(self.phase, Phase::Over(_))
    }
    /// How many times faster you attack.
    pub fn rate(&self) -> f32 {
        let twice = self.has(Stat::Rate) && self.since_perfect < 2.0;
        1.0 + self.get(Stat::Rate) * if twice { 2.0 } else { 1.0 }
    }
    /// Still to come out in this wave.
    pub fn coming(&self) -> usize {
        self.queue.iter().map(|q| q.1 as usize).sum()
    }
    /// Nobody else comes after these.
    pub fn wave_is_last(&self, sim: &Sim) -> bool {
        sim.map_def().room.as_ref().is_some_and(|r| self.wave >= r.wave.len())
    }
    pub fn nav(&self) -> (&Nav, &Field) {
        (&self.nav, &self.field)
    }
}

/// Starts a new run with a weapon.
pub fn start(sim: &mut Sim, weapon: &str) {
    let data = sim.data.clone();
    let Some(gear) = crate::weapon::chosen(&data, &sim.seconds, weapon) else { return };
    let d = &data.run;
    sim.arms = crate::weapon::Arms::new(weapon, &data);
    sim.bag.clear();
    sim.run = Some(Run {
        weapon: weapon.into(),
        room: 0,
        phase: Phase::Clear,
        time: 0.0,
        health: d.body.health,
        most_health: d.body.health,
        shield: 0.0,
        since_hurt: 9.0,
        wax: 1.0,
        most_wax: 1.0,
        neighbour: None,
        kills: 0,
        level: 0,
        got: 0,
        need: d.level.first,
        cards: vec![],
        taken: vec![],
        owed: 0,
        five: false,
        raised: BTreeMap::new(),
        royal: vec![],
        since_perfect: 9.0,
        since_kill: 9.0,
        sure_crit: false,
        wave: 0,
        queue: vec![],
        next_out: 0.0,
        gear: Arc::new(gear),
        legs: Arc::new(data.movement.clone()),
        nav: Arc::default(),
        field: Arc::default(),
    });
    enter(sim, 0, 0.0);
}

/// Goes into a room. You keep your speed.
pub(crate) fn enter(sim: &mut Sim, number: u32, speed: f32) {
    let data = sim.data.clone();
    let id = &data.run.rooms[number as usize % data.run.rooms.len()];
    let def = &data.maps[id];
    // Checked when the files were read.
    let Ok(solid) = map::build(def) else { return };
    let nav = Nav::new(&solid);
    sim.solid = Arc::new(solid);
    sim.map = id.clone();
    sim.enemies.clear();
    sim.balls.clear();
    sim.go(def.spawn.at, def.spawn.yaw);
    sim.player.vel = crate::look_dir(sim.player.yaw, 0.0) * speed;
    let Some(r) = &mut sim.run else { return };
    r.room = number;
    r.phase = Phase::Arriving(data.run.room.arrive);
    r.wax = r.wax.max(data.run.candle.start);
    r.neighbour = None;
    r.wave = 0;
    r.queue.clear();
    r.nav = Arc::new(nav);
    r.field = Arc::default();
    sim.events.push(Event::Room { number });
}

/// Puts new numbers into a run after the files changed.
pub fn refresh(sim: &mut Sim) {
    let data = sim.data.clone();
    let Some(r) = &mut sim.run else { return };
    let Some(mut w) = crate::weapon::chosen(&data, &sim.seconds, &r.weapon) else { return };
    let reach = 1.0 + r.get(Stat::Reach);
    for a in std::iter::once(&mut w.attack).chain(&mut w.second) {
        a.range *= reach;
        a.close_until *= 1.0;
        a.fade_from = a.fade_from.map(|f| f * reach);
        a.push *= 1.0 + r.get(Stat::Shove);
        a.lift *= 1.0 + r.get(Stat::Shove) * 0.5;
    }
    w.reload /= 1.0 + r.get(Stat::Handling);
    w.magazine = (w.magazine as f32 * (1.0 + r.get(Stat::Capacity))).round() as u32;
    let mut m = data.movement.clone();
    m.run.speed *= 1.0 + r.get(Stat::Speed);
    r.gear = Arc::new(w);
    r.legs = Arc::new(m);
    r.nav = Arc::new(Nav::new(&sim.solid));
}

/// Takes a card, counting from 0.
pub fn pick(sim: &mut Sim, which: usize) {
    let data = sim.data.clone();
    let Some(r) = &mut sim.run else { return };
    let Some(&card) = r.cards.get(which) else { return };
    let amount = data.run.cards[&card.stat].amounts[card.rank];
    *r.raised.entry(card.stat).or_default() += amount;
    r.taken.push(card);
    r.cards.clear();
    if card.rank == 2 && !r.has(card.stat) {
        r.royal.push(card.stat);
        if card.stat == Stat::Wax {
            r.most_wax = 1.25;
        }
    }
    r.five |= card.rank == 2 && card.stat == Stat::Luck;
    if card.stat == Stat::Health {
        r.most_health += amount;
        r.health += amount;
    }
    let nav = r.nav.clone();
    sim.events.push(Event::Took { card });
    refresh(sim);
    if let Some(r) = &mut sim.run {
        // The map didn't change.
        r.nav = nav;
    }
    deal(sim);
}

/// Puts cards on the table if a level-up is waiting.
fn deal(sim: &mut Sim) {
    let data = sim.data.clone();
    let l = &data.run.level;
    let Some(r) = &mut sim.run else { return };
    if r.owed == 0 || !r.cards.is_empty() {
        return;
    }
    r.owed -= 1;
    let loads = r.gear.magazine > 0;
    let mut left: Vec<Stat> = data.run.cards.iter().filter(|(_, c)| loads || !c.magazine).map(|(s, _)| *s).collect();
    let n = if std::mem::take(&mut r.five) { 5 } else { 3 };
    let luck = r.get(Stat::Luck) / l.luck.max(0.1);
    let royal = l.royal * (1.0 + luck);
    let fine = l.fine * (1.0 + luck * 0.5);
    while r.cards.len() < n && !left.is_empty() {
        let stat = left.swap_remove(sim.rng.next_u32() as usize % left.len());
        let roll = sim.rng.unit();
        let rank = if roll < royal { 2 } else if roll < royal + fine { 1 } else { 0 };
        r.cards.push(Card { stat, rank });
    }
    sim.events.push(Event::Cards);
}

/// What a hit is really worth, with every card counted in. Says whether it was critical.
pub fn worth(sim: &mut Sim, id: u32, damage: f32) -> (f32, bool) {
    let data = sim.data.clone();
    let fresh = sim.enemy(id).is_some_and(|e| !e.touched);
    if let Some(e) = sim.enemy_mut(id) {
        e.touched = true;
    }
    let Some(r) = &mut sim.run else { return (damage, false) };
    let l = &data.run.level;
    let mut d = damage * (1.0 + r.get(Stat::Damage));
    if fresh && r.has(Stat::Damage) {
        d *= 2.0;
    }
    let crit = std::mem::take(&mut r.sure_crit) || sim.rng.unit() < l.crit_chance + r.get(Stat::CritChance);
    if crit {
        d *= l.crit_damage + r.get(Stat::CritDamage);
    }
    (d, crit)
}

/// After somebody died from a critical hit.
pub fn crit_kill(sim: &mut Sim, at: Vec3, damage: f32) {
    let Some(r) = &mut sim.run else { return };
    r.sure_crit |= r.has(Stat::CritDamage);
    if r.has(Stat::CritChance) {
        blast(sim, at, 3.0, damage * 0.5);
    }
}

/// Hurts every enemy around a point.
pub fn blast(sim: &mut Sim, at: Vec3, wide: f32, damage: f32) {
    sim.events.push(Event::Burst { at, wide, yours: true });
    let data = sim.data.clone();
    let near: Vec<(u32, Vec3)> = sim
        .enemies
        .iter()
        .filter(|e| e.alive())
        .map(|e| (e.id, e.middle(&data.enemies[&e.kind]) - at))
        .filter(|(_, d)| d.length() < wide)
        .collect();
    for (id, d) in near {
        let push = flat(d).normalize_or_zero() * 11.0 + Vec3::Y * 6.0;
        sim.hurt(id, Hurt { damage, push, sweet: false, crit: false, knock: true, crash: false });
        if let Some(e) = sim.enemy_mut(id).filter(|e| !e.thrown) {
            e.fling();
        }
    }
    // It never hurts you. It throws you up.
    let to = sim.player.middle(&data.movement) - at;
    if to.length() < wide && !sim.player.on_ground {
        let up = (1.0 - to.length() / wide * 0.5) * 9.0;
        sim.player.push(flat(to).normalize_or_zero() * 5.0, data.movement.run.soft_cap);
        sim.player.vel.y = sim.player.vel.y.max(up);
        sim.player.slamming = false;
    }
}

impl Sim {
    /// Something hurt you.
    pub fn harm(&mut self, damage: f32, from: Vec3) {
        let mercy = self.data.run.body.mercy;
        let harder = self.data.run.room.harder;
        let Some(r) = self.run.as_mut().filter(|r| r.since_hurt >= mercy && !r.waits()) else { return };
        let damage = damage * (1.0 + harder * r.room as f32);
        let blocked = r.shield.min(damage);
        r.shield -= blocked;
        r.health = (r.health - (damage - blocked)).max(0.0);
        r.since_hurt = 0.0;
        self.events.push(Event::Harmed { damage, from });
        if r.health <= 0.0 {
            r.phase = Phase::Over(End::Killed);
            self.events.push(Event::Over { end: End::Killed });
        }
    }
}

/// One step of everything that isn't fighting. Runs last, so it sees what happened.
pub fn step(sim: &mut Sim) {
    let data = sim.data.clone();
    let d = &data.run;
    let Some(r) = &mut sim.run else { return };
    if matches!(r.phase, Phase::Over(_)) {
        return;
    }
    r.time += DT;
    for t in [&mut r.since_hurt, &mut r.since_perfect, &mut r.since_kill] {
        *t = (*t + DT).min(9.0);
    }

    // What this step's kills are worth.
    let mut kills = vec![];
    for e in &sim.events {
        match e {
            Event::Kill { crash, .. } => kills.push(*crash),
            Event::Timing { good: true, what: Timed::Slide | Timed::Jump, .. } => r.since_perfect = 0.0,
            _ => {}
        }
    }
    for crash in kills {
        r.kills += 1;
        r.since_kill = 0.0;
        let k = if r.wax < d.candle.low { d.candle.low_refill } else { 1.0 } * if crash { d.candle.crash } else { 1.0 };
        r.wax = (r.wax + d.candle.kill * (1.0 + r.get(Stat::Wax)) * k).min(r.most_wax);
        let over = (r.health + d.body.kill - r.most_health).max(0.0);
        r.health = (r.health + d.body.kill).min(r.most_health);
        if r.has(Stat::Health) {
            r.shield = (r.shield + over).min(r.most_health * 0.3);
        }
        r.got += 1;
        if r.got >= r.need {
            r.got = 0;
            r.level += 1;
            r.need += d.level.more;
            r.owed += 1;
        }
    }

    let alive = sim.enemies.iter().filter(|e| e.alive()).count();
    let room = data.maps[&sim.map].room.as_ref();
    match r.phase {
        Phase::Arriving(t) if t > DT => r.phase = Phase::Arriving(t - DT),
        Phase::Arriving(_) => r.phase = Phase::Fight,
        Phase::Fight => {
            // Nobody around, nothing burns. So looking for the last ones costs nearly nothing.
            let faster = (1.0 + d.candle.faster * r.room as f32) * (alive as f32 / d.candle.crowd).min(1.0);
            r.wax = (r.wax - DT / d.candle.seconds * faster).max(0.0);
            if let Some(room) = room {
                let more = 1.0 + d.room.more * r.room as f32;
                if r.queue.is_empty() && room.wave.get(r.wave).is_some_and(|w| alive <= (w.when as f32 * more) as usize) {
                    r.queue = room.wave[r.wave].who.iter().map(|(k, n)| (k.clone(), (*n as f32 * more).round() as u32)).collect();
                    r.wave += 1;
                    sim.events.push(Event::Wave);
                } else if alive == 0 && r.queue.is_empty() && r.wave >= room.wave.len() {
                    r.phase = Phase::Clear;
                    r.neighbour = None;
                    sim.balls.clear();
                    if r.room + 1 >= d.length {
                        r.phase = Phase::Over(End::Won);
                        sim.events.push(Event::Over { end: End::Won });
                    } else {
                        sim.events.push(Event::Cleared);
                    }
                }
            }
        }
        _ => {}
    }
    come_out(sim);
    neighbour(sim);
    look_around(sim);
    deal(sim);

    // Out through an open door.
    if sim.run.as_ref().is_some_and(|r| r.phase == Phase::Clear && !r.waits())
        && let Some(room) = room
    {
        let at = sim.player.middle(&data.movement);
        let out = room.exit.iter().any(|x| {
            let d = (at - x.at - Vec3::Y * x.size.y * 0.5).abs();
            d.cmplt(x.size * 0.5).all()
        });
        if out {
            let (next, speed) = (sim.run.as_ref().map_or(0, |r| r.room + 1), sim.player.speed());
            enter(sim, next, speed);
        }
    }
}

/// Lets the ones who are waiting out of a door, never one right next to you.
fn come_out(sim: &mut Sim) {
    let data = sim.data.clone();
    let Some(room) = data.maps[&sim.map].room.as_ref() else { return };
    let Some(r) = &mut sim.run else { return };
    r.next_out -= DT;
    if r.queue.is_empty() || r.next_out > 0.0 || sim.enemies.len() > 90 {
        return;
    }
    r.next_out = 0.11;
    let i = sim.rng.next_u32() as usize % r.queue.len();
    let kind = r.queue[i].0.clone();
    let def = &data.enemies[&kind];
    let n = def.row.max(1).min(r.queue[i].1);
    r.queue[i].1 -= n;
    r.queue.retain(|q| q.1 > 0);
    let health = 1.0 + data.run.room.tougher * r.room as f32;
    let me = sim.player.pos;
    let mut doors: Vec<Vec3> = room.door.iter().copied().filter(|d| d.distance(me) > 11.0).collect();
    if doors.is_empty() {
        doors = room.door.clone();
        doors.sort_by(|a, b| b.distance(me).total_cmp(&a.distance(me)));
        doors.truncate(1);
    }
    let door = doors[sim.rng.next_u32() as usize % doors.len()];
    let to = flat(me - door).normalize_or(Vec3::Z);
    let side = Vec3::new(to.z, 0.0, -to.x);
    let half = Vec3::new(def.width, def.height, def.width) * 0.5;
    for k in 0..n {
        let off = (k as f32 - (n - 1) as f32 * 0.5) * (def.width + 0.35);
        let mut at = door + side * off + Vec3::Y * 0.05;
        if sim.solid.inside(at + Vec3::Y * half.y, half).is_some() {
            at = door + Vec3::Y * 0.05;
        }
        let id = sim.add_enemy(&kind, at, crate::angles_to(to).0);
        if let Some(e) = sim.enemy_mut(id) {
            e.health *= health;
            e.crowd = true;
            e.act = crate::enemy::Act::Rest(0.4);
        }
        sim.events.push(Event::Came { enemy: id, at });
    }
}

fn neighbour(sim: &mut Sim) {
    let data = sim.data.clone();
    let d = &data.run.neighbour;
    let feet = sim.player.pos;
    let Some(r) = &mut sim.run else { return };
    let Some(n) = &mut r.neighbour else {
        if r.phase == Phase::Fight && r.wax <= 0.0 {
            // In front of you, far away, so you see them come.
            let look = crate::look_dir(sim.player.yaw + sim.rng.range(-0.5, 0.5), 0.0);
            r.neighbour = Some(Neighbour { at: feet + look * d.far, age: 0.0 });
            sim.events.push(Event::Neighbour { here: true });
        }
        return;
    };
    if r.wax >= d.leave {
        r.neighbour = None;
        sim.events.push(Event::Neighbour { here: false });
        return;
    }
    n.age += DT;
    let to = feet - n.at;
    let speed = d.speed + d.faster * n.age;
    n.at += to.normalize_or_zero() * speed * DT;
    if flat(to).length() < d.reach && to.y.abs() < 1.8 {
        let from = n.at;
        r.health = (r.health - d.damage).max(0.0);
        r.since_hurt = 0.0;
        sim.events.push(Event::Harmed { damage: d.damage, from });
        sim.events.push(Event::Pulled);
        if r.health <= 0.0 {
            r.phase = Phase::Over(End::Unmasked);
            sim.events.push(Event::Over { end: End::Unmasked });
        } else {
            // Comes again from far away, so there's time to do something about it.
            let back = -flat(to).normalize_or(crate::look_dir(sim.player.yaw, 0.0));
            r.neighbour = Some(Neighbour { at: feet + back * d.far, age: 0.0 });
        }
    }
}

/// Finds out again how to get to you, now and then.
fn look_around(sim: &mut Sim) {
    if sim.tick % 24 != 0 {
        return;
    }
    let feet = sim.player.pos;
    let Some(r) = &mut sim.run else { return };
    let goal = r.nav.under(feet).or(r.field.goal);
    if goal != r.field.goal || r.field.goal.is_none() {
        let up = sim.data.enemies.values().fold(0.0f32, |a, e| a.max(e.climb));
        r.field = Arc::new(r.nav.field(goal, up));
    }
}

/// The balls and the run, for the number that tells games apart.
pub fn print(sim: &Sim, mut add: impl FnMut(Vec3)) {
    let Some(r) = &sim.run else { return };
    add(Vec3::new(r.health, r.wax, r.got as f32));
    add(Vec3::new(r.time, r.room as f32, r.taken.len() as f32));
    add(r.neighbour.map_or(Vec3::ZERO, |n| n.at));
    for Ball { at, vel, .. } in &sim.balls {
        add(*at);
        add(*vel);
    }
}
