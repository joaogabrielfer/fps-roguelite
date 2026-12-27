//! The Judges. Three of them sit on a stand, each with a sign that forbids something.
//! Do it anyway and all of them throw fire. Kill one and their sign is worth nothing, but the last one holds two.

use super::{Kind, on_top};
use crate::data::{JudgesDef, Rule, Shape};
use crate::enemy::Act;
use crate::player::flat;
use crate::run::walk_again;
use crate::world::{Event, Sim};
use crate::{DT, map};
use serde::Serialize;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Judges {
    /// Who sits there and what they forbid. The dead stay in the list.
    pub judges: Vec<(u32, Rule)>,
    pub legs: Vec<u32>,
    /// The sign of the first one who died. The last one holds it too.
    pub first: Option<Rule>,
    /// How close you are to breaking each rule, from 0 to 1. In the order of `Rule`.
    pub fill: [f32; 4],
    /// Balls still to be thrown: seconds until then, and by whom.
    pub shots: Vec<(f32, u32)>,
    /// Seconds in which nothing counts.
    pub peace: f32,
    /// You hit one of them from close by: for this long nobody holds up a sign.
    pub cowed: f32,
    /// The rule you broke last, and how long ago.
    pub broke: Option<Rule>,
    pub since_broke: f32,
    /// Seconds until the stand falls, once the legs are gone.
    pub creak: Option<f32>,
    /// Seconds since it fell.
    pub fallen: Option<f32>,
}

impl Judges {
    pub fn fill(&self, r: Rule) -> f32 {
        self.fill[r as usize]
    }
    pub(crate) fn calm(&mut self) {
        self.shots.clear();
        self.fill = [0.0; 4];
    }
}

/// Puts the judges on their stand.
pub(super) fn enter(sim: &mut Sim, d: &JudgesDef, trick: bool) -> (Kind, Vec<u32>) {
    let loads = sim.run.as_ref().is_some_and(|r| r.gear.magazine > 0);
    let judges: Vec<(u32, Rule)> = d
        .seat
        .iter()
        .chain(d.extra.as_ref().filter(|_| trick))
        .map(|s| {
            let id = sim.add_enemy(&d.judge, s.at, std::f32::consts::PI);
            (id, if s.rule == Rule::Reload && !loads { Rule::Miss } else { s.rule })
        })
        .collect();
    let legs: Vec<u32> = d.legs.iter().map(|at| sim.add_enemy(&d.leg, *at, 0.0)).collect();
    let who = judges.iter().map(|j| j.0).collect();
    let j = Judges { judges, legs, first: None, fill: [0.0; 4], shots: vec![], peace: 1.5, cowed: 0.0, broke: None, since_broke: 9.0, creak: None, fallen: None };
    (Kind::Judges(j), who)
}

fn alive<'a>(sim: &'a Sim, b: &'a Judges) -> impl Iterator<Item = (u32, Rule)> + 'a {
    b.judges.iter().copied().filter(|j| sim.enemy(j.0).is_some_and(|e| e.alive()))
}
fn forbidden(sim: &Sim, b: &Judges) -> Vec<(u32, Rule)> {
    let mut out: Vec<(u32, Rule)> = alive(sim, b).collect();
    if let (1, Some(second)) = (out.len(), b.first) {
        out.push((out[0].0, second));
    }
    out
}
/// What is forbidden right now, and by whom.
pub fn rules(sim: &Sim) -> Vec<(u32, Rule)> {
    match sim.run.as_ref().and_then(|r| r.boss.as_ref()).map(|b| &b.kind) {
        Some(Kind::Judges(j)) => forbidden(sim, j),
        _ => vec![],
    }
}

pub(super) fn step(sim: &mut Sim, d: &JudgesDef, b: &mut Judges, fight: bool) {
    b.since_broke = (b.since_broke + DT).min(9.0);
    if let Some(t) = &mut b.fallen {
        *t = (*t + DT).min(9.0);
    }
    let up: Vec<(u32, Rule)> = alive(sim, b).collect();
    if b.first.is_none() && up.len() < b.judges.len() {
        b.first = b.judges.iter().find(|j| !up.contains(j)).map(|j| j.1);
    }
    if fight {
        judge(sim, d, b);
    }

    // The stand.
    let standing = b.legs.iter().filter(|l| sim.enemy(**l).is_some_and(|e| e.alive())).count();
    if standing == 0 && b.creak.is_none() && b.fallen.is_none() {
        b.creak = Some(d.creak);
        sim.events.push(Event::Creak { at: d.down_at });
    }
    if let Some(t) = b.creak {
        b.creak = Some(t - DT).filter(|t| *t > 0.0);
        let data = sim.data.clone();
        if b.creak.is_none()
            && let Ok(solid) = map::built(&data.maps[&sim.map], true)
        {
            b.fallen = Some(0.0);
            sim.solid = Arc::new(solid);
            // It can also fall after the last of them died, and then the ways out are open already.
            if !fight {
                crate::gifts::open(sim);
            }
            on_top(sim, d.down_at, d.down_size);
            walk_again(sim);
            sim.events.push(Event::Collapsed { at: d.down_at });
        }
    }
}

