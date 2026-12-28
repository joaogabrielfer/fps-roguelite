//! The Glass Eye's mark on whom it stares at.

use super::*;

/// An eye that looks back at you: a ring of candle light with a slit in it, always turned to you, and never a hard ball.
pub(super) fn draw(sim: &Sim, time: f32, eye: Vec3, l: &mut Loose) {
    let Some(at) = sim.arms.six.eye.and_then(|id| sim::revolver::glass_spot(sim, id)) else { return };
    let to = (eye - at).normalize_or(Vec3::Z);
    // In front of whatever they wear.
    let at = at + to * 0.12;
    let x = Vec3::Y.cross(to).normalize_or(Vec3::X);
    let y = to.cross(x);
    // As big as what counts. Never too small to see, and right in front of you it doesn't fill the screen.
    let far = eye.distance(at);
    let r = (sim::revolver::GLASS_SPOT * 0.62).clamp(far * 0.012, (far * 0.085).max(far * 0.012));
    let beat = 1.0 + 0.06 * (time * 5.0).sin();
    // The shape of an eye: two bows that meet at the corners.
    let bow = |t: f32, up: f32, k: f32| at + (x * (t * 2.0 - 1.0) * 1.25 + y * up * (t * PI).sin() * 0.72) * r * k;
    for i in 0..10 {
        let (t, u) = (i as f32 / 10.0, (i + 1) as f32 / 10.0);
        for up in [-1.0, 1.0] {
            l.thread(bow(t, up, beat), bow(u, up, beat), r * 0.16, eye, hex("#ffb63c"), 0.95);
            l.thread(bow(t, up, beat * 1.10), bow(u, up, beat * 1.10), r * 0.42, eye, hex("#ff8a20"), 0.22);
        }
    }
    let round = |k: f32, wide: f32, ink: &str, a: f32, l: &mut Loose| {
        for i in 0..12 {
            let q = |i: usize| i as f32 / 12.0 * TAU;
            let p = |i: usize| at + (x * q(i).cos() + y * q(i).sin()) * r * k;
            l.thread(p(i), p(i + 1), r * wide, eye, hex(ink), a);
        }
    };
    round(0.36, 0.22, "#fff0b0", 1.0, l);
    l.thread(at - y * r * 0.22, at + y * r * 0.22, r * 0.16, eye, hex("#1c0c06"), 1.0);
}
