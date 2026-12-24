//! What you have won so far, which night is next, and what day it is. Kept in save/nights.json.
//! What is open and what you have earned isn't written down, it follows from what you have won.

use serde::{Deserialize, Serialize};
use sim::data::{Data, StepDef};
use sim::night::Night;
use sim::run::{End, Run, Stop};
use std::collections::BTreeMap;
use std::path::Path;

/// The daily night of one day. The first try counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Day {
    pub tries: u32,
    pub rooms: u32,
    pub seconds: u32,
    /// The King fell in it.
    pub king: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Nights {
    /// What you go into next.
    pub chosen: Night,
    /// Won: the normal one, the long one and the longest one.
    pub kings: [u32; 3],
    /// How often you won with each handicap, with each night that is put together already, and with each weapon.
    pub with: BTreeMap<String, u32>,
    pub ready: BTreeMap<String, u32>,
    /// The most steps you ever won with, and with each weapon.
    pub most: u32,
    pub weapons: BTreeMap<String, u32>,
    pub days: BTreeMap<i64, Day>,
    /// How often each boss fell, by the name of their place.
    pub bosses: BTreeMap<String, u32>,
    /// All the teeth you ever took home, and how many rooms you got into the ash.
    pub teeth: u64,
    pub ash: u32,
    /// What you wear, by where: hands, sleeves, weapon, candle, song.
    pub wears: BTreeMap<String, String>,
    /// Everything is open, to try things out.
    #[serde(skip)]
    pub all: bool,
}

/// Steps a night is harder than a normal one: one or two for its length, and one for each handicap.
pub fn steps(n: &Night) -> u32 {
    n.long as u32 + n.with.len() as u32
}
/// How many times more teeth you take home from it.
pub fn pays(n: &Night) -> f32 {
    1.0 + 0.1 * steps(n) as f32
}

impl Nights {
    pub fn load(root: &Path) -> Nights {
        let file = root.join("save/nights.json");
        let Ok(text) = std::fs::read_to_string(&file) else { return Nights::default() };
        serde_json::from_str(&text).unwrap_or_else(|e| {
            eprintln!("save/nights.json: {e}. Starting with an empty one");
            let _ = std::fs::rename(&file, root.join("save/nights.broken.json"));
            Nights::default()
        })
    }
    pub fn save(&self, root: &Path) {
        let _ = std::fs::create_dir_all(root.join("save"));
        if let Ok(t) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(root.join("save/nights.json"), t);
        }
    }

    /// Each length has to be won before the next one opens.
    pub fn long_open(&self, long: usize) -> bool {
        self.all || long == 0 || self.kings.get(long - 1).is_some_and(|w| *w > 0)
    }
    /// The handicaps come after the longest night.
    pub fn tree_open(&self) -> bool {
        self.all || self.kings[2] > 0
    }
    pub fn step_open(&self, data: &Data, id: &str) -> bool {
        let Some((arm, at)) = data.night.arm.iter().find_map(|a| Some((a, a.step.iter().position(|s| s.id == id)?))) else { return false };
        self.all || self.tree_open() && (at == 0 || self.with.contains_key(&arm.step[at - 1].id))
    }
    /// The night you go into, without anything that isn't open. Bosses you have beaten often enough know a trick more.
    pub fn next(&self, data: &Data) -> Night {
        let mut n = self.chosen.clean(data);
        while !self.long_open(n.long) {
            n.long -= 1;
        }
        let ready = data.night.ready.iter().any(|r| self.is_ready(&r.with, &n));
        if !ready || !self.tree_open() {
            n.with.retain(|w| self.step_open(data, w));
        }
        n.knows = self.bosses.iter().filter(|b| *b.1 >= data.night.learns).map(|b| b.0.clone()).collect();
        n.seed = None;
        n
    }
    pub fn is_ready(&self, with: &[String], n: &Night) -> bool {
        with.len() == n.with.len() && with.iter().all(|w| n.with.contains(w))
    }

    /// A run is over. Says what is open or yours now that wasn't before.
    pub fn over(&mut self, data: &Data, r: &Run, end: End, teeth: u32, day: Option<i64>) -> Vec<String> {
        let before = self.open(data);
        let king = r.king_fell(data);
        for (i, p) in r.plan.iter().enumerate().filter(|(_, p)| p.kind == Stop::Boss) {
            if i < r.room as usize || i == r.room as usize && r.beat {
                *self.bosses.entry(p.map.clone()).or_default() += 1;
            }
        }
        self.teeth += teeth as u64;
        self.ash = self.ash.max(r.ash);
        if king && end != End::Left {
            self.kings[r.night.long] += 1;
            for w in &r.night.with {
                *self.with.entry(w.clone()).or_default() += 1;
            }
            for t in data.night.ready.iter().filter(|t| t.with.iter().all(|w| r.night.with.contains(w))) {
                *self.ready.entry(t.id.clone()).or_default() += 1;
            }
            let n = steps(&r.night);
            self.most = self.most.max(n);
            let w = self.weapons.entry(r.weapon.clone()).or_default();
            *w = (*w).max(n);
        }
        if let Some(day) = day {
            let d = self.days.entry(day).or_default();
            d.tries += 1;
            if d.tries == 1 {
                (d.rooms, d.seconds, d.king) = (r.fights + 1, r.time as u32, king);
            }
        }
        self.open(data).into_iter().filter(|n| !before.contains(n)).collect()
    }

    /// Everything that is open or yours, by name.
    fn open(&self, data: &Data) -> Vec<String> {
        let mut out: Vec<String> = (1..3).filter(|i| self.long_open(*i)).map(|i| data.night.names[i].clone()).collect();
        if self.tree_open() {
            out.push("The handicaps".into());
        }
        let later = |a: &sim::data::ArmDef| a.step.iter().skip(1).filter(|s| self.step_open(data, &s.id)).map(|s: &StepDef| s.name.clone()).collect::<Vec<_>>();
        out.extend(data.night.arm.iter().flat_map(later));
        out
    }
    /// Seven days in a row from a Monday, all of them played.
    pub fn weeks(&self) -> u32 {
        self.days.keys().filter(|d| weekday(**d) == 0 && (0..7).all(|i| self.days.contains_key(&(**d + i)))).count() as u32
    }
}

