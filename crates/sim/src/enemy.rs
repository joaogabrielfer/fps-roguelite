//! Enemies. In the grey room they are practice dummies: they stand, chase or float, and get up again.

use crate::collide::Solid;
use crate::data::{Data, Enemy as Def, Mind};
use crate::player::{flat, slide_move};
use crate::{DT, Rng, angles_to};
use glam::Vec3;
use serde::Serialize;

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
    /// Seconds since it was hurt, bounced on or died. Used for poses.
    pub since_hurt: f32,
    pub since_bounce: f32,
    pub dead_for: f32,
    /// Held by a weapon.
    pub grabbed: bool,
    /// Damage it does to those it flies into, while thrown.
    pub thrown: f32,
    pub thrown_hits: Vec<u32>,
    /// Goes away for good when it dies.
    pub crowd: bool,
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
            since_hurt: 9.0,
            since_bounce: 9.0,
            dead_for: 0.0,
            grabbed: false,
            thrown: 0.0,
            thrown_hits: vec![],
            crowd: false,
        }
    }
    pub fn alive(&self) -> bool {
        self.health > 0.0
    }
    pub fn middle(&self, def: &Def) -> Vec3 {
        self.pos + Vec3::Y * def.height * 0.5
    }
}

/// Moves every enemy one step.
pub fn step_all(list: &mut Vec<Enemy>, data: &Data, solid: &Solid, player: Vec3, rng: &mut Rng, floor: f32) {
    let g = data.movement.air.gravity;
    // Where everyone stood at the start, so the order of the list doesn't matter.
    let spots: Vec<(Vec3, f32, bool)> =
        list.iter().map(|e| (e.pos, data.enemies[&e.kind].width * 0.5, e.alive() && e.down <= 0.0)).collect();

    for (i, e) in list.iter_mut().enumerate() {
        let def = &data.enemies[&e.kind];
        e.since_hurt = (e.since_hurt + DT).min(9.0);
        e.since_bounce = (e.since_bounce + DT).min(9.0);
        if !e.alive() {
            e.dead_for += DT;
            if def.respawn > 0.0 && !e.crowd && e.dead_for >= def.respawn {
                let fresh = Enemy::new(e.id, &e.kind, def, e.home, e.home_yaw);
                *e = fresh;
                continue;
            }
        }
        if e.down > 0.0 && e.on_ground {
            e.down = (e.down - DT).max(0.0);
        }

        let to = flat(player - e.pos);
        let far = to.length();
        let awake = e.alive() && e.down <= 0.0 && !e.grabbed;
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
            Mind::Chase if awake => {
                let dir = if far > 0.01 { to / far } else { Vec3::ZERO };
                let want = if far > def.stop_at { dir * def.speed } else { Vec3::ZERO } + push;
                if e.on_ground {
                    let d = want - flat(e.vel);
                    let l = d.length();
                    let by = def.accel * DT;
                    e.vel += if l > by { d * (by / l) } else { d };
                }
                e.yaw = angles_to(dir).0;
            }
            Mind::Stand if awake && e.on_ground => {
                // Walks back home when it has been pushed away.
                let back = flat(e.home - e.pos);
                let want = if back.length() > 0.3 { back.clamp_length_max(1.0) * 3.0 } else { Vec3::ZERO } + push;
                e.vel += (want - flat(e.vel)) * (10.0 * DT);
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

        let half = Vec3::new(def.width, def.height, def.width) * 0.5;
        let up = Vec3::Y * half.y;
        let mid = e.pos + up;
        let (mut at, mut vel, ground, wall) = slide_move(solid, mid, e.vel, half, DT, 0.6, e.on_ground);
        if wall && e.on_ground && awake {
            // Climb low steps.
            let high = mid + Vec3::Y * 0.5 * solid.trace(mid, Vec3::Y * 0.5, half).t;
            let (over, v2, ..) = slide_move(solid, high, flat(e.vel), half, DT, 0.6, true);
            let drop = Vec3::NEG_Y * (high.y - mid.y + 0.02);
            let d = solid.trace(over, drop, half);
            if d.t < 1.0 && flat(over - mid).length_squared() > flat(at - mid).length_squared() + 1e-6 {
                at = over + drop * d.t;
                vel = v2;
            }
        }
        if let Some((_, before)) = ground {
            // Bodies skip a little when they are thrown hard.
            if before.y < -9.0 && (e.down > 0.0 || !e.alive()) {
                vel.y = -before.y * 0.3;
            }
            if e.thrown > 0.0 && before.y < 0.0 {
                e.thrown = 0.0;
            }
        }
        e.on_ground = ground.is_some() && vel.y < 1.0;
        e.vel = vel;
        e.pos = at - up;
        if e.pos.y < floor {
            e.pos = e.home;
            e.vel = Vec3::ZERO;
        }
    }
    list.retain(|e| e.alive() || !e.crowd || e.dead_for < 2.0);
}
