//! Many games at once, spoken to with one JSON object per line.

use crate::game::{Game, Skill, r2};
use crate::pilot::{self, Step};
use crate::{search, view};
use serde::Deserialize;
use serde_json::{Value, json};
use sim::replay::Replay;
use sim::{Command, Data, HZ};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};

pub struct Host {
    pub root: PathBuf,
    data: RwLock<Arc<Data>>,
    games: RwLock<BTreeMap<String, Arc<Mutex<Room>>>>,
}

struct Room {
    game: Game,
    saves: BTreeMap<String, Game>,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Ask {
    /// Starts a game, or starts it over.
    New {
        #[serde(default = "main_game")]
        game: String,
        #[serde(default = "first_map")]
        map: String,
        #[serde(default = "one")]
        seed: u64,
        skill: Option<String>,
        weapon: Option<String>,
        /// How long the next run's night is, 0 to 2, and its handicaps. With `run` it starts right away, with these things on you.
        #[serde(default)]
        long: usize,
        #[serde(default)]
        with: std::collections::BTreeSet<String>,
        #[serde(default)]
        run: bool,
        #[serde(default)]
        give: Vec<String>,
    },
    Act {
        #[serde(default = "main_game")]
        game: String,
        steps: Vec<Step>,
    },
    Observe {
        #[serde(default = "main_game")]
        game: String,
    },
    Map {
        #[serde(default = "main_game")]
        game: String,
        #[serde(default = "two")]
        cell: f32,
        #[serde(default = "thirty")]
        radius: f32,
    },
    /// Plays several plans from right now, side by side, and changes nothing.
    Try {
        #[serde(default = "main_game")]
        game: String,
        plans: Vec<Vec<Step>>,
    },
    /// Looks for a way to reach a place, or for the most speed or height.
    Search {
        #[serde(default = "main_game")]
        game: String,
        goal: search::Goal,
        #[serde(default = "four")]
        seconds: f32,
        #[serde(default = "two_thousand")]
        tries: u32,
        #[serde(default)]
        play: bool,
    },
    Save {
        #[serde(default = "main_game")]
        game: String,
        #[serde(default = "main_game")]
        slot: String,
    },
    Load {
        #[serde(default = "main_game")]
        game: String,
        #[serde(default = "main_game")]
        slot: String,
    },
    /// Changes one number for this game only, such as "movement.jump.speed".
    Set {
        #[serde(default = "main_game")]
        game: String,
        path: String,
        value: Value,
    },
    /// Reads any part of the data files.
    Data { path: Option<String> },
    /// Everything there is to try out in the grey room, with its words.
    Things {
        #[serde(default = "main_game")]
        game: String,
    },
    /// Writes down everything done so far, to be played back in any frontend.
    Record {
        #[serde(default = "main_game")]
        game: String,
        path: String,
    },
    Reload,
    List,
    Close {
        #[serde(default = "main_game")]
        game: String,
    },
    Help,
}

fn main_game() -> String {
    "main".into()
}
fn first_map() -> String {
    "grey_room".into()
}
fn one() -> u64 {
    1
}
fn two() -> f32 {
    2.0
}
fn four() -> f32 {
    4.0
}
fn thirty() -> f32 {
    30.0
}
fn two_thousand() -> u32 {
    2000
}

impl Host {
    pub fn new(root: PathBuf) -> Result<Host, String> {
        let data = Arc::new(Data::load(&root)?);
        Ok(Host { root, data: RwLock::new(data), games: Default::default() })
    }

    pub fn data(&self) -> Arc<Data> {
        self.data.read().unwrap().clone()
    }

    /// Answers one line. Never fails: mistakes come back as {"error": ...}.
    pub fn answer(&self, line: &str) -> Value {
        let mut ask: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(e) => return json!({ "error": format!("not JSON: {e}") }),
        };
        let id = ask.as_object_mut().and_then(|o| o.remove("id"));
        let mut out = match serde_json::from_value::<Ask>(ask) {
            Ok(a) => self.handle(a).unwrap_or_else(|e| json!({ "error": e })),
            Err(e) => json!({ "error": e.to_string() }),
        };
        if let (Some(id), Some(o)) = (id, out.as_object_mut()) {
            o.insert("id".into(), id);
        }
        out
    }

    fn room(&self, name: &str) -> Result<Arc<Mutex<Room>>, String> {
        self.games.read().unwrap().get(name).cloned().ok_or(format!("no game \"{name}\", start one with op new"))
    }

