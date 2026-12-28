//! Pieces of the map that don't stay where they are: floats on their rails, the water of the Entrudo, and the stand of
//! the Judges, which falls. They get their light together with the rest of the map, and are drawn on their own.

use super::View;
use crate::crowd::{self, Crowd, Many};
use crate::gfx::{Gfx, Mat4, Mesh, Paint, Shape, hex};
use crate::models::{self, Look};
use sim::collide::Solid;
use sim::data::MapDef;
use sim::{Sim, Vec3};
use std::collections::BTreeMap;

#[derive(Clone, PartialEq)]
pub enum What {
    /// Number of the rail, as in [`sim::collide::Brush::rides`], what hangs on it, and where the middle of its floor is.
    Float(usize, String, Vec3),
    /// The box with this name. Only its top is seen.
    Water(String),
    /// Standing, and as it lies there once it fell.
    Stand(String, Vec3),
    Fallen(String, Vec3),
    /// A piece of floor that breaks, until it did.
    Weak(String),
}

/// What moves on this map, each with its own shapes at the place where the map has them.
pub fn parts(def: &MapDef, solid: &Solid, looks: &BTreeMap<String, Look>) -> Vec<(What, Shape)> {
    let mut all = vec![];
    for b in solid.brushes.iter().filter(|b| b.weak) {
        let mut s = Shape::default();
        models::level(&mut s, std::iter::once(b), looks);
        all.push((What::Weak(b.id.clone()), s));
    }
    let Some(room) = &def.room else { return all };
    let king = room.boss.iter().flat_map(|b| &b.king).map(|k| (k.float.clone(), k.model.clone()));
    for (i, (id, model)) in king.chain(room.rail.iter().map(|r| (r.float.clone(), r.model.clone()))).enumerate() {
        let mut s = Shape::default();
        models::level(&mut s, solid.brushes.iter().filter(|b| b.rides == i + 1), looks);
        let mid = def.boxes.iter().find(|b| b.id.starts_with(&id)).map_or(Vec3::ZERO, |b| b.at);
        all.push((What::Float(i + 1, model, mid), s));
    }
    if let Some(f) = room.boss.as_ref().and_then(|b| b.flood.as_ref())
        && let Some(b) = def.boxes.iter().find(|b| b.id == f.water)
    {
        // Flat, and in pieces, so that it can have waves.
        let mut s = Shape::default();
        let n = 26;
        let at = |i: usize, j: usize| b.at.with_y(0.0) + Vec3::new((i as f32 / n as f32 - 0.5) * b.size.x, wave(i, j, n), (j as f32 / n as f32 - 0.5) * b.size.z);
        for i in 0..n * n {
            let (x, z) = (i % n, i / n);
            let q = [at(x, z), at(x + 1, z), at(x + 1, z + 1), at(x, z + 1)];
            for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                s.tri(t, b.at - Vec3::Y * 9.0, hex("#25506a"), Paint::Metal);
            }
        }
        all.push((What::Water(f.water.clone()), s));
    }
    if let Some(j) = room.boss.as_ref().and_then(|b| b.judges.as_ref()) {
        let Some(b) = def.boxes.iter().find(|b| b.id == j.stand) else { return all };
        let up = What::Stand(j.stand_model.clone(), b.at + Vec3::Y * b.size.y);
        let down = What::Fallen(j.stand_model.clone(), j.down_at + Vec3::Y * j.down_size.y);
        for (what, fallen) in [(up, false), (down, true)] {
            let Ok(solid) = sim::map::built(def, fallen) else { continue };
            let mut s = Shape::default();
            models::level(&mut s, solid.brushes.iter().filter(|b| b.id == j.stand), looks);
            all.push((what, s));
        }
    }
    all
}

/// Whether this box is one of those, so the map leaves it out.
pub fn own(def: &MapDef, id: &str, rides: usize) -> bool {
    let boss = def.room.as_ref().and_then(|r| r.boss.as_ref());
    rides > 0
        || !id.is_empty() && boss.is_some_and(|b| b.flood.as_ref().is_some_and(|f| f.water == id) || b.judges.as_ref().is_some_and(|j| j.stand == id))
}

fn wave(i: usize, j: usize, n: usize) -> f32 {
    if i == 0 || j == 0 || i == n || j == n { -0.05 } else { ((i * 7 + j * 13) as f32).sin() * 0.05 }
}

impl View {
    /// Where every rail was in the last picture's tick, so the way there is smooth.
    pub(super) fn rail(&self, sim: &Sim, i: usize, k: f32) -> Vec3 {
        let now = sim.solid.moved.get(i - 1).copied().unwrap_or_default();
        let was = self.rails.get(i - 1).copied().unwrap_or(now);
        if was.distance(now) > 1.0 { now } else { was.lerp(now, k) }
    }

