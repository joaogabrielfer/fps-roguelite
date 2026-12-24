//! A recorded game: where it started and what the hands did. Playing it back gives the same game.

use crate::{Command, Data, HZ, Input, Sim};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Replay {
    pub map: String,
    pub seed: u64,
    pub runs: Vec<Run>,
}

/// The same input, held for a number of ticks. Commands happen on the first.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Run {
    pub ticks: u32,
    pub input: Input,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub commands: Vec<Command>,
}

impl Replay {
    pub fn new(map: &str, seed: u64) -> Self {
        Replay { map: map.into(), seed, runs: vec![] }
    }

    pub fn add(&mut self, input: &Input, commands: &[Command]) {
        match self.runs.last_mut() {
            Some(r) if r.input == *input && commands.is_empty() => r.ticks += 1,
            _ => self.runs.push(Run { ticks: 1, input: *input, commands: commands.to_vec() }),
        }
    }

    pub fn ticks(&self) -> u64 {
        self.runs.iter().map(|r| r.ticks as u64).sum()
    }

    /// Plays it all. `each` sees the game after every tick and can stop it by returning false.
    pub fn play(&self, data: Arc<Data>, mut each: impl FnMut(&Sim) -> bool) -> Result<Sim, String> {
        let mut sim = Sim::new(data, &self.map, self.seed)?;
        for r in &self.runs {
            for i in 0..r.ticks {
                sim.step(&r.input, if i == 0 { &r.commands } else { &[] });
                if !each(&sim) {
                    return Ok(sim);
                }
            }
        }
        Ok(sim)
    }
}

/// Where a recording comes from, and what it needs to play back the same.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct About {
    /// A person or a bot, and how good that bot was.
    pub by: String,
    /// The rules and the numbers it was made with. `commit` is the last one before that build, to find them again.
    pub rules: String,
    pub numbers: String,
    pub commit: String,
    pub weapon: String,
    /// How it ended, where, and after how long.
    pub end: String,
    pub fights: u32,
    pub seconds: f32,
    pub kills: u32,
    /// The game at its last step. If playing it back ends in another one, something is different.
    pub fingerprint: String,
    /// Numbers were changed while it went on, so it can't be played back.
    pub changed: bool,
    /// The console or slow motion helped.
    pub helped: bool,
    /// Seconds since 1970.
    pub when: u64,
}

/// Which rules this program has.
pub const RULES: &str = env!("SIM_RULES");
pub const COMMIT: &str = env!("SIM_COMMIT");

/// Everything in the data files that the rules look at. What is only seen or heard doesn't count.
pub fn numbers(data: &Data) -> String {
    let mut raw = data.raw.clone();
    for k in ["look", "picture", "feel", "sound", "controls", "mounts", "hands", "weather"] {
        raw.remove(k);
    }
    // Folders with only pictures or sounds in them.
    raw.retain(|_, v| v.as_table().is_none_or(|t| !t.is_empty()));
    let text = toml::to_string(&raw).unwrap_or_default();
    format!("{:016x}", text.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3)))
}

impl About {
    /// What can be read off a game.
    pub fn of(sim: &Sim, by: &str) -> About {
        let run = sim.run.as_ref();
        About {
            by: by.into(),
            rules: RULES.into(),
            numbers: numbers(&sim.data),
            commit: COMMIT.into(),
            weapon: sim.arms.weapon.clone(),
            end: match run.map(|r| r.phase) {
                Some(crate::run::Phase::Over(e)) => format!("{e:?}").to_lowercase(),
                _ => "stopped".into(),
            },
            fights: run.map_or(0, |r| r.fights),
            seconds: sim.seconds(),
            kills: run.map_or(0, |r| r.kills),
            fingerprint: format!("{:016x}", sim.fingerprint()),
            ..Default::default()
        }
    }
    /// Whether this program plays it back the same.
    pub fn fits(&self, data: &Data) -> bool {
        !self.changed && self.rules == RULES && self.numbers == numbers(data)
    }
}

/// The first line of a packed recording.
const PACKED: &[u8] = b"carnival recording 1\n";
const WALK: u8 = 1;
const YAW: u8 = 2;
const PITCH: u8 = 4;
const BUTTONS: u8 = 8;
const LONG: u8 = 16;
const ORDERS: u8 = 32;

