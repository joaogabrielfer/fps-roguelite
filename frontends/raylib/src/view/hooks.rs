//! The Fish Hooks: whom your lines go to.

use super::*;

/// Where every hook sits, and how tight its line is, from 0 to 1: at 1 all of them tear out.
pub(super) fn ends(sim: &Sim) -> Vec<(Vec3, f32)> {
    let me = sim.player.pos;
    let hooked = sim.enemies.iter().filter(|e| e.alive()).filter_map(|e| Some((e, e.hooked?.1)));
    hooked.map(|(e, line)| (e.middle(&sim.data.enemies[&e.kind]), (e.pos.distance(me) / line).min(1.0))).collect()
}
