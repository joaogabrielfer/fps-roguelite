//! What the Judges look like: signs coming down, waves on the ground, bad marks, and a stand leg that is about to break.

use crate::gfx::{Loose, Paint, hex};
use sim::boss::Kind;
use sim::boss::judges::{Down, Move};
use sim::{Sim, Vec3};

/// How a judge holds its sign. Changes the arms, the lean and how red it is.
#[allow(clippy::too_many_arguments)]
pub(super) fn pose(sim: &Sim, id: u32, t: f32, left: &mut (f32, f32), right: &mut (f32, f32), lean: &mut Vec3, warn: &mut f32) {
    let Some(Kind::Judges(j)) = sim.run.as_ref().and_then(|r| r.boss.as_ref()).map(|b| &b.kind) else { return };
    let Some(g) = j.down.iter().find(|g| g.id == id) else { return };
    let d = sim.data.maps.get(&sim.map).and_then(|m| m.room.as_ref()).and_then(|r| r.boss.as_ref()).and_then(|b| b.judges.as_ref());
    if let Some((mv, age)) = g.windup {
        let full = match mv {
            Move::Slam => d.map_or(0.8, |d| d.slam[0]),
            Move::Sweep => d.map_or(0.75, |d| d.sweep[0]),
            Move::Marks => d.map_or(0.65, |d| d.mark[0]),
        };
        let q = (age / full.max(0.01)).min(1.0);
        *warn = warn.max(0.2 + 0.35 * (q * std::f32::consts::PI * 5.0).sin().abs());
        let tremble = (t * 50.0).sin() * 0.05;
        match mv {
            Move::Slam => {
                *left = (0.35, 2.3 * q + 0.4);
                *right = (0.35, 2.3 * q + 0.4);
                *lean = Vec3::new(0.16 * q, 0.0, tremble);
            }
            Move::Sweep => {
                *left = (0.9, 1.8 * q + 0.3);
                *right = (-0.9, 1.8 * q + 0.3);
                *lean = Vec3::new(0.08, -1.25 * q, tremble);
            }
            Move::Marks => {
                *left = (0.35, 0.25);
                *right = (1.45 * q, 1.15);
                *lean = Vec3::new(0.22 * q, 0.0, tremble);
            }
        }
    } else if g.phase == Down::Ground {
        // On the ground it stands wide, sign forward.
        *left = (0.35, 0.25);
        *right = (0.55, 0.65);
        *lean = Vec3::new(0.08, 0.0, (t * 1.4).sin() * 0.03);
    }
}

/// Cracks and splinters on a leg of the stand, in the same place and lean as the leg. The more broken, the more it shows.
pub(super) fn leg_marks(sim: &Sim, id: u32, mat: crate::gfx::Mat4, loose: &mut Loose) {
    let Some(bad) = sim::boss::leg_broken(sim, id) else { return };
    if bad <= 0.02 {
        return;
    }
    let ink = hex("#120a0e");
    let wood = hex("#e0b87c");
    let dark = hex("#3a2118");
    let p = |x: f32, y: f32, z: f32| mat.transform_point3(Vec3::new(x, y, z));
    // The leg turns to face you, so put the cracks on both faces; the far one is hidden by the leg itself.
    let cracks = 1 + (bad * 2.6) as usize;
    for face in [0.62f32, -0.94] {
        for c in 0..cracks.min(3) {
            let x0 = [-0.10f32, 0.09, -0.02][c.min(2)];
            let side = if c % 2 == 0 { 1.0 } else { -1.0 };
            let top = (0.35 + bad * 0.55 + c as f32 * 0.12).min(0.95);
            let n = 10;
            let mut prev = p(x0, 0.12, face + c as f32 * 0.015);
            loose.stick(prev, prev + Vec3::Y * 0.08, 0.085, 0.075, ink, Paint::Plain);
            for i in 1..=n {
                let q = i as f32 / n as f32;
                if q > top {
                    break;
                }
                let y = 0.12 + q * 5.25;
                let x = x0 + side * 0.105 * if i % 2 == 0 { 1.0 } else { -1.0 };
                let next = p(x, y, face + c as f32 * 0.015);
                loose.stick(prev, next, 0.062, 0.05, ink, Paint::Plain);
                prev = next;
            }
            if bad > 0.5 {
                let y = 1.3 + bad * 1.9 + c as f32 * 0.15;
                let left = p(-0.20, y, face + 0.02);
                let mid = p(0.0, y + 0.14, face + 0.03);
                let right = p(0.20, y - 0.04, face + 0.02);
                loose.stick(left, mid, 0.08, 0.06, ink, Paint::Plain);
                loose.stick(mid, right, 0.06, 0.08, ink, Paint::Plain);
            }
        }
    }
    // Splinters sticking out on both sides.
    let splints = (bad * 7.0) as usize;
    for i in 0..splints.min(7) {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let zs = if i % 2 == 0 { 0.50 } else { -0.82 };
        let y = 0.5 + i as f32 * 0.66;
        let base = p(side * 0.12, y, zs);
        let out = mat.transform_vector3(Vec3::new(side * 0.70, 0.28 + 0.1 * (i as f32).sin(), if zs > 0.0 { 0.30 } else { -0.30 }));
        loose.stick(base, base + out * (0.45 + bad * 0.95), 0.062, 0.006, wood, Paint::Plain);
        loose.stick(base + Vec3::Y * 0.09, base + Vec3::Y * 0.09 + out * 0.5 * (0.4 + bad), 0.038, 0.004, dark, Paint::Plain);
    }
}

