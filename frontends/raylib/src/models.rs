//! Everything you see is built from code: maps, people, houses, weapons.

use crate::gfx::{Mat4, Mesh, Paint, Rgb, Shape, hex, shade};
use sim::collide::Solid;
use sim::data::PropDef;
use sim::{Rng, Vec3};
use std::collections::BTreeMap;
use std::f32::consts::{PI, TAU};

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

pub struct Palette {
    skin: Rgb,
    cheek: Rgb,
    brow: Rgb,
    nose: Rgb,
    lip: Rgb,
    cloth: [Rgb; 3],
    trim: Rgb,
}

fn palette(i: usize) -> Palette {
    let p = [
        ["#f0dcae", "#d8402f", "#25507c", "#d8402f", "#b3202c", "#b8322e", "#a32a2d", "#c94a34", "#f2b632"],
        ["#e9a62b", "#c2352d", "#1e6b5a", "#e9a62b", "#7c1b3b", "#1f7a68", "#1a6a5c", "#2b8a70", "#f0d9a0"],
        ["#4aa08f", "#e8b33a", "#7a2348", "#d8563a", "#d8402f", "#5b2b6b", "#6b3379", "#4e2560", "#ef8a3c"],
        ["#d9694a", "#f1c94e", "#2b2050", "#f0dcae", "#2b2050", "#d9a03a", "#c78d2f", "#e3b04c", "#c2352d"],
    ][i % 4]
        .map(hex);
    Palette {
        skin: p[0],
        cheek: p[1],
        brow: p[2],
        nose: p[3],
        lip: p[4],
        cloth: [p[5], p[6], p[7]],
        trim: p[8],
    }
}

/// One papangu in four pieces, so it can be posed like a puppet. About 2.2 tall, looking to -z.
pub struct Person {
    pub body: Mesh,
    pub heads: [Mesh; 3],
    pub arm: Mesh,
}

pub const PERSON_HEIGHT: f32 = 2.2;
pub const NECK: Vec3 = Vec3::new(0.0, 1.45, 0.0);
pub const SHOULDER: Vec3 = Vec3::new(0.36, 1.38, 0.0);

impl Person {
    pub fn new(i: usize) -> Person {
        let p = palette(i);
        let mut r = Rng::new(i as u64 + 7);
        let mut s = Shape::default();
        s.lathe(
            Vec3::ZERO,
            &[[0.0, 0.52, 0.46], [0.5, 0.43, 0.36], [1.02, 0.33, 0.27], [1.4, 0.4, 0.27], [1.56, 0.2, 0.17]],
            9,
            &p.cloth,
            0.16,
            &mut r,
        );
        for i in 0..11 {
            let a = |k: f32| (i as f32 + k) / 11.0 * TAU;
            let (a, b, c) = (a(0.0), a(0.5), a(1.0));
            s.tri(
                [
                    v(a.cos() * 0.22, 1.52, a.sin() * 0.2),
                    v(c.cos() * 0.22, 1.52, c.sin() * 0.2),
                    v(b.cos() * 0.58, 1.32 + r.unit() * 0.1, b.sin() * 0.46),
                ],
                v(0.0, 1.2, 0.0),
                if i % 2 == 0 { p.brow } else { p.trim },
                Paint::Plain,
            );
        }
        let mut arm = Shape::default();
        arm.limb(Vec3::ZERO, v(0.26, -0.36, -0.05), 0.13, 0.13, p.cloth[0], Paint::Plain);
        arm.limb(v(0.26, -0.36, -0.05), v(0.16, -0.68, -0.2), 0.14, 0.1, p.cloth[2], Paint::Plain);
        arm.limb(v(0.16, -0.68, -0.2), v(0.16, -0.81, -0.24), 0.085, 0.06, hex("#efe6d2"), Paint::Plain);
        let heads = std::array::from_fn(|kind| {
            let mut h = Shape::default();
            let mut r = Rng::new((i * 3 + kind) as u64 + 90);
            h.lathe(
                v(0.0, 0.0, 0.08),
                &[[0.0, 0.24, 0.2], [0.3, 0.33, 0.26], [0.6, 0.25, 0.22], [0.75, 0.04, 0.04]],
                8,
                &[p.cloth[1]],
                0.08,
                &mut r,
            );
            mask(&mut h, v(0.0, 0.37, -0.06), 0.37, kind, &p, &mut r);
            h.build()
        });
        Person { body: s.build(), heads, arm: arm.build() }
    }
}

