//! Things you carry for the whole run: items, relics, and what is one of a kind. What there is stands in `data/items.toml`.

use crate::data::{Data, DoorKind, ItemDef, ItemKind};
use crate::gifts::{self, Ask, Card, Gift, Thing, Tooth};
use crate::player::{Input, flat};
use crate::run::{Phase, Run, Stop, blast, refresh};
use crate::weapon::Arms;
use crate::world::{Event, Sim};
use crate::{DT, HZ};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Where you died last time, and what still lies there. The frontend keeps it from one run to the next.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Grave {
    pub map: String,
    pub at: Vec3,
    pub weapon: String,
    pub card: Card,
}

/// What items have to remember.
#[derive(Clone, Debug)]
pub struct Quirks {
    pub kills: u32,
    /// The Church Key was used in this act.
    pub(crate) key_act: Option<usize>,
    /// Seconds the Candle Stub still burns, and whether it was used here.
    pub stub: f32,
    pub(crate) stubbed: bool,
    /// Who died in this room, and whether the Cork was used in it.
    pub blood: u32,
    pub(crate) corked: bool,
    /// Hits in a row for the Beggar, for weapons that don't reload.
    pub(crate) close_row: u32,
    /// Seconds in this room since somebody hit you.
    pub clean: f32,
    /// Hits in time, up to the one that pushes.
    pub drum: u32,
    pub(crate) crow: f32,
    /// The Rum Cake was used up at this stall, and everything sways in the room after it.
    pub(crate) cake: bool,
    pub sways: bool,
    /// Who you just threw or kicked: seconds since, and how fast they fly.
    pub(crate) flew: (f32, Vec3),
    pub(crate) button: bool,
    /// The Spare Spring is wound up.
    pub(crate) spring: bool,
    /// Seconds the Dancing Shoe still holds you up.
    pub(crate) held_up: f32,
    /// It has held you up already, since you left the ground or hit somebody.
    pub(crate) danced: bool,
    /// How much of the Lead Sash is there, from 0 to 1.
    pub sash: f32,
    /// The two with the rings.
    pub pair: Option<(u32, u32)>,
    pub(crate) sharing: bool,
    /// Used up. They don't come back.
    pub(crate) gone: Vec<String>,
    /// Where your letter lies in this room.
    pub letter: Option<Vec3>,
    pub(crate) found_letter: bool,
    /// Normal people who came out since the last special one.
    pub(crate) tenth: u32,
    /// What was behind the doors you took, the last one at the end.
    pub(crate) past: Vec<DoorKind>,
    /// The weapon you started with, once you have a second one.
    pub(crate) main: Option<String>,
}
impl Default for Quirks {
    fn default() -> Self {
        Quirks {
            kills: 0,
            key_act: None,
            stub: 0.0,
            stubbed: false,
            blood: 0,
            corked: false,
            close_row: 0,
            clean: 0.0,
            drum: 0,
            crow: 0.0,
            cake: false,
            sways: false,
            flew: (9.0, Vec3::ZERO),
            button: false,
            spring: true,
            held_up: 0.0,
            danced: false,
            sash: 1.0,
            pair: None,
            sharing: false,
            gone: vec![],
            letter: None,
            found_letter: false,
            tenth: 0,
            past: vec![],
            main: None,
        }
    }
}

impl Run {
    pub fn item(&self, id: &str) -> bool {
        self.items.iter().any(|i| i == id)
    }
    /// How many parts fit on your weapon.
    pub fn most_parts(&self, data: &Data) -> usize {
        data.run.parts.most.min(if self.night.has("two_parts") { 2 } else { 99 }) + self.item("third_arm") as usize
    }
}

/// One of the numbers an item works with.
pub(crate) fn much(data: &Data, id: &str, i: usize) -> f32 {
    data.items.get(id).and_then(|d| d.much.get(i)).copied().unwrap_or(1.0)
}

/// One of the numbers a stitch works with.
pub(crate) fn stitch_much(data: &Data, mask: &str, name: &str) -> f32 {
    data.masks.get(mask).and_then(|m| m.stitch.get(name)).and_then(|s| s.much.first()).copied().unwrap_or(0.0)
}

/// How much further the Strongman throws people and the Long Arm stitch helps.
pub(crate) fn throw_power(data: &Data, r: &Run) -> f32 {
    if r.mask("strongman").is_none() {
        return 1.0;
    }
    let long_arm = if r.stitched("long_arm") { stitch_much(data, "strongman", "long_arm") } else { 0.0 };
    1.0 + r.power("strongman") + long_arm
}

