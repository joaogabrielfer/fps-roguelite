//! Plays badly on purpose, a lot, looking for things that should never happen.

use crate::game::{Game, r1};
use crate::pilot::{self, Step, Target};
use crate::search::{each, threads};
use serde_json::{Value, json};
use sim::{Command, Data, Event, HZ, Input, Rng};
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

/// Ways to play. Each finds different faults.
pub const WAYS: [&str; 4] = ["masher", "runner", "fighter", "climber"];

pub fn fuzz(data: Arc<Data>, map: &str, games: usize, seconds: f32, seed: u64, reports: &Path) -> Result<Value, String> {
    // A wrong map name should fail once, not a thousand times.
    Game::new(data.clone(), map, 0)?;
    let from = Instant::now();
    let all = each(games, |i| {
        let mut g = Game::new(data.clone(), map, seed + i as u64).unwrap();
        g.reports = Some(reports.to_path_buf());
        let way = WAYS[i % WAYS.len()];
        let mut r = Rng::new(seed * 7919 + i as u64);
        let end = (seconds * HZ as f32) as u64;
        let mut fault = None;
        let mut kills = 0;
        let mut top = 0.0f32;
        // A room is played as a run, over and over.
        let room = g.sim.map_def().room.is_some();
        while g.sim.tick < end && fault.is_none() {
            g.forget();
            if room && g.sim.run.as_ref().is_none_or(|r| matches!(r.phase, sim::run::Phase::Over(_))) {
                let second = any_second(&g, &mut r);
                let steps: Vec<String> = g.sim.data.night.arm.iter().flat_map(|a| &a.step).map(|s| s.id.clone()).collect();
                let night = sim::night::Night { long: r.next_u32() as usize % 3, with: steps.into_iter().filter(|_| r.next_u32() % 3 == 0).collect(), seed: None, ..Default::default() };
                fault = g.tick(&[second, Command::Night(night), Command::Run(["whip", "shotgun", "revolver", "gauntlets"][r.next_u32() as usize % 4].into())]).err();
                // Not always from the first room, or the last ones are never seen.
                let maps: Vec<String> = g.sim.data.run.maps().into_iter().cloned().collect();
                let there = if r.next_u32() % 2 == 0 { Command::Room(r.next_u32() % 34) } else { Command::Visit(maps[r.next_u32() as usize % maps.len()].clone()) };
                fault = fault.or(g.tick(&[there]).err());
                for _ in 0..r.next_u32() % 7 {
                    let what = any_gift(&g, &mut r);
                    fault = fault.or(g.tick(&[Command::Give(what), Command::Talk]).err());
                }
            }
            while g.sim.run.as_ref().is_some_and(|r| !r.cards.is_empty()) && fault.is_none() {
                // Refuses now and then, and more often what costs something.
                let smith = g.sim.run.as_ref().is_some_and(|r| r.ask == sim::gifts::Ask::Smith);
                let c = if r.unit() < 0.25 {
                    Command::Leave
                } else if smith && r.unit() < 0.7 {
                    any_work(&g, &mut r)
                } else {
                    Command::Pick(r.next_u32() as usize % 5)
                };
                fault = g.tick(&[c]).err();
            }
            // Without a run there is all of it to try out.
            if !g.sim.in_run() && r.unit() < 0.4 {
                let c = any_try(&g, &mut r);
                fault = fault.or(g.tick(&[c]).err());
            }
            // Walks up to the stall or the smith.
            let keepers: Vec<_> = g.sim.map_def().room.iter().flat_map(|m| [m.stall, m.smith]).flatten().collect();
            if !keepers.is_empty() && r.unit() < 0.3 {
                let at = keepers[r.next_u32() as usize % keepers.len()].at;
                let step = Step { what: Some("go_to".into()), at: Some(vec![at.x, at.z]), near: Some(3.0), timeout: Some(8.0), ..Default::default() };
                fault = fault.or(pilot::run(&mut g, &[step]).err()).or(g.tick(&[Command::Talk]).err());
            }
            fault = fault.or(turn(&mut g, way, &mut r).err());
            kills += g.log.iter().filter(|e| matches!(e.1, Event::Kill { .. })).count();
            top = top.max(g.top_speed);
        }
        (way, g.sim.tick, kills, top, fault.map(|f| (seed + i as u64, f)))
    });
    let took = from.elapsed().as_secs_f32();
    let ticks: u64 = all.iter().map(|a| a.1).sum();
    let faults: Vec<_> = all.iter().filter_map(|a| a.4.as_ref().map(|f| (a.0, f))).collect();
    let mut by: Vec<Value> = vec![];
    for w in WAYS {
        let mine: Vec<_> = all.iter().filter(|a| a.0 == w).collect();
        if mine.is_empty() {
            continue;
        }
        by.push(json!({ "way": w, "games": mine.len(), "kills_each": r1(mine.iter().map(|a| a.2).sum::<usize>() as f32 / mine.len() as f32),
                        "top_speed": r1(mine.iter().fold(0.0, |m, a| m.max(a.3))) }));
    }
    Ok(json!({
        "games": games, "game_seconds": ticks / HZ as u64, "took_seconds": r1(took),
        "times_real_speed": (ticks as f32 / HZ as f32 / took).round(), "threads": threads(),
        "faults": faults.len(),
        "first_faults": faults.iter().take(10).map(|(w, (s, f))| json!({ "way": w, "seed": s, "problem": f })).collect::<Vec<_>>(),
        "ways": by,
    }))
}

