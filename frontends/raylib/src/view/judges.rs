//! What the Judges look like: signs coming down, waves on the ground, bad marks, and a stand leg that is about to break.

use crate::gfx::{Loose, Paint, hex};
use glam::Quat;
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

/// Cracks and splinters on a leg of the stand. The more broken, the more it shows.
pub(super) fn leg_marks(sim: &Sim, id: u32, at: Vec3, yaw: f32, loose: &mut Loose) {
    let Some(bad) = sim::boss::leg_broken(sim, id) else { return };
    if bad <= 0.04 {
        return;
    }
    let rot = Quat::from_rotation_y(yaw);
    let ink = hex("#1c1014");
    let wood = hex("#c99a62");
    let n = (bad * 8.0).ceil().max(1.0) as usize;
    let leg = Vec3::new(0.0, 0.0, 0.14);
    for i in 0..n.min(8) {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let y = 0.6 + i as f32 * 0.58;
        let x = side * (0.17 + 0.04 * (i as f32 * 2.3).sin());
        let z = 0.14 + side * 0.24;
        let a = at + rot * Vec3::new(x, y, z);
        let b = at + rot * Vec3::new(x - side * 0.12, y + 0.34, z + 0.05 * side);
        let c = at + rot * Vec3::new(x + side * 0.07, y + 0.66, z);
        loose.stick(a, b, 0.035, 0.022, ink, Paint::Plain);
        loose.stick(b, c, 0.022, 0.012, ink, Paint::Plain);
        if bad > 0.5 && i % 2 == 0 {
            let out = rot * Vec3::new(side * 0.45, 0.0, side * 0.30);
            loose.stick(b, b + out * (0.4 + bad * 0.7), 0.025, 0.008, wood, Paint::Plain);
        }
    }
    // A long crack down the middle once it's really giving way.
    if bad > 0.55 {
        let a = at + rot * leg + Vec3::Y * (1.1 + bad);
        let b = a + rot * Vec3::new(0.08, 1.5, 0.24);
        loose.stick(a, b, 0.045, 0.02, ink, Paint::Plain);
    }
}

/// Waves on the ground from a sign slammed down, and the wide circle of a sign swung over your knees.
pub(super) fn dangers(sim: &Sim, loose: &mut Loose, time: f32) {
    let Some(b) = sim.run.as_ref().and_then(|r| r.boss.as_ref()) else { return };
    let Kind::Judges(j) = &b.kind else { return };
    let Some(d) = sim.map_def().room.as_ref().and_then(|r| r.boss.as_ref()).and_then(|b| b.judges.as_ref()) else { return };
    let hot = hex("#ff5a70");
    let dark = hex("#c02048");
    for w in &j.waves {
        let r = d.slam[2] * w.age;
        let prev = (r - 0.45).max(0.0);
        let n = 48;
        let at = w.at;
        let p = |i: usize, r: f32| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            Vec3::new(at.x + a.cos() * r, at.y + 0.06, at.z + a.sin() * r)
        };
        for i in 0..n {
            if (i + (time * 20.0) as usize) % 4 == 0 {
                continue;
            }
            loose.quad([p(i, r), p(i + 1, r), p(i + 1, prev), p(i, prev)], if i % 2 == 0 { hot } else { dark }, Paint::Glow);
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
