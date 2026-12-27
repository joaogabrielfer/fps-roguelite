//! The debug console: type what you want to happen. It suggests words while you type and remembers what you typed.
//! Everything it can do is in WORDS, and docs/CONSOLE.md is the manual. What it does to the game goes through `Command`,
//! so recordings still work.

use crate::feel::Feel;
use crate::gfx::{Rgb, rect};
use crate::hud::{Hud, INK, PAPER};
use crate::print::Face;
use raylib::ffi;
use sim::data::DoorKind;
use sim::gifts::{self, Thing};
use sim::run::Card;
use sim::{Command, Sim};
use std::collections::BTreeMap;
use toml::{Table, Value};

/// What can stand after a command.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Arg {
    Command,
    Thing,
    /// Something you have on.
    Have,
    Rank,
    Mask,
    Second,
    Weapon,
    Enemy,
    Door,
    Offer,
    Sky,
    Place,
    Effect,
    /// A version of the effect before it.
    Version,
    /// A number in data/, like run.candle.kill.
    Path,
    /// What it is now.
    Now,
    OnOff,
    Shelf,
    /// These are good ones to try.
    Number(&'static [&'static str]),
}

pub struct Word {
    pub name: &'static str,
    args: &'static [Arg],
    /// Arguments you have to give.
    least: usize,
    /// How to write it, what it does, and an example.
    pub how: &'static str,
    pub about: &'static str,
    pub example: &'static str,
}

const fn w(name: &'static str, args: &'static [Arg], least: usize, how: &'static str, about: &'static str, example: &'static str) -> Word {
    Word { name, args, least, how, about, example }
}
const DOORS: [&str; 11] = ["part", "mask", "vault", "wax", "double", "cursed", "small", "question", "shop", "home", "ash"];
const OFFERS: [&str; 5] = ["part", "mask", "vault", "cursed", "smith"];
const SHELVES: [&str; 9] = ["masks", "stitches", "parts", "levels", "seconds", "enemies", "places", "doors", "effects"];
const RANKS: [&str; 3] = ["worn", "fine", "royal"];

pub const WORDS: [Word; 36] = [
    w("help", &[Arg::Command], 0, "help [command]", "Every command, or more about one", "help give"),
    w("list", &[Arg::Shelf], 1, "list what", "Everything of a kind there is, with what it does", "list masks"),
    w("status", &[], 0, "status", "What you have on right now", "status"),
    w("give", &[Arg::Thing, Arg::Rank, Arg::Number(&["2", "5"])], 1, "give thing [worn, fine or royal] [how many]", "Puts any mask, stitch, part or level-up on you", "give damage royal 3"),
    w("take", &[Arg::Have], 1, "take thing", "Takes it off you again", "take long_tom"),
    w("mask", &[Arg::Mask, Arg::Number(&["1", "4", "8", "10"])], 2, "mask name level", "Puts a mask on at this level", "mask eel 6"),
    w("second", &[Arg::Second], 1, "second name", "Another second attack for the weapon you hold", "second yank"),
    w("weapon", &[Arg::Weapon], 1, "weapon name", "Another weapon, only in the grey room", "weapon shotgun"),
    w("bare", &[], 0, "bare", "Takes everything off you, only in the grey room", "bare"),
    w("health", &[Arg::Number(&["10", "50", "100"])], 1, "health percent", "Your health", "health 20"),
    w("candle", &[Arg::Number(&["5", "25", "100"])], 1, "candle percent", "Your candle, in a run", "candle 20"),
    w("teeth", &[Arg::Number(&["0", "100", "500"])], 1, "teeth number", "Your money, in a run", "teeth 100"),
    w("safe", &[Arg::OnOff], 0, "safe [on or off]", "Nothing hurts you and the candle doesn't burn", "safe on"),
    w("level", &[], 0, "level", "A level-up right now, in a run", "level"),
    w("add", &[Arg::Enemy, Arg::Number(&["1", "10", "50"])], 1, "add enemy [how many]", "Puts enemies around you", "add latecomer 6"),
    w("crowd", &[Arg::Number(&["20", "80", "250"])], 0, "crowd [how many]", "Runners who only follow you, only in the grey room", "crowd 80"),
    w("wound", &[Arg::Number(&["50", "100"]), Arg::Enemy], 1, "wound percent [enemy]", "Everyone here loses this much of the health they have left, or only one kind of them", "wound 50 king"),
    w("kill", &[], 0, "kill", "Everyone here dies and nobody else comes. In a run that ends the room", "kill"),
    w("clear", &[], 0, "clear", "Takes away everyone you added in the grey room, and cleans the floor", "clear"),
    w("run", &[Arg::Weapon], 1, "run weapon", "Starts a run", "run whip"),
    w("room", &[Arg::Number(&["1", "4", "8"])], 1, "room number", "Goes to that room of the run", "room 5"),
    w("doors", &[Arg::Door, Arg::Door], 1, "doors first [second]", "What is behind the doors, once the room is over", "doors shop mask"),
    w("offer", &[Arg::Offer], 1, "offer what", "The choice behind such a door right now, or the weaponsmith's table", "offer part"),
    w("grey", &[], 0, "grey", "Back to the grey room", "grey"),
    w("place", &[Arg::Place], 1, "place name", "Goes to a place in the grey room", "place course"),
    w("again", &[], 0, "again", "The run or the time trial from the start", "again"),
    w("slow", &[Arg::Number(&["1", "0.3", "0.1", "2"])], 0, "slow [speed]", "How fast time goes. 1 is normal, 0.3 is slow motion", "slow 0.3"),
    w("feel", &[Arg::Effect, Arg::Version], 1, "feel effect [version]", "Any option from the Feel and Picture pages", "feel dirt filthy"),
    w("weather", &[Arg::Sky], 1, "weather what", "The weather of this street of a run, all at once. mine is as you picked it", "weather storm"),
    w("get", &[Arg::Path], 1, "get number", "What a number in data/ is", "get run.candle.seconds"),
    w("set", &[Arg::Path, Arg::Now], 2, "set number value", "Changes a number in data/ until you close the game. The files stay as they are", "set run.candle.seconds 60"),
    w("changed", &[], 0, "changed", "Every number you changed with set, ready to copy", "changed"),
    w("undo", &[], 0, "undo", "Forgets everything you changed with set", "undo"),
    w("copy", &[], 0, "copy", "Copies everything on this page", "copy"),
    w("wipe", &[], 0, "wipe", "Empties this page", "wipe"),
    w("close", &[], 0, "close", "Closes the console. So do Esc and the key that opened it", "close"),
];