/// How much harder the Iron Grip stitch makes thrown people hit.
pub(crate) fn crash_power(data: &Data, r: &Run) -> f32 {
    if r.stitched("iron_grip") { 1.0 + stitch_much(data, "strongman", "iron_grip") } else { 1.0 }
}

/// What lies behind a door, in a few words. None for the ones with nothing to give.
pub fn door_words(kind: DoorKind) -> Option<&'static str> {
    match kind {
        DoorKind::Part => Some("a part for your weapon"),
        DoorKind::Mask => Some("a mask"),
        DoorKind::Vault => Some("gold teeth"),
        DoorKind::Wax => Some("a taller candle"),
        DoorKind::Double => Some("a part and a mask"),
        DoorKind::Cursed | DoorKind::Small | DoorKind::Question => Some("a Royal level-up"),
        DoorKind::Shop | DoorKind::Onward | DoorKind::Home | DoorKind::Ash => None,
    }
}

/// The second attacks as they are now: what a part brings goes first, then the last item, then the one you chose.
pub fn seconds(data: &Data, chosen: &BTreeMap<String, String>, r: &Run) -> BTreeMap<String, String> {
    let mut all = if r.practice { chosen.clone() } else { BTreeMap::new() };
    if let Some(name) = &r.forced {
        all.insert(r.weapon.clone(), name.clone());
    }
    let of = |i: &String| data.items.get(i).filter(|d| !d.second.is_empty() && d.weapon == r.weapon);
    let parts = data.parts.get(&r.weapon);
    let part = r.parts.iter().filter_map(|p| Some(&parts?.get(p)?.second)).find(|s| !s.is_empty());
    if let Some(name) = part.or(r.items.iter().rev().find_map(|i| Some(&of(i)?.second))) {
        all.insert(r.weapon.clone(), name.clone());
    }
    all
}

impl Sim {
    /// The same for people to read: what brings it has a better name than the rules do.
    pub fn second_title(&self) -> Option<String> {
        let id = self.second_name()?;
        let r = self.run.as_ref().filter(|r| r.weapon == self.arms.weapon);
        let part = r.and_then(|r| r.parts.iter().filter_map(|p| self.data.parts.get(&r.weapon)?.get(p)).find(|p| p.second == id).map(|p| p.name.clone()));
        let item = r.and_then(|r| r.items.iter().filter_map(|i| self.data.items.get(i)).find(|i| i.second == id && i.weapon == r.weapon).map(|i| i.name.clone()));
        part.or(item).or(Some(id))
    }
    /// The weapon you can change to in the middle of a run, with The Understudy.
    pub fn on_your_back(&self) -> Option<&str> {
        self.run.as_ref().filter(|r| r.quirks.main.is_some())?;
        self.bag.first().map(|a| a.weapon.as_str())
    }
    /// What the second attack of the weapon in your hand is called.
    pub fn second_name(&self) -> Option<String> {
        let now = self.run.as_ref().map(|r| seconds(&self.data, &self.seconds, r));
        crate::weapon::second_name(&self.data, now.as_ref().unwrap_or(&self.seconds), &self.arms.weapon).map(String::from)
    }
}

/// How full an item is that counts something: 1 means it does its thing with the next one.
pub fn fill(data: &Data, r: &Run, id: &str) -> Option<f32> {
    let part = |n: u32| (n + 1) as f32 / (much(data, id, 0) as u32).max(1) as f32;
    match id {
        "firecracker_string" | "drowned_rosary" => Some(part(r.quirks.kills % (much(data, id, 0) as u32).max(1))),
        "marching_drum" => Some(part(r.quirks.drum)),
        "lead_sash" => Some(r.quirks.sash),
        "snuffer" => Some(1.0 - (r.flame.rest / (much(data, id, 0) + much(data, id, 1)).max(0.1)).clamp(0.0, 1.0)),
        "tightrope" => {
            let most = much(data, id, 1).max(0.001);
            Some((r.quirks.clean * much(data, id, 0) / most).clamp(0.0, 1.0))
        }
        "coffin_springs" => Some((r.flame.springs as f32 / much(data, id, 6).max(1.0)).clamp(0.0, 1.0)),
        _ => None,
    }
}

