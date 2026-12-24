//! One headless game: the rules, plus a recording of everything that was done.

use serde_json::{Value, json};
use sim::replay::Replay;
use sim::{Command, Data, Event, Input, Sim, Vec3};
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Clone)]
pub struct Game {
    pub sim: Sim,
    pub replay: Replay,
    /// What the hands are doing. Stays between requests, like real hands.
    pub hands: Input,
    pub skill: Skill,
    pub log: Vec<(f32, Event)>,
    pub top_speed: f32,
    pub top_height: f32,
    /// Set when something impossible happened. The game stops there.
    pub broken: Option<String>,
    /// Where to write a report if it breaks. Tries and searches don't write any.
    pub reports: Option<PathBuf>,
    /// These come with the next step. They are in the recording like everything else.
    pub todo: Vec<Command>,
}

/// How good the player's hands are. Ready-made steps get this much random error.
#[derive(Clone, Copy, Debug)]
pub struct Skill {
    pub aim_degrees: f32,
    pub timing_ms: f32,
    pub turn_speed: f32,
    /// Seconds before it attacks somebody new.
    pub think: f32,
}

impl Skill {
    pub fn named(name: &str) -> Result<Skill, String> {
        Ok(match name {
            "perfect" => Skill { aim_degrees: 0.0, timing_ms: 0.0, turn_speed: 2000.0, think: 0.0 },
            "good" => Skill { aim_degrees: 1.5, timing_ms: 45.0, turn_speed: 700.0, think: 0.0 },
            "new" => Skill { aim_degrees: 5.0, timing_ms: 130.0, turn_speed: 260.0, think: 0.0 },
            // Fitted to João's first five runs: about 0.55 kills a second.
            "human" => Skill { aim_degrees: 6.0, timing_ms: 110.0, turn_speed: 300.0, think: 1.1 },
            _ => return Err(format!("no skill \"{name}\", use perfect, good, new or human")),
        })
    }
}

impl Game {
    pub fn new(data: Arc<Data>, map: &str, seed: u64) -> Result<Game, String> {
        let sim = Sim::new(data, map, seed)?;
        Ok(Game {
            hands: Input { yaw: sim.player.yaw, ..Default::default() },
            replay: Replay::new(map, seed),
            sim,
            skill: Skill::named("perfect")?,
            log: vec![],
            top_speed: 0.0,
            top_height: f32::MIN,
            broken: None,
            reports: None,
            todo: vec![],
        })
    }

    /// Starts a new set of notes, usually once per request.
    pub fn forget(&mut self) {
        self.log.clear();
        self.top_speed = self.sim.player.speed();
        self.top_height = self.sim.player.pos.y;
    }

    pub fn tick(&mut self, commands: &[Command]) -> Result<(), String> {
        if let Some(b) = &self.broken {
            return Err(b.clone());
        }
        let input = self.hands.clean();
        let mut all = std::mem::take(&mut self.todo);
        all.extend_from_slice(commands);
        let commands = &all[..];
        self.replay.add(&input, commands);
        self.sim.step(&input, commands);
        if self.sim.events.iter().any(|e| matches!(e, Event::Room { .. })) {
            // Arriving somewhere decides where you look.
            (self.hands.yaw, self.hands.pitch) = (self.sim.player.yaw, 0.0);
        }
        let t = self.sim.seconds();
        for e in &self.sim.events {
            if !matches!(e, Event::Line { .. } | Event::LeftGround | Event::Attack { .. }) {
                self.log.push((t, e.clone()));
            }
        }
        self.top_speed = self.top_speed.max(self.sim.player.speed());
        self.top_height = self.top_height.max(self.sim.player.pos.y);
        if let Err(e) = self.sim.check() {
            let mut text = e.clone();
            if let Some(dir) = &self.reports {
                match report(dir, &e, &self.replay) {
                    Ok((path, new)) => {
                        text += &format!(" ({} report: {})", if new { "new" } else { "known" }, path.display())
                    }
                    Err(e) => text += &format!(" (the report couldn't be written: {e})"),
                }
            }
            self.broken = Some(text.clone());
            return Err(text);
        }
        Ok(())
    }

    pub fn summary(&self) -> Value {
        let p = &self.sim.player;
        json!({
            "at": round3(p.pos), "speed": r1(p.speed()), "top_speed": r1(self.top_speed), "top_height": r1(self.top_height),
            "on_ground": p.on_ground,
            "kills": self.log.iter().filter(|e| matches!(e.1, Event::Kill { .. })).count(),
            "bounces": self.log.iter().filter(|e| matches!(e.1, Event::Bounce { .. })).count(),
            "perfect_landings": self.log.iter().filter(|e| matches!(e.1, Event::Timing { good: true, .. })).count(),
        })
    }
}

/// Saves a recording of a broken game. The same fault is only written once.
pub fn report(dir: &Path, message: &str, replay: &Replay) -> Result<(PathBuf, bool), String> {
    // Numbers change every time, so they don't count when telling faults apart.
    let kind: String = message.chars().filter(|c| !c.is_ascii_digit() && !"-.".contains(*c)).collect();
    let h = kind.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3));
    let path = dir.join(format!("{:08x}.json", h as u32));
    if path.exists() {
        return Ok((path, false));
    }
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let v = json!({ "problem": message, "tick": replay.ticks(), "replay": replay });
    std::fs::write(&path, v.to_string()).map_err(|e| e.to_string())?;
    Ok((path, true))
}

pub fn r1(v: f32) -> f64 {
    (v as f64 * 10.0).round() / 10.0
}
pub fn r2(v: f32) -> f64 {
    (v as f64 * 100.0).round() / 100.0
}
pub fn round3(v: Vec3) -> [f64; 3] {
    v.to_array().map(r2)
}