/// What the game has to do after a line.
#[derive(Debug, PartialEq)]
pub enum Act {
    Do(Command),
    /// It has to stay chosen, so it goes into the settings.
    Second(String, String),
    /// Which effect, and which version.
    Feel(usize, usize),
    Set(String, Value),
    Undo,
    Slow(f32),
    Weather(String),
    Grey,
    Clean,
    Copy,
    Wipe,
    Close,
}

/// What it knows about the game when you press Enter.
pub struct Now<'a> {
    pub sim: &'a Sim,
    pub feel: &'a Feel,
    /// The numbers changed with `set`.
    pub changed: &'a BTreeMap<String, Value>,
}

/// One word it suggests: what gets written, and what that is.
pub struct Hint {
    pub word: String,
    pub about: String,
}

/// How a thing is called here.
pub fn id_of(what: &Thing) -> String {
    match what {
        Thing::Stat(s) => serde_json::to_value(s).ok().and_then(|v| Some(v.as_str()?.to_string())).unwrap_or_default(),
        Thing::Mask(id) | Thing::Part(id) | Thing::Item(id) => id.clone(),
        Thing::Stitch { mask, name } => format!("{mask}/{name}"),
        Thing::Hook => "hook".into(),
        Thing::Drink => "drink".into(),
        Thing::Candles => "candles".into(),
    }
}
fn all_things(sim: &Sim) -> Vec<(String, Card, String)> {
    let mut all: Vec<(String, Card, String)> = vec![];
    for e in gifts::everything(sim) {
        let id = id_of(&e.card.what);
        // A level-up is one word, and its rarity another.
        if all.last().is_none_or(|l| l.0 != id) {
            let kind = match e.card.what {
                Thing::Stat(_) => "level-up",
                Thing::Mask(_) => "mask",
                Thing::Stitch { .. } => "stitch",
                Thing::Part(_) => "part",
                Thing::Item(_) => match e.words.rank {
                    "Relic" => "relic",
                    "Item" => "item",
                    "Gear" => "gear",
                    _ => "one of a kind",
                },
                Thing::Hook => "room for a mask",
                Thing::Drink => "health",
                Thing::Candles => "candle",
            };
            let does = match &e.card.what {
                // Without the amount, that depends on the rarity.
                Thing::Stat(s) => sim.data.run.cards[s].text.clone(),
                _ => e.words.text.clone(),
            };
            all.push((id, e.card, format!("{}, {kind}: {does}", e.words.name)));
        }
    }
    all
}
fn thing(sim: &Sim, id: &str) -> Result<Card, String> {
    if let Some(t) = all_things(sim).into_iter().find(|t| t.0 == id) {
        return Ok(t.1);
    }
    let other = sim.data.parts.iter().find(|p| p.1.contains_key(id)).map(|p| p.0);
    Err(match other {
        Some(w) => format!("{id} is a part for the {w}, and you hold the {}", sim.arms.weapon),
        None => format!("There is no \"{id}\". Try: list parts"),
    })
}
fn seconds(sim: &Sim) -> Vec<(String, String)> {
    let Some(w) = sim.data.weapons.get(&sim.arms.weapon) else { return vec![] };
    let first = w.second.iter().map(|a| (w.second_name.clone(), a.text.clone()));
    first.chain(w.others.iter().map(|(n, a)| (n.clone(), a.text.clone()))).collect()
}
fn kind(name: &str) -> Option<DoorKind> {
    serde_json::from_value(name.into()).ok()
}

/// A number, word or list by its path in data/.
fn look<'a>(raw: &'a Table, path: &str) -> Option<&'a Value> {
    let mut parts = path.split('.');
    let first = raw.get(parts.next()?)?;
    parts.try_fold(first, |v, p| match v {
        Value::Array(a) => a.get(p.parse::<usize>().ok()?),
        v => v.get(p),
    })
}
/// Changes one number in a copy of the data. It has to be there, and stay the kind of thing it was.
pub fn put(raw: &mut Table, path: &str, new: &Value) -> Result<(), String> {
    let old = look(raw, path).ok_or(format!("There is no number {path}"))?;
    let new = match (old, new) {
        (Value::Float(_), Value::Integer(i)) => Value::Float(*i as f64),
        (a, b) if a.type_str() == b.type_str() => b.clone(),
        (a, b) => return Err(format!("{path} is {}, not {}", kind_of(a), kind_of(b))),
    };
    let mut parts = path.split('.');
    let mut at = parts.next().and_then(|p| raw.get_mut(p));
    for p in parts {
        at = at.and_then(|v| match v {
            Value::Array(a) => a.get_mut(p.parse::<usize>().ok()?),
            v => v.get_mut(p),
        });
    }
    if let Some(v) = at {
        *v = new;
    }
    Ok(())
}
fn kind_of(v: &Value) -> &'static str {
    match v {
        Value::Float(_) => "a number",
        Value::Integer(_) => "a whole number",
        Value::Boolean(_) => "true or false",
        Value::String(_) => "a word",
        _ => "a list",
    }
}
fn show(v: &Value) -> String {
    v.to_string()
}