/// How an item you carry is doing right now, in words. Most of them have nothing to say.
pub fn state(data: &Data, r: &Run, id: &str) -> Option<String> {
    let q = &r.quirks;
    let left = |id: &str| {
        let every = (much(data, id, 0) as u32).max(1);
        match every - q.kills % every {
            1 => "The next kill does it".to_string(),
            n => format!("{n} more kills"),
        }
    };
    Some(match id {
        "firecracker_string" | "drowned_rosary" => left(id),
        "marching_drum" => format!("{} of {} hits in time", q.drum, much(data, id, 0) as u32),
        "church_key" => if q.key_act != Some(r.place().act) { "Ready for a door you don't take" } else { "Used in this act" }.into(),
        "candle_stub" => if q.stubbed { "Used in this room" } else { "Still here if your candle goes out" }.into(),
        "spare_spring" => if q.spring { "Wound up" } else { "Winding up" }.into(),
        "snuffer" if r.flame.out > 0.0 => "Your candle is out. Nobody sees you".into(),
        "snuffer" if r.flame.rest > 0.0 => format!("Again in {:.0} seconds", r.flame.rest.ceil()),
        "snuffer" => "Ready. Tap the button for burning".into(),
        "lead_sash" => format!("+{:.0}% damage right now", much(data, id, 0) * q.sash * 100.0),
        "tightrope" => {
            let speed = (much(data, id, 0) * q.clean).min(much(data, id, 1)) * 100.0;
            if speed <= 0.0 { "Hit since you came in. It starts again".into() } else { format!("+{speed:.0}% attack speed until something hits you") }
        }
        "coffin_springs" => format!("{} of {} bounces in a row", r.flame.springs, much(data, id, 6) as u32),
        "letter_to_yourself" if q.found_letter => "You found it".into(),
        "letter_to_yourself" if q.letter.is_some() => "It lies in this room".into(),
        _ => return None,
    })
}

// --- Where they come from ------------------------------------------------------

/// Everything of a kind that could still be found.
fn left(sim: &Sim, kind: ItemKind) -> Vec<Card> {
    let (data, Some(r)) = (&sim.data, &sim.run) else { return vec![] };
    let main = r.quirks.main.as_ref().unwrap_or(&r.weapon);
    let Some(w) = data.weapons.get(main) else { return vec![] };
    let fits = |id: &str, d: &ItemDef| {
        d.kind == kind
            && !d.boss
            && !r.item(id)
            && !r.quirks.gone.iter().any(|g| g == id)
            && !d.waits
            && !d.not.iter().any(|w| w == main)
            && (d.weapon.is_empty() || d.weapon == *main)
            && (!d.loads || w.magazine > 0)
            && (!d.fighting || w.second.is_some())
            && (id != "understudy" || data.weapons.len() > 1)
            && (id != "rewound" || r.quirks.past.len() >= 2)
            // Only if something lies somewhere that you can use.
            && (id != "letter_to_yourself" || sim.grave.as_ref().is_some_and(|g| !matches!(g.card.what, Thing::Part(_)) || g.weapon == *main))
    };
    data.items.iter().filter(|(id, d)| fits(id, d)).map(|(id, _)| Card { what: Thing::Item(id.clone()), rank: rank(kind), price: 0 }).collect()
}
fn rank(kind: ItemKind) -> usize {
    match kind {
        ItemKind::Item => 0,
        ItemKind::Relic => 1,
        ItemKind::Single => 2,
        ItemKind::Gear => 1,
    }
}
fn any(sim: &mut Sim, mut all: Vec<Card>) -> Option<Card> {
    (!all.is_empty()).then(|| all.swap_remove(sim.rng.next_u32() as usize % all.len()))
}

/// One item for between the level-ups. Something to drink and another hook are items like the others.
pub fn any_item(sim: &mut Sim) -> Option<Card> {
    let mut all = left(sim, ItemKind::Item);
    let r = sim.run.as_ref()?;
    if r.health < r.most_health * 0.75 {
        all.push(Card { what: Thing::Drink, rank: 0, price: 0 });
    }
    if r.hooks < sim.data.run.teeth.hooks {
        all.push(Card { what: Thing::Hook, rank: 0, price: 0 });
    }
    any(sim, all)
}
/// One for the counter of the stall.
pub(crate) fn for_sale(sim: &mut Sim) -> Option<Card> {
    let all = left(sim, ItemKind::Item);
    any(sim, all)
}

