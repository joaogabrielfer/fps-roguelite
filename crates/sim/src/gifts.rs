//! What makes you stronger on a run besides level-ups: masks, weapon parts, teeth, doors and the stall.

use crate::data::{Data, DoorKind, PartDef, Stat, Weapon};
use crate::enemy::Enemy;
use crate::player::flat;
use crate::run::{Phase, Run, Stop, blast, refresh};
use crate::world::{Event, Sim};
use crate::{DT, Rng};
use glam::Vec3;
use serde::Serialize;
use std::collections::BTreeMap;

/// Everything a card can be.
#[derive(Clone, Debug, PartialEq, Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Thing {
    Stat(Stat),
    Mask(String),
    Stitch { mask: String, name: String },
    Part(String),
    /// Room for one more mask.
    Hook,
    Drink,
}

/// Something to choose. `rank` is 0 for Worn, 1 for Fine, 2 for Royal.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Card {
    pub what: Thing,
    pub rank: usize,
    /// In teeth, at the stall.
    pub price: u32,
}

/// Why there are cards on the table.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Ask {
    #[default]
    LevelUp,
    /// Behind a door.
    Door(DoorKind),
    /// This part needs a place. The one you choose comes off.
    Swap(String),
    Stall,
}

/// Something waiting to be chosen.
#[derive(Clone, Debug, PartialEq)]
pub enum Gift {
    Part,
    Mask,
    Workbench,
    Royal,
    Swap(String),
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Worn {
    pub id: String,
    pub level: u32,
    /// What it already did for the next level.
    pub got: f32,
    pub stitches: Vec<String>,
}

/// Something bad that stays until the act is over.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Curse {
    /// Everything hurts you more.
    ThinSkin,
    /// Kills give no health.
    DryMouth,
    /// The candle burns faster.
    Draught,
}
impl Curse {
    pub const ALL: [Curse; 3] = [Curse::ThinSkin, Curse::DryMouth, Curse::Draught];
    pub fn words(self) -> (&'static str, &'static str) {
        match self {
            Curse::ThinSkin => ("Thin Skin", "every hit hurts half as much again"),
            Curse::DryMouth => ("Dry Mouth", "kills give no health"),
            Curse::Draught => ("Draught", "the candle burns half as fast again"),
        }
    }
}

/// A gold tooth on its way to the floor, or to you.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Tooth {
    pub at: Vec3,
    pub vel: Vec3,
    pub age: f32,
    pub coming: bool,
}

/// A card in words, for every frontend.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Words {
    /// The name of its picture.
    pub art: String,
    pub name: String,
    /// A number in front of the text, if there is one.
    pub much: String,
    pub text: String,
    /// What a Royal one does on top, how a mask grows, or where a part goes.
    pub more: String,
    /// Worn, Fine, Royal, Mask or Stitch.
    pub rank: &'static str,
}

/// Draws one of several by weight.
fn draw<T: Copy>(rng: &mut Rng, all: &[(T, f32)]) -> Option<T> {
    let sum: f32 = all.iter().map(|a| a.1).sum();
    let mut at = rng.unit() * sum;
    for (t, w) in all {
        at -= w;
        if at < 0.0 {
            return Some(*t);
        }
    }
    all.last().filter(|_| sum > 0.0).map(|a| a.0)
}

/// Puts parts onto a weapon, starting from what its file says.
pub fn fit(data: &Data, seconds: &BTreeMap<String, String>, weapon: &str, parts: &[String]) -> Result<Weapon, String> {
    let mut w = crate::weapon::chosen(data, seconds, weapon).ok_or("no such weapon")?;
    let Some(all) = data.parts.get(weapon).filter(|_| !parts.is_empty()) else { return Ok(w) };
    let mut raw = data.raw.get("weapons").and_then(|w| w.get(weapon)?.as_table()).cloned().ok_or("no such weapon")?;
    for id in parts {
        let Some(p) = all.get(id) else { continue };
        raw.extend(p.weapon.clone());
        let attack = raw.get_mut("attack").and_then(|a| a.as_table_mut()).ok_or("it has no attack")?;
        for (k, by) in &p.times {
            let old = attack.get(k).ok_or(format!("the weapon has no attack.{k}"))?;
            let new = match old {
                toml::Value::Integer(i) => toml::Value::Integer((*i as f32 * by).round() as i64),
                v => toml::Value::Float(v.as_float().ok_or(format!("attack.{k} is no number"))? * *by as f64),
            };
            attack.insert(k.clone(), new);
        }
        attack.extend(p.set.clone());
    }
    let new: Weapon = toml::Value::Table(raw).try_into().map_err(|e| format!("{e}"))?;
    (w.attack, w.magazine, w.reload) = (new.attack, new.magazine, new.reload);
    Ok(w)
}

