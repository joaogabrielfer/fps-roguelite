//! What the Judges look like down in the street: the sign in their hand, the wave it makes, bad marks, and a leg that is
//! about to break.

use super::{Crowd, Many};
use crate::crowd::Look;
use crate::gfx::{Loose, Mat4, Paint, hex};
use glam::{EulerRot, Quat};
use sim::boss::Kind;
use sim::boss::judges::{Down, GroundJudge, Judges, Move};
use sim::data::{JudgesDef, Rule};
use sim::{Sim, Vec3};
use std::f32::consts::{PI, TAU};

fn all(sim: &Sim) -> Option<(&Judges, &JudgesDef)> {
    let Kind::Judges(j) = &sim.run.as_ref()?.boss.as_ref()?.kind else { return None };
    Some((j, sim.map_def().room.as_ref()?.boss.as_ref()?.judges.as_ref()?))
}
fn down(sim: &Sim, id: u32) -> Option<(&GroundJudge, &JudgesDef)> {
    let (j, d) = all(sim)?;
    Some((j.down.iter().find(|g| g.id == id)?, d))
}

/// Which model a leg of the stand has by now.
pub(super) fn broken(sim: &Sim, id: u32) -> Option<&'static str> {
    match sim::boss::leg_broken(sim, id)? {
        b if b > 0.62 => Some("stand_leg_2"),
        b if b > 0.25 => Some("stand_leg_1"),
        _ => None,
    }
}

/// The sign in the hand of a judge who came down.
pub(super) fn sign(sim: &Sim, id: u32) -> Option<&'static str> {
    Some(match down(sim, id)?.0.rule {
        Rule::Still => "sign_still",
        Rule::Ground => "sign_ground",
        Rule::Second => "sign_second",
    })
}

/// How a judge in the street holds its sign. Changes the arms, the lean and how red it is.
#[allow(clippy::too_many_arguments)]
pub(super) fn pose(sim: &Sim, id: u32, t: f32, left: &mut (f32, f32), right: &mut (f32, f32), lean: &mut Vec3, warn: &mut f32) {
    let Some((g, d)) = down(sim, id) else { return };
    // Held up, so you can read it.
    (*left, *right, *lean) = ((0.35, 0.25), (2.0, 0.1), Vec3::new(0.06, 0.0, (t * 1.4).sin() * 0.03));
    if g.phase != Down::Ground {
        return;
    }
    if let Some((what, age)) = g.windup {
        let q = (age / match what { Move::Slam => d.slam[0], Move::Sweep => d.sweep[0], Move::Marks => d.mark[0] }).min(1.0);
        let fast = (q * 3.0).min(1.0);
        let tremble = (t * 50.0).sin() * 0.05;
        *warn = warn.max(0.2 + 0.35 * (q * PI * 5.0).sin().abs());
        match what {
            // High over the head with both hands.
            Move::Slam => (*left, *right, *lean) = ((2.9 * fast, -0.1), (3.0 * fast, 0.0), Vec3::new(0.30 * fast, 0.0, tremble)),
            // Far out to one side, and turned away.
            Move::Sweep => (*left, *right, *lean) = ((0.6, 0.5), (0.25, 1.45 * fast), Vec3::new(0.0, -1.3 * fast, tremble)),
            // Pulls something out from under the robe.
            Move::Marks => (*left, *right, *lean) = ((1.5 * fast, -0.25), (2.0, 0.1), Vec3::new(0.22 * q, 0.35 * fast, tremble)),
        }
        return;
    }
    // What it just did, for a moment.
    let since = d.rest - g.next;
    if g.t < 1.0 || !(0.0..0.6).contains(&since) {
        return;
    }
    let q = (since * 7.0).min(1.0);
    match g.rule {
        Rule::Still => (*left, *right, *lean) = ((2.9 - 1.9 * q, 0.0), (3.0 - 1.9 * q, 0.0), Vec3::new(0.30 - 1.0 * q, 0.0, 0.0)),
        // All the way around.
        Rule::Ground => (*left, *right, *lean) = ((0.6, 0.9), (0.25, 1.45), Vec3::new(0.0, -1.3 + (TAU + 1.3) * (since / 0.42).min(1.0), 0.0)),
        Rule::Second => (*left, *lean) = ((1.9, 0.5), Vec3::new(-0.25 * q, -0.2, 0.0)),
    }
}

/// Where a sign hit the ground, and how far the wave from it has run.
pub(super) fn waves(sim: &Sim) -> Vec<(Vec3, f32)> {
    all(sim).map_or(vec![], |(j, d)| j.waves.iter().map(|w| (w.at, (d.slam[2] * w.age).max(0.3))).collect())
}
/// The red edge that runs with it. Whatever is about to hurt you is red.
pub(super) fn edge(at: Vec3, wide: f32, loose: &mut Loose) {
    let n = 64;
    let p = |i: usize, r: f32| {
        let (s, c) = (i as f32 / n as f32 * TAU).sin_cos();
        at + Vec3::new(s * r, 0.05, c * r)
    };
    for i in 0..n {
        loose.quad([p(i, wide + 0.10), p(i + 1, wide + 0.10), p(i + 1, (wide - 0.22).max(0.0)), p(i, (wide - 0.22).max(0.0))], hex("#ff3050"), Paint::Glow);
    }
}

/// Whether a ball is a bad mark on its way to you.
pub(super) fn paper(b: &sim::enemy::Ball) -> bool {
    b.home.is_some() && !b.wax && !b.yours
}
/// A bad mark: a sheet of paper that flutters after you.
pub(super) fn mark<'a>(paper: Option<&'a Many>, at: Vec3, vel: Vec3, time: f32, crowd: &mut Crowd<'a>) {
    let Some(m) = paper else { return };
    let q = Quat::from_euler(EulerRot::YXZ, (-vel.x).atan2(-vel.z) + (time * 5.0).sin() * 0.5, (time * 7.0).sin() * 0.45, (time * 3.7).sin() * 0.35);
    crowd.add(m, 0, Mat4::from_scale_rotation_translation(Vec3::splat(1.25), q, at), &Look { tint: [1.0, 0.19, 0.31, 0.18], ..Default::default() });
}