    pub(super) fn movers<'a>(&'a self, g: &Gfx, sim: &Sim, k: f32, crowd: &mut Crowd<'a>) {
        for (what, mesh) in &self.scenes[&self.now].movers {
            let at = match what {
                What::Float(i, model, mid) => {
                    let by = self.rail(sim, *i, k) + crate::intro::float_offset(sim);
                    if let Some(m) = self.things.get(model) {
                        let look = crowd::Look { light: self.light_of(super::FLOATS + *i as u32), ..Default::default() };
                        crowd.add(m, 0, Mat4::from_translation(*mid + by), &look);
                    }
                    by
                }
                What::Weak(id) if !sim.solid.brushes.iter().any(|b| b.id == *id) => continue,
                What::Weak(_) => Vec3::ZERO,
                What::Water(id) => {
                    let top = sim.solid.brushes.iter().find(|b| b.id == *id).map_or(-9.0, |b| b.max.y);
                    // It rocks a little.
                    Vec3::new((self.time * 0.5).sin() * 0.35, top + 0.02 + (self.time * 1.1).sin() * 0.03, (self.time * 0.37).cos() * 0.35)
                }
                What::Stand(model, on) | What::Fallen(model, on) => {
                    let down = match sim.run.as_ref().and_then(|r| r.boss.as_ref()).map(|b| &b.kind) {
                        Some(sim::boss::Kind::Judges(j)) => j.fallen,
                        _ => None,
                    };
                    let by = match (what, down) {
                        (What::Stand(..), None) => {
                            // It shakes before it goes.
                            let creak = match sim.run.as_ref().and_then(|r| r.boss.as_ref()).map(|b| &b.kind) {
                                Some(sim::boss::Kind::Judges(j)) => j.creak.is_some() as u8 as f32,
                                _ => 0.0,
                            };
                            Vec3::new((self.time * 47.0).sin(), (self.time * 31.0).sin() - 1.0, 0.0) * 0.06 * creak
                        }
                        // It comes down fast, and jumps once.
                        (What::Fallen(..), Some(t)) if t < 0.30 => Vec3::Y * 4.6 * (1.0 - (t / 0.30).powi(2)),
                        (What::Fallen(..), Some(t)) => Vec3::Y * 0.22 * ((t - 0.30) * 14.0).sin().max(0.0) * (-(t - 0.30) * 9.0).exp(),
                        _ => continue,
                    };
                    if let Some(m) = self.things.get(model) {
                        let look = crowd::Look { light: self.light_of(super::FLOATS), ..Default::default() };
                        crowd.add(m, 0, Mat4::from_translation(*on + by), &look);
                    }
                    by
                }
            };
            g.baked(true);
            g.draw(mesh, Mat4::from_translation(at));
            g.baked(false);
        }
    }

    /// The iron ball on the end of your chain. Its face is asleep, and turned to you.
    pub(super) fn ball<'a>(&'a self, sim: &Sim, crowd: &mut Crowd<'a>, shadows: &mut Crowd<'a>) {
        let (Some(at), Some(m)) = (self.iron.get(), self.things.get("iron_ball")) else { return };
        let turn = faces(at, sim.player.pos + Vec3::Y);
        let look = crowd::Look { light: self.light_of(super::ME), ..Default::default() };
        crowd.add(m, 0, Mat4::from_translation(at) * Mat4::from_mat3(turn) * Mat4::from_scale(Vec3::splat(sim::heavy::IRON)), &look);
        let (far, hit) = sim.solid.ray(at, Vec3::NEG_Y, 8.0);
        if let Some(h) = hit {
            shadows.add(&self.blob, 0, models::lay(at - Vec3::Y * far + h.n * 0.03, h.n, 0.0, 1.05 * (1.0 - far / 10.0)), &look);
        }
    }

    /// Giant heads that somebody left standing around.
    pub(super) fn big_masks<'a>(&'a self, crowd: &mut Crowd<'a>) {
        for (p, lit) in self.doors.stand.iter().filter(|p| p.0.model == "big_mask") {
            let kind = p.look.parse::<usize>().unwrap_or(0) % models::KINDS;
            let s = p.size.y / 1.05;
            let look = crowd::Look { light: *lit, ..Default::default() };
            let at = Mat4::from_scale_rotation_translation(Vec3::splat(s), glam::Quat::from_rotation_y(p.yaw.to_radians()) * glam::Quat::from_rotation_x(0.12), p.at + Vec3::Y * 0.05 * s);
            crowd.add(&self.who(kind, (p.at.x.abs() as usize) % models::COLOURS).head, 0, at, &look);
        }
    }
}

