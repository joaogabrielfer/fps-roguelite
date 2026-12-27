//! The houses you leave a room through. Everything that never changes is part of the map (`houses`). The door itself,
//! the sign over it and what stands inside depend on what the door gives: [doors] in data/look.toml has one entry for
//! each kind, with its light, its words and its two models.

use crate::cards::wrapped;
use crate::files::Files;
use crate::gfx::{Gfx, Mat4, Mesh, Paint, Program, Rgb, Shape, Way, hex, matrix, rgba, shade};
use crate::hud::{Hud, INK};
use crate::light::{Light, Probe};
use crate::models::{self, Glow};
use crate::print::{Face, turned};
use crate::view::View;
use glam::Vec3Swizzles;
use raylib::ffi;
use sim::data::{DoorKind, Exit};
use sim::data::PropDef;
use sim::map::{DOOR_HALF, DOOR_HIGH, Front, HOUSE_HIGH};
use sim::run::Phase;
use sim::{Sim, Vec3};
use std::collections::BTreeMap;
use std::f32::consts::PI;
use toml::Table;

/// Where the lower half of the door ends.
const SPLIT: f32 = 1.28;
/// How far the door sits behind the wall.
const THICK: f32 = 0.30;
/// The back wall of the room.
const BACK: f32 = 3.35;
const TALL: f32 = 3.45;
/// The middle of the sign.
const SIGN: Vec3 = Vec3::new(0.0, 5.45, 0.95);
/// Where the skulls hang, the small one and the big one: on the arch of the door.
const SKULL: [Vec3; 2] = [Vec3::new(0.0, 3.56, 0.36), Vec3::new(0.0, 3.50, 0.44)];
/// From this close you can read what a door gives even if its sign is behind something.
const READ: f32 = 10.0;
/// From further away a small note says where a door is. Closer than this, and with its sign in sight,
/// that note is gone, and looking at the door tells what it gives.
const SEEN: f32 = 20.0;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// From the house to the world: x to the right of who stands before it, z out to the street, the doorstep at zero.
fn place(f: &Front) -> Mat4 {
    Mat4::from_cols(f.side.extend(0.0), glam::Vec4::Y, f.out.extend(0.0), f.at.extend(1.0))
}

// ---------- what is part of the map ----------

const WALL: &str = "#3d4f63";
const STONE: &str = "#b3a48c";
const WOOD: &str = "#5b3a26";
const IRON: &str = "#241f2b";
/// "iron" in models.rs. On a sign that's only its chains.
const CHAIN: &str = "#2b2632";

/// The front and the room behind it, for every way out.
pub fn houses(s: &mut Shape, g: &mut Glow, exits: &[Exit]) {
    for x in exits {
        house(s, g, &x.front());
    }
}

/// Collects flat pieces of one house, turned to where it stands.
struct Mason<'a> {
    s: &'a mut Shape,
    to: Mat4,
}
impl Mason<'_> {
    fn at(&self, p: Vec3) -> Vec3 {
        self.to.transform_point3(p)
    }
    /// `from` is a point behind the surface.
    fn face(&mut self, p: &[Vec3], from: Vec3, c: Rgb, paint: Paint) {
        let p: Vec<Vec3> = p.iter().map(|p| self.at(*p)).collect();
        let from = self.at(from);
        self.s.poly(&p, from, c, paint);
    }
    /// A box between two corners. Without the back, which nobody sees.
    fn slab(&mut self, low: Vec3, high: Vec3, c: Rgb, paint: Paint) {
        let (a, b, mid) = (low, high, (low + high) * 0.5);
        self.face(&[v(a.x, a.y, b.z), v(b.x, a.y, b.z), v(b.x, b.y, b.z), v(a.x, b.y, b.z)], mid, c, paint);
        for x in [a.x, b.x] {
            self.face(&[v(x, a.y, a.z), v(x, a.y, b.z), v(x, b.y, b.z), v(x, b.y, a.z)], mid, c, paint);
        }
        for y in [a.y, b.y] {
            self.face(&[v(a.x, y, a.z), v(b.x, y, a.z), v(b.x, y, b.z), v(a.x, y, b.z)], mid, c, paint);
        }
    }
    fn rod(&mut self, a: Vec3, b: Vec3, r: f32, c: Rgb) {
        let (a, b) = (self.at(a), self.at(b));
        self.s.limb(a, b, r, r, c, Paint::Plain);
    }
}

/// The top of the doorway, a flat arch: how high it is this far from the middle.
fn arch(x: f32) -> f32 {
    DOOR_HIGH - 0.30 * (x / DOOR_HALF).powi(2)
}

