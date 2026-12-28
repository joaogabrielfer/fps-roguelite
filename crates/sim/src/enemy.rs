//! Enemies. In the grey room they are practice dummies: they stand, chase or float, and get up again.
//! In a run they find their way to you and attack, never more than a few at once.

use crate::collide::Solid;
use crate::data::{BlowKind, Data, Enemy as Def, Mind};
use crate::nav::{Field, Nav};
use crate::player::{Player, flat, slide_move};
use crate::world::{Event, Hurt, Sim};
use crate::{DT, Rng, angles_to};
use glam::Vec3;
use serde::Serialize;

/// What an enemy is doing with its attack.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Act {
    #[default]
    None,
    /// The warning before every attack, and how long it has lasted.
    Wind(f32),
    /// Running in a line that can't be changed any more.
    Rush { dir: Vec3, left: f32 },
    Rest(f32),
}

/// What enemies need to know to hunt you.
pub struct Hunt<'a> {
    pub nav: &'a Nav,
    pub field: &'a Field,
    /// Nobody else may attack now.
    pub full: bool,
    /// Only the last few are left. They come all the way.
    pub last: bool,
    pub you: &'a Player,
    /// Everybody runs this many times as fast.
    pub fast: f32,
    /// And gets up so many times faster.
    pub rises: f32,
    /// How much slower everyone close to you is, with the Penitent.
    pub slow: f32,
}

/// A Stilt Walker falling like a tree: the way it falls, how long ago that was, whether it landed, and how far over it
/// is once it lies. On a hill that is along the hill, or it would be inside of it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Tip {
    pub dir: Vec3,
    pub age: f32,
    pub landed: bool,
    pub flat: f32,
}
impl Tip {
    /// How far over it is, as an angle. Slow at first, like a tree. And after a while it gets up again.
    pub fn lean(&self, def: &Def) -> f32 {
        let f = def.fall.unwrap_or_default();
        if !self.landed {
            return (self.age / f.time.max(0.01)).min(1.0).powi(2) * self.flat;
        }
        let up = ((self.age - f.time - f.lies) / f.rises.max(0.01)).clamp(0.0, 1.0);
        (1.0 - up * up * (3.0 - 2.0 * up)) * self.flat
    }
}