/// A papier-mache face. kind: 0 long nose, 1 wide grin, 2 horned.
fn mask(m: &mut Shape, at: Vec3, s: f32, kind: usize, pal: &Palette, r: &mut Rng) {
    const NU: usize = 10;
    const NV: usize = 12;
    let gauss = |u: f32, v: f32, a: f32, b: f32, s: f32, t: f32| {
        (-((u - a) / s).powi(2) - ((v - b) / t).powi(2)).exp()
    };
    let nose = if kind == 0 { 0.85 } else { 0.38 };
    let mut p = vec![];
    for j in 0..=NV {
        for i in 0..=NU {
            let (u, y) = (i as f32 / NU as f32 * 2.0 - 1.0, j as f32 / NV as f32 * 2.0 - 1.0);
            let w = (1.0 - y * y * 0.86).max(0.0).sqrt() * if y < 0.0 { 1.0 + y * 0.22 } else { 1.0 };
            let au = u.abs();
            let mut h = (1.0 - u * u * 0.92).max(0.0) * 0.55 * w;
            h += nose * gauss(u, y, 0.0, if kind == 0 { -0.06 } else { -0.02 }, 0.17, 0.24)
                + 0.2 * gauss(au, y, 0.45, 0.47, 0.3, 0.11)
                + 0.2 * gauss(au, y, 0.55, -0.18, 0.24, 0.22)
                - 0.22 * gauss(au, y, 0.42, 0.24, 0.2, 0.14)
                + 0.16 * gauss(u, y, 0.0, -0.86, 0.3, 0.16)
                - 0.16 * gauss(u, y, 0.0, -0.5, if kind == 1 { 0.6 } else { 0.36 }, 0.11);
            let mut jit = || (r.unit() - 0.5) * 0.035;
            p.push(at + v(u * w * 0.8 + jit(), y * 1.08 + jit(), -h + jit()) * s);
        }
    }
    let ink = hex("#130a14");
    let grin = |u: f32| if kind == 1 { -0.56 + u * u * 0.42 } else { -0.52 + u * u * 0.1 };
    let wide = if kind == 1 { 0.62 } else { 0.36 };
    let k = |i: usize, j: usize| j * (NU + 1) + i;
    let inside = at + v(0.0, 0.0, 1.0);
    for j in 0..NV {
        for i in 0..NU {
            for half in [false, true] {
                let (a, b) = if half { (0.67, 0.33) } else { (0.33, 0.67) };
                let u = (i as f32 + a) / NU as f32 * 2.0 - 1.0;
                let y = (j as f32 + b) / NV as f32 * 2.0 - 1.0;
                let au = u.abs();
                let mut c = pal.skin;
                if au > 0.5 && y < -0.02 && y > -0.38 {
                    c = pal.cheek
                }
                if y > 0.4 && y < 0.55 && au > 0.18 && au < 0.75 || y > 0.72 && (i + j) % 2 == 1 {
                    c = pal.brow
                }
                if au < 0.16 && y < 0.1 && y > -0.26 {
                    c = pal.nose
                }
                if au > 0.24 && au < 0.62 && y > 0.13 && y < 0.36 {
                    c = ink
                }
                let g = (y - grin(u)).abs();
                if au < wide && g < 0.15 {
                    c = pal.lip
                }
                if au < wide - 0.1 && g < 0.075 {
                    c = if kind == 1 && i % 2 == 1 { hex("#f4e7c4") } else { ink }
                }
                let t = if half { [k(i, j), k(i + 1, j + 1), k(i + 1, j)] } else { [k(i, j), k(i, j + 1), k(i + 1, j + 1)] };
                m.tri(t.map(|q| p[q]), inside, c, Paint::Plain);
            }
        }
    }
    if kind == 2 {
        for d in [-1.0, 1.0] {
            let q = |x: f32, y: f32, z: f32| at + v(x * d, y, z) * s;
            m.limb(q(0.42, 0.82, -0.1), q(0.85, 1.3, -0.15), 0.16 * s, 0.1 * s, pal.brow, Paint::Plain);
            m.limb(q(0.85, 1.3, -0.15), q(0.72, 1.75, -0.2), 0.1 * s, 0.015 * s, pal.skin, Paint::Plain);
        }
    }
}