fn house(s: &mut Shape, g: &mut Glow, f: &Front) {
    let mut m = Mason { s, to: place(f) };
    let (half, deep) = (f.half, f.deep.max(BACK + 0.2));
    let (wall, stone, wood, iron) = (hex(WALL), hex(STONE), hex(WOOD), hex(IRON));
    let behind = v(0.0, 2.0, -9.0);
    let steps: Vec<f32> = (0..=8).map(|i| DOOR_HALF * (i as f32 / 4.0 - 1.0)).collect();

    // The wall, around the doorway.
    for d in [-1.0, 1.0] {
        m.face(&[v(d * DOOR_HALF, 0.0, 0.0), v(d * half, 0.0, 0.0), v(d * half, HOUSE_HIGH, 0.0), v(d * DOOR_HALF, HOUSE_HIGH, 0.0)], behind, wall, Paint::Plaster);
        // The sides, for a house that stands alone.
        m.face(&[v(d * half, 0.0, 0.0), v(d * half, 0.0, -deep), v(d * half, HOUSE_HIGH, -deep), v(d * half, HOUSE_HIGH, 0.0)], v(0.0, 2.0, -1.0), wall, Paint::Plaster);
        // How thick the wall is.
        m.face(&[v(d * DOOR_HALF, 0.0, 0.0), v(d * DOOR_HALF, arch(DOOR_HALF), 0.0), v(d * DOOR_HALF, arch(DOOR_HALF), -THICK), v(d * DOOR_HALF, 0.0, -THICK)], v(d * 9.0, 1.0, 0.0), shade(stone, 0.8), Paint::Plaster);
        // A dark foot, and stone at the corners.
        m.slab(v(d * (DOOR_HALF + 0.24), -0.4, 0.0), v(d * half, 0.72, 0.07), shade(wall, 0.55), Paint::Plaster);
        m.slab(v(d * (half - 0.30), 0.72, 0.0), v(d * half, HOUSE_HIGH - 0.55, 0.12), stone, Paint::Plaster);
        m.slab(v(d * (half - 0.40), 0.72, 0.0), v(d * half, 0.98, 0.17), shade(stone, 0.85), Paint::Plaster);
        // The moulding at the sides of the door, in two steps.
        m.slab(v(d * DOOR_HALF, 0.0, 0.0), v(d * (DOOR_HALF + 0.26), arch(DOOR_HALF), 0.12), stone, Paint::Plaster);
        m.slab(v(d * DOOR_HALF, 0.0, 0.12), v(d * (DOOR_HALF + 0.11), arch(DOOR_HALF), 0.18), shade(stone, 0.9), Paint::Plaster);
    }
    for w in steps.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (ya, yb) = (arch(a), arch(b));
        m.face(&[v(a, ya, 0.0), v(b, yb, 0.0), v(b, HOUSE_HIGH, 0.0), v(a, HOUSE_HIGH, 0.0)], behind, wall, Paint::Plaster);
        m.face(&[v(a, ya, 0.18), v(b, yb, 0.18), v(b, yb, -THICK), v(a, ya, -THICK)], v(0.0, 9.0, 0.0), shade(stone, 0.8), Paint::Plaster);
        // The moulding goes on over the arch.
        for (from, to, z, c) in [(0.0, 0.28, 0.12, stone), (0.0, 0.12, 0.18, shade(stone, 0.9))] {
            let k = 1.0 + 0.26 / DOOR_HALF * (to / 0.28);
            m.face(&[v(a, ya + from, z), v(b, yb + from, z), v(b * k, yb + to, z), v(a * k, ya + to, z)], behind, c, Paint::Plaster);
            m.face(&[v(a * k, ya + to, z), v(b * k, yb + to, z), v(b * k, yb + to, 0.0), v(a * k, ya + to, 0.0)], v(0.0, 0.0, 0.0), shade(c, 0.9), Paint::Plaster);
        }
    }
    // The doorstep, worn in the middle of the street's dirt.
    m.slab(v(-DOOR_HALF - 0.42, -0.4, -THICK), v(DOOR_HALF + 0.42, 0.05, 0.62), shade(stone, 0.72), Paint::Slabs);

    // The cornice, and a small roof on it.
    let top = HOUSE_HIGH;
    for (low, high, out, k) in [(top - 0.55, top - 0.40, 0.18, 0.85), (top - 0.40, top - 0.18, 0.32, 1.0), (top - 0.18, top - 0.06, 0.46, 0.9)] {
        m.slab(v(-half, low, 0.0), v(half, high, out), shade(stone, k), Paint::Plaster);
    }
    let tile = hex("#a4503a");
    let ridge = top + 0.9;
    let eave = [v(-half, top - 0.06, 0.74), v(half, top - 0.06, 0.74), v(half, ridge, -1.6), v(-half, ridge, -1.6)];
    m.face(&eave, v(0.0, 0.0, 0.0), tile, Paint::Tiles);
    m.face(&eave.map(|p| p - Vec3::Y * 0.07), v(0.0, 20.0, 0.0), shade(wood, 0.6), Paint::Plain);
    m.face(&[v(-half, ridge, -1.6), v(half, ridge, -1.6), v(half, top, -deep), v(-half, top, -deep)], v(0.0, 0.0, -1.6), tile, Paint::Tiles);
    // The round ends of the tiles.
    let n = (half * 2.0 / 0.31).round() as i32;
    for i in 0..n {
        let x = -half + (i as f32 + 0.5) * half * 2.0 / n as f32;
        let (y, z, r) = (top - 0.07, 0.76, half / n as f32 * 0.92);
        m.face(&[v(x - r, y - 0.05, z), v(x + r, y - 0.05, z), v(x + r * 0.8, y + 0.07, z), v(x, y + 0.12, z), v(x - r * 0.8, y + 0.07, z)], v(x, y, 0.0), shade(tile, if i % 3 == 1 { 0.66 } else { 0.8 }), Paint::Plaster);
        m.face(&[v(x - r, y - 0.05, z), v(x + r, y - 0.05, z), v(x + r, y - 0.05, z - 0.3), v(x - r, y - 0.05, z - 0.3)], v(x, y + 1.0, z), shade(tile, 0.5), Paint::Plain);
    }
    for d in [-1.0, 1.0] {
        m.face(&[v(d * half, top - 0.1, 0.0), v(d * half, ridge, -1.6), v(d * half, top - 0.1, -deep)], v(0.0, top, -1.0), wall, Paint::Plaster);
    }

    // What the sign hangs from: a beam between two arms.
    let up = SIGN.y + 1.55;
    for d in [-1.0, 1.0] {
        m.rod(v(d * 1.32, up, 0.0), v(d * 1.32, up, SIGN.z + 0.12), 0.05, iron);
        m.rod(v(d * 1.32, up - 0.75, 0.0), v(d * 1.32, up - 0.03, SIGN.z - 0.15), 0.035, iron);
    }
    m.rod(v(-1.45, up, SIGN.z), v(1.45, up, SIGN.z), 0.055, iron);

    // The lamps by the door. Their glass is lit with the rest.
    for d in [-1.0, 1.0] {
        let l = LAMP * v(d, 1.0, 1.0);
        m.rod(v(l.x, l.y + 0.42, 0.0), v(l.x, l.y + 0.42, l.z + 0.02), 0.03, iron);
        m.slab(v(l.x - 0.15, l.y + 0.26, l.z - 0.15), v(l.x + 0.15, l.y + 0.32, l.z + 0.15), iron, Paint::Plain);
        m.slab(v(l.x - 0.09, l.y + 0.32, l.z - 0.09), v(l.x + 0.09, l.y + 0.42, l.z + 0.09), iron, Paint::Plain);
        m.slab(v(l.x - 0.13, l.y - 0.28, l.z - 0.13), v(l.x + 0.13, l.y - 0.22, l.z + 0.13), iron, Paint::Plain);
        m.slab(v(l.x - 0.09, l.y - 0.22, l.z - 0.09), v(l.x + 0.09, l.y + 0.26, l.z + 0.09), hex("#17131c"), Paint::Plain);
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            m.rod(v(l.x + x * 0.115, l.y - 0.24, l.z + z * 0.115), v(l.x + x * 0.125, l.y + 0.27, l.z + z * 0.125), 0.016, iron);
        }
    }

    // The room behind the door.
    let (w, c) = (half - 0.18, hex("#c08c54"));
    let inside = v(0.0, 1.6, -1.8);
    let far = |p: Vec3| p + (p - inside) * 3.0;
    let boards = 7;
    for i in 0..boards {
        let (a, b) = (-w + i as f32 / boards as f32 * w * 2.0, -w + (i + 1) as f32 / boards as f32 * w * 2.0);
        m.face(&[v(a, 0.02, -THICK), v(b, 0.02, -THICK), v(b, 0.02, -BACK), v(a, 0.02, -BACK)], v(0.0, -9.0, 0.0), shade(hex("#7a5236"), [1.0, 0.86, 0.94][i % 3]), Paint::Slabs);
    }
    m.face(&[v(-w, 0.0, -BACK), v(w, 0.0, -BACK), v(w, TALL, -BACK), v(-w, TALL, -BACK)], far(v(0.0, 1.6, -BACK)), c, Paint::Plaster);
    for d in [-1.0, 1.0] {
        m.face(&[v(d * w, 0.0, -THICK), v(d * w, 0.0, -BACK), v(d * w, TALL, -BACK), v(d * w, TALL, -THICK)], far(v(d * w, 1.6, -1.8)), shade(c, 0.9), Paint::Plaster);
        m.face(&[v(d * DOOR_HALF, 0.0, -THICK), v(d * w, 0.0, -THICK), v(d * w, TALL, -THICK), v(d * DOOR_HALF, TALL, -THICK)], v(0.0, 1.0, 9.0), shade(c, 0.8), Paint::Plaster);
        m.slab(v(d * w, 0.0, -BACK), v(d * (w - 0.05), 0.24, -THICK), shade(wood, 0.7), Paint::Plain);
    }
    m.slab(v(-w, 0.0, -BACK), v(w, 0.24, -BACK + 0.05), shade(wood, 0.7), Paint::Plain);
    m.face(&[v(-w, TALL, -THICK), v(w, TALL, -THICK), v(w, TALL, -BACK), v(-w, TALL, -BACK)], v(0.0, 9.0, 0.0), shade(wood, 0.6), Paint::Plain);
    for z in [1.0, 2.1] {
        m.slab(v(-w, TALL - 0.20, -z - 0.09), v(w, TALL, -z + 0.09), shade(wood, 0.8), Paint::Plain);
    }

    // What keeps the light of the street out.
    let to = m.to;
    for (a, b) in [
        (v(-half, 0.0, -deep), v(half, HOUSE_HIGH, -BACK - 0.02)),
        (v(-half, TALL + 0.02, -deep), v(half, HOUSE_HIGH, -0.02)),
        (v(-half, 0.0, -deep), v(-w - 0.02, HOUSE_HIGH, -0.02)),
        (v(w + 0.02, 0.0, -deep), v(half, HOUSE_HIGH, -0.02)),
        (v(-DOOR_HALF, 0.0, -THICK - 0.03), v(DOOR_HALF, DOOR_HIGH + 0.2, -THICK + 0.03)),
    ] {
        g.stop(to.transform_point3(a), to.transform_point3(b));
    }
}

