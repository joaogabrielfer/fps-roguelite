//! The Glass Eye's glowing spot on the enemy it stares at.

use super::*;

pub(super) fn draw(sim: &Sim, time: f32, eye: Vec3, loose: &mut Loose) {
    if !sim.run.as_ref().is_some_and(|r| r.weapon == sim.arms.weapon && r.part("glass_eye")) {
        return;
    }
    let Some(id) = sim.arms.six.eye else { return };
    let Some(at) = sim::revolver::glass_spot(sim, id) else { return };
    let pulse = 0.5 + 0.5 * (time * 6.0 + id as f32).sin();
    loose.orb(at, 0.15 + 0.04 * pulse, time * 4.5, hex("#ff3050"), Paint::Glow);
    loose.orb(at, 0.075 + 0.02 * pulse, -time * 7.0, hex("#ffe4b8"), Paint::Glow);
    let right = Vec3::new(time.cos(), 0.0, time.sin()) * (0.24 + 0.04 * pulse);
    for d in [right, -right, Vec3::Y * (0.22 + 0.04 * pulse)] {
        loose.thread(at - d * 0.5, at + d, 0.035, eye, hex("#ff6a6a"), 0.55 + 0.35 * pulse);
    }
}