#[derive(Clone)]
pub struct Look {
    pub color: Rgb,
    pub paint: Paint,
}

/// The solid parts of a map as one model.
pub fn level(solid: &Solid, looks: &BTreeMap<String, Look>) -> Mesh {
    let mut s = Shape::default();
    for b in solid.brushes.iter().filter(|b| b.visible) {
        let look = looks.get(&b.look).cloned().unwrap_or(Look { color: hex("#ff00ff"), paint: Paint::Grid });
        for f in 0..b.faces {
            // Nobody sees the underside of the ground.
            if b.planes[f].n.y < -0.9 && b.min.y < 0.1 {
                continue;
            }
            let p = b.polygon(f);
            if let Some(&first) = p.first() {
                s.poly(&p, first - b.planes[f].n * 10.0, look.color, look.paint);
            }
        }
    }
    s.build()
}

/// Houses, the church, bunting and candles.
pub fn props(list: &[PropDef], solid: &Solid) -> Mesh {
    let mut s = Shape::default();
    for (i, p) in list.iter().enumerate() {
        let mut r = Rng::new(i as u64 * 31 + 5);
        match p.model.as_str() {
            "house" => house(&mut s, p, solid, &mut r),
            "church" => church(&mut s, p, solid),
            "bunting" => bunting(&mut s, p.at, p.to),
            "candle" => candle(&mut s, p.at, 1.6, 0.8),
            _ => s.block(p.at, p.size.max(Vec3::ONE), hex("#ff00ff"), Paint::Grid),
        }
    }
    s.build()
}

/// Turns points given as (out of the front wall, up, along the wall) into the world.
struct Front {
    at: Vec3,
    out: Vec3,
    side: Vec3,
    /// Where the street is.
    base: f32,
    half: f32,
    top: f32,
    inside: Vec3,
}

impl Front {
    fn new(p: &PropDef, solid: &Solid) -> Front {
        let (s, c) = p.yaw.to_radians().sin_cos();
        let (out, side) = (v(c, 0.0, -s), v(s, 0.0, c));
        let at = p.at + out * p.size.x * 0.5;
        let above = at + out * 0.8 + Vec3::Y * (p.size.y + 1.0);
        let base = above.y - solid.ray(above, Vec3::NEG_Y, 60.0).0;
        Front { at: at.with_y(0.0), out, side, base, half: p.size.z * 0.5, top: p.at.y + p.size.y, inside: p.at + Vec3::Y }
    }
    fn p(&self, o: f32, y: f32, z: f32) -> Vec3 {
        self.at + self.out * o + self.side * z + Vec3::Y * y
    }
    /// A flat piece on the wall: along from/to, up from/to, and how far it sticks out.
    fn sheet(&self, s: &mut Shape, z0: f32, z1: f32, y0: f32, y1: f32, o: f32, c: Rgb, paint: Paint) {
        let q = [self.p(o, y0, z0), self.p(o, y1, z0), self.p(o, y1, z1), self.p(o, y0, z1)];
        s.poly(&q, self.inside - self.out * 5.0, c, paint);
    }
    /// A piece with thickness.
    fn slab(&self, s: &mut Shape, z0: f32, z1: f32, y0: f32, y1: f32, o: f32, c: Rgb) {
        self.sheet(s, z0, z1, y0, y1, o, c, Paint::Plain);
        let mid = self.p(0.0, (y0 + y1) * 0.5, (z0 + z1) * 0.5);
        for (a, b) in [((z0, y1), (z1, y1)), ((z0, y0), (z1, y0)), ((z0, y0), (z0, y1)), ((z1, y0), (z1, y1))] {
            let q = [self.p(0.0, a.1, a.0), self.p(o, a.1, a.0), self.p(o, b.1, b.0), self.p(0.0, b.1, b.0)];
            s.poly(&q, mid, shade(c, 0.9), Paint::Plain);
        }
    }
}

fn wall_color(look: &str) -> Rgb {
    hex(match look {
        "ochre" => "#e0a13c",
        "blue" => "#6b8fc0",
        "rose" => "#c98aa0",
        "lime" => "#a9b86a",
        "teal" => "#3f8f86",
        "white" => "#e8dcc4",
        _ => "#d3624a",
    })
}