/// The lamps on both sides, above where the door swings.
const LAMP: Vec3 = Vec3::new(1.80, 3.72, 0.42);

// ---------- what changes ----------

/// A flat board of any shape, seen from both sides.
fn board(s: &mut Shape, p: &[(f32, f32)], thick: f32, c: Rgb, paint: Paint) {
    let n = p.len();
    let mid = p.iter().fold(Vec3::ZERO, |a, p| a + v(p.0, p.1, 0.0)) / n as f32;
    let at = |i: usize, z: f32| v(p[i % n].0, p[i % n].1, z * thick * 0.5);
    for z in [-1.0, 1.0] {
        s.poly(&(0..n).map(|i| at(i, z)).collect::<Vec<_>>(), mid, c, paint);
    }
    for i in 0..n {
        s.poly(&[at(i, -1.0), at(i + 1, -1.0), at(i + 1, 1.0), at(i, 1.0)], mid, shade(c, 0.8), paint);
    }
}

/// One half of a wing of the door. The hinge is at x 0, and the wing goes to the right. The upper one follows the arch.
fn wing(upper: bool) -> Mesh {
    let mut s = Shape::default();
    let wide = DOOR_HALF - 0.012;
    let (paint, dark) = (hex("#3f8a80"), hex("#1f423f"));
    let low = if upper { SPLIT + 0.012 } else { 0.06 };
    let top = |x: f32| if upper { arch(x - DOOR_HALF) - 0.02 } else { SPLIT - 0.012 };
    let across = |a: f32, b: f32| (0..=4).map(move |i| a + (b - a) * i as f32 / 4.0);
    // From one height up to the top.
    let up_to = |a: f32, b: f32, low: f32, less: f32| -> Vec<(f32, f32)> { [(a, low), (b, low)].into_iter().chain(across(b, a).map(|x| (x, top(x) - less))).collect() };
    board(&mut s, &up_to(0.0, wide, low, 0.0), 0.05, dark, Paint::Wood);
    board(&mut s, &up_to(0.0, 0.15, low, 0.0), 0.10, paint, Paint::Wood);
    board(&mut s, &up_to(wide - 0.15, wide, low, 0.0), 0.10, paint, Paint::Wood);
    s.block(v(wide * 0.5, low, 0.0), v(wide, 0.17, 0.10), paint, Paint::Wood);
    for x in across(0.0, wide).collect::<Vec<_>>().windows(2) {
        board(&mut s, &[(x[0], top(x[0]) - 0.17), (x[1], top(x[1]) - 0.17), (x[1], top(x[1])), (x[0], top(x[0]))], 0.10, paint, Paint::Wood);
    }
    board(&mut s, &up_to(0.27, wide - 0.27, low + 0.29, 0.29), 0.085, shade(paint, 0.82), Paint::Wood);
    for y in [low + 0.26, top(0.0) - 0.26] {
        s.block(v(0.20, y - 0.035, 0.0), v(0.40, 0.07, 0.13), hex(IRON), Paint::Metal);
    }
    s.block(v(wide - 0.10, if upper { low + 0.12 } else { top(0.0) - 0.30 }, 0.0), v(0.09, 0.16, 0.19), hex("#c0893a"), Paint::Metal);
    s.build()
}