/// The sign in each judge's hand while it is down, so you can read what is coming.
pub(super) fn signs(sim: &Sim, loose: &mut Loose, time: f32) {
    let Some(b) = sim.run.as_ref().and_then(|r| r.boss.as_ref()) else { return };
    let Kind::Judges(j) = &b.kind else { return };
    let Some(d) = sim.map_def().room.as_ref().and_then(|r| r.boss.as_ref()).and_then(|b| b.judges.as_ref()) else { return };
    let board = hex("#ece0c2");
    let ink = hex("#8a1f2a");
    let wood = hex("#6a3a20");
    for g in &j.down {
        let Some(e) = sim.enemy(g.id) else { continue };
        let (yaw, at) = (e.yaw, e.pos);
        let forward = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
        let right = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
        let hand = at + Vec3::Y * 1.28 + right * 0.48 + forward * 0.16;
        let (top, spin) = match g.windup {
            Some((Move::Slam, age)) => {
                let q = (age / d.slam[0].max(0.01)).min(1.0);
                (at + Vec3::Y * (1.55 + 1.1 * q) + forward * 0.4 + right * 0.35, yaw)
            }
            Some((Move::Sweep, age)) => {
                let q = (age / d.sweep[0].max(0.01)).min(1.0);
                let a = -1.15 + 2.3 * q;
                let side = forward * a.cos() + right * a.sin();
                (at + Vec3::Y * 0.95 + side * 1.15, yaw + a)
            }
            Some((Move::Marks, age)) => {
                let q = (age / d.mark[0].max(0.01)).min(1.0);
                (at + Vec3::Y * 1.35 + forward * (0.55 + 0.35 * q) + right * 0.38, yaw)
            }
            None => (at + Vec3::Y * 1.5 + forward * 0.35 + right * 0.62, yaw + 0.15 * (time * 2.0).sin()),
        };
        loose.stick(hand, top, 0.032, 0.026, wood, Paint::Plain);
        loose.cube(top, 0.25, spin, board, Paint::Plain);
        let face = top + Vec3::new(-spin.sin(), 0.0, -spin.cos()) * 0.26;
        loose.cube(face, 0.11, spin + 0.785, ink, Paint::Plain);
    }
}

/// Waves on the ground from a sign slammed down.
pub(super) fn dangers(sim: &Sim, loose: &mut Loose, time: f32) {
    let Some(b) = sim.run.as_ref().and_then(|r| r.boss.as_ref()) else { return };
    let Kind::Judges(j) = &b.kind else { return };
    let Some(d) = sim.map_def().room.as_ref().and_then(|r| r.boss.as_ref()).and_then(|b| b.judges.as_ref()) else { return };
    signs(sim, loose, time);
    let hot = hex("#ff6a80");
    let white = hex("#ffd0d4");
    let dark = hex("#b01838");
    for w in &j.waves {
        let r = d.slam[2] * w.age;
        let n = 56;
        let at = w.at;
        let p = |i: usize, r: f32| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            Vec3::new(at.x + a.cos() * r, at.y + 0.07, at.z + a.sin() * r)
        };
        for (thin, thick, c, paint) in [(r, (r - 0.18).max(0.0), white, Paint::Glow), (r - 0.18, (r - 0.56).max(0.0), hot, Paint::Glow), (r - 0.56, (r - 0.80).max(0.0), dark, Paint::Plain)] {
            for i in 0..n {
                if (i + (time * 16.0) as usize) % 7 == 0 && c != white {
                    continue;
                }
                loose.quad([p(i, thin), p(i + 1, thin), p(i + 1, thick), p(i, thick)], c, paint);
            }
        }
    }
}

/// Bad marks: pale paper that flies slowly after you.
pub(super) fn mark(at: Vec3, time: f32, loose: &mut Loose) {
    let paper = hex("#f2e6c4");
    let ink = hex("#3a2630");
    loose.cube(at, 0.23, time * 3.0, paper, Paint::Plain);
    loose.cube(at + Vec3::Y * 0.02, 0.12, -time * 2.0, ink, Paint::Plain);
}
