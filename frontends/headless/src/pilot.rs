//! Turns what an agent asks for into hands on a controller, one tick at a time.
//! Everything goes through the same inputs a person has. Nothing here can cheat.

use crate::game::Game;
use serde::Deserialize;
use sim::{Command, HZ, Input, Vec3, angle_diff, angles_to};

/// One thing to do. Without `do` it just holds the inputs for a while.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Step {
    #[serde(rename = "do")]
    pub what: Option<String>,
    pub seconds: Option<f32>,
    pub ticks: Option<u32>,
    /// Hold until this happens: ground, air, falling, stopped, ready.
    pub until: Option<String>,
    /// Buttons that are down: jump, slide, attack, second, reload, gear, gear2.
    pub hold: Option<Vec<String>>,
    pub x: Option<f32>,
    pub z: Option<f32>,
    /// Degrees.
    pub yaw: Option<f32>,
    pub pitch: Option<f32>,
    pub turn: Option<f32>,
    pub at: Option<Vec<f32>>,
    pub enemy: Option<Target>,
    pub near: Option<f32>,
    pub slide: bool,
    pub times: Option<u32>,
    pub with: Option<String>,
    pub error_ms: Option<f32>,
    pub slam: bool,
    pub timeout: Option<f32>,
    pub command: Option<Command>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum Target {
    Id(u32),
    Name(String),
}

pub const HELP: &str = "steps: {seconds|ticks|until, x, z, yaw, pitch, turn, hold:[jump,slide,attack,second,reload]} | \
{do:go_to, at:[x,z]|enemy|gate, slide, near} | {do:look_at, at:[x,y,z]|enemy} | {do:attack, enemy, times, near} | \
{do:throw, enemy, yaw} | {do:slam_on, enemy} | {do:land, with:slide|jump|nothing, error_ms, slam} | {do:command, command:{weapon:\"shotgun\"}|{run:\"whip\"}|{room:2}|{pick:0}|\"talk\"|\"leave\"}. \
In a run, time stands still while run.choose has cards: pick one (0 is the first). \
At the smith's: {put_on:{part:\"needle\", instead:\"spinning_top\"}} (instead only with a full weapon), {take_off:\"needle\"}, {sell:\"needle\"}, \"leave\". \
Without a run: {try:{what:{mask:\"eel\"}}}, {try:{what:{stat:\"damage\"}, rank:2}}, {take_back:{mask:\"eel\"}}, {mask_level:{mask:\"eel\", level:5}}, {health:0.5}, \"bare\". The op things lists all there is.";

type Done = Result<String, String>;

/// Runs steps in order. Stops at the first one that didn't work and says why.
pub fn run(g: &mut Game, steps: &[Step]) -> Result<(usize, String), String> {
    for (i, s) in steps.iter().enumerate() {
        let end = one(g, s).map_err(|e| format!("step {i}: {e}"))?;
        if end != "done" {
            return Ok((i, end));
        }
    }
    Ok((steps.len(), "done".into()))
}

fn one(g: &mut Game, s: &Step) -> Done {
    let limit = |d: f32| (s.timeout.unwrap_or(d).clamp(0.0, 120.0) * HZ as f32) as u32;
    match s.what.as_deref() {
        None | Some("hold") => hold(g, s),
        Some("command") => {
            let c = s.command.clone().ok_or("command is missing")?;
            g.tick(&[c])?;
            g.hands.yaw = g.sim.player.yaw;
            Ok("done".into())
        }
        Some("look_at") => {
            for _ in 0..limit(2.0) {
                let Some(at) = point(g, s, true)? else { return Ok("the target is gone".into()) };
                let off = aim(g, at, 0.0, 0.0);
                g.tick(&[])?;
                if off < 0.01 {
                    return Ok("done".into());
                }
            }
            Ok("ran out of time".into())
        }
        Some("go_to") => go_to(g, s, limit(20.0)),
        Some("attack") => attack(g, s, limit(12.0)),
        Some("throw") => throw(g, s, limit(6.0)),
        Some("slam_on") => slam_on(g, s, limit(6.0)),
        Some("land") => land(g, s, limit(8.0)),
        Some(x) => Err(format!("I don't know how to \"{x}\". {HELP}")),
    }
}