/// A dirty sheet over the sign, until you may know.
fn cover() -> Mesh {
    let mut s = Shape::default();
    let (n, m) = (22, 7);
    let c = hex("#6f665c");
    let p = |i: usize, j: usize| {
        let (a, t) = (i as f32 / n as f32 * PI * 2.0, j as f32 / (m - 1) as f32);
        let round = |x: f32| x.signum() * x.abs().powf(0.6);
        let fold = 1.0 + (a * 7.0 + (a * 2.0).sin()).sin() * 0.075 * t;
        // Narrow where it is tied to the beam.
        let wide = 0.55 + 0.45 * (t * 2.2).min(1.0).powf(0.6);
        let hem = (a * 5.0).sin() * 0.10 * t;
        v(round(a.cos()) * 1.30 * wide * fold, 1.42 - 2.45 * t + hem, round(a.sin()) * 0.42 * wide * fold)
    };
    for j in 0..m - 1 {
        for i in 0..n {
            let q = [p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1)];
            let deep = ((i as f32 + 0.5) / n as f32 * PI * 14.0).sin() * 0.10;
            s.poly(&q, v(0.0, 0.2, 0.0), shade(c, 0.92 + deep), Paint::Cloth);
        }
    }
    s.poly(&(0..n).map(|i| p(i, 0)).collect::<Vec<_>>(), v(0.0, 0.0, 0.0), shade(c, 0.8), Paint::Cloth);
    s.block(v(0.0, 1.34, 0.0), v(1.60, 0.07, 0.52), hex("#a5854f"), Paint::Cloth);
    s.build()
}

/// One kind of door.
struct Kind {
    /// The light that comes out, on the left and on the right.
    light: [Vec3; 2],
    glass: Mesh,
    sign: Mesh,
    inside: Mesh,
    name: String,
    line: String,
    /// The bad part that comes with it, on a red strip under the rest. Empty if there is none.
    cost: String,
    /// The colour of its light, and its sign on a note.
    color: Rgb,
    picture: ffi::RenderTexture2D,
}

impl Kind {
    /// Its sign, printed on a patch of its own colour.
    fn stamp(&self, hud: &Hud, x: f32, y: f32, side: f32, a: f32) {
        hud.print.surface("block", x - side * 0.5, y - side * 0.5, side, side, side * 0.10, shade(self.color, 0.42), a);
        printed(&self.picture, x, y, side, a);
    }
}
/// Something from `portrait`, with a line of ink around it.
fn printed(picture: &ffi::RenderTexture2D, x: f32, y: f32, side: f32, a: f32) {
    let t = picture.texture;
    let s = side * 0.92;
    let d = (side * 0.022).max(1.0);
    let part = (a * 255.0) as u8;
    let (ink, own) = (ffi::Color { r: 0, g: 0, b: 0, a: part }, ffi::Color { r: part, g: part, b: part, a: part });
    unsafe {
        // Its colours are already multiplied by how solid they are.
        ffi::BeginBlendMode(5);
        for (dx, dy, c) in [(d, 0.0, ink), (-d, 0.0, ink), (0.0, d, ink), (0.0, -d, ink), (d, d * 1.6, ink), (0.0, 0.0, own)] {
            let to = ffi::Rectangle { x: x - s * 0.5 + dx, y: y - s * 0.5 + dy, width: s, height: s };
            ffi::DrawTexturePro(t, ffi::Rectangle { x: 0.0, y: 0.0, width: t.width as f32, height: -t.height as f32 }, to, ffi::Vector2 { x: 0.0, y: 0.0 }, 0.0, c);
        }
        ffi::EndBlendMode();
    }
}
impl Drop for Doors {
    fn drop(&mut self) {
        self.skulls.iter().for_each(|s| unsafe { ffi::UnloadRenderTexture(s.1) });
    }
}
impl Drop for Kind {
    fn drop(&mut self) {
        unsafe { ffi::UnloadRenderTexture(self.picture) }
    }
}

