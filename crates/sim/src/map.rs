//! Turns a map file into solid shapes.

use crate::collide::{Brush, Plane, Solid};
use crate::data::MapDef;
use glam::Vec3;

pub fn build(map: &MapDef) -> Result<Solid, String> {
    built(map, false)
}

/// `fallen`: whatever can fall down in this map did.
pub fn built(map: &MapDef, fallen: bool) -> Result<Solid, String> {
    let mut brushes = vec![];
    let boss = map.room.as_ref().and_then(|r| r.boss.as_ref()).filter(|_| fallen);
    for (i, b) in map.boxes.iter().enumerate() {
        let down = boss.filter(|d| d.stand == b.id);
        let (at, size) = down.map_or((b.at, b.size), |d| (d.down_at, d.down_size));
        let mut brush = Brush::new(box_planes(at, size, b.yaw), &b.look, &b.id)
            .ok_or(format!("box {i} {} has no volume", b.id))?;
        brush.bounce = b.bounce;
        brush.bell = b.bell;
        brushes.push(brush);
    }
    for (i, r) in map.ramp.iter().enumerate() {
        let mut planes = box_planes(r.at, r.size, 0.0);
        let (dir, len) = match r.up.as_str() {
            "+x" => (Vec3::X, r.size.x),
            "-x" => (Vec3::NEG_X, r.size.x),
            "+z" => (Vec3::Z, r.size.z),
            _ => (Vec3::NEG_Z, r.size.z),
        };
        let n = (Vec3::Y * len - dir * r.size.y).normalize();
        let low = r.at - dir * len * 0.5;
        // The sloped side takes the place of the top and of the low end, which would have no height.
        planes.retain(|p| p.n.y < 0.5 && p.n.dot(-dir) < 0.5);
        planes.push(Plane { n, d: n.dot(low) });
        brushes.push(Brush::new(planes, &r.look, &r.id).ok_or(format!("ramp {i} {} has no volume", r.id))?);
    }
    for p in map.prop.iter().filter(|p| p.solid) {
        let mut b = Brush::new(box_planes(p.at, p.size, p.yaw), "invisible", &p.id)
            .ok_or(format!("prop {} is solid but has no size", p.model))?;
        b.look = p.model.clone();
        brushes.push(b);
    }
    Ok(Solid { brushes })
}

fn box_planes(at: Vec3, size: Vec3, yaw: f32) -> Vec<Plane> {
    let mid = at + Vec3::Y * size.y * 0.5;
    let h = size * 0.5;
    let (s, c) = libm::sincosf(yaw.to_radians());
    let (x, z) = if yaw == 0.0 { (Vec3::X, Vec3::Z) } else { (Vec3::new(c, 0.0, -s), Vec3::new(s, 0.0, c)) };
    [(x, h.x), (-x, h.x), (Vec3::Y, h.y), (Vec3::NEG_Y, h.y), (z, h.z), (-z, h.z)]
        .into_iter()
        .map(|(n, r)| Plane { n, d: n.dot(mid) + r })
        .collect()
}
