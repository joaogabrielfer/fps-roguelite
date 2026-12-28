//! Hooks that fly to people: the Fish Hooks, and the one of the Reverse Choke.

use super::*;

/// The hook of the Reverse Choke is out: in whom, where that is, and for how long now.
pub(super) struct Grapple {
    enemy: u32,
    at: Vec3,
    age: f32,
}
/// How long it flies there, how long the rope holds at most, and how long it takes to come home.
const FLIES: f32 = 0.05;
const HOLDS: f32 = 0.60;
const HOME: f32 = 0.10;

impl Grapple {
    pub(super) fn new(enemy: u32, at: Vec3) -> Self {
        Grapple { enemy, at, age: 0.0 }
    }
    /// Follows them, and lets go once you're there. False when it's back.
    pub(super) fn step(&mut self, sim: &Sim, dt: f32) -> bool {
        self.age += dt;
        if let Some(e) = sim.enemy(self.enemy) {
            self.at = e.middle(&sim.data.enemies[&e.kind]);
        }
        if self.age > FLIES && self.at.distance(sim.player.eye(&sim.data.movement)) < 2.4 {
            self.age = self.age.max(HOLDS);
        }
        self.age < HOLDS + HOME
    }
    /// Where it is now: how far out from 0 to 1, and in the end back again.
    pub(super) fn out(&self) -> (Vec3, f32) {
        (self.at, (self.age / FLIES).min(1.0) * (1.0 - ((self.age - HOLDS) / HOME).clamp(0.0, 1.0)))
    }
}

/// Where every hook sits, and how tight its line is, from 0 to 1: at 1 all of them tear out.
pub(super) fn ends(sim: &Sim) -> Vec<(Vec3, f32)> {
    let me = sim.player.pos;
    let hooked = sim.enemies.iter().filter(|e| e.alive()).filter_map(|e| Some((e, e.hooked?.1)));
    hooked.map(|(e, line)| (e.middle(&sim.data.enemies[&e.kind]), (e.pos.distance(me) / line).min(1.0))).collect()
}
