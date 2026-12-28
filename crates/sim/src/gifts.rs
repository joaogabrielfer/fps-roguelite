//! What makes you stronger on a run besides level-ups: masks, weapon parts, teeth, doors and the stall.

use crate::data::{Data, DoorKind, ItemDef, ItemKind, PartDef, Stat, Weapon};
use crate::enemy::Enemy;
use crate::player::flat;
use crate::run::{End, Phase, Place, Run, Stop, blast, refresh};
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
    /// Something from `data/items.toml`.
    Item(String),
    /// Room for one more mask.
    Hook,
    Drink,
    /// A taller candle for the rest of the run, the same as behind a door with wax.
    Candles,
}

impl Thing {
    /// From words like `mask/eel`, `part/needle`, `item/rooster`, `stitch/eel/slime`, `hook`, `drink`, `candles` or `damage`,
    /// with `:2` behind it for a Royal one. Says what's wrong if there is no such thing for this weapon.
    pub fn named(data: &Data, weapon: &str, text: &str) -> Result<(Thing, usize), String> {
        let (name, rank) = text.split_once(':').unwrap_or((text, "0"));
        let rank = rank.parse().ok().filter(|r| *r < 3).ok_or(format!("{text}: the number is 0, 1 or 2"))?;
        let of: Vec<&str> = name.split('/').collect();
        let (what, there) = match of[..] {
            ["mask", id] => (Thing::Mask(id.into()), data.masks.contains_key(id)),
            ["part", id] => (Thing::Part(id.into()), data.parts.get(weapon).is_some_and(|p| p.contains_key(id))),
            ["item", id] => (Thing::Item(id.into()), data.items.contains_key(id)),
            ["stitch", mask, id] => (Thing::Stitch { mask: mask.into(), name: id.into() }, data.masks.get(mask).is_some_and(|m| m.stitch.contains_key(id))),
            ["hook"] => (Thing::Hook, true),
            ["drink"] => (Thing::Drink, true),
            ["candles"] => (Thing::Candles, true),
            [stat] => match serde_json::from_value(stat.into()) {
                Ok(s) => (Thing::Stat(s), data.run.cards.contains_key(&s)),
                Err(_) => (Thing::Drink, false),
            },
            _ => (Thing::Drink, false),
        };
        if there { Ok((what, rank)) } else { Err(format!("there is no \"{name}\" for the {weapon}")) }
    }
}

/// Something to choose. `rank` is 0 for Worn, 1 for Fine, 2 for Royal.
#[derive(Clone, Debug, PartialEq, Serialize, serde::Deserialize)]
pub struct Card {
    pub what: Thing,
    #[serde(default)]
    pub rank: usize,
    /// In teeth, at the stall.
    #[serde(default)]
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
    /// Something rare that lay behind the door. There is only one.
    Found,
    Stall,
    /// Your weapon on the smith's table. The cards are the parts on it, then those in your sack.
    /// Choosing one takes it off or puts it on. [`bench`] has all of it by place.
    Smith,
    /// The boss is dead.
    Boss,
    /// A small boss left this, and all of it is Royal.
    Small,
}