fn house(s: &mut Shape, p: &PropDef, solid: &Solid, r: &mut Rng) {
    let c = wall_color(&p.look);
    let cream = hex("#f0e2bd");
    let f = Front::new(p, solid);
    let (deep, high) = (p.size.x, p.size.y);
    // Walls and roof.
    let k = |o: f32, y: f32, z: f32| f.p(o, p.at.y + y, z);
    let h = f.half;
    for (a, b) in [((0.0, -h), (0.0, h)), ((-deep, -h), (-deep, h)), ((0.0, -h), (-deep, -h)), ((0.0, h), (-deep, h))] {
        s.poly(&[k(a.0, 0.0, a.1), k(a.0, high, a.1), k(b.0, high, b.1), k(b.0, 0.0, b.1)], f.inside, c, Paint::Plain);
    }
    let tile = hex("#a4503a");
    let ridge = 1.3;
    for (a, b) in [(0.25, -deep * 0.5), (-deep - 0.25, -deep * 0.5)] {
        s.poly(&[k(a, high, -h), k(b, high + ridge, -h), k(b, high + ridge, h), k(a, high, h)], f.inside, tile, Paint::Plain);
    }
    for z in [-h, h] {
        s.tri([k(0.0, high, z), k(-deep * 0.5, high + ridge, z), k(-deep, high, z)], f.inside, c, Paint::Plain);
    }
    // Front: a dark foot, a door, windows on every floor, trim.
    let dark = shade(c, 0.5);
    f.slab(s, -h, h, f.base - 2.0, f.base + 0.7, 0.05, dark);
    f.slab(s, -h, h, f.top - 0.5, f.top - 0.05, 0.28, cream);
    f.slab(s, -h, -h + 0.35, f.base, f.top - 0.5, 0.1, cream);
    f.slab(s, h - 0.35, h, f.base, f.top - 0.5, 0.1, cream);
    let bays = ((h * 2.0 - 1.0) / 2.4).floor().max(2.0) as i32;
    let wide = (h * 2.0 - 1.0) / bays as f32;
    let floors = ((f.top - f.base - 0.8) / 3.3).floor().max(1.0) as i32;
    let door = r.next_u32() as i32 % bays;
    for fl in 0..floors {
        let y = f.base + fl as f32 * 3.3;
        if fl > 0 {
            f.slab(s, -h + 0.35, h - 0.35, y - 0.1, y + 0.08, 0.14, cream);
        }
        for b in 0..bays {
            let z = -h + 0.5 + wide * (b as f32 + 0.5);
            if fl == 0 && b == door {
                f.slab(s, z - 0.82, z + 0.82, y - 0.4, y + 2.75, 0.1, cream);
                f.sheet(s, z - 0.62, z + 0.62, y - 0.4, y + 2.4, 0.13, hex("#4b2430"), Paint::Plain);
                f.sheet(s, z - 0.03, z + 0.03, y - 0.4, y + 2.4, 0.14, hex("#1e0f16"), Paint::Plain);
                continue;
            }
            let lit = r.unit() > 0.55;
            let glass = if lit { hex("#ffc460") } else { hex("#2a2036") };
            f.slab(s, z - 0.68, z + 0.68, y + 0.85, y + 2.65, 0.1, cream);
            f.sheet(s, z - 0.5, z + 0.5, y + 1.0, y + 2.45, 0.13, glass, if lit { Paint::Glow } else { Paint::Plain });
            f.sheet(s, z - 0.04, z + 0.04, y + 1.0, y + 2.45, 0.15, hex("#4b2430"), Paint::Plain);
            f.sheet(s, z - 0.5, z + 0.5, y + 1.7, y + 1.77, 0.15, hex("#4b2430"), Paint::Plain);
            let shut = shade(hex(["#25507c", "#1e6b5a", "#7a2348", "#8a4a2a"][r.next_u32() as usize % 4]), 1.0);
            for d in [-1.0, 1.0] {
                f.slab(s, z + d * 0.68, z + d * 1.02, y + 0.9, y + 2.6, 0.17, shut);
            }
            if fl > 0 && r.unit() > 0.6 {
                f.slab(s, z - 0.95, z + 0.95, y + 0.62, y + 0.78, 0.6, cream);
                for q in 0..7 {
                    let z = z - 0.9 + q as f32 * 0.3;
                    s.limb(f.p(0.55, y + 0.78, z), f.p(0.55, y + 1.45, z), 0.025, 0.025, hex("#1e1420"), Paint::Plain);
                }
                f.slab(s, z - 0.95, z + 0.95, y + 1.45, y + 1.52, 0.6, hex("#1e1420"));
            }
        }
    }
}

