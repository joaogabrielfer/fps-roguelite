//! You, after the last blow: on your back or on your knees, and what fell out of your hands.

use super::*;
use crate::models::bent::Moves;

/// How you lie or kneel. `ending.rs` works it out for every picture.
#[derive(Clone, Default)]
pub struct Fallen {
    /// 0 is still standing, 1 is all the way down.
    pub down: f32,
    pub kneels: bool,
    pub feet: Vec3,
    /// The ground you come down on.
    pub floor: f32,
    pub yaw: f32,
    pub tilt: f32,
    /// How far the head hangs.
    pub nod: f32,
    /// Swing and raise of the left and the right arm.
    pub arms: [(f32, f32); 2],
    /// What you had in your hands: where it is now, and how it's turned.
    pub weapon: Option<(Vec3, Quat)>,
    pub candle: (Vec3, Quat),
    /// How much of the flame is gone.
    pub out: f32,
    /// How much of the whip lies on the ground already.
    pub limp: f32,
}

impl View {
    pub(in crate::view) fn lying(&self, g: &Gfx, sim: &Sim, feel: &Feel, f: &Fallen, loose: &mut Loose) {
        let Some(def) = sim.weapon() else { return };
        let (parts, wear, who) = (self.weapon_parts(sim), self.kit.weapon(&def.model), &self.myself);
        let s = 1.95 / PERSON_HEIGHT;
        let unit = s * 1.12;
        let base = Mat4::from_scale_rotation_translation(Vec3::splat(s), Quat::from_euler(EulerRot::YXZ, f.yaw, 0.0, f.tilt), f.feet);
        let moves: &Moves = if f.kneels { &who.kneels } else { &who.lies };
        let chest = match moves.at(f.down, 0) {
            Some((mesh, bend)) => {
                g.draw(mesh, base);
                base * bend.top()
            }
            None => {
                g.draw(&who.body, base);
                base
            }
        };
        self.belt(g, sim, chest, 0.0);
        g.draw(&who.head, chest * Mat4::from_translation(NECK) * Mat4::from_rotation_x(f.nod) * Mat4::from_rotation_z(f.nod * 0.35));
        let mut set: Set = vec![];
        for (mirror, (swing, raise)) in [(-1.0, f.arms[0]), (1.0, f.arms[1])] {
            let q = Quat::from_euler(EulerRot::ZXY, raise * mirror, swing, 0.0);
            let at = Vec3::new(SHOULDER.x * mirror, SHOULDER.y, SHOULDER.z);
            if wear.pair() {
                // The fists stay on. They are the heaviest thing about you.
                let hand = chest.transform_point3(at + q * Vec3::new(0.02 * mirror, -0.60, -0.05));
                let turn = chest.to_scale_rotation_translation().1 * q * Quat::from_rotation_x(-FRAC_PI_2);
                let to_world = Mat4::from_scale_rotation_translation(Vec3::splat(unit), turn, hand);
                self.armed(&Gun { name: &def.model, parts, to_world, unit, left: mirror < 0.0, slid: 0.0, reload: 0.0, loosely: Loosely::rest() }, sim, &mut set);
                self.reach(chest.transform_point3(at), to_world.transform_point3(WRIST), chest.transform_vector3(Vec3::new(mirror, -0.4, 0.4)), unit, &mut set);
            } else {
                g.draw(&who.arm, chest * Mat4::from_scale_rotation_translation(Vec3::new(mirror, 1.0, 1.0), q, at));
            }
        }
        if let Some((at, turn)) = f.weapon.filter(|_| !wear.pair()) {
            let to_world = Mat4::from_scale_rotation_translation(Vec3::splat(unit), turn, at);
            self.armed(&Gun { name: &def.model, parts, to_world, unit, left: false, slid: 0.0, reload: 0.0, loosely: self.loosely() }, sim, &mut set);
            if wear.bare.cord && !wear.drags(parts) {
                self.dropped(wear, parts, to_world, f, unit, loose, &mut set);
            }
        }
        // The candle rolls away, or stays on the fist it stands on.
        let (_, wide) = self.stand(wear, parts);
        let on = Mat4::from_scale_rotation_translation(Vec3::splat(unit), f.candle.1, f.candle.0);
        self.candle(g, feel, on * Mat4::from_scale(Vec3::splat(0.95 / wide)), wide, unit, loose);
        set.push((&self.held.stick, on));
        set.iter().for_each(|(m, at)| g.draw(m, *at));
        g.draw(self.blob.first(), models::lay(f.feet.with_y(f.floor) + Vec3::Y * 0.02, Vec3::Y, 0.0, 1.2 + 0.5 * f.down));
    }

    /// The whip, from the coil at your side to a loose line on the ground.
    #[allow(clippy::too_many_arguments)]
    fn dropped<'a>(&'a self, wear: &Weapon, parts: &[String], hand: Mat4, f: &Fallen, unit: f32, loose: &mut Loose, set: &mut Set<'a>) {
        let c = wear.cord(parts);
        let start = wear.place(parts, "Cord", false).0;
        let floor = f.floor + 0.03;
        let from = hand.transform_point3(start);
        let ahead = flat(hand.transform_vector3(Vec3::NEG_Z)).normalize_or(Vec3::X);
        let side = Vec3::new(-ahead.z, 0.0, ahead.x);
        let coiled: Vec<Vec3> = coil(&c, start, 0.0, 0.0);
        let n = coiled.len() - 1;
        let line: Vec<Vec3> = coiled
            .iter()
            .enumerate()
            .map(|(i, p)| {
                if c.stiff > 0.0 {
                    return hand.transform_point3(*p);
                }
                let u = i as f32 / n as f32;
                let mut lies = from + ahead * u * 1.5 + side * ((u * 8.5).sin() * 0.26 * u + u * u * 0.5);
                lies.y = floor + (from.y - floor).max(0.0) * (1.0 - (u * 4.0).min(1.0)).powi(2);
                hand.transform_point3(*p).lerp(lies, f.limp)
            })
            .collect();
        self.cord(wear, parts, &line, unit, 1.25, 1.0, Vec3::Y, loose, set);
    }
}