impl Replay {
    /// Small enough to keep every run: after two lines of text only what changed from one step to the next.
    pub fn pack(&self, about: &About) -> Vec<u8> {
        let mut out = PACKED.to_vec();
        let head = serde_json::json!({ "about": about, "map": self.map, "seed": self.seed });
        out.extend(head.to_string().bytes());
        out.push(b'\n');
        let mut was = Input::default();
        for r in &self.runs {
            let i = r.input;
            let same = |a: f32, b: f32| a.to_bits() == b.to_bits();
            let set = |yes: bool, bit: u8| if yes { bit } else { 0 };
            out.push(
                set(!same(i.x, was.x) || !same(i.z, was.z), WALK)
                    | set(!same(i.yaw, was.yaw), YAW)
                    | set(!same(i.pitch, was.pitch), PITCH)
                    | set(i.buttons != was.buttons, BUTTONS)
                    | set(r.ticks != 1, LONG)
                    | set(!r.commands.is_empty(), ORDERS),
            );
            let flags = *out.last().unwrap();
            if flags & WALK != 0 {
                out.extend(i.x.to_le_bytes());
                out.extend(i.z.to_le_bytes());
            }
            if flags & YAW != 0 {
                out.extend(i.yaw.to_le_bytes());
            }
            if flags & PITCH != 0 {
                out.extend(i.pitch.to_le_bytes());
            }
            if flags & BUTTONS != 0 {
                out.push(i.buttons);
            }
            if flags & LONG != 0 {
                out.extend(r.ticks.to_le_bytes());
            }
            if flags & ORDERS != 0 {
                let text = serde_json::to_vec(&r.commands).unwrap_or_default();
                out.extend((text.len() as u32).to_le_bytes());
                out.extend(text);
            }
            was = i;
        }
        out
    }

    /// Reads a packed recording, or one in JSON from a report.
    pub fn read(bytes: &[u8]) -> Result<(Option<About>, Replay), String> {
        let Some(rest) = bytes.strip_prefix(PACKED) else {
            let mut v: serde_json::Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
            return Ok((None, serde_json::from_value(v["replay"].take()).map_err(|e| e.to_string())?));
        };
        let end = rest.iter().position(|b| *b == b'\n').ok_or("it stops in its first lines")?;
        let head: serde_json::Value = serde_json::from_slice(&rest[..end]).map_err(|e| e.to_string())?;
        let about = serde_json::from_value(head["about"].clone()).map_err(|e| e.to_string())?;
        let mut out = Replay::new(head["map"].as_str().ok_or("no map")?, head["seed"].as_u64().ok_or("no seed")?);
        let mut rest = &rest[end + 1..];
        let mut was = Input::default();
        fn take<'a>(rest: &mut &'a [u8], n: usize) -> Result<&'a [u8], String> {
            let (a, b) = rest.split_at_checked(n).ok_or("it stops in the middle")?;
            *rest = b;
            Ok(a)
        }
        let real = |rest: &mut &[u8]| Ok::<_, String>(f32::from_le_bytes(take(rest, 4)?.try_into().unwrap()));
        let whole = |rest: &mut &[u8]| Ok::<_, String>(u32::from_le_bytes(take(rest, 4)?.try_into().unwrap()));
        while !rest.is_empty() {
            let flags = take(&mut rest, 1)?[0];
            if flags & WALK != 0 {
                (was.x, was.z) = (real(&mut rest)?, real(&mut rest)?);
            }
            if flags & YAW != 0 {
                was.yaw = real(&mut rest)?;
            }
            if flags & PITCH != 0 {
                was.pitch = real(&mut rest)?;
            }
            if flags & BUTTONS != 0 {
                was.buttons = take(&mut rest, 1)?[0];
            }
            let ticks = if flags & LONG != 0 { whole(&mut rest)? } else { 1 };
            let commands = if flags & ORDERS != 0 {
                let n = whole(&mut rest)? as usize;
                serde_json::from_slice(take(&mut rest, n)?).map_err(|e| e.to_string())?
            } else {
                vec![]
            };
            out.runs.push(Run { ticks, input: was, commands });
        }
        Ok((Some(about), out))
    }
}

/// Your best lap, to race against. It stores where you were, not what you pressed,
/// so it stays right even after the movement numbers change.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ghost {
    pub map: String,
    pub ticks: u32,
    /// Feet x, y, z, yaw, and 1 while low.
    pub path: Vec<[f32; 5]>,
}

impl Ghost {
    /// Ticks between two points of the path.
    pub const EVERY: u32 = HZ / 30;

    pub fn record(&mut self, sim: &Sim) {
        if sim.lap.ticks % Self::EVERY == 0 {
            let p = &sim.player;
            self.path.push([p.pos.x, p.pos.y, p.pos.z, p.yaw, p.low as u8 as f32]);
        }
    }

    pub fn at(&self, ticks: f32) -> Option<[f32; 5]> {
        let t = ticks / Self::EVERY as f32;
        let i = t.max(0.0) as usize;
        let (a, b) = (self.path.get(i)?, self.path.get(i + 1)?);
        let k = t - i as f32;
        let mut out = [0.0; 5];
        for j in 0..5 {
            out[j] = a[j] + (b[j] - a[j]) * k;
        }
        out[3] = a[3] + crate::angle_diff(b[3], a[3]) * k;
        Some(out)
    }
}