fn number(s: &str) -> Result<f32, String> {
    s.trim_end_matches('%').replace(',', ".").parse::<f32>().ok().filter(|v| v.is_finite()).ok_or(format!("\"{s}\" isn't a number"))
}

/// What a line would do. The text is the answer, and each line of it is a line on the page.
pub fn read(line: &str, now: &Now) -> Result<(Vec<Act>, String), String> {
    let sim = now.sim;
    let mut parts = line.split_whitespace();
    let Some(name) = parts.next() else { return Ok((vec![], String::new())) };
    let name = name.to_lowercase();
    let a: Vec<&str> = parts.collect();
    let word = WORDS.iter().find(|w| w.name == name).ok_or_else(|| {
        let near = WORDS.iter().find(|w| w.name.starts_with(&name)).map(|w| format!(" Did you mean {}?", w.name)).unwrap_or_default();
        format!("There is no command \"{name}\".{near} Write help to see all of them")
    })?;
    if a.len() < word.least {
        return Err(format!("Write it like this: {}. For example: {}", word.how, word.example));
    }
    let run = sim.in_run();
    let only_run = |ok: Vec<Act>, t: String| if run { Ok((ok, t)) } else { Err(format!("{} only works in a run. Start one with: run whip", word.name)) };
    let only_grey = |ok: Vec<Act>, t: String| if run { Err(format!("{} only works in the grey room. Go there with: grey", word.name)) } else { Ok((ok, t)) };
    let act = |c: Command| vec![Act::Do(c)];
    match word.name {
        "help" => {
            let t = match a.first() {
                Some(n) => {
                    let w = WORDS.iter().find(|w| w.name == *n).ok_or(format!("There is no command \"{n}\""))?;
                    format!("{}\n{}\nFor example: {}", w.how, w.about, w.example)
                }
                None => WORDS.iter().map(|w| format!("{}\t{}", w.how, w.about)).collect::<Vec<_>>().join("\n"),
            };
            Ok((vec![], t))
        }
        "list" => {
            let of = |f: &dyn Fn(&Thing) -> bool| all_things(sim).into_iter().filter(|t| f(&t.1.what)).map(|t| (t.0, t.2)).collect::<Vec<_>>();
            let all = match a[0] {
                "masks" => of(&|t| matches!(t, Thing::Mask(_))),
                "stitches" => of(&|t| matches!(t, Thing::Stitch { .. })),
                "parts" => of(&|t| matches!(t, Thing::Part(_))),
                "levels" => of(&|t| matches!(t, Thing::Stat(_))),
                "seconds" => seconds(sim),
                "enemies" => sim.data.enemies.iter().map(|(id, e)| (id.clone(), format!("{:.0} health", e.health))).collect(),
                "places" => sim.map_def().place.iter().map(|p| (p.id.clone(), p.name.clone())).collect(),
                "doors" => DOORS.iter().map(|d| (d.to_string(), String::new())).collect(),
                "effects" => now.feel.list.iter().map(|e| (e.id.clone(), format!("{}: {}", e.name, e.options.iter().map(|o| o.0.as_str()).collect::<Vec<_>>().join(", ")))).collect(),
                _ => return Err(format!("Lists: {}", SHELVES.join(", "))),
            };
            Ok((vec![], if all.is_empty() { "None here".into() } else { all.iter().map(|(a, b)| format!("{a}\t{b}")).collect::<Vec<_>>().join("\n") }))
        }
        "status" => {
            let mut t = vec![format!("weapon\t{}", sim.arms.weapon)];
            if let Some(n) = sim.second_name() {
                t.push(format!("second attack\t{n}"));
            }
            if let Some(r) = &sim.run {
                let or = |s: String| if s.is_empty() { "none".into() } else { s };
                t.push(format!("parts\t{}", or(r.parts.join(", "))));
                t.push(format!("in the sack\t{}", or(r.sack.join(", "))));
                t.push(format!("masks\t{}", or(r.masks.iter().map(|m| format!("{} {}{}", m.id, m.level, m.stitches.iter().map(|s| format!(" +{s}")).collect::<String>())).collect::<Vec<_>>().join(", "))));
                let mut levels: Vec<String> = sim.data.run.cards.iter().filter(|c| r.get(*c.0) > 0.0).map(|(s, c)| format!("{} {}", c.name, if c.whole { format!("+{:.0}", r.get(*s)) } else { format!("+{:.0}%", r.get(*s) * 100.0) })).collect();
                levels.sort();
                t.push(format!("level-ups\t{}", or(levels.join(", "))));
                t.push(format!("health\t{:.0} of {:.0}", r.health, r.most_health));
                if run {
                    t.push(format!("candle\t{:.0}%", r.wax * 100.0));
                    t.push(format!("teeth\t{}", r.teeth));
                }
            }
            if sim.safe {
                t.push("safe\ton".into());
            }
            Ok((vec![], t.join("\n")))
        }
        "give" => {
            let c = thing(sim, a[0])?;
            let rank = match a.get(1) {
                None => c.rank,
                Some(r) => RANKS.iter().position(|x| x == r).or(r.parse().ok().filter(|r: &usize| *r < 3)).ok_or("It's worn, fine or royal")?,
            };
            let level = matches!(c.what, Thing::Stat(_));
            let n = a.get(2).map_or(Ok(1.0), |n| number(n))?.clamp(1.0, 50.0) as usize;
            let n = if level { n } else { 1 };
            let again = if n > 1 { format!(", {n} times") } else { String::new() };
            let rare = if level { format!(" {}", RANKS[rank]) } else { String::new() };
            Ok(((0..n).map(|_| Act::Do(Command::Try { what: c.what.clone(), rank })).collect(), format!("You have {}{rare}{again}", a[0])))
        }
        "take" => {
            let c = thing(sim, a[0])?;
            let have = sim.run.as_ref().is_some_and(|r| match &c.what {
                Thing::Stat(s) => r.get(*s) > 0.0,
                Thing::Hook => r.hooks > 0,
                _ => gifts::have(r, &c) > 0,
            });
            if have { Ok((act(Command::TakeBack(c.what)), format!("{} is gone", a[0]))) } else { Err(format!("You don't have {}", a[0])) }
        }
        "mask" => {
            if !sim.data.masks.contains_key(a[0]) {
                return Err(format!("There is no mask \"{}\". Try: list masks", a[0]));
            }
            let level = number(a[1])?.clamp(1.0, sim.data.run.masks.levels as f32) as u32;
            let on = Command::Try { what: Thing::Mask(a[0].into()), rank: 0 };
            Ok((vec![Act::Do(on), Act::Do(Command::MaskLevel { mask: a[0].into(), level })], format!("{} is at level {level}", a[0])))
        }
        "second" => {
            let all = seconds(sim);
            let (n, t) = all.iter().find(|s| s.0 == a[0]).ok_or_else(|| format!("The {} has: {}", sim.arms.weapon, all.iter().map(|s| s.0.as_str()).collect::<Vec<_>>().join(", ")))?;
            Ok((vec![Act::Second(sim.arms.weapon.clone(), n.clone())], format!("{n}: {t}")))
        }
        "weapon" | "run" => {
            if !sim.data.weapons.contains_key(a[0]) {
                return Err(format!("Weapons: {}", sim.data.weapons.keys().cloned().collect::<Vec<_>>().join(", ")));
            }
            if word.name == "run" {
                return Ok((vec![Act::Do(Command::Run(a[0].into())), Act::Close], format!("A run with the {}", a[0])));
            }
            only_grey(act(Command::Weapon(a[0].into())), format!("You hold the {}", a[0]))
        }
        "bare" => only_grey(act(Command::Bare), "Everything is off".into()),
        "health" | "candle" => {
            let v = number(a[0])? / 100.0;
            if word.name == "candle" {
                return only_run(act(Command::Candle(v)), format!("The candle is at {:.0}%", v * 100.0));
            }
            // Without anything on you in the grey room there is no health yet. A hook you take off again starts it.
            let mut all = vec![];
            if sim.run.is_none() {
                all = vec![Act::Do(Command::Try { what: Thing::Hook, rank: 0 }), Act::Do(Command::TakeBack(Thing::Hook))];
            }
            all.push(Act::Do(Command::Health(v)));
            Ok((all, format!("Your health is at {:.0}%", v.clamp(0.0, 1.0) * 100.0)))
        }
        "teeth" => {
            let n = number(a[0])?.max(0.0) as u32;
            only_run(act(Command::Teeth(n)), format!("You have {n} teeth"))
        }
        "safe" => {
            let on = match a.first() {
                None => !sim.safe,
                Some(&"on") => true,
                Some(&"off") => false,
                Some(_) => return Err("It's on or off".into()),
            };
            Ok((act(Command::Safe(on)), if on { "Nothing hurts you now".into() } else { "Things hurt again".into() }))
        }
        "level" => only_run(vec![Act::Do(Command::LevelUp), Act::Close], "Choose one".into()),
        "add" => {
            if !sim.data.enemies.contains_key(a[0]) {
                return Err(format!("Enemies: {}", sim.data.enemies.keys().cloned().collect::<Vec<_>>().join(", ")));
            }
            let n = a.get(1).map_or(Ok(1.0), |n| number(n))?.clamp(1.0, 500.0) as u32;
            Ok((act(Command::Add { kind: a[0].into(), count: n }), format!("{n} of them, around you")))
        }
        "crowd" => {
            let n = a.first().map_or(Ok(20.0), |n| number(n))?.clamp(1.0, 500.0) as u32;
            only_grey(act(Command::Crowd(n)), format!("{n} runners"))
        }
        "wound" => {
            let part = number(a[0])?.clamp(0.0, 100.0) / 100.0;
            Ok((act(Command::Wound { part, kind: a.get(1).map(|k| k.to_string()) }), format!("Everybody lost {:.0}% of what they had left", part * 100.0)))
        }
        "kill" => Ok((act(Command::Kill), "They're gone".into())),
        "clear" => only_grey(vec![Act::Do(Command::ClearCrowd), Act::Clean], "Nobody left".into()),
        "room" => {
            let n = number(a[0])?.max(1.0) as u32;
            only_run(vec![Act::Do(Command::Room(n - 1)), Act::Close], format!("Room {n}"))
        }
        "doors" => {
            let all = a.iter().map(|d| kind(d).ok_or(format!("Doors: {}", DOORS.join(", ")))).collect::<Result<Vec<_>, _>>()?;
            if sim.run.as_ref().is_some_and(|r| r.doors.is_empty()) {
                return Err("There are no doors before the room is over. Write kill first".into());
            }
            only_run(act(Command::Doors(all)), format!("Behind the doors: {}", a.join(", ")))
        }
        "offer" => {
            if !OFFERS.contains(&a[0]) {
                return Err(format!("Offers: {}", OFFERS.join(", ")));
            }
            if a[0] == "smith" && sim.run.as_ref().is_some_and(|r| r.parts.is_empty() && r.sack.is_empty()) {
                return Err("You have no parts for the smith. Write give long_tom first".into());
            }
            let c = if a[0] == "smith" { Command::Smith } else { Command::Offer(kind(a[0]).ok_or("There is no such door")?) };
            only_run(vec![Act::Do(c), Act::Close], "There you go".into())
        }
        "weather" => {
            crate::weather::Weather::default().set(sim, a[0])?;
            only_run(vec![Act::Weather(a[0].into())], format!("The weather: {}", a[0]))
        }
        "grey" => Ok((vec![Act::Grey, Act::Close], "The grey room".into())),
        "place" => {
            let p = sim.map_def().place.iter().find(|p| p.id == a[0]).ok_or_else(|| format!("Places here: {}", sim.map_def().place.iter().map(|p| p.id.as_str()).collect::<Vec<_>>().join(", ")))?;
            only_grey(act(Command::Place(p.id.clone())), p.name.clone())
        }
        "again" => Ok((vec![Act::Do(Command::Restart), Act::Close], "From the start".into())),
        "slow" => {
            let v = a.first().map_or(Ok(1.0), |n| number(n))?.clamp(0.02, 4.0);
            Ok((vec![Act::Slow(v)], if v == 1.0 { "Time goes as always".into() } else { format!("Time goes {v} times as fast") }))
        }
        "feel" => {
            let i = now.feel.list.iter().position(|e| e.id == a[0]).ok_or(format!("There is no effect \"{}\". Try: list effects", a[0]))?;
            let e = &now.feel.list[i];
            let all = e.options.iter().map(|o| o.0.as_str()).collect::<Vec<_>>().join(", ");
            if a.len() < 2 {
                return Ok((vec![], format!("{} is {}. There is: {all}", e.name, e.options[e.pick].0)));
            }
            let to = a[1..].join(" ");
            let to = e.options.iter().position(|o| o.0 == to).ok_or(format!("{} has: {all}", e.name))?;
            Ok((vec![Act::Feel(i, to)], format!("{}: {}", e.name, e.options[to].0)))
        }
        "get" | "set" => {
            let old = look(&sim.data.raw, a[0]).ok_or(format!("There is no number {}. The first word is the file, like run.candle.seconds", a[0]))?;
            if word.name == "get" {
                return Ok((vec![], if old.is_table() { format!("{} is a group. Write a point after it to see what's in it", a[0]) } else { format!("{} = {}", a[0], show(old)) }));
            }
            let text = a[1..].join(" ");
            // Words can be written without their quotes.
            let new = format!("v = {text}").parse::<Table>().ok().and_then(|mut t| t.remove("v")).unwrap_or(Value::String(text));
            put(&mut sim.data.raw.clone(), a[0], &new)?;
            Ok((vec![Act::Set(a[0].into(), new.clone())], format!("{}: {} -> {}", a[0], show(old), show(&new))))
        }
        "changed" => {
            let t: Vec<String> = now.changed.iter().map(|(k, v)| format!("{k} = {}", show(v))).collect();
            Ok((vec![], if t.is_empty() { "Nothing".into() } else { t.join("\n") }))
        }
        "undo" => Ok((vec![Act::Undo], "All numbers are as in the files".into())),
        "copy" => Ok((vec![Act::Copy], "Copied".into())),
        "wipe" => Ok((vec![Act::Wipe], String::new())),
        _ => Ok((vec![Act::Close], String::new())),
    }
}