impl Run {
    pub fn mask(&self, id: &str) -> Option<&Worn> {
        self.masks.iter().find(|m| m.id == id)
    }
    /// How much a mask does at its level. 0 without it.
    pub fn power(&self, id: &str) -> f32 {
        self.powers.get(id).copied().unwrap_or(0.0)
    }
    pub fn stitched(&self, name: &str) -> bool {
        self.masks.iter().any(|m| m.stitches.iter().any(|s| s == name))
    }
    pub fn part(&self, id: &str) -> bool {
        self.parts.iter().any(|p| p == id)
    }
    /// Works out again what every mask does.
    pub fn weigh(&mut self, data: &Data) {
        let most = data.run.masks.levels.max(2) as f32;
        self.powers = self
            .masks
            .iter()
            .filter_map(|m| {
                let [a, b] = data.masks.get(&m.id)?.amounts;
                Some((m.id.clone(), a + (b - a) * ((m.level as f32 - 1.0) / (most - 1.0)).min(1.0)))
            })
            .collect();
    }
    /// Which part is in the same place as this one.
    fn in_the_way(&self, all: &BTreeMap<String, PartDef>, id: &str) -> Option<usize> {
        let place = &all.get(id)?.place;
        self.parts.iter().position(|p| all.get(p).is_some_and(|d| d.place == *place))
    }
    fn stow(&mut self, part: String, most: usize) {
        self.sack.push(part);
        if self.sack.len() > most {
            self.sack.remove(0);
        }
    }
    /// What the next level of a mask takes.
    pub fn needs(&self, data: &Data, m: &Worn) -> f32 {
        data.masks.get(&m.id).map_or(1.0, |d| d.first + d.more * (m.level - 1) as f32)
    }
}

/// A mask did its thing.
pub fn grow(sim: &mut Sim, by: &str, amount: f32) {
    if amount <= 0.0 {
        return;
    }
    let data = sim.data.clone();
    let Some(r) = &mut sim.run else { return };
    let mut up = None;
    for i in 0..r.masks.len() {
        let m = &r.masks[i];
        if m.level >= data.run.masks.levels || data.masks.get(&m.id).is_none_or(|d| d.by != by) {
            continue;
        }
        let needs = r.needs(&data, m);
        let m = &mut r.masks[i];
        m.got += amount;
        if m.got >= needs {
            m.got = 0.0;
            m.level += 1;
            up = Some((m.id.clone(), m.level));
        }
    }
    if let Some((mask, level)) = up {
        r.weigh(&data);
        sim.events.push(Event::Grew { mask, level });
        refresh(sim);
    }
}

/// Everything masks and parts notice after a step. `kills` has where each one died.
pub fn notice(sim: &mut Sim, kills: &[Vec3]) {
    let Some(r) = &mut sim.run else { return };
    if r.masks.is_empty() && r.parts.is_empty() {
        return;
    }
    let p = &sim.player;
    let near = 4.0;
    let (air, slide) = (!p.on_ground, p.sliding);
    let close = kills.iter().filter(|k| k.distance(p.pos) < near).count();
    let slammed = sim.events.iter().any(|e| matches!(e, Event::Land { slam: true, .. } | Event::Bounce { .. }));
    let slams = if slammed { sim.events.iter().filter(|e| matches!(e, Event::Ram { .. } | Event::Bounce { .. })).count() } else { 0 };
    let crits = sim.events.iter().filter(|e| matches!(e, Event::Hit { crit: true, .. })).count();
    let empty = sim.events.iter().any(|e| matches!(e, Event::Reloading)) && sim.arms.loaded == 0;
    let hurt: f32 = sim.events.iter().filter_map(|e| if let Event::Hit { damage, .. } = e { Some(*damage) } else { None }).sum();
    let low = r.health < r.most_health * 0.5;
    let fast = if p.speed() > 11.0 { p.speed() * DT } else { 0.0 };
    let (heal, pulls) = (r.power("butcher") * close as f32, r.stitched("meat_hook") && close > 0);
    if heal > 0.0 {
        r.heal(heal);
    }
    let up = air && !kills.is_empty() && r.stitched("updraft");
    let slime = slide && !kills.is_empty() && r.stitched("slime");
    let shells = if r.stitched("shells_from_above") { slams as u32 * 2 } else { 0 };
    let most = r.gear.magazine;
    if up {
        sim.player.vel.y = sim.player.vel.y.max(6.5);
        sim.player.slamming = false;
    }
    if slime {
        let m = sim.movement().clone();
        sim.player.gain(2.5 * kills.len() as f32, &m);
    }
    if shells > 0 && sim.arms.loaded < most {
        sim.arms.loaded = (sim.arms.loaded + shells).min(most);
        sim.events.push(Event::Loaded);
    }
    if pulls {
        let me = sim.player.pos;
        let data = sim.data.clone();
        let next = sim.enemies.iter_mut().filter(|e| e.alive() && !e.grabbed && e.pos.distance(me) < 13.0 && e.pos.distance(me) > 2.5);
        if let Some(e) = next.min_by(|a, b| a.pos.distance(me).total_cmp(&b.pos.distance(me))) {
            let to = me - e.pos;
            let w = data.enemies[&e.kind].weight;
            e.vel = (flat(to).normalize_or_zero() * (flat(to).length() * 1.7).min(17.0) + Vec3::Y * 4.0) / w;
            e.on_ground = false;
        }
    }
    if air {
        grow(sim, "air_kills", kills.len() as f32);
    }
    if slide {
        grow(sim, "slide_kills", kills.len() as f32);
    }
    grow(sim, "slams", slams as f32);
    grow(sim, "crits", crits as f32);
    grow(sim, "close_kills", close as f32);
    grow(sim, "empty_reloads", empty as u8 as f32);
    grow(sim, "fast_metres", fast);
    if low {
        grow(sim, "hurt_damage", hurt);
    }
}