/// Sheets of paper with whoever waits next pressed into them.
pub struct Posters {
    paper: Mesh,
    /// The steps of the King's float, for far away.
    steps: Mesh,
    faces: BTreeMap<String, (Mesh, Mat4)>,
}
impl Posters {
    pub fn new(files: &crate::files::Files, data: &sim::Data) -> Result<Posters, String> {
        let mut s = Shape::default();
        // Torn at the bottom, in the colours of a print.
        let (w, h) = (0.62, 0.86);
        let edge = |i: usize| (i as f32 / 8.0 - 0.5) * 2.0;
        let mut p = vec![Vec3::new(w, h, 0.0), Vec3::new(-w, h, 0.0)];
        p.extend((0..=8).map(|i| Vec3::new(edge(i) * w, -h + [0.0, 0.05, 0.01, 0.09, 0.03, 0.0, 0.06, 0.02, 0.04][i], 0.0)));
        let back = Vec3::NEG_Z;
        s.poly(&p, back, hex("#d9c79c"), Paint::Cloth);
        let quad = |s: &mut Shape, x: [f32; 2], y: [f32; 2], z: f32, c: crate::gfx::Rgb| {
            s.poly(&[Vec3::new(x[0], y[0], z), Vec3::new(x[1], y[0], z), Vec3::new(x[1], y[1], z), Vec3::new(x[0], y[1], z)], back, c, Paint::Cloth);
        };
        quad(&mut s, [-w + 0.06, w - 0.06], [-0.52, h - 0.06], 0.004, hex("#a8322c"));
        // Rays behind the head.
        for i in 0..18 {
            let a = |i: f32| i / 18.0 * std::f32::consts::TAU;
            let (c, r) = (Vec3::new(0.0, 0.14, 0.008), 0.52);
            let q = |t: f32| c + Vec3::new((t.cos() * r * 1.3).clamp(-w + 0.08, w - 0.08), (t.sin() * r * 1.4).clamp(-0.64, h - 0.22), 0.0);
            if i % 2 == 0 {
                s.tri([c, q(a(i as f32)), q(a(i as f32 + 1.0))], back, hex("#d99a3a"), Paint::Cloth);
            }
        }
        // Lines where the name would be, for whoever can read them.
        for (x, y) in [(0.44, -0.62), (0.30, -0.73)] {
            quad(&mut s, [-x, x], [y - 0.028, y + 0.028], 0.004, hex("#33202a"));
        }
        let mut steps = Shape::default();
        for (y, z, w, d) in [(0.0, 0.0, 8.0, 14.0), (1.4, -0.4, 6.2, 9.6), (2.8, -0.8, 4.6, 5.4)] {
            steps.block(Vec3::new(0.0, y, z), Vec3::new(w, 1.36, d), hex("#8e2f38"), Paint::Cloth);
            steps.block(Vec3::new(0.0, y + 1.22, z), Vec3::new(w + 0.1, 0.18, d + 0.1), hex("#f2c04a"), Paint::Cloth);
        }
        let mut faces = BTreeMap::new();
        for (id, m) in &data.maps {
            let Some(b) = m.room.as_ref().and_then(|r| r.boss.as_ref()).filter(|b| !b.face.is_empty()) else { continue };
            let mesh = models::thing(files, &b.face)?;
            let raw = &mesh.raw;
            let at = unsafe { std::slice::from_raw_parts(raw.vertices, raw.vertexCount as usize * 3) };
            let (low, high) = at.chunks(3).map(|p| Vec3::new(p[0], p[1], p[2])).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
            let (mid, size) = ((low + high) * 0.5, high - low);
            let k = (1.02 / size.x).min(1.18 / size.y);
            // Turned to the street, and nearly flat.
            let to = Mat4::from_translation(Vec3::new(0.0, 0.16, 0.055)) * Mat4::from_scale(Vec3::new(k, k, 0.10 / size.z)) * Mat4::from_rotation_y(std::f32::consts::PI) * Mat4::from_translation(-mid);
            faces.insert(id.clone(), (mesh, to));
        }
        Ok(Posters { paper: s.build(), steps: steps.build(), faces })
    }
}

impl View {
    /// The poster of whoever waits next: its paper, the face, and where that is on it.
    pub(super) fn poster(&self, sim: &Sim) -> Option<(&Mesh, &Mesh, Mat4)> {
        let map = sim.run.as_ref()?.waits_next(&sim.data)?;
        let (face, to) = self.print.faces.get(map)?;
        Some((&self.print.paper, face, *to))
    }