fn church(s: &mut Shape, p: &PropDef, solid: &Solid) {
    let c = wall_color("white");
    let gold = hex("#e8a93a");
    let f = Front::new(p, solid);
    let h = f.half;
    let k = |o: f32, y: f32, z: f32| f.p(o, y, z);
    let nave = f.top - 5.0;
    let d = p.size.x;
    for (a, b, t) in
        [((0.0, -h), (0.0, h), nave), ((-d, -h), (-d, h), nave), ((0.0, -h), (-d, -h), nave), ((0.0, h), (-d, h), nave)]
    {
        s.poly(&[k(a.0, 0.0, a.1), k(a.0, t, a.1), k(b.0, t, b.1), k(b.0, 0.0, b.1)], f.inside, c, Paint::Plain);
    }
    s.poly(&[k(0.0, nave, -h), k(-d, nave, -h), k(-d, nave, h), k(0.0, nave, h)], f.inside, hex("#a4503a"), Paint::Plain);
    // A curved gable between two towers.
    let steps = 8;
    let curve = |i: usize| {
        let t = i as f32 / steps as f32 * 2.0 - 1.0;
        (t * (h - 3.4), nave + (t * PI * 0.5).cos().powf(0.6) * 3.2)
    };
    for i in 0..steps {
        let (a, b) = (curve(i), curve(i + 1));
        s.poly(&[k(0.02, nave - 0.2, a.0), k(0.02, a.1, a.0), k(0.02, b.1, b.0), k(0.02, nave - 0.2, b.0)], f.inside, c, Paint::Plain);
        s.limb(k(0.1, a.1, a.0), k(0.1, b.1, b.0), 0.18, 0.18, gold, Paint::Plain);
    }
    for z in [-h + 1.7, h - 1.7] {
        let at = k(-1.6, nave, z);
        s.block(at, v(3.3, 3.2, 3.3), c, Paint::Plain);
        s.block(at + Vec3::Y * 3.2, v(3.7, 0.3, 3.7), gold, Paint::Plain);
        s.lathe(at + Vec3::Y * 3.5, &[[0.0, 1.5, 1.5], [0.8, 1.25, 1.25], [1.4, 0.6, 0.6], [2.6, 0.03, 0.03]], 8, &[hex("#3f8f86")], 0.0, &mut Rng::new(1));
        f.sheet(s, z - 0.6, z + 0.6, nave + 0.8, nave + 2.4, 0.1, hex("#2a1a2c"), Paint::Plain);
    }
    let y = f.base;
    f.slab(s, -1.7, 1.7, y - 0.3, y + 4.2, 0.2, gold);
    f.sheet(s, -1.35, 1.35, y - 0.3, y + 3.8, 0.24, hex("#4b2430"), Paint::Plain);
    f.sheet(s, -0.04, 0.04, y - 0.3, y + 3.8, 0.26, hex("#1e0f16"), Paint::Plain);
    for z in [-h + 1.7, h - 1.7] {
        f.slab(s, z - 0.75, z + 0.75, y + 1.4, y + 3.9, 0.14, gold);
        f.sheet(s, z - 0.55, z + 0.55, y + 1.6, y + 3.7, 0.18, hex("#ffc460"), Paint::Glow);
    }
    for z in [-1.0, 0.0, 1.0] {
        f.sheet(s, z * 2.4 - 0.5, z * 2.4 + 0.5, y + 5.2, y + 6.8, 0.1, hex("#ffb050"), Paint::Glow);
    }
    f.slab(s, -h, h, nave - 0.5, nave - 0.1, 0.3, gold);
    f.slab(s, -h, h, y - 2.0, y + 0.7, 0.1, shade(c, 0.55));
}

fn bunting(s: &mut Shape, a: Vec3, b: Vec3) {
    let cols = ["#d8402f", "#f2b632", "#3f8f86", "#f0dcae", "#6b3379", "#6b8fc0"].map(hex);
    let n = 22;
    let p = |i: usize| {
        let t = i as f32 / n as f32;
        a.lerp(b, t) - Vec3::Y * (t * PI).sin() * 0.9
    };
    for i in 0..n {
        let (q, w) = (p(i), p(i + 1));
        s.limb(q, w, 0.012, 0.012, hex("#1e1420"), Paint::Plain);
        let tip = (q + w) * 0.5 - Vec3::Y * 0.42;
        s.tri([q, w, tip], q + v(0.0, 0.0, 9.0), cols[i % cols.len()], Paint::Plain);
    }
}

