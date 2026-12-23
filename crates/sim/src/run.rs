//! A run: acts and rooms, the candle, level-ups and the Neighbour. What the doors give is in `gifts`. Without one, a game is only practice.

use crate::data::{Movement, Stat, Weapon};
use crate::enemy::Ball;
use crate::gifts::{self, Ask, Curse, Gift, Thing, Worn};
use crate::nav::{Field, Nav};
use crate::player::flat;
use crate::world::{Event, Hurt, Sim, Timed};
use crate::{DT, map};
use glam::Vec3;
use serde::Serialize;
use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

pub use crate::gifts::Card;

/// What a place on the way is for.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Stop {
    Room,
    Boss,
    /// Nobody there who wants to hurt you.
    Calm,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Place {
    pub map: String,
    pub act: usize,
    pub kind: Stop,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// Seconds until the first enemies.
    Arriving(f32),
    Fight,
    /// Everyone is dead and the exits are open.
    Clear,
    Over(End),
    /// Not a run at all: the grey room, with things on you to try out.
    Practice,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, serde::Deserialize)]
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
    /// Everywhere this run goes, in order.
    pub plan: Vec<Place>,
    /// Where you are on it. The first is 0.
    pub room: u32,
    /// How many fights came before this one. They get harder with it.
    pub fights: u32,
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
    /// The choice on the table, and why. The game waits for it.
    pub cards: Vec<Card>,
    pub ask: Ask,
    /// What still has to be chosen after it.
    pub gifts: VecDeque<Gift>,
    pub taken: Vec<Card>,
    /// Level-ups still to be chosen after this one.
    owed: u32,
    five: bool,
    raised: BTreeMap<Stat, f32>,
    /// What a Royal card added, by what it raises.
    royal: Vec<Stat>,
    pub masks: Vec<Worn>,
    /// How many masks fit on the belt.
    pub hooks: usize,
    /// What each of them does at its level.
    pub powers: BTreeMap<String, f32>,
    pub parts: Vec<String>,
    /// Parts that aren't on the weapon.
    pub sack: Vec<String>,
    /// Items, relics and what is one of a kind, in the order you got them.
    pub items: Vec<String>,
    pub quirks: crate::items::Quirks,
    /// A second attack chosen by hand, for trying things out.
    pub(crate) forced: Option<String>,
    pub teeth: u32,
    /// What the ways out of this room offer, in the order of the map.
    pub doors: Vec<crate::data::DoorKind>,
    pub offered_curse: Curse,
    pub curse: Option<Curse>,
    /// The room whose door gave you that.
    pub cursed_in: u32,
    /// For sale here, and how many of them you can still buy.
    pub stock: Vec<Card>,
    pub buys: u32,
    /// Rooms until a door can lead to the stall again.
    pub(crate) shop_rest: u32,
    /// Your weapon is on the smith's table until you leave.
    pub(crate) at_work: bool,
    /// Only for trying things out: no rooms, no doors, nothing burns and nobody dies.
    pub practice: bool,
    /// The parts and the sack of the weapons you aren't holding, in the grey room.
    pub(crate) others: BTreeMap<String, (Vec<String>, Vec<String>)>,
    /// This room has this many times more people.
    pub fuller: f32,
    /// Seconds in the air, and on this slide.
    pub air: f32,
    pub slide: f32,
    /// Hits or shots in a row.
    pub row: u32,
    pub since_row: f32,
    pub since_bang: f32,
    /// The second wave of a slam: when, where and how hard.
    pub(crate) after: Option<(f32, Vec3, f32)>,
    pub(crate) veil_torn: bool,
    /// The next shot fires twice.
    pub(crate) twice: bool,
    pub since_perfect: f32,
    pub since_kill: f32,
    /// Kills that followed each other.
    pub streak: u32,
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
    /// This is the first room with it.
    pub fn fresh_curse(&self) -> bool {
        self.curse.is_some() && self.room == self.cursed_in.wrapping_add(1)
    }
    /// Time stands still while you choose, and when it's over.
    pub fn waits(&self) -> bool {
        !self.cards.is_empty() || matches!(self.phase, Phase::Over(_))
    }
    /// How many times faster you attack.
    pub fn rate(&self) -> f32 {
        let twice = self.has(Stat::Rate) && self.since_perfect < 2.0;
        let row = if self.part("hair_trigger") { 1.0 + 0.11 * self.row.min(9) as f32 } else { 1.0 };
        (1.0 + self.get(Stat::Rate) * if twice { 2.0 } else { 1.0 }) * row
    }
    pub fn place(&self) -> &Place {
        &self.plan[(self.room as usize).min(self.plan.len() - 1)]
    }
    /// Gives health back. What goes past the top can become a shield.
    pub fn heal(&mut self, by: f32) {
        let over = (self.health + by - self.most_health).max(0.0);
        self.health = (self.health + by).min(self.most_health);
        if self.has(Stat::Health) || self.stitched("overfull") {
            self.shield = (self.shield + over).min(self.most_health * 0.3);
        }
    }
    /// Still to come out in this wave.
    pub fn coming(&self) -> usize {
        self.queue.iter().map(|q| q.1 as usize).sum()
    }
    /// Nobody else comes after these.
    pub fn wave_is_last(&self, sim: &Sim) -> bool {
        sim.map_def().room.as_ref().is_some_and(|r| self.wave >= r.wave.len())
    }
    /// Everyone who was going to come has come.
    pub(crate) fn wave_done(&self, waves: usize) -> bool {
        self.wave >= waves && self.queue.is_empty()
    }
    pub fn nav(&self) -> (&Nav, &Field) {
        (&self.nav, &self.field)
    }
}