fn buttons(names: &[String]) -> Result<u8, String> {
    names.iter().try_fold(0, |b, n| {
        Ok(b | match n.as_str() {
            "jump" => Input::JUMP,
            "slide" => Input::SLIDE,
            "attack" => Input::ATTACK,
            "second" => Input::SECOND,
            "reload" => Input::RELOAD,
            "gear" => Input::GEAR,
            "gear2" => Input::GEAR2,
            "burn" => Input::BURN,
            _ => return Err(format!("no button \"{n}\"")),
        })
    })
}

fn hold(g: &mut Game, s: &Step) -> Done {
    g.hands.x = s.x.unwrap_or(0.0);
    g.hands.z = s.z.unwrap_or(0.0);
    if let Some(y) = s.yaw {
        g.hands.yaw = y.to_radians();
    }
    if let Some(t) = s.turn {
        g.hands.yaw += t.to_radians();
    }
    if let Some(p) = s.pitch {
        g.hands.pitch = p.to_radians();
    }
    g.hands.buttons = buttons(s.hold.as_deref().unwrap_or(&[]))?;
    let ticks = match (s.ticks, s.seconds) {
        (Some(t), _) => t,
        (_, Some(sec)) => (sec.clamp(0.0, 120.0) * HZ as f32).round() as u32,
        _ => (s.timeout.unwrap_or(if s.until.is_some() { 5.0 } else { 0.0 }).clamp(0.0, 120.0) * HZ as f32) as u32,
    };
    for _ in 0..ticks.min(120 * HZ) {
        g.tick(&[])?;
        let p = &g.sim.player;
        let there = match s.until.as_deref() {
            None => false,
            Some("ground") => p.on_ground,
            Some("air") => !p.on_ground,
            Some("falling") => !p.on_ground && p.vel.y < 0.0,
            Some("stopped") => p.speed() < 0.05,
            Some("ready") => g.sim.arms.cooldown <= 0.0 && g.sim.arms.reloading <= 0.0,
            Some(u) => return Err(format!("I can't wait for \"{u}\", use ground, air, falling, stopped or ready")),
        };
        if there {
            return Ok("done".into());
        }
    }
    Ok(if s.until.is_some() { "ran out of time" } else { "done" }.into())
}

fn target(g: &Game, t: &Target) -> Result<Option<u32>, String> {
    match t {
        Target::Id(id) => Ok(g.sim.enemy(*id).filter(|e| e.alive()).map(|e| e.id)),
        Target::Name(n) if n == "nearest" => {
            let from = g.sim.player.pos;
            Ok(g.sim
                .enemies
                .iter()
                .filter(|e| e.alive())
                .min_by(|a, b| a.pos.distance_squared(from).total_cmp(&b.pos.distance_squared(from)))
                .map(|e| e.id))
        }
        Target::Name(n) => Err(format!("enemy must be a number or \"nearest\", not \"{n}\"")),
    }
}

/// Where a step points at. None if it was an enemy that is dead now.
fn point(g: &Game, s: &Step, middle: bool) -> Result<Option<Vec3>, String> {
    if let Some(t) = &s.enemy {
        let Some(id) = target(g, t)? else { return Ok(None) };
        let e = g.sim.enemy(id).unwrap();
        return Ok(Some(if middle { e.middle(&g.sim.data.enemies[&e.kind]) } else { e.pos }));
    }
    match s.at.as_deref() {
        Some([x, z]) => Ok(Some(Vec3::new(*x, g.sim.player.pos.y, *z))),
        Some([x, y, z]) => Ok(Some(Vec3::new(*x, *y, *z))),
        Some(_) => Err("at must be [x, z] or [x, y, z]".into()),
        None if s.with.as_deref() == Some("gate") || s.what.as_deref() == Some("go_to") => {
            let c = g.sim.map_def().course.as_ref().ok_or("this map has no course")?;
            let next = if g.sim.lap.running { g.sim.lap.next } else { 0 };
            Ok(c.gate.get(next).map(|c| c.at))
        }
        None => Err("say where, with at or enemy".into()),
    }
}