/// Whether something rare lies behind the door you took.
pub(crate) fn behind(sim: &mut Sim, door: DoorKind) {
    if matches!(door, DoorKind::Onward | DoorKind::Shop | DoorKind::Home | DoorKind::Ash) {
        return;
    }
    let d = sim.data.run.items.clone();
    if let Some(r) = &mut sim.run {
        r.quirks.past.push(door);
    }
    let had = sim.run.as_ref().is_some_and(|r| r.items.iter().any(|i| sim.data.items.get(i).is_some_and(|d| d.kind == ItemKind::Single)));
    let single = matches!(door, DoorKind::Double | DoorKind::Small | DoorKind::Cursed | DoorKind::Question) && !had && sim.rng.unit() < d.single;
    if !single && sim.rng.unit() >= d.relic {
        return;
    }
    let all = left(sim, if single { ItemKind::Single } else { ItemKind::Relic });
    if let Some(card) = any(sim, all)
        && let Some(r) = &mut sim.run
    {
        // Whoever guards that room has it.
        r.waits.as_mut().map_or_else(|| r.gifts.push_back(Gift::Found(card.clone())), |w| w.pays.push(Gift::Found(card.clone())));
    }
}

/// What a door you took once gives you when it opens again.
fn again(r: &mut Run, data: &Data, door: DoorKind) -> u32 {
    let vault = data.run.teeth.vault;
    match door {
        DoorKind::Part => r.gifts.push_back(Gift::Part),
        DoorKind::Mask => r.gifts.push_back(Gift::Mask),
        DoorKind::Double => r.gifts.extend([Gift::Part, Gift::Mask]),
        DoorKind::Cursed | DoorKind::Small | DoorKind::Question => r.gifts.push_back(Gift::Royal),
        DoorKind::Vault => return vault,
        DoorKind::Wax => gifts::taller(r, data),
        DoorKind::Onward | DoorKind::Shop | DoorKind::Home | DoorKind::Ash => {}
    }
    0
}

/// You have it from now on.
pub(crate) fn take(sim: &mut Sim, id: &str) {
    let data = sim.data.clone();
    let Some(r) = sim.run.as_mut().filter(|r| data.items.contains_key(id) && !r.item(id)) else { return };
    // Two pieces that never go together: the one you put on sends the other away.
    let other = match id {
        "bone_stilts" => Some("greased_soles"),
        "greased_soles" => Some("bone_stilts"),
        _ => None,
    };
    if let Some(other) = other {
        r.items.retain(|i| i != other);
    }
    r.items.push(id.into());
    match id {
        "church_key" => r.quirks.key_act = None,
        "rewound" => {
            let n = r.quirks.past.len().saturating_sub(much(&data, id, 0) as usize);
            let teeth: u32 = r.quirks.past.clone()[n..].iter().map(|d| again(r, &data, *d)).sum();
            if teeth > 0 {
                gifts::take_teeth(sim, teeth);
            }
        }
        "understudy" => {
            let all: Vec<&String> = data.weapons.keys().filter(|w| **w != r.weapon).collect();
            if !all.is_empty() {
                r.quirks.main = Some(r.weapon.clone());
                let w = all[sim.rng.next_u32() as usize % all.len()];
                sim.bag.retain(|a| a.weapon != *w);
                sim.bag.push(Arms::new(w, &data));
            }
        }
        "letter_to_yourself" => lay_letter(sim),
        "ballast" => {
            let k = much(&data, id, 0);
            (r.most_health, r.health) = (r.most_health * k, r.health * k);
            refresh(sim);
        }
        _ => {}
    }
}

/// Without it again, for trying things out.
pub(crate) fn drop(sim: &mut Sim, id: &str) {
    if id == "understudy" {
        to_main(sim);
    }
    let Some(r) = &mut sim.run else { return };
    r.items.retain(|i| i != id);
    match id {
        "ballast" => {
            r.most_health /= much(&sim.data, id, 0).max(0.1);
            r.health = r.health.min(r.most_health);
        }
        "understudy" if r.quirks.main.take().is_some() && !r.practice => sim.bag.clear(),
        "wedding_rings" => r.quirks.pair = None,
        "letter_to_yourself" => r.quirks.letter = None,
        "third_arm" => {
            let most = sim.data.run.parts.most;
            r.parts.truncate(most);
            let keep = r.parts.clone();
            r.spots.retain(|id, _| keep.contains(id));
        }
        _ => {}
    }
}

