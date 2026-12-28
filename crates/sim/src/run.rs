//! A run: acts and rooms, the candle, level-ups and the Neighbour. What the doors give is in `gifts`. Without one, a game is only practice.

use crate::boss::{self, Boss};
use crate::data::{Movement, Stat, Weapon};
use crate::enemy::Ball;
use crate::gifts::{self, Ask, Curse, Gift, Thing, Worn};
use crate::nav::{Field, Nav};
use crate::night::{self, Night};
use crate::player::flat;
use crate::world::{Event, Hurt, Sim, Timed};
use crate::{DT, map};
use glam::Vec3;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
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
    /// Past the King.
    pub ash: bool,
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
    /// Home before the King, with everything.
    Left,
    /// The King is dead.
    Won,
}
impl End {
    /// You're home, and everything you carried is too.
    pub fn home(self) -> bool {
        matches!(self, End::Won | End::Left)
    }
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
    /// How long this night is and what makes it harder.
    pub night: Night,
    /// Everywhere this run went, and where it goes next once that is known.
    pub plan: Vec<Place>,
    /// Rooms that don't come again until the others have been there.
    pub(crate) seen: BTreeSet<String>,
    /// The King is dead, and how many rooms you are into the ash.
    pub beat: bool,
    pub ash: u32,
    /// Ways home you didn't take, and the masks everybody else wears because of that.
    pub refused: u32,
    pub worn_by_all: Vec<String>,
    /// Where you are on it. The first is 0.
    pub room: u32,
    /// How many fights came before this one. They get harder with it.
    pub fights: u32,
    pub phase: Phase,
    /// The big clock: seconds played, without the pauses and the quiet places.
    pub time: f32,
    pub health: f32,
    pub most_health: f32,
    pub shield: f32,
    pub since_hurt: f32,
    /// 0 to `most_wax`. 1 is a normal full candle.
    pub wax: f32,
    pub most_wax: f32,
    pub neighbour: Option<Neighbour>,
    pub flame: crate::candle::Flame,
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
    /// Which place on the weapon each part sits in, for places that share parts. Missing is its preferred place.
    pub spots: BTreeMap<String, String>,
    /// Parts that aren't on the weapon.
    pub sack: Vec<String>,
    /// Items, relics and what is one of a kind, in the order you got them.
    pub items: Vec<String>,
    pub quirks: crate::items::Quirks,
    /// A second attack chosen by hand, for trying things out.
    pub(crate) forced: Option<String>,
    pub boss: Option<Boss>,
    /// The short intro holding a boss or a small boss, until it ends.
    pub intro: Option<crate::intro::Intro>,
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
    /// The parts, where they are and the sack of the weapons you aren't holding, in the grey room.
    pub(crate) others: BTreeMap<String, (Vec<String>, Vec<String>, BTreeMap<String, String>)>,
    /// This room has this many times more people.
    pub fuller: f32,
    /// On your feet, no faster than they carry you.
    pub walks: bool,
    /// Somebody big in this room, whoever waits in the next one, and the acts that had one.
    pub small: Option<crate::small::Small>,
    pub(crate) waits: Option<crate::small::Waits>,
    /// Seconds of the fight until the Gentleman walks by, if he does.
    pub(crate) passes: Option<f32>,
    /// He is behind the question mark you went through.
    pub(crate) comes: bool,
    /// He has been here tonight. He only comes once.
    pub(crate) came: bool,
    pub(crate) small_acts: BTreeSet<usize>,
    /// Seconds in the air, and on this slide.
    pub air: f32,
    pub slide: f32,
    /// Hits or shots in a row.
    pub row: u32,
    pub since_row: f32,
    pub since_bang: f32,
    /// Piston: how much steam is built up, from 0 to 1.
    pub steam: f32,
    /// Too Many Hands: the blows on their way to happen again, and who the first one hit.
    pub(crate) echoes: Vec<crate::weapon::Echo>,
    /// The second wave of a slam: when, where and how hard.
    pub(crate) after: Option<(f32, Vec3, f32)>,
    pub(crate) veil_torn: bool,
    /// The next shot fires twice.
    pub(crate) twice: bool,
    pub since_perfect: f32,
    pub since_kill: f32,
    /// Kills that followed each other.
    pub streak: u32,
    /// Kills since something last hurt you, less the hits. Each one brings a player into the band, each hit sends
    /// one home.
    pub clean: u32,
    pub(crate) sure_crit: bool,
    pub(crate) wave: usize,
    /// Who still has to come out.
    pub(crate) queue: Vec<(String, u32)>,
    next_out: f32,
    /// The Flayed Kite and Pallbearers, from step to step.
    pub glide: crate::glide::State,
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
    pub fn rate(&self, data: &crate::Data) -> f32 {
        let twice = self.has(Stat::Rate) && self.since_perfect < 2.0;
        let row = if self.part("hair_trigger") { 1.0 + 0.11 * self.row.min(9) as f32 } else { 1.0 };
        let rope = if self.item("tightrope") {
            let per = data.items.get("tightrope").and_then(|d| d.much.first()).copied().unwrap_or(0.0);
            let most = data.items.get("tightrope").and_then(|d| d.much.get(1)).copied().unwrap_or(0.0);
            1.0 + (per * self.quirks.clean).min(most)
        } else {
            1.0
        };
        (1.0 + self.get(Stat::Rate) * if twice { 2.0 } else { 1.0 }) * row * rope
    }
    pub fn place(&self) -> &Place {
        &self.plan[(self.room as usize).min(self.plan.len() - 1)]
    }
    /// Gives health back. What goes past the top can become a shield.
    pub fn heal(&mut self, by: f32) {
        let over = (self.health + by - self.most_health).max(0.0);
        self.health = (self.health + by).min(self.most_health);
        if self.has(Stat::Health) {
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
    let night = sim.night.clone();
    if let Some(seed) = night.seed {
        sim.rng = crate::Rng::new(seed);
    }
    // The very first room is always the same one: it is where you learn to walk.
    let first = data.run.act[0].rooms[0].clone();
    let plan = vec![Place { map: first.clone(), act: 0, kind: Stop::Room, ash: false }];
    let mut r = Run { plan, night, seen: BTreeSet::from([first]), ..new };
    if let Some(k) = r.night.much(&data, "short") {
        (r.most_wax, r.wax) = (k, k);
    }
    sim.run = Some(r);
    enter(sim, 0, 0.0);
}

/// Goes to a map as the next room, whatever would have come. For testing.
pub(crate) fn visit(sim: &mut Sim, map: &str) {
    let data = sim.data.clone();
    let Some(def) = data.maps.get(map).and_then(|m| m.room.as_ref()) else { return };
    let Some(r) = &mut sim.run else { return };
    let map = map.to_string();
    let act = data.run.act.iter().position(|a| a.rooms.contains(&map) || a.boss.contains(&map) || a.after == map).unwrap_or(r.place().act);
    let kind = if def.boss.is_some() { Stop::Boss } else if def.wave.is_empty() { Stop::Calm } else { Stop::Room };
    r.plan.truncate(r.room as usize + 1);
    r.plan.push(Place { map, act, kind, ash: false });
    let next = r.room + 1;
    enter(sim, next, 0.0);
}

/// Outside of a run: something to try things out with, if there is nothing yet.
pub(crate) fn practice(sim: &mut Sim) {
    if sim.run.is_none() {
        sim.run = blank(sim, &sim.arms.weapon, &sim.seconds).map(|mut r| {
            (r.practice, r.phase) = (true, Phase::Practice);
            r
        });
    }
}

/// You at the start of a run, with nothing yet.
pub(crate) fn blank(sim: &Sim, weapon: &str, seconds: &BTreeMap<String, String>) -> Option<Run> {
    let data = &sim.data;
    let gear = crate::weapon::chosen(data, seconds, weapon)?;
    let d = &data.run;
    Some(Run {
        weapon: weapon.into(),
        night: Night::default(),
        plan: vec![Place { map: sim.map.clone(), act: 0, kind: Stop::Calm, ash: false }],
        seen: BTreeSet::new(),
        beat: false,
        ash: 0,
        refused: 0,
        worn_by_all: vec![],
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
        flame: Default::default(),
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
        spots: BTreeMap::new(),
        sack: vec![],
        items: vec![],
        quirks: Default::default(),
        forced: None,
        boss: None,
        intro: None,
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
        walks: false,
        small: None,
        waits: None,
        passes: None,
        comes: false,
        came: false,
        small_acts: BTreeSet::new(),
        air: 0.0,
        slide: 0.0,
        row: 0,
        since_row: 9.0,
        since_bang: 99.0,
        steam: 0.0,
        echoes: vec![],
        after: None,
        veil_torn: false,
        twice: false,
        since_perfect: 9.0,
        since_kill: 9.0,
        streak: 0,
        clean: 0,
        sure_crit: false,
        wave: 0,
        queue: vec![],
        next_out: 0.0,
        glide: Default::default(),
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
            r.most_wax += 0.25;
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
    let had = r.has(stat);
    r.royal.retain(|s| *s != stat);
    if stat == Stat::Wax && had {
        r.most_wax = (r.most_wax - 0.25).max(0.3);
        r.wax = r.wax.min(r.most_wax);
    }
    if !r.has(Stat::Health) {
        r.shield = 0.0;
    }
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
    sim.carts.clear();
    sim.go(def.spawn.at, def.spawn.yaw);
    sim.player.vel = crate::look_dir(sim.player.yaw, 0.0) * speed;
    let Some(r) = &mut sim.run else { return };
    if r.place().act != place.act {
        r.curse = None;
    }
    r.room = number;
    r.fights = r.plan[..number as usize].iter().filter(|p| p.kind != Stop::Calm).count() as u32;
    r.ash = r.plan[..=number as usize].iter().filter(|p| p.ash).count() as u32;
    let calm = place.kind == Stop::Calm;
    r.phase = if calm { Phase::Clear } else { Phase::Arriving(data.run.room.arrive) };
    r.veil_torn = false;
    r.after = None;
    r.doors.clear();
    r.stock.clear();
    r.wax = r.wax.max(data.run.candle.start.min(r.most_wax));
    r.neighbour = None;
    r.wave = 0;
    r.clean = 0;
    r.queue.clear();
    r.nav = Arc::new(nav);
    r.field = Arc::default();
    r.boss = None;
    if crate::weapon::short(sim) {
        // Nobody starts a fight without the one shell they have.
        sim.arms.loaded = 1;
    }
    sim.events.push(Event::Room { number });
    boss::enter(sim);
    crate::small::enter(sim);
    crate::intro::start(sim);
    crate::items::enter(sim);
    crate::candle::enter(sim);
    if calm {
        night::grow(sim);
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
    let thick = w.attack.head > 0.0;
    for a in std::iter::once(&mut w.attack).chain(&mut w.second) {
        if thick {
            // On the revolver, Reach makes the bullets thicker.
            a.thickness *= reach;
        } else {
            a.range *= reach;
            a.fade_from = a.fade_from.map(|f| f * reach);
        }
        a.close_until *= 1.0;
        a.push *= 1.0 + r.get(Stat::Shove);
        a.lift *= 1.0 + r.get(Stat::Shove) * 0.5;
    }
    let quicker = 1.0 + r.get(Stat::Handling) + r.power("beggar");
    (w.reload, w.by_one) = (w.reload / quicker, w.by_one / quicker);
    if w.magazine > 1 {
        w.magazine = (w.magazine as f32 * (1.0 + r.get(Stat::Capacity))).round() as u32;
    }
    let mut m = data.movement.clone();
    m.run.speed *= 1.0 + r.get(Stat::Speed);
    if r.part("ball_and_chain") {
        // It has to come along.
        m.run.speed *= 0.667;
    }
    if r.item("ballast") {
        m.run.speed *= crate::items::much(&data, "ballast", 1);
        m.ram.land_reach *= crate::items::much(&data, "ballast", 2);
        m.ram.land_push *= crate::items::much(&data, "ballast", 2);
    }
    if r.item("bone_stilts") {
        m.body.step = m.body.step.max(crate::items::much(&data, "bone_stilts", 1));
    }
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
    // New chambers come with shells in them. One weapon can't be reloaded at all.
    let more = if w.name == r.gear.name { w.magazine.saturating_sub(r.gear.magazine) } else { 0 };
    sim.arms.loaded = (sim.arms.loaded + more).min(w.magazine);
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
    let mut left: Vec<Stat> = data.run.cards.iter().filter(|(s, c)| r.gear.takes(**s, c)).map(|(s, _)| *s).collect();
    let n = if std::mem::take(&mut r.five) { 5 } else { 3 + r.stitched("marked_cards") as usize };
    let luck = r.get(Stat::Luck) / l.luck.max(0.1);
    let royal = l.royal * (1.0 + luck);
    let fine = l.fine * (1.0 + luck * 0.5);
    let least = if r.ash > 0 { data.night.ash.fine.min(2) } else { 0 };
    while r.cards.len() < n && !left.is_empty() {
        let stat = left.swap_remove(sim.rng.next_u32() as usize % left.len());
        let roll = sim.rng.unit();
        let rank = if roll < royal { 2 } else if roll < royal + fine { 1 } else { 0 }.max(least);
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
    let air = !sim.player.on_ground;
    let Some(r) = &mut sim.run else { return (damage, false) };
    let l = &data.run.level;
    let (k, button) = crate::items::worth(&data, r, sim.arms.now_second);
    let mut d = damage * k * (1.0 + r.get(Stat::Damage));
    if air && r.item("flayed_kite") {
        d *= crate::items::much(&data, "flayed_kite", 5);
    }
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
        sim.hurt(id, Hurt { damage, push, sweet: false, crit: false, knock: true, crash: false, burn: false });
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
        self.harm_by(damage, from, true);
    }
    /// Something hurt you, but it can't kill you by itself.
    pub fn harm_spare(&mut self, damage: f32, from: Vec3) {
        self.harm_by(damage, from, false);
    }
    fn harm_by(&mut self, damage: f32, from: Vec3, kill: bool) {
        if self.safe || self.run.as_ref().is_some_and(|r| r.intro.is_some()) {
            return;
        }
        let mercy = self.data.run.body.mercy;
        let data = self.data.clone();
        let Some(r) = self.run.as_mut().filter(|r| r.since_hurt >= mercy && !r.waits()) else { return };
        let damage = damage * r.hard(&data);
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
        let least = if r.practice || !kill { 1.0 } else { 0.0 };
        r.health = (r.health - (damage - blocked)).max(least);
        r.since_hurt = 0.0;
        r.quirks.close_row = 0;
        r.quirks.clean = 0.0;
        r.clean = r.clean.saturating_sub(1);
        self.events.push(Event::Harmed { damage, from });
        if kill && r.health <= 0.0 {
            r.phase = Phase::Over(End::Killed);
            self.events.push(Event::Over { end: End::Killed });
        }
        gifts::shatter(self);
    }
}

/// With a Royal Difficulty the next wave comes when this many times more are still there.
const SOONER: f32 = 1.7;

/// One step of everything that isn't fighting. Runs last, so it sees what happened.
pub fn step(sim: &mut Sim) {
    let data = sim.data.clone();
    let d = &data.run;
    // What the Piston's own launch hits doesn't fill it again.
    let launched = sim.events.iter().any(|e| matches!(e, Event::Launch { .. }));
    let hits = if launched { 0.0 } else { sim.events.iter().filter(|e| matches!(e, Event::Hit { .. })).count() as f32 };
    let Some(r) = &mut sim.run else { return };
    if matches!(r.phase, Phase::Over(_)) {
        return;
    }
    night::clock(r);
    for t in [&mut r.since_hurt, &mut r.since_perfect, &mut r.since_kill] {
        *t = (*t + DT).min(9.0);
    }
    if r.part("piston") && hits > 0.0 {
        let need = data.parts.get(&r.weapon).and_then(|all| all.get("piston")).and_then(|p| p.much.first()).copied().unwrap_or(10.0).max(1.0);
        let was = r.steam;
        r.steam = (r.steam + hits / need).min(1.0);
        if was < 1.0 && r.steam >= 1.0 {
            sim.events.push(Event::Whistle { at: sim.player.middle(&data.movement) });
        }
    }

    // What this step's kills are worth.
    let (mut kills, mut places, mut who) = (vec![], vec![], vec![]);
    for e in &sim.events {
        match e {
            // The leg of a stand is nobody.
            Event::Kill { enemy, .. } if sim.enemies.iter().any(|e| e.id == *enemy && data.enemies[&e.kind].thing()) => {}
            Event::Kill { crash, at, enemy, thrown, .. } => {
                let e = sim.enemies.iter().find(|e| e.id == *enemy);
                kills.push((*crash, e.is_some_and(|e| e.second), e.map_or(1, |e| data.enemies[&e.kind].worth.max(1)), *thrown));
                places.push(*at);
                who.push((*enemy, *at));
            }
            Event::Timing { good: true, what: Timed::Slide | Timed::Jump, .. } => r.since_perfect = 0.0,
            _ => {}
        }
    }
    let walks = crate::heavy::walks(sim);
    let me = sim.player.pos;
    let overfull = data.masks.get("butcher").and_then(|m| m.stitch.get("overfull")).and_then(|s| s.much.first()).copied().unwrap_or(1.0);
    let Some(r) = &mut sim.run else { return };
    r.walks = walks;
    let vigil = walks && r.stitched("vigil");
    let high = r.stitched("high_flame") && !sim.player.on_ground;
    let glove = if r.item("left_glove") { crate::items::much(&data, "left_glove", 0) } else { 1.0 };
    let burn = r.flame.burning;
    let kindle = if burn && r.stitched("kindling") { crate::items::stitch_much(&data, "lantern", "kindling") } else { 1.0 };
    let feast = if r.stitched("strong_feast") { crate::items::stitch_much(&data, "strongman", "strong_feast") } else { 1.0 };
    let (mut burn_kills, mut thrown_kills) = (0u32, 0u32);
    for ((crash, second, worth, thrown), at) in kills.into_iter().zip(places.iter().copied()) {
        let many = worth as f32;
        r.kills += 1;
        if burn {
            burn_kills += 1;
        }
        if thrown {
            thrown_kills += 1;
        }
        r.clean = r.clean.saturating_add(1);
        r.streak = if r.since_kill < d.candle.streak_time { r.streak + 1 } else { 1 };
        r.since_kill = 0.0;
        let row = (r.streak - 1) as f32 / (d.candle.streak_most - 1.0).max(1.0);
        let k = (1.0 + d.candle.streak * row.min(1.0)) * if r.wax < d.candle.low && !r.night.has("no_mercy") { d.candle.low_refill } else { 1.0 } * if crash { d.candle.crash } else { 1.0 } * if high || vigil { 2.0 } else { 1.0 } * if second { glove } else { 1.0 } * if burn { kindle } else { 1.0 };
        let mut feed = many * d.candle.kill * (1.0 + r.get(Stat::Wax)) * k;
        if r.stitched("overfull") && r.health + 0.001 >= r.most_health && at.distance(me) < 4.0 {
            feed += many * d.candle.kill * (1.0 + r.get(Stat::Wax)) * overfull;
        }
        if thrown {
            feed *= feast;
        }
        r.wax = (r.wax + feed).min(r.most_wax);
        r.heal(many * d.body.kill * if r.curse == Some(Curse::DryMouth) { 0.5 } else { 1.0 });
        r.got += if r.practice { 0 } else { worth };
        if r.got >= r.need {
            r.got -= r.need;
            r.level += 1;
            r.need += d.level.more;
            r.owed += 1;
        }
    }
    if burn_kills > 0 {
        gifts::grow(sim, "burn_kills", burn_kills as f32);
    }
    if thrown_kills > 0 {
        gifts::grow(sim, "thrown_kills", thrown_kills as f32);
    }

    gifts::notice(sim, &places);
    crate::items::notice(sim, &who);
    gifts::clocks(sim);
    gifts::teeth(sim, &places);

    let alive = sim.crowd();
    let judged = boss::left(sim);
    let Some(r) = sim.run.as_mut().filter(|r| !r.practice) else { return };
    let room = data.maps[&sim.map].room.as_ref();
    match r.phase {
        Phase::Arriving(t) if t > DT => r.phase = Phase::Arriving(t - DT),
        Phase::Arriving(_) => r.phase = Phase::Fight,
        Phase::Fight => {
            // Nobody around, nothing burns. So looking for the last ones costs nearly nothing.
            let draught = if r.curse == Some(Curse::Draught) { 1.5 } else { 1.0 };
            let strings = if r.item("cut_strings") { crate::items::much(&data, "cut_strings", 0) } else { 1.0 };
            let wick = if r.item("second_wick") { crate::items::much(&data, "second_wick", 0) } else { 1.0 };
            let faster = wick * strings * draught * r.draught(&data) * (alive as f32 / d.candle.crowd).min(1.0);
            // While you burn it on purpose, or it is out, this doesn't count.
            if !sim.safe && !r.flame.burning && r.flame.out <= 0.0 {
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
                let more = r.people(&data);
                if r.queue.is_empty() && room.wave.get(r.wave).is_some_and(|w| alive <= (w.when as f32 * more * if r.has(Stat::Difficulty) { SOONER } else { 1.0 }) as usize) {
                    r.queue = room.wave[r.wave].who.iter().map(|(k, n)| (k.clone(), (*n as f32 * more).round() as u32)).collect();
                    r.wave += 1;
                    sim.events.push(Event::Wave);
                } else if judged.is_some_and(|n| n > 0) {
                    boss::others(r, room, alive);
                } else if judged.is_some() || alive == 0 && r.queue.is_empty() && r.wave >= room.wave.len() {
                    r.phase = Phase::Clear;
                    r.neighbour = None;
                    r.queue.clear();
                    sim.balls.clear();
                    let place = r.place();
                    r.beat |= place.kind == Stop::Boss && place.act + 1 >= d.act.len() && !place.ash;
                    sim.events.push(Event::Cleared);
                    night::grow(sim);
                    gifts::doors(sim);
                    boss::over(sim);
                }
            }
        }
        _ => {}
    }
    come_out(sim);
    crate::candle::step(sim);
    crate::candle::neighbour(sim);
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
            if sim.run.as_ref().is_some_and(|r| matches!(r.phase, Phase::Over(_))) {
                return;
            }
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
    let kind = crate::night::instead(sim, kind);
    let def = &data.enemies[&kind];
    let Some(r) = &sim.run else { return };
    let health = r.tough(&data);
    // Not under water.
    let floor = match r.boss.as_ref().map(|b| &b.kind) {
        Some(crate::boss::Kind::Flood(f)) => f.height,
        _ => f32::MIN,
    };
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
    let porcelain = crate::night::wears(sim, "bride");
    for k in 0..n {
        let off = (k as f32 - (n - 1) as f32 * 0.5) * (def.width + 0.35);
        let mut at = door + side * off + Vec3::Y * 0.05;
        // Beside the door there can be a wall, or the edge of the quay. Whoever falls in comes back here, so it has to be ground.
        let ground = sim.solid.ray(at + Vec3::Y * 0.5, Vec3::NEG_Y, 1.2).1.is_some();
        if !ground || sim.solid.inside(at + Vec3::Y * half.y, half).is_some() {
            at = door + Vec3::Y * 0.05;
        }
        at.y = at.y.max(floor + 0.05);
        let dress = crate::night::dress(sim, def);
        let id = sim.add_enemy(&kind, at, crate::angles_to(to).0);
        if let Some(e) = sim.enemy_mut(id) {
            e.health *= health;
            e.crowd = true;
            e.act = crate::enemy::Act::Rest(0.4);
            e.dress = dress;
            e.pot = porcelain || dress > 0 && def.dress[dress as usize - 1].pot;
        }
        sim.events.push(Event::Came { enemy: id, at });
    }
}

/// Finds out again how to get to you, now and then.
fn look_around(sim: &mut Sim) {
    if sim.tick % 24 != 0 {
        return;
    }
    let feet = crate::candle::seen(sim).map_or(sim.player.pos, |p| p.pos);
    let Some(r) = &mut sim.run else { return };
    let goal = r.nav.under(feet).or(r.field.goal);
    if goal != r.field.goal || r.field.goal.is_none() {
        let up = sim.data.enemies.values().fold(0.0f32, |a, e| a.max(e.climb));
        r.field = Arc::new(r.nav.field(goal, up));
    }
}

/// The balls and the run, for the number that tells games apart.
pub fn print(sim: &Sim, mut add: impl FnMut(Vec3)) {
    for c in &sim.carts {
        add(Vec3::new(c.at, c.speed, 0.0));
    }
    let Some(r) = &sim.run else { return };
    if let Some(i) = &r.intro {
        add(Vec3::new(i.age, 1.0, 0.0));
    }
    add(Vec3::new(r.health, r.wax, r.got as f32));
    add(Vec3::new(r.time, r.room as f32, r.taken.len() as f32));
    add(Vec3::new(r.teeth as f32, r.parts.len() as f32, r.masks.iter().map(|m| m.got + m.level as f32 * 1000.0).sum()));
    for t in &sim.teeth {
        add(t.at);
    }
    if let Some(i) = &sim.iron {
        add(i.at);
        add(i.vel);
    }
    if let Some(b) = &r.boss {
        boss::print(b, &mut add);
    }
    add(r.neighbour.map_or(Vec3::ZERO, |n| n.at));
    for Ball { at, vel, .. } in &sim.balls {
        add(*at);
        add(*vel);
    }
}