/// Turns towards a point as fast as these hands can. Returns how far off the aim still is, in radians.
pub fn aim(g: &mut Game, at: Vec3, off_yaw: f32, off_pitch: f32) -> f32 {
    let eye = g.sim.player.eye(&g.sim.data.movement);
    let (yaw, pitch) = angles_to(at - eye);
    let by = g.skill.turn_speed.to_radians() / HZ as f32;
    let dy = angle_diff(yaw + off_yaw, g.hands.yaw);
    let dp = pitch + off_pitch - g.hands.pitch;
    g.hands.yaw += dy.clamp(-by, by);
    g.hands.pitch += dp.clamp(-by, by);
    (dy.abs() - by).max(0.0).hypot((dp.abs() - by).max(0.0))
}

pub fn wobble(g: &Game, salt: u64) -> (f32, f32) {
    let mut r = sim::Rng::new(g.sim.tick * 31 + g.sim.seed + salt);
    r.next_u32();
    let a = g.skill.aim_degrees.to_radians();
    (r.range(-a, a), r.range(-a, a))
}

fn go_to(g: &mut Game, s: &Step, limit: u32) -> Done {
    let near = s.near.unwrap_or(1.5);
    let mut slow = 0;
    g.hands.buttons = 0;
    for _ in 0..limit {
        let Some(at) = point(g, s, false)? else { return Ok("the target is gone".into()) };
        let to = sim::player::flat(at - g.sim.player.pos);
        if to.length() < near {
            g.hands.z = 0.0;
            g.hands.buttons = 0;
            return Ok("done".into());
        }
        let level = at.with_y(g.sim.player.eye(&g.sim.data.movement).y);
        aim(g, level, 0.0, 0.0);
        g.hands.x = 0.0;
        g.hands.z = 1.0;
        g.hands.buttons = if s.slide && g.sim.player.speed() > 9.0 { Input::SLIDE } else { 0 };
        slow = if g.sim.player.speed() < 1.0 { slow + 1 } else { 0 };
        if slow > 30 && slow % 60 < 6 {
            g.hands.buttons |= Input::JUMP;
        }
        if slow > 3 * HZ {
            g.hands.z = 0.0;
            return Ok("stuck: something is in the way".into());
        }
        g.tick(&[])?;
    }
    Ok("ran out of time".into())
}

fn attack(g: &mut Game, s: &Step, limit: u32) -> Done {
    let times = s.times.unwrap_or(1);
    let who = s.enemy.as_ref().ok_or("say which enemy")?;
    let Some(id) = target(g, who)? else { return Ok("the target is gone".into()) };
    let mut done = 0;
    let mut off = wobble(g, 1);
    for _ in 0..limit {
        let Some(e) = g.sim.enemy(id).filter(|e| e.alive()) else {
            g.hands.buttons = 0;
            g.hands.z = 0.0;
            return Ok("done".into());
        };
        let at = e.middle(&g.sim.data.enemies[&e.kind]);
        let miss = aim(g, at, off.0, off.1);
        let d = sim::player::flat(at - g.sim.player.pos).length();
        g.hands.x = 0.0;
        g.hands.z = match s.near {
            Some(n) if d > n + 0.3 => 1.0,
            Some(n) if d < n - 0.5 => -1.0,
            _ => 0.0,
        };
        let a = &g.sim.arms;
        let ready = a.cooldown <= 0.0 && a.windup.is_none() && a.reloading <= 0.0;
        let placed = s.near.is_none() || g.hands.z == 0.0;
        g.hands.buttons = if ready && miss < 0.02 && placed && done < times { Input::ATTACK } else { 0 };
        let before = g.sim.arms.since_attack;
        g.tick(&[])?;
        if g.sim.arms.since_attack < before {
            done += 1;
            off = wobble(g, 2);
        }
        if done >= times && g.sim.arms.windup.is_none() && g.sim.arms.since_attack > 0.12 {
            g.hands.buttons = 0;
            g.hands.z = 0.0;
            return Ok("done".into());
        }
    }
    g.hands.buttons = 0;
    g.hands.z = 0.0;
    Ok("ran out of time".into())
}