/// Words that fit where you are typing. The best ones first.
pub fn hints(line: &str, now: &Now) -> Vec<Hint> {
    let sim = now.sim;
    let mut words: Vec<&str> = line.split_whitespace().collect();
    let part = if line.is_empty() || line.ends_with(' ') { "" } else { words.pop().unwrap_or("") };
    let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
    let commands = || WORDS.iter().map(|w| pair(w.name, w.about)).collect::<Vec<_>>();
    let all: Vec<(String, String)> = if words.is_empty() {
        commands()
    } else {
        let Some(w) = WORDS.iter().find(|w| w.name == words[0]) else { return vec![] };
        // The version of an effect can be more than one word, but only the last argument.
        let Some(arg) = w.args.get(words.len() - 1) else { return vec![] };
        match arg {
            Arg::Command => commands(),
            Arg::Thing => all_things(sim).into_iter().map(|t| (t.0, t.2)).collect(),
            Arg::Have => {
                let Some(r) = &sim.run else { return vec![] };
                let have = |t: &(String, Card, String)| if let Thing::Stat(s) = t.1.what { r.get(s) > 0.0 } else { gifts::have(r, &t.1) > 0 };
                all_things(sim).into_iter().filter(have).map(|t| (t.0, t.2)).collect()
            }
            Arg::Rank => {
                if !thing(sim, words[1]).is_ok_and(|c| matches!(c.what, Thing::Stat(_))) {
                    return vec![];
                }
                RANKS.iter().map(|r| pair(r, "")).collect()
            }
            Arg::Mask => sim.data.masks.iter().map(|(id, m)| (id.clone(), format!("{}: {}", m.name, m.text))).collect(),
            Arg::Second => seconds(sim),
            Arg::Weapon => sim.data.weapons.iter().map(|(id, w)| pair(id, &w.name)).collect(),
            Arg::Enemy => sim.data.enemies.keys().map(|id| pair(id, "")).collect(),
            Arg::Offer => OFFERS.iter().map(|d| pair(d, "")).collect(),
            Arg::Sky => std::iter::once("mine").chain(now.sim.data.raw.get("weather").and_then(|t| t.get("kinds")?.as_table()).into_iter().flatten().map(|k| k.0.as_str())).map(|d| pair(d, "")).collect(),
            Arg::Door => DOORS.iter().map(|d| pair(d, "")).collect(),
            Arg::Place => sim.map_def().place.iter().map(|p| pair(&p.id, &p.name)).collect(),
            Arg::Effect => now.feel.list.iter().map(|e| (e.id.clone(), format!("{}, now {}", e.name, e.options[e.pick].0))).collect(),
            Arg::Version => {
                let Some(e) = now.feel.list.iter().find(|e| e.id == words[1]) else { return vec![] };
                e.options.iter().enumerate().map(|(i, o)| pair(&o.0, if i == e.pick { "now" } else { "" })).collect()
            }
            Arg::Path => return paths(&sim.data.raw, part),
            Arg::Now => look(&sim.data.raw, words[1]).filter(|v| !v.is_table()).map(|v| (show(v), "what it is now".into())).into_iter().collect(),
            Arg::OnOff => vec![pair("on", ""), pair("off", "")],
            Arg::Shelf => SHELVES.iter().map(|s| pair(s, "")).collect(),
            Arg::Number(good) => good.iter().map(|n| pair(n, "")).collect(),
        }
    };
    let small = part.to_lowercase();
    // First what begins like that, then where it's in the middle, then what is only told about it.
    let rank = |h: &(String, String)| if h.0.starts_with(&small) { 0 } else if h.0.contains(&small) { 1 } else if small.len() > 2 && h.1.to_lowercase().contains(&small) { 2 } else { 3 };
    let mut found: Vec<(usize, (String, String))> = all.into_iter().map(|h| (rank(&h), h)).filter(|h| h.0 < 3).collect();
    found.sort_by_key(|h| h.0);
    found.into_iter().map(|(_, (word, about))| Hint { word, about }).collect()
}

