//! The workshop behind the menu: a real room with fixed cameras. Every word of the menu has one, from
//! data/workshop.toml, and puts you somewhere else in it. You only control the menu.

use super::*;
use serde::Deserialize;
use sim::{Command, Input, Sim};

const MAP: &str = "workshop";
/// How long it is dark between two cameras: going, and coming back.
const DARK: (f32, f32) = (0.07, 0.22);

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Shot {
    eye: [f32; 3],
    to: [f32; 3],
    fov: f32,
    /// Where you stand, and how you are turned in degrees.
    you: Option<[f32; 4]>,
    /// Where your candle lights from, and how strong.
    light: [f32; 4],
}
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct Wall {
    size: f32,
    at: Vec<[f32; 4]>,
}
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct File {
    shots: BTreeMap<String, Shot>,
    masks: Wall,
}

#[derive(Default)]
pub(super) struct Den {
    file: File,
    /// What the camera shows, and what it shows next.
    now: String,
    next: String,
    /// Seconds since that changed.
    age: f32,
    /// You in there, with the weapon that's picked.
    sim: Option<Sim>,
}

impl Den {
    pub(super) fn load(raw: &Table) -> Result<Den, String> {
        let file: File = raw.get(MAP).cloned().unwrap_or_else(|| Value::Table(Table::new())).try_into().map_err(|e| format!("workshop: {e}"))?;
        if let Some(name) = ["go", "take", "night", "practice", "settings", "leave"].iter().find(|n| !file.shots.contains_key(**n)) {
            return Err(format!("workshop: [shots.{name}] is missing"));
        }
        Ok(Den { file, age: 9.0, ..Default::default() })
    }
}

impl View {
    /// How dark the screen is between two cameras, 0 to 1.
    pub fn den_dark(&self) -> f32 {
        let d = &self.den;
        if d.now != d.next { (d.age / DARK.0).min(1.0) } else { (1.0 - (d.age - DARK.0) / DARK.1).clamp(0.0, 1.0) }
    }

    /// Draws the workshop. `shot` is a name in data/workshop.toml, `weapon` what you hold.
    #[allow(clippy::too_many_arguments)]
    pub fn in_den(&mut self, g: &mut Gfx, data: &Arc<sim::Data>, feel: &Feel, window: (i32, i32), shot: &str, weapon: &str, dt: f32) -> Result<Finish, String> {
        self.time += dt;
        let old = self.den.sim.take().filter(|s| Arc::ptr_eq(&s.data, data));
        let mut sim = match old {
            Some(s) => s,
            None => Sim::new(data.clone(), MAP, 1)?,
        };
        if sim.arms.weapon != weapon {
            sim.step(&Input::default(), &[Command::Weapon(weapon.into())]);
        }
        if self.now != MAP {
            self.now = MAP.into();
            if !self.scenes.contains_key(MAP) {
                self.scenes.insert(MAP.into(), Scene::new(sim.map_def(), &sim.solid, &self.pic));
            }
            self.light(g);
        }
        // A cut in the dark, like a film.
        let d = &mut self.den;
        d.age += dt;
        if d.next != shot {
            (d.next, d.age) = (shot.into(), 0.0);
        }
        if d.now != d.next && (d.age >= DARK.0 || d.now.is_empty() || dt <= 0.0) {
            d.now.clone_from(&d.next);
        }
        let Some(s) = d.file.shots.get(&d.now).cloned() else { return Err(format!("workshop: there is no shot \"{}\"", d.now)) };

        self.kit.ready(&sim, true);
        surfaces(g, feel, &self.pic, window);
        // It comes a little closer and then stands still.
        let near = if dt <= 0.0 { 1.0 } else { 1.0 - (-(self.den.age - DARK.0).max(0.0) * 2.2).exp() };
        let (eye, to) = (Vec3::from(s.eye), Vec3::from(s.to));
        let eye = eye - (to - eye).normalize() * 0.35 * (1.0 - near);
        let cam = Camera { at: eye, to, up: Vec3::Y, fov: s.fov };
        let flicker = 1.0 + (self.time * 11.0).sin() * 0.03 + (self.time * 17.3).sin() * 0.04;
        let [x, y, z, power] = s.light;
        let air = Air { candle: self.pic.air.candle * flicker * power, ..self.pic.air };
        g.begin(eye, Vec3::new(x, y, z), &air);
        g.camera(&cam, 0.1, 400.0, |g| {
            let scene = &self.scenes[MAP];
            g.baked(true);
            g.draw(&scene.level, Mat4::IDENTITY);
            g.baked(false);
            g.behind(|| g.draw(&scene.sky, Mat4::from_translation(eye)));
            let wall = &self.den.file.masks;
            for (m, [x, y, z, turn]) in self.masks.values().zip(&wall.at) {
                let at = Vec3::new(*x, *y, *z);
                g.probe(&scene.light.at(at + Quat::from_rotation_y(turn.to_radians()) * Vec3::NEG_Z * 0.4));
                g.draw(m, Mat4::from_scale_rotation_translation(Vec3::splat(wall.size), Quat::from_rotation_y(turn.to_radians()), at));
            }
            let mut loose = Loose::default();
            if let Some([x, y, z, turn]) = s.you {
                let (feet, turn) = (Vec3::new(x, y + 0.01, z), turn.to_radians());
                g.probe(&scene.light.at(feet + Vec3::Y * 1.2));
                let mut calm = sim.player.clone();
                (calm.vel, calm.sliding, calm.slamming, calm.on_ground) = (Vec3::ZERO, false, false, true);
                self.you(g, &sim, feel, &calm, feet, (turn, -0.04), &mut loose, true);
                g.draw(self.blob.first(), models::lay(feet + Vec3::Y * 0.01, Vec3::Y, 0.0, 1.2));
                let beside = feet + Quat::from_rotation_y(turn) * Vec3::new(-0.66, 0.02, -0.34);
                self.candle(g, feel, Mat4::from_translation(beside) * Mat4::from_scale(Vec3::splat(1.9)), 1.0, 1.9, &mut loose);
            }
            g.loose(&loose);
        });
        g.end();
        self.den.sim = Some(sim);
        Ok(polish(feel, (s.fov.to_radians() * 0.5).tan(), self.time))
    }
}