/// Keeps the clocks that masks and parts need.
pub fn clocks(sim: &mut Sim) {
    let p = &sim.player;
    let Some(r) = &mut sim.run else { return };
    r.air = if p.on_ground { 0.0 } else { r.air + DT };
    r.slide = if p.sliding { r.slide + DT } else { 0.0 };
    r.since_row = (r.since_row + DT).min(9.0);
    r.since_bang = (r.since_bang + DT).min(99.0);
    if r.since_row > 1.4 {
        r.row = 0;
    }
    // The first landing of a slam makes the second wave.
    let slam = sim.events.iter().find_map(|e| match e {
        Event::Land { fall, slam: true, .. } => Some(*fall),
        _ => None,
    });
    if let Some(fall) = slam.filter(|f| *f > r.legs.ram.land_from && r.stitched("aftershock")) {
        r.after = Some((0.4, p.pos, fall));
    }
    let Some((left, at, fall)) = r.after else { return };
    if left > DT {
        r.after = Some((left - DT, at, fall));
        return;
    }
    r.after = None;
    sim.wave(at, fall);
}

/// Teeth fall, lie there, and fly to you when you're close.
pub fn teeth(sim: &mut Sim, kills: &[Vec3]) {
    let data = sim.data.clone();
    let d = &data.run.teeth;
    for &at in kills {
        if sim.rng.unit() < d.chance && sim.teeth.len() < 120 {
            let (s, c) = libm::sincosf(sim.rng.range(0.0, std::f32::consts::TAU));
            sim.teeth.push(Tooth { at, vel: Vec3::new(s * 2.5, 5.0, c * 2.5), age: 0.0, coming: false });
        }
    }
    let Some(r) = &sim.run else { return };
    let calm = !matches!(r.phase, Phase::Fight);
    let reach = if r.stitched("wake") { 99.0 } else { d.reach };
    let you = sim.player.middle(&data.movement);
    let solid = sim.solid.clone();
    let mut got = 0;
    sim.teeth.retain_mut(|t| {
        t.age += DT;
        let to = you - t.at;
        t.coming |= t.age > 0.45 && (calm || to.length() < reach);
        if t.coming {
            // Faster and faster, so you can't outrun them.
            let speed = (t.vel.length() + 40.0 * DT).max(6.0).min(60.0);
            t.vel = to.normalize_or_zero() * speed;
            t.at += t.vel * DT;
            if to.length() < 0.7 + speed * DT {
                got += 1;
                return false;
            }
            return true;
        }
        if t.vel != Vec3::ZERO {
            t.vel.y -= 18.0 * DT;
            let half = Vec3::splat(0.08);
            let hit = solid.trace(t.at, t.vel * DT, half);
            t.at += t.vel * DT * hit.t;
            if hit.t < 1.0 {
                t.vel = if hit.n.y > 0.6 && t.vel.y > -4.0 { Vec3::ZERO } else { (t.vel - hit.n * t.vel.dot(hit.n) * 1.45) * 0.7 };
            }
        }
        t.at.y > -30.0
    });
    if got > 0 {
        take_teeth(sim, got);
    }
}

pub fn take_teeth(sim: &mut Sim, n: u32) {
    let Some(r) = &mut sim.run else { return };
    r.teeth += n;
    if r.stitched("gold_fever") {
        r.heal(n as f32 * 1.0);
    }
    sim.events.push(Event::Teeth { got: n });
    grow(sim, "teeth", n as f32);
}