pub struct Doors {
    kinds: BTreeMap<String, Kind>,
    wings: [Mesh; 2],
    cover: Mesh,
    /// The small skull and the big one, over a door with somebody behind it, and how they look on paper.
    skulls: [(Mesh, ffi::RenderTexture2D); 2],
    /// Seconds since they opened. Nothing while they are shut.
    open: Option<f32>,
    /// The light of the street at each door of this map.
    lit: Vec<Probe>,
    /// Signs and people that belong to the map, in their light.
    pub stand: Vec<(PropDef, Probe)>,
    /// How much of its note each door shows from far away, 0 to 1.
    far: Vec<f32>,
    /// The door you look at up close, and how much of its note is there.
    near: (usize, f32),
    /// That note just came up, which makes a sound, and whether the door costs you something.
    pub said: Option<bool>,
    /// They were just thrown open, the nearest one this far away.
    pub thrown: Option<f32>,
}

/// The name of a kind in the data files.
fn named(kind: DoorKind) -> String {
    serde_json::to_value(kind).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default()
}

impl Doors {
    pub fn new(files: &Files, raw: &Table) -> Result<Doors, String> {
        let list = raw.get("look").and_then(|l| l.get("doors")?.as_table()).ok_or("look: [doors] is missing")?;
        let mut kinds = BTreeMap::new();
        let program = Program::new(Some(include_str!("shaders/scene.vs")), include_str!("shaders/stamp.fs"));
        for (id, t) in list {
            let word = |k: &str| t.get(k).and_then(|v| v.as_str()).unwrap_or_default().to_string();
            let main = word("light");
            let right = if word("light_right").is_empty() { main.clone() } else { word("light_right") };
            let power = t.get("power").and_then(|v| v.as_float()).unwrap_or(1.0) as f32;
            let of = |c: &str| Vec3::from(hex(c).map(|c| (c as f32 / 255.0).powf(2.2))) * power;
            let mut glass = Shape::default();
            for (d, c) in [(-1.0, &main), (1.0, &right)] {
                glass.block(LAMP * v(d, 1.0, 1.0) - Vec3::Y * 0.2, v(0.185, 0.44, 0.185), hex(c), Paint::Glow);
            }
            let sign = models::thing(files, &format!("sign_{id}"))?;
            kinds.insert(id.clone(), Kind {
                color: hex(&main),
                picture: stamp(&program, &sign),
                light: [of(&main), of(&right)],
                glass: glass.build(),
                sign,
                // Without a name it's only a sign, not a door.
                inside: if word("name").is_empty() { Shape::default().build() } else { models::thing(files, &format!("inside_{id}"))? },
                name: word("name"),
                line: word("line"),
                cost: word("cost"),
            });
        }
        if !kinds.contains_key("onward") {
            return Err("look: [doors.onward] is missing".into());
        }
        let skull = |n: &str| {
            let m = models::thing(files, n)?;
            let p = portrait(&program, &m, Mat4::from_rotation_y(-0.35));
            Ok::<_, String>((m, p))
        };
        let skulls = [skull("mark_small")?, skull("mark_big")?];
        Ok(Doors { kinds, skulls, wings: [wing(false), wing(true)], cover: cover(), open: None, lit: vec![], stand: vec![], far: vec![], near: (0, 0.0), said: None, thrown: None })
    }

    /// Another map, or new light on it.
    pub fn moved(&mut self, sim: &Sim, light: &Light) {
        let exits = sim.map_def().room.iter().flat_map(|r| &r.exit);
        self.lit = exits.map(|x| { let f = x.front(); light.at(f.at + f.out * 1.6 + Vec3::Y * 3.0) }).collect();
        let moves = sim.map_def().prop.iter().filter(|p| matches!(p.model.as_str(), "person" | "sign" | "big_mask"));
        self.stand = moves.map(|p| (p.clone(), light.at(p.at + Mat4::from_rotation_y(p.yaw.to_radians()).transform_vector3(Vec3::Z) * if p.model == "sign" { 0.8 } else { 0.0 } + Vec3::Y * 1.2))).collect();
        self.open = None;
        self.far = vec![0.0; self.lit.len()];
        self.near.1 = 0.0;
    }

    pub fn animate(&mut self, sim: &Sim, dt: f32) {
        let open = sim.run.as_ref().is_some_and(|r| r.phase == Phase::Clear && !r.doors.is_empty());
        // Where nobody fights they were never shut.
        let quiet = sim.map_def().room.as_ref().is_some_and(|r| r.wave.is_empty());
        if open && !quiet && self.open.is_none() {
            let exits = sim.map_def().room.iter().flat_map(|r| &r.exit);
            self.thrown = exits.map(|x| x.front().at.distance(sim.player.pos).max(1.0)).reduce(f32::min);
        }
        self.open = open.then(|| self.open.map_or(if quiet { 9.0 } else { 0.0 }, |t| t + dt));

        let Some(room) = &sim.map_def().room else { return };
        let (eye, look) = (sim.player.eye(&sim.data.movement), sim.player.look());
        let clear = |to: Vec3| sim.solid.ray(eye, (to - eye).normalize_or_zero(), eye.distance(to)).0 > eye.distance(to) - 0.4;
        let ready = self.open.is_some_and(|t| t > 0.7);
        let mut at = None;
        for (i, x) in room.exit.iter().enumerate() {
            let f = x.front();
            // Where you look at its front.
            let (off, along) = ((eye - f.at).dot(f.out), -look.dot(f.out));
            let reach = off / along.max(0.01);
            let hit = eye + look * reach;
            let (side, up) = ((hit - f.at).dot(f.side), hit.y - f.at.y);
            let sign = f.at + f.out * (SIGN.z + 0.6) + Vec3::Y * SIGN.y;
            // At the edge of a distance both notes stay as they are a little longer.
            let small = self.far.get(i).is_some_and(|k| *k > 0.5);
            let hidden = eye.distance(sign) > SEEN - small as u8 as f32 * 1.5 || !clear(sign) || sim.map_def().prop.iter().any(|p| p.model == "sheets" && behind(p.at, p.to, eye, sign));
            // Further away it's smaller, so you don't have to look right at it.
            let more = if self.near == (i, 1.0) { 0.6 } else { 0.0 } + reach * 0.03;
            let aimed = off > 0.0 && along > 0.0 && side.abs() < f.half + more && (-0.5 - more..HOUSE_HIGH + more).contains(&up);
            if ready && aimed && (!hidden || reach < READ && clear(hit + f.out * 0.3)) {
                at = Some(i);
            }
            if let Some(k) = self.far.get_mut(i) {
                *k = (*k + dt * if ready && hidden { 6.0 } else { -6.0 }).clamp(0.0, 1.0);
            }
        }
        match at {
            Some(i) if i == self.near.0 || self.near.1 <= 0.0 => {
                if self.near.1 <= 0.0 && dt > 0.0 {
                    self.said = Some(!self.kind(sim, i).cost.is_empty());
                }
                self.near = (i, (self.near.1 + dt * 8.0).min(1.0));
            }
            _ => self.near.1 = (self.near.1 - dt * 8.0).max(0.0),
        }
    }