    fn with(&self, name: &str, f: impl FnOnce(&mut Room) -> Result<Value, String>) -> Result<Value, String> {
        let room = self.room(name)?;
        // A crash in one request must not take the game with it.
        let mut r = room.lock().unwrap_or_else(|e| e.into_inner());
        f(&mut r)
    }

    fn handle(&self, ask: Ask) -> Result<Value, String> {
        match ask {
            Ask::New { game, map, seed, skill, weapon, long, with, run, give } => {
                let mut g = Game::new(self.data(), &map, seed)?;
                g.reports = Some(self.root.join("reports"));
                if let Some(s) = skill {
                    g.skill = Skill::named(&s)?;
                }
                if let Some(w) = weapon {
                    if !g.sim.data.weapons.contains_key(&w) {
                        return Err(format!("no weapon \"{w}\""));
                    }
                    g.tick(&[Command::Weapon(w)])?;
                }
                let night = sim::night::Night { long, with, ..Default::default() };
                night.known(&g.sim.data)?;
                let mut todo = vec![Command::Night(night)];
                if run {
                    todo.push(Command::Run(g.sim.arms.weapon.clone()));
                }
                for t in give {
                    let (what, rank) = sim::gifts::Thing::named(&g.sim.data, &g.sim.arms.weapon, &t)?;
                    todo.push(Command::Try { what, rank });
                }
                g.tick(&todo)?;
                g.forget();
                let seen = view::observe(&g);
                let room = Arc::new(Mutex::new(Room { game: g, saves: BTreeMap::new() }));
                self.games.write().unwrap().insert(game.clone(), room);
                Ok(json!({ "game": game, "now": seen }))
            }
            Ask::Act { game, steps } => self.with(&game, |r| {
                let g = &mut r.game;
                g.forget();
                let from = g.sim.tick;
                let end = pilot::run(g, &steps);
                let took = r2((g.sim.tick - from) as f32 / HZ as f32);
                let (done, ended) = match end {
                    Ok(e) => e,
                    // Broken games still answer, so the agent sees what led to it.
                    Err(e) if g.broken.is_some() => (0, format!("BROKEN: {e}")),
                    Err(e) => return Err(e),
                };
                Ok(json!({ "steps_done": done, "ended": ended, "took": took, "sum": g.summary(),
                           "events": view::events(g), "now": view::observe(g) }))
            }),
            Ask::Observe { game } => self.with(&game, |r| Ok(view::observe(&r.game))),
            Ask::Map { game, cell, radius } => {
                self.with(&game, |r| Ok(view::map(&r.game, cell.clamp(0.25, 20.0), radius)))
            }
            Ask::Try { game, plans } => {
                let start = self.with_game(&game)?;
                let out = search::each(plans.len(), |i| {
                    let mut g = start.clone();
                    g.forget();
                    let from = g.sim.tick;
                    let end = pilot::run(&mut g, &plans[i]);
                    let mut v = g.summary();
                    v["took"] = json!(r2((g.sim.tick - from) as f32 / HZ as f32));
                    v["ended"] = json!(match end {
                        Ok((_, e)) => e,
                        Err(e) => format!("ERROR: {e}"),
                    });
                    v["lap"] = json!(g.sim.lap.last.map(|t| t as f32 / HZ as f32).filter(|_| g
                        .log
                        .iter()
                        .any(|e| matches!(e.1, sim::Event::Lap { .. }))));
                    v
                });
                Ok(json!({ "plans": out }))
            }
            Ask::Search { game, goal, seconds, tries, play } => {
                let start = self.with_game(&game)?;
                let found = search::search(&start, &goal, seconds.clamp(0.2, 20.0), tries.clamp(1, 200_000));
                if play {
                    self.with(&game, |r| {
                        r.game.forget();
                        for i in &found.inputs {
                            r.game.hands = *i;
                            r.game.tick(&[])?;
                        }
                        Ok(Value::Null)
                    })?;
                }
                Ok(found.json())
            }
            Ask::Save { game, slot } => self.with(&game, |r| {
                r.saves.insert(slot.clone(), r.game.clone());
                Ok(json!({ "saved": slot }))
            }),
            Ask::Load { game, slot } => self.with(&game, |r| {
                r.game = r.saves.get(&slot).cloned().ok_or(format!("nothing saved as \"{slot}\""))?;
                Ok(json!({ "loaded": slot, "now": view::observe(&r.game) }))
            }),
            Ask::Set { game, path, value } => self.with(&game, |r| {
                let mut raw = r.game.sim.data.raw.clone();
                let was = put(&mut raw, &path, &value)?;
                let data = Data::from_table(raw, r.game.sim.data.mods.clone())?;
                r.game.sim.set_data(Arc::new(data))?;
                Ok(json!({ "path": path, "was": was, "now": value,
                           "note": "only in this game. A recording made after this won't play back the same with the normal files" }))
            }),
            Ask::Data { path } => {
                let data = self.data();
                let mut v = &toml::Value::Table(data.raw.clone());
                let whole = v.clone();
                v = &whole;
                for k in path.iter().flat_map(|p| p.split('.')).filter(|k| !k.is_empty()) {
                    v = v.get(k).ok_or(format!("there is no \"{k}\""))?;
                }
                match path {
                    // The whole tree is long, so only names.
                    None => Ok(json!({ "files": names(&data.raw), "mods": data.mods })),
                    Some(p) => Ok(json!({ "path": p, "value": v })),
                }
            }
            Ask::Things { game } => self.with(&game, |r| Ok(view::things(&r.game))),
            Ask::Record { game, path } => self.with(&game, |r| {
                let text = serde_json::to_string(&json!({ "replay": r.game.replay })).unwrap();
                std::fs::write(&path, text).map_err(|e| format!("{path}: {e}"))?;
                Ok(json!({ "written": path, "ticks": r.game.replay.ticks() }))
            }),
            Ask::Reload => {
                let data = Arc::new(Data::load(&self.root)?);
                *self.data.write().unwrap() = data.clone();
                let rooms: Vec<_> = self.games.read().unwrap().values().cloned().collect();
                for r in rooms {
                    r.lock().unwrap_or_else(|e| e.into_inner()).game.sim.set_data(data.clone())?;
                }
                Ok(json!({ "reloaded": true, "mods": data.mods }))
            }
            Ask::List => {
                let games = self.games.read().unwrap();
                let list: Vec<Value> = games
                    .iter()
                    .map(|(n, r)| match r.try_lock() {
                        Ok(r) => json!({ "game": n, "map": r.game.sim.map, "time": r2(r.game.sim.seconds()), "broken": r.game.broken }),
                        Err(_) => json!({ "game": n, "busy": true }),
                    })
                    .collect();
                Ok(json!({ "games": list }))
            }
            Ask::Close { game } => {
                self.games.write().unwrap().remove(&game).ok_or(format!("no game \"{game}\""))?;
                Ok(json!({ "closed": game }))
            }
            Ask::Help => Ok(json!({
                "ops": ["new", "act", "observe", "map", "try", "search", "save", "load", "set", "data", "things", "record", "reload", "list", "close"],
                "steps": pilot::HELP, "more": "docs/HEADLESS.md",
            })),
        }
    }