/// What the ways out offer, once everyone is dead.
pub fn doors(sim: &mut Sim) {
    let data = sim.data.clone();
    let d = &data.run.doors;
    let exits = data.maps[&sim.map].room.as_ref().map_or(0, |r| r.exit.len());
    let Some(r) = &mut sim.run else { return };
    if r.place().kind == Stop::Calm {
        r.doors = vec![DoorKind::Onward; exits];
        return;
    }
    let r = &*r;
    // Nothing that is about the next room if that isn't a normal one.
    let plain = r.plan.get(r.room as usize + 1).is_none_or(|p| p.kind != Stop::Room || p.act != r.place().act);
    let masks = !mask_cards(&data, r).is_empty();
    let mut all = vec![
        (DoorKind::Part, if part_ids(&data, r).is_empty() { 0.0 } else { d.part }),
        (DoorKind::Mask, if masks { d.mask } else { 0.0 }),
        (DoorKind::Vault, d.vault),
        (DoorKind::Workbench, if r.sack.is_empty() { 0.0 } else { d.workbench }),
        (DoorKind::Double, if masks && !plain { d.double } else { 0.0 }),
        (DoorKind::Cursed, if r.curse.is_none() && !plain { d.cursed } else { 0.0 }),
    ];
    // The first doors of a run teach what there is.
    if r.room == 0 {
        all.retain(|a| matches!(a.0, DoorKind::Part | DoorKind::Mask));
    }
    let mut out = vec![];
    for _ in 0..exits {
        let Some(kind) = draw(&mut sim.rng, &all) else { break };
        all.retain(|a| a.0 != kind);
        out.push(kind);
    }
    while out.len() < exits {
        out.push(DoorKind::Vault);
    }
    let curse = Curse::ALL[sim.rng.next_u32() as usize % 3];
    if let Some(r) = &mut sim.run {
        (r.doors, r.offered_curse) = (out, curse);
    }
}

/// You went out through this one.
pub fn through(sim: &mut Sim, door: DoorKind) {
    let data = sim.data.clone();
    let Some(r) = &mut sim.run else { return };
    let mut paid = 0;
    if r.stitched("interest") {
        paid += r.teeth.div_ceil(10);
    }
    r.fuller = 1.0;
    match door {
        DoorKind::Part => r.gifts.push_back(Gift::Part),
        DoorKind::Mask => r.gifts.push_back(Gift::Mask),
        DoorKind::Vault => paid += data.run.teeth.vault,
        DoorKind::Workbench => r.gifts.push_back(Gift::Workbench),
        DoorKind::Double => {
            r.gifts.extend([Gift::Part, Gift::Mask]);
            r.fuller = data.run.doors.double_more;
        }
        DoorKind::Cursed => {
            r.gifts.push_back(Gift::Royal);
            r.curse = Some(r.offered_curse);
        }
        DoorKind::Onward => {}
    }
    sim.events.push(Event::Door { kind: door });
    if paid > 0 {
        take_teeth(sim, paid);
    }
}

/// Parts of this weapon you don't have yet.
fn part_ids<'a>(data: &'a Data, r: &Run) -> Vec<(&'a String, &'a PartDef)> {
    let all = data.parts.get(&r.weapon);
    all.into_iter().flatten().filter(|(id, _)| !r.part(id) && !r.sack.contains(id)).collect()
}

fn some_parts(sim: &mut Sim, n: usize) -> Vec<Card> {
    let data = sim.data.clone();
    let Some(r) = &sim.run else { return vec![] };
    let mut left = part_ids(&data, r);
    let luck = r.get(Stat::Luck) / data.run.level.luck.max(0.1);
    let d = &data.run.doors;
    let mut out: Vec<Card> = vec![];
    while out.len() < n && !left.is_empty() {
        let royal = d.royal * (1.0 + luck);
        let fine = d.fine * (1.0 + luck * 0.5);
        let roll = sim.rng.unit();
        let rank = if roll < royal { 2 } else if roll < royal + fine { 1 } else { 0 };
        // Nothing left of that rarity: whatever there is.
        let of: Vec<usize> = (0..left.len()).filter(|i| left[*i].1.rank == rank).collect();
        let of = if of.is_empty() { (0..left.len()).collect() } else { of };
        let (id, p) = left.swap_remove(of[sim.rng.next_u32() as usize % of.len()]);
        out.push(Card { what: Thing::Part(id.clone()), rank: p.rank, price: 0 });
    }
    out
}