/// Starts a new run with a weapon.
pub fn start(sim: &mut Sim, weapon: &str) {
    let data = sim.data.clone();
    // Every run starts with the second attack the weapon comes with.
    let Some(new) = blank(sim, weapon, &BTreeMap::new()) else { return };
    sim.arms = crate::weapon::Arms::new(weapon, &data);
    sim.bag.clear();
    sim.run = Some(Run { plan: plan(sim), ..new });
    enter(sim, 0, 0.0);
}

/// You at the start of a run, with nothing yet.
pub(crate) fn blank(sim: &Sim, weapon: &str, seconds: &BTreeMap<String, String>) -> Option<Run> {
    let data = &sim.data;
    let gear = crate::weapon::chosen(data, seconds, weapon)?;
    let d = &data.run;
    Some(Run {
        weapon: weapon.into(),
        plan: vec![Place { map: sim.map.clone(), act: 0, kind: Stop::Calm }],
        room: 0,
        fights: 0,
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
        ask: Ask::LevelUp,
        gifts: VecDeque::new(),
        taken: vec![],
        owed: 0,
        five: false,
        raised: BTreeMap::new(),
        royal: vec![],
        masks: vec![],
        hooks: d.masks.hooks,
        powers: BTreeMap::new(),
        parts: vec![],
        sack: vec![],
        items: vec![],
        quirks: Default::default(),
        forced: None,
        teeth: 0,
        doors: vec![],
        offered_curse: Curse::ThinSkin,
        curse: None,
        cursed_in: 0,
        stock: vec![],
        buys: 0,
        shop_rest: 0,
        at_work: false,
        practice: false,
        others: BTreeMap::new(),
        fuller: 1.0,
        air: 0.0,
        slide: 0.0,
        row: 0,
        since_row: 9.0,
        since_bang: 99.0,
        after: None,
        veil_torn: false,
        twice: false,
        since_perfect: 9.0,
        since_kill: 9.0,
        streak: 0,
        sure_crit: false,
        wave: 0,
        queue: vec![],
        next_out: 0.0,
        gear: Arc::new(gear),
        legs: Arc::new(data.movement.clone()),
        nav: Arc::default(),
        field: Arc::default(),
    })
}