    fn kind(&self, sim: &Sim, i: usize) -> &Kind {
        let kind = sim.run.as_ref().and_then(|r| r.doors.get(i).copied()).unwrap_or(DoorKind::Onward);
        self.kinds.get(&named(kind)).unwrap_or(&self.kinds["onward"])
    }

    /// Which skull hangs over this door: 0 is a small boss, 1 a real one. A stall comes before whoever is next.
    fn skull(&self, sim: &Sim, i: usize) -> Option<usize> {
        let r = sim.run.as_ref()?;
        match r.doors.get(i).copied().unwrap_or(DoorKind::Onward) {
            DoorKind::Double | DoorKind::Small => Some(0),
            DoorKind::Shop | DoorKind::Home => None,
            _ => r.boss_next().map(|_| 1),
        }
    }

    /// The light that comes out of them now.
    pub fn ways(&self, sim: &Sim) -> Vec<Way> {
        let (Some(t), Some(room)) = (self.open, &sim.map_def().room) else { return vec![] };
        // It comes on with the upper half, and grows with the lower one.
        // More than there will be, for a moment.
        let on = soft(t / 0.35) * (1.45 + 1.6 * (-(t - 0.35).max(0.0) * 2.4).exp());
        room.exit.iter().enumerate().map(|(i, x)| {
            let (f, k) = (x.front(), self.kind(sim, i));
            let low = SPLIT * (1.0 - soft((t - 0.30) / 0.30));
            Way { at: f.at, out: f.out, left: k.light[0] * on, right: k.light[1] * on, half: DOOR_HALF, low, high: DOOR_HIGH - 0.1, room: f.half - 0.1 }
        }).collect()
    }

    pub fn draw(&self, g: &Gfx, sim: &Sim, eye: Vec3, poster: Option<(&Mesh, &Mesh, Mat4)>) {
        for (p, lit) in self.stand.iter().filter(|p| p.0.model == "sign") {
            if let Some(k) = self.kinds.get(&p.look) {
                g.probe(lit);
                let big = if p.size.x > 0.0 { p.size.x } else { 1.0 };
                g.draw(&k.sign, Mat4::from_scale_rotation_translation(Vec3::splat(big), glam::Quat::from_rotation_y(p.yaw.to_radians()), p.at));
            }
        }
        let (Some(_), Some(room)) = (&sim.run, &sim.map_def().room) else { return };
        for (i, x) in room.exit.iter().enumerate() {
            let f = x.front();
            let to = place(&f);
            g.probe(&self.lit.get(i).copied().unwrap_or_default());
            // The upper half swings open first, then the lower one, and stays.
            let swing = |from: f32| self.open.map_or(0.0, |t| settle((t - from) / 0.6) * 2.44);
            for (k, from) in [(0, 0.26), (1, 0.0)] {
                for d in [-1.0, 1.0] {
                    // Thrown open onto the street, so you see it from the side too. The right wing is the left one in a mirror.
                    let hinge = Mat4::from_translation(v(-DOOR_HALF, 0.0, 0.15)) * Mat4::from_rotation_y(-swing(from));
                    let wing = to * Mat4::from_scale(v(-d, 1.0, 1.0)) * hinge;
                    g.draw(&self.wings[k], wing);
                    // Somebody pasted who comes next on the left one.
                    if let Some((paper, face, on)) = poster.filter(|_| k == 1 && d < 0.0) {
                        let at = wing * Mat4::from_translation(v(DOOR_HALF * 0.50, 1.86, 0.075)) * Mat4::from_rotation_z(0.045) * Mat4::from_scale(Vec3::splat(0.62));
                        g.draw(paper, at);
                        g.draw(face, at * on);
                    }
                }
            }
            let sign = to * Mat4::from_translation(SIGN);
            let up = self.open.map_or(0.0, |t| t / 0.6);
            if up < 1.0 {
                // Somebody on the roof pulls the sheet up.
                let k = up * up;
                g.draw(&self.cover, sign * Mat4::from_translation(v(0.0, 2.6 * k, -1.6 * k * k)) * Mat4::from_scale(v(1.0 - 0.35 * k, 1.0 - 0.55 * k, 1.0 - 0.3 * k)));
            }
            if self.open.is_some() {
                let k = self.kind(sim, i);
                g.draw(&k.sign, sign);
                g.draw(&k.glass, to);
                // Its own sign is one already.
                let small = sim.run.as_ref().and_then(|r| r.doors.get(i)) == Some(&DoorKind::Small);
                if let Some(n) = self.skull(sim, i).filter(|_| !small) {
                    // It comes out of the wall with the doors, a bit too far, and settles.
                    let out = settle((self.open.unwrap_or(0.0) - 0.35) / 0.45);
                    g.draw(&self.skulls[n].0, to * Mat4::from_translation(SKULL[n] + Vec3::Z * (out - 1.0) * 0.9) * Mat4::from_scale(Vec3::splat(out.max(0.01))));
                }
                if (eye - f.at).dot(f.out) > 0.0 {
                    g.draw(&k.inside, to);
                }
            }
        }
    }