/// Where something at `speed` meets you if you keep doing what you're doing. It takes between `least` and `most` seconds.
fn meet(from: Vec3, you: &Player, lead: f32, speed: f32, least: f32, most: f32) -> Vec3 {
    let mut goal = you.pos;
    for _ in 0..5 {
        let time = (flat(goal - from).length() / speed.max(0.1)).clamp(least, most);
        goal = you.pos + (you.ahead(time) * lead).clamp_length_max(18.0);
    }
    goal
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Enemy {
    /// Never reused during a game.
    pub id: u32,
    pub kind: String,
    /// Between the feet.
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub health: f32,
    pub on_ground: bool,
    pub home: Vec3,
    pub home_yaw: f32,
    /// Seconds left lying on the floor.
    pub down: f32,
    /// How many blows it has taken on its feet, for somebody who only falls after a few.
    pub shaken: f32,
    /// Seconds since it was hurt, bounced on or died. Used for poses.
    pub since_hurt: f32,
    pub since_bounce: f32,
    pub dead_for: f32,
    /// Held by a weapon.
    pub grabbed: bool,
    /// Flying because somebody made it. Until it's slow again it hurts whoever it hits, and itself.
    pub thrown: bool,
    /// It does at least this much to them until it touches the floor.
    pub thrown_least: f32,
    pub thrown_hits: Vec<u32>,
    /// Loads your weapon for everyone it hits.
    pub loads: u32,
    /// Something burning on it: seconds left, how wide it goes off and how much it hurts.
    pub fuse: Option<(f32, f32, f32)>,
    /// A Fish Hook is in them: how hard the hit was that put it there, and how far its line goes.
    pub hooked: Option<(f32, f32)>,
    /// The speed it just lost against a wall or the floor.
    pub crash: f32,
    /// Seconds since you ran into it.
    pub since_ram: f32,
    /// Seconds held against a wall by the Coffin Nail.
    pub stuck: f32,
    /// Goes away for good when it dies.
    pub crowd: bool,
    pub act: Act,
    /// Jumping onto something, towards here.
    pub hop: Option<Vec3>,
    /// You have hit it before.
    pub touched: bool,
    /// The last thing you did to it was a second attack.
    pub second: bool,
    /// Seconds it still kneels.
    pub kneel: f32,
    /// Seconds it must stand still, from the Bell Cord.
    pub still: f32,
    /// It flew into a wall just now, and has already lost a tooth that way.
    pub into_wall: bool,
    pub toothless: bool,
    /// What it wears, counted from 1, and whether the first hit still goes into that.
    pub dress: u32,
    pub pot: bool,
    /// The wax shell is still whole.
    pub shell: bool,
    /// Falling like a tree after it was tripped.
    pub tip: Option<Tip>,
    /// Hits or runs that still follow this one.
    pub more: u32,
    /// Where it was when it last got somewhere, and for how long it has wanted to walk and didn't.
    pub last: Vec3,
    pub held: f32,
    /// Goes this way whatever else happens. For somebody big who walks by, or turns around.
    pub strolls: Option<Vec3>,
}

impl Enemy {
    pub fn new(id: u32, kind: &str, def: &Def, at: Vec3, yaw: f32) -> Self {
        Enemy {
            id,
            kind: kind.into(),
            pos: at,
            vel: Vec3::ZERO,
            yaw,
            health: def.health,
            on_ground: false,
            home: at,
            home_yaw: yaw,
            down: 0.0,
            shaken: 0.0,
            since_hurt: 9.0,
            since_bounce: 9.0,
            dead_for: 0.0,
            grabbed: false,
            thrown: false,
            thrown_least: 0.0,
            thrown_hits: vec![],
            loads: 0,
            fuse: None,
            hooked: None,
            crash: 0.0,
            since_ram: 9.0,
            stuck: 0.0,
            crowd: false,
            act: Act::None,
            hop: None,
            touched: false,
            second: false,
            kneel: 0.0,
            still: 0.0,
            into_wall: false,
            toothless: false,
            dress: 0,
            pot: false,
            shell: false,
            tip: None,
            more: 0,
            last: at,
            held: 0.0,
            strolls: None,
        }
    }
    /// Only walks by. Leave them alone and nothing happens.
    pub fn calm(&self) -> bool {
        self.strolls.is_some() && !self.crowd
    }
    pub fn alive(&self) -> bool {
        self.health > 0.0
    }
    /// A blow that would knock a normal person down. True if this one stays on its feet.
    pub fn keeps(&mut self, def: &Def, blows: f32) -> bool {
        if def.stays() {
            return true;
        }
        if def.footing <= 0.0 || self.down > 0.0 || !self.on_ground || !self.alive() {
            return false;
        }
        self.shaken += blows.max(1.0);
        let stands = self.shaken < def.footing;
        if !stands {
            self.shaken = 0.0;
        }
        stands
    }
    /// From now on it counts as thrown.
    pub fn fling(&mut self) {
        self.thrown = true;
        self.thrown_least = 0.0;
        self.loads = 0;
        self.thrown_hits.clear();
    }
    pub fn middle(&self, def: &Def) -> Vec3 {
        let up = self.up(def);
        self.pos + up * def.height * 0.5 + Vec3::Y * (1.0 - up.y) * 0.3
    }
    /// The way from their feet to their head.
    pub fn up(&self, def: &Def) -> Vec3 {
        let Some(tip) = self.tip else { return Vec3::Y };
        let (s, c) = libm::sincosf(tip.lean(def));
        tip.dir * s + Vec3::Y * c
    }
    /// How far this place is from them, seen from above. Somebody who fell like a tree is as long as they were tall.
    pub fn beside(&self, def: &Def, at: Vec3) -> f32 {
        let (rel, body) = (flat(at - self.pos), flat(self.up(def)) * def.height);
        (rel - body * (rel.dot(body) / body.length_squared().max(1e-6)).clamp(0.0, 1.0)).length()
    }
}

/// Somebody big who wasn't hit for this long stands firm again.
const STEADY: f32 = 2.2;

/// Moves every enemy one step.
pub fn step_all(
    list: &mut Vec<Enemy>,
    data: &Data,
    solid: &Solid,
    player: Vec3,
    rng: &mut Rng,
    floor: f32,
    hunt: Option<Hunt>,
) {
    let g = data.movement.air.gravity;
    // Where everyone stood at the start, so the order of the list doesn't matter.
    let spots: Vec<(Vec3, f32, bool)> =
        list.iter().map(|e| (e.pos, data.enemies[&e.kind].width * 0.5, e.alive() && e.down <= 0.0 && e.tip.is_none())).collect();

    for (i, e) in list.iter_mut().enumerate() {
        let def = &data.enemies[&e.kind];
        e.since_hurt = (e.since_hurt + DT).min(9.0);
        e.since_bounce = (e.since_bounce + DT).min(9.0);
        e.since_ram = (e.since_ram + DT).min(9.0);
        (e.crash, e.into_wall) = (0.0, false);
        if e.stuck > 0.0 {
            if e.alive() {
                e.stuck = (e.stuck - DT).max(0.0);
                (e.vel, e.thrown, e.down, e.hop) = (Vec3::ZERO, false, 0.0, None);
                e.act = Act::None;
                e.kneel = (e.kneel - DT).max(0.0);
                if e.stuck > 0.0 {
                    continue;
                }
            } else {
                e.stuck = 0.0;
            }
        }
        if e.since_hurt > STEADY {
            e.shaken = 0.0;
        }
        e.kneel = (e.kneel - DT).max(0.0);
        e.still = (e.still - DT).max(0.0);
        if def.fixed() {
            (e.vel, e.down, e.thrown) = (Vec3::Y * e.vel.y.min(0.0), 0.0, false);
        }
        if def.small && e.alive() {
            (e.down, e.thrown) = (0.0, false);
        }
        if !e.alive() {
            e.dead_for += DT;
            if def.respawn > 0.0 && !e.crowd && e.dead_for >= def.respawn {
                let fresh = Enemy::new(e.id, &e.kind, def, e.home, e.home_yaw);
                *e = fresh;
                continue;
            }
        }
        if e.down > 0.0 && e.on_ground {
            e.down = (e.down - DT * hunt.as_ref().map_or(1.0, |h| h.rises)).max(0.0);
        }

        let to = flat(player - e.pos);
        let far = to.length();
        let awake = e.alive() && e.down <= 0.0 && e.tip.is_none() && !e.grabbed && e.still <= 0.0;
        let mut push = Vec3::ZERO;
        if awake {
            for (j, (p, r, solid)) in spots.iter().enumerate() {
                if i == j || !solid {
                    continue;
                }
                let d = flat(e.pos - *p);
                let min = def.width * 0.5 + r;
                let l2 = d.length_squared();
                if l2 < min * min && (e.pos.y - p.y).abs() < 1.5 {
                    let l = l2.sqrt();
                    let dir = if l > 0.01 {
                        d / l
                    } else {
                        let (s, c) = libm::sincosf(rng.range(0.0, 6.28));
                        Vec3::new(s, 0.0, c)
                    };
                    push += dir * (min - l) * 12.0;
                }
            }
        }

        match def.mind {
            Mind::Hover if awake => {
                // Drifts back to where it was hung.
                let pull = e.home - e.pos;
                e.vel += pull * 14.0 * DT;
                e.vel *= 1.0 - 3.5 * DT;
            }
            Mind::Chase if awake && e.strolls.is_some() => {
                let want = e.strolls.unwrap_or(Vec3::ZERO);
                if e.on_ground {
                    let d = want - flat(e.vel);
                    e.vel += d.clamp_length_max(def.accel * DT);
                }
                let turn = crate::angle_diff(angles_to(if want.length() > 0.2 { want } else { to }).0, e.yaw);
                e.yaw += turn.clamp(-3.0 * DT, 3.0 * DT);
            }
            Mind::Chase if awake => {
                let dir = if far > 0.01 { to / far } else { Vec3::ZERO };
                let mut go = dir;
                let mut stop_at = def.stop_at;
                let mut near = far;
                if let Some(h) = hunt.as_ref().filter(|_| def.attack.is_some()) {
                    let claw = def.attack.as_ref().is_some_and(|a| matches!(a.kind, BlowKind::Claw | BlowKind::Stab));
                    let shoots = def.attack.as_ref().is_some_and(|a| a.kind == BlowKind::Spit);
                    if h.last {
                        // But never so close that they can't start their own attack.
                        let room = def.attack.as_ref().filter(|a| a.kind == BlowKind::Stab).map_or(0.0, |a| a.from + 1.2);
                        stop_at = stop_at.min(room.max(2.0));
                    } else if h.full && claw && !def.small && e.act == Act::None {
                        // Waits for a turn, just out of reach.
                        stop_at = 3.6;
                    }
                    // Somebody tall also reaches you on a ledge.
                    let tall = if def.attack.as_ref().is_some_and(|a| a.kind == BlowKind::Stab) { def.height * 0.8 } else { 1.2 };
                    let level = player.y - e.pos.y > -1.2 && player.y - e.pos.y < tall;
                    // Around things unless you're right there. Someone who shoots stops only where they can see you.
                    let eye = e.pos + Vec3::Y * def.height * 0.8;
                    let look = player + Vec3::Y - eye;
                    let sees = solid.ray(eye, look.normalize_or_zero(), look.length()).1.is_none();
                    // Seeing you past a post isn't the same as getting past it.
                    // And neither is walking off an edge on the way.
                    let straight = || fits(solid, e.pos, player, def.width) && h.nav.floor(e.pos, player);
                    if sees && level && far < 14.0 && (far < 3.0 || straight()) {
                        // Cuts you off instead of running after you.
                        if far > 2.5 {
                            go = flat(meet(e.pos, h.you, def.lead, def.speed, 0.0, 1.2) - e.pos).normalize_or(dir);
                        }
                    } else {
                        let half = Vec3::new(def.width.min(SQUEEZE.0), def.height.min(SQUEEZE.1), def.width.min(SQUEEZE.0)) * 0.5;
                        // Half over an edge already, and still held up by it: away from what holds it, or it goes back and forth.
                        let held = h.nav.centre(e.pos).filter(|c| e.on_ground && c.y < e.pos.y - 1.0).map(|_| {
                            let probe = Vec3::new(0.05, 0.2, 0.05);
                            let on = |d: Vec3| solid.trace(e.pos + d * half.x + Vec3::Y * 0.25, Vec3::NEG_Y * 0.5, probe).t < 1.0;
                            (0..8).map(|i| Vec3::new((i as f32 * 0.7854).cos(), 0.0, (i as f32 * 0.7854).sin())).filter(|d| on(*d)).fold(Vec3::ZERO, |a, d| a - d)
                        });
                        if let Some(away) = held {
                            go = away.normalize_or(go);
                        } else if let Some(next) = h.nav.next(h.field, e.pos, def.climb) {
                            go = flat(next - e.pos).normalize_or_zero();
                            let rise = next.y - e.pos.y;
                            // Slopes are walked up, and steps jumped.
                            let mid = e.pos.lerp(next, 0.5) + Vec3::Y * 0.6;
                            let slope = solid.ray(mid, Vec3::NEG_Y, 1.2).1.is_some_and(|b| b.n.y < 0.99 && b.n.y > 0.7);
                            let low = rise > 0.55 && solid.trace(e.pos + Vec3::Y * (half.y + 0.05), Vec3::Y * rise, half).t < 1.0;
                            if low {
                                // The edge of a roof is in the way, so stand in the open first.
                                go = h.nav.centre(e.pos).map_or(go, |c| flat(c - e.pos).normalize_or_zero());
                            } else if e.on_ground && e.act == Act::None && (rise > 0.45 && !slope || e.held > 1.2) {
                                e.vel.y = (2.0 * g * (rise.max(0.6) + 0.6)).sqrt();
                                e.on_ground = false;
                                e.hop = Some(next);
                                e.held = e.held.min(0.4);
                            }
                        }
                        // Only shooters stop above or below you, and never up where you can't get easily.
                        if !sees || (!level && !shoots) || h.nav.out_of_reach(e.pos, player) {
                            near = f32::MAX;
                        }
                    }
                }
                if e.on_ground {
                    e.hop = None;
                }
                let walks = e.act == Act::None && near > stop_at && hunt.is_some();
                if !walks || flat(e.pos - e.last).length() > 0.4 || (e.pos.y - e.last.y).abs() > 0.4 {
                    (e.last, e.held) = (e.pos, 0.0);
                } else {
                    e.held += DT;
                }
                let slow = 1.0 - hunt.as_ref().map_or(0.0, |h| crate::heavy::slowed(h.slow, far));
                let want = match e.act {
                    Act::Rush { dir, .. } => dir * def.attack.as_ref().map_or(0.0, |a| a.speed) * slow,
                    Act::Wind(_) | Act::Rest(_) => push * 0.3,
                    Act::None if near > stop_at => go * def.speed * hunt.as_ref().map_or(1.0, |h| h.fast) * slow + push,
                    // Backs off a little to let others through.
                    Act::None if near < stop_at - 1.2 && stop_at < 5.0 && hunt.is_some() => -dir * def.speed * 0.5 + push,
                    Act::None => push,
                };
                if let Some(h) = e.hop {
                    let d = flat(h - e.pos);
                    // Straight up first, or the head hits what they want to stand on.
                    let up = h.y - e.pos.y > 0.3 && e.vel.y > 0.0;
                    let v = if up { Vec3::ZERO } else { d.normalize_or_zero() * (d.length() * 8.0).min(4.5) };
                    e.vel = Vec3::new(v.x, e.vel.y, v.z);
                } else if e.on_ground {
                    let d = want - flat(e.vel);
                    let l = d.length();
                    let by = def.accel * DT * if matches!(e.act, Act::Rush { .. }) { 3.0 } else { 1.0 };
                    e.vel += if l > by { d * (by / l) } else { d };
                }
                let face = match e.act {
                    Act::Rush { dir, .. } => dir,
                    // You can see where they're about to go.
                    Act::Wind(_) => match (&hunt, &def.attack) {
                        (Some(h), Some(a)) if a.kind == BlowKind::Rush => flat(meet(e.pos, h.you, a.lead, a.speed, 0.0, a.time) - e.pos).normalize_or(dir),
                        _ => dir,
                    },
                    Act::None if near > stop_at => go,
                    _ => dir,
                };
                if face != Vec3::ZERO {
                    let turn = crate::angle_diff(angles_to(face).0, e.yaw);
                    e.yaw += turn.clamp(-12.0 * DT, 12.0 * DT);
                }
            }
            Mind::Stand if awake && e.on_ground => {
                // Walks back home when it has been pushed away.
                let back = flat(e.home - e.pos);
                if back.length() > 1.0 && e.since_hurt > 8.0 && flat(e.vel).length() < 0.2 {
                    // Fell into something it can't walk out of.
                    e.pos = e.home;
                    e.yaw = e.home_yaw;
                    e.vel = Vec3::ZERO;
                    continue;
                }
                let want = if back.length() > 0.3 { back.clamp_length_max(1.0) * 3.0 } else { Vec3::ZERO } + push;
                e.vel += (want - flat(e.vel)) * (10.0 * DT);
            }
            Mind::Sit if awake => {
                let turn = crate::angle_diff(angles_to(to).0, e.yaw);
                e.yaw += turn.clamp(-5.0 * DT, 5.0 * DT);
            }
            _ => {
                if e.on_ground {
                    e.vel -= flat(e.vel) * (4.0 * DT).min(1.0);
                }
            }
        }
        if !(def.mind == Mind::Hover && awake) && !e.grabbed {
            e.vel.y -= g * DT;
        }

        // Wide ones squeeze through where everybody walks.
        let (wide, high) = if hunt.is_some() && !def.fixed() { (def.width.min(SQUEEZE.0), def.height.min(SQUEEZE.1)) } else { (def.width, def.height) };
        let half = Vec3::new(wide, high, wide) * 0.5;
        let up = Vec3::Y * half.y;
        let mid = e.pos + up;
        if !awake {
            e.hop = None;
        }
        let (mut at, mut vel, ground, wall) = slide_move(solid, mid, e.vel, half, DT, 0.6, e.on_ground);
        if wall && let Act::Rush { left, .. } = &mut e.act {
            *left = 0.0;
        }
        if wall && e.on_ground && awake {
            // Climb low steps, or higher walls for long legs.
            let step = if def.steps > 0.0 { def.steps } else { 0.5 };
            let high = mid + Vec3::Y * step * solid.trace(mid, Vec3::Y * step, half).t;
            let (over, v2, ..) = slide_move(solid, high, flat(e.vel), half, DT, 0.6, true);
            let drop = Vec3::NEG_Y * (high.y - mid.y + 0.02);
            let d = solid.trace(over, drop, half);
            if d.t < 1.0 && flat(over - mid).length_squared() > flat(at - mid).length_squared() + 1e-6 {
                at = over + drop * d.t;
                vel = v2;
            }
        }
        if e.thrown {
            let lost = e.vel - vel;
            if lost.length() > data.movement.crash.from {
                e.crash = lost.length();
                e.into_wall = wall;
            }
            if wall {
                // Off the wall again, a little.
                vel -= flat(lost) * data.movement.crash.bounce;
            }
        }
        if let Some((_, before)) = ground {
            // Bodies skip a little when they are thrown hard.
            if before.y < -9.0 && (e.down > 0.0 || !e.alive()) {
                vel.y = -before.y * 0.3;
            }
            e.thrown_least = 0.0;
            e.thrown &= flat(vel).length() > data.movement.crash.from;
        }
        // Moving up a slope is still being on the ground. Only leaving it isn't.
        e.on_ground = ground.is_some_and(|(n, _)| vel.dot(n) < 1.0);
        e.vel = vel;
        e.pos = at - up;
        if e.pos.y < floor {
            e.pos = e.home;
            e.vel = Vec3::ZERO;
        }
    }
    list.retain(|e| e.alive() || !e.crowd || e.dead_for < 2.0);
}

/// A ball of fire in the air.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Ball {
    pub at: Vec3,
    pub vel: Vec3,
    pub damage: f32,
    pub burst: f32,
    pub age: f32,
    /// Sent back by you. It only hurts them.
    pub yours: bool,
    /// Any hit sends it back to this one.
    pub home: Option<u32>,
    pub wax: bool,
}

