//! Turns a map file into solid shapes.

use crate::collide::{Brush, Plane, Solid};
use crate::data::{Exit, MapDef};
use glam::Vec3;

/// The doors of the houses you leave through: half as wide as this, this high, and how high the house is.
pub const DOOR_HALF: f32 = 1.3;
pub const DOOR_HIGH: f32 = 3.15;
pub const HOUSE_HIGH: f32 = 7.9;
/// What the shut doors are called among the solid things.
const SHUT: &str = "shut";

/// Where the house at a way out meets the street.
#[derive(Clone, Copy, Debug)]
pub struct Front {
    /// The middle of the doorstep.
    pub at: Vec3,
    /// Out to the street, and along the wall, to the right of who looks at it.
    pub out: Vec3,
    pub side: Vec3,
    pub half: f32,
    pub deep: f32,
}

impl Exit {
    /// The house fills the box. The box is deep along its shorter side, and the street is on the side of the middle of the map.
    pub fn front(&self) -> Front {
        let along_x = self.size.x < self.size.z;
        let (axis, deep, wide) = if along_x { (Vec3::X, self.size.x, self.size.z) } else { (Vec3::Z, self.size.z, self.size.x) };
        let out = axis * if self.at.dot(axis) > 0.0 { -1.0 } else { 1.0 };
        Front { at: self.at + out * deep * 0.5, out, side: Vec3::Y.cross(out), half: wide * 0.5, deep }
    }
}

/// The walls of a house at a way out, and its door.
fn house(x: &Exit) -> [Option<Brush>; 4] {
    let f = x.front();
    // From here to there along the wall, up, and into the house.
    let piece = |a: f32, b: f32, low: f32, high: f32, deep: f32, id: &str| {
        let mid = f.at + f.side * (a + b) * 0.5 - f.out * deep * 0.5 + Vec3::Y * low;
        let size = (f.side * (b - a)).abs() + (f.out * deep).abs() + Vec3::Y * (high - low);
        Brush::new(box_planes(mid, size, 0.0), "invisible", id)
    };
    [
        piece(-f.half, -DOOR_HALF, 0.0, HOUSE_HIGH, f.deep, "house"),
        piece(DOOR_HALF, f.half, 0.0, HOUSE_HIGH, f.deep, "house"),
        piece(-DOOR_HALF, DOOR_HALF, DOOR_HIGH, HOUSE_HIGH, f.deep, "house"),
        piece(-DOOR_HALF, DOOR_HALF, 0.0, DOOR_HIGH, 0.3, SHUT),
    ]
}

/// A door that opens once everyone is dead.
pub fn is_door(b: &Brush) -> bool {
    b.id == SHUT
}

pub fn build(map: &MapDef) -> Result<Solid, String> {
    let mut brushes = vec![];
    for (i, b) in map.boxes.iter().enumerate() {
        let mut brush = Brush::new(box_planes(b.at, b.size, b.yaw), &b.look, &b.id)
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
    // Last, so that opening them moves nothing else in the list.
    let houses: Vec<Brush> = map.room.iter().flat_map(|r| &r.exit).flat_map(house).flatten().collect();
    let (doors, walls): (Vec<Brush>, Vec<Brush>) = houses.into_iter().partition(is_door);
    brushes.extend(walls);
    brushes.extend(doors);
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
