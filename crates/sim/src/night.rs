//! The way through a night: which room comes next, when a boss is due, what makes a night harder, and the ash after the King.

use crate::DT;
use crate::data::{Data, DoorKind, Enemy as Def, Stat, StepDef};
use crate::run::{Place, Run, Stop};
use crate::world::{Event, Sim};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// What was chosen before a run.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Night {
    /// 0 is a normal one, 1 the long one, 2 the longest.
    #[serde(default)]
    pub long: usize,
    /// Handicaps, by the names in `data/night.toml`.
    #[serde(default)]
    pub with: BTreeSet<String>,
    /// Bosses you know well, by the name of their place. They know one more trick.
    #[serde(default)]
    pub knows: BTreeSet<String>,
    /// The same number gives the same night.
    #[serde(default)]
    pub seed: Option<u64>,
}

impl Night {
    /// Says which of its handicaps don't exist, instead of leaving them out quietly.
    pub fn known(&self, data: &Data) -> Result<(), String> {
        let not: Vec<&str> = self.with.iter().filter(|w| data.night.step(w).is_none()).map(|w| w.as_str()).collect();
        if self.long > 2 {
            return Err("a night is 0, 1 or 2 long".into());
        }
        if not.is_empty() {
            return Ok(());
        }
        let all: Vec<&str> = data.night.arm.iter().flat_map(|a| &a.step).map(|s| s.id.as_str()).collect();
        Err(format!("no handicap {}. There are {}", not.join(", "), all.join(", ")))
    }
    pub fn has(&self, id: &str) -> bool {
        self.with.contains(id)
    }
    /// Only what there is.
    pub fn clean(&self, data: &Data) -> Night {
        let mut n = self.clone();
        n.long = n.long.min(2);
        n.with.retain(|w| data.night.step(w).is_some());
        n
    }
    /// A number of a handicap, if it is switched on.
    pub fn much(&self, data: &Data, id: &str) -> Option<f32> {
        let s: &StepDef = data.night.step(id).filter(|_| self.has(id))?;
        Some(s.much.first().copied().unwrap_or(1.0))
    }
}

/// The night of a day, the same for everybody: which one, and with which weapon. `day` counts days from any fixed one.
pub fn daily(data: &Data, day: u64) -> (Night, String) {
    let mut rng = crate::Rng::new(day.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x7e55_a1da);
    let weapons: Vec<&String> = data.weapons.keys().collect();
    let weapon = weapons[rng.next_u32() as usize % weapons.len()].clone();
    let mut steps: Vec<&StepDef> = data.night.arm.iter().flat_map(|a| &a.step).collect();
    let mut with = BTreeSet::new();
    // One to three handicaps, whatever you have unlocked.
    for _ in 0..1 + rng.next_u32() % 3 {
        if !steps.is_empty() {
            with.insert(steps.swap_remove(rng.next_u32() as usize % steps.len()).id.clone());
        }
    }
    (Night { with, seed: Some(rng.next_u32() as u64 | (day << 32)), ..Default::default() }, weapon)
}

impl Run {
    /// Minutes of this night until the boss of an act is due.
    pub fn due(&self, data: &Data, act: usize) -> f32 {
        let acts = &data.run.act;
        acts[act.min(acts.len() - 1)].until * data.night.minutes[self.night.long] / data.night.minutes[0]
    }
    /// Whoever waits at the end of the act you're in, by the name of the map. Nobody if that is behind you, or in the ash.
    pub fn waits_next<'a>(&self, data: &'a Data) -> Option<&'a str> {
        let place = self.place();
        let seen = self.plan[..=(self.room as usize).min(self.plan.len() - 1)].iter().any(|p| p.act == place.act && p.kind == Stop::Boss);
        if self.ash > 0 || seen { None } else { data.run.act[place.act].boss.first().map(|m| m.as_str()) }
    }
    /// The boss right behind these doors, by its map.
    pub fn boss_next(&self) -> Option<&str> {
        self.plan.get(self.room as usize + 1).filter(|p| p.kind == Stop::Boss).map(|p| p.map.as_str())
    }
    /// How many times more health everybody has here, and how much harder they hit.
    pub fn tough(&self, data: &Data) -> f32 {
        let act = &data.run.act[self.place().act];
        (1.0 + data.run.room.tougher * self.fights as f32) * act.tougher * data.night.tougher[self.night.long] * data.night.ash.tougher.powi(self.ash as i32)
    }
    pub fn hard(&self, data: &Data) -> f32 {
        let act = &data.run.act[self.place().act];
        (1.0 + data.run.room.harder * self.fights as f32) * act.harder * data.night.harder[self.night.long] * data.night.ash.harder.powi(self.ash as i32)
    }
    /// How many times more people come.
    pub fn people(&self, data: &Data) -> f32 {
        let place = self.place();
        let fuller = self.night.much(data, "fuller").filter(|_| place.act > 0).unwrap_or(1.0);
        data.run.room.crowd(self.fights) * data.run.act[place.act].people * fuller * self.fuller * (1.0 + self.get(Stat::Difficulty))
    }
    /// How many times faster the candle burns because of where you are.
    pub fn draught(&self, data: &Data) -> f32 {
        let c = &data.run.candle;
        (1.0 + c.faster * self.fights as f32).min(c.faster_most) * if self.ash > 0 { data.night.ash.candle } else { 1.0 }
    }
    /// How many times more teeth are worth.
    pub fn pays(&self, data: &Data) -> f32 {
        data.night.ash.pays.powi(self.ash as i32)
    }
    /// What they wear: nothing special, or something more for every act.
    pub fn dressed(&self) -> u32 {
        (self.place().act as u32 + self.night.has("dressed") as u32 + (self.ash > 0) as u32).min(2)
    }
    /// The King is dead, in this room or in one before it.
    pub fn king_fell(&self, data: &Data) -> bool {
        self.ash > 0 || self.past_the_king(data)
    }
    /// The King is dead.
    pub fn past_the_king(&self, data: &Data) -> bool {
        self.beat && self.place().act + 1 >= data.run.act.len()
    }
}

