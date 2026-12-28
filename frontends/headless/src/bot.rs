//! Plays whole runs, to see whether the numbers make sense. It only has hands and eyes, like a player.

use crate::game::{Game, Skill, r1, r2};
use crate::pilot::{aim, wobble};
use crate::search::{each, threads};
use serde_json::{Value, json};
use sim::boss::Kind;
use sim::data::{DoorKind, Stat};
use sim::enemy::Act;
use sim::gifts::{Ask, Thing};
use sim::nav::Field;
use sim::player::flat;
use sim::run::Phase;
use sim::{Command, DT, Data, Event, HZ, Input, Vec3, angle_diff, angles_to};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

struct Bot {
    /// Slides into people, and throws whoever it catches at the others.
    rams: bool,
    /// Jumps and slams on people whenever it can.
    slams: bool,
    side: f32,
    turn_in: u32,
    way: Field,
    way_age: u32,
    off: (f32, f32),
    reading: u32,
    /// Who it's after, and seconds until it has made up its mind about them.
    after: u32,
    think: f32,
    /// Goes on after the King, and never home.
    stays: bool,
    /// Can't lose, to see how long things take.
    safe: bool,
    /// The last place whose stall it has seen.
    shopped: u32,
    /// Shoots at the judges and leaves the legs of their stand alone. Not everybody finds out about the legs.
    straight: bool,
    /// Seconds in which nothing happened. Then it tries something else to get out of a corner.
    quiet: f32,
}

/// Whether it helps to hit this one now.
fn worth(s: &sim::Sim, e: &sim::enemy::Enemy, straight: bool) -> bool {
    match s.run.as_ref().and_then(|r| r.boss.as_ref()).map(|b| &b.kind) {
        Some(Kind::King(k)) => k.king != e.id || k.silent.is_some(),
        Some(Kind::Judges(_)) if straight => !s.data.enemies[&e.kind].thing(),
        // Whoever came down, and the legs of the stand until it falls.
        Some(Kind::Judges(j)) => {
            j.fallen.is_some()
                || j.down.iter().any(|g| g.id == e.id)
                || j.creak.is_none() && !j.judges.iter().any(|x| x.0 == e.id)
        }
        _ => true,
    }
}

/// Where to punch somebody in the air so they fly through as many others as they can.
fn crowd_aim(s: &sim::Sim, eye: Vec3, id: u32, mid: Vec3) -> Vec3 {
    let to = mid - eye;
    let far = to.length();
    let (yaw, pitch) = angles_to(to);
    let from = s.enemy(id).map_or(mid, |e| e.pos);
    let mut best = (0.0f32, yaw);
    for i in 0..=6 {
        for sign in [1.0f32, -1.0] {
            let off = i as f32 * 0.045 * sign;
            if i == 0 && sign < 0.0 {
                continue;
            }
            let dir = sim::look_dir(yaw + off, 0.0);
            let mut score = 0.0f32;
            for e in &s.enemies {
                if e.id == id || !e.alive() || e.calm() || e.grabbed {
                    continue;
                }
                let there = flat(e.pos - from);
                let along = there.dot(dir);
                if !(0.0..=14.0).contains(&along) {
                    continue;
                }
                let side = (there - dir * along).length();
                if side < 1.6 {
                    score += (1.6 - side) / 1.6;
                }
            }
            let score = score - off.abs() * 0.02;
            if score > best.0 {
                best = (score, yaw + off);
            }
        }
    }
    eye + sim::look_dir(best.1, pitch) * far
}

