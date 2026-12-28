//! For slow builds: the iron ball on the end of the whip, the gear that makes you heavy, and the floors that break under you.

use crate::data::{Attack, Data};
use crate::items::much;
use crate::player::{flat, slide_move};
use crate::run::Run;
use crate::world::{Event, Hurt, Sim};
use crate::{DT, angle_diff, angles_to, look_dir};
use glam::Vec3;
use serde::Serialize;

/// How long the chain is while the ball lies on the ground, how thick the ball is, and how far it goes to each side.
const CHAIN: f32 = 2.9;
pub const IRON: f32 = 0.42;
const WIDE: f32 = 2.05;
/// Seconds of one swing.
const SWING: f32 = 0.44;

/// The ball. It lies there, gets dragged along, and flies when you attack.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Iron {
    pub at: Vec3,
    /// Where it was one step ago.
    pub was: Vec3,
    pub vel: Vec3,
    pub on_ground: bool,
    pub swing: Option<Swing>,
    /// Which side it comes from next: 1 is right.
    pub side: f32,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Swing {
    pub age: f32,
    from: Vec3,
    /// Where it is on its way around you, 0 is where you look and positive is right.
    pub turn: f32,
    far: f32,
    damage: f32,
    push: f32,
    lift: f32,
    /// From here on it's the ball, before that it's only the chain.
    ball: f32,
    sweet: f32,
    #[serde(skip)]
    hit: Vec<u32>,
}

fn has(sim: &Sim) -> bool {
    sim.run.as_ref().is_some_and(|r| r.weapon == sim.arms.weapon && r.part("ball_and_chain"))
}

/// An attack with the ball on the end. It goes all the way around in front of you.
pub(crate) fn swing(sim: &mut Sim, def: &Attack) -> bool {
    if !has(sim) {
        return false;
    }
    let at = sim.player.middle(&sim.data.movement);
    let iron = sim.iron.get_or_insert_with(|| Iron { at, was: at, vel: Vec3::ZERO, on_ground: false, swing: None, side: 1.0 });
    let far = def.range;
    // Three cords would hit three times.
    let twice = sim.run.as_mut().is_some_and(|r| std::mem::take(&mut r.twice));
    let damage = def.damage * def.pellets.max(1) as f32 * if twice { 2.0 } else { 1.0 };
    let ball = def.sweet_from.unwrap_or(far);
    let side = iron.side;
    iron.swing = Some(Swing { age: 0.0, from: iron.at, turn: side * WIDE, far, damage, push: def.push, lift: def.lift, ball, sweet: def.sweet_damage, hit: vec![] });
    let (eye, look) = (sim.player.eye(&sim.data.movement), sim.player.look());
    crate::boss::bat(sim, eye, look, far, 2.4);
    // Down on the floor as you fall, and it throws you up like a crack would.
    let floor = sim.solid.ray(eye, look, far).1.is_some_and(|h| h.n.y > 0.6);
    if def.floor_hop > 0.0 && floor && !sim.arms.hopped && !sim.player.on_ground && sim.player.vel.y < 0.0 {
        sim.player.vel.y = def.floor_hop;
        (sim.player.slamming, sim.arms.hopped) = (false, true);
        sim.events.push(Event::FloorHop);
    }
    sim.events.push(Event::Heave { at, side });
    true
}

