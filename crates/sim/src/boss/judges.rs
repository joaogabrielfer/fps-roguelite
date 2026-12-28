//! The Judges. Three of them sit on a stand, each with a sign that forbids something.
//! Do it anyway and the judge who holds that sign jumps down and punishes you in person. The two above keep watching.
//! Kill one and their sign is worth nothing, but the last one holds two.

use super::{Kind, on_top};
use crate::data::{JudgesDef, Rule, Shape};
use crate::enemy::{Act, Ball};
use crate::player::flat;
use crate::run::walk_again;
use crate::world::{Event, Hurt, Sim};
use crate::{DT, angles_to, map};
use glam::Vec3;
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
    pub fill: [f32; 3],
    /// Balls still to be thrown at somebody far: seconds until then, and by whom.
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
    /// Judges who came down: jumping, punishing on the ground, or climbing back.
    pub down: Vec<GroundJudge>,
    /// Waves running along the ground from a sign slammed down.
    pub waves: Vec<Wave>,
    /// Seconds until the next volley at somebody who stays far away.
    pub far_next: f32,
}

/// A judge who is not in the seat.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GroundJudge {
    pub id: u32,
    pub rule: Rule,
    pub phase: Down,
    /// Seconds in this phase.
    pub t: f32,
    /// Seconds left on the ground before it climbs back.
    pub left: f32,
    /// Its sign waits while it is down to punish you.
    pub watch: bool,
    /// Where it landed, and where the jump or climb began.
    pub at: Vec3,
    pub from: Vec3,
    /// Seconds until the next attack, and the one it is winding up.
    pub next: f32,
    pub windup: Option<(Move, f32)>,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Down {
    Jumping,
    Ground,
    Climbing,
}
/// How one judge attacks in its own way.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Move {
    /// The sign against standing still: down on the ground, and a wave runs out.
    Slam,
    /// The sign against the ground: a wide circle above your knees.
    Sweep,
    /// The sign against a second attack: bad marks that fly slowly after you.
    Marks,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Wave {
    pub at: Vec3,
    pub age: f32,
    pub hit: bool,
}

impl Judges {
    pub fn fill(&self, r: Rule) -> f32 {
        self.fill[r as usize]
    }
    pub(crate) fn calm(&mut self) {
        self.shots.clear();
        self.fill = [0.0; 3];
        self.down.clear();
        self.waves.clear();
    }
}

/// Puts the judges on their stand.
pub(super) fn enter(sim: &mut Sim, d: &JudgesDef, trick: bool) -> (Kind, Vec<u32>) {
    let judges: Vec<(u32, Rule)> = d
        .seat
        .iter()
        .chain(d.extra.as_ref().filter(|_| trick))
        .map(|s| (sim.add_enemy(&d.judge, s.at, std::f32::consts::PI), s.rule))
        .collect();
    let legs: Vec<u32> = d.legs.iter().map(|at| sim.add_enemy(&d.leg, *at, 0.0)).collect();
    let who = judges.iter().map(|j| j.0).collect();
    let j = Judges {
        judges,
        legs,
        first: None,
        fill: [0.0; 3],
        shots: vec![],
        peace: 1.5,
        cowed: 0.0,
        broke: None,
        since_broke: 9.0,
        creak: None,
        fallen: None,
        down: vec![],
        waves: vec![],
        far_next: d.far_every,
    };
    (Kind::Judges(j), who)
}

