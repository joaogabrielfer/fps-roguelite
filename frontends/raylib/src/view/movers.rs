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
    Stand,
    Fallen,
}

/// What moves on this map, each with its own shapes at the place where the map has them.
pub fn parts(def: &MapDef, solid: &Solid, looks: &BTreeMap<String, Look>) -> Vec<(What, Shape)> {
    let mut all = vec![];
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
        for (what, fallen) in [(What::Stand, false), (What::Fallen, true)] {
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
                    let by = self.rail(sim, *i, k);
                    if let Some(m) = self.things.get(model) {
                        let look = crowd::Look { light: self.light_of(super::FLOATS + *i as u32), ..Default::default() };
                        crowd.add(m, 0, Mat4::from_translation(*mid + by), &look);
                    }
                    by
                }
                What::Water(id) => {
                    let top = sim.solid.brushes.iter().find(|b| b.id == *id).map_or(-9.0, |b| b.max.y);
                    // It rocks a little.
                    Vec3::new((self.time * 0.5).sin() * 0.35, top + 0.02 + (self.time * 1.1).sin() * 0.03, (self.time * 0.37).cos() * 0.35)
                }
                What::Stand | What::Fallen => {
                    let down = match sim.run.as_ref().and_then(|r| r.boss.as_ref()).map(|b| &b.kind) {
                        Some(sim::boss::Kind::Judges(j)) => j.fallen,
                        _ => None,
                    };
                    match (what, down) {
                        (What::Stand, None) => {
                            // It shakes before it goes.
                            let creak = match sim.run.as_ref().and_then(|r| r.boss.as_ref()).map(|b| &b.kind) {
                                Some(sim::boss::Kind::Judges(j)) => j.creak.is_some() as u8 as f32,
                                _ => 0.0,
                            };
                            Vec3::new((self.time * 47.0).sin(), (self.time * 31.0).sin() - 1.0, 0.0) * 0.06 * creak
                        }
                        (What::Fallen, Some(_)) => Vec3::ZERO,
                        _ => continue,
                    }
                }
            };
            g.baked(true);
            g.draw(mesh, Mat4::from_translation(at));
            g.baked(false);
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

/// Everything in one piece: who can't walk, what hangs on the floats, and what people wear.
pub fn things(files: &crate::files::Files, data: &sim::Data) -> Result<BTreeMap<String, Many>, String> {
    let rooms = data.maps.values().flat_map(|m| &m.room);
    let floats = rooms.flat_map(|r| r.rail.iter().map(|r| &r.model).chain(r.boss.iter().flat_map(|b| &b.king).map(|k| &k.model)));
    let worn = data.enemies.values().flat_map(|e| &e.dress).map(|d| &d.model);
    let whole = data.enemies.values().map(|e| &e.model).filter(|m| models::THINGS.contains(&m.as_str()));
    let mut names: Vec<&String> = floats.chain(worn).chain(whole).filter(|n| !n.is_empty()).collect();
    names.sort();
    names.dedup();
    names.into_iter().map(|n| Ok((n.clone(), models::copies(files, n)?))).collect()
}

pub type Moving = Vec<(What, Mesh)>;