/// The ball, once in every step.
pub(crate) fn step(sim: &mut Sim) {
    if !has(sim) {
        sim.iron = None;
        return;
    }
    let data = sim.data.clone();
    let hand = sim.player.middle(&data.movement);
    let yaw = sim.player.yaw;
    let mut iron = sim.iron.take().unwrap_or_else(|| Iron { at: hand + look_dir(yaw, 0.0) * 1.2, was: hand, vel: Vec3::ZERO, on_ground: false, swing: None, side: 1.0 });
    // You went somewhere else, or it hangs behind something.
    if iron.at.distance(hand) > CHAIN + 9.0 {
        (iron.at, iron.vel, iron.swing) = (hand, Vec3::ZERO, None);
    }
    let before = iron.at;
    iron.was = before;
    if let Some(mut s) = iron.swing.take() {
        s.age += DT;
        let q = (s.age / SWING).min(1.0);
        // Slow at first, and then nothing holds it.
        let way = q * q * (3.0 - 2.0 * q);
        let turn = iron.side * WIDE * (1.0 - 2.0 * way);
        let was = std::mem::replace(&mut s.turn, turn);
        let dir = look_dir(yaw - turn, sim.player.pitch * turn.cos().max(0.0));
        let free = sim.solid.ray(hand, dir, s.far).0 - IRON * 0.5;
        let goal = hand + dir * free.max(0.4);
        iron.at = s.from.lerp(goal, (s.age / 0.10).min(1.0));
        sweep(sim, &data, &mut s, hand, yaw, was, turn, free);
        // Weight in the hands: you go with it a little.
        iron.vel = ((iron.at - before) / DT).clamp_length_max(26.0);
        iron.on_ground = false;
        if q < 1.0 {
            iron.swing = Some(s);
        } else {
            if s.hit.is_empty() {
                crate::weapon::bell_hit(sim, false);
            }
            iron.side = -iron.side;
            iron.vel *= 0.45;
            if let Some(t) = &mut sim.arms.tail {
                t.hit.extend(s.hit.iter().map(|id| (*id, 0.0)));
            }
        }
    } else if let Some(far) = sim.arms.tail.as_ref().filter(|t| t.out()).and_then(|t| Some(t.def.as_ref()?.range)) {
        // On the Tailwhip it hangs out there in front of you, and comes along when you turn.
        let dir = look_dir(yaw, sim.player.pitch);
        let goal = hand + dir * (sim.solid.ray(hand, dir, far).0 - IRON * 0.5).max(0.4);
        iron.at += (goal - iron.at) * (16.0 * DT).min(1.0);
        iron.vel = ((iron.at - before) / DT).clamp_length_max(26.0);
        iron.on_ground = false;
    } else {
        iron.vel.y -= data.movement.air.gravity * DT;
        if iron.on_ground {
            iron.vel -= flat(iron.vel) * (3.4 * DT);
        }
        let half = Vec3::splat(IRON * 0.8);
        let (at, vel, ground, _) = slide_move(&sim.solid, iron.at, iron.vel, half, DT, 0.6, iron.on_ground);
        (iron.at, iron.vel, iron.on_ground) = (at, vel, ground.is_some());
        // The chain is tight: it comes along, over whatever is in the way.
        let off = iron.at - hand;
        if off.length() > CHAIN {
            let out = off.normalize();
            let pull = iron.vel.dot(out).max(0.0);
            iron.vel -= out * pull;
            let goal = hand + out * CHAIN;
            // Behind something it gets over it, or in the end right through: nobody wants to go back for it.
            let k = if off.length() > CHAIN + 2.0 { 1.0 } else { sim.solid.trace(iron.at, goal - iron.at, half).t };
            let to = iron.at + (goal - iron.at) * k * (14.0 * DT).min(1.0);
            iron.vel += (to - iron.at) / DT * 0.12;
            iron.at = to;
            if k < 0.05 && off.length() > CHAIN + 1.0 {
                iron.vel.y = iron.vel.y.max(5.0);
            }
        }
        roll(sim, &data, &iron);
    }
    sim.iron = Some(iron);
}