/// What is in a group of numbers, one step at a time like folders.
fn paths(raw: &Table, part: &str) -> Vec<Hint> {
    let (group, last) = part.rsplit_once('.').map_or(("", part), |(g, l)| (g, l));
    let one = |k: String, v: &Value| {
        let path = if group.is_empty() { k } else { format!("{group}.{k}") };
        let open = v.is_table() || v.as_array().is_some_and(|a| a.iter().any(|v| v.is_table()));
        Hint { word: if open { format!("{path}.") } else { path }, about: if open { "a group".into() } else { show(v) } }
    };
    let fits = |k: &str| k.starts_with(last);
    match if group.is_empty() { None } else { look(raw, group) } {
        None if group.is_empty() => raw.iter().filter(|(k, _)| fits(k)).map(|(k, v)| one(k.clone(), v)).collect(),
        Some(Value::Table(t)) => t.iter().filter(|(k, _)| fits(k)).map(|(k, v)| one(k.clone(), v)).collect(),
        Some(Value::Array(a)) => a.iter().enumerate().filter(|(i, _)| fits(&i.to_string())).map(|(i, v)| one(i.to_string(), v)).collect(),
        _ => vec![],
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Tone {
    Typed,
    Told,
    Wrong,
}

#[derive(Default)]
pub struct Console {
    pub open: bool,
    line: Vec<char>,
    /// Where the next letter goes.
    at: usize,
    page: Vec<(String, Tone)>,
    /// What you typed before, and which of them is on the line.
    past: Vec<String>,
    back: usize,
    pick: usize,
    up: usize,
    age: f32,
}

const QUIET: Rgb = [176, 156, 134];
const LIT: Rgb = [255, 214, 110];
const WRONG: Rgb = [255, 130, 105];
/// How many suggestions fit under the line.
const SHOWN: usize = 7;

impl Console {
    pub fn show(&mut self) {
        (self.open, self.age, self.pick, self.up) = (true, 0.0, 0, 0);
        // The letter of the key that opened it.
        while unsafe { ffi::GetCharPressed() } != 0 {}
        if self.page.is_empty() {
            self.tell("Write a command and press Enter. Tab writes the marked word for you, up and down choose another.\nhelp shows all of them.", Tone::Told);
        }
    }
    pub fn close(&mut self) {
        self.open = false;
    }
    fn tell(&mut self, t: &str, tone: Tone) {
        self.page.extend(t.lines().map(|l| (l.to_string(), tone)));
        let over = self.page.len().saturating_sub(400);
        self.page.drain(..over);
    }
    pub fn fault(&mut self, t: &str) {
        self.tell(t, Tone::Wrong);
    }
    pub fn wipe(&mut self) {
        self.page.clear();
    }
    pub fn text(&self) -> String {
        self.page.iter().map(|l| format!("{}{}\n", if l.1 == Tone::Typed { "> " } else { "" }, l.0.replace('\t', "   "))).collect()
    }
    /// For pictures: as if you had typed this.
    pub fn typed(&mut self, s: &str) {
        (self.line, self.at, self.pick) = (s.chars().collect(), s.chars().count(), 0);
        self.age = 9.0;
    }

    fn write_word(&mut self, word: &str) {
        let before: String = self.line[..self.at].iter().collect();
        let from = before.rfind(' ').map_or(0, |i| before[..=i].chars().count());
        // A group of numbers goes on after its point.
        let new: Vec<char> = word.chars().chain((!word.ends_with('.')).then_some(' ')).collect();
        let n = new.len();
        self.line.splice(from..self.at, new);
        (self.at, self.pick) = (from + n, 0);
    }

    /// Reads the keyboard. Gives what the line asks for, once you press Enter.
    pub fn read(&mut self, now: &Now, wheel: f32) -> Vec<Act> {
        let hit = |k: i32| unsafe { ffi::IsKeyPressed(k) || ffi::IsKeyPressedRepeat(k) };
        let ctrl = unsafe { ffi::IsKeyDown(341) || ffi::IsKeyDown(345) };
        let was = self.line.clone();
        loop {
            let c = unsafe { ffi::GetCharPressed() };
            if c == 0 {
                break;
            }
            if let Some(c) = char::from_u32(c as u32).filter(|c| !c.is_control()) {
                self.line.insert(self.at, c);
                self.at += 1;
            }
        }
        if ctrl && hit(86) {
            let s = unsafe { ffi::GetClipboardText() };
            if !s.is_null() {
                let s = unsafe { std::ffi::CStr::from_ptr(s) }.to_string_lossy().replace(['\n', '\r'], " ");
                for c in s.chars() {
                    self.line.insert(self.at, c);
                    self.at += 1;
                }
            }
        }
        if hit(259) && self.at > 0 {
            // With Ctrl a whole word.
            let to = if ctrl { self.line[..self.at - 1].iter().rposition(|c| *c == ' ').map_or(0, |i| i + 1) } else { self.at - 1 };
            self.line.drain(to..self.at);
            self.at = to;
        }
        if hit(261) && self.at < self.line.len() {
            self.line.remove(self.at);
        }
        if hit(263) {
            self.at = self.at.saturating_sub(1);
        }
        if hit(262) {
            self.at = (self.at + 1).min(self.line.len());
        }
        if hit(268) {
            self.at = 0;
        }
        if hit(269) {
            self.at = self.line.len();
        }
        if hit(266) || wheel > 0.0 {
            self.up += 3;
        }
        if hit(267) || wheel < 0.0 {
            self.up = self.up.saturating_sub(3);
        }
        self.up = self.up.min(self.page.len().saturating_sub(1));
        if self.line != was {
            self.pick = 0;
        }
        let start: String = self.line[..self.at].iter().collect();
        let all = hints(&start, now);
        let steps = hit(264) as i32 - hit(265) as i32;
        if steps != 0 {
            // On an empty line, or while going through them, up is what you typed before.
            if self.line.is_empty() || self.back > 0 {
                self.back = (self.back as i32 - steps).clamp(0, self.past.len() as i32) as usize;
                self.line = if self.back == 0 { vec![] } else { self.past[self.past.len() - self.back].chars().collect() };
                self.at = self.line.len();
            } else if !all.is_empty() {
                self.pick = (self.pick as i32 + steps).rem_euclid(all.len() as i32) as usize;
            }
        } else if self.line != was {
            self.back = 0;
        }
        if hit(258)
            && let Some(h) = all.get(self.pick)
        {
            self.write_word(&h.word);
        }
        if !(hit(257) || hit(335)) {
            return vec![];
        }
        let line: String = self.line.iter().collect::<String>().trim().to_string();
        if line.is_empty() {
            return vec![];
        }
        self.enter(&line, now)
    }

    pub fn enter(&mut self, line: &str, now: &Now) -> Vec<Act> {
        self.past.retain(|p| p != line);
        self.past.push(line.to_string());
        (self.line, self.at, self.back, self.pick, self.up) = (vec![], 0, 0, 0, 0);
        self.tell(line, Tone::Typed);
        match read(line, now) {
            Ok((acts, t)) => {
                self.tell(&t, Tone::Told);
                acts
            }
            Err(t) => {
                self.tell(&t, Tone::Wrong);
                vec![]
            }
        }
    }

    pub fn draw(&mut self, hud: &Hud, now: &Now, dt: f32) {
        self.age += dt;
        let q = |v: f32| hud.px(v);
        let ease = 1.0 - (1.0 - (self.age * 7.0).min(1.0)).powi(3);
        let high = hud.h * 0.62;
        let y = -high * (1.0 - ease);
        rect(0.0, y, hud.w, high, INK, 0.93);
        rect(0.0, y + high, hud.w, q(2.0), LIT, 0.8);
        let (px, line) = (q(14.0), q(17.0));
        let left = q(18.0);
        let width = |s: &str| hud.print.width(s, px, Face::Text);
        let write = |s: &str, x: f32, y: f32, c: Rgb| hud.print.write(s, x, y, px, Face::Text, c, 1.0);
        // A line too long for the window ends in points.
        let short = |s: &str, most: f32| {
            if width(s) <= most {
                return s.to_string();
            }
            let mut t = s.to_string();
            while !t.is_empty() && width(&t) > most - q(12.0) {
                t.pop();
            }
            format!("{}...", t.trim_end())
        };

        // --- The line you write on, and under it the words that fit ---
        let foot = y + high - line * (SHOWN as f32 + 1.0) - q(16.0);
        rect(0.0, foot - q(5.0), hud.w, line + q(10.0), [44, 26, 40], 1.0);
        write(">", left, foot, LIT);
        let x = left + q(14.0);
        let typed: String = self.line.iter().collect();
        write(&typed, x, foot, PAPER);
        let start: String = self.line[..self.at].iter().collect();
        // The font has no width for a space at the end.
        let cursor = x + width(&format!("{start}|")) - width("|");
        if (self.age * 1.6).fract() < 0.6 || self.age < 0.5 {
            rect(cursor + q(1.0), foot, q(2.0), px, LIT, 1.0);
        }
        let all = hints(&start, now);
        let first = self.pick.saturating_sub(SHOWN - 1);
        let wide = all.iter().skip(first).take(SHOWN).map(|h| width(&h.word)).fold(q(90.0), f32::max);
        for (i, h) in all.iter().enumerate().skip(first).take(SHOWN) {
            let y = foot + line * 1.0 + q(10.0) + (i - first) as f32 * line;
            let on = i == self.pick;
            if on {
                rect(x - q(6.0), y - q(1.0), hud.w - x - q(12.0), line, [70, 42, 58], 1.0);
            }
            write(&h.word, x, y, if on { LIT } else { PAPER });
            write(&short(&h.about, hud.w - x - wide - q(44.0)), x + wide + q(18.0), y, QUIET);
        }
        if all.len() > SHOWN {
            let t = format!("{} of {}", self.pick + 1, all.len());
            write(&t, hud.w - width(&t) - q(18.0), foot, QUIET);
        } else if all.is_empty() && !typed.is_empty() {
            // Nothing to suggest: how it's written.
            if let Some(w) = WORDS.iter().find(|w| typed.split_whitespace().next() == Some(w.name)) {
                write(&format!("{}   {}", w.how, w.about), x, foot + line + q(10.0), QUIET);
            }
        }

        // --- Everything before it ---
        let mut at = foot - q(12.0) - line;
        // Two columns: names, then what they are.
        let names = self.page.iter().filter_map(|l| l.0.split_once('\t')).map(|s| width(s.0)).fold(0.0, f32::max).min(hud.w * 0.42);
        for (t, tone) in self.page.iter().rev().skip(self.up) {
            if at < y - line {
                break;
            }
            let c = match tone {
                Tone::Typed => LIT,
                Tone::Told => PAPER,
                Tone::Wrong => WRONG,
            };
            match t.split_once('\t') {
                Some((a, b)) => {
                    write(a, left, at, c);
                    write(&short(b, hud.w - names - left - q(36.0)), left + names + q(18.0), at, QUIET);
                }
                None => {
                    let t = if *tone == Tone::Typed { format!("> {t}") } else { t.clone() };
                    write(&short(&t, hud.w - left * 2.0), left, at, c);
                }
            }
            at -= line;
        }
        if self.up > 0 {
            hud.say_mid("Page down for the newest", hud.w * 0.5, foot - q(24.0), 1, LIT);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feel::Settings;
    use sim::{Data, Input};
    use std::path::Path;
    use std::sync::Arc;

    fn game() -> (Sim, Feel) {
        let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        let data = Arc::new(Data::load(root).unwrap());
        let feel = Feel::load(&data.raw, &Settings::default()).unwrap();
        (Sim::new(data, "grey_room", 1).unwrap(), feel)
    }
    /// Types a line and does what it says.
    fn write(s: &mut Sim, feel: &Feel, line: &str) -> Result<Vec<Act>, String> {
        let (acts, _) = read(line, &Now { sim: s, feel, changed: &BTreeMap::new() })?;
        for a in &acts {
            if let Act::Do(c) = a {
                s.step(&Input { yaw: s.player.yaw, ..Default::default() }, std::slice::from_ref(c));
            }
        }
        Ok(acts)
    }

    #[test]
    fn every_example_works_where_it_should() {
        for w in &WORDS {
            let (mut s, feel) = game();
            assert!(w.example.starts_with(w.name) && w.how.starts_with(w.name) && w.args.len() >= w.least, "{}", w.name);
            if w.name == "second" {
                write(&mut s, &feel, "weapon whip").unwrap();
            }
            if w.name == "take" {
                write(&mut s, &feel, "weapon shotgun").unwrap();
                write(&mut s, &feel, "give long_tom").unwrap();
            }
            let grey = write(&mut s, &feel, w.example);
            // Some only make sense on a run.
            if grey.is_err() {
                let (mut s, _) = game();
                write(&mut s, &feel, "run shotgun").unwrap();
                for _ in 0..200 {
                    s.step(&Input::default(), &[]);
                }
                write(&mut s, &feel, "kill").unwrap();
                for _ in 0..60 {
                    s.step(&Input::default(), &[]);
                }
                let r = write(&mut s, &feel, w.example);
                assert!(r.is_ok(), "{}: {grey:?} and on a run {r:?}", w.example);
            }
        }
    }

    #[test]
    fn it_puts_things_on_you_and_off_again() {
        let (mut s, feel) = game();
        write(&mut s, &feel, "mask eel 6").unwrap();
        write(&mut s, &feel, "give eel/slime").unwrap();
        write(&mut s, &feel, "give damage royal 3").unwrap();
        let r = s.run.as_ref().unwrap();
        assert!(r.practice && r.masks[0].level == 6 && r.masks[0].stitches == ["slime"]);
        assert!((r.get(sim::data::Stat::Damage) - s.data.run.cards[&sim::data::Stat::Damage].amounts[2] * 3.0).abs() < 0.001);
        write(&mut s, &feel, "take damage").unwrap();
        assert_eq!(s.run.as_ref().unwrap().get(sim::data::Stat::Damage), 0.0);
        assert!(write(&mut s, &feel, "take damage").is_err());
        // The other weapon's parts say whose they are.
        assert!(write(&mut s, &feel, "give long_tom").unwrap_err().contains("shotgun"));
        assert_eq!(write(&mut s, &feel, "second yank").unwrap(), [Act::Second("whip".into(), "yank".into())]);
        write(&mut s, &feel, "health 30").unwrap();
        assert!(s.run.as_ref().unwrap().health < 31.0);
    }

    #[test]
    fn it_suggests_what_fits() {
        let (s, feel) = game();
        let now = Now { sim: &s, feel: &feel, changed: &BTreeMap::new() };
        let first = |l: &str| hints(l, &now).first().map(|h| h.word.clone()).unwrap_or_default();
        assert_eq!(first("gi"), "give");
        assert_eq!(first("give nee"), "needle");
        assert_eq!(first("mask buz"), "buzzard");
        assert_eq!(first("second y"), "yank");
        assert_eq!(first("set run.candle.sec"), "run.candle.seconds");
        assert_eq!(first("set run.can"), "run.candle.");
        assert_eq!(first("feel dirt fil"), "filthy");
        assert!(hints("give needle ", &now).is_empty() && hints("give damage ", &now).len() == 3);
        // Told about, but not called that.
        assert!(hints("give slide", &now).iter().any(|h| h.word.starts_with("eel")));
        let mut c = Console { line: "give nee".chars().collect(), at: 8, ..Default::default() };
        c.write_word("needle");
        assert_eq!(c.line.iter().collect::<String>(), "give needle ");
    }

    #[test]
    fn numbers_change_but_keep_their_kind() {
        let (s, feel) = game();
        let now = Now { sim: &s, feel: &feel, changed: &BTreeMap::new() };
        let mut raw = s.data.raw.clone();
        put(&mut raw, "run.candle.seconds", &Value::Integer(60)).unwrap();
        put(&mut raw, "run.cards.damage.amounts.1", &Value::Float(0.5)).unwrap();
        let d = Data::from_table(raw.clone(), vec![]).unwrap();
        assert!(d.run.candle.seconds == 60.0 && d.run.cards[&sim::data::Stat::Damage].amounts[1] == 0.5);
        assert!(put(&mut raw, "run.candle.nothing", &Value::Integer(1)).is_err());
        assert!(read("set run.candle.seconds long", &now).is_err() && read("set run.candle.seconds", &now).is_err());
    }

    #[test]
    fn the_manual_has_every_command() {
        let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/CONSOLE.md")).unwrap();
        for w in &WORDS {
            assert!(text.contains(&format!("`{}`", w.how)), "docs/CONSOLE.md doesn't have `{}`", w.how);
        }
    }
}