/// Any version of any second attack.
fn any_second(g: &Game, r: &mut Rng) -> Command {
    let all: Vec<_> = g.sim.data.weapons.iter().flat_map(|(id, w)| w.others.keys().chain([&w.second_name]).map(move |n| (id, n))).collect();
    let (weapon, name) = all[r.next_u32() as usize % all.len()];
    Command::Second { weapon: weapon.clone(), name: name.clone() }
}

/// Any mask, stitch, part or item, whether it fits or not.
fn any_gift(g: &Game, r: &mut Rng) -> sim::gifts::Thing {
    use sim::gifts::Thing;
    let d = &g.sim.data;
    let run = g.sim.run.as_ref();
    let mut all = vec![Thing::Hook, Thing::Drink, Thing::Candles];
    all.extend(d.masks.keys().map(|m| Thing::Mask(m.clone())));
    all.extend(d.items.keys().map(|i| Thing::Item(i.clone())));
    all.extend(run.iter().filter_map(|r| d.parts.get(&r.weapon)).flat_map(|p| p.keys()).map(|p| Thing::Part(p.clone())));
    for m in run.iter().flat_map(|r| &r.masks) {
        all.extend(d.masks[&m.id].stitch.keys().map(|s| Thing::Stitch { mask: m.id.clone(), name: s.clone() }));
    }
    all[r.next_u32() as usize % all.len()].clone()
}

/// Anything one can do at the smith's.
fn any_work(g: &Game, r: &mut Rng) -> Command {
    let Some(run) = &g.sim.run else { return Command::Leave };
    let all: Vec<&String> = run.parts.iter().chain(&run.sack).collect();
    if all.is_empty() {
        return Command::Leave;
    }
    let mut any = || all[r.next_u32() as usize % all.len()].clone();
    let (part, other) = (any(), any());
    match r.next_u32() % 5 {
        0 => Command::Sell(part),
        1 => Command::TakeOff(part),
        2 => Command::PutOn { part, instead: None, at: None },
        _ => Command::PutOn { part, instead: Some(other), at: None },
    }
}

