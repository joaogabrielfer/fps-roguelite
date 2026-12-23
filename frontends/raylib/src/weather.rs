//! Weather that changes during a run. It only adds to what you picked on the Picture page, slowly, and most of the time
//! it adds nothing. The numbers are in data/weather.toml.

use sim::Sim;
use sim::run::Phase;
use toml::{Table, Value};

/// What it adds, by the names of the picture lab, and how much of a storm it is. The first three dry slowly.
const NAMES: [(&str, &str); 6] = [("water", "puddles"), ("water", "damp"), ("dirt", "amount"), ("dirt", "gravel"), ("rain", "amount"), ("dust", "amount")];
/// How many of those are on the ground.
const GROUND: usize = 4;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Sky {
    adds: [f32; NAMES.len()],
    /// 1 in a storm, -1 on a dry night.
    pub storm: f32,
    /// Lightning far away: how bright it is right now, and where, as a direction on the ground.
    pub bolt: f32,
    pub from: [f32; 2],
}
impl Sky {
    pub fn add(&self, id: &str, key: &str) -> f32 {
        NAMES.iter().position(|n| *n == (id, key)).map_or(0.0, |i| self.adds[i])
    }
}

#[derive(Default)]
pub struct Weather {
    pub now: Sky,
    /// Which run and which street it was thrown for, what came of it, and when it starts.
    street: Option<(u64, u32)>,
    kind: Option<String>,
    after: f32,
    t: f32,
    /// Seconds to the next lightning, or since it began if it's below zero.
    next: f32,
    bolts: u32,
    /// What the rules know of the water on the ground.
    told: f32,
}

fn number(t: &Table, k: &str, or: f32) -> f32 {
    match t.get(k) {
        Some(Value::Float(f)) => *f as f32,
        Some(Value::Integer(i)) => *i as f32,
        _ => or,
    }
}