pub fn candle(s: &mut Shape, at: Vec3, size: f32, level: f32) {
    let q = |y: f32| at + Vec3::Y * y * size;
    let h = 0.05 + level * 0.3;
    s.limb(q(-0.02), q(0.02), 0.1 * size, 0.1 * size, hex("#b9803c"), Paint::Plain);
    s.limb(q(0.02), q(0.02 + h), 0.045 * size, 0.042 * size, hex("#f3e6c4"), Paint::Plain);
    s.limb(q(0.03 + h), q(0.07 + h), 0.008 * size, 0.024 * size, [255, 170, 60], Paint::Glow);
    s.limb(q(0.07 + h), q(0.16 + h), 0.024 * size, 0.002, [255, 236, 150], Paint::Glow);
}

/// The dome around everything.
pub fn sky(top: Rgb, low: Rgb) -> Mesh {
    let mut s = Shape::default();
    let mix = |t: f32| -> Rgb { std::array::from_fn(|i| (low[i] as f32 + (top[i] as f32 - low[i] as f32) * t) as u8) };
    let (rows, cols) = (10, 24);
    let p = |i: usize, j: usize| {
        let (a, e) = (i as f32 / cols as f32 * TAU, (j as f32 / rows as f32 * 1.1 - 0.1) * PI * 0.5);
        v(a.cos() * e.cos(), e.sin(), a.sin() * e.cos()) * 100.0
    };
    for j in 0..rows {
        for i in 0..cols {
            let t = ((j as f32 / rows as f32 * 1.1 - 0.1).max(0.0) * 2.2).min(1.0);
            s.poly(&[p(i, j), p(i, j + 1), p(i + 1, j + 1), p(i + 1, j)], Vec3::ZERO, mix(t), Paint::Sky);
        }
    }
    let mut r = Rng::new(12);
    for _ in 0..90 {
        let (a, e) = (r.range(0.0, TAU), r.range(0.35, 1.4));
        let d = v(a.cos() * e.cos(), e.sin(), a.sin() * e.cos());
        let u = d.cross(Vec3::Y).normalize() * r.range(0.12, 0.3);
        let w = d.cross(u);
        let c = d * 98.0;
        s.poly(&[c - u, c + w, c + u, c - w], Vec3::ZERO, hex("#e9d9b8"), Paint::Sky);
    }
    // A low, heavy moon.
    let d = v(-0.55, 0.42, -0.72).normalize();
    let (u, w) = (d.cross(Vec3::Y).normalize(), d.cross(d.cross(Vec3::Y).normalize()));
    let disc: Vec<Vec3> = (0..14).map(|i| i as f32 / 14.0 * TAU).map(|a| d * 97.0 + (u * a.cos() + w * a.sin()) * 4.6).collect();
    s.poly(&disc, Vec3::ZERO, hex("#e8c98a"), Paint::Sky);
    s.build()
}

/// Your right hand and what it holds. The grip is at the origin and the weapon points to -z.
pub struct Held {
    pub whip: Mesh,
    pub shotgun: Mesh,
    pub pump: Mesh,
}

