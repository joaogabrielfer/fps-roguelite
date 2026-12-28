//! The thin lines of the Fish Hooks, from your hand to each one they are in.

use super::*;

/// One line for every enemy a Fish Hook is still in.
pub(super) fn draw(sim: &Sim, feet: Vec3, eye: Vec3, time: f32, k: f32, loose: &mut Loose) {
    let p = &sim.player;
    let m = sim.movement();
    let forward = look_dir(p.yaw, 0.0);
    let right = Vec3::new(p.yaw.cos(), 0.0, -p.yaw.sin());
    let from = feet + Vec3::Y * m.body.eye + right * 0.24 - forward * 0.34 - Vec3::Y * 0.12;
    for e in sim.enemies.iter().filter(|e| e.alive() && e.hooked.is_some()) {
        let d = &sim.data.enemies[&e.kind];
        let to = e.middle(d);
        let sag = (to.distance(from) * 0.018).min(0.16);
        let n = 10;
        let mut last = from;
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let at = from.lerp(to, t) - Vec3::Y * sag * (t * PI).sin();
            let f = if e.since_hurt < 0.12 { 1.0 } else { 0.78 };
            loose.thread(last, at, 0.016, eye, hex("#f0e0bc"), f);
            loose.thread(last - Vec3::Y * 0.012, at - Vec3::Y * 0.012, 0.007, eye, hex("#8a5a3c"), f * 0.7);
            last = at;
        }
        let pulse = 0.5 + 0.5 * (time * 7.0 + e.id as f32).sin();
        loose.orb(to, 0.045 + 0.015 * pulse, time * 4.0, hex("#e8c890"), Paint::Plain);
        loose.cube(to + Vec3::Y * 0.02, 0.018 + 0.008 * pulse, time * 9.0, hex("#b8c4cc"), Paint::Glow);
    }
    let _ = k;
}