/// Counts a card in.
pub(crate) fn raise(r: &mut Run, data: &crate::Data, stat: Stat, rank: usize) {
    let amount = data.run.cards[&stat].amounts[rank];
    *r.raised.entry(stat).or_default() += amount;
    if rank == 2 && !r.has(stat) {
        r.royal.push(stat);
        if stat == Stat::Wax {
            r.most_wax = 1.25;
        }
    }
    r.five |= rank == 2 && stat == Stat::Luck;
    if stat == Stat::Health {
        r.most_health += amount;
        r.health += amount;
    }
}
/// Forgets every card of a kind.
pub(crate) fn lower(r: &mut Run, stat: Stat) {
    r.raised.remove(&stat);
    r.royal.retain(|s| *s != stat);
    if stat == Stat::Wax {
        r.most_wax = 1.0;
        r.wax = r.wax.min(1.0);
    }
    if !r.has(Stat::Health) {
        r.shield = 0.0;
    }
}

/// The way through the night: every act's rooms in a new order, never the same one twice in a row.
fn plan(sim: &mut Sim) -> Vec<Place> {
    let data = sim.data.clone();
    let mut out: Vec<Place> = vec![];
    for (act, a) in data.run.act.iter().enumerate() {
        let mut left: Vec<&String> = vec![];
        for i in 0..a.length {
            if left.is_empty() {
                left = a.rooms.iter().collect();
            }
            let fits: Vec<usize> = (0..left.len()).filter(|k| out.last().is_none_or(|p| p.map != *left[*k])).collect();
            // The very first room is always the same one: it is where you learn to walk.
            let k = if act == 0 && i == 0 || fits.is_empty() { 0 } else { fits[sim.rng.next_u32() as usize % fits.len()] };
            out.push(Place { map: left.remove(k).clone(), act, kind: Stop::Room });
        }
        for (map, kind) in [(&a.boss, Stop::Boss), (&a.after, Stop::Calm)] {
            if !map.is_empty() {
                out.push(Place { map: map.clone(), act, kind });
            }
        }
    }
    out
}

/// Goes into a room. You keep your speed.
pub(crate) fn enter(sim: &mut Sim, number: u32, speed: f32) {
    let data = sim.data.clone();
    let Some(r) = &sim.run else { return };
    let number = number.min(r.plan.len() as u32 - 1);
    let place = r.plan[number as usize].clone();
    let id = &place.map;
    let def = &data.maps[id];
    // Checked when the files were read.
    let Ok(solid) = map::build(def) else { return };
    let mut nav = Nav::new(&solid);
    nav.learn(def.spawn.at);
    sim.solid = Arc::new(solid);
    sim.map = id.clone();
    sim.enemies.clear();
    sim.balls.clear();
    sim.teeth.clear();
    sim.go(def.spawn.at, def.spawn.yaw);
    sim.player.vel = crate::look_dir(sim.player.yaw, 0.0) * speed;
    let Some(r) = &mut sim.run else { return };
    if r.place().act != place.act {
        r.curse = None;
    }
    r.room = number;
    r.fights = r.plan[..number as usize].iter().filter(|p| p.kind != Stop::Calm).count() as u32;
    let calm = place.kind == Stop::Calm;
    r.phase = if calm { Phase::Clear } else { Phase::Arriving(data.run.room.arrive) };
    r.veil_torn = false;
    r.after = None;
    r.doors.clear();
    r.stock.clear();
    r.wax = r.wax.max(data.run.candle.start);
    r.neighbour = None;
    r.wave = 0;
    r.queue.clear();
    r.nav = Arc::new(nav);
    r.field = Arc::default();
    sim.events.push(Event::Room { number });
    crate::items::enter(sim);
    if calm {
        gifts::doors(sim);
    }
    if def.room.as_ref().is_some_and(|r| r.stall.is_some()) {
        gifts::stock(sim);
    }
}