/// How hard balls are pulled down. Less than you, so they hang in the air and can be read.
pub const BALL_PULL: f32 = 9.0;
/// Whether somebody can walk from here to there in a straight line, over low steps.
fn fits(solid: &Solid, from: Vec3, to: Vec3, width: f32) -> bool {
    let wide = width.min(SQUEEZE.0);
    solid.trace(from + Vec3::Y * 1.15, to - from, Vec3::new(wide, 1.2, wide) * 0.5).t >= 1.0
}

/// How wide and how high somebody can be and still walk everywhere. The same as in nav.rs.
const SQUEEZE: (f32, f32) = (0.7, 2.0);
/// The shortest time one is in the air.
const LOB: f32 = 0.9;

/// How to throw a ball so it lands on something, in a high curve.
pub(crate) fn lob(from: Vec3, to: Vec3, speed: f32) -> Vec3 {
    let d = flat(to - from);
    let time = (d.length() / speed).max(LOB);
    let up = (to.y - from.y) / time + 0.5 * BALL_PULL * time;
    (d / time).with_y(up)
}

/// Everyone's attacks, for one step. Only happens in a run.
pub fn fight(sim: &mut Sim) {
    let data = sim.data.clone();
    let limit = sim.attackers();
    // Where they think you are. Only the real you can be hurt.
    let you = crate::candle::seen(sim).unwrap_or_else(|| sim.player.clone());
    let real = you.pos.distance(sim.player.pos) < 1.5;
    let feet = you.pos;
    let middle = you.middle(&data.movement);
    let mut busy = sim.enemies.iter().filter(|e| matches!(e.act, Act::Wind(_) | Act::Rush { .. })).count();
    let mut order: Vec<usize> = (0..sim.enemies.len()).collect();
    order.sort_by(|a, b| {
        let d = |i: usize| sim.enemies[i].pos.distance_squared(feet);
        d(*a).total_cmp(&d(*b)).then(a.cmp(b))
    });
    let last = sim.last_ones();
    // The judges' signs.
    let no = |id: &str| sim.run.as_ref().is_some_and(|r| r.item(id));
    let (no_rush, no_spit) = (no("sign_rush"), no("sign_spit"));
    let soft = if no("sign_claw") { crate::items::much(&data, "sign_claw", 0) } else { 1.0 };
    // Masks of yours that everybody wears by now.
    let wears = |id: &str| crate::night::wears(sim, id);
    let (slides, begs, cheats, heals, takes) = (wears("eel"), wears("beggar"), wears("cheat"), wears("butcher"), wears("toothless"));
    let mut harm: Vec<(f32, Vec3)> = vec![];
    let mut knocked: Vec<(u32, Hurt)> = vec![];
    for i in order {
        let e = &sim.enemies[i];
        let def = &data.enemies[&e.kind];
        let Some(a) = &def.attack else { continue };
        if e.alive() && e.strolls.is_some() {
            continue;
        }
        if !e.alive() || e.down > 0.0 || e.tip.is_some() || e.grabbed || e.stuck > 0.0 || e.still > 0.0 {
            if matches!(e.act, Act::Wind(_) | Act::Rush { .. }) {
                busy -= 1;
            }
            // Nobody waits any longer after the big bell than it rings.
            let rest = if e.still > 0.0 { e.still } else { 0.5 };
            sim.enemies[i].act = if e.alive() { Act::Rest(rest) } else { Act::None };
            continue;
        }
        let to = flat(feet - e.pos);
        let far = to.length();
        let rise = feet.y - e.pos.y;
        // Up where you can't get easily, they come down first.
        let away = sim.run.as_ref().is_some_and(|r| r.nav().0.out_of_reach(e.pos, feet));
        let wears = e.dress.checked_sub(1).and_then(|i| def.dress.get(i as usize));
        let longer = wears.map_or(0.0, |d| d.reach) + if slides && a.kind == BlowKind::Claw { 1.2 } else { 0.0 };
        let near = |reach: f32| {
            let (high, low) = if a.kind == BlowKind::Stab { (def.height * 0.9, -2.6) } else { (def.height * 0.85, -1.7) };
            far < reach + longer && rise < high && rise > low
        };
        // Right above it there is nowhere to back off to, and nothing in the way of the umbrella.
        let from = if a.kind == BlowKind::Stab && rise > 1.2 { 0.0 } else { a.from };
        let rest = |t: f32| if begs { t * 0.5 } else { t };
        let next = match e.act {
            Act::None => {
                let never = def.fixed() || no_rush && a.kind == BlowKind::Rush || no_spit && a.kind == BlowKind::Spit;
                let start = !never && (busy < limit || def.small) && !away && e.on_ground && e.hop.is_none() && far >= from && far <= match a.kind {
                    BlowKind::Claw | BlowKind::Stab => a.range + 5.0,
                    // The last ones come to you, so you don't have to look for them.
                    BlowKind::Spit if last => a.range.min(7.0),
                    _ => a.range,
                } && {
                    let eye = e.pos + Vec3::Y * def.height * 0.8;
                    let look = middle - eye;
                    let sees = || sim.solid.ray(eye, look.normalize_or_zero(), look.length()).1.is_none();
                    (match a.kind {
                        // Right here, or running past in a moment.
                        BlowKind::Claw | BlowKind::Stab => near(a.range) || {
                            let soon = flat(feet + you.ahead(a.windup) * a.lead - e.pos);
                            near(a.range + 5.0) && soon.length() < a.range
                        },
                        BlowKind::Rush => rise.abs() < 1.2 && (far < 3.0 || fits(&sim.solid, e.pos, feet, def.width)),
                        BlowKind::Spit => true,
                    }) && sees()
                };
                if start {
                    busy += 1;
                    sim.events.push(Event::Warn { enemy: e.id, what: a.kind, at: e.pos });
                    sim.enemies[i].more = a.hits.saturating_sub(1) + wears.map_or(0, |d| d.runs);
                    Act::Wind(0.0)
                } else {
                    Act::None
                }
            }
            Act::Wind(t) if t + DT < a.windup => Act::Wind(t + DT),
            Act::Wind(_) => match a.kind {
                BlowKind::Claw | BlowKind::Stab => {
                    busy -= 1;
                    let hit = near(a.reach) && real;
                    sim.events.push(Event::Swing { enemy: e.id, hit });
                    if hit {
                        harm.push((a.damage * soft, e.pos));
                    }
                    if e.more > 0 {
                        busy += 1;
                        sim.events.push(Event::Warn { enemy: e.id, what: a.kind, at: e.pos });
                        sim.enemies[i].more -= 1;
                        Act::Wind(a.windup - a.apart)
                    } else {
                        Act::Rest(rest(a.rest))
                    }
                }
                BlowKind::Rush => {
                    let goal = meet(e.pos, &you, a.lead, a.speed, 0.0, a.time);
                    Act::Rush { dir: flat(goal - e.pos).normalize_or(crate::look_dir(e.yaw, 0.0)), left: a.time }
                }
                BlowKind::Spit => {
                    busy -= 1;
                    let from = e.pos + Vec3::Y * def.height * 0.85 + to.normalize_or_zero() * 0.5;
                    // At where you'll be, if you keep going.
                    let goal = meet(e.pos, &you, a.lead, a.speed, LOB, 3.0);
                    let goal = goal.with_y(goal.y.min(e.pos.y.max(goal.y - 2.0)));
                    let vel = lob(from, goal, a.speed);
                    let n = 1 + wears.map_or(0, |d| d.balls);
                    for i in 0..n {
                        let turn = (i as f32 - (n - 1) as f32 * 0.5) * 0.24;
                        let vel = glam::Quat::from_rotation_y(turn) * vel;
                        sim.balls.push(Ball { at: from, vel, damage: a.damage, burst: a.burst, age: 0.0, yours: false, home: None, wax: false });
                    }
                    sim.events.push(Event::Spat { enemy: e.id, at: from });
                    Act::Rest(rest(a.rest))
                }
            },
            Act::Rush { dir, left } => {
                let hit = near(def.width * 0.5 + data.movement.body.width * 0.5 + a.reach) && to.dot(dir) > -0.3 && real;
                if hit {
                    harm.push((a.damage, e.pos));
                }
                // No brakes: whoever else is in the way gets run over.
                for o in sim.enemies.iter().filter(|o| o.id != e.id && o.alive() && o.down <= 0.0 && !data.enemies[&o.kind].stays()) {
                    let d = flat(o.pos - e.pos);
                    let wide = (def.width + data.enemies[&o.kind].width) * 0.5 + 0.1;
                    let beside = matches!(o.act, Act::Rush { dir: q, .. } if q.dot(dir) > 0.7);
                    if !beside && d.length() < wide && d.dot(dir) > 0.0 && (o.pos.y - e.pos.y).abs() < 1.2 && !e.thrown_hits.contains(&o.id) {
                        let push = dir * 8.0 + Vec3::Y * 4.0;
                        knocked.push((o.id, Hurt { damage: a.damage, push, sweet: false, crit: false, knock: true, crash: false, burn: false }));
                    }
                }
                if hit || left <= 0.0 {
                    busy -= 1;
                    if e.more > 0 && !hit {
                        // Turns around and runs again.
                        busy += 1;
                        sim.events.push(Event::Warn { enemy: e.id, what: a.kind, at: e.pos });
                        sim.enemies[i].more -= 1;
                        Act::Wind(a.windup * 0.25)
                    } else {
                        Act::Rest(rest(a.rest))
                    }
                } else {
                    Act::Rush { dir, left: left - DT }
                }
            }
            Act::Rest(t) if t > 0.0 => Act::Rest(t - DT),
            Act::Rest(_) => Act::None,
        };
        let e = &mut sim.enemies[i];
        if matches!(next, Act::Rush { .. }) {
            let new = knocked.iter().map(|k| k.0).filter(|k| !e.thrown_hits.contains(k)).collect::<Vec<_>>();
            e.thrown_hits.extend(new);
        } else if matches!(e.act, Act::Rush { .. }) {
            e.thrown_hits.clear();
        }
        e.act = next;
    }
    for (id, h) in knocked {
        sim.hurt(id, h);
    }
    for (damage, from) in harm {
        let twice = cheats && sim.rng.unit() < 0.2;
        let before = sim.run.as_ref().map_or(0.0, |r| r.health);
        sim.harm(if twice { damage * 2.0 } else { damage }, from);
        if sim.run.as_ref().is_none_or(|r| r.health >= before) {
            continue;
        }
        if heals {
            for e in sim.enemies.iter_mut().filter(|e| e.alive() && !data.enemies[&e.kind].fixed()) {
                e.health += data.enemies[&e.kind].health * 0.25;
            }
        }
        if let Some(r) = sim.run.as_mut().filter(|_| takes) {
            r.teeth = r.teeth.saturating_sub(3);
        }
    }
    fly(sim);
}