/// Counts what you do that you shouldn't.
fn judge(sim: &mut Sim, d: &JudgesDef, b: &mut Judges) {
    let data = sim.data.clone();
    // Those whose turn it is take a breath.
    for s in &mut b.shots {
        s.0 -= DT;
    }
    let due: Vec<u32> = b.shots.iter().filter(|s| s.0 <= 0.0).map(|s| s.1).collect();
    for id in due {
        let Some(e) = sim.enemy_mut(id).filter(|e| e.alive()) else {
            b.shots.retain(|s| s.1 != id);
            continue;
        };
        if matches!(e.act, Act::Wind(_)) {
            continue;
        }
        e.act = Act::Wind(0.0);
        let at = e.pos;
        let what = data.enemies[&e.kind].attack.as_ref().map(|a| a.kind).unwrap_or_default();
        if let Some(i) = b.shots.iter().position(|s| s.1 == id && s.0 <= 0.0) {
            b.shots.remove(i);
        }
        sim.events.push(Event::Warn { enemy: id, what, at });
    }
    if !b.shots.is_empty() {
        return;
    }
    if b.peace > 0.0 {
        b.peace -= DT;
        return;
    }
    let p = &sim.player;
    // Whoever is right in front of them and hits them has their hands full already.
    let theirs = |id: &u32| b.legs.contains(id) || b.judges.iter().any(|j| j.0 == *id);
    let close = sim.events.iter().any(|e| matches!(e, Event::Hit { enemy, at, .. } if theirs(enemy) && at.distance(p.pos) < d.near));
    b.cowed = if close { d.flinch } else { (b.cowed - DT).max(0.0) };
    // A weapon without lines has only its blows, and those are easier to miss with.
    let blows = sim.weapon().is_some_and(|w| w.attack.shape != Shape::Line);
    let misses = if sim.weapon().is_some_and(|w| w.magazine == 0) { d.misses_close } else { d.misses };
    let attack = sim.events.iter().any(|e| matches!(e, Event::Line { second: false, .. }) || blows && matches!(e, Event::Attack { second: false }));
    let hit = sim.events.iter().any(|e| matches!(e, Event::Line { second: false, enemy: true, .. } | Event::FloorHop) || blows && matches!(e, Event::Hit { .. }));
    let reload = sim.events.iter().any(|e| matches!(e, Event::Reloading));
    let slow = flat(p.vel).length() < d.slow;
    let rules = forbidden(sim, b);
    for r in [Rule::Ground, Rule::Still, Rule::Reload, Rule::Miss] {
        let f = &mut b.fill[r as usize];
        if !rules.iter().any(|x| x.1 == r) {
            *f = 0.0;
            continue;
        }
        *f += match r {
            _ if b.cowed > 0.0 => -DT * 3.0,
            Rule::Ground if p.on_ground => DT / d.ground,
            Rule::Still if slow => DT / d.still,
            // Doing it right for a moment makes up for it.
            Rule::Ground | Rule::Still => -DT * 3.0,
            Rule::Reload => reload as u8 as f32,
            Rule::Miss if hit => -1.0,
            Rule::Miss => attack as u8 as f32 / misses,
        };
        *f = f.clamp(0.0, 1.0);
    }
    let Some(rule) = rules.iter().map(|r| r.1).find(|r| b.fill(*r) >= 0.999) else { return };
    b.fill = [0.0; 4];
    (b.broke, b.since_broke, b.peace) = (Some(rule), 0.0, d.peace);
    let up: Vec<u32> = alive(sim, b).map(|j| j.0).collect();
    b.shots = (0..d.balls as usize).map(|i| (i as f32 * d.apart, up[i % up.len()])).collect();
    sim.events.push(Event::Broke { rule });
}