/// Finds out again where one can walk.
pub fn walk_again(sim: &mut Sim) {
    let from = sim.map_def().spawn.at;
    if let Some(r) = sim.run.as_mut().filter(|r| !r.practice) {
        let mut nav = Nav::new(&sim.solid);
        nav.learn(from);
        r.nav = Arc::new(nav);
    }
}

/// Puts new numbers into a run after the files changed.
pub fn refresh(sim: &mut Sim) {
    let data = sim.data.clone();
    let Some(r) = &mut sim.run else { return };
    // Checked when the files were read.
    let seconds = crate::items::seconds(&data, &sim.seconds, r);
    let Ok(mut w) = gifts::fit(&data, &seconds, &r.weapon, &r.parts) else { return };
    let reach = 1.0 + r.get(Stat::Reach);
    for a in std::iter::once(&mut w.attack).chain(&mut w.second) {
        a.range *= reach;
        a.close_until *= 1.0;
        a.fade_from = a.fade_from.map(|f| f * reach);
        a.push *= 1.0 + r.get(Stat::Shove);
        a.lift *= 1.0 + r.get(Stat::Shove) * 0.5;
    }
    w.reload /= 1.0 + r.get(Stat::Handling) + r.power("beggar");
    if w.magazine > 1 {
        w.magazine = (w.magazine as f32 * (1.0 + r.get(Stat::Capacity))).round() as u32;
    }
    let mut m = data.movement.clone();
    m.run.speed *= 1.0 + r.get(Stat::Speed);
    m.slide.drag *= 1.0 - r.power("eel");
    m.slide.drag_min *= 1.0 - r.power("eel");
    let wide = 1.0 + r.power("fallen");
    m.ram.land_reach *= wide;
    m.ram.land_push *= 1.0 + r.power("fallen") * 0.4;
    if r.stitched("heavy_air") {
        // Speed grows with the root of the height.
        m.ram.land_from *= 0.7;
    }
    if r.stitched("long_belly") {
        m.ram.keeps = 1.0;
    }
    if r.stitched("no_brakes") {
        (m.ram.damage, m.ram.least) = (m.ram.damage * 2.0, m.ram.least * 2.0);
    }
    sim.arms.loaded = sim.arms.loaded.min(w.magazine);
    r.gear = Arc::new(w);
    r.legs = Arc::new(m);
}

/// Takes a card, counting from 0.
pub fn pick(sim: &mut Sim, which: usize) {
    let data = sim.data.clone();
    let Some(r) = &mut sim.run else { return };
    let Some(card) = r.cards.get(which).cloned() else { return };
    if r.ask == Ask::Smith {
        let (Thing::Part(id), on) = (&card.what, which < r.parts.len()) else { return };
        if on {
            gifts::work(sim, gifts::Work::TakeOff(id));
            return;
        }
        // With a full weapon this asks what comes off.
        r.cards.clear();
        gifts::give(sim, &card.what);
        refresh(sim);
        deal(sim);
        if sim.run.as_ref().is_some_and(|r| r.cards.is_empty()) {
            gifts::lay_out(sim);
        }
        return;
    }
    let selling = r.ask == Ask::Stall;
    if selling {
        if r.teeth < card.price {
            sim.events.push(Event::Poor);
            return;
        }
        r.teeth -= card.price;
        r.stock.remove(which);
        r.buys = r.buys.saturating_sub(1);
        if r.buys == 0 {
            // That was all you get tonight.
            r.stock.clear();
        }
    }
    r.cards.clear();
    if let Thing::Stat(stat) = card.what {
        raise(r, &data, stat, card.rank);
    }
    if let Ask::Swap(new) = std::mem::take(&mut r.ask) {
        gifts::swap(sim, &new, &card.what);
        if sim.run.as_ref().is_some_and(|r| r.at_work) {
            refresh(sim);
            gifts::lay_out(sim);
            return;
        }
    } else {
        r.taken.push(card.clone());
        gifts::give(sim, &card.what);
    }
    sim.events.push(Event::Took { card });
    refresh(sim);
    deal(sim);
    // The stall stays open until you leave.
    if let Some(r) = sim.run.as_mut().filter(|r| selling && r.cards.is_empty() && !r.stock.is_empty()) {
        (r.ask, r.cards) = (Ask::Stall, r.stock.clone());
    }
}