/// Moves the balls of fire.
fn fly(sim: &mut Sim) {
    let half = sim.player.half(&sim.data.movement);
    let middle = sim.player.middle(&sim.data.movement);
    let mut landed = vec![];
    let solid = sim.solid.clone();
    let bodies: Vec<(Vec3, Vec3, f32)> = sim
        .enemies
        .iter()
        .filter(|e| e.alive())
        .map(|e| {
            let d = &sim.data.enemies[&e.kind];
            // The lower end and the upper end of a line through them, and how thick they are.
            let r = d.width * 0.5;
            (e.pos + Vec3::Y * r, e.pos + Vec3::Y * r + e.up(d) * (d.height - d.width), r)
        })
        .collect();
    let homes: Vec<(u32, Vec3, f32)> = sim.enemies.iter().filter(|e| e.alive() && sim.data.enemies[&e.kind].fixed()).map(|e| (e.id, e.middle(&sim.data.enemies[&e.kind]), sim.data.enemies[&e.kind].width)).collect();
    let mut home = vec![];
    sim.balls.retain_mut(|b| {
        b.age += DT;
        // On its way back it finds its way.
        if let Some((id, at, wide)) = b.home.filter(|_| b.yours).and_then(|h| homes.iter().find(|x| x.0 == h)) {
            let to = *at - b.at;
            if to.length() < wide * 0.5 + 0.8 {
                home.push((*id, b.at));
                return false;
            }
            b.vel = to.normalize() * 34.0;
            b.at += b.vel * DT;
            return true;
        }
        if b.home.is_some() && !b.wax && !b.yours {
            // A bad mark drifts after you, slowly, and doesn't fall while it does.
            let to = middle - b.at;
            let want = to.normalize_or(b.vel.normalize_or(Vec3::Z)) * b.vel.length().clamp(3.0, 8.0);
            b.vel = b.vel.lerp(want, (2.2 * DT).min(1.0));
            b.vel.y += BALL_PULL * 0.7 * DT;
        } else {
            b.vel.y -= BALL_PULL * DT;
        }
        let d = b.vel * DT;
        let t = solid.trace(b.at, d, Vec3::splat(0.15)).t;
        b.at += d * t;
        let touches = if b.yours {
            bodies.iter().any(|(low, high, r)| {
                let body = *high - *low;
                let at = *low + body * ((b.at - *low).dot(body) / body.length_squared().max(1e-6)).clamp(0.0, 1.0);
                at.distance(b.at) < r + 0.4
            })
        } else {
            (b.at - middle).abs().cmple(half + Vec3::splat(0.3)).all()
        };
        if t < 1.0 || touches || b.age > 6.0 {
            landed.push(*b);
            return false;
        }
        true
    });
    for (enemy, at) in home {
        sim.events.push(Event::Back { enemy, at });
        crate::boss::back(sim, enemy, at);
    }
    for b in landed {
        if b.yours {
            crate::run::blast(sim, b.at, b.burst * 1.4, b.damage * 2.5);
            continue;
        }
        sim.events.push(Event::Burst { at: b.at, wide: b.burst, yours: false });
        let gap = ((b.at - middle).abs() - half).max(Vec3::ZERO).length();
        if gap < b.burst {
            sim.harm(b.damage, b.at);
        }
    }
}