impl Held {
    pub fn new() -> Held {
        let (glove, sleeve, trim) = (hex("#efe6d2"), hex("#b8322e"), hex("#f2b632"));
        let wood = hex("#6a3b22");
        let steel = hex("#77727f");
        let hand = |s: &mut Shape, grip: Vec3| {
            s.block(grip + v(0.0, -0.055, 0.0), v(0.11, 0.11, 0.12), glove, Paint::Plain);
            for i in 0..4 {
                let z = -0.045 + i as f32 * 0.03;
                s.limb(grip + v(-0.05, 0.02, z), grip + v(0.045, 0.055, z), 0.02, 0.017, shade(glove, 0.94), Paint::Plain);
            }
            s.limb(grip + v(0.01, -0.02, 0.05), grip + v(0.05, -0.1, 0.2), 0.055, 0.07, glove, Paint::Plain);
            s.limb(grip + v(0.045, -0.09, 0.18), grip + v(0.06, -0.12, 0.23), 0.1, 0.1, trim, Paint::Plain);
            s.limb(grip + v(0.055, -0.11, 0.22), grip + v(0.16, -0.3, 0.65), 0.09, 0.14, sleeve, Paint::Plain);
        };
        let mut w = Shape::default();
        hand(&mut w, Vec3::ZERO);
        w.limb(v(0.0, 0.0, 0.16), v(0.0, 0.03, -0.24), 0.026, 0.021, wood, Paint::Plain);
        for z in [0.15, 0.09, -0.09, -0.15, -0.21] {
            w.limb(v(0.0, 0.002 - (z - 0.16) * 0.08, z), v(0.0, 0.004 - (z - 0.16) * 0.08, z - 0.022), 0.033, 0.033, trim, Paint::Plain);
        }
        candle(&mut w, v(0.0, 0.05, -0.15), 0.27, 0.85);
        let mut g = Shape::default();
        hand(&mut g, v(0.0, -0.05, 0.02));
        for d in [-1.0, 1.0] {
            g.limb(v(d * 0.034, 0.045, -0.02), v(d * 0.034, 0.045, -0.72), 0.034, 0.032, steel, Paint::Plain);
            g.limb(v(d * 0.034, 0.045, -0.715), v(d * 0.034, 0.045, -0.735), 0.027, 0.027, hex("#1b151f"), Paint::Plain);
        }
        g.block(v(0.0, -0.01, 0.05), v(0.1, 0.1, 0.2), shade(steel, 0.75), Paint::Plain);
        g.limb(v(0.0, 0.03, 0.14), v(0.0, -0.09, 0.42), 0.045, 0.07, wood, Paint::Plain);
        g.block(v(0.0, 0.08, -0.7), v(0.016, 0.025, 0.02), trim, Paint::Plain);
        candle(&mut g, v(0.0, 0.1, -0.1), 0.27, 0.85);
        let mut p = Shape::default();
        p.limb(v(0.0, 0.0, -0.34), v(0.0, 0.0, -0.54), 0.056, 0.052, wood, Paint::Plain);
        p.block(v(-0.01, -0.09, -0.44), v(0.12, 0.09, 0.12), glove, Paint::Plain);
        p.limb(v(-0.04, -0.07, -0.4), v(-0.2, -0.3, -0.05), 0.06, 0.1, sleeve, Paint::Plain);
        Held { whip: w.build(), shotgun: g.build(), pump: p.build() }
    }
}

/// A blood splat, one metre across, flat on the ground.
pub fn splat(seed: u64) -> Mesh {
    let mut r = Rng::new(seed);
    let mut s = Shape::default();
    let n = 11;
    let edge: Vec<Vec3> = (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * TAU;
            let k = if i % 2 == 0 { r.range(0.36, 0.62) } else { r.range(0.2, 0.36) };
            v(a.cos() * k, 0.0, a.sin() * k)
        })
        .collect();
    let c = hex("#8c1420");
    for i in 0..n {
        s.tri([Vec3::ZERO, edge[i], edge[(i + 1) % n]], -Vec3::Y, c, Paint::Plain);
    }
    for _ in 0..4 {
        let a = r.range(0.0, TAU);
        let at = v(a.cos(), 0.0, a.sin()) * r.range(0.55, 0.9);
        let k = r.range(0.04, 0.11);
        s.poly(&[at + v(-k, 0.0, 0.0), at + v(0.0, 0.0, k), at + v(k, 0.0, 0.0), at + v(0.0, 0.0, -k)], at - Vec3::Y, c, Paint::Plain);
    }
    s.build()
}

/// A round shadow, one metre across.
pub fn blob() -> Mesh {
    let mut s = Shape::default();
    let p: Vec<Vec3> = (0..10).map(|i| i as f32 / 10.0 * TAU).map(|a| v(a.cos() * 0.5, 0.0, a.sin() * 0.5)).collect();
    s.poly(&p, -Vec3::Y, hex("#2a2130"), Paint::Plain);
    s.build()
}

/// Turns something flat on the ground so it lies on a slope.
pub fn lay(at: Vec3, n: Vec3, yaw: f32, size: f32) -> Mat4 {
    let q = glam::Quat::from_rotation_arc(Vec3::Y, n) * glam::Quat::from_rotation_y(yaw);
    Mat4::from_scale_rotation_translation(Vec3::splat(size), q, at)
}