    /// Whether you're reading what one of them gives.
    pub fn read(&self) -> bool {
        self.near.1 > 0.0
    }

    /// What the notes say. A small one hangs where a door is that you can't see from here, and it shows through walls.
    /// Look at a door up close and a larger one tells you everything.
    pub fn notes(&self, hud: &Hud, sim: &Sim, view: &View) {
        let (Some(_), Some(r), Some(room)) = (self.open, &sim.run, &sim.map_def().room) else { return };
        if r.waits() {
            return;
        }
        let mut tags = vec![];
        for (i, x) in room.exit.iter().enumerate() {
            let f = x.front();
            // The large note takes its place.
            let large = if self.near.0 == i { self.near.1 } else { 0.0 };
            let a = soft(self.far.get(i).copied().unwrap_or(0.0) - large);
            let kind = r.doors.get(i).copied().unwrap_or(DoorKind::Onward);
            let Some((sx, sy, _)) = view.on_screen(f.at + f.out * SIGN.z + Vec3::Y * SIGN.y).filter(|_| a > 0.0 && kind != DoorKind::Onward) else { continue };
            if sx.abs() < 1.1 && sy.abs() < 1.2 {
                let k = self.kind(sim, i);
                let under = if k.cost.is_empty() { 0.0 } else { hud.width(COSTS, 1) };
                let wide = hud.width(&k.name, 1).max(under).max(hud.px(44.0)) + hud.px(12.0);
                tags.push((hud.w * 0.5 * (1.0 + sx), (hud.h * 0.5 * (1.0 - sy)).max(hud.px(64.0)), wide, i, a));
            }
        }
        // Two next to each other move apart, so you can read both.
        tags.sort_by(|a, b| a.0.total_cmp(&b.0));
        for i in 1..tags.len() {
            let over = tags[i - 1].0 + (tags[i - 1].2 + tags[i].2) * 0.5 + hud.px(6.0) - tags[i].0;
            if over > 0.0 {
                tags[i - 1].0 -= over * 0.5;
                tags[i].0 += over * 0.5;
            }
        }
        for (x, y, wide, i, a) in tags {
            let k = self.kind(sim, i);
            let (side, strip) = (hud.px(44.0), if k.cost.is_empty() { 0.0 } else { hud.px(16.0) });
            let high = hud.px(67.0) + strip;
            turned(x, y, [-1.6, 1.3, -0.9][i % 3], 0.8 + 0.2 * a, || {
                sheet(hud, x - wide * 0.5, y - high * 0.5, wide, high, a);
                if strip > 0.0 {
                    price(hud, x - wide * 0.5, y + high * 0.5 - strip, wide, strip, a);
                    hud.print.write(COSTS, x - hud.width(COSTS, 1) * 0.5, y + high * 0.5 - strip + hud.px(1.0), hud.size(1), Face::Text, PALE, a);
                }
                k.stamp(hud, x, y - high * 0.5 + hud.px(5.0) + side * 0.5, side, a);
                if let Some(n) = self.skull(sim, i).filter(|_| r.doors.get(i) != Some(&DoorKind::Small)) {
                    // Stuck on the corner of the paper.
                    let s = side * [0.52, 0.80][n];
                    printed(&self.skulls[n].1, x + wide * 0.5 - s * 0.12, y - high * 0.5 + s * 0.16, s, a);
                }
                hud.print.write(&k.name, x - hud.width(&k.name, 1) * 0.5, y + high * 0.5 - strip - hud.px(17.0), hud.size(1), Face::Text, INK, a);
            });
        }

        let a = soft(self.near.1);
        if a <= 0.0 {
            return;
        }
        let k = self.kind(sim, self.near.0);
        let d = &sim.data.run;
        let fill = |s: &str| {
            s.replace("{teeth}", &d.teeth.vault.to_string()).replace("{curse}", r.offered_curse.words().1).replace("{act}", &d.act[r.place().act].name)
        };
        let (mut line, cost) = (fill(&k.line), fill(&k.cost));
        let skull = self.skull(sim, self.near.0);
        if let Some(b) = r.boss_next().filter(|_| skull == Some(1)).and_then(|m| sim.data.maps.get(m)?.room.as_ref()?.boss.as_ref()) {
            line = format!("{line}{}behind it: {}", if line.is_empty() { "" } else { ", and " }, b.name);
        }
        let skull = skull.filter(|_| r.doors.get(self.near.0) != Some(&DoorKind::Small));
        let (px, small) = (hud.px(25.0), hud.px(13.5));
        let lines = if line.is_empty() { vec![] } else { wrapped(hud.print, &line, small, hud.px(190.0)) };
        let text = lines.iter().map(|l| hud.print.width(l, small, Face::Text)).fold(hud.print.width(&k.name, px, Face::Title), f32::max);
        let (side, pad) = (hud.px(66.0), hud.px(9.0));
        let most = side + pad * 1.6 + text.max(hud.px(170.0));
        let costs = if cost.is_empty() { vec![] } else { wrapped(hud.print, &format!("{PRICE}: {cost}"), small, most) };
        let under = costs.iter().map(|l| hud.print.width(l, small, Face::Text)).fold(0.0, f32::max);
        let strip = if costs.is_empty() { 0.0 } else { small * 1.12 * costs.len() as f32 + pad * 1.1 };
        let wide = (side + pad * 3.6 + text).max(under + pad * 2.0);
        let top = side + pad * 2.0;
        let high = top + strip;
        let (x, y) = ((hud.w - wide) * 0.5, hud.h * 0.655 + hud.px(9.0) * (1.0 - a));
        turned(hud.w * 0.5, y + high * 0.5, -0.8, 0.94 + 0.06 * a, || {
            sheet(hud, x, y, wide, high, a);
            k.stamp(hud, x + pad + side * 0.5, y + top * 0.5, side, a);
            if strip > 0.0 {
                price(hud, x, y + top, wide, strip, a);
                for (i, l) in costs.iter().enumerate() {
                    hud.print.write(l, x + pad, y + top + pad * 0.5 + small * 1.12 * i as f32, small, Face::Text, PALE, a);
                }
            }
            if let Some(n) = skull {
                let s = side * [0.50, 0.92][n];
                printed(&self.skulls[n].1, x + wide - s * 0.10, y + s * 0.10, s, a);
            }
            let tx = x + pad * 2.2 + side;
            let step = small * 1.12;
            let mut ty = y + (top - px * 1.08 - step * lines.len() as f32) * 0.5;
            hud.print.write(&k.name, tx, ty, px, Face::Title, INK, a);
            ty += px * 1.08;
            for l in &lines {
                hud.print.write(l, tx, ty, small, Face::Text, [74, 50, 44], a);
                ty += step;
            }
        });
    }
}