/// Every mask and stitch that could be offered.
fn mask_cards(data: &Data, r: &Run) -> Vec<Card> {
    let loads = r.gear.magazine > 0;
    let mut out = vec![];
    if r.masks.len() < r.hooks {
        for id in data.masks.iter().filter(|(id, m)| (loads || !m.magazine) && r.mask(id).is_none()).map(|m| m.0) {
            out.push(Card { what: Thing::Mask(id.clone()), rank: 0, price: 0 });
        }
    }
    for w in r.masks.iter().filter(|w| w.stitches.len() < data.run.masks.stitches) {
        for (name, s) in data.masks.get(&w.id).iter().flat_map(|m| &m.stitch) {
            if (loads || !s.magazine) && !w.stitches.contains(name) {
                out.push(Card { what: Thing::Stitch { mask: w.id.clone(), name: name.clone() }, rank: 1, price: 0 });
            }
        }
    }
    out
}

/// With a free hook: two masks and one stitch. Without one: three stitches.
fn some_masks(sim: &mut Sim) -> Vec<Card> {
    let data = sim.data.clone();
    let Some(r) = &sim.run else { return vec![] };
    let (mut masks, mut sewn): (Vec<Card>, Vec<Card>) = mask_cards(&data, r).into_iter().partition(|c| matches!(c.what, Thing::Mask(_)));
    let mut out = vec![];
    let rng = &mut sim.rng;
    let mut from = |list: &mut Vec<Card>, n: usize| {
        for _ in 0..n {
            if !list.is_empty() {
                out.push(list.swap_remove(rng.next_u32() as usize % list.len()));
            }
        }
    };
    let new = if masks.is_empty() { 0 } else if sewn.is_empty() { 3 } else { 2 };
    from(&mut masks, new);
    from(&mut sewn, 3 - new);
    out
}

/// One mask you don't have, if a hook is free.
pub fn any_mask(sim: &mut Sim) -> Option<Card> {
    let data = sim.data.clone();
    let all: Vec<Card> = mask_cards(&data, sim.run.as_ref()?).into_iter().filter(|c| matches!(c.what, Thing::Mask(_))).collect();
    (!all.is_empty()).then(|| all[sim.rng.next_u32() as usize % all.len()].clone())
}

/// The cards for something that waits to be chosen. None if there is nothing left to give.
pub fn unwrap(sim: &mut Sim, gift: Gift) -> Option<(Ask, Vec<Card>)> {
    let data = sim.data.clone();
    let part = |id: &String, r: &Run| Card { what: Thing::Part(id.clone()), rank: data.parts.get(&r.weapon).and_then(|p| p.get(id)).map_or(0, |p| p.rank), price: 0 };
    let (ask, cards) = match gift {
        Gift::Part => (Ask::Door(DoorKind::Part), some_parts(sim, 3)),
        Gift::Mask => (Ask::Door(DoorKind::Mask), some_masks(sim)),
        Gift::Workbench => {
            let r = sim.run.as_ref()?;
            (Ask::Door(DoorKind::Workbench), r.sack.iter().map(|p| part(p, r)).collect())
        }
        Gift::Royal => {
            let r = sim.run.as_ref()?;
            let loads = r.gear.magazine > 0;
            let mut left: Vec<Stat> = data.run.cards.iter().filter(|(_, c)| loads || !c.magazine).map(|(s, _)| *s).collect();
            let mut out = vec![];
            while out.len() < 3 && !left.is_empty() {
                let stat = left.swap_remove(sim.rng.next_u32() as usize % left.len());
                out.push(Card { what: Thing::Stat(stat), rank: 2, price: 0 });
            }
            (Ask::Door(DoorKind::Cursed), out)
        }
        Gift::Swap(id) => {
            let r = sim.run.as_ref()?;
            let cards = r.parts.iter().map(|p| part(p, r)).collect();
            (Ask::Swap(id), cards)
        }
    };
    (!cards.is_empty()).then_some((ask, cards))
}

/// Gives you what is on a card, except for normal upgrades.
pub fn give(sim: &mut Sim, what: &Thing) {
    let data = sim.data.clone();
    let Some(r) = &mut sim.run else { return };
    match what {
        Thing::Stat(_) => {}
        Thing::Mask(id) => {
            if r.masks.len() < r.hooks && r.mask(id).is_none() {
                r.masks.push(Worn { id: id.clone(), level: 1, got: 0.0, stitches: vec![] });
            }
        }
        Thing::Stitch { mask, name } => {
            if let Some(m) = r.masks.iter_mut().find(|m| m.id == *mask && m.stitches.len() < data.run.masks.stitches) {
                m.stitches.push(name.clone());
                if name == "till_death" {
                    r.most_health = (r.most_health * 0.5).max(1.0);
                    r.health = r.health.min(r.most_health);
                }
            }
        }
        Thing::Part(id) => {
            r.sack.retain(|p| p != id);
            let all = &data.parts[&r.weapon];
            if let Some(i) = r.in_the_way(all, id) {
                let old = std::mem::replace(&mut r.parts[i], id.clone());
                r.stow(old, data.run.parts.sack);
            } else if r.parts.len() < data.run.parts.most {
                r.parts.push(id.clone());
            } else {
                r.gifts.push_front(Gift::Swap(id.clone()));
            }
        }
        Thing::Hook => r.hooks += 1,
        Thing::Drink => r.heal(data.run.teeth.drink_heals),
    }
    r.weigh(&data);
}