/// Something waiting to be chosen.
#[derive(Clone, Debug, PartialEq)]
pub enum Gift {
    Part,
    Mask,
    Royal,
    /// Parts and upgrades, but only Royal ones.
    Best,
    Swap(String),
    Found(Card),
    /// What a boss leaves behind. You take one of these.
    Drop(Vec<String>),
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
    /// Kills give half the health.
    DryMouth,
    /// The candle burns faster.
    Draught,
}
impl Curse {
    pub const ALL: [Curse; 3] = [Curse::ThinSkin, Curse::DryMouth, Curse::Draught];
    pub fn words(self) -> (&'static str, &'static str) {
        match self {
            Curse::ThinSkin => ("Thin Skin", "every hit takes 50% more health"),
            Curse::DryMouth => ("Dry Mouth", "kills give only half the health"),
            Curse::Draught => ("Draught", "your candle burns 50% faster"),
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
    /// Worn, Fine, Royal, Mask, Stitch, Item, Relic or One of a kind.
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
    // First what every part replaces, then what every part multiplies, so the order of parts never changes the result.
    for id in parts {
        let Some(p) = all.get(id) else { continue };
        raw.extend(p.weapon.clone());
        let attack = raw.get_mut("attack").and_then(|a| a.as_table_mut()).ok_or("it has no attack")?;
        attack.extend(p.set.clone());
    }
    for id in parts {
        let Some(p) = all.get(id) else { continue };
        let attack = raw.get_mut("attack").and_then(|a| a.as_table_mut()).ok_or("it has no attack")?;
        for (k, by) in &p.times {
            let old = attack.get(k).ok_or(format!("the weapon has no attack.{k}"))?;
            let new = match old {
                toml::Value::Integer(i) => toml::Value::Integer((*i as f32 * by).round() as i64),
                v => toml::Value::Float(v.as_float().ok_or(format!("attack.{k} is no number"))? * *by as f64),
            };
            attack.insert(k.clone(), new);
        }
        if p.shells != 0 {
            let old = raw.get("magazine").and_then(toml::Value::as_integer).unwrap_or(0);
            raw.insert("magazine".into(), toml::Value::Integer(old + p.shells));
        }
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
    /// Where a part on the weapon sits. Parts that fit more than one place take their preference or the first.
    pub fn slot_of(&self, data: &Data, id: &str) -> Option<String> {
        let p = data.parts.get(&self.weapon)?.get(id)?;
        let mut ok = places_for(data, &self.weapon, id);
        if ok.is_empty() {
            ok.push(p.place.clone());
        }
        if let Some(place) = self.spots.get(id).filter(|place| ok.contains(place)) {
            return Some(place.clone());
        }
        Some(if !p.prefers.is_empty() && ok.contains(&p.prefers) { p.prefers.clone() } else { ok[0].clone() })
    }
    /// Which part of the weapon is in a place.
    pub fn in_place(&self, data: &Data, place: &str) -> Option<&String> {
        self.parts.iter().find(|id| self.slot_of(data, id).as_deref() == Some(place))
    }
    /// Where in `parts` the part in a place is.
    pub fn at_place(&self, data: &Data, place: &str) -> Option<usize> {
        self.parts.iter().position(|id| self.slot_of(data, id).as_deref() == Some(place))
    }
    /// The first place a new part can go: its preference if free, then the first one that is free.
    fn free_slot(&self, data: &Data, id: &str) -> Option<String> {
        let p = data.parts.get(&self.weapon)?.get(id)?;
        let ok = places_for(data, &self.weapon, id);
        let mut order = vec![];
        if !p.prefers.is_empty() && ok.contains(&p.prefers) {
            order.push(p.prefers.clone());
        }
        order.extend(ok.iter().filter(|s| **s != p.prefers).cloned());
        order.into_iter().find(|place| self.parts.iter().all(|part| self.slot_of(data, part).as_deref() != Some(place)))
    }
    /// Which part is in the way of this one: none if one of its places is free.
    fn in_the_way(&self, data: &Data, id: &str) -> Option<usize> {
        let all = data.parts.get(&self.weapon)?;
        let p = all.get(id)?;
        // A third arm holds one more, wherever that is.
        let doubled = (1..self.parts.len()).any(|i| self.parts[..i].iter().any(|other| self.slot_of(data, other) == self.slot_of(data, &self.parts[i])));
        if self.item("third_arm") && !doubled && !self.part(id) {
            return None;
        }
        if self.free_slot(data, id).is_some() {
            return None;
        }
        let ok = places_for(data, &self.weapon, id);
        let place = if !p.prefers.is_empty() && ok.contains(&p.prefers) && self.in_place(data, &p.prefers).is_some() {
            &p.prefers
        } else {
            ok.iter().find(|place| self.in_place(data, place).is_some())?
        };
        self.parts.iter().position(|part| self.slot_of(data, part).as_deref() == Some(place.as_str()))
    }
    /// The place a part on the weapon is in, or the one it would go to first.
    pub fn place_for(&self, data: &Data, id: &str) -> String {
        if self.part(id) {
            if let Some(place) = self.slot_of(data, id) {
                return place;
            }
        }
        if let Some(place) = self.free_slot(data, id) {
            return place;
        }
        let Some(p) = data.parts.get(&self.weapon).and_then(|all| all.get(id)) else { return String::new() };
        let ok = places_for(data, &self.weapon, id);
        if !p.prefers.is_empty() && ok.contains(&p.prefers) {
            p.prefers.clone()
        } else {
            ok.first().cloned().unwrap_or_else(|| p.place.clone())
        }
    }
    /// Puts a part on the weapon, in this place.
    fn fit_at(&mut self, id: String, place: String) {
        self.spots.insert(id.clone(), place);
        if !self.parts.iter().any(|p| *p == id) {
            self.parts.push(id);
        }
    }
    /// Takes a part off the weapon, forgetting where it was.
    fn unplace(&mut self, id: &str) {
        self.parts.retain(|p| p != id);
        self.spots.remove(id);
    }
    /// Into the sack. When that is full, the one that was in there longest falls out.
    fn stow(&mut self, part: String, most: usize, events: &mut Vec<Event>) {
        self.sack.push(part.clone());
        if self.sack.len() > most {
            events.push(Event::Lost { part: self.sack.remove(0) });
        }
        events.push(Event::Stowed { part, have: self.sack.len(), room: most });
    }
    /// Half your health with one stitch, all of it without.
    fn body(&mut self, data: &Data) {
        self.most_health = (data.run.body.health + self.get(Stat::Health)) * if self.stitched("till_death") { 0.5 } else { 1.0 } * if self.item("ballast") { crate::items::much(data, "ballast", 0) } else { 1.0 };
        self.health = self.health.min(self.most_health);
    }
    /// What masks always add to a hit, when you move this fast.
    fn lifted(&self, mut d: f32, speed: f32) -> f32 {
        d *= 1.0 + self.power("toothless") * (self.teeth / 10) as f32;
        d *= 1.0 + self.power("bride") * (1.0 - self.health / self.most_health.max(1.0)).clamp(0.0, 1.0);
        d *= 1.0 + self.power("runaway") * (speed - 8.0).clamp(0.0, 30.0);
        if self.stitched("till_death") {
            d *= 1.6;
        }
        d
    }
    fn crit_chance(&self, data: &Data) -> f32 {
        data.run.level.crit_chance + self.get(Stat::CritChance) + self.power("cheat")
    }
    fn crit_damage(&self, data: &Data) -> f32 {
        data.run.level.crit_damage + self.get(Stat::CritDamage)
    }
    /// What the next level of a mask takes.
    pub fn needs(&self, data: &Data, m: &Worn) -> f32 {
        let others = self.masks.len().saturating_sub(1) as f32;
        data.masks.get(&m.id).map_or(1.0, |d| d.first + d.more * (m.level - 1) as f32) * (1.0 + data.run.masks.crowded * others)
    }
}

/// A mask did its thing.
pub fn grow(sim: &mut Sim, by: &str, amount: f32) {
    if amount <= 0.0 {
        return;
    }
    let data = sim.data.clone();
    let Some(r) = &mut sim.run else { return };
    let loads = r.gear.reloads();
    let mut up = None;
    for i in 0..r.masks.len() {
        let m = &r.masks[i];
        if m.level >= data.run.masks.levels || data.masks.get(&m.id).is_none_or(|d| d.says(loads).2 != by) {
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
    let empty = sim.events.iter().any(|e| matches!(e, Event::Reloading)) && r.gear.empty(sim.arms.loaded);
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
    if crate::heavy::walks(sim) {
        grow(sim, "walk_kills", kills.len() as f32);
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
    r.quirks.clean = (r.quirks.clean + DT).min(99.0);
    if r.since_row > 1.4 {
        r.row = 0;
        r.quirks.close_row = 0;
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

/// So many teeth fall out of somebody.
pub(crate) fn spill(sim: &mut Sim, at: Vec3, n: u32) {
    for _ in 0..n {
        let (s, c) = libm::sincosf(sim.rng.range(0.0, std::f32::consts::TAU));
        if sim.teeth.len() < 120 {
            sim.teeth.push(Tooth { at, vel: Vec3::new(s * 2.5, 5.0, c * 2.5), age: 0.0, coming: false });
        }
    }
}

/// Teeth fall, lie there, and fly to you when you're close.
pub fn teeth(sim: &mut Sim, kills: &[Vec3]) {
    let data = sim.data.clone();
    let d = &data.run.teeth;
    let pays = sim.run.as_ref().map_or(1.0, |r| r.pays(&data));
    for &at in kills {
        if sim.rng.unit() < d.chance * pays {
            spill(sim, at, 1);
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

/// Opens the ways out. Also whenever a room is put together again after they were open.
pub(crate) fn open(sim: &mut Sim) {
    if sim.solid.brushes.iter().any(crate::map::is_door) {
        std::sync::Arc::make_mut(&mut sim.solid).brushes.retain(|b| !crate::map::is_door(b));
    }
}

/// What the ways out offer, once everyone is dead.
pub fn doors(sim: &mut Sim) {
    let data = sim.data.clone();
    open(sim);
    let d = &data.run.doors;
    let exits = data.maps[&sim.map].room.as_ref().map_or(0, |r| r.exit.len());
    let Some(r) = &mut sim.run else { return };
    if let Some(ways) = crate::night::ways(r, &data, exits) {
        r.doors = ways;
        return;
    }
    let r = &*r;
    // Nothing that is about the next room if that isn't a normal one.
    let big = crate::small::may(r);
    let plain = r.plan.get(r.room as usize + 1).is_none_or(|p| p.kind != Stop::Room || p.act != r.place().act);
    let masks = !mask_cards(&data, r).is_empty();
    let mut all = vec![
        (DoorKind::Part, if part_ids(&data, r).is_empty() { 0.0 } else { d.part }),
        (DoorKind::Mask, if masks { d.mask } else { 0.0 }),
        (DoorKind::Vault, d.vault),
        (DoorKind::Wax, if r.flame.taller + 0.01 < d.wax_most { d.wax } else { 0.0 }),
        (DoorKind::Double, if masks && !plain && big { d.double } else { 0.0 }),
        (DoorKind::Cursed, if r.curse.is_none() && !plain { d.cursed } else { 0.0 }),
        (DoorKind::Small, if !plain && big { d.small } else { 0.0 }),
        (DoorKind::Question, if !plain && big { d.question } else { 0.0 }),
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
    if r.night.has("red_doors") && r.curse.is_none() && !plain && r.room > 0 {
        out.fill(DoorKind::Cursed);
    }
    let curse = Curse::ALL[sim.rng.next_u32() as usize % 3];
    let Some(r) = &mut sim.run else { return };
    // One of them can lead to the stall, but never all of them.
    let shop = &data.run.shop;
    // Not when the next place has a stall already, like the one after a boss, and not right after one.
    let here = r.room as usize;
    let stall = r.plan.iter().enumerate().any(|(i, p)| i > 0 && p.kind == Stop::Calm && i + 2 >= here && i <= here + 1);
    if !stall && !shop.map.is_empty() && !r.night.has("no_shop") && r.shop_rest == 0 && r.fights >= shop.from && out.len() > 1 && sim.rng.unit() < shop.chance {
        let i = sim.rng.next_u32() as usize % out.len();
        out[i] = DoorKind::Shop;
        r.shop_rest = shop.rest;
    }
    r.shop_rest = r.shop_rest.saturating_sub(1);
    // In the ash one of them goes home now and then.
    if crate::night::exit_here(r, &data)
        && let Some(d) = out.last_mut()
    {
        *d = DoorKind::Home;
    }
    (r.doors, r.offered_curse) = (out, curse);
}

/// You went out through this one.
pub fn through(sim: &mut Sim, door: DoorKind) {
    let data = sim.data.clone();
    crate::items::to_main(sim);
    let Some(r) = &mut sim.run else { return };
    let mut paid = 0;
    if r.stitched("interest") {
        paid += r.teeth.div_ceil(10);
    }
    r.fuller = 1.0;
    if door == DoorKind::Home {
        // With everything.
        let end = if r.beat { End::Won } else { End::Left };
        r.phase = Phase::Over(end);
        sim.events.push(Event::Door { kind: door });
        sim.events.push(Event::Over { end });
        return;
    }
    if r.doors.contains(&DoorKind::Home) && r.ash > 0 {
        crate::night::refuse(sim);
    }
    let Some(r) = &mut sim.run else { return };
    match door {
        DoorKind::Part => r.gifts.push_back(Gift::Part),
        DoorKind::Mask => r.gifts.push_back(Gift::Mask),
        DoorKind::Vault => paid += data.run.teeth.vault,
        DoorKind::Wax => taller(r, &data),
        DoorKind::Cursed => {
            r.gifts.push_back(Gift::Royal);
            (r.curse, r.cursed_in) = (Some(r.offered_curse), r.room);
        }
        // One more place on the way, right after this one.
        DoorKind::Shop => {
            let here = Place { map: data.run.shop.map.clone(), act: r.place().act, kind: Stop::Calm, ash: r.place().ash };
            r.plan.insert(r.room as usize + 1, here);
        }
        // Somebody guards what is there.
        DoorKind::Double | DoorKind::Small | DoorKind::Question | DoorKind::Onward | DoorKind::Home | DoorKind::Ash => {}
    }
    if paid > 0 {
        paid = (paid as f32 * r.pays(&data)).round() as u32;
    }
    sim.events.push(Event::Door { kind: door });
    if let Some(other) = other_door(sim, door) {
        grant_door(sim, other);
    }
    if matches!(door, DoorKind::Double | DoorKind::Small | DoorKind::Question) {
        crate::small::behind(sim, door);
    }
    crate::items::behind(sim, door);
    if paid > 0 {
        take_teeth(sim, paid);
    }
}

/// What the Church Key gives you at a door: one of the other doors this room offered, if it still can in this act.
fn other_door(sim: &mut Sim, taken: DoorKind) -> Option<DoorKind> {
    let r = sim.run.as_ref()?;
    if !r.item("church_key") || r.quirks.key_act == Some(r.place().act) {
        return None;
    }
    let other = r.doors.iter().copied().find(|d| *d != taken && crate::items::door_words(*d).is_some())?;
    if let Some(r) = sim.run.as_mut() {
        r.quirks.key_act = Some(r.place().act);
    }
    Some(other)
}

/// What was behind another door, without going through it or meeting whoever guards it.
fn grant_door(sim: &mut Sim, door: DoorKind) {
    let data = sim.data.clone();
    let mut paid = 0;
    if let Some(r) = &mut sim.run {
        match door {
            DoorKind::Part => r.gifts.push_back(Gift::Part),
            DoorKind::Mask => r.gifts.push_back(Gift::Mask),
            DoorKind::Double => r.gifts.extend([Gift::Part, Gift::Mask]),
            DoorKind::Cursed | DoorKind::Small | DoorKind::Question => r.gifts.push_back(Gift::Royal),
            DoorKind::Vault => paid = data.run.teeth.vault,
            DoorKind::Wax => taller(r, &data),
            DoorKind::Shop | DoorKind::Onward | DoorKind::Home | DoorKind::Ash => {}
        }
        if paid > 0 {
            paid = (paid as f32 * r.pays(&data)).round() as u32;
        }
    }
    if paid > 0 {
        take_teeth(sim, paid);
    }
    sim.events.push(Event::ChurchKey { kind: door });
}

/// The candle grows for the rest of the run, and is full.
pub(crate) fn taller(r: &mut Run, data: &Data) {
    let d = &data.run.doors;
    let more = d.wax_more.min((d.wax_most - r.flame.taller).max(0.0));
    r.flame.taller += more;
    r.most_wax += more;
    r.wax = r.most_wax;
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
    let loads = r.gear.reloads();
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
    if matches!(gift, Gift::Part) && sim.run.as_ref().is_some_and(|r| part_ids(&data, r).is_empty()) {
        // A weapon without parts gets masks instead, or cards.
        return unwrap(sim, Gift::Mask).or_else(|| unwrap(sim, Gift::Royal));
    }
    let part = |id: &String, r: &Run| Card { what: Thing::Part(id.clone()), rank: data.parts.get(&r.weapon).and_then(|p| p.get(id)).map_or(0, |p| p.rank), price: 0 };
    let (ask, cards) = match gift {
        Gift::Part => (Ask::Door(DoorKind::Part), some_parts(sim, 3)),
        Gift::Mask => (Ask::Door(DoorKind::Mask), some_masks(sim)),
        Gift::Royal => {
            let r = sim.run.as_ref()?;
            let mut left: Vec<Stat> = data.run.cards.iter().filter(|(s, c)| r.gear.takes(**s, c)).map(|(s, _)| *s).collect();
            let mut out = vec![];
            while out.len() < 3 && !left.is_empty() {
                let stat = left.swap_remove(sim.rng.next_u32() as usize % left.len());
                out.push(Card { what: Thing::Stat(stat), rank: 2, price: 0 });
            }
            (Ask::Door(DoorKind::Cursed), out)
        }
        Gift::Best => {
            let r = sim.run.as_ref()?;
            let mut parts: Vec<Card> = part_ids(&data, r).into_iter().filter(|p| p.1.rank == 2).map(|(id, _)| Card { what: Thing::Part(id.clone()), rank: 2, price: 0 }).collect();
            let mut stats: Vec<Card> = data.run.cards.iter().filter(|(s, c)| r.gear.takes(**s, c)).map(|(s, _)| Card { what: Thing::Stat(*s), rank: 2, price: 0 }).collect();
            let mut out = vec![];
            while out.len() < 3 && !(parts.is_empty() && stats.is_empty()) {
                let from = if (out.len() < 2 || stats.is_empty()) && !parts.is_empty() { &mut parts } else { &mut stats };
                out.push(from.swap_remove(sim.rng.next_u32() as usize % from.len()));
            }
            (Ask::Small, out)
        }
        Gift::Drop(all) => {
            let r = sim.run.as_ref()?;
            let new = all.into_iter().filter(|i| data.items.contains_key(i) && !r.item(i));
            (Ask::Boss, new.map(|i| Card { what: Thing::Item(i), rank: 1, price: 0 }).collect())
        }
        Gift::Swap(id) => {
            let r = sim.run.as_ref()?;
            let cards = r.parts.iter().map(|p| part(p, r)).collect();
            (Ask::Swap(id), cards)
        }
        Gift::Found(card) => crate::items::found(card),
    };
    (!cards.is_empty()).then_some((ask, cards))
}

/// Gives you what is on a card, except for normal upgrades.
pub fn give(sim: &mut Sim, what: &Thing) {
    let data = sim.data.clone();
    if let Thing::Item(id) = what {
        crate::items::take(sim, id);
        return;
    }
    let Sim { run: Some(r), events, .. } = sim else { return };
    match what {
        Thing::Stat(_) | Thing::Item(_) => {}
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
            let Some(_) = data.parts.get(&r.weapon).and_then(|a| a.get(id)).filter(|_| !r.part(id)) else { return };
            // A new one only goes straight on where nothing is. Changing parts is a weaponsmith's work.
            let known = r.sack.contains(id);
            let way = r.in_the_way(&data, id);
            if !known && (way.is_some() || r.parts.len() >= r.most_parts(&data)) {
                r.stow(id.clone(), data.run.parts.sack, events);
                return;
            }
            r.sack.retain(|p| p != id);
            let free = r.free_slot(&data, id);
            if let Some(place) = free {
                if r.parts.len() < r.most_parts(&data) {
                    r.fit_at(id.clone(), place.clone());
                    events.push(Event::Fitted { part: id.clone(), place });
                } else {
                    // The place is free, but the weapon is full. A smith asks what comes off.
                    r.gifts.push_front(Gift::Swap(id.clone()));
                }
            } else if let Some(i) = way {
                let place = r.place_for(&data, id);
                let old = std::mem::replace(&mut r.parts[i], id.clone());
                r.spots.remove(&old);
                r.spots.insert(id.clone(), place.clone());
                events.push(Event::Fitted { part: id.clone(), place: place.clone() });
                events.push(Event::CameOff { part: old.clone(), place });
                r.stow(old, data.run.parts.sack, events);
            } else if r.parts.len() < r.most_parts(&data) {
                // A third arm holds one more in a place that is taken.
                let place = r.place_for(&data, id);
                r.fit_at(id.clone(), place.clone());
                events.push(Event::Fitted { part: id.clone(), place });
            } else {
                r.gifts.push_front(Gift::Swap(id.clone()));
            }
        }
        Thing::Hook => r.hooks += 1,
        Thing::Drink => r.heal(data.run.teeth.drink_heals),
        Thing::Candles => taller(r, &data),
    }
    r.weigh(&data);
}

/// The part on this card comes off and the new one takes its place.
pub fn swap(sim: &mut Sim, new: &str, old: &Thing) {
    let data = sim.data.clone();
    let Sim { run: Some(r), events, .. } = sim else { return };
    let Thing::Part(old) = old else { return };
    if let Some(i) = r.parts.iter().position(|p| p == old) {
        let new_place = r.free_slot(&data, new).or_else(|| r.slot_of(&data, new)).unwrap_or_default();
        let old_place = r.slot_of(&data, old).unwrap_or_default();
        events.push(Event::Fitted { part: new.into(), place: new_place.clone() });
        events.push(Event::CameOff { part: old.clone(), place: old_place });
        r.parts[i] = new.into();
        r.spots.remove(old);
        r.spots.insert(new.into(), new_place);
        r.sack.retain(|p| p != new);
        r.stow(old.clone(), data.run.parts.sack, events);
    }
}

/// You'd rather not.
pub fn leave(sim: &mut Sim) {
    let most = sim.data.run.parts.sack;
    let Sim { run: Some(r), events, .. } = sim else { return };
    match std::mem::take(&mut r.ask) {
        Ask::LevelUp | Ask::Boss => return,
        // It isn't lost, and the smith is still there.
        Ask::Swap(new) => {
            r.stow(new, most, events);
            r.cards.clear();
            if r.at_work {
                lay_out(sim);
                return;
            }
        }
        Ask::Smith => r.at_work = false,
        _ => {}
    }
    r.cards.clear();
    sim.events.push(Event::Left);
}

/// Puts all your parts on the smith's table. With none left, you're done here.
pub(crate) fn lay_out(sim: &mut Sim) {
    let data = sim.data.clone();
    crate::items::to_main(sim);
    let Some(r) = &mut sim.run else { return };
    let all = data.parts.get(&r.weapon);
    if all.is_none_or(|a| a.is_empty()) {
        // Nothing fits this weapon, so the smith offers cards instead of an empty table.
        r.cards.clear();
        r.at_work = false;
        r.ask = Ask::LevelUp;
        r.gifts.push_back(Gift::Royal);
        return;
    }
    let card = |p: &String| Card { what: Thing::Part(p.clone()), rank: all.and_then(|a| a.get(p)).map_or(0, |p| p.rank), price: 0 };
    r.cards = r.parts.iter().chain(&r.sack).map(card).collect();
    r.at_work = !r.cards.is_empty();
    r.ask = if r.at_work { Ask::Smith } else { Ask::LevelUp };
    if !r.at_work {
        sim.events.push(Event::Left);
    }
}

/// What you can do with a part at the smith's.
pub enum Work<'a> {
    /// From the sack onto the weapon. Whatever is in its place goes into the sack.
    /// `at` is the place to put it in, when a part fits more than one.
    /// If the weapon has all the parts it can take, `instead` says which one comes off.
    PutOn { part: &'a str, instead: Option<&'a str>, at: Option<&'a str> },
    /// Into the sack.
    TakeOff(&'a str),
    Sell(&'a str),
}

/// Only at the smith's, and in the grey room.
pub fn work(sim: &mut Sim, what: Work) {
    let data = sim.data.clone();
    let d = &data.run.parts;
    let Sim { run: Some(r), events, .. } = sim else { return };
    // Only a smith changes parts. But what is on one arm already can go to the other by itself.
    let moves = matches!(&what, Work::PutOn { part, at: Some(_), .. } if r.part(part));
    if !(r.practice || moves || r.ask == Ask::Smith && !r.cards.is_empty()) {
        return;
    }
    let Some(all) = data.parts.get(&r.weapon) else { return };
    match what {
        Work::PutOn { part, instead, at } => {
            let Some(def) = all.get(part) else { return };
            let ok = places_for(&data, &r.weapon, part);
            if at.is_some_and(|place| !ok.iter().any(|p| p == place)) {
                return;
            }
            if r.part(part) {
                // Moving one on the weapon to another place it fits.
                let Some(target) = at else { return };
                let target = target.to_string();
                let old_place = r.slot_of(&data, part).unwrap_or_default();
                if old_place == target {
                    return;
                }
                if let Some(i) = r.at_place(&data, &target) {
                    let other = r.parts[i].clone();
                    if other == part || !places_for(&data, &r.weapon, &other).contains(&old_place) {
                        events.push(Event::NoRoom { sack: false });
                        return;
                    }
                    r.spots.insert(part.into(), target.clone());
                    r.spots.insert(other.clone(), old_place.clone());
                    events.push(Event::Fitted { part: part.into(), place: target });
                    events.push(Event::Fitted { part: other, place: old_place });
                } else {
                    r.spots.insert(part.into(), target.clone());
                    events.push(Event::Fitted { part: part.into(), place: target });
                }
            } else {
                let Some(from) = r.sack.iter().position(|p| p == part) else { return };
                let mut target = at.map(str::to_string).unwrap_or_else(|| r.place_for(&data, part));
                if at.is_none() && r.free_slot(&data, part).is_none() {
                    let occupied = if !def.prefers.is_empty() && ok.contains(&def.prefers) && r.in_place(&data, &def.prefers).is_some() {
                        def.prefers.clone()
                    } else {
                        ok.iter().find(|place| r.in_place(&data, place).is_some()).cloned().unwrap_or_default()
                    };
                    target = occupied;
                }
                let full = r.parts.len() >= r.most_parts(&data);
                if let Some(i) = r.at_place(&data, &target) {
                    let old = r.parts[i].clone();
                    if old == part {
                        return;
                    }
                    r.parts[i] = part.to_string();
                    r.spots.remove(&old);
                    r.spots.insert(part.into(), target.clone());
                    r.sack[from] = old.clone();
                    events.push(Event::Fitted { part: part.into(), place: target.clone() });
                    events.push(Event::CameOff { place: target, part: old.clone() });
                    events.push(Event::Stowed { part: old, have: r.sack.len(), room: d.sack });
                } else if full {
                    let Some(old_id) = instead else {
                        events.push(Event::NoRoom { sack: false });
                        return;
                    };
                    let old_id = old_id.to_string();
                    let Some(i) = r.parts.iter().position(|p| *p == old_id) else {
                        events.push(Event::NoRoom { sack: false });
                        return;
                    };
                    let old_place = r.slot_of(&data, &old_id).unwrap_or_default();
                    r.parts[i] = part.to_string();
                    r.spots.remove(&old_id);
                    r.spots.insert(part.into(), target.clone());
                    r.sack[from] = old_id.clone();
                    events.push(Event::Fitted { part: part.into(), place: target });
                    events.push(Event::CameOff { place: old_place, part: old_id.clone() });
                    events.push(Event::Stowed { part: old_id, have: r.sack.len(), room: d.sack });
                } else {
                    r.sack.remove(from);
                    r.fit_at(part.into(), target.clone());
                    events.push(Event::Fitted { part: part.into(), place: target });
                }
            }
        }
        Work::TakeOff(part) => {
            let Some(i) = r.parts.iter().position(|p| p == part) else { return };
            if r.sack.len() >= d.sack {
                events.push(Event::NoRoom { sack: true });
                return;
            }
            let old_place = r.slot_of(&data, part).unwrap_or_default();
            let old = r.parts.remove(i);
            r.spots.remove(part);
            events.push(Event::CameOff { part: old.clone(), place: old_place });
            r.stow(old, d.sack, events);
        }
        Work::Sell(part) => {
            if !r.part(part) && !r.sack.iter().any(|p| p == part) {
                return;
            }
            r.unplace(part);
            r.spots.remove(part);
            r.sack.retain(|p| p != part);
            let got = d.sell[all.get(part).map_or(0, |p| p.rank.min(2))];
            r.teeth += got;
            events.push(Event::Sold { part: part.into(), got });
        }
    }
    let there = r.ask == Ask::Smith;
    refresh(sim);
    if there {
        lay_out(sim);
    }
}

/// A part, for drawing it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Piece {
    pub id: String,
    pub name: String,
    pub place: String,
    pub rank: usize,
    pub text: String,
    /// Teeth the smith gives you for it.
    pub sells: u32,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Slot {
    pub place: String,
    pub part: Option<Piece>,
}
/// Your weapon in its places, and your sack.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Bench {
    /// Every place of this weapon, empty ones too.
    pub slots: Vec<Slot>,
    pub sack: Vec<Piece>,
    /// How many parts fit on the weapon at once, and in the sack.
    pub most: usize,
    pub room: usize,
}

/// Every place on a weapon a part can go to, in the order of its file.
pub fn places(data: &Data, weapon: &str) -> Vec<String> {
    let Some(w) = data.weapons.get(weapon) else { return vec![] };
    let mut out = w.places.clone();
    for p in data.parts.get(weapon).into_iter().flat_map(|a| a.values()) {
        if w.places.iter().any(|s| *s == p.place || w.fits.get(s) == Some(&p.place)) {
            continue;
        }
        if !out.contains(&p.place) {
            out.push(p.place.clone());
        }
    }
    out
}

/// Every place on the weapon this part fits, in the order of the weapon's file.
pub fn places_for(data: &Data, weapon: &str, id: &str) -> Vec<String> {
    let Some(w) = data.weapons.get(weapon) else { return vec![] };
    let Some(p) = data.parts.get(weapon).and_then(|a| a.get(id)) else { return vec![] };
    let out: Vec<String> = w.places.iter().filter(|s| **s == p.place || w.fits.get(*s) == Some(&p.place)).cloned().collect();
    if out.is_empty() {
        vec![p.place.clone()]
    } else {
        out
    }
}

pub fn bench(data: &Data, r: &Run) -> Bench {
    let d = &data.run.parts;
    let piece = |id: &String, place: String| {
        let p = data.parts.get(&r.weapon)?.get(id)?;
        Some(Piece { id: id.clone(), name: p.name.clone(), place, rank: p.rank, text: p.text.clone(), sells: d.sell[p.rank.min(2)] })
    };
    let slot = |place: String| Slot { part: r.in_place(data, &place).and_then(|id| piece(id, place.clone())), place };
    let mut slots: Vec<Slot> = places(data, &r.weapon).into_iter().map(slot).collect();
    // The one a third arm holds.
    let extra: Vec<Slot> = r
        .parts
        .iter()
        .enumerate()
        .filter(|(i, id)| r.parts[..*i].iter().any(|other| r.slot_of(data, other) == r.slot_of(data, id) && r.slot_of(data, id).is_some()))
        .filter_map(|(_, id)| {
            let place = r.slot_of(data, id)?;
            Some(Slot { part: piece(id, place.clone()), place })
        })
        .collect();
    slots.extend(extra);
    let sack = r.sack.iter().filter_map(|id| piece(id, r.place_for(data, id))).collect();
    Bench { slots, sack, most: r.most_parts(data), room: d.sack }
}

/// Your weapon with one part added, and where every part sits, for a picture of what it would look like.
pub fn preview(data: &Data, r: &Run, id: &str) -> (Vec<String>, BTreeMap<String, String>) {
    let mut parts = r.parts.clone();
    let mut spots = r.spots.clone();
    if !r.part(id) {
        let place = r.place_for(data, id);
        if let Some(old) = r.in_place(data, &place).cloned() {
            parts.retain(|p| *p != old);
            spots.remove(&old);
        }
        parts.retain(|p| *p != id);
        parts.push(id.to_string());
        spots.insert(id.to_string(), place);
    }
    (parts, spots)
}

/// What happens to your weapon if you take a part.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Goes {
    /// Where it goes.
    pub place: String,
    /// What comes off and goes into the sack.
    pub off: Option<String>,
    /// It goes into the sack, until a smith puts it on.
    pub waits: bool,
    /// What is in its place now, if it has to wait for that.
    pub taken: Option<String>,
    /// The place is free, but the weapon has all the parts it can take, so you'll be asked what comes off.
    pub asks: bool,
    /// What falls out of the sack for it.
    pub lost: Option<String>,
}
pub fn goes(data: &Data, r: &Run, id: &str) -> Option<Goes> {
    data.parts.get(&r.weapon)?.get(id)?;
    let place = r.place_for(data, id);
    let off = r.in_place(data, &place).filter(|o| *o != id).cloned();
    let full = off.is_none() && !r.part(id) && r.parts.len() >= r.most_parts(data);
    let waits = (off.is_some() || full) && !r.sack.iter().any(|p| p == id);
    let (taken, off, asks) = if waits { (off, None, false) } else { (None, off, full) };
    let mut sack = r.sack.iter().filter(|p| *p != id);
    let lost = sack.next().filter(|_| (off.is_some() || asks || waits) && sack.count() + 1 >= data.run.parts.sack).cloned();
    Some(Goes { place, off, waits, taken, asks, lost })
}

/// Fills the stall, once for every visit. There's always something to drink, and never everything else.
pub fn stock(sim: &mut Sim) {
    let data = sim.data.clone();
    let (t, shop) = (&data.run.teeth, &data.run.shop);
    let mut out = some_parts(sim, 1);
    out.iter_mut().for_each(|c| c.price = t.part + t.part / 2 * c.rank as u32);
    if let Some(mut c) = some_masks(sim).into_iter().next() {
        c.price = if matches!(c.what, Thing::Mask(_)) { t.mask } else { t.stitch };
        out.push(c);
    }
    if let Some(mut c) = crate::items::for_sale(sim) {
        c.price = data.run.items.price;
        out.push(c);
    }
    let Some(r) = &mut sim.run else { return };
    if r.hooks < t.hooks {
        out.push(Card { what: Thing::Hook, rank: 2, price: t.hook });
    }
    if r.flame.taller + 0.01 < data.run.doors.wax_most {
        out.push(Card { what: Thing::Candles, rank: 0, price: t.candles });
    }
    while out.len() + 1 > shop.things.max(1) {
        out.remove(sim.rng.next_u32() as usize % out.len());
    }
    out.push(Card { what: Thing::Drink, rank: 0, price: t.drink });
    let dearer = (1.0 + t.dearer * r.fights as f32) * crate::items::cheaper(r, &data);
    out.iter_mut().for_each(|c| c.price = (c.price as f32 * dearer).round() as u32);
    (r.stock, r.buys) = (out, shop.buys.max(1));
}

/// How far you are from the stall and from the smith, if you can talk to them.
fn keepers(sim: &Sim) -> [Option<f32>; 2] {
    let (Some(r), Some(room)) = (&sim.run, &sim.map_def().room) else { return [None; 2] };
    let calm = r.phase == Phase::Clear && !r.waits();
    let near = |s: Option<crate::data::Spot>, open: bool| s.map(|s| s.at.distance(sim.player.pos)).filter(|d| calm && open && *d < 3.6);
    [near(room.stall, !r.stock.is_empty()), near(room.smith, !(r.parts.is_empty() && r.sack.is_empty()))]
}
/// Close enough to the stall to talk, and it has something left.
pub fn at_stall(sim: &Sim) -> bool {
    matches!(keepers(sim), [Some(a), b] if b.is_none_or(|b| a <= b))
}
/// Close enough to the smith, with a part to work on.
pub fn at_smith(sim: &Sim) -> bool {
    matches!(keepers(sim), [a, Some(b)] if a.is_none_or(|a| b < a))
}

/// Opens the stall or the smith's table if you stand in front of it.
pub fn knock(sim: &mut Sim) {
    if at_smith(sim) {
        lay_out(sim);
        sim.events.push(Event::Cards);
    } else if at_stall(sim)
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
    let (mut d, mut crit) = (damage, crit);
    let much = r.crit_damage(&sim.data);
    if !crit && fresh && r.stitched("first_impression") {
        (d, crit) = (d * much, true);
    }
    if crit && r.stitched("double_or_nothing") && sim.rng.unit() < r.crit_chance(&sim.data) {
        d *= much;
    }
    d = r.lifted(d, speed);
    if r.stitched("procession") && sim.enemies.iter().any(|e| e.id == id && e.pos.distance(me) < crate::heavy::NEAR) {
        d *= 1.3;
    }
    if r.stitched("long_drop") && r.air > 1.5 {
        d *= 3.0;
        r.air = 0.0;
    }
    if r.stitched("clean_cut") {
        let full = |e: &Enemy| sim.data.enemies[&e.kind].health;
        if let Some(e) = sim.enemies.iter().find(|e| e.id == id).filter(|e| e.pos.distance(me) < 4.0 && e.health < full(e) / 3.0 && !sim.data.enemies[&e.kind].lasts()) {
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
    if r.stitched("heavy_tread") && r.walks {
        d *= 0.67;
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

// --- You in numbers ------------------------------------------------------------

/// One number that describes you right now.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Line {
    /// "Attack", "Second attack: kick", "Body", "Candle" or "Luck".
    pub group: String,
    pub name: &'static str,
    pub now: String,
    /// How much it differs from the start of the run, like "+4" or "-0.1". Empty when it doesn't.
    pub change: String,
    /// The same as a share of what it was, like "+20%", where that says more.
    pub share: String,
    /// Whether the change is for the better. None without a change.
    pub good: Option<bool>,
}

/// A number before it is put into words.
struct Measure {
    group: String,
    name: &'static str,
    value: f32,
    unit: &'static str,
    /// Written after the value, but not part of the change, like " of 120".
    after: String,
    /// A bigger number is better.
    more: bool,
}

fn measure(data: &Data, r: &Run, second_name: Option<&str>) -> Vec<Measure> {
    let mut out: Vec<Measure> = vec![];
    let mut add = |group: &str, name: &'static str, value: f32, unit: &'static str| {
        out.push(Measure { group: group.into(), name, value, unit, after: String::new(), more: true });
    };
    let gear = &r.gear;
    // A hit that isn't critical, while you stand still.
    let hit = |damage: f32| r.lifted(damage * (1.0 + r.get(Stat::Damage)), 0.0);
    let (a, attack) = (&gear.attack, "Attack");
    add(attack, "Damage", hit(a.damage), "");
    if a.head > 0.0 {
        add(attack, "Damage to the head", hit(a.damage * a.head), "");
    }
    if a.sweet_from.is_some() {
        add(attack, "Damage at the tip", hit(a.damage * a.sweet_damage), "");
    }
    if a.pellets > 1 {
        add(attack, if gear.magazine > 0 { "Pellets" } else { "Cords" }, a.pellets as f32, "");
    }
    add(attack, "Attacks a second", r.rate(data) / a.cooldown.max(0.01), "");
    add(attack, "Reach", a.range, " m");
    add(attack, "Shove", a.push, "");
    add(attack, "Critical chance", r.crit_chance(data) * 100.0, "%");
    add(attack, "Critical damage", r.crit_damage(data) * 100.0, "%");
    if gear.magazine > 0 {
        add(attack, if gear.shell.is_empty() { "Shells" } else { "Bullets" }, gear.magazine as f32, "");
        if !r.part("merry_go_round") {
            add(attack, "Reload time", gear.whole_reload(), " s");
        }
    }
    if let Some(a) = &gear.second {
        let second = second_name.map_or("Second attack".to_string(), |n| format!("Second attack: {n}"));
        add(&second, "Damage", hit(a.damage), "");
        add(&second, "Attacks a second", r.rate(data) / a.cooldown.max(0.01), "");
        add(&second, "Reach", a.range, " m");
        add(&second, "Shove", a.push, "");
    }
    add("Body", "Health", r.health.ceil(), "");
    if r.shield > 0.0 {
        add("Body", "Shield", r.shield.ceil(), "");
    }
    add("Body", "Health per kill", data.run.body.kill * if r.curse == Some(Curse::DryMouth) { 0.5 } else { 1.0 }, "");
    add("Body", "Running speed", r.legs.run.speed, " m/s");
    let c = &data.run.candle;
    let draught = if r.curse == Some(Curse::Draught) { 1.5 } else { 1.0 };
    add("Candle", "Wax left", r.wax * 100.0, "%");
    add("Candle", "Full candle lasts", c.seconds / (draught * (1.0 + c.faster * r.fights as f32)), " s");
    add("Candle", "Wax per kill", c.kill * (1.0 + r.get(Stat::Wax)) * 100.0, "%");
    let luck = r.get(Stat::Luck) / data.run.level.luck.max(0.1);
    add("Luck", "Luck", r.get(Stat::Luck), "");
    add("Luck", "Royal card chance", (data.run.level.royal * (1.0 + luck)).min(1.0) * 100.0, "%");
    add("Luck", "Mask hooks", r.hooks as f32, "");
    add("Street", "Enemies", (1.0 + r.get(Stat::Difficulty)) * 100.0, "%");
    for m in &mut out {
        m.more = m.name != "Reload time";
        if m.name == "Health" {
            m.after = format!(" of {:.0}", r.most_health);
        }
    }
    out
}

/// Everything that describes you right now, and how it changed since the run began.
pub fn numbers(sim: &Sim) -> Vec<Line> {
    let data = &sim.data;
    let none = BTreeMap::new();
    let Some(r) = &sim.run else { return vec![] };
    let Some(start) = crate::run::blank(sim, &r.weapon, if r.practice { &sim.seconds } else { &none }) else { return vec![] };
    let second = sim.second_name();
    let second = second.as_deref();
    let before = measure(data, &start, second);
    measure(data, r, second)
        .into_iter()
        .map(|m| {
            let old = before.iter().find(|b| b.group == m.group && b.name == m.name);
            // Health changes by what fits into you, not by what you lost.
            let (now, was) = if m.name == "Health" { (r.most_health, start.most_health) } else { (m.value, old.map_or(m.value, |b| b.value)) };
            // What is left of the candle goes up and down all the time.
            let by = if m.name == "Wax left" { 0.0 } else { now - was };
            let small = |v: f32| (v - v.round()).abs() >= 0.05;
            let places = if m.value.abs() >= 20.0 || !small(m.value) && !small(was) { 0 } else if m.value.abs() >= 3.0 { 1 } else { 2 };
            // No zero hanging at the end.
            let places = if places == 2 && !small(m.value * 10.0) && !small(was * 10.0) { 1 } else { places };
            let written = format!("{:.places$}", by.abs());
            let changed = written.chars().any(|c| c.is_ascii_digit() && c != '0');
            let sign = if by > 0.0 { "+" } else { "-" };
            let share = by / was * 100.0;
            let share = if changed && m.unit != "%" && !matches!(m.name, "Health" | "Luck" | "Shells" | "Pellets" | "Cords" | "Mask hooks") && was > 0.0 && share.abs() >= 0.5 { format!("{share:+.0}%") } else { String::new() };
            Line {
                share,
                now: format!("{:.places$}{}{}", m.value, m.unit, m.after),
                change: if changed { format!("{sign}{written}{}", if m.unit == "%" { "%" } else { "" }) } else { String::new() },
                good: changed.then_some((by > 0.0) == m.more),
                group: m.group,
                name: m.name,
            }
        })
        .collect()
}

// --- The grey room -------------------------------------------------------------

/// Something to try out in the grey room: what it is, in words, and how often you have it.
#[derive(Clone, Debug, Serialize)]
pub struct Entry {
    pub card: Card,
    pub words: Words,
    pub have: u32,
}

/// Everything there is for the weapon in your hand: every card in its three ranks, masks with their stitches, parts by their place, a hook and a drink.
pub fn everything(sim: &Sim) -> Vec<Entry> {
    let data = &sim.data;
    let new = crate::run::blank(sim, &sim.arms.weapon, &sim.seconds);
    let Some(r) = sim.run.as_ref().or(new.as_ref()) else { return vec![] };
    let with_second = r.gear.second.is_some();
    let loads = data.weapons.get(&r.weapon).is_some_and(|w| w.magazine > 0);
    let mut all = vec![];
    let mut add = |what: Thing, rank: usize| all.push(Card { what, rank, price: 0 });
    for (stat, _) in data.run.cards.iter().filter(|(s, c)| r.gear.takes(**s, c)) {
        (0..3).for_each(|rank| add(Thing::Stat(*stat), rank));
    }
    for (id, m) in data.masks.iter().filter(|(_, m)| loads || !m.magazine) {
        add(Thing::Mask(id.clone()), 0);
        for name in m.stitch.iter().filter(|(_, s)| loads || !s.magazine).map(|s| s.0) {
            add(Thing::Stitch { mask: id.clone(), name: name.clone() }, 1);
        }
    }
    let order = places(data, &r.weapon);
    let mut list: Vec<(&String, &PartDef)> = data.parts.get(&r.weapon).into_iter().flatten().collect();
    list.sort_by_key(|(id, _)| {
        let ok = places_for(data, &r.weapon, id);
        order.iter().position(|place| ok.contains(place)).unwrap_or(order.len())
    });
    for (id, p) in list {
        add(Thing::Part(id.clone()), p.rank);
    }
    for kind in [ItemKind::Item, ItemKind::Relic, ItemKind::Single, ItemKind::Gear] {
        let fits = |d: &ItemDef| d.kind == kind && !d.waits && (d.weapon.is_empty() || d.weapon == r.weapon) && (loads || !d.loads) && (with_second || !d.fighting);
        for id in data.items.iter().filter(|(_, d)| fits(d)).map(|i| i.0) {
            add(Thing::Item(id.clone()), kind as usize);
        }
    }
    add(Thing::Hook, 2);
    add(Thing::Drink, 0);
    add(Thing::Candles, 0);
    all.into_iter().map(|card| Entry { words: words(data, r, &card), have: have(r, &card), card }).collect()
}

/// How many times you have what is on a card.
pub fn have(r: &Run, c: &Card) -> u32 {
    match &c.what {
        Thing::Stat(_) => r.taken.iter().filter(|t| t.what == c.what && t.rank == c.rank).count() as u32,
        Thing::Mask(id) => r.mask(id).is_some() as u32,
        Thing::Stitch { mask, name } => r.mask(mask).is_some_and(|m| m.stitches.contains(name)) as u32,
        Thing::Part(id) => (r.part(id) || r.sack.contains(id)) as u32,
        Thing::Item(id) => r.item(id) as u32,
        Thing::Hook => r.hooks as u32,
        Thing::Drink => 0,
        Thing::Candles => (r.flame.taller > 0.01) as u32,
    }
}

/// Gives you anything to try out, without asking: a full belt gets another hook, and the oldest part or stitch makes room.
pub fn try_out(sim: &mut Sim, what: &Thing, rank: usize) {
    let data = sim.data.clone();
    let there = match what {
        Thing::Stat(s) => data.run.cards.contains_key(s),
        Thing::Mask(id) => data.masks.contains_key(id),
        Thing::Stitch { mask, name } => data.masks.get(mask).is_some_and(|m| m.stitch.contains_key(name)),
        Thing::Part(id) => data.parts.get(&sim.arms.weapon).is_some_and(|p| p.contains_key(id)),
        Thing::Item(id) => data.items.contains_key(id),
        Thing::Hook | Thing::Drink | Thing::Candles => true,
    };
    if !there {
        return;
    }
    crate::run::practice(sim);
    let Some(r) = &mut sim.run else { return };
    let card = Card { what: what.clone(), rank: rank.min(2), price: 0 };
    let wear = |r: &mut Run, id: &String| {
        if r.mask(id).is_none() {
            r.hooks = r.hooks.max(r.masks.len() + 1);
            r.masks.push(Worn { id: id.clone(), level: 1, got: 0.0, stitches: vec![] });
        }
    };
    match what {
        Thing::Stat(s) => crate::run::raise(r, &data, *s, card.rank),
        Thing::Mask(id) => wear(r, id),
        Thing::Stitch { mask, name } => {
            wear(r, mask);
            if let Some(m) = r.masks.iter_mut().find(|m| m.id == *mask && !m.stitches.contains(name)) {
                if m.stitches.len() >= data.run.masks.stitches.max(1) {
                    m.stitches.remove(0);
                }
                m.stitches.push(name.clone());
            }
        }
        Thing::Part(id) => {
            if !r.part(id) && r.free_slot(&data, id).is_some() && r.parts.len() >= r.most_parts(&data) {
                let old = r.parts.remove(0);
                let place = r.slot_of(&data, &old).unwrap_or_default();
                r.spots.remove(&old);
                sim.events.push(Event::CameOff { place, part: old.clone() });
                r.stow(old, data.run.parts.sack, &mut sim.events);
            }
            // Out of the sack it goes on at once, whatever is there.
            if !r.part(id) && !r.sack.contains(id) {
                r.sack.push(id.clone());
            }
            give(sim, what);
        }
        Thing::Item(_) | Thing::Hook | Thing::Drink | Thing::Candles => give(sim, what),
    }
    if let Some(r) = &mut sim.run {
        if matches!(what, Thing::Stat(_)) {
            r.taken.push(card.clone());
        }
        r.weigh(&data);
        r.body(&data);
    }
    sim.events.push(Event::Took { card });
    refresh(sim);
}

/// Takes one thing off again, for trying things out. For a card that is all of its kind.
pub fn take_back(sim: &mut Sim, what: &Thing) {
    let data = sim.data.clone();
    if let Thing::Item(id) = what {
        crate::items::drop(sim, id);
    }
    let Some(r) = &mut sim.run else { return };
    match what {
        Thing::Item(_) => {}
        Thing::Stat(s) => {
            r.taken.retain(|c| c.what != *what);
            crate::run::lower(r, *s);
        }
        Thing::Mask(id) => r.masks.retain(|m| m.id != *id),
        Thing::Stitch { mask, name } => r.masks.iter_mut().filter(|m| m.id == *mask).for_each(|m| m.stitches.retain(|s| s != name)),
        Thing::Part(id) => {
            r.unplace(id);
            r.spots.remove(id);
            r.sack.retain(|p| p != id);
        }
        Thing::Hook => r.hooks = r.hooks.saturating_sub(1).max(r.masks.len()).max(data.run.masks.hooks),
        Thing::Drink => {}
        Thing::Candles => {
            r.most_wax -= r.flame.taller;
            r.flame.taller = 0.0;
            r.wax = r.wax.min(r.most_wax);
        }
    }
    r.weigh(&data);
    r.body(&data);
    refresh(sim);
}

/// Makes a mask as old as you like, for trying things out.
pub fn set_level(sim: &mut Sim, mask: &str, level: u32) {
    let data = sim.data.clone();
    let Some(r) = &mut sim.run else { return };
    let Some(m) = r.masks.iter_mut().find(|m| m.id == mask) else { return };
    (m.level, m.got) = (level.clamp(1, data.run.masks.levels.max(1)), 0.0);
    r.weigh(&data);
    refresh(sim);
}

/// Another weapon in the grey room. Its parts are kept until you hold it again.
pub(crate) fn change_weapon(sim: &mut Sim) {
    let Some(r) = sim.run.as_mut().filter(|r| r.weapon != sim.arms.weapon) else { return };
    let old = std::mem::replace(&mut r.weapon, sim.arms.weapon.clone());
    let new = r.others.remove(&r.weapon).unwrap_or_default();
    let (parts, sack) = (std::mem::replace(&mut r.parts, new.0), std::mem::replace(&mut r.sack, new.1));
    let spots = std::mem::replace(&mut r.spots, new.2);
    r.others.insert(old, (parts, sack, spots));
    refresh(sim);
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
/// What a level-up card says, in words that match the weapon in your hand.
pub fn stat_text(data: &Data, run: &Run, s: Stat) -> String {
    if s == Stat::Reach && run.gear.attack.head > 0.0 { "thicker bullets".into() } else { data.run.cards[&s].text.clone() }
}
/// Everything about a card that isn't written on it.
pub fn details(data: &Data, run: &Run, seconds: &BTreeMap<String, String>, c: &Card) -> Vec<Detail> {
    let line = |head: &str, text: String| Detail { head: head.into(), text, good: None };
    let mut out = vec![];
    match &c.what {
        Thing::Stat(s) => {
            let d = &data.run.cards[s];
            let have = run.get(*s);
            let text = stat_text(data, run, *s);
            out.push(line("You have", if have > 0.0 { format!("{} {}", much(have, d.whole), text) } else { "none of it yet".into() }));
            out.push(Detail { head: "You get".into(), text: format!("{} in all", much(have + d.amounts[c.rank], d.whole)), good: Some(true) });
        }
        Thing::Mask(id) => {
            let Some(m) = data.masks.get(id) else { return out };
            let loads = run.gear.reloads();
            let (text, _, _) = m.says(loads);
            let level = run.mask(id).map_or(1, |w| w.level);
            out.push(line(&format!("Level {level}"), format!("{} {}", much(run.mask(id).map_or(m.amounts[0], |_| run.power(id)), m.whole), text)));
            out.push(Detail { head: format!("Level {}", data.run.masks.levels), text: format!("{} {}", much(m.amounts[1], m.whole), text), good: Some(true) });
            out.extend(m.stitch.iter().filter(|(_, s)| loads || !s.magazine).map(|(_, s)| line(&s.name, s.text.clone())));
        }
        Thing::Stitch { mask, .. } => {
            let Some(m) = data.masks.get(mask) else { return out };
            let (text, grows, _) = m.says(run.gear.reloads());
            let worn = run.mask(mask);
            let now = worn.map_or(m.amounts[0], |_| run.power(mask));
            out.push(line(&m.name, format!("{} {}", much(now, m.whole), text)));
            out.push(line("Level", format!("{}. {}", worn.map_or(1, |w| w.level), grows)));
            let on: Vec<&str> = worn.iter().flat_map(|w| &w.stitches).filter_map(|s| Some(m.stitch.get(s)?.name.as_str())).collect();
            out.push(line("Sewn on it", if on.is_empty() { "nothing yet".into() } else { on.join(", ") }));
        }
        Thing::Part(id) => {
            let Some(all) = data.parts.get(&run.weapon) else { return out };
            if all.get(id).is_none() { return out; }
            let old = run.in_the_way(data, id).map(|i| run.parts[i].clone()).filter(|o| o != id);
            let place = run.place_for(data, id);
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
                    (if a.shell.is_empty() { "Shells" } else { "Bullets" }, a.magazine as f32, b.magazine as f32, true),
                    ("Seconds to reload", a.whole_reload(), if parts.iter().any(|p| p == "merry_go_round") { a.whole_reload() } else { b.whole_reload() }, false),
                ] {
                    if (from - to).abs() > 0.004 * from.abs().max(0.1) {
                        let n = |v: f32| if v.abs() >= 20.0 || v.fract().abs() < 0.01 { format!("{v:.0}") } else if v.abs() >= 3.0 { format!("{v:.1}") } else { format!("{v:.2}") };
                        out.push(Detail { head: head.into(), text: format!("{} to {}", n(from), n(to)), good: Some((to > from) == more) });
                    }
                }
            }
            let goes = goes(data, run, id).unwrap_or_default();
            match old.and_then(|o| all.get(&o)) {
                Some(o) if goes.waits => out.push(line("Into your sack", format!("{} is on your {}. A weaponsmith can swap them", o.name, place))),
                None if goes.waits => out.push(line("Into your sack", format!("your weapon already has {} parts. A weaponsmith can swap one", run.most_parts(data)))),
                Some(o) => out.push(Detail { head: "Comes off".into(), text: format!("{}, into your sack. {}", o.name, o.text), good: Some(false) }),
                None if run.part(id) => {}
                None if goes.asks => out.push(line(&place, "free, but your weapon is full. You choose what comes off".into())),
                None => out.push(line(&place, "nothing there yet".into())),
            }
            if let Some(o) = goes.lost.and_then(|o| all.get(&o)) {
                out.push(Detail { head: "Your sack is full".into(), text: format!("{} falls out", o.name), good: Some(false) });
            }
        }
        Thing::Item(id) => {
            let Some(d) = data.items.get(id) else { return out };
            let w = data.weapons.get(&run.weapon);
            if !d.second.is_empty() {
                out.push(line("Second attack", format!("this one instead of {}", crate::weapon::second_name(data, &crate::items::seconds(data, seconds, run), &run.weapon).unwrap_or("none").replace('_', " "))));
            } else if d.fighting && let Some(n) = crate::weapon::second_name(data, &crate::items::seconds(data, seconds, run), &run.weapon) {
                out.push(line(&format!("Your {}", w.map_or("weapon".into(), |w| w.name.to_lowercase())), format!("second attack: {}", n.replace('_', " "))));
            }
            if run.items.is_empty() {
                out.push(line("Items", "stay with you for the whole run".into()));
            }
        }
        Thing::Hook => out.push(line("Your belt", format!("{} of {} hooks have a mask", run.masks.len(), run.hooks))),
        Thing::Candles => {
            let d = &data.run.doors;
            let to = (run.flame.taller + d.wax_more).min(d.wax_most.max(run.flame.taller));
            out.push(Detail { head: "Your candle".into(), text: format!("{:.0}% to {:.0}% of a normal one, and full", 100.0 * (1.0 + run.flame.taller), 100.0 * (1.0 + to)), good: Some(true) });
        }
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
    let mut w = plain_words(data, run, c);
    // Not every weapon is loaded with shells.
    let shell = &run.gear.shell;
    if !shell.is_empty() {
        for t in [&mut w.text, &mut w.more] {
            *t = t.replace("shell", shell);
        }
    }
    w
}
fn plain_words(data: &Data, run: &Run, c: &Card) -> Words {
    match &c.what {
        Thing::Stat(s) => {
            let d = &data.run.cards[s];
            let have = run.get(*s);
            Words {
                art: stat_name(*s),
                name: d.name.clone(),
                much: much(d.amounts[c.rank], d.whole),
                text: stat_text(data, run, *s),
                more: if c.rank == 2 { d.royal.clone() } else if have > 0.0 { format!("You have {}", much(have, d.whole)) } else { String::new() },
                rank: RANKS[c.rank],
            }
        }
        Thing::Mask(id) => data.masks.get(id).map_or_else(Words::default, |m| {
            let (text, grows, _) = m.says(run.gear.reloads());
            Words {
                art: id.clone(),
                name: m.name.clone(),
                much: much(run.mask(id).map_or(m.amounts[0], |_| run.power(id)), m.whole),
                text: text.to_string(),
                more: grows.to_string(),
                rank: "Mask",
            }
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
            let there = run.in_the_way(data, id).filter(|_| !run.part(id));
            let old = there.and_then(|i| data.parts[&run.weapon].get(&run.parts[i]));
            let place = run.place_for(data, id);
            Words {
                art: id.clone(),
                name: p.name.clone(),
                much: String::new(),
                text: p.text.clone(),
                more: match old {
                    _ if !run.part(id) && goes(data, run, id).is_some_and(|g| g.waits) => format!("{}, into your sack", place),
                    Some(o) => format!("{}, instead of {}", place, o.name),
                    None => place,
                },
                rank: RANKS[p.rank.min(2)],
            }
        }),
        Thing::Item(id) => data.items.get(id).map_or_else(Words::default, |d| Words {
            art: id.clone(),
            name: d.name.clone(),
            much: String::new(),
            text: d.text.clone(),
            more: String::new(),
            rank: match d.kind {
                ItemKind::Item => "Item",
                ItemKind::Relic => "Relic",
                ItemKind::Single => "One of a kind",
                ItemKind::Gear => "Gear",
            },
        }),
        Thing::Hook => Words { art: "hook".into(), name: "Another Hook".into(), much: String::new(), text: "Room for one more mask on your belt".into(), more: "For your belt".into(), rank: "Item" },
        Thing::Drink => Words {
            art: "drink".into(),
            name: "Caldo de Cana".into(),
            much: format!("+{:.0}", data.run.teeth.drink_heals),
            text: "health".into(),
            more: "You drink it right here".into(),
            rank: "Item",
        },
        Thing::Candles => Words {
            art: "candles".into(),
            name: "Pound of Wax".into(),
            much: format!("+{:.0}%", data.run.doors.wax_more * 100.0),
            text: "taller candle until the end of the run".into(),
            more: "Lit right away".into(),
            rank: "Item",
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
        Stat::Difficulty => "difficulty",
    }
    .into()
}