/// The weapon you started with goes back into your hand. Parts and the smith are only about that one.
pub(crate) fn to_main(sim: &mut Sim) {
    let main = sim.run.as_ref().filter(|r| !r.practice).and_then(|r| r.quirks.main.clone());
    if let Some(w) = main.filter(|w| *w != sim.arms.weapon) {
        sim.hold(&w);
    }
}

// --- Rooms ---------------------------------------------------------------------

/// You came into a room.
pub(crate) fn enter(sim: &mut Sim) {
    crate::glide::enter(sim);
    let Some(r) = &mut sim.run else { return };
    let fight = r.place().kind != Stop::Calm;
    let q = &mut r.quirks;
    (q.stub, q.stubbed, q.pair, q.letter, q.crow, q.close_row, q.clean) = (0.0, false, None, None, 0.0, 0, 0.0);
    (q.sways, q.blood, q.corked) = (false, 0, false);
    if fight {
        q.sways = std::mem::take(&mut q.cake);
    }
    lay_letter(sim);
}

/// Your letter is in the room you died in. If you won't come there any more, it's by the next way out.
fn lay_letter(sim: &mut Sim) {
    let (Some(g), Some(r)) = (&sim.grave, &sim.run) else { return };
    if !r.item("letter_to_yourself") || r.quirks.found_letter || r.place().kind != Stop::Room {
        return;
    }
    let at = if g.map == sim.map {
        Some(g.at)
    } else if r.plan[r.room as usize..].iter().all(|p| p.map != g.map) {
        sim.map_def().room.as_ref().and_then(|room| room.exit.first()).map(|x| {
            // A few steps in front of it, not inside.
            let to = flat(sim.map_def().spawn.at - x.at).normalize_or_zero();
            x.at + to * 4.0
        })
    } else {
        None
    };
    let at = at.map(|a| {
        let from = a + Vec3::Y * 1.2;
        let (down, _) = sim.solid.ray(from, Vec3::NEG_Y, 30.0);
        from - Vec3::Y * down
    });
    if let Some(r) = &mut sim.run {
        r.quirks.letter = at;
    }
}

/// Everything half off, once.
pub(crate) fn cheaper(r: &mut Run, data: &Data) -> f32 {
    if !r.item("rum_cake") {
        return 1.0;
    }
    r.quirks.gone.push("rum_cake".into());
    r.items.retain(|i| i != "rum_cake");
    r.quirks.cake = true;
    much(data, "rum_cake", 0)
}

/// Who comes out instead, with Stage Fright.
pub(crate) fn instead(sim: &mut Sim, kind: String) -> String {
    let data = sim.data.clone();
    let Some(r) = sim.run.as_mut().filter(|r| r.item("stage_fright")) else { return kind };
    let special = |k: &str| data.enemies[k].special;
    if special(&kind) {
        let waves = data.maps[&sim.map].room.iter().flat_map(|r| &r.wave).flat_map(|w| w.who.keys());
        return waves.into_iter().find(|k| !special(k)).cloned().unwrap_or(kind);
    }
    r.quirks.tenth += 1;
    if r.quirks.tenth < much(&data, "stage_fright", 0) as u32 {
        return kind;
    }
    r.quirks.tenth = 0;
    let all: Vec<&String> = data.enemies.iter().filter(|e| e.1.special).map(|e| e.0).collect();
    if all.is_empty() { kind } else { all[sim.rng.next_u32() as usize % all.len()].clone() }
}

// --- Fighting ------------------------------------------------------------------

/// What they do to a hit, before anything that masks do. The bool says it's surely critical.
pub(crate) fn worth(data: &Data, r: &mut Run, second: bool) -> (f32, bool) {
    let mut k = 1.0;
    k *= crate::candle::strong(data, Some(r));
    if r.item("lead_sash") {
        k *= 1.0 + much(data, "lead_sash", 0) * r.quirks.sash;
    }
    if r.item("crown_of_teeth") {
        k *= 1.0 + (much(data, "crown_of_teeth", 0) * r.teeth as f32).min(much(data, "crown_of_teeth", 1));
    }
    if r.flame.burning && r.stitched("hot_hand") {
        k *= 1.0 + stitch_much(data, "lantern", "hot_hand");
    }
    let crit = !second && std::mem::take(&mut r.quirks.button) && r.item("loose_button");
    (k, crit)
}