/// Everybody between where it was and where it is now, and everybody the chain goes through.
#[allow(clippy::too_many_arguments)]
fn sweep(sim: &mut Sim, data: &Data, s: &mut Swing, hand: Vec3, yaw: f32, was: f32, now: f32, far: f32) {
    let pitch = sim.player.pitch;
    let mut hits = vec![];
    for e in sim.enemies.iter().filter(|e| e.alive() && !e.grabbed && !s.hit.contains(&e.id)) {
        let d = &data.enemies[&e.kind];
        let to = flat(e.pos - hand);
        let l = to.length();
        if l > far + IRON + d.width * 0.5 + 0.35 {
            continue;
        }
        let turn = -angle_diff(angles_to(to).0, yaw);
        let half = ((d.width * 0.5 + 0.3) / l.max(0.7)).atan();
        if l > 0.8 && (turn > was.max(now) + half || turn < was.min(now) - half) {
            continue;
        }
        // The higher you look the higher it goes.
        let y = hand.y + (pitch * turn.cos().max(0.0)).tan() * l;
        if y > e.pos.y + d.height + 0.75 || y < e.pos.y - 0.75 {
            continue;
        }
        let mid = e.middle(d) - hand;
        if sim.solid.ray(hand, mid.normalize_or_zero(), mid.length()).1.is_none() {
            hits.push((e.id, to.normalize_or(look_dir(yaw, 0.0)), l > s.ball.min(far * 0.8)));
        }
    }
    let side = (now - was).signum();
    let part = |id: &str| sim.run.as_ref().is_some_and(|r| r.part(id));
    let (hooks, pulls) = (part("fish_hooks"), sim.run.as_ref().is_some_and(|r| r.has(crate::data::Stat::Reach)));
    if !hits.is_empty() && s.hit.is_empty() {
        sim.arms.now_second = false;
        crate::items::landed(sim);
        crate::weapon::bell_hit(sim, true);
    }
    for (id, out, ball) in hits {
        s.hit.push(id);
        // It goes the way the ball goes, and a bit away from you.
        let along = Vec3::new(-out.z, 0.0, out.x) * side;
        let (damage, crit) = crate::run::worth(sim, id, s.damage * if ball { s.sweet } else { 1.0 });
        // With a longer reach they come to you instead.
        let out = if pulls && ball { -out } else { out };
        let push = (along * 1.2 + out).normalize_or(out) * s.push * 3.2 + Vec3::Y * (s.lift + 2.5);
        sim.hurt(id, Hurt { damage, push, sweet: ball, crit, knock: true, ..Default::default() });
        if let Some(e) = sim.enemy_mut(id) {
            e.fling();
        }
        if hooks {
            crate::weapon::hook(sim, id, damage);
        }
        let at = sim.iron.as_ref().map_or(hand + out * 2.0, |i| i.at);
        sim.events.push(Event::Clang { at });
    }
}

/// Dragged fast enough it knocks people over too.
fn roll(sim: &mut Sim, data: &Data, iron: &Iron) {
    let speed = flat(iron.vel).length();
    if speed < 6.0 {
        return;
    }
    let near: Vec<u32> = sim
        .enemies
        .iter()
        .filter(|e| e.alive() && !e.grabbed && e.since_ram > 0.6 && flat(e.pos - iron.at).length() < IRON + data.enemies[&e.kind].width * 0.5 + 0.1 && (iron.at.y - e.pos.y).abs() < 1.2)
        .map(|e| e.id)
        .collect();
    for id in near {
        let (damage, crit) = crate::run::worth(sim, id, speed * 1.6);
        sim.hurt(id, Hurt { damage, push: flat(iron.vel) * 0.7 + Vec3::Y * 4.0, crit, knock: true, ..Default::default() });
        if let Some(e) = sim.enemy_mut(id) {
            e.since_ram = 0.0;
        }
        sim.events.push(Event::Clang { at: iron.at });
    }
}

// --- Ballast -------------------------------------------------------------------

impl Run {
    /// Nothing pushes you.
    pub fn stands(&self) -> bool {
        self.item("ballast")
    }
}
impl Sim {
    /// Something pushes you, and throws you up. Unless you're too heavy for that.
    pub(crate) fn shoved(&mut self, push: Vec3, up: f32) {
        if self.run.as_ref().is_some_and(|r| r.stands()) {
            return;
        }
        if push != Vec3::ZERO {
            self.player.push(push, 30.0);
        }
        self.player.vel.y = self.player.vel.y.max(up);
        self.player.on_ground = false;
    }
}