/// Counts the big clock. It stands still where nobody fights, and once everybody in a room is dead.
pub(crate) fn clock(r: &mut Run) {
    if r.place().kind != Stop::Calm && r.phase != crate::run::Phase::Clear {
        r.time += DT;
    }
}

/// Decides what comes after the place you're in, if that isn't known yet.
pub(crate) fn grow(sim: &mut Sim) {
    let data = sim.data.clone();
    let Some(r) = &sim.run else { return };
    if r.room as usize + 1 < r.plan.len() {
        return;
    }
    let minutes = r.time / 60.0;
    let Some(next) = after(sim, &data, minutes) else { return };
    if let Some(r) = &mut sim.run {
        r.plan.push(next);
    }
}

/// The place after the last one on the plan, if you get there at this minute.
fn after(sim: &mut Sim, data: &Data, minutes: f32) -> Option<Place> {
    let r = sim.run.as_ref()?;
    let acts = &data.run.act;
    let here = r.plan.last()?.clone();
    let last = acts.len() - 1;
    let ash = r.ash > 0 || here.act == last && here.kind == Stop::Boss;
    if ash {
        // How far into the ash the next one is.
        let n = r.plan.iter().rev().take_while(|p| p.ash).count() as u32 + 1;
        let every = data.night.ash.bosses;
        // Two bosses in a row.
        let boss = n >= every && (n % every == 0 || n % every == 1 && n > every);
        let map = if boss { any_boss(sim, data, None)? } else { any_room(sim, data, None)? };
        return Some(Place { map, act: last, kind: if boss { Stop::Boss } else { Stop::Room }, ash: true });
    }
    let act = &acts[here.act];
    let room = |sim: &mut Sim, act: usize| Some(Place { map: any_room(sim, data, Some(act))?, act, kind: Stop::Room, ash: false });
    match here.kind {
        Stop::Room if minutes + data.night.ahead >= r.due(data, here.act) => Some(Place { map: any_boss(sim, data, Some(here.act))?, act: here.act, kind: Stop::Boss, ash: false }),
        Stop::Room => room(sim, here.act),
        Stop::Boss => {
            let had = r.plan.iter().filter(|p| p.act == here.act && p.kind == Stop::Boss).count();
            if r.night.has("two") && here.act + 2 == acts.len() && had < 2 {
                return Some(Place { map: any_boss(sim, data, None)?, act: here.act, kind: Stop::Boss, ash: false });
            }
            if act.after.is_empty() { room(sim, here.act + 1) } else { Some(Place { map: act.after.clone(), act: here.act, kind: Stop::Calm, ash: false }) }
        }
        // A quiet place in the middle of an act leads on in it. After its boss it leads to the next one.
        Stop::Calm => {
            let over = r.plan.iter().any(|p| p.act == here.act && p.kind == Stop::Boss);
            room(sim, if over { (here.act + 1).min(last) } else { here.act })
        }
    }
}

/// A room of an act, or of any. All of them come once before one comes again, and never the same twice in a row.
fn any_room(sim: &mut Sim, data: &Data, act: Option<usize>) -> Option<String> {
    let all: Vec<&String> = match act {
        Some(a) => data.run.act[a].rooms.iter().collect(),
        None => data.run.act.iter().flat_map(|a| &a.rooms).collect(),
    };
    let r = sim.run.as_mut()?;
    let last = r.plan.iter().rev().find(|p| p.kind != Stop::Calm).map(|p| p.map.clone());
    let fresh = |r: &Run| -> Vec<String> { all.iter().filter(|m| !r.seen.contains(**m)).map(|m| m.to_string()).collect() };
    let mut left = fresh(r);
    if left.is_empty() {
        r.seen.retain(|m| !all.contains(&m));
        left = fresh(r);
    }
    if left.len() > 1 {
        left.retain(|m| Some(m) != last.as_ref());
    }
    let map = left.swap_remove(sim.rng.next_u32() as usize % left.len());
    sim.run.as_mut()?.seen.insert(map.clone());
    Some(map)
}