/// How long you wait after a second attack, with the Spare Spring.
pub(crate) fn wait(sim: &mut Sim, normal: f32) -> f32 {
    let data = sim.data.clone();
    let Some(r) = sim.run.as_mut().filter(|r| r.item("spare_spring")) else { return normal };
    if std::mem::take(&mut r.quirks.spring) { normal.min(much(&data, "spare_spring", 0)) } else { normal }
}

/// How long a second attack takes to come back. For weapons that don't reload, the Beggar makes it shorter.
pub(crate) fn second_time(sim: &Sim, normal: f32) -> f32 {
    let Some(r) = &sim.run else { return normal };
    if r.gear.reloads() { normal } else { normal / (1.0 + r.power("beggar")) }
}

/// A hit landed with the weapon. For weapons that don't reload, a row of them grows the Beggar.
pub(crate) fn close_hit(sim: &mut Sim) {
    let data = sim.data.clone();
    let Some(r) = &mut sim.run else { return };
    if r.gear.reloads() || r.mask("beggar").is_none() {
        return;
    }
    let Some(close) = data.masks.get("beggar").and_then(|m| m.close.as_ref()) else { return };
    r.quirks.close_row += 1;
    if r.quirks.close_row < close.row.max(1) {
        return;
    }
    r.quirks.close_row = 0;
    let by = close.by.clone();
    crate::gifts::grow(sim, &by, 1.0);
}

/// A second attack was started.
pub(crate) fn used_second(sim: &mut Sim) {
    let data = sim.data.clone();
    let air = !sim.player.on_ground;
    let Some(r) = &mut sim.run else { return };
    r.quirks.button = true;
    if air && r.item("dancing_shoe") && !std::mem::replace(&mut r.quirks.danced, true) {
        r.quirks.held_up = much(&data, "dancing_shoe", 0);
        sim.player.slamming = false;
    }
}

/// An attack of yours hit somebody.
pub(crate) fn landed(sim: &mut Sim) {
    let data = sim.data.clone();
    if let Some(r) = &mut sim.run {
        r.quirks.danced = false;
    }
    let beat = HZ as f32 * 60.0 / much(&data, "marching_drum", 4).max(20.0);
    let off = (sim.tick.saturating_sub(sim.beat) as f32).rem_euclid(beat);
    let me = sim.player.pos;
    let Some(r) = sim.run.as_mut().filter(|r| r.item("marching_drum")) else { return };
    if off.min(beat - off) > much(&data, "marching_drum", 1) * HZ as f32 {
        return;
    }
    r.quirks.drum += 1;
    let (count, of) = (r.quirks.drum, much(&data, "marching_drum", 0) as u32);
    sim.events.push(Event::Drum { count, of });
    if count < of {
        return;
    }
    r.quirks.drum = 0;
    let (wide, hard) = (much(&data, "marching_drum", 2), much(&data, "marching_drum", 3));
    for e in sim.enemies.iter_mut().filter(|e| e.alive() && !e.grabbed && e.pos.distance(me) < wide) {
        let away = flat(e.pos - me).normalize_or(Vec3::X);
        e.vel = (away * hard + Vec3::Y * 5.0) / data.enemies[&e.kind].weight;
        e.on_ground = false;
        e.fling();
    }
}

/// Before you move: what pulls you down less. Gives true if a jump should take you along with somebody.
pub(crate) fn before(sim: &mut Sim, input: &Input, pressed: u8, m: &mut crate::data::Movement) -> bool {
    let data = sim.data.clone();
    let p = &mut sim.player;
    let Some(r) = &mut sim.run else {
        p.strings = false;
        return false;
    };
    p.strings = r.item("cut_strings");
    p.hands = r.part("handstand");
    let q = &mut r.quirks;
    q.danced &= !p.on_ground;
    q.held_up = if p.on_ground { 0.0 } else { (q.held_up - DT).max(0.0) };
    if q.held_up > 0.0 && !p.slamming {
        p.vel.y = p.vel.y.max(0.0);
        m.air.gravity = 0.0;
    }
    let jump = pressed & Input::JUMP != 0;
    let along = jump && q.flew.0 < much(&data, "rope_belt", 0) && r.item("rope_belt");
    if !p.on_ground && !p.slamming && p.vel.y < 0.0 && input.has(Input::JUMP) && r.item("paper_umbrella") && !r.item("flayed_kite") {
        m.air.gravity *= much(&data, "paper_umbrella", 0);
        p.vel.y = p.vel.y.max(-much(&data, "paper_umbrella", 1));
    }
    along
}