/// Nobody else comes in this room. For tests and pictures.
pub fn empty(sim: &mut Sim) {
    let waves = sim.map_def().room.as_ref().map_or(0, |r| r.wave.len());
    if let Some(r) = &mut sim.run {
        (r.wave, r.queue) = (waves, vec![]);
    }
}

/// A level-up right now, for testing.
pub(crate) fn level_up(sim: &mut Sim) {
    if let Some(r) = sim.run.as_mut().filter(|r| !r.practice) {
        (r.level, r.owed) = (r.level + 1, r.owed + 1);
        deal(sim);
    }
}

/// Puts cards on the table if a level-up is waiting.
/// The choice behind such a door without going there, to try things out.
pub(crate) fn offer(sim: &mut Sim, door: crate::data::DoorKind) {
    if sim.run.as_ref().is_some_and(|r| !r.practice && r.cards.is_empty()) && door != crate::data::DoorKind::Shop {
        gifts::through(sim, door);
        deal(sim);
    }
}

fn deal(sim: &mut Sim) {
    let data = sim.data.clone();
    let l = &data.run.level;
    loop {
        let Some(r) = &mut sim.run else { return };
        if !r.cards.is_empty() {
            return;
        }
        let Some(gift) = r.gifts.pop_front() else { break };
        if let Some((ask, cards)) = gifts::unwrap(sim, gift)
            && let Some(r) = &mut sim.run
        {
            (r.ask, r.cards) = (ask, cards);
            sim.events.push(Event::Cards);
        }
    }
    let Some(r) = &mut sim.run else { return };
    if r.owed == 0 {
        return;
    }
    r.owed -= 1;
    r.ask = Ask::LevelUp;
    let loads = r.gear.magazine > 0;
    let mut left: Vec<Stat> = data.run.cards.iter().filter(|(_, c)| loads || !c.magazine).map(|(s, _)| *s).collect();
    let n = if std::mem::take(&mut r.five) { 5 } else { 3 + r.stitched("marked_cards") as usize };
    let luck = r.get(Stat::Luck) / l.luck.max(0.1);
    let royal = l.royal * (1.0 + luck);
    let fine = l.fine * (1.0 + luck * 0.5);
    while r.cards.len() < n && !left.is_empty() {
        let stat = left.swap_remove(sim.rng.next_u32() as usize % left.len());
        let roll = sim.rng.unit();
        let rank = if roll < royal { 2 } else if roll < royal + fine { 1 } else { 0 };
        r.cards.push(Card { what: Thing::Stat(stat), rank, price: 0 });
    }
    // Now and then somebody left a mask between the cards, or something else.
    let other = if sim.rng.unit() < data.run.masks.at_level_up {
        gifts::any_mask(sim)
    } else if sim.rng.unit() < data.run.items.at_level_up {
        crate::items::any_item(sim)
    } else {
        None
    };
    if let (Some(card), Some(r)) = (other, &mut sim.run) {
        r.cards.pop();
        r.cards.push(card);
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
    let (k, button) = crate::items::worth(&data, r, sim.arms.now_second);
    let mut d = damage * k * (1.0 + r.get(Stat::Damage));
    if fresh && r.has(Stat::Damage) {
        d *= 2.0;
    }
    let crit = button | std::mem::take(&mut r.sure_crit) || sim.rng.unit() < l.crit_chance + r.get(Stat::CritChance) + r.power("cheat");
    if crit {
        d *= l.crit_damage + r.get(Stat::CritDamage);
    }
    gifts::worth(sim, id, d, crit, fresh)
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
    /// Somebody you carry in front of you takes this one.
    fn held_in_front(&mut self, from: Vec3, damage: f32) -> bool {
        let Some(id) = self.arms.holding.filter(|_| self.weapon().and_then(|w| w.second.as_ref()).is_some_and(|s| s.shield)) else { return false };
        let to = flat(from - self.player.pos).normalize_or_zero();
        if to.dot(flat(self.player.look()).normalize_or_zero()) < 0.25 {
            return false;
        }
        self.hurt(id, Hurt { damage, ..Default::default() });
        true
    }
    /// Something hurt you.
    pub fn harm(&mut self, damage: f32, from: Vec3) {
        if self.safe {
            return;
        }
        let mercy = self.data.run.body.mercy;
        let harder = self.data.run.room.harder;
        let act = self.act().harder;
        let Some(r) = self.run.as_mut().filter(|r| r.since_hurt >= mercy && !r.waits()) else { return };
        let damage = damage * (1.0 + harder * r.fights as f32) * act;
        r.since_hurt = 0.0;
        let damage = if self.held_in_front(from, damage) { 0.0 } else { gifts::soften(self, damage) };
        if damage <= 0.0 {
            self.events.push(Event::Blocked { from });
            return;
        }
        let Some(r) = &mut self.run else { return };
        let blocked = r.shield.min(damage);
        r.shield -= blocked;
        // In the grey room it hurts, but that's all.
        r.health = (r.health - (damage - blocked)).max(if r.practice { 1.0 } else { 0.0 });
        r.since_hurt = 0.0;
        self.events.push(Event::Harmed { damage, from });
        if r.health <= 0.0 {
            r.phase = Phase::Over(End::Killed);
            self.events.push(Event::Over { end: End::Killed });
        }
        gifts::shatter(self);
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
    let (mut kills, mut places, mut who) = (vec![], vec![], vec![]);
    for e in &sim.events {
        match e {
            Event::Kill { crash, at, enemy, .. } => {
                kills.push((*crash, sim.enemies.iter().any(|e| e.id == *enemy && e.second)));
                places.push(*at);
                who.push((*enemy, *at));
            }
            Event::Timing { good: true, what: Timed::Slide | Timed::Jump, .. } => r.since_perfect = 0.0,
            _ => {}
        }
    }
    let high = r.stitched("high_flame") && !sim.player.on_ground;
    let glove = if r.item("left_glove") { crate::items::much(&data, "left_glove", 0) } else { 1.0 };
    for (crash, second) in kills {
        r.kills += 1;
        r.streak = if r.since_kill < d.candle.streak_time { r.streak + 1 } else { 1 };
        r.since_kill = 0.0;
        let row = (r.streak - 1) as f32 / (d.candle.streak_most - 1.0).max(1.0);
        let k = (1.0 + d.candle.streak * row.min(1.0)) * if r.wax < d.candle.low { d.candle.low_refill } else { 1.0 } * if crash { d.candle.crash } else { 1.0 } * if high { 2.0 } else { 1.0 } * if second { glove } else { 1.0 };
        r.wax = (r.wax + d.candle.kill * (1.0 + r.get(Stat::Wax)) * k).min(r.most_wax);
        if r.curse != Some(Curse::DryMouth) {
            r.heal(d.body.kill);
        }
        r.got += !r.practice as u32;
        if r.got >= r.need {
            r.got = 0;
            r.level += 1;
            r.need += d.level.more;
            r.owed += 1;
        }
    }

    gifts::notice(sim, &places);
    crate::items::notice(sim, &who);
    gifts::clocks(sim);
    gifts::teeth(sim, &places);

    let act = sim.act().people;
    let Some(r) = sim.run.as_mut().filter(|r| !r.practice) else { return };
    let alive = sim.enemies.iter().filter(|e| e.alive()).count();
    let room = data.maps[&sim.map].room.as_ref();
    match r.phase {
        Phase::Arriving(t) if t > DT => r.phase = Phase::Arriving(t - DT),
        Phase::Arriving(_) => r.phase = Phase::Fight,
        Phase::Fight => {
            // Nobody around, nothing burns. So looking for the last ones costs nearly nothing.
            let draught = if r.curse == Some(Curse::Draught) { 1.5 } else { 1.0 };
            let strings = if r.item("cut_strings") { crate::items::much(&data, "cut_strings", 0) } else { 1.0 };
            let faster = strings * draught * (1.0 + d.candle.faster * r.fights as f32) * (alive as f32 / d.candle.crowd).min(1.0);
            if !sim.safe {
                r.wax = (r.wax - DT / d.candle.seconds * faster).max(0.0);
                if r.wax <= 0.0 && r.item("candle_stub") && !r.quirks.stubbed {
                    (r.quirks.stub, r.quirks.stubbed) = (crate::items::much(&data, "candle_stub", 0), true);
                    sim.events.push(Event::Stub);
                }
                if r.quirks.stub > 0.0 {
                    r.quirks.stub -= DT;
                    r.wax = r.wax.max(0.001);
                }
            }
            if let Some(room) = room {
                let more = d.room.crowd(r.fights) * act * r.fuller;
                if r.queue.is_empty() && room.wave.get(r.wave).is_some_and(|w| alive <= (w.when as f32 * more) as usize) {
                    r.queue = room.wave[r.wave].who.iter().map(|(k, n)| (k.clone(), (*n as f32 * more).round() as u32)).collect();
                    r.wave += 1;
                    sim.events.push(Event::Wave);
                } else if alive == 0 && r.queue.is_empty() && r.wave >= room.wave.len() {
                    r.phase = Phase::Clear;
                    r.neighbour = None;
                    sim.balls.clear();
                    if r.room as usize + 1 >= r.plan.len() {
                        r.phase = Phase::Over(End::Won);
                        sim.events.push(Event::Over { end: End::Won });
                    } else {
                        sim.events.push(Event::Cleared);
                        gifts::doors(sim);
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
        let out = room.exit.iter().position(|x| {
            let d = (at - x.at - Vec3::Y * x.size.y * 0.5).abs();
            d.cmplt(x.size * 0.5).all()
        });
        if let Some(i) = out {
            let door = sim.run.as_ref().and_then(|r| r.doors.get(i).copied()).unwrap_or(crate::data::DoorKind::Onward);
            gifts::through(sim, door);
            let (next, speed) = (sim.run.as_ref().map_or(0, |r| r.room + 1), sim.player.speed());
            enter(sim, next, speed);
            deal(sim);
        }
    }
}

/// Lets the ones who are waiting out of a door, never one right next to you.
fn come_out(sim: &mut Sim) {
    let data = sim.data.clone();
    let Some(room) = data.maps[&sim.map].room.as_ref() else { return };
    let tougher = sim.act().tougher;
    let Some(r) = &mut sim.run else { return };
    r.next_out -= DT;
    if r.queue.is_empty() || r.next_out > 0.0 || sim.enemies.len() > 90 {
        return;
    }
    r.next_out = 0.11;
    let i = sim.rng.next_u32() as usize % r.queue.len();
    let kind = r.queue[i].0.clone();
    let n = data.enemies[&kind].row.max(1).min(r.queue[i].1);
    r.queue[i].1 -= n;
    r.queue.retain(|q| q.1 > 0);
    let kind = crate::items::instead(sim, kind);
    let def = &data.enemies[&kind];
    let Some(r) = &mut sim.run else { return };
    let health = (1.0 + data.run.room.tougher * r.fights as f32) * tougher;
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
    if flat(to).length() < d.reach && to.y.abs() < 1.8 && !sim.safe {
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
    add(Vec3::new(r.teeth as f32, r.parts.len() as f32, r.masks.iter().map(|m| m.got + m.level as f32 * 1000.0).sum()));
    for t in &sim.teeth {
        add(t.at);
    }
    add(r.neighbour.map_or(Vec3::ZERO, |n| n.at));
    for Ball { at, vel, .. } in &sim.balls {
        add(*at);
        add(*vel);
    }
}
