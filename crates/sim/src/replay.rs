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