/// After you jumped: off you go, behind the one you threw.
pub(crate) fn fly_along(sim: &mut Sim) {
    let data = sim.data.clone();
    let Some(r) = &mut sim.run else { return };
    let vel = flat(std::mem::replace(&mut r.quirks.flew, (9.0, Vec3::ZERO)).1);
    let p = &mut sim.player;
    let speed = (vel.length() * much(&data, "rope_belt", 1)).max(p.speed());
    let go = vel.normalize_or(p.look()) * speed;
    p.vel = Vec3::new(go.x, p.vel.y.max(much(&data, "rope_belt", 2)), go.z);
    (p.on_ground, p.sliding, p.slamming) = (false, false, false);
    sim.events.push(Event::Along);
}

/// Everything else they notice after a step. `kills` has who died and where.
pub(crate) fn notice(sim: &mut Sim, kills: &[(u32, Vec3)]) {
    let data = sim.data.clone();
    let Some(r) = &mut sim.run else { return };
    r.quirks.flew.0 = (r.quirks.flew.0 + DT).min(9.0);
    // Who flies because of your second attack.
    let flew = sim.events.iter().rev().find_map(|e| match e {
        Event::Threw { enemy } | Event::Met { enemy, .. } | Event::Hit { enemy, .. } => sim.enemies.iter().find(|x| x.id == *enemy && x.second && x.thrown && x.since_ram > 0.2 && x.vel.length() > 6.0),
        _ => None,
    });
    if let Some(e) = flew.filter(|_| sim.arms.since_second < 6.0 && sim.arms.holding.is_none()) {
        r.quirks.flew = (0.0, e.vel);
    }
    if r.items.is_empty() {
        r.quirks.kills += kills.len() as u32;
        return;
    }

    if r.item("spare_spring") && sim.arms.since_second > much(&data, "spare_spring", 1) && sim.arms.holding.is_none() {
        r.quirks.spring = true;
    }
    if r.item("lead_sash") {
        let over = sim.player.speed() - r.legs.run.speed;
        let by = if over > 0.5 { -over * DT / much(&data, "lead_sash", 1).max(1.0) } else { DT / much(&data, "lead_sash", 2).max(0.1) };
        r.quirks.sash = (r.quirks.sash + by).clamp(0.0, 1.0);
    }
    let by_second = kills.iter().any(|k| sim.enemies.iter().any(|e| e.id == k.0 && e.second));
    if by_second && r.item("good_hand") {
        (sim.arms.cooldown, sim.arms.again) = (0.0, 0.0);
        sim.events.push(Event::Again);
    }

    let (bang, kneel) = (r.item("firecracker_string"), r.item("drowned_rosary"));
    let mut bangs = vec![];
    let mut knees = false;
    for (_, at) in kills {
        r.quirks.kills += 1;
        let every = |id: &str| r.quirks.kills % (much(&data, id, 0) as u32).max(1) == 0;
        if bang && every("firecracker_string") {
            bangs.push(*at);
        }
        knees |= kneel && every("drowned_rosary");
    }
    if knees {
        let long = much(&data, "drowned_rosary", 1);
        for e in sim.enemies.iter_mut().filter(|e| e.alive() && !e.grabbed) {
            e.act = crate::enemy::Act::Rest(long);
            e.kneel = long;
        }
        sim.events.push(Event::Kneel);
    }
    let r = sim.run.as_mut().unwrap();
    if r.item("loose_tooth") {
        let mut fell = vec![];
        for e in sim.enemies.iter_mut().filter(|e| e.into_wall && !e.toothless) {
            e.toothless = true;
            fell.push(e.middle(&data.enemies[&e.kind]));
        }
        for at in fell {
            let (s, c) = libm::sincosf(sim.rng.range(0.0, std::f32::consts::TAU));
            sim.teeth.push(Tooth { at, vel: Vec3::new(s * 2.0, 5.0, c * 2.0), age: 0.0, coming: false });
        }
    }
    if r.item("cork") {
        r.quirks.blood += kills.len() as u32;
        if !r.quirks.corked && r.health < r.most_health * much(&data, "cork", 0) && r.quirks.blood > 3 && r.health > 0.0 {
            r.quirks.corked = true;
            let by = (r.quirks.blood as f32 * much(&data, "cork", 1)).min(much(&data, "cork", 2));
            r.heal(by);
            sim.events.push(Event::Uncorked { by });
        }
    }
    rings(sim);
    crow(sim, &data);
    letter(sim);
    for at in bangs {
        blast(sim, at, much(&data, "firecracker_string", 1), much(&data, "firecracker_string", 2));
    }
}