    /// The King, over the roofs from the first minute, on his way here. Until it's his turn.
    pub(super) fn horizon(&self, g: &Gfx, sim: &Sim, eye: Vec3, fog: f32) {
        let crowd = &mut Crowd::default();
        let Some(r) = sim.run.as_ref().filter(|r| !r.practice) else { return };
        let acts = &sim.data.run.act;
        if r.beat || r.ash > 0 || sim.map_def().room.as_ref().is_some_and(|r| r.boss.as_ref().is_some_and(|b| b.king.is_some())) {
            return;
        }
        let k = (r.time / 60.0 / r.due(&sim.data, acts.len() - 1).max(1.0)).clamp(0.0, 1.0);
        let Some(float) = self.things.get("king_float") else { return };
        // Straight ahead of where you come in, a bit to the side of the moon, and as far as the land goes.
        let far = 170.0 - 70.0 * k;
        let yaw = sim.map_def().spawn.yaw.to_radians() - 0.30;
        let dir = sim::look_dir(yaw, 0.0);
        let size = 6.4 - 0.6 * k;
        let beat = (self.time * 1.15).fract();
        let sway = (self.time * 0.55).sin() * 0.03;
        let at = eye.with_y(0.0) + dir * far + Vec3::Y * (13.0 + 5.0 * k + (beat * std::f32::consts::PI).sin() * 0.35);
        let look = crowd::Look { light: crate::light::Probe { around: Vec3::splat(0.42), lamps: Vec3::new(0.5, 0.3, 0.12), moon: 0.5 }, ..Default::default() };
        let base = Mat4::from_scale_rotation_translation(Vec3::splat(size), glam::Quat::from_rotation_y(yaw) * glam::Quat::from_rotation_z(sway), at);
        crowd.add(float, 0, base, &look);
        let who = self.who(6, 0);
        let king = base * Mat4::from_scale_rotation_translation(Vec3::splat(3.4 / models::PERSON_HEIGHT), glam::Quat::from_rotation_y(std::f32::consts::PI), Vec3::new(0.0, 4.2, -0.6));
        crowd.add(&who.body, 0, king, &look);
        crowd.add(&who.head, 0, king * Mat4::from_translation(models::NECK), &look);
        for side in [-1.0, 1.0] {
            let arm = king * Mat4::from_scale_rotation_translation(Vec3::new(side, 1.0, 1.0), glam::Quat::from_rotation_z(0.5 * side + sway * 4.0), Vec3::new(models::SHOULDER.x * side, models::SHOULDER.y, models::SHOULDER.z));
            crowd.add(&who.arm, 0, arm, &look);
        }
        // The air between you and him gets thinner.
        g.fog(far * (1.0 + 0.9 * k));
        g.crowd(crowd);
        g.probe(&look.light);
        g.draw(&self.print.steps, base);
        g.fog(fog);
    }
}

/// How the ball lies here with its chain going there.
pub fn faces(at: Vec3, to: Vec3) -> glam::Mat3 {
    let z = (to - at).normalize_or(Vec3::Y);
    let x = Vec3::Y.cross(z).normalize_or(Vec3::X);
    glam::Mat3::from_cols(x, z.cross(x), z)
}
/// Where the chain comes into it.
pub fn eye_of(at: Vec3, to: Vec3) -> Vec3 {
    let a = 40f32.to_radians();
    at + faces(at, to) * Vec3::new(0.0, a.sin(), a.cos()) * sim::heavy::IRON * 1.2
}

/// Everything in one piece: who can't walk, what hangs on the floats, and what people wear.
pub fn things(files: &crate::files::Files, data: &sim::Data) -> Result<BTreeMap<String, Many>, String> {
    let rooms = data.maps.values().flat_map(|m| &m.room);
    let floats = rooms.flat_map(|r| r.rail.iter().map(|r| &r.model).chain(r.boss.iter().flat_map(|b| &b.king).map(|k| &k.model)).chain(r.boss.iter().flat_map(|b| &b.judges).map(|j| &j.stand_model)));
    let worn = data.enemies.values().flat_map(|e| &e.dress).map(|d| &d.model);
    let whole = data.enemies.values().map(|e| &e.model).filter(|m| models::THINGS.contains(&m.as_str()));
    let mut names: Vec<&String> = floats.chain(worn).chain(whole).filter(|n| !n.is_empty()).collect();
    names.sort();
    names.dedup();
    let mine = ["iron_ball", "open_umbrella", "stand_leg_1", "stand_leg_2", "sign_still", "sign_ground", "sign_second", "bad_mark"].map(String::from);
    names.extend(&mine);
    names.into_iter().map(|n| Ok((n.clone(), models::copies(files, n)?))).collect()
}

pub type Moving = Vec<(What, Mesh)>;