fn throw(g: &mut Game, s: &Step, limit: u32) -> Done {
    let who = s.enemy.as_ref().ok_or("say which enemy")?;
    let Some(id) = target(g, who)? else { return Ok("the target is gone".into()) };
    g.hands.x = 0.0;
    g.hands.z = 0.0;
    let mut held = 0;
    for _ in 0..limit {
        if g.sim.arms.holding.is_some() {
            held += 1;
            if let Some(y) = s.yaw {
                g.hands.yaw = y.to_radians();
            }
            g.hands.buttons = if held < 18 { Input::SECOND } else { 0 };
            g.tick(&[])?;
            continue;
        }
        if held > 0 {
            return Ok("done".into());
        }
        let Some(e) = g.sim.enemy(id).filter(|e| e.alive()) else { return Ok("the target is gone".into()) };
        let at = e.middle(&g.sim.data.enemies[&e.kind]);
        let miss = aim(g, at, 0.0, 0.0);
        let down = g.hands.buttons & Input::SECOND != 0;
        let waiting = g.sim.arms.windup.is_some();
        g.hands.buttons =
            if waiting || (miss < 0.02 && g.sim.arms.cooldown <= 0.0 && !down) { Input::SECOND } else { 0 };
        g.tick(&[])?;
    }
    g.hands.buttons = 0;
    Ok("ran out of time".into())
}

fn slam_on(g: &mut Game, s: &Step, limit: u32) -> Done {
    let who = s.enemy.as_ref().ok_or("say which enemy")?;
    let Some(id) = target(g, who)? else { return Ok("the target is gone".into()) };
    let start = g.log.len();
    let mut was_air = false;
    for _ in 0..limit {
        let Some(e) = g.sim.enemy(id).filter(|e| e.alive()) else { return Ok("the target is gone".into()) };
        let top = e.pos.y + g.sim.data.enemies[&e.kind].height;
        let level = e.pos.with_y(g.sim.player.eye(&g.sim.data.movement).y);
        let p = &g.sim.player;
        let d = sim::player::flat(e.pos - p.pos).length();
        let (on, y, v, slam) = (p.on_ground, p.pos.y, p.vel.y, p.slamming);
        aim(g, level, 0.0, 0.0);
        g.hands.x = 0.0;
        g.hands.z = if d > 0.5 { 1.0 } else { 0.0 };
        g.hands.buttons = 0;
        if on {
            if was_air {
                g.hands.z = 0.0;
                return Ok("missed: landed next to it".into());
            }
            // Jump from about where a normal jump comes down on it.
            if d < 6.0 && g.sim.tick % 12 < 6 {
                g.hands.buttons = Input::JUMP;
            }
        } else {
            was_air = true;
            if d < 1.1 && y > top && v < 4.0 && !slam {
                g.hands.buttons = Input::SLIDE;
            }
        }
        g.tick(&[])?;
        if g.log[start..].iter().any(|e| matches!(e.1, sim::Event::Bounce { .. })) {
            g.hands.buttons = 0;
            return Ok("done".into());
        }
    }
    Ok("ran out of time".into())
}

/// Lands with good timing, or with an error on purpose.
fn land(g: &mut Game, s: &Step, limit: u32) -> Done {
    if g.sim.player.on_ground {
        return Ok("already on the ground".into());
    }
    let button = match s.with.as_deref() {
        None | Some("slide") => Input::SLIDE,
        Some("jump") => Input::JUMP,
        Some("nothing") => 0,
        Some(x) => return Err(format!("land with slide, jump or nothing, not \"{x}\"")),
    };
    g.hands.x = s.x.unwrap_or(g.hands.x);
    g.hands.z = s.z.unwrap_or(1.0);
    if s.slam {
        g.hands.buttons = Input::SLIDE;
        for _ in 0..4 {
            g.tick(&[])?;
        }
    }
    g.hands.buttons = 0;
    // Look ahead to know when the ground comes. A person sees it coming, an agent asks the rules.
    let mut ahead = g.sim.clone();
    let mut n = 0;
    while !ahead.player.on_ground && n < limit {
        ahead.step(&g.hands, &[]);
        n += 1;
    }
    let slip = wobble(g, 3).0 / g.skill.aim_degrees.to_radians().max(1e-6) * g.skill.timing_ms;
    let error = s.error_ms.unwrap_or(if g.skill.timing_ms > 0.0 { slip } else { -20.0 });
    let press = n as i64 + (error / 1000.0 * HZ as f32).round() as i64;
    for t in 1..limit as i64 {
        g.hands.buttons = if t >= press && (button == Input::SLIDE || t < press + 8) { button } else { 0 };
        g.tick(&[])?;
        if t > n as i64 && t > press && (g.sim.player.on_ground || button == Input::JUMP) && t > n as i64 + 2 {
            return Ok("done".into());
        }
    }
    Ok("ran out of time".into())
}