/// The part on this card comes off and the new one takes its place.
pub fn swap(sim: &mut Sim, new: &str, old: &Thing) {
    let most = sim.data.run.parts.sack;
    let Some(r) = &mut sim.run else { return };
    let Thing::Part(old) = old else { return };
    if let Some(i) = r.parts.iter().position(|p| p == old) {
        r.parts[i] = new.into();
        r.stow(old.clone(), most);
    }
}

/// You'd rather not.
pub fn leave(sim: &mut Sim) {
    let most = sim.data.run.parts.sack;
    let Some(r) = &mut sim.run else { return };
    match std::mem::take(&mut r.ask) {
        Ask::LevelUp => return,
        // It isn't lost.
        Ask::Swap(new) => r.stow(new, most),
        _ => {}
    }
    r.cards.clear();
    sim.events.push(Event::Left);
}

/// Fills the stall, once for every visit.
pub fn stock(sim: &mut Sim) {
    let data = sim.data.clone();
    let t = &data.run.teeth;
    let mut out = some_parts(sim, 1);
    out.iter_mut().for_each(|c| c.price = t.part + t.part / 2 * c.rank as u32);
    if let Some(mut c) = some_masks(sim).into_iter().next() {
        c.price = if matches!(c.what, Thing::Mask(_)) { t.mask } else { t.stitch };
        out.push(c);
    }
    let Some(r) = &mut sim.run else { return };
    if r.hooks < t.hooks {
        out.push(Card { what: Thing::Hook, rank: 2, price: t.hook });
    }
    out.push(Card { what: Thing::Drink, rank: 0, price: t.drink });
    r.stock = out;
}

/// Close enough to the stall to talk.
pub fn at_stall(sim: &Sim) -> bool {
    let spot = sim.map_def().room.as_ref().and_then(|r| r.stall);
    let calm = sim.run.as_ref().is_some_and(|r| r.phase == Phase::Clear && !r.waits() && !r.stock.is_empty());
    calm && spot.is_some_and(|s| s.at.distance(sim.player.pos) < 3.6)
}

/// Opens the stall if you stand in front of it.
pub fn knock(sim: &mut Sim) {
    if at_stall(sim)
        && let Some(r) = &mut sim.run
    {
        (r.ask, r.cards) = (Ask::Stall, r.stock.clone());
        sim.events.push(Event::Cards);
    }
}

/// Damage counted with masks and parts. `crit` is whether it already was critical.
pub fn worth(sim: &mut Sim, id: u32, damage: f32, crit: bool, fresh: bool) -> (f32, bool) {
    let speed = sim.player.speed();
    let me = sim.player.pos;
    let Some(r) = &mut sim.run else { return (damage, crit) };
    if r.masks.is_empty() {
        return (damage, crit);
    }
    let l = &sim.data.run.level;
    let (mut d, mut crit) = (damage, crit);
    let much = l.crit_damage + r.get(Stat::CritDamage);
    if !crit && fresh && r.stitched("first_impression") {
        (d, crit) = (d * much, true);
    }
    if crit && r.stitched("double_or_nothing") && sim.rng.unit() < l.crit_chance + r.get(Stat::CritChance) + r.power("cheat") {
        d *= much;
    }
    d *= 1.0 + r.power("toothless") * (r.teeth / 10) as f32;
    d *= 1.0 + r.power("bride") * (1.0 - r.health / r.most_health.max(1.0)).clamp(0.0, 1.0);
    d *= 1.0 + r.power("runaway") * (speed - 8.0).clamp(0.0, 30.0);
    if r.stitched("till_death") {
        d *= 1.6;
    }
    if r.stitched("held_breath") && r.air > 1.5 {
        d *= 3.0;
        r.air = 0.0;
    }
    if r.stitched("clean_cut") {
        let full = |e: &Enemy| sim.data.enemies[&e.kind].health;
        if let Some(e) = sim.enemies.iter().find(|e| e.id == id).filter(|e| e.pos.distance(me) < 4.0 && e.health < full(e) / 3.0) {
            d = d.max(e.health);
        }
    }
    (d, crit)
}

