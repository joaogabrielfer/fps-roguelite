//! Tall people don't fly. What would throw them makes them fall over like a tree, onto whoever stands there.

use crate::DT;
use crate::collide::Solid;
use crate::enemy::{Act, Tip};
use crate::player::flat;
use crate::world::{Event, Hurt, Sim};
use glam::Vec3;

/// Somebody this much higher or lower isn't under it.
const LEVEL: f32 = 1.4;

/// How far over somebody this long is when they lie on the ground that way. Up a hill less, down a hill more.
fn along(solid: &Solid, at: Vec3, dir: Vec3, long: f32) -> f32 {
    let most = 2.6;
    let lean = (1..=4).map(|i| {
        let far = long * i as f32 * 0.25;
        let down = solid.ray(at + dir * far + Vec3::Y * most, Vec3::NEG_Y, most * 2.0).0;
        libm::atan2f(far, most - down)
    });
    (lean.fold(2.0, f32::min) - 0.07).max(0.7)
}

pub(crate) fn fall(sim: &mut Sim) {
    let data = sim.data.clone();
    let you = sim.player.pos;
    let quick = if crate::night::wears(sim, "fallen") { 2.0 } else { 1.0 };
    let mut landed = vec![];
    let solid = &sim.solid;
    for e in sim.enemies.iter_mut().filter(|e| e.alive() && !e.grabbed) {
        let Some(f) = data.enemies[&e.kind].fall else { continue };
        let Some(tip) = &mut e.tip else {
            if e.thrown || e.down > 0.0 {
                // The way they were thrown.
                let away = flat(e.pos - you).normalize_or(Vec3::X);
                let dir = flat(e.vel).normalize_or(away);
                e.tip = Some(Tip { dir, age: 0.0, landed: false, flat: along(solid, e.pos, dir, data.enemies[&e.kind].height) });
                (e.vel, e.thrown, e.down, e.act, e.hop) = (Vec3::Y * e.vel.y.min(0.0), false, 0.0, Act::None, None);
            }
            continue;
        };
        tip.age += if tip.landed { DT * quick } else { DT };
        if e.thrown {
            // Too long to fly. It only skids a little.
            (e.vel, e.thrown, e.down) = (flat(e.vel) * 0.3, false, 0.0);
        }
        if !tip.landed && tip.age >= f.time {
            tip.landed = true;
            landed.push(e.clone());
        } else if tip.landed && tip.age >= f.time + f.lies + f.rises {
            // Or a fight never ends, with somebody lying around somewhere.
            (e.tip, e.act) = (None, Act::Rest(0.4));
        }
    }
    for e in landed {
        let def = &data.enemies[&e.kind];
        let (Some(f), Some(tip)) = (def.fall, e.tip) else { continue };
        sim.events.push(Event::Topple { enemy: e.id, at: e.pos, dir: tip.dir, length: def.height });
        let body = e.up(def);
        let under = |at: Vec3, wide: f32| {
            let there = flat(at - e.pos).dot(tip.dir).clamp(0.0, def.height);
            (at.y - e.pos.y - body.y * there).abs() < LEVEL && e.beside(def, at) < f.wide + wide * 0.5
        };
        let hit: Vec<u32> = sim.enemies.iter().filter(|o| o.id != e.id && o.alive() && !o.grabbed && under(o.pos, data.enemies[&o.kind].width)).map(|o| o.id).collect();
        for id in hit {
            sim.hurt(id, Hurt { damage: f.damage, push: tip.dir * 8.0 + Vec3::Y * 3.0, knock: true, crash: true, ..Default::default() });
        }
        if under(sim.player.pos, data.movement.body.width) {
            sim.harm(def.attack.as_ref().map_or(0.0, |a| a.damage), e.middle(def));
        }
    }
}
