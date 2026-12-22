//! Movement is hard to reason about, so instead of thinking an agent can try.
//! `search` plays thousands of short random plans, keeps the good ones and changes them a little.

use crate::game::{Game, r1, r2, round3};
use serde::Deserialize;
use serde_json::{Value, json};
use sim::{HZ, Input, Rng, Vec3, angles_to};
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Goal {
    /// Stand on, or pass within a metre of, this point.
    Reach([f32; 3]),
    Speed,
    Height,
}

#[derive(Clone, Copy)]
struct Part {
    ticks: u32,
    turn: f32,
    x: f32,
    z: f32,
    buttons: u8,
}

pub struct Found {
    goal: Goal,
    score: f32,
    reached: bool,
    ticks: usize,
    tries: u32,
    pub inputs: Vec<Input>,
    end: Vec3,
    top_speed: f32,
    top_height: f32,
}

impl Found {
    pub fn json(&self) -> Value {
        let mut steps: Vec<Value> = vec![];
        let mut i = 0;
        while i < self.inputs.len() {
            let a = self.inputs[i];
            let n = self.inputs[i..].iter().take_while(|b| **b == a).count();
            let hold: Vec<&str> = [(Input::JUMP, "jump"), (Input::SLIDE, "slide"), (Input::ATTACK, "attack"), (Input::SECOND, "second")]
                .into_iter()
                .filter(|(b, _)| a.has(*b))
                .map(|b| b.1)
                .collect();
            // Full precision, so playing the steps again lands in the same place.
            steps.push(json!({ "ticks": n, "x": a.x, "z": a.z, "yaw": a.yaw.to_degrees(), "hold": hold }));
            i += n;
        }
        let mut v = json!({ "seconds": r2(self.ticks as f32 / HZ as f32), "end": round3(self.end), "top_speed": r1(self.top_speed),
                            "top_height": r1(self.top_height), "tries": self.tries, "steps": steps });
        match self.goal {
            Goal::Reach(_) => {
                v["reached"] = json!(self.reached);
                if !self.reached {
                    v["closest_metres"] = json!(r1(-self.score));
                }
            }
            _ => v["best"] = json!(r1(self.score)),
        }
        v
    }
}

pub fn threads() -> usize {
    std::thread::available_parallelism().map_or(4, |n| n.get())
}

/// Does `n` jobs on all cores and gives the results in order.
pub fn each<T: Send>(n: usize, job: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let mut all: Vec<(usize, T)> = std::thread::scope(|s| {
        let hands: Vec<_> = (0..threads().min(n.max(1)))
            .map(|_| {
                s.spawn(|| {
                    let mut out = vec![];
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= n {
                            return out;
                        }
                        out.push((i, job(i)));
                    }
                })
            })
            .collect();
        hands.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    all.sort_by_key(|a| a.0);
    all.into_iter().map(|a| a.1).collect()
}

fn random_part(r: &mut Rng) -> Part {
    let buttons = match r.next_u32() % 8 {
        0..=2 => 0,
        3 | 4 => Input::SLIDE,
        5 | 6 => Input::JUMP,
        _ => Input::JUMP | Input::SLIDE,
    };
    Part {
        ticks: (r.range(0.04, 0.5) * HZ as f32) as u32,
        turn: if r.unit() < 0.5 { 0.0 } else { r.range(-0.9, 0.9) },
        x: [0.0, 0.0, 0.0, -1.0, 1.0][r.next_u32() as usize % 5],
        z: [1.0, 1.0, 1.0, 1.0, 0.0, -1.0][r.next_u32() as usize % 6],
        buttons,
    }
}

fn change(plan: &[Part], r: &mut Rng, length: u32) -> Vec<Part> {
    let mut p = plan.to_vec();
    for _ in 0..1 + r.next_u32() % 3 {
        let i = r.next_u32() as usize % p.len();
        match r.next_u32() % 6 {
            0 => p[i] = random_part(r),
            1 => p.insert(i, random_part(r)),
            2 if p.len() > 1 => {
                p.remove(i);
            }
            3 => p[i].turn += r.range(-0.25, 0.25),
            4 => p[i].ticks = (p[i].ticks as f32 * r.range(0.6, 1.6)).max(1.0) as u32,
            _ => p[i].ticks = (p[i].ticks as i32 + r.range(-4.0, 5.0) as i32).max(1) as u32,
        }
    }
    while p.iter().map(|p| p.ticks).sum::<u32>() < length {
        p.push(random_part(r));
    }
    p
}

pub fn search(start: &Game, goal: &Goal, seconds: f32, tries: u32) -> Found {
    let length = (seconds * HZ as f32) as u32;
    // Towards the goal, or where the player looks.
    let yaw = match goal {
        Goal::Reach(p) => angles_to(Vec3::from_array(*p) - start.sim.player.pos).0,
        _ => start.hands.yaw,
    };
    // Always the same number, so a search gives the same answer on any computer.
    let groups = 12;
    let per = tries.div_ceil(groups as u32);
    let best = each(groups, |k| {
        let mut r = Rng::new(start.sim.tick * 977 + k as u64 + 1);
        let mut top: Vec<(f32, Vec<Part>)> = vec![];
        for i in 0..per {
            let plan = if top.is_empty() || i < per / 5 {
                change(&[random_part(&mut r)], &mut r, length)
            } else {
                let from = (r.unit() * r.unit() * top.len() as f32) as usize;
                change(&top[from].1, &mut r, length)
            };
            let score = play(start, goal, yaw, &plan, length, None).0;
            if top.len() < 12 || score > top.last().unwrap().0 {
                let at = top.partition_point(|t| t.0 >= score);
                top.insert(at, (score, plan));
                top.truncate(12);
            }
        }
        top.swap_remove(0)
    })
    .into_iter()
    .max_by(|a, b| a.0.total_cmp(&b.0))
    .unwrap();

    let mut inputs = vec![];
    let (score, g) = play(start, goal, yaw, &best.1, length, Some(&mut inputs));
    Found {
        reached: matches!(goal, Goal::Reach(_)) && score > 0.0,
        goal: goal.clone(),
        score,
        ticks: inputs.len(),
        tries: per * groups as u32,
        inputs,
        end: g.player.pos,
        top_speed: score_speed(&g),
        top_height: g.player.pos.y,
    }
}

fn score_speed(g: &sim::Sim) -> f32 {
    g.player.speed()
}

/// Higher is better. Reaching a place gives more than 0, sooner is better. Missing it gives minus the distance.
fn play(start: &Game, goal: &Goal, yaw: f32, plan: &[Part], length: u32, mut keep: Option<&mut Vec<Input>>) -> (f32, sim::Sim) {
    let mut s = start.sim.clone();
    let mut best = f32::MIN;
    let mut input = Input { yaw, ..start.hands };
    let mut t = 0;
    for p in plan {
        input.yaw += p.turn;
        (input.x, input.z, input.buttons) = (p.x, p.z, p.buttons);
        for _ in 0..p.ticks {
            if t >= length {
                return (best, s);
            }
            t += 1;
            let i = input.clean();
            s.step(&i, &[]);
            if let Some(k) = keep.as_deref_mut() {
                k.push(i);
            }
            match goal {
                Goal::Reach(at) => {
                    let d = s.player.pos.distance(Vec3::from_array(*at));
                    if d < 1.0 {
                        return (1.0 + (length - t) as f32, s);
                    }
                    best = best.max(-d);
                }
                Goal::Speed => best = best.max(s.player.speed()),
                Goal::Height => best = best.max(s.player.pos.y),
            }
        }
    }
    (best, s)
}