/// Before anything hurts you. Gives what is left of it.
pub fn soften(sim: &mut Sim, damage: f32) -> f32 {
    let Some(r) = &mut sim.run else { return damage };
    let mut d = damage * if r.curse == Some(Curse::ThinSkin) { 1.5 } else { 1.0 };
    if r.stitched("shed_skin") && r.slide > 0.0 && r.slide < 0.5 {
        return 0.0;
    }
    if r.stitched("veil") && !r.veil_torn {
        r.veil_torn = true;
        return 0.0;
    }
    if r.stitched("gold_plate") {
        let teeth = (d / 3.0).ceil().min(r.teeth as f32);
        r.teeth -= teeth as u32;
        d = (d - teeth * 3.0).max(0.0);
    }
    d
}

/// After something hurt you.
pub fn shatter(sim: &mut Sim) {
    if sim.run.as_ref().is_some_and(|r| r.stitched("shatter") && r.health > 0.0) {
        let at = sim.player.middle(&sim.data.movement);
        blast(sim, at, 4.2, 30.0);
    }
}

/// How old a mask looks: 0, 1 or 2.
pub fn stage(level: u32) -> usize {
    match level {
        0..=3 => 0,
        4..=7 => 1,
        _ => 2,
    }
}

/// One thing worth knowing about a card before you take it.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Detail {
    /// What this line is about, like "Now" or "Comes off".
    pub head: String,
    pub text: String,
    /// Better or worse than what you have, or neither.
    pub good: Option<bool>,
}
fn much(v: f32, whole: bool) -> String {
    if whole { format!("+{v:.0}") } else { format!("+{:.0}%", v * 100.0) }
}
/// Everything about a card that isn't written on it.
pub fn details(data: &Data, run: &Run, seconds: &BTreeMap<String, String>, c: &Card) -> Vec<Detail> {
    let line = |head: &str, text: String| Detail { head: head.into(), text, good: None };
    let mut out = vec![];
    match &c.what {
        Thing::Stat(s) => {
            let d = &data.run.cards[s];
            let have = run.get(*s);
            out.push(line("You have", if have > 0.0 { format!("{} {}", much(have, d.whole), d.text) } else { "none of it yet".into() }));
            out.push(Detail { head: "You get".into(), text: format!("{} in all", much(have + d.amounts[c.rank], d.whole)), good: Some(true) });
        }
        Thing::Mask(id) => {
            let Some(m) = data.masks.get(id) else { return out };
            let level = run.mask(id).map_or(1, |w| w.level);
            out.push(line(&format!("Level {level}"), format!("{} {}", much(run.mask(id).map_or(m.amounts[0], |_| run.power(id)), m.whole), m.text)));
            out.push(Detail { head: format!("Level {}", data.run.masks.levels), text: format!("{} {}", much(m.amounts[1], m.whole), m.text), good: Some(true) });
            out.extend(m.stitch.values().map(|s| line(&s.name, s.text.clone())));
        }
        Thing::Stitch { mask, .. } => {
            let Some(m) = data.masks.get(mask) else { return out };
            let worn = run.mask(mask);
            let now = worn.map_or(m.amounts[0], |_| run.power(mask));
            out.push(line(&m.name, format!("{} {}", much(now, m.whole), m.text)));
            out.push(line("Level", format!("{}. {}", worn.map_or(1, |w| w.level), m.grows)));
            let on: Vec<&str> = worn.iter().flat_map(|w| &w.stitches).filter_map(|s| Some(m.stitch.get(s)?.name.as_str())).collect();
            out.push(line("Sewn on it", if on.is_empty() { "nothing yet".into() } else { on.join(", ") }));
        }
        Thing::Part(id) => {
            let Some(all) = data.parts.get(&run.weapon) else { return out };
            let Some(p) = all.get(id) else { return out };
            let old = run.in_the_way(all, id).map(|i| run.parts[i].clone()).filter(|o| o != id);
            let mut parts: Vec<String> = run.parts.iter().filter(|o| Some(*o) != old.as_ref() && *o != id).cloned().collect();
            let before = fit(data, seconds, &run.weapon, &run.parts);
            parts.push(id.clone());
            let after = fit(data, seconds, &run.weapon, &parts);
            if let (Ok(a), Ok(b)) = (before, after) {
                let (x, y) = (&a.attack, &b.attack);
                // What it's called, before and after, and whether more is better.
                for (head, from, to, more) in [
                    ("Damage", x.damage, y.damage, true),
                    (if a.magazine > 0 { "Pellets" } else { "Cords" }, x.pellets.max(1) as f32, y.pellets.max(1) as f32, true),
                    ("Reach", x.range, y.range, true),
                    ("Seconds between attacks", x.cooldown, y.cooldown, false),
                    ("Spread", x.spread, y.spread, false),
                    ("Pushes them", x.push, y.push, true),
                    ("Pushes you", x.recoil, y.recoil, true),
                    ("Shells", a.magazine as f32, b.magazine as f32, true),
                    ("Seconds to reload", a.reload, b.reload, false),
                ] {
                    if (from - to).abs() > 0.004 * from.abs().max(0.1) {
                        let n = |v: f32| if v.abs() >= 20.0 || v.fract().abs() < 0.01 { format!("{v:.0}") } else if v.abs() >= 3.0 { format!("{v:.1}") } else { format!("{v:.2}") };
                        out.push(Detail { head: head.into(), text: format!("{} to {}", n(from), n(to)), good: Some((to > from) == more) });
                    }
                }
            }
            match old.and_then(|o| all.get(&o)) {
                Some(o) => out.push(Detail { head: "Comes off".into(), text: format!("{}. {}", o.name, o.text), good: Some(false) }),
                None if run.part(id) => {}
                None => out.push(line(&p.place, "nothing there yet".into())),
            }
        }
        Thing::Hook => out.push(line("Your belt", format!("{} of {} hooks have a mask", run.masks.len(), run.hooks))),
        Thing::Drink => {
            let to = (run.health + data.run.teeth.drink_heals).min(run.most_health);
            out.push(Detail { head: "Health".into(), text: format!("{:.0} to {:.0}, of {:.0}", run.health.ceil(), to, run.most_health), good: Some(true) });
        }
    }
    out
}