impl Weather {
    /// What comes in this street of this run. Always the same for the same run.
    fn throw(t: &Table, seed: u64, room: u32) -> (Option<String>, f32) {
        let mut rng = sim::Rng::new(seed ^ (room as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let after = t.get("after").and_then(Value::as_array).map(|a| a.iter().map(|v| v.as_float().or(v.as_integer().map(|i| i as f64)).unwrap_or(0.0) as f32).collect::<Vec<_>>()).unwrap_or_default();
        let after = rng.range(after.first().copied().unwrap_or(0.0), after.last().copied().unwrap_or(1.0).max(0.1));
        let mut x = rng.unit();
        for (name, k) in t.get("kinds").and_then(Value::as_table).into_iter().flatten() {
            let Some(k) = k.as_table() else { continue };
            x -= number(k, "chance", 0.0);
            if x < 0.0 {
                // One that can't come yet is nothing, and doesn't make the others more likely.
                return ((room + 1) as f32 >= number(k, "from", 1.0)).then(|| name.clone()).map_or((None, after), |n| (Some(n), after));
            }
        }
        (None, after)
    }

    /// How wet the ground got, if the rules don't know it yet. Only what the weather brings counts.
    pub fn wet(&mut self) -> Option<f32> {
        let now = (self.now.adds[0].max(0.0) * 2.0).min(1.0);
        let new = (now - self.told).abs() > 0.05 || now == 0.0 && self.told > 0.0;
        new.then(|| {
            self.told = now;
            now
        })
    }

    /// Now and then the clouds light up from inside, far away. Two soft breaths of light, never a flash.
    fn lightning(&mut self, dt: f32) {
        self.now.bolt = 0.0;
        if self.now.storm < 0.6 {
            self.next = self.next.max(3.0);
            return;
        }
        self.next -= dt;
        let t = -self.next;
        if t < 0.0 {
            return;
        }
        let breath = |t: f32, long: f32| if t < 0.0 { 0.0 } else { (t * 9.0).min(1.0) * (-t / long).exp() };
        self.now.bolt = (breath(t, 0.22) * 0.55 + breath(t - 0.34, 0.45)) * self.now.storm;
        if t > 2.6 {
            self.bolts += 1;
            let mut rng = sim::Rng::new(self.bolts as u64 * 7919 + 5);
            self.next = rng.range(8.0, 24.0);
            let a = rng.range(0.0, std::f32::consts::TAU);
            self.now.from = [a.sin(), a.cos()];
        }
    }

    /// Call it every frame of the game. `on` is what's picked in the menu.
    pub fn update(&mut self, sim: &Sim, on: bool, dt: f32) {
        let Some(t) = sim.data.raw.get("weather").and_then(Value::as_table) else { return };
        let Some(r) = sim.run.as_ref().filter(|r| on && !r.practice) else {
            *self = Weather { told: self.told, ..Weather::default() };
            return;
        };
        let street = Some((sim.seed, r.room));
        if self.street != street {
            if self.street.is_none_or(|s| s.0 != sim.seed) {
                *self = Weather { told: self.told, ..Weather::default() };
            }
            (self.street, self.t) = (street, 0.0);
            (self.kind, self.after) = Weather::throw(t, sim.seed, r.room);
        }
        if r.phase == Phase::Fight {
            self.t += dt;
        }
        // Where nobody fights it's always as you picked it.
        let calm = sim.map_def().room.as_ref().is_some_and(|m| m.stall.is_some());
        let kind = self.kind.as_ref().filter(|_| self.t > self.after && !calm).and_then(|k| t.get("kinds")?.get(k)?.as_table());
        self.go(kind, number(t, "comes", 14.0), number(t, "dries", 60.0), dt);
        self.lightning(dt);
    }

    fn go(&mut self, kind: Option<&Table>, comes: f32, dries: f32, dt: f32) {
        let step = |now: f32, to: f32, long: f32| now + (to - now) * (1.0 - (-dt / long.max(0.01) * 2.0).exp());
        for (i, (id, key)) in NAMES.iter().enumerate() {
            let to = kind.map_or(0.0, |k| number(k, if *key == "amount" { id } else { key }, 0.0));
            // Water comes with the rain and goes much slower.
            let long = if i < GROUND && to < self.now.adds[i] { dries } else { comes };
            self.now.adds[i] = step(self.now.adds[i], to, long);
        }
        self.now.storm = step(self.now.storm, kind.map_or(0.0, |k| number(k, "storm", 0.0)), comes);
    }

    /// This one, all there already. For pictures and the console.
    pub fn set(&mut self, sim: &Sim, name: &str) -> Result<(), String> {
        let kinds = sim.data.raw.get("weather").and_then(|t| t.get("kinds")).and_then(Value::as_table).ok_or("data/weather.toml is missing")?;
        let kind = if name == "mine" { None } else { Some(kinds.get(name).and_then(Value::as_table).ok_or_else(|| format!("Weather: mine, {}", kinds.keys().cloned().collect::<Vec<_>>().join(", ")))?) };
        self.now = Sky { from: [0.5, -0.87], ..Sky::default() };
        self.go(kind, 0.01, 0.01, 1.0);
        self.street = sim.run.as_ref().map(|r| (sim.seed, r.room));
        (self.kind, self.after, self.t) = (kind.map(|_| name.to_string()), 0.0, 1.0);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn most_of_the_time_it_is_as_you_picked_it() {
        let data = sim::Data::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))).unwrap();
        let t = data.raw.get("weather").unwrap().as_table().unwrap().clone();
        let (comes, dries) = (number(&t, "comes", 0.0), number(&t, "dries", 0.0));
        let (mut same, mut all, mut storms) = (0, 0, 0);
        let runs = 600;
        for seed in 0..runs {
            let mut w = Weather::default();
            let mut had = false;
            for room in 0..8 {
                let (kind, after) = Weather::throw(&t, seed * 7919 + 3, room);
                had |= kind.as_deref() == Some("storm");
                // A street takes about a minute.
                for i in 0..65 {
                    let k = kind.as_ref().filter(|_| i as f32 > after).and_then(|k| t["kinds"][k].as_table());
                    w.go(k, comes, dries, 1.0);
                    all += 1;
                    same += (w.now.adds.iter().all(|a| a.abs() < 0.12)) as u32;
                }
            }
            storms += had as u32;
        }
        let (share, storms) = (same as f32 / all as f32, storms as f32 / runs as f32);
        assert!((0.70..0.82).contains(&share), "{share} of the time as picked");
        assert!((0.08..0.30).contains(&storms), "a storm in {storms} of the runs");
        println!("{share} as picked, a storm in {storms} of the runs");
    }

    #[test]
    fn it_never_jumps() {
        let t: Table = "rain = 1.2\npuddles = 0.5\n".parse().unwrap();
        let mut w = Weather::default();
        for _ in 0..600 {
            let was = w.now;
            w.go(Some(&t), 14.0, 55.0, 1.0 / 60.0);
            assert!(w.now.adds.iter().zip(was.adds).all(|(a, b)| (a - b).abs() < 0.004));
        }
        assert!(w.now.add("rain", "amount") > 0.5 && w.now.add("water", "puddles") > 0.2 && w.now.add("glow", "amount") == 0.0);
    }
}