    fn with_game(&self, name: &str) -> Result<Game, String> {
        let room = self.room(name)?;
        let mut g = room.lock().unwrap_or_else(|e| e.into_inner()).game.clone();
        g.reports = None;
        g.replay = Replay::new(&g.sim.map, g.sim.seed);
        Ok(g)
    }
}

/// Changes a value that is already there, keeping its type.
fn put(raw: &mut toml::Table, path: &str, value: &Value) -> Result<toml::Value, String> {
    let mut keys: Vec<&str> = path.split('.').collect();
    let last = keys.pop().unwrap_or_default();
    let mut t = raw;
    for k in keys {
        t = t.get_mut(k).and_then(|v| v.as_table_mut()).ok_or(format!("there is no \"{k}\" in {path}"))?;
    }
    let old = t.get(last).cloned().ok_or(format!("there is no \"{last}\" in {path}"))?;
    let new = match (&old, value) {
        (toml::Value::Float(_), Value::Number(n)) => toml::Value::Float(n.as_f64().unwrap_or(0.0)),
        _ => toml::Value::try_from(value).map_err(|e| e.to_string())?,
    };
    if !old.same_type(&new) {
        return Err(format!("{path} is a {}, not a {}", old.type_str(), new.type_str()));
    }
    t.insert(last.into(), new);
    Ok(old)
}

fn names(t: &toml::Table) -> Value {
    t.iter()
        .map(|(k, v)| match (k.as_str(), v) {
            ("weapons" | "enemies" | "maps", toml::Value::Table(t)) => {
                (k.clone(), json!(t.keys().collect::<Vec<_>>()))
            }
            _ => (k.clone(), json!("file")),
        })
        .collect::<serde_json::Map<_, _>>()
        .into()
}