/// Two at a time, until one of them is dead.
fn rings(sim: &mut Sim) {
    let Some(r) = sim.run.as_mut().filter(|r| r.item("wedding_rings")) else { return };
    let there = |id: u32| sim.enemies.iter().any(|e| e.id == id && e.alive());
    if r.quirks.pair.is_some_and(|(a, b)| there(a) && there(b)) {
        return;
    }
    let all: Vec<_> = sim.enemies.iter().filter(|e| e.alive()).collect();
    let mut best: Option<(f32, (u32, u32))> = None;
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            let d = a.pos.distance_squared(b.pos);
            if best.is_none_or(|x| d < x.0) {
                best = Some((d, (a.id, b.id)));
            }
        }
    }
    r.quirks.pair = best.map(|b| b.1);
}

/// Who else feels a wound of this one.
pub(crate) fn shares(sim: &Sim, id: u32) -> Option<u32> {
    let q = &sim.run.as_ref()?.quirks;
    let (a, b) = q.pair.filter(|_| !q.sharing)?;
    if id == a { Some(b) } else if id == b { Some(a) } else { None }
}

fn crow(sim: &mut Sim, data: &Data) {
    let Some(r) = sim.run.as_mut().filter(|r| r.item("rooster") && r.phase == Phase::Fight) else { return };
    let last = data.maps[&sim.map].room.as_ref().is_some_and(|room| r.wave_done(room.wave.len()));
    let alive: Vec<_> = sim.enemies.iter().filter(|e| e.alive()).collect();
    if !last || alive.is_empty() || alive.len() > much(data, "rooster", 0) as usize {
        return;
    }
    r.quirks.crow -= DT;
    if r.quirks.crow > 0.0 {
        return;
    }
    r.quirks.crow = much(data, "rooster", 1);
    let me = sim.player.pos;
    let far = alive.iter().max_by(|a, b| a.pos.distance(me).total_cmp(&b.pos.distance(me))).unwrap();
    let at = far.pos + Vec3::Y * data.enemies[&far.kind].height;
    sim.events.push(Event::Crow { enemy: far.id, at });
}

fn letter(sim: &mut Sim) {
    let Some(at) = sim.run.as_ref().and_then(|r| r.quirks.letter) else { return };
    if flat(sim.player.pos - at).length() > 1.7 || (sim.player.pos.y - at.y).abs() > 2.2 {
        return;
    }
    let data = sim.data.clone();
    let Some(card) = sim.grave.take().map(|g| g.card) else { return };
    let Some(r) = &mut sim.run else { return };
    (r.quirks.letter, r.quirks.found_letter) = (None, true);
    if let Thing::Stat(s) = card.what {
        crate::run::raise(r, &data, s, card.rank.min(2));
    }
    r.taken.push(card.clone());
    gifts::give(sim, &card.what);
    sim.events.push(Event::Letter { card });
    refresh(sim);
}

/// What stays behind when you die: one of the things you had on you.
pub fn grave(sim: &Sim) -> Option<Grave> {
    let r = sim.run.as_ref().filter(|r| !r.practice)?;
    let mut all: Vec<Card> = r.taken.iter().filter(|c| matches!(c.what, Thing::Stat(_))).cloned().collect();
    let card = |what: Thing| Card { what, rank: 0, price: 0 };
    let main = r.quirks.main.as_ref().unwrap_or(&r.weapon);
    for p in r.parts.iter().chain(&r.sack) {
        let rank = sim.data.parts.get(main).and_then(|a| a.get(p)).map_or(0, |p| p.rank);
        all.push(Card { what: Thing::Part(p.clone()), rank, price: 0 });
    }
    all.extend(r.masks.iter().map(|m| card(Thing::Mask(m.id.clone()))));
    all.extend(r.items.iter().filter(|i| sim.data.items.get(*i).is_some_and(|d| d.kind == ItemKind::Item)).map(|i| card(Thing::Item(i.clone()))));
    if all.is_empty() {
        return None;
    }
    let i = sim.rng.clone().next_u32() as usize % all.len();
    Some(Grave { map: sim.map.clone(), at: sim.player.pos, weapon: main.clone(), card: all.swap_remove(i) })
}

/// The card on its own, for something you found.
pub(crate) fn found(card: Card) -> (Ask, Vec<Card>) {
    (Ask::Found, vec![card])
}