/// Anything one can do without a run.
fn any_try(g: &Game, r: &mut Rng) -> Command {
    let all = sim::gifts::everything(&g.sim);
    let c = all[r.next_u32() as usize % all.len()].card.clone();
    match r.next_u32() % 12 {
        0 | 1 => Command::TakeBack(c.what),
        2 => Command::MaskLevel { mask: g.sim.run.as_ref().and_then(|r| r.masks.first()).map_or("eel".into(), |m| m.id.clone()), level: r.next_u32() % 12 },
        3 => Command::Health(r.unit()),
        4 if r.unit() < 0.3 => Command::Bare,
        5 | 6 => any_work(g, r),
        _ => Command::Try { what: c.what, rank: c.rank },
    }
}

/// A second or so of playing.
fn turn(g: &mut Game, way: &str, r: &mut Rng) -> Result<(), String> {
    match way {
        "masher" => {
            for _ in 0..12 {
                g.hands.buttons = r.next_u32() as u8;
                g.hands.x = r.range(-1.0, 1.0);
                g.hands.z = r.range(-1.0, 1.0);
                g.hands.yaw += r.range(-2.0, 2.0);
                g.hands.pitch = r.range(-1.5, 1.5);
                for _ in 0..1 + r.next_u32() % 20 {
                    g.tick(&[])?;
                }
            }
            if r.unit() < 0.1 {
                let places: Vec<_> = g.sim.map_def().place.iter().map(|p| p.id.clone()).collect();
                let c = match r.next_u32() % 6 {
                    0 => Command::Crowd(20),
                    5 => any_second(g, r),
                    1 => Command::ClearCrowd,
                    2 => Command::Weapon(["whip", "shotgun", "revolver", "gauntlets"][r.next_u32() as usize % 4].into()),
                    3 if !places.is_empty() => Command::Place(places[r.next_u32() as usize % places.len()].clone()),
                    _ => Command::Restart,
                };
                g.tick(&[c])?;
            }
        }
        "runner" => {
            g.hands.z = 1.0;
            g.hands.x = 0.0;
            for _ in 0..8 {
                g.hands.yaw += r.range(-0.5, 0.5);
                g.hands.buttons = [0, Input::SLIDE, Input::JUMP, Input::SLIDE | Input::JUMP][r.next_u32() as usize % 4];
                for _ in 0..4 + r.next_u32() % 50 {
                    g.tick(&[])?;
                }
            }
            // Turn away from walls.
            if g.sim.player.speed() < 3.0 {
                g.hands.yaw += r.range(1.5, 4.5);
            }
        }
        "fighter" => {
            let near = Some(Target::Name("nearest".into()));
            let s = |what: &str| Step { what: Some(what.into()), enemy: near.clone(), timeout: Some(3.0), ..Default::default() };
            let step = match r.next_u32() % 6 {
                0 => s("throw"),
                1 => s("slam_on"),
                2 => Step { near: Some(2.0), slide: true, ..s("go_to") },
                3 if r.unit() < 0.3 => Step {
                    command: Some(Command::Weapon(["whip", "shotgun", "revolver", "gauntlets"][r.next_u32() as usize % 4].into())),
                    ..s("command")
                },
                _ => Step { near: Some(r.range(1.0, 7.8)), times: Some(3), ..s("attack") },
            };
            let before = g.sim.tick;
            pilot::run(g, &[step])?;
            // Nobody left: walk on, so time always passes.
            if g.sim.tick == before {
                g.hands.z = 1.0;
                g.hands.buttons = 0;
                for _ in 0..30 {
                    g.tick(&[])?;
                }
            }
        }
        _ => {
            // Jumps against everything, looking for corners to get stuck in.
            g.hands.z = 1.0;
            g.hands.yaw += r.range(-0.8, 0.8);
            for i in 0..90 {
                g.hands.x = if i % 30 < 15 { -1.0 } else { 1.0 };
                g.hands.buttons = if i % 24 < 6 { Input::JUMP } else { 0 } | if i % 40 > 34 { Input::SLIDE } else { 0 };
                g.tick(&[])?;
            }
        }
    }
    Ok(())
}