/// A slam on a wooden floor goes through it, and everybody on it comes along.
pub(crate) fn floors(sim: &mut Sim) {
    if !sim.run.as_ref().is_some_and(|r| r.stands()) || !sim.events.iter().any(|e| matches!(e, Event::Land { slam: true, .. })) {
        return;
    }
    let me = sim.player.pos;
    let under = |b: &crate::collide::Brush, at: Vec3, r: f32| (at.y - b.max.y).abs() < 0.35 && at.x > b.min.x - r && at.x < b.max.x + r && at.z > b.min.z - r && at.z < b.max.z + r;
    let Some(i) = sim.solid.brushes.iter().position(|b| b.weak && under(b, me, 0.3)) else { return };
    let b = std::sync::Arc::make_mut(&mut sim.solid).brushes.remove(i);
    let hurts = much(&sim.data, "ballast", 3);
    let fall: Vec<u32> = sim.enemies.iter().filter(|e| e.alive() && under(&b, e.pos, 0.1)).map(|e| e.id).collect();
    for id in fall {
        sim.hurt(id, Hurt { damage: hurts, push: Vec3::Y * -4.0, knock: true, ..Default::default() });
        if let Some(e) = sim.enemy_mut(id) {
            (e.on_ground, e.down) = (false, e.down.max(1.4));
        }
    }
    // You're still on your way down.
    let p = &mut sim.player;
    (p.on_ground, p.sliding, p.slamming) = (false, false, true);
    p.vel.y = -14.0;
    sim.events.push(Event::Through { at: (b.min + b.max) * 0.5, size: b.max - b.min });
    crate::run::walk_again(sim);
}

/// A slam on the ground with Ballast sends a wave out. It is wider and harder the higher you fell.
pub(crate) fn slamwave(sim: &mut Sim) {
    if !sim.run.as_ref().is_some_and(|r| r.stands()) {
        return;
    }
    let Some(fall) = sim.events.iter().find_map(|e| match e {
        Event::Land { fall, slam: true, .. } => Some(*fall),
        _ => None,
    }) else {
        return;
    };
    let data = sim.data.clone();
    let at = sim.player.pos;
    let a = |i: usize| much(&data, "ballast", i);
    let wide = (a(6) + fall * a(7)).min(a(8));
    let hard = (a(9) + fall * a(10)).min(a(11));
    let lift = a(12);
    sim.events.push(Event::Shock { at, wide, hard });
    let near: Vec<(u32, Vec3)> = sim
        .enemies
        .iter()
        .filter(|e| e.alive() && !e.grabbed)
        .map(|e| (e.id, e.pos - at))
        .filter(|(_, d)| flat(*d).length() < wide && d.y.abs() < 2.6)
        .collect();
    for (id, d) in near {
        let far = flat(d).length();
        let less = 1.0 - 0.4 * (far / wide).min(1.0);
        let away = flat(d).normalize_or(sim.player.look().with_y(0.0).normalize_or(Vec3::X));
        let push = away * hard * 0.35 * less + Vec3::Y * lift * (0.6 + 0.4 * less);
        sim.hurt(id, Hurt { damage: hard * less, push, knock: true, ..Default::default() });
        if let Some(e) = sim.enemy_mut(id).filter(|e| e.alive() && e.down > 0.0) {
            e.fling();
        }
    }
}

// --- The Penitent ----------------------------------------------------------------

/// On your feet, on your way, and no faster than they carry you.
pub fn walks(sim: &Sim) -> bool {
    let p = &sim.player;
    p.on_ground && !p.sliding && p.speed() > 1.2 && p.speed() < sim.movement().run.speed + 0.8
}
/// How much slower somebody is this close to you.
pub fn slowed(power: f32, far: f32) -> f32 {
    if far < NEAR { power } else { 0.0 }
}
/// How far the Penitent reaches.
pub const NEAR: f32 = 7.5;
