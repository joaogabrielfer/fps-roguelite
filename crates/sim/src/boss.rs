//! The Judges. Three of them sit on a stand, each with a sign that forbids something.
//! Do it anyway and all of them throw fire. Kill one and their sign is worth nothing, but the last one holds two.

use crate::data::{Room, Rule};
use crate::enemy::Act;
use crate::gifts::Gift;
use crate::player::flat;
use crate::run::{Phase, Run, walk_again};
use crate::world::{Event, Sim};
use crate::{DT, map};
use serde::Serialize;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Boss {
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
    /// The rule you broke last, and how long ago.
    pub broke: Option<Rule>,
    pub since_broke: f32,
    /// Seconds until the stand falls, once the legs are gone.
    pub creak: Option<f32>,
    /// Seconds since it fell.
    pub fallen: Option<f32>,
    /// All their health together, now and at the start.
    pub health: f32,
    pub most: f32,
    /// Seconds until somebody else comes.
    pub next: f32,
    /// Seconds since the last of them died.
    pub over: Option<f32>,
}

impl Boss {
    pub fn fill(&self, r: Rule) -> f32 {
        self.fill[r as usize]
    }
}

/// Puts the judges on their stand.
pub fn enter(sim: &mut Sim) {
    let data = sim.data.clone();
    let Some(d) = data.maps[&sim.map].room.as_ref().and_then(|r| r.boss.as_ref()) else { return };
    let Some(r) = &sim.run else { return };
    let loads = r.gear.magazine > 0;
    let tougher = 1.0 + data.run.room.tougher * r.fights as f32;
    let mut most = 0.0;
    let mut judges = vec![];
    for s in &d.seat {
        let id = sim.add_enemy(&d.judge, s.at, std::f32::consts::PI);
        let rule = if s.rule == Rule::Reload && !loads { Rule::Miss } else { s.rule };
        judges.push((id, rule));
    }
    let legs: Vec<u32> = d.legs.iter().map(|at| sim.add_enemy(&d.leg, *at, 0.0)).collect();
    for e in &mut sim.enemies {
        e.health *= tougher;
        e.crowd = true;
        if !legs.contains(&e.id) {
            most += e.health;
        }
    }
    let boss = Boss {
        judges,
        legs,
        first: None,
        fill: [0.0; 4],
        shots: vec![],
        peace: 1.5,
        broke: None,
        since_broke: 9.0,
        creak: None,
        fallen: None,
        health: most,
        most,
        next: 0.0,
        over: None,
    };
    if let Some(r) = &mut sim.run {
        r.boss = Some(boss);
    }
}

/// How many judges are alive. None if this room has no such thing.
pub fn left(sim: &Sim) -> Option<usize> {
    sim.run.as_ref()?.boss.as_ref().map(|b| alive(sim, b).count())
}

fn alive<'a>(sim: &'a Sim, b: &'a Boss) -> impl Iterator<Item = (u32, Rule)> + 'a {
    b.judges.iter().copied().filter(|j| sim.enemy(j.0).is_some_and(|e| e.alive()))
}

/// What is forbidden right now, and by whom.
pub fn rules(sim: &Sim) -> Vec<(u32, Rule)> {
    let Some(b) = sim.run.as_ref().and_then(|r| r.boss.as_ref()) else { return vec![] };
    let mut out: Vec<(u32, Rule)> = alive(sim, b).collect();
    if let (1, Some(second)) = (out.len(), b.first) {
        out.push((out[0].0, second));
    }
    out
}

/// Once the waves are over a few others keep coming, so the candle has something to burn on.
pub(crate) fn others(r: &mut Run, room: &Room, crowd: usize) {
    let (Some(b), Some(d)) = (&mut r.boss, &room.boss) else { return };
    b.next -= DT;
    if r.wave < room.wave.len() || !r.queue.is_empty() || crowd >= d.keep || b.next > 0.0 {
        return;
    }
    b.next = d.every;
    r.queue = d.who.iter().map(|(k, n)| (k.clone(), *n)).collect();
}

/// The last judge is dead: everyone else drops where they stand.
pub(crate) fn over(sim: &mut Sim) {
    let Some(b) = sim.run.as_mut().and_then(|r| r.boss.as_mut()) else { return };
    b.over = Some(0.0);
    b.shots.clear();
    b.fill = [0.0; 4];
    for e in sim.enemies.iter_mut().filter(|e| e.alive()) {
        (e.health, e.dead_for, e.act, e.grabbed) = (0.0, 0.0, Act::None, false);
    }
    sim.arms.holding = None;
}