/// Plays one tick of a run.
fn play(g: &mut Game, b: &mut Bot, careful: bool) -> Result<(), String> {
    let s = &g.sim;
    let Some(run) = &s.run else { return Err("no run is going on".into()) };
    if !run.cards.is_empty() {
        b.reading += 1;
        if b.reading < 10 {
            return g.tick(&[]);
        }
        b.reading = 0;
        let good = |c: &sim::run::Card| {
            c.rank * 3
                + match &c.what {
                    Thing::Stat(Stat::Damage | Stat::Rate | Stat::Wax) | Thing::Mask(_) | Thing::Hook | Thing::Candles | Thing::Item(_) => 2,
                    Thing::Stat(Stat::Health | Stat::Reach | Stat::Capacity | Stat::Handling | Stat::CritChance) => 1,
                    Thing::Drink if run.health < run.most_health * 0.6 => 9,
                    _ => 0,
                }
        };
        let can: Vec<usize> = (0..run.cards.len()).filter(|i| run.cards[*i].price <= run.teeth).filter(|i| run.cards[*i].what != Thing::Drink || run.health < run.most_health * 0.8).collect();
        let swap = matches!(run.ask, Ask::Swap(_));
        let best = can.into_iter().max_by_key(|i| if swap { 9 - run.cards[*i].rank } else { good(&run.cards[*i]) });
        return g.tick(&[best.map_or(Command::Leave, Command::Pick)]);
    }
    if sim::gifts::at_stall(s) && b.shopped != run.room {
        b.shopped = run.room;
        return g.tick(&[Command::Talk]);
    }
    let me = s.player.pos;
    let eye = s.player.eye(&s.data.movement);
    let (nav, _) = run.nav();
    let sees = |at: Vec3| {
        let d = at - eye;
        s.solid.ray(eye, d.normalize_or_zero(), d.length()).1.is_none()
    };
    // The nearest one in sight, or just the nearest.
    let target = s
        .enemies
        .iter()
        .filter(|e| e.alive() && !e.calm() && worth(s, e, b.straight))
        .map(|e| {
            let kind = &s.data.enemies[&e.kind];
            // Whoever has a gun that likes heads aims at heads.
            let (mid, head) = (e.middle(kind), e.pos + Vec3::Y * kind.height * 0.82);
            let stands = e.down <= 0.0 && e.tip.is_none();
            // Or when that is all you see of them.
            let mid = if stands && (run.gear.attack.head > 1.0 || !sees(mid) && sees(head)) { head } else { mid };
            let far = mid.distance(eye);
            let turn = angle_diff(angles_to(mid - eye).0, g.hands.yaw).abs();
            let hidden = !sees(mid);
            // Close, in front, first of all whoever is taking a breath, and one after the other.
            let cost = far + turn * 2.0 + if hidden { 25.0 } else { 0.0 } - if matches!(e.act, Act::Wind(_)) { 3.0 } else { 0.0 } - if kind.boss { 7.0 } else { 0.0 } - if e.id == b.after { 5.0 } else { 0.0 };
            (cost, mid, far, hidden, s.data.enemies[&e.kind].width, e.pos, e.id)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let goal = match (&target, run.phase) {
        (_, Phase::Clear) => s.map_def().room.as_ref().and_then(|r| {
            let shop = r.stall.filter(|_| b.shopped != run.room && !run.stock.is_empty());
            // Whatever it can use most, and the nearer one if it's the same.
            let want = |k: Option<&DoorKind>| match k {
                Some(DoorKind::Double | DoorKind::Mask) => 0.0,
                Some(DoorKind::Part) => 6.0,
                Some(DoorKind::Cursed) => 14.0,
                Some(DoorKind::Question | DoorKind::Small) => 8.0,
                Some(DoorKind::Shop) => if run.teeth > 80 { 0.0 } else { 30.0 },
                Some(DoorKind::Home) => if b.stays || !run.past_the_king(&s.data) { 90.0 } else { 0.0 },
                Some(DoorKind::Ash) => 40.0,
                _ => 20.0,
            };
            let door = r.exit.iter().enumerate().min_by(|a, b| {
                let cost = |x: &(usize, &sim::data::Exit)| x.1.at.distance(me) + want(run.doors.get(x.0));
                cost(a).total_cmp(&cost(b))
            });
            shop.map(|s| s.at).or(door.map(|d| d.1.at))
        }),
        (Some(t), _) => Some(t.5),
        _ => None,
    };
    b.way_age += 1;
    if b.way_age > 20 {
        b.way_age = 0;
        b.way = nav.field(goal.and_then(|p| nav.under(p)), 1.3);
    }
    let next = nav.next(&b.way, me, 1.3);
    let gun = run.gear.magazine > 0;
    // Fists that send people flying, and harder if they are already in the air.
    let brawl = !gun && run.gear.attack.flings && run.gear.attack.air_push > 0.0;
    // With this one the second attack is exact, and much faster.
    let auto = run.part("merry_go_round") && run.gear.second.as_ref().is_some_and(|a| a.every > 0.0 && a.finds <= 0.0);
    let clicks = run.gear.attack.each;
    let reach = run.gear.attack.range;
    let lift_range = run.gear.second.as_ref().map_or(reach, |a| a.range);
    let target_air = target.as_ref().is_some_and(|t| s.enemy(t.6).is_some_and(|e| e.thrown && !e.on_ground));
    let target_floor = target.as_ref().is_some_and(|t| s.enemy(t.6).is_some_and(|e| e.on_ground));
    // Nothing loads this one but a kick.
    let kicks = run.gear.magazine > 0 && !run.gear.reloads() && s.arms.loaded == 0 && run.gear.second.is_some() && !run.part("merry_go_round");
    // Where this weapon works best.
    let want = if kicks { 1.6 } else if run.gear.attack.head > 1.0 { 11.0 } else if gun { 5.0 } else { reach * 0.88 };
    b.turn_in = b.turn_in.saturating_sub(1);
    if b.turn_in == 0 {
        b.side = -b.side;
        b.turn_in = HZ + (s.tick * 7919 % 150) as u32;
    }
    let mut go = Vec3::ZERO;
    let mut fire = false;
    let mut hop = false;
    let mut look = None;
    let clear = run.phase == Phase::Clear;
    let (mut slide, mut grab) = (false, false);
    match target.filter(|_| !clear) {
        Some((_, mid, far, hidden, wide, _, id)) => {
            if id != b.after {
                b.after = id;
                // Fists chain from one close one to the next sooner than the fitted wait.
                b.think = if brawl { g.skill.think.min(0.3) } else { g.skill.think };
            }
            look = Some(mid);
            let to = flat(mid - me).normalize_or_zero();
            let side = Vec3::new(-to.z, 0.0, to.x) * b.side;
            let ram = b.rams && !hidden && (mid.y - eye.y).abs() < 1.6;
            if hidden || far > want + 1.5 {
                go = next.map_or(to, |n| flat(n - me).normalize_or_zero());
                hop = next.is_some_and(|n| n.y > me.y + 0.55);
            } else if ram {
                go = to;
                slide = far < 6.0 && s.tick % 110 < 70;
                grab = s.arms.holding.is_some_and(|_| s.arms.held_for < if run.gear.second.as_ref().is_some_and(|a| a.orbit > 0.0) { 2.0 } else { 0.25 }) || (far > 2.5 && s.tick % 240 < 20);
            } else if far < want - 1.2 {
                go = -to + side * 0.8;
            } else {
                go = side + to * 0.1;
            }
            let mut aim_at = mid;
            if brawl && target_air {
                aim_at = crowd_aim(s, eye, id, mid);
                look = Some(aim_at);
            }
            let (yaw, pitch) = angles_to(aim_at - eye);
            let miss = angle_diff(yaw + b.off.0, g.hands.yaw).abs().max((pitch + b.off.1 - g.hands.pitch).abs());
            if !hidden {
                b.think -= DT;
            }
            fire = b.think <= 0.0 && !hidden && far < if kicks { 3.0 } else if gun { reach.min(11.0) } else { reach + wide * 0.5 } && miss < if kicks { 0.4 } else if brawl { 0.15 } else { 0.05 };
            if kicks {
                // A new press each time.
                (grab, fire) = (fire && s.tick % 10 < 5, false);
            }
            if brawl {
                let ready = s.arms.cooldown <= 0.0 && s.arms.windup.is_none() && s.arms.reloading <= 0.0;
                let stays = s.enemy(id).is_some_and(|e| s.data.enemies[&e.kind].lasts());
                let crowd = s.enemies.iter().any(|e| e.id != id && e.alive() && !e.calm() && e.pos.distance(me) < 9.0);
                // Lift somebody close, then punch them while they are still in the air.
                if !target_air && target_floor && !stays && crowd && far < lift_range + wide * 0.5 && ready {
                    (grab, fire) = (s.tick % 10 < 5, false);
                }
            }
        }
        None => {
            if let Some(n) = next.or(goal) {
                go = flat(n - me).normalize_or_zero();
                look = Some(eye + go * 5.0);
                hop = n.y > me.y + 0.55;
            }
        }
    }
    let lost = clear && b.quiet > 10.0 && b.quiet % 6.0 < 2.0;
    if lost {
        go = sim::look_dir((b.quiet / 6.0).floor() * 2.4, 0.0);
    }
    if careful && !(b.rams && g.sim.player.speed() > 7.0) {
        // Out of the way of whoever is running, and of balls about to land here.
        for e in &s.enemies {
            if let Act::Rush { dir, .. } = e.act {
                let to = flat(me - e.pos);
                if to.length() < 9.0 && to.dot(dir) > 0.0 {
                    let side = Vec3::new(-dir.z, 0.0, dir.x);
                    go = side * if to.dot(side) >= 0.0 { 1.0 } else { -1.0 };
                }
            }
        }
        // Back from a claw, a moment after it was raised.
        for e in s.enemies.iter().filter(|e| matches!(e.act, Act::Wind(t) if t > 0.2)) {
            let to = flat(me - e.pos);
            if g.skill.think > 0.0 && to.length() < 3.2 {
                go = to.normalize_or(go);
            }
        }
        // Nobody stands still in a crowd: away from everyone close, and a bit around them.
        if g.skill.think > 0.0 {
            let near = s.enemies.iter().filter(|e| e.alive() && e.pos.distance(me) < 4.5);
            let away = near.fold(Vec3::ZERO, |a, e| a + flat(me - e.pos).normalize_or_zero() / flat(me - e.pos).length().max(0.5));
            if away.length() > 0.45 {
                let away = away.normalize();
                go = (away + Vec3::new(-away.z, 0.0, away.x) * b.side * 0.9).normalize_or(go);
            }
        }
        for ball in &s.balls {
            let time = 0.7;
            let there = ball.at + ball.vel * time - Vec3::Y * 4.5 * time * time;
            if there.distance(me) < 3.5 {
                go = flat(me - there).normalize_or(go);
            }
        }
    }
    if let Some(n) = run.neighbour.filter(|n| flat(n.at - me).length() < 7.0) {
        go = flat(me - n.at).normalize_or(go);
    }
    if let Some(at) = look {
        let off = b.off;
        aim(g, at, off.0, off.1);
    }
    if g.sim.arms.tail.as_ref().is_some_and(|t| t.out()) && fire {
        // The Tailwhip is out: beat it back and forth.
        g.hands.yaw += if g.sim.tick % 40 < 20 { 0.09 } else { -0.09 };
    }
    let (sin, cos) = g.hands.yaw.sin_cos();
    g.hands.x = go.dot(Vec3::new(cos, 0.0, -sin));
    g.hands.z = go.dot(Vec3::new(-sin, 0.0, -cos));
    let stuck = g.sim.player.speed() < 1.5 && go != Vec3::ZERO && g.sim.tick % 60 < 8;
    // A person slides out of trouble.
    let dodge = g.skill.think > 0.0
        && g.sim.enemies.iter().any(|e| match e.act {
            Act::Wind(t) => t > 0.2 && e.pos.distance(me) < 3.2,
            Act::Rush { .. } => e.pos.distance(me) < 7.0,
            _ => false,
        })
        || g.skill.think > 0.0 && g.sim.run.as_ref().and_then(|r| r.small.as_ref()).is_some_and(|s| s.twirl.is_some_and(|t| t > 0.5) && g.sim.enemy(s.id).is_some_and(|e| e.pos.distance(me) < 5.0));
    // A judge on the ground swings at your knees, or slams a wave along the ground.
    let (mut judge_slide, mut judge_jump) = (false, false);
    let judges = g.sim.run.as_ref().and_then(|r| r.boss.as_ref()).and_then(|b| match &b.kind {
        Kind::Judges(j) => Some(j),
        _ => None,
    });
    let jdef = g.sim.map_def().room.as_ref().and_then(|r| r.boss.as_ref()).and_then(|b| b.judges.as_ref());
    if let (Some(j), Some(d)) = (judges, jdef) {
        for dj in &j.down {
            if let Some((mv, t)) = dj.windup
                && let Some(e) = g.sim.enemy(dj.id)
            {
                let dist = flat(me - e.pos).length();
                if mv == sim::boss::judges::Move::Sweep && dist < d.sweep[1] + 1.0 && t > d.sweep[0] * 0.55 {
                    judge_slide = true;
                }
            }
        }
        for w in &j.waves {
            let r = d.slam[2] * w.age;
            let dist = flat(me - w.at).length();
            if !w.hit && w.at.y + 1.8 > me.y && dist - r < d.slam[2] * 0.14 + 0.35 && dist >= r - 0.4 && g.sim.player.on_ground {
                judge_jump = true;
            }
        }
    }
    g.hands.buttons = if dodge || slide || judge_slide { Input::SLIDE } else { 0 } | if grab { Input::SECOND } else { 0 } | if fire { if auto { Input::SECOND } else if clicks && g.sim.tick % 24 >= 12 { 0 } else { Input::ATTACK } } else { 0 } | if hop && g.sim.tick % 20 < 8 || stuck || lost && g.sim.tick % 50 < 20 || judge_jump { Input::JUMP } else { 0 };
    // Burns some candle when the next ones are far away and there's plenty of it.
    let far = g.sim.enemies.iter().filter(|e| e.alive()).all(|e| e.pos.distance(me) > 12.0);
    let run = g.sim.run.as_ref();
    if run.is_some_and(|r| r.phase == Phase::Fight && r.can_burn(&g.sim.data) && r.wax > if r.flame.burning { 0.5 } else { 0.65 }) && far {
        g.hands.buttons |= Input::BURN;
    }
    if b.slams && g.sim.run.as_ref().is_some_and(|r| r.phase == Phase::Fight) {
        let p = &g.sim.player;
        let close = |far: f32| g.sim.enemies.iter().any(|e| e.alive() && flat(e.pos - me).length() < far && (e.pos.y - me.y).abs() < 8.0);
        if p.on_ground && close(5.0) && g.sim.tick % 90 < 6 {
            g.hands.buttons |= Input::JUMP;
        } else if !p.on_ground && p.vel.y < 1.0 && close(3.5) {
            g.hands.buttons |= Input::SLIDE;
        }
    }
    let before = g.sim.arms.since_attack;
    g.tick(&[])?;
    if g.sim.arms.since_attack < before {
        b.off = wobble(g, 5);
    }
    Ok(())
}

/// How each boss went: how many met it, how many got past it, and how long that took.
fn bosses(all: &[(&sim::run::Run, &Vec<(f32, f32, f32, f32, f32)>)]) -> Value {
    let mut by: BTreeMap<&str, (u32, u32, Vec<f32>, [f32; 4])> = BTreeMap::new();
    for (r, rooms) in all {
        let fights = r.plan[..=r.room as usize].iter().filter(|p| p.kind != sim::run::Stop::Calm);
        for (i, p) in fights.enumerate().filter(|(_, p)| p.kind == sim::run::Stop::Boss) {
            let past = i < r.fights as usize || matches!(r.phase, Phase::Over(sim::run::End::Won));
            let e = by.entry(&p.map).or_default();
            (e.0, e.1) = (e.0 + 1, e.1 + past as u32);
            e.2.extend(rooms.get(i).filter(|_| past).map(|x| x.0));
            if let Some(&(_, wax, _, harm, kills)) = rooms.get(i) {
                for (all, one) in e.3.iter_mut().zip([wax, (wax <= 0.002) as u32 as f32, harm, kills]) {
                    *all += one;
                }
            }
        }
    }
    // The one in the middle: a bot that gets lost for ten minutes says nothing about the boss.
    let middle = |mut t: Vec<f32>| {
        t.sort_by(f32::total_cmp);
        t.get(t.len() / 2).copied().unwrap_or(0.0)
    };
    by.into_iter().map(|(id, (met, past, time, [wax, dark, harm, kills]))| {
        let n = met.max(1) as f32;
        // The lowest the candle got, how often it went out, the health it cost and how many were killed.
        (id.to_string(), json!({ "met": met, "past": past, "seconds": r1(middle(time)), "lowest_candle": r1(wax / n * 100.0), "candle_out": dark, "damage": r1(harm / n), "kills": r1(kills / n) }))
    }).collect::<serde_json::Map<_, _>>().into()
}

/// The level of each mask at the end of the runs that were won, and how many wore it.
fn won_masks(all: &[&sim::run::Run]) -> Value {
    let mut by: BTreeMap<&str, Vec<u32>> = BTreeMap::new();
    for m in all.iter().filter(|r| r.phase == Phase::Over(sim::run::End::Won)).flat_map(|r| &r.masks) {
        by.entry(&m.id).or_default().push(m.level);
    }
    by.into_iter().map(|(id, l)| (id.to_string(), json!([r1(l.iter().sum::<u32>() as f32 / l.len() as f32), l.len()]))).collect::<serde_json::Map<_, _>>().into()
}

/// What the bots are asked to do.
#[derive(Default)]
pub struct Plan {
    pub weapon: String,
    pub skill: String,
    pub games: usize,
    pub seed: u64,
    pub minutes: f32,
    pub night: sim::night::Night,
    /// Things they start with, like `part/needle`.
    pub give: Vec<String>,
    pub rams: bool,
    pub slams: bool,
    pub stays: bool,
    pub safe: bool,
    /// The first run goes into this file, and every run into this folder.
    pub record: Option<PathBuf>,
    pub keep: Option<PathBuf>,
}

/// Seconds in which nothing at all happens before somebody should have a look: in a fight, and with the doors open.
const QUIET: f32 = 45.0;
const LOST: f32 = 60.0;

pub fn runs(data: Arc<Data>, plan: &Plan, reports: &Path) -> Result<Value, String> {
    let Plan { weapon, skill, games, minutes, seed, night, rams, slams, stays, safe, .. } = plan;
    let (weapon, skill, games, minutes, seed) = (weapon.as_str(), skill.as_str(), *games, *minutes, *seed);
    let (rams, slams, stays, safe, record) = (*rams, *slams, *stays, *safe, plan.record.as_deref());
    if !data.weapons.contains_key(weapon) {
        return Err(format!("no weapon \"{weapon}\""));
    }
    let hands = Skill::named(skill)?;
    night.known(&data)?;
    let mut start = vec![Command::Night(night.clone()), Command::Run(weapon.into())];
    for t in &plan.give {
        let (what, rank) = Thing::named(&data, weapon, t)?;
        start.push(Command::Try { what, rank });
    }
    if let Some(d) = &plan.keep {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    let first = data.maps.keys().next().unwrap().clone();
    let all = each(games, |i| {
        let mut g = Game::new(data.clone(), &first, seed + i as u64).unwrap();
        g.reports = Some(reports.to_path_buf());
        g.skill = hands;
        let mut b = Bot { stays, safe, rams, slams, side: 1.0, turn_in: 1, way: Field::default(), way_age: 99, off: (0.0, 0.0), reading: 0, after: 0, think: 0.0, shopped: 0, straight: (seed + i as u64) % 4 == 3 && weapon != "whip", quiet: 0.0 };
        let mut fault = g.tick(&start).err();
        // Seconds without anything happening, where that was already written down, and what was.
        let (mut quiet, mut told, mut stuck): (f32, u32, Vec<Value>) = (0.0, u32::MAX, vec![]);
        // Seconds in each room, and the lowest the candle and your health got there.
        let mut rooms: Vec<(f32, f32, f32, f32, f32)> = vec![];
        let (mut called, mut harmed, mut knocked, mut found, mut shops) = (0, 0.0, 0, 0, 0);
        let mut by: BTreeMap<String, f32> = BTreeMap::new();
        // Somebody big: who, how long it took, whether they fell, and the health it cost.
        let mut small: Vec<(String, f32, bool, f32)> = vec![];
        while fault.is_none() && g.sim.seconds() < minutes * 60.0 {
            if matches!(g.sim.run.as_ref().unwrap().phase, Phase::Over(_)) {
                break;
            }
            g.log.clear();
            if let Some(r) = g.sim.run.as_ref().filter(|_| b.safe) {
                // As orders, so they are in the recording.
                if r.health < r.most_health {
                    g.todo.push(Command::Health(1.0));
                }
                if r.wax < 0.4 {
                    g.todo.push(Command::Candle(0.4));
                }
            }
            fault = play(&mut g, &mut b, skill != "new").err();
            let r = g.sim.run.as_ref().unwrap();
            let news = g.sim.events.iter().any(|e| matches!(e, Event::Hit { .. } | Event::Kill { .. } | Event::Harmed { .. } | Event::Room { .. } | Event::Cleared | Event::Took { .. }));
            quiet = if news || r.waits() { 0.0 } else { quiet + DT };
            b.quiet = quiet;
            let lost = r.phase == Phase::Clear && quiet > LOST;
            if (lost || r.phase == Phase::Fight && quiet > QUIET) && told != r.room {
                told = r.room;
                let what = format!("stuck in {} {}", g.sim.map, if lost { "with the doors open" } else { "in a fight" });
                let file = crate::game::report(reports, &what, &g.replay).ok().map(|f| f.0);
                stuck.push(json!({ "seed": seed + i as u64, "what": what, "at_second": r1(g.sim.seconds()), "me": crate::game::round3(g.sim.player.pos),
                    "left": g.sim.enemies.iter().filter(|e| e.alive()).take(4).map(|e| json!([e.kind, crate::game::round3(e.pos)])).collect::<Vec<_>>(), "recording": file }));
            }
            if lost {
                break;
            }
            // The quiet room doesn't count.
            while rooms.len() <= r.fights as usize && r.place().kind != sim::run::Stop::Calm {
                rooms.push((0.0, 1.0, 1.0, 0.0, 0.0));
            }
            let Some(last) = rooms.last_mut() else { continue };
            if r.phase == Phase::Fight && !r.waits() {
                last.0 += DT;
                last.1 = last.1.min(r.wax);
                last.2 = last.2.min(r.health / r.most_health);
            }
            if let (Some(s), Some(now)) = (r.small.as_ref().filter(|s| !s.calm && s.over.is_none()), small.last_mut()) {
                now.1 = s.age;
            }
            for e in &g.sim.events {
                match e {
                    Event::Neighbour { here: true } => called += 1,
                    Event::Small { calm: false, .. } | Event::Angry { .. } => small.extend(r.small.as_ref().map(|s| (s.kind.clone(), 0.0, false, 0.0))),
                    Event::SmallDown { .. } => small.iter_mut().last().into_iter().for_each(|s| s.2 = true),
                    Event::Kill { crash, .. } => {
                        knocked += *crash as u32;
                        last.4 += 1.0;
                    }
                    Event::Teeth { got } => found += got,
                    Event::Door { kind: DoorKind::Shop } => shops += 1,
                    Event::Harmed { damage, .. } => {
                        harmed += damage;
                        last.3 += damage;
                        if let Some(s) = small.last_mut().filter(|s| !s.2 && r.small.is_some()) {
                            s.3 += damage;
                        }
                        *by.entry(format!("{damage:.0}")).or_default() += 1.0;
                    }
                    _ => {}
                }
            }
        }
        if let Some(p) = record.filter(|_| i == 0) {
            fault = fault.or(std::fs::write(p, json!({ "replay": g.replay }).to_string()).err().map(|e| e.to_string()));
        }
        if let Some(d) = &plan.keep {
            let about = sim::replay::About::of(&g.sim, &format!("bot {skill}"));
            let to = d.join(format!("{weapon}-{skill}-{}.run", seed + i as u64));
            fault = fault.or(std::fs::write(&to, g.replay.pack(&about)).err().map(|e| format!("{}: {e}", to.display())));
        }
        let r = g.sim.run.clone().unwrap();
        // Where it was when it didn't work out, to find places that are hard to get to.
        let left = json!({ "seed": seed + i as u64, "end": r.phase, "room": g.sim.map, "me": crate::game::round3(g.sim.player.pos),
            "left": g.sim.enemies.iter().filter(|e| e.alive()).take(4).map(|e| json!([e.kind, crate::game::round3(e.pos)])).collect::<Vec<_>>() });
        (r, rooms, called, harmed, by, fault, left, knocked, found, shops, small, stuck)
    });
    let n = all.len() as f32;
    let mut ends: BTreeMap<String, u32> = BTreeMap::new();
    let mut hits: BTreeMap<String, f32> = BTreeMap::new();
    for a in &all {
        let end = match a.0.phase {
            Phase::Over(e) => format!("{e:?}").to_lowercase(),
            _ => "ran out of time".into(),
        };
        *ends.entry(end).or_default() += 1;
        for (k, v) in &a.4 {
            *hits.entry(k.clone()).or_default() += v / n;
        }
    }
    let mut small: BTreeMap<&str, (u32, u32, f32, f32)> = BTreeMap::new();
    for (kind, time, fell, cost) in all.iter().flat_map(|a| &a.10) {
        let e = small.entry(kind).or_default();
        (e.0, e.1, e.2, e.3) = (e.0 + 1, e.1 + *fell as u32, e.2 + time, e.3 + cost);
    }
    let small: BTreeMap<_, _> = small.into_iter().map(|(k, (met, fell, time, cost))| (k, json!({ "met": met, "fell": fell, "seconds": r1(time / met as f32), "damage": r1(cost / met as f32) }))).collect();
    let longest = all.iter().map(|a| a.1.len()).max().unwrap_or(0);
    let rooms: Vec<Value> = (0..longest)
        .filter_map(|i| {
            let seen: Vec<_> = all.iter().filter_map(|a| a.1.get(i)).collect();
            let k = seen.len() as f32;
            (k > 0.0).then(|| {
                json!({ "room": i + 1, "reached": seen.len(), "seconds": r1(seen.iter().map(|s| s.0).sum::<f32>() / k),
                        "lowest_candle": r2(seen.iter().map(|s| s.1).sum::<f32>() / k),
                        "lowest_health": r2(seen.iter().map(|s| s.2).sum::<f32>() / k),
                        "damage": r1(seen.iter().map(|s| s.3).sum::<f32>() / k), "kills": r1(seen.iter().map(|s| s.4).sum::<f32>() / k) })
            })
        })
        .collect();
    let mean = |f: &dyn Fn(&sim::run::Run) -> f32| r1(all.iter().map(|a| f(&a.0)).sum::<f32>() / n);
    let faults: Vec<_> = all.iter().enumerate().filter_map(|(i, a)| a.5.as_ref().map(|f| json!({ "seed": seed + i as u64, "problem": f }))).collect();
    let stuck: Vec<&Value> = all.iter().flat_map(|a| &a.11).collect();
    Ok(json!({
        "stuck": stuck.len(), "first_stuck": stuck.into_iter().take(5).collect::<Vec<_>>(), "given": plan.give,
        "weapon": weapon, "skill": skill, "games": games, "threads": threads(), "ends": ends,
        "bosses": bosses(&all.iter().map(|a| (&a.0, &a.1)).collect::<Vec<_>>()),
        "small": small,
        "minutes": mean(&|r| r.time / 60.0), "kills": mean(&|r| r.kills as f32), "kills_by_knocking": r1(all.iter().map(|a| a.7 as f32).sum::<f32>() / n), "levels": mean(&|r| r.level as f32),
        "health_lost": r1(all.iter().map(|a| a.3).sum::<f32>() / n), "hits_by_damage": hits.iter().map(|(k, v)| (k.clone(), json!(r1(*v)))).collect::<serde_json::Map<_, _>>(),
        "neighbour_came": r1(all.iter().map(|a| a.2 as f32).sum::<f32>() / n),
        "teeth": mean(&|r| r.teeth as f32), "masks": mean(&|r| r.masks.len() as f32), "mask_levels": mean(&|r| r.masks.iter().map(|m| m.level).sum::<u32>() as f32), "parts": mean(&|r| r.parts.len() as f32),
        "best_mask": mean(&|r| r.masks.iter().map(|m| m.level).max().unwrap_or(0) as f32), "masks_when_won": won_masks(&all.iter().map(|a| &a.0).collect::<Vec<_>>()), "shops": r1(all.iter().map(|a| a.9 as f32).sum::<f32>() / n), "teeth_found": r1(all.iter().map(|a| a.8 as f32).sum::<f32>() / n),
        "lost": all.iter().filter(|a| a.0.phase != Phase::Over(sim::run::End::Won)).take(8).map(|a| a.6.clone()).collect::<Vec<_>>(),
        "rooms": rooms, "faults": faults.len(), "first_faults": faults.into_iter().take(5).collect::<Vec<_>>(),
    }))
}