const RANKS: [&str; 3] = ["Worn", "Fine", "Royal"];

/// A card in words.
pub fn words(data: &Data, run: &Run, c: &Card) -> Words {
    match &c.what {
        Thing::Stat(s) => {
            let d = &data.run.cards[s];
            let have = run.get(*s);
            Words {
                art: stat_name(*s),
                name: d.name.clone(),
                much: much(d.amounts[c.rank], d.whole),
                text: d.text.clone(),
                more: if c.rank == 2 { d.royal.clone() } else if have > 0.0 { format!("You have {}", much(have, d.whole)) } else { String::new() },
                rank: RANKS[c.rank],
            }
        }
        Thing::Mask(id) => data.masks.get(id).map_or_else(Words::default, |m| Words {
            art: id.clone(),
            name: m.name.clone(),
            much: much(run.mask(id).map_or(m.amounts[0], |_| run.power(id)), m.whole),
            text: m.text.clone(),
            more: m.grows.clone(),
            rank: "Mask",
        }),
        Thing::Stitch { mask, name } => data.masks.get(mask).and_then(|m| Some((m, m.stitch.get(name)?))).map_or_else(Words::default, |(m, s)| Words {
            art: mask.clone(),
            name: s.name.clone(),
            much: String::new(),
            text: s.text.clone(),
            more: format!("For {}", m.name),
            rank: "Stitch",
        }),
        Thing::Part(id) => data.parts.get(&run.weapon).and_then(|p| p.get(id)).map_or_else(Words::default, |p| {
            let there = run.in_the_way(&data.parts[&run.weapon], id).filter(|_| !run.part(id));
            let old = there.and_then(|i| data.parts[&run.weapon].get(&run.parts[i]));
            Words {
                art: id.clone(),
                name: p.name.clone(),
                much: String::new(),
                text: p.text.clone(),
                more: old.map_or(p.place.clone(), |o| format!("{}, instead of {}", p.place, o.name)),
                rank: RANKS[p.rank.min(2)],
            }
        }),
        Thing::Hook => Words { art: "hook".into(), name: "Another Hook".into(), much: String::new(), text: "Room for one more mask on your belt".into(), more: "For your belt".into(), rank: "Royal" },
        Thing::Drink => Words {
            art: "drink".into(),
            name: "Caldo de Cana".into(),
            much: format!("+{:.0}", data.run.teeth.drink_heals),
            text: "health".into(),
            more: "You drink it right here".into(),
            rank: "Worn",
        },
    }
}

fn stat_name(s: Stat) -> String {
    match s {
        Stat::Damage => "damage",
        Stat::Rate => "rate",
        Stat::Handling => "handling",
        Stat::CritChance => "crit_chance",
        Stat::CritDamage => "crit_damage",
        Stat::Reach => "reach",
        Stat::Capacity => "capacity",
        Stat::Shove => "shove",
        Stat::Speed => "speed",
        Stat::Health => "health",
        Stat::Wax => "wax",
        Stat::Luck => "luck",
    }
    .into()
}
