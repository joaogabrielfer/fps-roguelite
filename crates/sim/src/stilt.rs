//! The Stilt Walker falling like a tree after it is tripped, and whoever it lands on.

use crate::player::flat;
use crate::world::{Event, Hurt, Sim};
use crate::DT;
use glam::Vec3;

/// How far a point is from the body lying along `from` to `from + dir * length`.
fn off_body(from: Vec3, dir: Vec3, length: f32, at: Vec3) -> Option<f32> {
    let rel = flat(at - from);
    let along = rel.dot(dir);
    (along >= -0.2 && along <= length + 0.2).then(|| (rel - dir * along.clamp(0.0, length)).length())
}

/// Moves the ones that are falling, and once one lands hurts everybody under it.
pub(crate) fn fall(sim: &mut Sim) {
    let data = sim.data.clone();
    let mut landed: Vec<(u32, Vec3, Vec3, f32, Vec3, f32, f32)> = vec![];
    for e in sim.enemies.iter_mut() {
        if !e.alive() {
            continue;
        }
        let def = &data.enemies[&e.kind];
        let Some(f) = def.fall else { continue };
        let Some(tip) = &mut e.tip else { continue };
        if tip.landed {
            continue;
        }
        tip.age += DT;
        if tip.age >= f.time {
            tip.landed = true;
            landed.push((e.id, e.pos, tip.dir, def.height, e.pos + Vec3::Y * 0.25, f.damage, f.wide));
        }
    }
    for (id, from, dir, length, at, damage, wide) in landed {
        sim.events.push(Event::Topple { enemy: id, at, dir, length });
        let mut hit = vec![];
        for o in sim.enemies.iter().filter(|o| o.id != id && o.alive() && !o.grabbed) {
            let d = &data.enemies[&o.kind];
            if (o.pos.y - from.y).abs() > 1.4 {
                continue;
            }
            let Some(off) = off_body(from, dir, length, o.pos) else { continue };
            if off < wide + d.width * 0.5 {
                hit.push(o.id);
            }
        }
        for o in hit {
            sim.hurt(o, Hurt { damage, push: dir * 8.0 + Vec3::Y * 3.0, knock: true, crash: true, ..Default::default() });
        }
        // You too, if you are under the falling body.
        let body = Vec3::new(data.movement.body.width, data.movement.body.height, data.movement.body.width);
        if (sim.player.pos.y - from.y).abs() <= 1.4 && off_body(from, dir, length, sim.player.pos).is_some_and(|off| off < wide + body.x * 0.5) {
            sim.harm(damage, from + dir * (length * 0.5));
        }
    }
}