/// Today, in days since 1 January 1970, by the clock on your wall.
pub fn today() -> i64 {
    #[repr(C)]
    struct Time {
        sec: i32,
        min: i32,
        hour: i32,
        day: i32,
        month: i32,
        year: i32,
        // Some systems keep more behind these. It is never copied, only read through a pointer.
        rest: [i32; 3],
    }
    unsafe extern "C" {
        #[cfg_attr(windows, link_name = "_localtime64")]
        fn localtime(at: *const i64) -> *const Time;
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    let t = unsafe { localtime(&now) };
    if t.is_null() {
        return now / 86400;
    }
    let t = unsafe { &*t };
    days(t.year as i64 + 1900, t.month as i64 + 1, t.day as i64)
}
/// Days since 1 January 1970.
fn days(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let of_era = y.rem_euclid(400);
    let of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    era * 146097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719468
}
/// Year, month and day again.
pub fn date(days: i64) -> (i64, usize, u32) {
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + (m <= 2) as i64, m as usize, (doy - (153 * mp + 2) / 5 + 1) as u32)
}
/// 0 is Monday.
pub fn weekday(days: i64) -> usize {
    (days + 3).rem_euclid(7) as usize
}
pub const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
/// Here it's always the same day.
pub const WEEK: [&str; 7] = ["M", "T", "W", "T", "F", "S", "S"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_and_back() {
        assert_eq!((days(1970, 1, 1), weekday(0)), (0, 3));
        assert_eq!((date(days(2026, 12, 24)), weekday(days(2026, 12, 24))), ((2026, 12, 24), 3));
        assert_eq!(date(days(2028, 2, 29)), (2028, 2, 29));
        assert!((today() - std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64 / 86400).abs() <= 1);
    }

    #[test]
    fn nights_open_one_after_the_other() {
        let data = Data::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))).unwrap();
        let mut n = Nights::default();
        assert!(!n.long_open(1) && !n.tree_open());
        n.chosen.long = 2;
        assert_eq!(n.next(&data).long, 0);
        n.kings = [1, 1, 0];
        assert_eq!(n.next(&data).long, 2);
        n.kings[2] = 1;
        n.chosen.with = ["fuller".to_string(), "early".into()].into();
        assert_eq!(n.next(&data).with.len(), 1);
        // One that is put together doesn't need its steps.
        n.chosen.with.insert("dressed".into());
        assert_eq!(n.next(&data).with.len(), 3);
        n.bosses.insert("the_stand".into(), 3);
        assert!(n.next(&data).knows.contains("the_stand"));
        for d in 0..7 {
            n.days.insert(days(2026, 12, 21) + d, Day::default());
        }
        assert_eq!(n.weeks(), 1);
    }
}