/// Whether washing on a line hangs between these two places.
fn behind(a: Vec3, b: Vec3, eye: Vec3, at: Vec3) -> bool {
    let (line, look) = ((b - a).xz(), (at - eye).xz());
    let (k, off) = (line.perp_dot(look), (eye - a).xz());
    // How far along the line, and how far along the look.
    let (t, u) = (off.perp_dot(look) / k, off.perp_dot(line) / k);
    k != 0.0 && (0.0..1.0).contains(&t) && (0.0..1.0).contains(&u) && eye.y + (at.y - eye.y) * u < a.y
}

/// What the bad part of a door is called, and its writing on the red strip.
const PRICE: &str = "The price";
const COSTS: &str = "at a price";
const PALE: Rgb = [250, 226, 190];

/// The red strip at the bottom of a note, for what a door costs you.
fn price(hud: &Hud, x: f32, y: f32, w: f32, h: f32, a: f32) {
    hud.print.surface("block", x, y, w, h, hud.px(5.0), [138, 20, 24], a);
}

/// The paper of a note, and its shadow.
fn sheet(hud: &Hud, x: f32, y: f32, w: f32, h: f32, a: f32) {
    hud.print.surface("block", x + hud.px(3.0), y + hud.px(4.0), w, h, hud.px(5.0), INK, 0.6 * a);
    hud.print.surface("sheet", x, y, w, h, hud.px(20.0), [236, 214, 160], a);
}

/// Draws a sign from the front, for the notes.
fn stamp(program: &Program, sign: &Mesh) -> ffi::RenderTexture2D {
    portrait(program, sign, Mat4::from_rotation_x(0.10) * Mat4::from_rotation_y(-0.30))
}
/// The same for somebody's face.
pub fn face(sign: &Mesh) -> ffi::RenderTexture2D {
    let program = Program::new(Some(include_str!("shaders/scene.vs")), include_str!("shaders/stamp.fs"));
    portrait(&program, sign, Mat4::from_rotation_x(0.06) * Mat4::from_rotation_y(PI - 0.30))
}
fn portrait(program: &Program, sign: &Mesh, turn: Mat4) -> ffi::RenderTexture2D {
    let raw = &sign.raw;
    let at = unsafe { std::slice::from_raw_parts(raw.vertices, raw.vertexCount as usize * 3) };
    let colors = unsafe { std::slice::from_raw_parts(raw.colors, raw.vertexCount as usize * 4) };
    // Without its chains, which look like swords in a small picture.
    let chain = hex(CHAIN);
    let all = || at.chunks(3).zip(colors.chunks(4)).filter(|(_, c)| (0..3).any(|i| c[i].abs_diff(chain[i]) > 6)).map(|(p, _)| turn.transform_point3(v(p[0], p[1], p[2])));
    let (low, high) = all().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
    let (mid, half) = ((low + high) * 0.5, (high - low).truncate().max_element() * 0.53);
    let look = Mat4::orthographic_rh_gl(mid.x - half, mid.x + half, mid.y - half, mid.y + half, -9.0, 9.0);
    unsafe {
        let mut t = ffi::LoadRenderTexture(512, 512);
        let mut m = ffi::LoadMaterialDefault();
        m.shader = program.raw;
        ffi::BeginTextureMode(t);
        ffi::ClearBackground(rgba([0; 3], 0.0));
        ffi::rlDrawRenderBatchActive();
        ffi::rlSetMatrixProjection(matrix(look));
        ffi::rlEnableDepthTest();
        program.set("chain", &chain.map(|c| c as f32 / 255.0));
        ffi::DrawMesh(*raw, m, matrix(turn));
        ffi::rlDisableDepthTest();
        ffi::EndTextureMode();
        ffi::GenTextureMipmaps(&mut t.texture);
        ffi::SetTextureFilter(t.texture, 2);
        ffi::SetTextureWrap(t.texture, 1);
        ffi::MemFree(m.maps.cast());
        t
    }
}

fn soft(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Thrown open: fast, a little too far, and still.
fn settle(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.2 * t * t * t + 1.2 * t * t
}