/// One step. Runs after your weapon, so it sees what you did.
pub fn step(sim: &mut Sim) {
    let data = sim.data.clone();
    let Some(d) = data.maps[&sim.map].room.as_ref().and_then(|r| r.boss.as_ref()) else { return };
    let Some(mut b) = sim.run.as_ref().and_then(|r| r.boss.clone()) else { return };
    let phase = sim.run.as_ref().map(|r| r.phase);
    b.since_broke = (b.since_broke + DT).min(9.0);
    if let Some(t) = &mut b.fallen {
        *t = (*t + DT).min(9.0);
    }
    if let Some(t) = &mut b.over {
        // A moment to look at what you did, then the signs are yours to choose from.
        let before = *t;
        *t = (*t + DT).min(9.0);
        if before < 1.7
            && *t >= 1.7
            && let Some(r) = &mut sim.run
        {
            r.gifts.push_back(Gift::Sign);
        }
    }

    // What you did to them comes back as wax.
    let now: f32 = b.judges.iter().filter_map(|j| sim.enemy(j.0)).map(|e| e.health).sum();
    let hurt = (b.health - now).max(0.0);
    b.health = now;
    let up: Vec<(u32, Rule)> = alive(sim, &b).collect();
    if b.first.is_none() && up.len() < b.judges.len() {
        b.first = b.judges.iter().find(|j| !up.contains(j)).map(|j| j.1);
    }
    if let Some(r) = &mut sim.run {
        r.wax = (r.wax + hurt / b.most.max(1.0) * d.wax).min(r.most_wax);
        // `rules` looks at it.
        r.boss = Some(b.clone());
    }

    if phase == Some(Phase::Fight) {
        judge(sim, d, &mut b);
    }

    // The stand.
    let standing = b.legs.iter().filter(|l| sim.enemy(**l).is_some_and(|e| e.alive())).count();
    if standing == 0 && b.creak.is_none() && b.fallen.is_none() {
        b.creak = Some(d.creak);
        sim.events.push(Event::Creak { at: d.down_at });
    }
    if let Some(t) = b.creak {
        b.creak = Some(t - DT).filter(|t| *t > 0.0);
        if b.creak.is_none()
            && let Ok(solid) = map::built(&data.maps[&sim.map], true)
        {
            b.fallen = Some(0.0);
            sim.solid = Arc::new(solid);
            on_top(sim, d);
            walk_again(sim);
            sim.events.push(Event::Collapsed { at: d.down_at });
        }
    }
    if let Some(r) = &mut sim.run {
        r.boss = Some(b);
    }
}

/// Counts what you do that you shouldn't.
fn judge(sim: &mut Sim, d: &crate::data::BossDef, b: &mut Boss) {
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
    let attack = sim.events.iter().any(|e| matches!(e, Event::Line { second: false, .. }));
    let hit = sim.events.iter().any(|e| matches!(e, Event::Line { second: false, enemy: true, .. } | Event::FloorHop));
    let reload = sim.events.iter().any(|e| matches!(e, Event::Reloading));
    let slow = flat(p.vel).length() < d.slow;
    let rules = rules(sim);
    for r in [Rule::Ground, Rule::Still, Rule::Reload, Rule::Miss] {
        let f = &mut b.fill[r as usize];
        if !rules.iter().any(|x| x.1 == r) {
            *f = 0.0;
            continue;
        }
        *f += match r {
            Rule::Ground if p.on_ground => DT / d.ground,
            Rule::Still if slow => DT / d.still,
            // Doing it right for a moment makes up for it.
            Rule::Ground | Rule::Still => -DT * 3.0,
            Rule::Reload => reload as u8 as f32,
            Rule::Miss if hit => -1.0,
            Rule::Miss => attack as u8 as f32 / d.misses,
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

/// Whoever was under the stand is on it now.
fn on_top(sim: &mut Sim, d: &crate::data::BossDef) {
    let top = d.down_at.y + d.down_size.y;
    let m = sim.data.movement.clone();
    let inside = |at: glam::Vec3, wide: f32| {
        let to = (at - d.down_at).abs();
        to.x < (d.down_size.x + wide) * 0.5 && to.z < (d.down_size.z + wide) * 0.5 && at.y < top
    };
    if inside(sim.player.pos, m.body.width) {
        sim.player.pos.y = top + 0.02;
        sim.player.vel.y = sim.player.vel.y.max(0.0);
    }
    for e in &mut sim.enemies {
        if inside(e.pos, sim.data.enemies[&e.kind].width) {
            e.pos.y = top + 0.02;
        }
    }
}