fn alive<'a>(sim: &'a Sim, b: &'a Judges) -> impl Iterator<Item = (u32, Rule)> + 'a {
    b.judges.iter().copied().filter(|j| sim.enemy(j.0).is_some_and(|e| e.alive()))
}
/// Whether a judge is down to punish you, with its sign paused.
fn punishing(b: &Judges, id: u32) -> bool {
    b.down.iter().any(|g| g.id == id && g.watch)
}
/// What is forbidden right now, and by whom.
fn forbidden(sim: &Sim, b: &Judges) -> Vec<(u32, Rule)> {
    let up: Vec<(u32, Rule)> = alive(sim, b).filter(|j| !punishing(b, j.0)).collect();
    let mut out: Vec<(u32, Rule)> = vec![];
    for (id, rule) in &up {
        if !out.iter().any(|x| x.1 == *rule) {
            out.push((*id, *rule));
        }
    }
    if up.len() == 1
        && let Some(first) = b.first
        && !out.iter().any(|x| x.1 == first)
    {
        out.push((up[0].0, first));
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

/// The one who holds this sign, if it can come down now.
fn holder(sim: &Sim, b: &Judges, rule: Rule) -> Option<u32> {
    let free = |id: u32| !b.down.iter().any(|g| g.id == id);
    let up: Vec<(u32, Rule)> = alive(sim, b).collect();
    up.iter()
        .copied()
        .filter(|(id, _)| free(*id))
        .find(|(_, r)| *r == rule)
        .map(|x| x.0)
        .or_else(|| {
            let one = up.iter().copied().filter(|(id, _)| free(*id)).collect::<Vec<_>>();
            if one.len() == 1 && b.first == Some(rule) { Some(one[0].0) } else { None }
        })
}

pub(super) fn step(sim: &mut Sim, d: &JudgesDef, b: &mut Judges, fight: bool, round: u32, far: bool, come: bool) {
    b.since_broke = (b.since_broke + DT).min(9.0);
    if let Some(t) = &mut b.fallen {
        *t = (*t + DT).min(9.0);
    }
    let up: Vec<(u32, Rule)> = alive(sim, b).collect();
    if b.first.is_none() && up.len() < b.judges.len() {
        b.first = b.judges.iter().find(|j| !up.contains(j)).map(|j| j.1);
    }
    if fight {
        if come {
            patience(sim, d, b, round);
        }
        judge(sim, d, b, round, far);
        ground(sim, d, b, round);
    } else {
        // Even while it breaks free, the waves already on the ground finish their run.
        waves(sim, d, b, false);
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
            // Nobody is left sitting in the air: they come down into the street too.
            let seats: Vec<(u32, Rule, Vec3)> = alive(sim, b)
                .filter(|(id, _)| !b.down.iter().any(|g| g.id == *id))
                .filter_map(|(id, rule)| Some((id, rule, sim.enemy(id)?.pos)))
                .collect();
            for (id, rule, at) in seats {
                if let Some(e) = sim.enemy_mut(id) {
                    e.act = Act::None;
                    e.vel = Vec3::ZERO;
                }
                b.down.push(GroundJudge { id, rule, phase: Down::Ground, t: 0.0, left: 9999.0, watch: false, at, from: at, next: 0.5, windup: None });
            }
            // And the whole stand is habitable ground now.
            for g in b.down.iter_mut().filter(|g| g.phase == Down::Ground) {
                if let Some(e) = sim.enemy(g.id) {
                    g.at = e.pos;
                    g.from = e.pos;
                }
            }
            walk_again(sim);
            sim.events.push(Event::Collapsed { at: d.down_at });
        }
    }
}

/// Somebody who never breaks a sign still gets a judge down: the one closest to being broken comes anyway.
fn patience(sim: &mut Sim, d: &JudgesDef, b: &mut Judges, round: u32) {
    let most = (d.downs + d.more_down * round) as usize;
    if b.down.len() >= most || b.down.iter().any(|g| g.phase != Down::Climbing) {
        return;
    }
    let fill = b.fill;
    let pick = b
        .judges
        .iter()
        .copied()
        .filter(|(id, _)| sim.enemy(*id).is_some_and(|e| e.alive()) && !b.down.iter().any(|g| g.id == *id))
        .max_by(|a, c| fill[c.1 as usize].total_cmp(&fill[a.1 as usize]).then(c.0.cmp(&a.0)));
    if let Some((id, rule)) = pick {
        send_down(sim, d, b, id, rule);
    }
}

/// Counts what you do that you shouldn't, and brings the judge whose sign it is down to you.
fn judge(sim: &mut Sim, d: &JudgesDef, b: &mut Judges, round: u32, far: bool) {
    let data = sim.data.clone();
    // Volleys at somebody who stays far away.
    let up_stand: Vec<u32> = alive(sim, b).filter(|(id, _)| !b.down.iter().any(|g| g.id == *id)).map(|j| j.0).collect();
    if far && !up_stand.is_empty() {
        b.far_next -= DT;
        let free_busy = b.shots.len() < up_stand.len() as usize * 2;
        if b.far_next <= 0.0 && free_busy {
            b.far_next = d.far_every;
            let n = d.balls.max(1) as usize + (round > 0) as usize;
            for i in 0..n {
                b.shots.push((i as f32 * d.apart, up_stand[i % up_stand.len()]));
            }
        }
    }
    // Those whose turn it is take a breath.
    for s in &mut b.shots {
        s.0 -= DT;
    }
    let due: Vec<usize> = b.shots.iter().enumerate().filter(|(_, s)| s.0 <= 0.0).map(|(i, _)| i).collect();
    for i in due.into_iter().rev() {
        let id = b.shots[i].1;
        let Some(e) = sim.enemy(id).filter(|e| e.alive()) else {
            b.shots.remove(i);
            continue;
        };
        if matches!(e.act, Act::Wind(_)) {
            continue;
        }
        let (at, kind) = (e.pos, e.kind.clone());
        if let Some(e) = sim.enemy_mut(id) {
            e.act = Act::Wind(0.0);
        }
        let what = data.enemies[&kind].attack.as_ref().map(|a| a.kind).unwrap_or_default();
        b.shots.remove(i);
        sim.events.push(Event::Warn { enemy: id, what, at });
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
    let second = sim.events.iter().any(|e| matches!(e, Event::Attack { second: true }) || matches!(e, Event::Line { second: true, .. }))
        || blows && sim.events.iter().any(|e| matches!(e, Event::Attack { second: true }));
    let slow = flat(p.vel).length() < d.slow;
    let rules = forbidden(sim, b);
    for r in [Rule::Ground, Rule::Still, Rule::Second] {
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
            Rule::Second if second => 1.0,
            Rule::Second => -DT * 3.0,
        };
        *f = f.clamp(0.0, 1.0);
    }
    let Some((_, rule)) = rules.iter().find(|r| b.fill[r.1 as usize] >= 0.999).copied() else { return };
    b.fill = [0.0; 3];
    (b.broke, b.since_broke, b.peace) = (Some(rule), 0.0, d.peace);
    let most = (d.downs + d.more_down * round) as usize;
    if b.down.len() < most
        && let Some(id) = holder(sim, b, rule)
    {
        send_down(sim, d, b, id, rule);
    }
    sim.events.push(Event::Broke { rule });
}

/// Sends a judge down from its seat to stand near you.
fn send_down(sim: &mut Sim, d: &JudgesDef, b: &mut Judges, id: u32, rule: Rule) {
    if b.down.iter().any(|g| g.id == id) {
        return;
    }
    let Some(e) = sim.enemy(id).filter(|e| e.alive()) else { return };
    let (from, width, height) = (e.pos, sim.data.enemies[&e.kind].width, sim.data.enemies[&e.kind].height);
    let at = landing(sim, from, sim.player.pos, width, height);
    if let Some(e) = sim.enemy_mut(id) {
        (e.act, e.vel) = (Act::None, Vec3::ZERO);
    }
    b.shots.retain(|s| s.1 != id);
    b.down.push(GroundJudge { id, rule, phase: Down::Jumping, t: 0.0, left: d.stay, watch: true, at, from, next: 0.4, windup: None });
    sim.events.push(Event::JudgeDown { enemy: id, at });
}

/// A place on the ground close to you that isn't inside anything.
fn landing(sim: &Sim, from: Vec3, p: Vec3, width: f32, height: f32) -> Vec3 {
    // Between you and the stand first, so you see who is coming.
    let dir = flat(from - p).normalize_or(Vec3::Z);
    let half = Vec3::new(width * 0.5 + 0.12, height * 0.5, width * 0.5 + 0.12);
    for dist in [2.9f32, 2.5, 3.3, 2.1, 3.8, 1.8] {
        for i in 0..16 {
            let a = i as f32 * std::f32::consts::TAU / 16.0;
            let side = Vec3::new(dir.x * a.cos() - dir.z * a.sin(), 0.0, dir.x * a.sin() + dir.z * a.cos());
            let q = Vec3::new(p.x + side.x * dist, p.y + 1.2, p.z + side.z * dist);
            let (t, hit) = sim.solid.ray(q, Vec3::NEG_Y, 8.0);
            if hit.is_some() {
                let y = q.y - t;
                if (y - p.y).abs() < 2.5 && sim.solid.inside(Vec3::new(q.x, y + height * 0.5 + 0.05, q.z), half).is_none() {
                    return Vec3::new(q.x, y + 0.02, q.z);
                }
            }
        }
    }
    Vec3::new(p.x + dir.x * 2.2, p.y, p.z + dir.z * 2.2)
}

/// Judges on the ground: they jump down, walk after you, attack in their own way, then climb back.
fn ground(sim: &mut Sim, d: &JudgesDef, b: &mut Judges, round: u32) {
    let speed = 1.0 + d.faster * round as f32;
    let me = crate::candle::seen(sim).unwrap_or_else(|| sim.player.clone());
    let real = me.pos.distance(sim.player.pos) < 1.5;
    let mut list = std::mem::take(&mut b.down);
    let mut keep = Vec::with_capacity(list.len());
    for mut g in list.drain(..) {
        let Some(e) = sim.enemy(g.id).filter(|e| e.alive()) else { continue };
        let (epos, width, height) = (e.pos, sim.data.enemies[&e.kind].width, sim.data.enemies[&e.kind].height);
        match g.phase {
            Down::Jumping => {
                g.t += DT;
                let q = (g.t / d.jump.max(0.01)).min(1.0);
                let at = g.from.lerp(g.at, q) + Vec3::Y * (q * std::f32::consts::PI).sin() * 1.6;
                if let Some(e) = sim.enemy_mut(g.id) {
                    (e.pos, e.vel, e.on_ground) = (at, Vec3::ZERO, false);
                    e.yaw = angles_to(flat(me.pos - at)).0;
                }
                if q >= 1.0 {
                    g.phase = Down::Ground;
                    g.t = 0.0;
                    g.next = 0.35;
                    if let Some(e) = sim.enemy_mut(g.id) {
                        (e.pos, e.on_ground) = (g.at, true);
                    }
                }
            }
            Down::Ground => {
                g.t += DT;
                if g.watch {
                    g.left -= DT;
                }
                // Walk after you on the ground, keeping close enough to hit.
                let to = flat(me.pos - epos);
                let dist = to.length();
                if dist > 2.6 && (epos.y - me.pos.y).abs() < 1.2 {
                    let step = (d.walk * speed * DT).min(dist - 2.6);
                    if step > 0.0 {
                        let dir = to / dist;
                        let half = Vec3::new(width * 0.5 + 0.03, height * 0.5, width * 0.5 + 0.03);
                        let h = sim.solid.trace(epos + Vec3::Y * height * 0.5, dir * step, half);
                        if !h.stuck {
                            let go = (step * h.t - if h.t < 1.0 { 0.03 } else { 0.0 }).max(0.0);
                            if let Some(e) = sim.enemy_mut(g.id) {
                                e.pos += dir * go;
                            }
                        }
                    }
                }
                if let Some((mv, ref mut t)) = g.windup {
                    *t += DT;
                    let warn = match mv {
                        Move::Slam => d.slam[0],
                        Move::Sweep => d.sweep[0],
                        Move::Marks => d.mark[0],
                    } / speed;
                    if *t >= warn {
                        let at = sim.enemy(g.id).map_or(epos, |e| e.pos);
                        match mv {
                            Move::Slam => {
                                let wide = d.slam[1] * (1.0 + 0.06 * round as f32);
                                b.waves.push(Wave { at, age: 0.0, hit: false });
                                sim.events.push(Event::SignSlam { at: at, wide });
                            }
                            Move::Sweep => {
                                let wide = d.sweep[1] * (1.0 + 0.08 * round as f32);
                                let dist = flat(me.pos - at).length();
                                let hit = real
                                    && dist <= wide
                                    && !me.low
                                    && !me.sliding
                                    && (me.pos.y - at.y).abs() < 1.5;
                                if hit {
                                    sim.harm(d.sweep[2], at);
                                }
                                sim.events.push(Event::SignSweep { at, wide, hit });
                            }
                            Move::Marks => {
                                let n = d.marks.max(1) as usize + round as usize;
                                let from = at + Vec3::Y * height * 0.82;
                                let target = me.pos + Vec3::Y * 1.1;
                                let dir = flat(target - from).normalize_or(Vec3::Z);
                                for i in 0..n {
                                    let turn = (i as f32 - (n - 1) as f32 * 0.5) * 0.22;
                                    let v = glam::Quat::from_rotation_y(turn) * dir * d.mark[1];
                                    sim.balls.push(Ball { at: from + dir * 0.5, vel: v, damage: d.mark[2], burst: d.mark[3], age: 0.0, yours: false, home: Some(g.id), wax: false });
                                }
                                sim.events.push(Event::Spat { enemy: g.id, at: from });
                            }
                        }
                        g.windup = None;
                        g.next = d.rest / speed;
                    }
                } else {
                    g.next -= DT;
                    if g.next <= 0.0 && real {
                        let mv = match g.rule {
                            Rule::Still => Move::Slam,
                            Rule::Ground => Move::Sweep,
                            Rule::Second => Move::Marks,
                        };
                        g.windup = Some((mv, 0.0));
                        sim.events.push(Event::JudgeWarn { enemy: g.id, rule: g.rule, at: epos });
                    }
                }
                if g.watch && g.left <= 0.0 {
                    g.phase = Down::Climbing;
                    g.t = 0.0;
                    g.from = epos;
                    g.windup = None;
                    sim.events.push(Event::JudgeUp { enemy: g.id, at: epos });
                }
            }
            Down::Climbing => {
                g.t += DT;
                let q = (g.t / d.jump.max(0.01)).min(1.0);
                let home = sim.enemy(g.id).map_or(g.from, |e| e.home);
                let at = g.from.lerp(home, q) + Vec3::Y * (q * std::f32::consts::PI).sin() * 1.2;
                if let Some(e) = sim.enemy_mut(g.id) {
                    (e.pos, e.vel, e.on_ground) = (at, Vec3::ZERO, false);
                }
                if q >= 1.0 {
                    if b.fallen.is_some() {
                        // The stand is gone, so it stays in the street.
                        g.phase = Down::Ground;
                        g.t = 0.0;
                        g.watch = false;
                        g.left = 9999.0;
                        g.at = g.from;
                        if let Some(e) = sim.enemy_mut(g.id) {
                            e.pos = g.from;
                        }
                    } else {
                        continue;
                    }
                }
            }
        }
        keep.push(g);
    }
    b.down = keep;
    waves(sim, d, b, true);
}

/// The waves from a sign slammed down run along the ground. Be in the air when one reaches you.
fn waves(sim: &mut Sim, d: &JudgesDef, b: &mut Judges, hurt: bool) {
    let player = &sim.player;
    let (p, ground) = (player.pos, player.on_ground);
    let real = crate::candle::seen(sim).is_none_or(|g| g.pos.distance(player.pos) < 1.5);
    let mut hits: Vec<(f32, Vec3)> = vec![];
    for w in &mut b.waves {
        let prev = d.slam[2] * w.age;
        w.age += DT;
        let now = d.slam[2] * w.age;
        if hurt && !w.hit && real && ground && (p.y - w.at.y).abs() < 1.6 {
            let dist = flat(p - w.at).length();
            if prev < dist && dist <= now {
                w.hit = true;
                hits.push((d.slam[3], w.at));
            }
        }
    }
    b.waves.retain(|w| d.slam[2] * w.age < d.slam[1]);
    for (damage, from) in hits {
        sim.harm(damage, from);
    }
}

/// A mark sent back hits the judge who threw it.
pub(crate) fn back(sim: &mut Sim, id: u32, _at: Vec3) {
    let data = sim.data.clone();
    let Some(d) = data.maps[&sim.map].room.as_ref().and_then(|r| r.boss.as_ref()).and_then(|b| b.judges.as_ref()) else { return };
    let Some(b) = sim.run.as_ref().and_then(|r| r.boss.as_ref()).filter(|b| b.who.contains(&id)) else { return };
    if !matches!(&b.kind, Kind::Judges(_)) {
        return;
    }
    sim.hurt(id, Hurt { damage: d.mark[4], ..Default::default() });
}