/// Somebody you haven't met tonight, if there is anyone. Without an act anybody but the King.
fn any_boss(sim: &mut Sim, data: &Data, act: Option<usize>) -> Option<String> {
    let all: Vec<&String> = match act {
        Some(a) => data.run.act[a].boss.iter().collect(),
        None => data.run.act[..(data.run.act.len() - 1).max(1)].iter().flat_map(|a| &a.boss).collect(),
    };
    let r = sim.run.as_ref()?;
    let met = |m: &String| r.plan.iter().rev().take(12).any(|p| p.map == *m);
    let last = r.plan.last().map(|p| &p.map);
    let new: Vec<&String> = all.iter().copied().filter(|m| !met(m)).collect();
    let other: Vec<&String> = all.iter().copied().filter(|m| Some(*m) != last).collect();
    let from = if !new.is_empty() { new } else if !other.is_empty() { other } else { all };
    Some(from[sim.rng.next_u32() as usize % from.len()].clone())
}

/// Makes the way at least this long, for testing: as if every room took this many minutes.
pub(crate) fn stretch(sim: &mut Sim, rooms: usize) {
    const EACH: f32 = 1.3;
    let data = sim.data.clone();
    while sim.run.as_ref().is_some_and(|r| r.plan.len() <= rooms) {
        let r = sim.run.as_ref().unwrap();
        let fights = r.plan.iter().filter(|p| p.kind != Stop::Calm).count() as f32;
        let Some(next) = after(sim, &data, fights * EACH) else { return };
        sim.run.as_mut().unwrap().plan.push(next);
    }
    let Some(r) = &mut sim.run else { return };
    let fights = r.plan[..rooms].iter().filter(|p| p.kind != Stop::Calm).count() as f32;
    r.time = r.time.max(fights * EACH * 60.0);
}

/// What the ways out lead to here, if that isn't a choice between rewards.
pub(crate) fn ways(r: &Run, data: &Data, exits: usize) -> Option<Vec<DoorKind>> {
    let shut = r.item("crown_of_teeth");
    let home = |mut all: Vec<DoorKind>| {
        // The last one goes home.
        if let Some(d) = all.last_mut().filter(|_| !shut && exits > 1) {
            *d = DoorKind::Home;
        }
        all
    };
    let place = r.place();
    if r.past_the_king(data) && !place.ash {
        let mut all = vec![DoorKind::Ash; exits];
        all[0] = DoorKind::Home;
        return Some(all);
    }
    let next = r.plan.get(r.room as usize + 1);
    match place.kind {
        Stop::Calm if next.is_some_and(|n| n.act > place.act) => Some(home(vec![DoorKind::Onward; exits])),
        Stop::Calm => Some(vec![DoorKind::Onward; exits]),
        _ => None,
    }
}

/// A way home is due in this room of the ash.
pub(crate) fn exit_here(r: &Run, data: &Data) -> bool {
    r.ash > 0 && r.ash % data.night.ash.exit == 0 && !r.item("crown_of_teeth")
}

/// You walked past a way home. Somebody among them now wears one of your masks.
pub(crate) fn refuse(sim: &mut Sim) {
    let Some(r) = &mut sim.run else { return };
    r.refused += 1;
    let left: Vec<String> = r.masks.iter().map(|m| m.id.clone()).filter(|m| !r.worn_by_all.contains(m)).collect();
    if left.is_empty() {
        return;
    }
    let mask = left[sim.rng.next_u32() as usize % left.len()].clone();
    if let Some(r) = &mut sim.run {
        r.worn_by_all.push(mask.clone());
    }
    sim.events.push(Event::Borrowed { mask });
}

/// Whether everybody else wears this mask of yours.
pub(crate) fn wears(sim: &Sim, mask: &str) -> bool {
    sim.run.as_ref().is_some_and(|r| r.worn_by_all.iter().any(|m| m == mask))
}

/// Among the normal ones come others who are only there in later acts.
pub(crate) fn instead(sim: &mut Sim, kind: String) -> String {
    let data = sim.data.clone();
    let Some(r) = &sim.run else { return kind };
    if data.enemies[&kind].special || r.item("stage_fright") {
        return kind;
    }
    let act = r.place().act;
    let mut who: Vec<(&String, f32)> = data.run.act[act].others.iter().map(|(k, c)| (k, *c)).collect();
    if act == 0 && r.night.has("early") {
        who = data.run.act.iter().flat_map(|a| &a.others).map(|(k, c)| (k, *c * 0.6)).collect();
    }
    let mut at = sim.rng.unit();
    for (k, c) in who {
        at -= c;
        if at < 0.0 {
            return k.clone();
        }
    }
    kind
}

/// What somebody wears tonight: 0 for nothing special, or one of the things in their file, counted from 1.
pub(crate) fn dress(sim: &mut Sim, def: &Def) -> u32 {
    // A room dipped in its act's layer wears that instead of the old costumes.
    if sim.layer().is_some() {
        return 0;
    }
    let share = sim.data.run.room.dressed;
    let most = sim.run.as_ref().map_or(0, Run::dressed).min(def.dress.len() as u32);
    if most == 0 || sim.rng.unit() >= share {
        return 0;
    }
    1 + sim.rng.next_u32() % most
}
