//! Maps and houses are built here from code. People, weapons and the candle come from data/models,
//! which tools/models/build.py makes with Blender.

pub mod bent;
mod den;

use crate::crowd::{Corner, Many};
use crate::files::Files;
use crate::gfx::{Air, Mat4, Mesh, Paint, Rgb, Shape, hex, shade};
use crate::light::Lamp;
use sim::collide::{Brush, Plane, Solid};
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
    paint([
        ["#f0dcae", "#d8402f", "#25507c", "#d8402f", "#b3202c", "#b8322e", "#a32a2d", "#c94a34", "#f2b632"],
        ["#e9a62b", "#c2352d", "#1e6b5a", "#e9a62b", "#7c1b3b", "#1f7a68", "#1a6a5c", "#2b8a70", "#f0d9a0"],
        ["#4aa08f", "#e8b33a", "#7a2348", "#d8563a", "#d8402f", "#5b2b6b", "#6b3379", "#4e2560", "#ef8a3c"],
        ["#d9694a", "#f1c94e", "#2b2050", "#f0dcae", "#2b2050", "#d9a03a", "#c78d2f", "#e3b04c", "#c2352d"],
        // You, in the sleeves you see on your own arms.
        ["#efe6cf", "#c23a2c", "#2f7f78", "#c98d2c", "#7a1d27", "#96262b", "#d9a03a", "#2f7f78", "#e8b84a"],
    ][i % 5])
}

fn paint(p: [&str; 9]) -> Palette {
    let p = p.map(hex);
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

/// The colours of each mask on your belt: skin, cheek, brow, nose, lip, three cloths and the trim.
fn mask_colours(id: &str) -> Palette {
    paint(match id {
        "buzzard" => ["#c9b08a", "#8a2a2a", "#2a2026", "#8f3a34", "#6a1f22", "#3a3140", "#2c2530", "#5a4a55", "#c98d2c"],
        "eel" => ["#4f7f6a", "#c98d2c", "#24453c", "#4f7f6a", "#7a1d27", "#3c6a5c", "#3f7463", "#24453c", "#d9b44a"],
        "fallen" => ["#d8ccb0", "#b0563c", "#8a7a62", "#d8ccb0", "#8a2f30", "#5a6f8a", "#5a6f8a", "#5a6f8a", "#dba63a"],
        "toothless" => ["#d99a6a", "#b8483a", "#8a5a3a", "#c96a4a", "#a2332e", "#6a3a2a", "#6a3a2a", "#6a3a2a", "#c98d2c"],
        "cheat" => ["#ead9b0", "#c23a2c", "#2b2050", "#ead9b0", "#a32a2d", "#96262b", "#2b2050", "#2f6f68", "#d9a03a"],
        "bride" => ["#efe8dc", "#d98a8a", "#a89a90", "#efe8dc", "#a32a35", "#cfc4b8", "#cfc4b8", "#cfc4b8", "#d9c08a"],
        "butcher" => ["#cf8a80", "#a83a34", "#8a4a44", "#cf8a80", "#7a1d22", "#a32a2d", "#a32a2d", "#a32a2d", "#c98d2c"],
        "beggar" => ["#a5854f", "#8a5a3a", "#6a5030", "#a5854f", "#4a2b1d", "#7a4a3a", "#5a5a4a", "#6a4a35", "#8f7a3f"],
        "penitent" => ["#a89a86", "#7d5a50", "#5e5248", "#9a8470", "#6a332e", "#6a2230", "#4a2a3a", "#3a3140", "#4a4652"],
        "runaway" => ["#b07a45", "#c23a2c", "#5a3018", "#b07a45", "#7a1d27", "#2f7f78", "#c23a2c", "#4e2560", "#e0b040"],
        "lantern" => ["#d9702a", "#b8301e", "#2e1a16", "#e08a34", "#7a1d14", "#a3241a", "#d8541e", "#4a2a1a", "#f0b23c"],
        "strongman" => ["#d08a62", "#c04a34", "#5a2a20", "#c8694a", "#7a1d22", "#8e2e2c", "#6a3a2a", "#8f7566", "#e0b040"],
        _ => return palette(4),
    })
}
/// The mask on your belt, about 0.7 tall around its middle. A mask from a mod may not have a model.
pub fn mask(files: &Files, id: &str) -> Option<Mesh> {
    Some(Model::read(files, &format!("mask_{id}")).ok()?.mesh(&mask_colours(id)))
}

/// The little stage you stand on while the game waits: planks, a curtain, and candles along its foot.
/// You stand on top at the middle, and look to -z.
pub fn stage() -> Mesh {
    let mut s = Shape::default();
    let mut r = Rng::new(9);
    for i in 0..34 {
        let x = -9.0 + i as f32 * 0.55;
        let c = shade(hex("#6d4327"), r.range(0.80, 1.12));
        s.block(v(x, -0.12, 0.0), v(0.53, 0.12 + r.range(0.0, 0.012), 7.0), c, Paint::Wood);
    }
    s.block(v(0.0, -0.2, 0.0), v(24.0, 0.1, 7.0), hex("#1a0d10"), Paint::Plain);
    // Folds, deeper towards the floor.
    let n = 150;
    let p = |i: usize, y: f32| {
        let a = i as f32 / n as f32;
        let fold = (a * 118.0).sin() * 0.16 + (a * 47.0 + 1.0).sin() * 0.10;
        v(-10.0 + 20.0 * a, y, 2.15 + fold * (1.15 - y * 0.12))
    };
    for i in 0..n {
        let deep = (p(i, 0.0).z + p(i + 1, 0.0).z) * 0.5 - 2.15;
        let c = shade(hex("#7c2230"), 0.80 - deep * 1.5);
        for (y0, y1) in [(0.0, 1.6), (1.6, 3.2), (3.2, 5.6)] {
            s.poly(&[p(i, y0), p(i, y1), p(i + 1, y1), p(i + 1, y0)], v(0.0, 1.0, 20.0), c, Paint::Cloth);
        }
        // A border of gold at the bottom.
        let q = |i: usize, y: f32| p(i, y) - Vec3::Z * 0.012;
        s.poly(&[q(i, 0.10), q(i, 0.26), q(i + 1, 0.26), q(i + 1, 0.10)], v(0.0, 1.0, 20.0), shade(hex("#c08a34"), 0.9 - deep), Paint::Cloth);
    }
    for (x, z, size, level) in [(1.10, 1.0, 1.5, 0.7), (1.42, 0.75, 1.1, 0.35), (0.85, 1.25, 1.0, 1.0), (-0.80, 1.1, 1.2, 0.5)] {
        candle(&mut s, v(x, 0.03, z), size, level);
    }
    s.build()
}

/// One papangu in four pieces, so it can be posed like a puppet. About 2.2 tall, looking to -z.
/// The right arm is the left one in a mirror.
pub struct Person {
    pub body: Mesh,
    pub head: Mesh,
    pub arm: Mesh,
    /// The body on its way to sliding, to its knees, and onto its back.
    pub slides: bent::Moves,
    /// The knees come up, and then both feet go out.
    pub tucks: bent::Moves,
    pub kicks: bent::Moves,
    pub kneels: bent::Moves,
    pub lies: bent::Moves,
    /// Handstand: down onto the hands, then over and off them.
    pub hands: bent::Moves,
    pub rolls: bent::Moves,
}
/// The same for everybody else, in several copies.
pub struct Stranger {
    pub body: Many,
    pub head: Many,
    /// The left one and the right one.
    pub arm: Many,
    /// What is in the right hand.
    pub hold: Option<Many>,
    /// The left one and the right one, for those whose robe doesn't hide them.
    pub leg: Option<Many>,
}

pub const PERSON_HEIGHT: f32 = 2.2;
pub const NECK: Vec3 = Vec3::new(0.0, 1.45, 0.0);
/// Where a leg hangs, and how far it is from there to the ground for somebody on stilts.
pub const HIP: Vec3 = Vec3::new(0.11, 0.78, 0.0);
pub const STILT: f32 = 2.6;
pub const SHOULDER: Vec3 = Vec3::new(0.36, 1.38, 0.0);
/// How many sorts of people there are, and in how many colours each.
pub const KINDS: usize = 3;
/// The kinds after those have only one set of colours each, and these come in one piece.
const ALONE: [usize; 6] = [3, 0, 1, 2, 0, 0];
pub const THINGS: [&str; 3] = ["barrel", "drum_cart", "stand_leg"];
pub const COLOURS: usize = 4;

/// Each kind of enemy has its own colours and its own face, so you know who it is from far away.
/// Gives the palette, the kind of person, and how wide they are.
pub fn who(model: &str, id: u32) -> (usize, usize, f32) {
    match model {
        "reveller" => (2, 1, 1.0),
        "latecomer" => (1, 0, 0.82),
        "fire_eater" => (0, 2, 1.15),
        "big_head" => (0, 3, 1.0),
        "huddle" => (0, 4, 1.0),
        "judge" => (0, 5, 1.0),
        "king" => (0, 6, 1.0),
        "gentleman" => (0, 7, 0.92),
        "stilt_walker" => (0, 8, 1.0),
        // The dummies of the grey room are all mixed.
        _ => (id as usize * 7 % COLOURS, id as usize % KINDS, 1.0),
    }
}

/// Everybody, by kind and then by colours. And you.
pub fn people(files: &Files) -> Result<(Vec<Stranger>, Person), String> {
    let mut all = vec![];
    for kind in 0..KINDS {
        let parts = ["body", "head", "arm"].map(|n| Model::read(files, &format!("{n}_{kind}")));
        let [body, head, arm] = parts;
        let (body, head, arm) = (body?, head?, arm?);
        for i in 0..COLOURS {
            let p = palette(i);
            all.push(Stranger { body: body.many(&p), head: head.many(&p), arm: arm.many(&p), hold: None, leg: None });
        }
    }
    for (i, colours) in ALONE.iter().enumerate() {
        let (kind, p) = (KINDS + i, palette(*colours));
        let part = |n: &str| Ok::<_, String>(Model::read(files, &format!("{n}_{kind}"))?.many(&p));
        all.push(Stranger { body: part("body")?, head: part("head")?, arm: part("arm")?, hold: part("hold").ok(), leg: part("leg").ok() });
    }
    let p = palette(COLOURS);
    let mesh = |n: &str| Ok::<_, String>(Model::read(files, n)?.mesh(&p));
    let body = Model::read(files, "body_0")?;
    let moves = |to, steps, winds| bent::Moves::new(&body, &p, to, steps, winds);
    Ok((all, Person {
        body: body.mesh(&p),
        head: mesh("head_0")?,
        arm: mesh("arm_0")?,
        slides: moves(bent::SLIDES, 5, 3),
        tucks: moves(bent::TUCKS, 3, 0),
        kicks: bent::Moves::between(&body, &p, bent::TUCKS, bent::KICKS, 5, 2),
        kneels: moves(bent::KNEELS, 9, 0),
        lies: moves(bent::LIES, 9, 0),
        hands: moves(bent::HANDS, 16, 2),
        rolls: bent::Moves::between(&body, &p, bent::HANDS, bent::TUCKS, 16, 1),
    }))
}

/// What each material in the models looks like.
fn material(name: &str, p: &Palette) -> (Rgb, Paint) {
    let of = |c: &str, paint| (hex(c), paint);
    match name {
        "skin" => (p.skin, Paint::Mask),
        "cheek" => (p.cheek, Paint::Mask),
        "brow" => (p.brow, Paint::Mask),
        "nose" => (p.nose, Paint::Mask),
        "lip" => (p.lip, Paint::Mask),
        "cloth0" => (p.cloth[0], Paint::Cloth),
        "cloth1" => (p.cloth[1], Paint::Cloth),
        "cloth2" => (p.cloth[2], Paint::Cloth),
        "trim" => (p.trim, Paint::Cloth),
        "ink" => of("#0d070e", Paint::Plain),
        "eye" => of("#ffd36a", Paint::Glow),
        "ember" => of("#ff7a30", Paint::Glow),
        "teeth" => of("#e9dcb4", Paint::Plain),
        "white" => of("#ece4d0", Paint::Mask),
        "red" => of("#a8302c", Paint::Cloth),
        "bone" | "tooth" => of("#e2d3ab", Paint::Mask),
        "glove" => of("#d9c8a6", Paint::Cloth),
        "seam" => of("#7d6a4e", Paint::Plain),
        "lace" => of("#ece0c4", Paint::Cloth),
        "trimmed" => of("#c98d2c", Paint::Cloth),
        "sleeve" => of("#96262b", Paint::Cloth),
        "sleeve2" => of("#7a1d27", Paint::Cloth),
        "ribbon" => of("#2f7f78", Paint::Cloth),
        "leather" => of("#4a2b1d", Paint::Cloth),
        "leather2" => of("#7a3a24", Paint::Cloth),
        "rope" => of("#a5854f", Paint::Cloth),
        "wood" => of("#7a4527", Paint::Wood),
        "brass" => of("#c0893a", Paint::Metal),
        "gold" => of("#eeb43c", Paint::Metal),
        "iron" => of("#2b2632", Paint::Metal),
        "horn" => of("#8a6248", Paint::Wood),
        "silver" => of("#b9b8c6", Paint::Metal),
        "silver2" => of("#7c7a8c", Paint::Metal),
        "steel" => of("#5a586a", Paint::Metal),
        "steel2" => of("#37343f", Paint::Metal),
        "bottle" => of("#3f6b4a", Paint::Metal),
        "wax" => of("#eeddb4", Paint::Plain),
        "wax2" => of("#fff0c0", Paint::Plain),
        "shirt" => of("#b3b0a4", Paint::Cloth),
        "trousers" => of("#3f3f4a", Paint::Cloth),
        "bare" => of("#bd9070", Paint::Plain),
        "lips" => of("#a5665a", Paint::Plain),
        "smile" => of("#6a332e", Paint::Plain),
        "veil" => of("#2c1836", Paint::Cloth),
        "hair" => of("#241b1b", Paint::Cloth),
        "robe" => of("#2b2236", Paint::Cloth),
        "robe2" => of("#4a1638", Paint::Cloth),
        "velvet" => of("#7a1a3a", Paint::Cloth),
        "satin" => of("#c9963a", Paint::Cloth),
        "stave" => of("#6a3a20", Paint::Wood),
        "stave2" => of("#8a5230", Paint::Wood),
        "water" => of("#2c5a78", Paint::Metal),
        "leaf" => of("#3a6b3f", Paint::Cloth),
        "leaf2" => of("#24482f", Paint::Cloth),
        "glow" => of("#ffd98a", Paint::Glow),
        _ => of("#ff00ff", Paint::Plain),
    }
}

/// A model from data/models, before it has colours.
pub struct Model {
    materials: Vec<String>,
    /// Three for each triangle: place, direction, how open it is there, and which material.
    corners: Vec<(Vec3, Vec3, f32, usize)>,
    /// Pieces with a name, and the corner each begins with.
    pieces: Vec<(String, usize)>,
}

impl Model {
    pub fn read(files: &Files, name: &str) -> Result<Model, String> {
        let file = format!("models/{name}.obj");
        let bytes = files.read(&file)?;
        let bad = |i: usize| format!("data/{file}, line {}: not understood", i + 1);
        let text = std::str::from_utf8(&bytes).map_err(|_| bad(0))?;
        let (mut place, mut way) = (vec![], vec![]);
        let mut m = Model { materials: vec![], corners: vec![], pieces: vec![] };
        let mut now = 0;
        for (i, l) in text.lines().enumerate() {
            let mut w = l.split_ascii_whitespace();
            match w.next() {
                Some("v") => {
                    let n: Vec<f32> = w.filter_map(|t| t.parse().ok()).collect();
                    if n.len() < 3 {
                        return Err(bad(i));
                    }
                    // The colour of a corner says how open it is. Models from elsewhere don't have one.
                    place.push((v(n[0], n[1], n[2]), n.get(3).copied().unwrap_or(1.0)));
                }
                Some("vn") => {
                    let n: Vec<f32> = w.filter_map(|t| t.parse().ok()).collect();
                    way.push(if n.len() == 3 { v(n[0], n[1], n[2]) } else { return Err(bad(i)) });
                }
                Some("usemtl") => {
                    let name = w.next().unwrap_or_default();
                    now = m.materials.iter().position(|q| q == name).unwrap_or_else(|| {
                        m.materials.push(name.into());
                        m.materials.len() - 1
                    });
                }
                Some("o") => m.pieces.push((w.next().unwrap_or_default().into(), m.corners.len())),
                Some("f") => {
                    let mut face = vec![];
                    for t in w {
                        // place, place/x/direction or place//direction, counted from 1.
                        let nth = |t: Option<&str>| t.and_then(|t| t.parse::<usize>().ok()).and_then(|k| k.checked_sub(1));
                        let p = nth(t.split('/').next()).and_then(|k| place.get(k)).ok_or_else(|| bad(i))?;
                        let n = nth(t.split('/').nth(2)).and_then(|k| way.get(k)).copied();
                        face.push((p.0, n.unwrap_or(Vec3::Y), p.1, now));
                    }
                    for k in 1..face.len().saturating_sub(1) {
                        m.corners.extend([face[0], face[k], face[k + 1]]);
                    }
                }
                _ => {}
            }
        }
        if m.materials.is_empty() {
            m.materials.push(String::new());
        }
        Ok(m)
    }

    fn many(&self, p: &Palette) -> Many {
        let looks: Vec<(Rgb, Paint)> = self.materials.iter().map(|n| material(n, p)).collect();
        let all: Vec<Corner> = self.corners.iter().map(|(at, n, open, m)| Corner { at: *at, n: *n, color: looks[*m].0, worn: 1.0 - open, paint: looks[*m].1 }).collect();
        Many::new(&all)
    }
    fn mesh(&self, p: &Palette) -> Mesh {
        self.some(p, 0, self.corners.len())
    }
    /// The triangles of every piece.
    pub fn surfaces(&self) -> Vec<(String, Vec<[Vec3; 3]>)> {
        self.parts().map(|(n, from, to)| (n.into(), self.corners[from..to].chunks_exact(3).map(|c| [c[0].0, c[1].0, c[2].0]).collect())).collect()
    }
    fn parts(&self) -> impl Iterator<Item = (&str, usize, usize)> {
        let whole = self.pieces.is_empty().then_some(("", 0, self.corners.len()));
        let end = |i: usize| self.pieces.get(i + 1).map_or(self.corners.len(), |p| p.1);
        whole.into_iter().chain(self.pieces.iter().enumerate().map(move |(i, (n, from))| (n.as_str(), *from, end(i))))
    }
    /// All of it as one, with every piece somewhere else.
    pub fn posed(&self, at: impl Fn(&str) -> Mat4) -> Mesh {
        let p = palette(0);
        let looks: Vec<(Rgb, Paint)> = self.materials.iter().map(|n| material(n, &p)).collect();
        let mut s = Shape::default();
        for (name, from, to) in self.parts() {
            let m = at(name);
            for (p, n, open, k) in &self.corners[from..to] {
                s.corner_of_model(m.transform_point3(*p), m.transform_vector3(*n).normalize_or(Vec3::Y), looks[*k].0, *open, looks[*k].1);
            }
        }
        s.build()
    }
    fn some(&self, p: &Palette, from: usize, to: usize) -> Mesh {
        let looks: Vec<(Rgb, Paint)> = self.materials.iter().map(|n| material(n, p)).collect();
        let mut s = Shape::default();
        for (at, n, open, m) in &self.corners[from..to] {
            s.corner_of_model(*at, *n, looks[*m].0, *open, looks[*m].1);
        }
        s.build()
    }
}

/// One model, or a whole person ("person_1"), with its lowest and highest corner. For looking at it up close.
pub fn portrait(files: &Files, name: &str, colours: usize) -> Result<(Vec<(Mesh, Mat4)>, Vec3, Vec3), String> {
    let one = Mat4::IDENTITY;
    let parts: Vec<(String, Mat4)> = match name.strip_prefix("person_") {
        Some(k) => vec![
            (format!("body_{k}"), one),
            (format!("head_{k}"), Mat4::from_translation(NECK)),
            (format!("arm_{k}"), Mat4::from_translation(SHOULDER)),
            (format!("arm_{k}"), Mat4::from_scale(v(-1.0, 1.0, 1.0)) * Mat4::from_translation(SHOULDER)),
        ],
        None if name == "shotgun" => vec![(name.into(), one), ("pump".into(), one)],
        None => vec![(name.into(), one)],
    };
    let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
    let mut out = vec![];
    for (n, at) in parts {
        let m = Model::read(files, &n)?;
        for c in &m.corners {
            let p = at.transform_point3(c.0);
            (low, high) = (low.min(p), high.max(p));
        }
        out.push((m.mesh(&palette(colours)), at));
    }
    Ok((out, low, high))
}

/// A model that always has the same colours.
pub fn thing(files: &Files, name: &str) -> Result<Mesh, String> {
    Ok(Model::read(files, name)?.mesh(&palette(0)))
}

/// The same in several copies, for the crowd.
pub fn copies(files: &Files, name: &str) -> Result<Many, String> {
    Ok(Model::read(files, name)?.many(&palette(0)))
}

/// The same in its pieces, so that some can be left out.
pub fn pieces(files: &Files, name: &str) -> Result<Vec<(String, Mesh)>, String> {
    let m = Model::read(files, name)?;
    Ok(m.parts().map(|(n, from, to)| (n.into(), m.some(&palette(0), from, to))).collect())
}

#[derive(Clone)]
pub struct Look {
    pub color: Rgb,
    pub paint: Paint,
    /// Colour of the edge along the top, so you can see where things end.
    pub trim: Option<Rgb>,
}

const TRIM: f32 = 0.2;

/// Cuts a flat shape along a plane: what is in front, and what is behind.
fn cut(p: &[Vec3], n: Vec3, d: f32) -> (Vec<Vec3>, Vec<Vec3>) {
    let (mut front, mut back) = (vec![], vec![]);
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        let (x, y) = (a.dot(n) - d, b.dot(n) - d);
        if x >= 0.0 {
            front.push(a);
        }
        if x <= 0.0 {
            back.push(a);
        }
        if x * y < 0.0 {
            let m = a.lerp(b, x / (x - y));
            front.push(m);
            back.push(m);
        }
    }
    (front, back)
}

/// The solid parts of a map.
pub fn level<'a>(s: &mut Shape, brushes: impl Iterator<Item = &'a Brush>, looks: &BTreeMap<String, Look>) {
    for b in brushes.filter(|b| b.visible) {
        let look = looks.get(&b.look).cloned().unwrap_or(Look { color: hex("#ff00ff"), paint: Paint::Plain, trim: None });
        for f in 0..b.faces {
            let n = b.planes[f].n;
            // Nobody sees the underside of the ground.
            if n.y < -0.9 && b.min.y < 0.1 {
                continue;
            }
            let mut p = b.polygon(f);
            let Some(&first) = p.first() else { continue };
            let inside = first - n * 10.0;
            if let Some(c) = look.trim {
                // A strip along every edge of the top, and at the top of the sides.
                let mut strips = vec![];
                if n.y > 0.5 {
                    let whole = p.clone();
                    let mid = whole.iter().sum::<Vec3>() / whole.len() as f32;
                    for i in 0..whole.len() {
                        let (a, b) = (whole[i], whole[(i + 1) % whole.len()]);
                        let mut out = (b - a).cross(n).normalize_or_zero();
                        if out.dot(mid - a) > 0.0 {
                            out = -out;
                        }
                        let (strip, rest) = cut(&p, out, a.dot(out) - TRIM);
                        strips.push(strip);
                        p = rest;
                    }
                } else if n.y.abs() < 0.1 && b.planes.iter().take(b.faces).any(|q| q.n.y > 0.999) {
                    let (strip, rest) = cut(&p, Vec3::Y, b.max.y - TRIM);
                    strips.push(strip);
                    p = rest;
                }
                for q in strips.iter().filter(|q| q.len() > 2) {
                    s.poly(q, inside, c, Paint::Plaster);
                }
            }
            s.poly(&p, inside, look.color, look.paint);
        }
    }
}

/// What gives light and what stops it, collected while things are built.
#[derive(Default)]
pub struct Glow {
    pub lamps: Vec<Lamp>,
    pub stops: Vec<Brush>,
}

impl Glow {
    pub fn lamp(&mut self, at: Vec3, c: Rgb, power: f32, reach: f32) {
        let c = c.map(|c| (c as f32 / 255.0).powf(2.2) * power);
        self.lamps.push(Lamp { at, color: Vec3::from(c), reach });
    }
    pub fn stop(&mut self, low: Vec3, high: Vec3) {
        let (low, high) = (low.min(high), low.max(high));
        let planes = [Vec3::X, Vec3::Y, Vec3::Z].into_iter().flat_map(|n| [Plane { n, d: high.dot(n) }, Plane { n: -n, d: -low.dot(n) }]);
        self.stops.extend(Brush::new(planes.collect(), "", ""));
    }
}

const FLAME: Rgb = [255, 176, 84];

/// Houses, the church, lamps, bunting and candles.
pub fn props(s: &mut Shape, list: &[PropDef], solid: &Solid) -> Glow {
    let mut g = Glow::default();
    for (i, p) in list.iter().enumerate() {
        let mut r = Rng::new(i as u64 * 31 + 5);
        match p.model.as_str() {
            "house" => house(s, &mut g, p, solid, &mut r, true),
            // Only the front. The wall itself is part of the map, so you can stand on it.
            "row" => house(s, &mut g, p, solid, &mut r, false),
            "sheets" => sheets(s, p.at, p.to, &mut r),
            "church" => church(s, &mut g, p, solid),
            "bunting" => bunting(s, &mut g, p.at, p.to, p.look == "lights"),
            "lamp" => lamp(s, &mut g, p.at, p.yaw),
            "water" => {
                let (a, h) = (p.at + Vec3::Y * p.size.y, p.size * 0.5);
                // In pieces, so the light on it isn't the same everywhere.
                let n = 12;
                for i in 0..n * n {
                    let (x, z) = ((i % n) as f32 / n as f32 * 2.0 - 1.0, (i / n) as f32 / n as f32 * 2.0 - 1.0);
                    let w = 2.0 / n as f32;
                    let q = [(x, z), (x + w, z), (x + w, z + w), (x, z + w)].map(|(x, z)| a + v(x * h.x, 0.0, z * h.z));
                    s.poly(&q, a - Vec3::Y * 5.0, hex("#23405a"), Paint::Metal);
                }
            }
            "boat" => boat(s, p),
            "cane" => cane(s, p, &mut r),
            "stall" => stall(s, &mut g, p),
            "bell" => bell(s, p.at),
            "forge" => forge(s, &mut g, p),
            "fire" => fire(s, &mut g, p.at, &mut r),
            "table" => table(s, &mut g, p),
            "barrel" => barrel(s, p.at, p.size.y.max(0.9)),
            "cart" => cart(s, p, &mut r),
            // These move, so view.rs and doors.rs draw them.
            "person" | "sign" | "big_mask" => {}
            "curtains" => curtains(s, &mut g, p),
            "crypt" => crypt(s, &mut g, p, &mut r),
            "cross" => cross(s, p, &mut r),
            "fence" => fence(s, p.at, p.to, &mut r),
            "chandelier" => chandelier(s, &mut g, p),
            // Outside the walls, built by `land`.
            m if m.starts_with("far_") => {}
            "church_front" => church_front(s, &mut g, p),
            "candle" => {
                candle(s, p.at, 1.6, 0.8);
                g.lamp(p.at + Vec3::Y * 0.8, FLAME, 1.6, 6.0);
            }
            _ if den::thing(s, &mut g, p, &mut r) => {}
            _ => s.block(p.at, p.size.max(Vec3::ONE), hex("#ff00ff"), Paint::Plain),
        }
    }
    g
}

/// Heavy cloth in folds on a wall, open in the middle a little, with a board of gold above and three lamps that hang in front.
fn curtains(s: &mut Shape, g: &mut Glow, p: &PropDef) {
    let k = turned(p);
    let (w, h, d) = (p.size.x, p.size.y, p.size.z);
    let (red, dark, gold) = (hex("#b8322f"), hex("#6d1a2a"), hex("#d79a35"));
    let n = (w / 0.30) as usize;
    let at = |i: usize, y: f32| {
        let x = (i as f32 / n as f32 - 0.5) * w;
        // Pulled to the sides, further down more than further up.
        let part = (0.5 - y / h).max(0.0) * 0.9 * x.signum() * (1.0 - x.abs() / w * 2.0);
        k(x + part, y, d * (0.45 + if i % 2 == 0 { 0.30 } else { -0.10 }))
    };
    for i in 0..n {
        for j in 0..3 {
            let (a, b) = (h * j as f32 / 3.0, h * (j + 1) as f32 / 3.0);
            let c = if (i / 2) % 7 == 3 { dark } else { red };
            s.poly(&[at(i, a), at(i + 1, a), at(i + 1, b), at(i, b)], k(0.0, h * 0.5, -3.0), shade(c, if i % 2 == 0 { 1.0 } else { 0.72 }), Paint::Cloth);
        }
    }
    // Swags along the top, three of them, and the board they hang from.
    for i in 0..3 {
        let mid = (i as f32 - 1.0) * w / 3.0;
        for j in 0..10 {
            let q = |j: usize| (mid + (j as f32 / 10.0 - 0.5) * w / 3.0, 0.55 + 0.75 * (j as f32 / 10.0 * PI).sin());
            let ((x0, l0), (x1, l1)) = (q(j), q(j + 1));
            s.poly(&[k(x0, h - l0, d * 0.95), k(x1, h - l1, d * 0.95), k(x1, h, d * 0.8), k(x0, h, d * 0.8)], k(0.0, h, -3.0), if j % 2 == 0 { dark } else { shade(red, 0.85) }, Paint::Cloth);
            s.poly(&[k(x0, h - l0 - 0.14, d * 0.98), k(x1, h - l1 - 0.14, d * 0.98), k(x1, h - l1, d * 0.98), k(x0, h - l0, d * 0.98)], k(0.0, h, -3.0), gold, Paint::Cloth);
        }
    }
    slab(s, &k, [0.0, h - 0.12, d * 0.5], [w + 0.4, 0.42, d * 1.3], gold, Paint::Wood);
    for i in 0..3 {
        let x = (i as f32 - 1.0) * w * 0.303;
        let top = k(x, h, 1.9);
        s.tube::<4>(k(x, h + 0.1, 0.2), top, 0.05, 0.04, hex("#2b2436"), Paint::Metal);
        s.lathe(top - Vec3::Y * 0.55, &[[0.0, 0.42, 0.42], [0.10, 0.34, 0.34], [0.32, 0.14, 0.14], [0.55, 0.03, 0.03]], 10, &[hex("#2f7f78"), hex("#25645f")], 0.0, &mut Rng::new(i as u64));
        s.block(top - Vec3::Y * 0.68, v(0.22, 0.20, 0.22), FLAME, Paint::Glow);
        g.lamp(top - Vec3::Y * 0.9, FLAME, 4.6, 9.0);
    }
}

/// A small stone house for the dead, with a door that nobody closed well.
fn crypt(s: &mut Shape, g: &mut Glow, p: &PropDef, r: &mut Rng) {
    let k = turned(p);
    let (w, h, d) = (p.size.x, p.size.y, p.size.z);
    let wall = hex(match p.look.as_str() { "rose" => "#a8807a", "blue" => "#7f93a8", _ => "#b9b2a2" });
    let stone = shade(wall, 0.72);
    let high = h - 0.75;
    slab(s, &k, [0.0, -0.3, 0.0], [w * 0.92, high + 0.3, d * 0.92], wall, Paint::Plaster);
    // Steps at the bottom, a ledge at the top, and a pillar at every corner.
    slab(s, &k, [0.0, -0.3, 0.0], [w, 0.3 + (h - 2.6).max(0.2) * 0.35, d], stone, Paint::Plaster);
    slab(s, &k, [0.0, high, 0.0], [w * 1.04, 0.20, d * 1.04], stone, Paint::Plaster);
    for x in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            slab(s, &k, [x * w * 0.45, 0.0, z * d * 0.45], [0.28, high, 0.28], shade(wall, 0.88), Paint::Plaster);
        }
    }
    // A roof with two slopes, and a cross.
    let top = [k(0.0, h, -d * 0.52), k(0.0, h, d * 0.52)];
    let mid = k(0.0, high, 0.0);
    for x in [-1.0, 1.0] {
        let e = [k(x * w * 0.52, high + 0.2, -d * 0.52), k(x * w * 0.52, high + 0.2, d * 0.52)];
        s.poly(&[e[0], e[1], top[1], top[0]], mid, shade(stone, 0.85), Paint::Plaster);
    }
    for (z, t) in [(-1.0, top[0]), (1.0, top[1])] {
        s.poly(&[k(-w * 0.52, high + 0.2, z * d * 0.52), k(w * 0.52, high + 0.2, z * d * 0.52), t], mid, wall, Paint::Plaster);
    }
    // The door is downhill, so you see it when you look back up: dark, with a light somewhere inside.
    let door = 1.75f32.min(high - 0.3);
    let from = high - door - 0.25;
    for z in [-1.0, 1.0] {
        slab(s, &k, [0.0, from, z * d * 0.462], [0.95, door, 0.02], hex("#120b14"), Paint::Plain);
        for i in 0..6 {
            slab(s, &k, [-0.40 + i as f32 * 0.16, from, z * d * 0.475], [0.035, door, 0.035], hex("#2b2436"), Paint::Metal);
        }
        for y in [0.15, 0.9] {
            slab(s, &k, [0.0, from + y, z * d * 0.478], [0.95, 0.05, 0.03], hex("#2b2436"), Paint::Metal);
        }
        slab(s, &k, [0.0, from + door, z * d * 0.47], [1.20, 0.14, 0.10], stone, Paint::Plaster);
        if r.unit() < 0.7 {
            candle(s, k(0.52 * if r.unit() < 0.5 { 1.0 } else { -1.0 }, from.max(0.05), z * d * 0.50 + z * 0.12), 1.2, r.range(0.3, 0.9));
            g.lamp(k(0.0, from + 0.5, z * (d * 0.5 + 0.4)), FLAME, 1.6, 5.0);
        }
    }
    let at = p.at + Vec3::Y * h;
    s.block(at, v(0.10, 0.62, 0.10), stone, Paint::Plaster);
    s.block(at + Vec3::Y * 0.36, v(0.42, 0.10, 0.10), stone, Paint::Plaster);
}

/// On a grave. Some lean, and somebody hung flowers of paper on most of them.
fn cross(s: &mut Shape, p: &PropDef, r: &mut Rng) {
    let c = shade(hex("#9a968c"), r.range(0.75, 1.1));
    let lean = v(r.range(-0.12, 0.12), 0.0, r.range(-0.06, 0.06));
    let (w, h) = (p.size.x, p.size.y);
    let top = p.at + Vec3::Y * h + lean * h;
    let arm = p.at.lerp(top, 0.68);
    s.tube::<4>(p.at - Vec3::Y * 0.1, top, 0.11, 0.085, c, Paint::Plaster);
    s.tube::<4>(arm - Vec3::X * w * 0.5, arm + Vec3::X * w * 0.5, 0.085, 0.085, c, Paint::Plaster);
    if r.unit() < 0.65 {
        let col = [hex("#c8372e"), hex("#e0b040"), hex("#2f7f78"), hex("#d7c3a0")];
        for i in 0..14 {
            let a = i as f32 / 14.0 * TAU;
            let q = arm + v(a.cos() * 0.27, a.sin() * 0.27, -0.12);
            s.block(q - Vec3::Y * 0.05, v(0.11, 0.10, 0.07), col[(i * 5 + (w * 10.0) as usize) % 4], Paint::Cloth);
        }
    }
    if r.unit() < 0.6 {
        candle(s, p.at + v(r.range(-0.6, 0.6), 0.0, -0.4 - r.unit()), 1.0, r.range(0.1, 0.9));
    }
}

/// Iron bars with points, between posts of stone.
fn fence(s: &mut Shape, from: Vec3, to: Vec3, r: &mut Rng) {
    let long = flat_len(to - from);
    let n = (long / 3.4).round().max(1.0) as usize;
    let iron = hex("#2b2436");
    for i in 0..=n {
        let at = from.lerp(to, i as f32 / n as f32);
        s.block(at - Vec3::Y * 0.4, v(0.42, 2.85, 0.42), shade(hex("#8d8778"), r.range(0.8, 1.05)), Paint::Plaster);
        s.block(at + Vec3::Y * 2.45, v(0.56, 0.14, 0.56), hex("#6d675c"), Paint::Plaster);
        s.lathe(at + Vec3::Y * 2.59, &[[0.0, 0.16, 0.16], [0.16, 0.20, 0.20], [0.34, 0.10, 0.10], [0.40, 0.0, 0.0]], 6, &[hex("#7d7668")], 0.0, r);
        if i == n {
            break;
        }
        let next = from.lerp(to, (i + 1) as f32 / n as f32);
        for y in [0.35, 1.75] {
            s.tube::<4>(at + Vec3::Y * y, next + Vec3::Y * y, 0.03, 0.03, iron, Paint::Metal);
        }
        let bars = (long / n as f32 / 0.34) as usize;
        for j in 1..bars {
            let q = at.lerp(next, j as f32 / bars as f32);
            // A few are bent, where something went through.
            let bent = if r.unit() < 0.06 { v(r.range(-0.2, 0.2), 0.0, r.range(-0.2, 0.2)) } else { Vec3::ZERO };
            s.tube::<4>(q, q + Vec3::Y * 1.95 + bent, 0.022, 0.022, iron, Paint::Metal);
            s.tube::<4>(q + Vec3::Y * 1.95 + bent, q + Vec3::Y * 2.18 + bent, 0.045, 0.004, iron, Paint::Metal);
        }
    }
}
fn flat_len(d: Vec3) -> f32 {
    d.with_y(0.0).length()
}

/// Two rings of candles, big enough to stand on. `at` is the top of the lower one, and it hangs from `size.y` above.
fn chandelier(s: &mut Shape, g: &mut Glow, p: &PropDef) {
    let (gold, iron) = (hex("#b98a35"), hex("#2b2436"));
    let ring = |s: &mut Shape, y: f32, r: f32, n: usize, thick: f32| {
        let q = |i: usize| { let a = i as f32 / n as f32 * TAU; p.at + v(a.cos() * r, y, a.sin() * r) };
        for i in 0..n {
            s.tube::<5>(q(i), q(i + 1), thick, thick, gold, Paint::Metal);
        }
    };
    let r = p.size.x * 0.5;
    ring(s, -0.15, r - 0.1, 16, 0.12);
    ring(s, -0.15, r * 0.55, 12, 0.08);
    ring(s, 1.5, r * 0.42, 10, 0.08);
    for i in 0..8 {
        let a = i as f32 / 8.0 * TAU + 0.2;
        let o = v(a.cos(), 0.0, a.sin());
        s.tube::<4>(p.at - Vec3::Y * 0.15, p.at + o * r - Vec3::Y * 0.15, 0.06, 0.06, gold, Paint::Metal);
        s.tube::<4>(p.at + o * (r - 0.1), p.at + o * r * 0.42 + Vec3::Y * 1.5, 0.025, 0.025, iron, Paint::Metal);
        // Drops of glass, those that are left.
        if i % 3 != 1 {
            s.lathe(p.at + o * (r - 0.1) - Vec3::Y * 0.75, &[[0.0, 0.0, 0.0], [0.16, 0.09, 0.09], [0.42, 0.02, 0.02]], 5, &[hex("#a9c4d0"), hex("#7f9db0")], 0.0, &mut Rng::new(i));
        }
        candle(s, p.at + o * (r - 0.1), 1.5, 0.35 + 0.09 * (i * 3 % 7) as f32);
        if i % 2 == 0 {
            candle(s, p.at + o * r * 0.42 + Vec3::Y * 1.58, 1.3, 0.3 + 0.1 * (i % 5) as f32);
        }
    }
    for i in 0..4 {
        let a = i as f32 / 4.0 * TAU;
        s.tube::<4>(p.at + v(a.cos(), 0.0, a.sin()) * r * 0.42 + Vec3::Y * 1.5, p.at + Vec3::Y * 2.9, 0.025, 0.025, iron, Paint::Metal);
    }
    s.tube::<5>(p.at + Vec3::Y * 2.9, p.at + Vec3::Y * p.size.y, 0.05, 0.05, iron, Paint::Metal);
    for k in [v(0.0, 1.2, 0.0), v(0.0, -1.0, 0.0)] {
        g.lamp(p.at + k, FLAME, 9.0, 17.0);
    }
}

/// An iron post with a lantern on an arm.
fn lamp(s: &mut Shape, g: &mut Glow, at: Vec3, yaw: f32) {
    let iron = hex("#2b2436");
    let (sin, cos) = yaw.to_radians().sin_cos();
    let out = v(cos, 0.0, -sin);
    s.tube::<8>(at, at + Vec3::Y * 0.35, 0.17, 0.13, iron, Paint::Plain);
    s.tube::<6>(at + Vec3::Y * 0.35, at + Vec3::Y * 3.7, 0.065, 0.05, iron, Paint::Plain);
    let arm = at + Vec3::Y * 3.55;
    s.limb(arm, arm + out * 0.75 + Vec3::Y * 0.22, 0.035, 0.03, iron, Paint::Plain);
    let hang = arm + out * 0.7 - Vec3::Y * 0.12;
    s.lathe(hang, &[[0.10, 0.20, 0.20], [0.20, 0.13, 0.13], [0.32, 0.02, 0.02]], 6, &[iron], 0.0, &mut Rng::new(1));
    s.block(hang - Vec3::Y * 0.32, v(0.24, 0.42, 0.24), hex("#ffcf7a"), Paint::Glow);
    s.block(hang - Vec3::Y * 0.38, v(0.30, 0.06, 0.30), iron, Paint::Plain);
    for (x, z) in [(-0.13, -0.13), (0.13, -0.13), (-0.13, 0.13), (0.13, 0.13)] {
        s.block(hang + v(x, -0.32, z), v(0.035, 0.42, 0.035), iron, Paint::Plain);
    }
    g.lamp(hang - Vec3::Y * 0.1, FLAME, 6.0, 13.0);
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

fn house(s: &mut Shape, g: &mut Glow, p: &PropDef, solid: &Solid, r: &mut Rng, whole: bool) {
    let c = wall_color(&p.look);
    let cream = hex("#f0e2bd");
    let f = Front::new(p, solid);
    let (deep, high) = (p.size.x, p.size.y);
    // Walls and roof.
    let h = f.half;
    if whole {
        let k = |o: f32, y: f32, z: f32| f.p(o, p.at.y + y, z);
        for (a, b) in [((0.0, -h), (0.0, h)), ((-deep, -h), (-deep, h)), ((0.0, -h), (-deep, -h)), ((0.0, h), (-deep, h))] {
            s.poly(&[k(a.0, 0.0, a.1), k(a.0, high, a.1), k(b.0, high, b.1), k(b.0, 0.0, b.1)], f.inside, c, Paint::Plaster);
        }
        g.stop(k(0.0, 0.0, -h), k(-deep, high, h));
        let tile = hex("#a4503a");
        let ridge = 1.3;
        for (a, b) in [(0.25, -deep * 0.5), (-deep - 0.25, -deep * 0.5)] {
            s.poly(&[k(a, high, -h), k(b, high + ridge, -h), k(b, high + ridge, h), k(a, high, h)], f.inside, tile, Paint::Tiles);
        }
        for z in [-h, h] {
            s.tri([k(0.0, high, z), k(-deep * 0.5, high + ridge, z), k(-deep, high, z)], f.inside, c, Paint::Plaster);
        }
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
            if lit {
                g.lamp(f.p(0.75, y + 1.7, z), FLAME, 1.5, 6.5);
            }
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

fn church(s: &mut Shape, g: &mut Glow, p: &PropDef, solid: &Solid) {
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
        s.poly(&[k(a.0, 0.0, a.1), k(a.0, t, a.1), k(b.0, t, b.1), k(b.0, 0.0, b.1)], f.inside, c, Paint::Plaster);
    }
    g.stop(k(0.0, 0.0, -h), k(-d, nave, h));
    s.poly(&[k(0.0, nave, -h), k(-d, nave, -h), k(-d, nave, h), k(0.0, nave, h)], f.inside, hex("#a4503a"), Paint::Tiles);
    // A curved gable between two towers.
    let steps = 8;
    let curve = |i: usize| {
        let t = i as f32 / steps as f32 * 2.0 - 1.0;
        (t * (h - 3.4), nave + (t * PI * 0.5).cos().max(0.0).powf(0.6) * 3.2)
    };
    for i in 0..steps {
        let (a, b) = (curve(i), curve(i + 1));
        s.poly(&[k(0.02, nave - 0.2, a.0), k(0.02, a.1, a.0), k(0.02, b.1, b.0), k(0.02, nave - 0.2, b.0)], f.inside, c, Paint::Plaster);
        s.limb(k(0.1, a.1, a.0), k(0.1, b.1, b.0), 0.18, 0.18, gold, Paint::Plain);
    }
    for z in [-h + 1.7, h - 1.7] {
        let at = k(-1.6, nave, z);
        s.block(at, v(3.3, 3.2, 3.3), c, Paint::Plaster);
        g.stop(at - v(1.6, 0.0, 1.6), at + v(1.6, 3.4, 1.6));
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
        g.lamp(f.p(1.2, y + 2.6, z), FLAME, 2.6, 9.0);
    }
    for z in [-1.0, 0.0, 1.0] {
        f.sheet(s, z * 2.4 - 0.5, z * 2.4 + 0.5, y + 5.2, y + 6.8, 0.1, hex("#ffb050"), Paint::Glow);
    }
    f.slab(s, -h, h, nave - 0.5, nave - 0.1, 0.3, gold);
    f.slab(s, -h, h, y - 2.0, y + 0.7, 0.1, shade(c, 0.55));
}

/// A wooden boat with its name painted out. Long along x.
fn boat(s: &mut Shape, p: &PropDef) {
    let (l, h, w) = (p.size.x * 0.5, p.size.y, p.size.z * 0.5);
    let c = wall_color(&p.look);
    let n = 10;
    let rib = |i: usize, y: f32| {
        let t = i as f32 / n as f32 * 2.0 - 1.0;
        // Pointed at both ends, and higher there.
        let k = (1.0 - t.abs().powf(2.6)).max(0.0).sqrt();
        (p.at.x + t * l, p.at.y + y * (h * 0.52) + t.abs().powi(3) * 0.55 * y, w * k * (0.62 + 0.42 * y))
    };
    for i in 0..n {
        for d in [-1.0f32, 1.0] {
            for (y0, y1, col) in [(0.0, 0.62, shade(c, 0.55)), (0.62, 0.86, c), (0.86, 1.05, hex("#efe0b8"))] {
                let q = [(i, y0), (i + 1, y0), (i + 1, y1), (i, y1)].map(|(i, y)| {
                    let (x, h, z) = rib(i, y);
                    v(x, h, p.at.z + z * d)
                });
                s.poly(&q, p.at + v(0.0, 0.3, 0.0), col, Paint::Wood);
            }
        }
        let q = [(i, -1.0), (i + 1, -1.0), (i + 1, 1.0), (i, 1.0f32)].map(|(i, d)| {
            let (x, _, z) = rib(i, 0.8);
            v(x, p.at.y + 1.6 - 1.0, p.at.z + z * d)
        });
        s.poly(&q, p.at - Vec3::Y * 4.0, hex("#8a6a48"), Paint::Wood);
    }
}

/// Sugar cane, taller than you. You run right through it.
fn cane(s: &mut Shape, p: &PropDef, r: &mut Rng) {
    let greens = ["#4f6b3a", "#6b7d3c", "#8a8a48", "#3f5a3a", "#a09a58"].map(hex);
    let many = (p.size.x * p.size.z * 1.15).min(700.0) as usize;
    for _ in 0..many {
        let at = p.at + v(r.range(-0.5, 0.5) * p.size.x, 0.0, r.range(-0.5, 0.5) * p.size.z);
        let tall = p.size.y * r.range(0.75, 1.25);
        let a = r.range(0.0, 6.28);
        let lean = v(a.sin(), 0.0, a.cos()) * r.range(0.1, 0.5);
        let c = greens[r.next_u32() as usize % greens.len()];
        s.limb(at, at + Vec3::Y * tall * 0.75 + lean * 0.6, 0.035, 0.028, shade(c, 0.8), Paint::Plain);
        // Long leaves that bend over.
        for k in 0..3 {
            let b = a + k as f32 * 2.1 + r.range(-0.4, 0.4);
            let out = v(b.sin(), 0.0, b.cos());
            let side = v(out.z, 0.0, -out.x) * 0.06;
            let from = at + Vec3::Y * tall * r.range(0.35, 0.75) + lean * 0.4;
            let mid = from + out * 0.45 + Vec3::Y * 0.55;
            let end = mid + out * 0.6 - Vec3::Y * r.range(0.1, 0.5);
            s.poly(&[from - side, from + side, mid + side, mid - side], from - Vec3::Y, c, Paint::Plain);
            s.tri([mid - side, mid + side, end], from - Vec3::Y, shade(c, 1.15), Paint::Plain);
        }
    }
}

/// A table under a striped roof, with whatever fell off somebody's belt.
/// x to the right of whoever stands behind it, z towards whoever comes.
fn turned(p: &PropDef) -> impl Fn(f32, f32, f32) -> Vec3 + use<> {
    let ((sin, cos), at) = (p.yaw.to_radians().sin_cos(), p.at);
    move |x, y, z| at + v(x * cos + z * sin, y, z * cos - x * sin)
}
/// A block that turns with its thing: the middle of its bottom, and its size.
fn slab(s: &mut Shape, k: &impl Fn(f32, f32, f32) -> Vec3, at: [f32; 3], size: [f32; 3], c: Rgb, paint: Paint) {
    let [x, y, z] = at;
    let (w, h, d) = (size[0] * 0.5, size[1], size[2] * 0.5);
    let mid = k(x, y + h * 0.5, z);
    let q = |a: [f32; 3]| k(x + a[0] * w, y + a[1] * h, z + a[2] * d);
    for f in [
        [[-1.0, 0.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 1.0], [-1.0, 1.0, 1.0]],
        [[-1.0, 0.0, -1.0], [1.0, 0.0, -1.0], [1.0, 1.0, -1.0], [-1.0, 1.0, -1.0]],
        [[-1.0, 0.0, -1.0], [-1.0, 0.0, 1.0], [-1.0, 1.0, 1.0], [-1.0, 1.0, -1.0]],
        [[1.0, 0.0, -1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 1.0], [1.0, 1.0, -1.0]],
        [[-1.0, 1.0, -1.0], [1.0, 1.0, -1.0], [1.0, 1.0, 1.0], [-1.0, 1.0, 1.0]],
        [[-1.0, 0.0, -1.0], [1.0, 0.0, -1.0], [1.0, 0.0, 1.0], [-1.0, 0.0, 1.0]],
    ] {
        s.poly(&f.map(q), mid, c, paint);
    }
}

/// Where the weaponsmith works: a fire in brick with a chimney, an anvil, a bench, and barrels on the wall.
fn forge(s: &mut Shape, g: &mut Glow, p: &PropDef) {
    let k = turned(p);
    let (wood, dark, brick, iron, steel) = (hex("#7a5238"), hex("#4a3024"), hex("#8c4a38"), hex("#2f2b38"), hex("#8b8a9c"));
    let mut r = Rng::new(9);
    // Four posts and a roof of old tiles that falls to the back.
    for (x, z, h) in [(-2.3, 0.35, 3.2), (2.3, 0.35, 3.2), (-2.3, -2.2, 2.6), (2.3, -2.2, 2.6)] {
        slab(s, &k, [x, 0.0, z], [0.18, h, 0.18], wood, Paint::Wood);
    }
    for (y, c, paint) in [(0.0, hex("#a4503a"), Paint::Tiles), (-0.10, dark, Paint::Wood)] {
        let q = [k(-2.7, 3.36 + y, 0.95), k(2.7, 3.36 + y, 0.95), k(2.7, 2.6 + y, -2.6), k(-2.7, 2.6 + y, -2.6)];
        s.poly(&q, k(0.0, if y < 0.0 { 9.0 } else { 0.0 }, 0.0), c, paint);
    }
    slab(s, &k, [0.0, 3.16, 0.97], [5.4, 0.22, 0.10], wood, Paint::Wood);
    // The back wall, with what is for later hanging on it.
    slab(s, &k, [0.0, 0.0, -2.3], [4.6, 2.5, 0.10], dark, Paint::Wood);
    for (i, long) in [0.95, 1.2, 0.8, 1.05].into_iter().enumerate() {
        let x = -1.95 + i as f32 * 0.42;
        s.limb(k(x, 2.15, -2.16), k(x + 0.04, 2.15 - long, -2.16), 0.05, 0.05, steel, Paint::Metal);
        s.limb(k(x + 0.04, 2.15 - long, -2.16), k(x + 0.02, 1.95 - long, -2.10), 0.06, 0.08, wood, Paint::Wood);
        slab(s, &k, [x, 2.14, -2.18], [0.22, 0.05, 0.12], iron, Paint::Metal);
    }
    // The fire, its hood and the chimney.
    slab(s, &k, [1.25, 0.0, -1.45], [1.7, 0.95, 1.3], brick, Paint::Slabs);
    slab(s, &k, [1.25, 0.95, -1.45], [1.25, 0.10, 0.9], hex("#ff7a2c"), Paint::Glow);
    for i in 0..11 {
        let (x, z) = (0.75 + r.unit() * 1.0, -1.8 + r.unit() * 0.7);
        let hot = i % 3 > 0;
        slab(s, &k, [x, 1.0, z], [0.17, 0.10 + r.unit() * 0.10, 0.17], hex(if hot { "#ffb347" } else { "#3a2422" }), if hot { Paint::Glow } else { Paint::Plain });
    }
    let ring = |y: f32, w: f32, d: f32| [k(1.25 - w, y, -1.5 - d), k(1.25 + w, y, -1.5 - d), k(1.25 + w, y, -1.5 + d), k(1.25 - w, y, -1.5 + d)];
    let (a, b, c) = (ring(1.95, 0.95, 0.75), ring(2.75, 0.36, 0.34), ring(4.9, 0.30, 0.28));
    for (a, b) in [(a, b), (b, c)] {
        for i in 0..4 {
            let j = (i + 1) % 4;
            s.poly(&[a[i], a[j], b[j], b[i]], k(1.25, 2.4, -1.5), brick, Paint::Slabs);
        }
    }
    slab(s, &k, [1.25, 4.9, -1.5], [0.82, 0.16, 0.78], shade(brick, 0.7), Paint::Slabs);
    for (x, z) in [(0.42, -0.85), (2.08, -0.85)] {
        slab(s, &k, [x, 0.95, z], [0.12, 1.02, 0.12], iron, Paint::Metal);
    }
    // The bench, and an anvil on a stump next to it.
    slab(s, &k, [-1.0, 0.92, -0.25], [2.4, 0.10, 0.75], wood, Paint::Wood);
    for (x, z) in [(-2.05, -0.5), (0.05, -0.5), (-2.05, 0.02), (0.05, 0.02)] {
        slab(s, &k, [x, 0.0, z], [0.14, 0.92, 0.14], dark, Paint::Wood);
    }
    slab(s, &k, [-1.0, 0.30, -0.25], [2.1, 0.06, 0.6], dark, Paint::Wood);
    // A shotgun that nobody came back for, a vice and a hammer.
    s.limb(k(-1.85, 1.07, -0.12), k(-0.85, 1.07, -0.30), 0.045, 0.045, steel, Paint::Metal);
    s.limb(k(-1.85, 1.07, -0.12), k(-2.15, 1.05, -0.05), 0.06, 0.09, hex("#7a4527"), Paint::Wood);
    slab(s, &k, [-0.10, 1.02, -0.05], [0.20, 0.24, 0.26], iron, Paint::Metal);
    s.limb(k(-0.6, 1.05, 0.02), k(-0.35, 1.06, -0.35), 0.025, 0.025, wood, Paint::Wood);
    slab(s, &k, [-0.6, 1.02, 0.02], [0.22, 0.10, 0.10], iron, Paint::Metal);
    s.lathe(k(0.95, 0.0, 0.02), &[[0.0, 0.33, 0.33], [0.55, 0.29, 0.29], [0.56, 0.0, 0.0]], 8, &[wood, dark], 0.05, &mut r);
    slab(s, &k, [0.95, 0.55, 0.02], [0.34, 0.10, 0.26], iron, Paint::Metal);
    slab(s, &k, [0.95, 0.65, 0.02], [0.20, 0.14, 0.16], iron, Paint::Metal);
    slab(s, &k, [0.95, 0.79, 0.02], [0.60, 0.15, 0.25], steel, Paint::Metal);
    s.limb(k(1.25, 0.87, 0.02), k(1.56, 0.90, 0.02), 0.09, 0.02, steel, Paint::Metal);
    candle(s, k(-1.55, 1.02, -0.45), 0.8, 0.7);
    barrel(s, k(2.05, 0.0, 0.05), 0.85);
    // What the sign hangs from.
    for x in [-0.95, 0.95] {
        slab(s, &k, [x, 3.2, 0.55], [0.10, 1.25, 0.10], wood, Paint::Wood);
    }
    slab(s, &k, [0.0, 4.42, 0.55], [2.3, 0.12, 0.12], wood, Paint::Wood);
    g.lamp(k(1.25, 1.6, -0.9), [255, 122, 44], 8.0, 12.0);
    g.lamp(k(-1.2, 2.3, 0.3), FLAME, 3.5, 8.0);
}

/// A fire on the ground, between stones.
fn fire(s: &mut Shape, g: &mut Glow, at: Vec3, r: &mut Rng) {
    for i in 0..11 {
        let a = i as f32 / 11.0 * std::f32::consts::TAU;
        s.block(at + v(a.cos() * 0.95, -0.04, a.sin() * 0.95), v(0.34, 0.22 + r.unit() * 0.12, 0.34), shade(hex("#8c7c80"), 0.7 + r.unit() * 0.3), Paint::Slabs);
    }
    for i in 0..6 {
        let a = i as f32 / 6.0 * std::f32::consts::TAU + 0.3;
        s.limb(at + v(a.cos() * 0.72, 0.06, a.sin() * 0.72), at + v(-a.cos() * 0.08, 0.62, -a.sin() * 0.08), 0.09, 0.06, hex("#4a2a20"), Paint::Wood);
    }
    for (x, z, tall, wide, c) in [(0.0, 0.0, 1.35, 0.36, "#ff8a2c"), (0.24, 0.10, 0.95, 0.24, "#ff6a24"), (-0.22, 0.14, 1.05, 0.25, "#ff7426"), (0.02, -0.25, 0.90, 0.24, "#ffa53c"), (0.02, 0.05, 0.80, 0.42, "#ffd36a")] {
        let rings = [[0.10, wide * 0.7, wide * 0.7], [tall * 0.32, wide, wide], [tall * 0.7, wide * 0.42, wide * 0.42], [tall, 0.01, 0.01]];
        let mut p = Shape::default();
        p.lathe(at + v(x, 0.0, z), &rings, 6, &[hex(c)], 0.25, r);
        // A lathe has no paint of its own, and this is light.
        for t in 0..p.triangles() {
            s.tri([p.corner(t * 3), p.corner(t * 3 + 1), p.corner(t * 3 + 2)], at + v(x, tall * 0.4, z), hex(c), Paint::Glow);
        }
    }
    g.lamp(at + Vec3::Y * 1.3, [255, 140, 58], 10.0, 15.0);
}

/// A long table with two benches, and what is left of dinner.
fn table(s: &mut Shape, g: &mut Glow, p: &PropDef) {
    let k = turned(p);
    let (wood, dark) = (hex("#8a6848"), hex("#5b3a26"));
    let long = p.size.x.max(2.4);
    for z in [-0.28, 0.0, 0.28] {
        slab(s, &k, [0.0, 0.80, z], [long, 0.07, 0.26], shade(wood, 0.9 + z * 0.3), Paint::Wood);
    }
    for z in [-0.95, 0.95] {
        slab(s, &k, [0.0, 0.42, z], [long * 0.94, 0.07, 0.30], wood, Paint::Wood);
        for x in [-0.4, 0.4] {
            slab(s, &k, [x * long, 0.0, z], [0.10, 0.42, 0.24], dark, Paint::Wood);
        }
    }
    for x in [-0.42, 0.42] {
        slab(s, &k, [x * long, 0.0, 0.0], [0.12, 0.80, 0.60], dark, Paint::Wood);
    }
    // A cloth over the middle.
    slab(s, &k, [0.0, 0.865, 0.0], [long * 0.34, 0.012, 0.90], hex("#c8372e"), Paint::Cloth);
    let mut r = Rng::new(p.at.x.to_bits() as u64);
    for i in 0..6 {
        let (x, z) = ((i as f32 / 5.0 - 0.5) * long * 0.84, (r.unit() - 0.5) * 0.5);
        let (w, tall, c) = [(0.09, 0.36, "#4f7a58"), (0.17, 0.05, "#d8c8a4"), (0.07, 0.16, "#c98a3a")][i % 3];
        let neck = if i % 3 == 0 { 0.35 } else { 1.0 };
        s.lathe(k(x, 0.875, z), &[[0.0, w, w], [tall * 0.6, w, w], [tall * 0.75, w * neck, w * neck], [tall, w * neck, w * neck], [tall, 0.0, 0.0]], 7, &[hex(c)], 0.0, &mut r);
    }
    candle(s, k(-0.15, 0.875, 0.05), 0.8, 0.7);
    candle(s, k(long * 0.33, 0.875, -0.1), 0.6, 0.6);
    g.lamp(k(0.0, 1.5, 0.0), FLAME, 3.0, 7.0);
}

fn barrel(s: &mut Shape, at: Vec3, tall: f32) {
    let r = tall * 0.36;
    let (wood, iron) = (hex("#8a5a38"), hex("#2f2b38"));
    s.lathe(at, &[[0.0, r * 0.84, r * 0.84], [tall * 0.5, r, r], [tall, r * 0.84, r * 0.84], [tall * 0.95, r * 0.76, r * 0.76], [tall * 0.95, 0.0, 0.0]], 10, &[wood, shade(wood, 0.82)], 0.0, &mut Rng::new(2));
    for y in [0.14, 0.80] {
        let w = r * (0.84 + 0.16 * (1.0 - (y * 2.0f32 - 1.0).abs())) * 1.03;
        s.lathe(at + Vec3::Y * tall * y, &[[0.0, w, w], [tall * 0.07, w, w]], 10, &[iron], 0.0, &mut Rng::new(2));
    }
}

/// An ox cart full of cane, without its ox.
fn cart(s: &mut Shape, p: &PropDef, r: &mut Rng) {
    let k = turned(p);
    let (wood, dark) = (hex("#8a6848"), hex("#5b3a26"));
    slab(s, &k, [0.0, 0.85, 0.0], [1.5, 0.10, 2.8], wood, Paint::Wood);
    for x in [-0.72, 0.72] {
        for y in [1.05, 1.35] {
            slab(s, &k, [x, y, 0.0], [0.06, 0.14, 2.8], wood, Paint::Wood);
        }
        for z in [-1.3, 0.0, 1.3] {
            slab(s, &k, [x, 0.9, z], [0.09, 0.75, 0.09], dark, Paint::Wood);
        }
        // A wheel, with its spokes.
        let (hub, out) = (k(x * 1.3, 0.70, 0.1), k(x * 1.3 + x.signum() * 0.10, 0.70, 0.1));
        s.tube::<8>(k(x * 1.2, 0.70, 0.1), out, 0.14, 0.12, dark, Paint::Wood);
        let on = |a: f32, far: f32, o: f32| hub + (k(o * x.signum(), 0.0, a.cos() * far) - k(0.0, 0.0, 0.0)) + Vec3::Y * a.sin() * far;
        for i in 0..12 {
            let (a, b) = (i as f32 / 12.0 * std::f32::consts::TAU, (i + 1) as f32 / 12.0 * std::f32::consts::TAU);
            s.limb(on(a, 0.64, 0.03), on(b, 0.64, 0.03), 0.055, 0.055, dark, Paint::Wood);
            if i % 2 == 0 {
                s.limb(on(a, 0.10, 0.03), on(a, 0.62, 0.03), 0.035, 0.03, wood, Paint::Wood);
            }
        }
    }
    s.limb(k(0.0, 0.88, 1.3), k(0.0, 0.10, 3.3), 0.06, 0.05, dark, Paint::Wood);
    for _ in 0..46 {
        let (x, y, z) = ((r.unit() - 0.5) * 1.25, 1.0 + r.unit() * 0.55, (r.unit() - 0.5) * 0.7);
        let c = [hex("#7c8f4a"), hex("#a08a48"), hex("#5f7a44")][(r.unit() * 2.99) as usize];
        s.limb(k(x, y, z - 1.5), k(x + (r.unit() - 0.5) * 0.3, y + (r.unit() - 0.3) * 0.25, z + 1.6), 0.035, 0.03, c, Paint::Plain);
    }
}

fn stall(s: &mut Shape, g: &mut Glow, p: &PropDef) {
    let (sin, cos) = p.yaw.to_radians().sin_cos();
    // x along the table, z towards whoever buys.
    let k = |x: f32, y: f32, z: f32| p.at + v(x * cos + z * sin, y, z * cos - x * sin);
    let wood = hex("#7a5238");
    let (w, h, d) = (p.size.x * 0.5, p.size.y, p.size.z * 0.5);
    for (x, z) in [(-w, d), (w, d), (-w, -d), (w, -d)] {
        s.limb(k(x, 0.0, z), k(x, if z > 0.0 { h - 0.55 } else { h }, z), 0.05, 0.045, wood, Paint::Wood);
    }
    let n = 9;
    for i in 0..n {
        let (a, b) = ((i as f32 / n as f32 * 2.0 - 1.0) * (w + 0.35), ((i + 1) as f32 / n as f32 * 2.0 - 1.0) * (w + 0.35));
        let c = if i % 2 == 0 { hex("#c8372e") } else { hex("#f0dcae") };
        let q = [k(a, h + 0.05, -d - 0.2), k(b, h + 0.05, -d - 0.2), k(b, h - 0.6, d + 0.55), k(a, h - 0.6, d + 0.55)];
        s.poly(&q, k(0.0, 0.0, 0.0), c, Paint::Cloth);
        let m = (a + b) * 0.5;
        s.poly(&[k(a, h - 0.6, d + 0.55), k(b, h - 0.6, d + 0.55), k(b, h - 0.82, d + 0.55), k(m, h - 0.95, d + 0.55), k(a, h - 0.82, d + 0.55)], k(m, h - 0.6, 0.0), shade(c, 0.85), Paint::Cloth);
    }
    // The table, with a cloth hanging down in front.
    let top = [k(-w, 1.02, -0.75), k(w, 1.02, -0.75), k(w, 1.02, 0.55), k(-w, 1.02, 0.55)];
    s.poly(&top, k(0.0, 0.0, 0.0), wood, Paint::Wood);
    for i in 0..12 {
        let (a, b) = (i as f32 / 12.0 * 2.0 - 1.0, (i + 1) as f32 / 12.0 * 2.0 - 1.0);
        let c = [hex("#6b3379"), hex("#7d4290")][i % 2];
        let f = |t: f32| 0.57 + (t * 21.0).sin() * 0.05;
        s.poly(&[k(a * w, 1.03, 0.55), k(b * w, 1.03, 0.55), k(b * w, 0.12, f(b)), k(a * w, 0.12, f(a))], k(0.0, 0.5, -1.0), c, Paint::Cloth);
    }
    for (x, z, r, tall, c) in [(-1.35, 0.1, 0.11, 0.34, "#e8c86a"), (-1.12, -0.15, 0.09, 0.42, "#7fa07a"), (-0.9, 0.18, 0.10, 0.30, "#c98a3a"), (1.3, -0.1, 0.16, 0.22, "#b58a5a")] {
        let at = k(x, 1.02, z);
        s.lathe(at, &[[0.0, r, r], [tall * 0.6, r, r], [tall * 0.8, r * 0.4, r * 0.4], [tall, r * 0.35, r * 0.35]], 8, &[hex(c)], 0.0, &mut Rng::new(3));
    }
    candle(s, k(0.95, 1.02, 0.2), 0.7, 0.7);
    candle(s, k(-0.2, 1.02, -0.4), 0.9, 0.5);
    g.lamp(k(0.0, 2.0, 0.6), FLAME, 5.0, 11.0);
    if p.look == "sign" {
        // What its sign hangs from, and masks on a string under the roof.
        for x in [-0.95, 0.95] {
            slab(s, &k, [x, h - 0.45, 0.45], [0.10, 1.75, 0.10], wood, Paint::Wood);
        }
        slab(s, &k, [0.0, h + 1.22, 0.45], [2.3, 0.12, 0.12], wood, Paint::Wood);
        s.limb(k(-w, h - 0.45, -d + 0.1), k(w, h - 0.45, -d + 0.1), 0.02, 0.02, hex("#a5854f"), Paint::Cloth);
        for (i, c) in ["#4fa08a", "#d9a03a", "#c8372e", "#e8dcc0", "#6b3379"].into_iter().enumerate() {
            let x = (i as f32 - 2.0) * w * 0.40;
            let at = k(x, h - 1.0, -d + 0.14);
            s.lathe(at, &[[0.0, 0.05, 0.05], [0.12, 0.15, 0.09], [0.32, 0.19, 0.11], [0.45, 0.13, 0.08], [0.48, 0.0, 0.0]], 8, &[hex(c), shade(hex(c), 0.85)], 0.0, &mut Rng::new(4));
            for e in [-0.07, 0.07] {
                slab(s, &k, [x + e, h - 0.76, -d + 0.23], [0.06, 0.07, 0.05], hex("#150c14"), Paint::Plain);
            }
        }
    }
}

/// The face of a church, on a wall that looks to +z: a door, windows with light in them, and yellow stone around it all.
fn church_front(s: &mut Shape, g: &mut Glow, p: &PropDef) {
    let (w, h) = (p.size.x * 0.5, p.size.y);
    let stone = hex("#d9973c");
    let k = |x: f32, y: f32, z: f32| p.at + v(x, y, z);
    let inside = p.at - Vec3::Z * 5.0;
    for x in [-w + 0.35, -w * 0.42, w * 0.42, w - 0.35] {
        s.block(k(x, 0.0, 0.12), v(0.7, h, 0.3), stone, Paint::Slabs);
        s.block(k(x, 0.0, 0.2), v(0.95, 0.7, 0.5), shade(stone, 0.85), Paint::Slabs);
    }
    for (y, t) in [(h * 0.60, 0.32), (h - 0.2, 0.45)] {
        s.block(k(0.0, y - t * 0.5, 0.2), v(w * 2.0 + 0.3, t, 0.5), stone, Paint::Slabs);
        s.block(k(0.0, y - t, 0.14), v(w * 2.0 + 0.1, t * 0.5, 0.36), shade(stone, 0.8), Paint::Slabs);
    }
    // An arch: the opening, and a frame around it.
    let mut arch = |x: f32, y: f32, wide: f32, tall: f32, c: Rgb, paint: Paint, frame: f32| {
        let r = wide * 0.5;
        let line = |r: f32, z: f32| -> Vec<Vec3> {
            let mut q = vec![k(x - r, y, z), k(x + r, y, z)];
            q.extend((0..=8).map(|i| i as f32 / 8.0 * PI).map(|a| k(x + a.cos() * r, y + tall - wide * 0.5 + a.sin() * r, z)));
            q
        };
        s.poly(&line(r, 0.08), inside, c, paint);
        let (a, b) = (line(r, 0.3), line(r + frame, 0.3));
        for i in 1..a.len() {
            let j = (i + 1) % a.len();
            if j == 0 {
                s.poly(&[a[i], b[i], b[0], a[0]], inside, stone, Paint::Slabs);
            } else {
                s.poly(&[a[i], a[j], b[j], b[i]], inside, stone, Paint::Slabs);
            }
            let (o, m) = (Vec3::Z * 0.22, k(x, y + tall * 0.5, 0.3));
            // The inner edge, seen from inside the arch.
            s.poly(&[a[i], a[j], a[j] - o, a[i] - o], a[i] + (a[i] - m), shade(stone, 0.7), Paint::Slabs);
        }
    };
    arch(0.0, 0.0, 3.0, 4.6, hex("#4a2c22"), Paint::Wood, 0.45);
    for x in [-w * 0.70, w * 0.70] {
        arch(x, 1.6, 1.3, 2.7, hex("#ffcf70"), Paint::Glow, 0.28);
    }
    for x in [-w * 0.70, w * 0.70] {
        arch(x, h * 0.66, 1.1, 2.1, hex("#2a2030"), Paint::Plain, 0.25);
    }
    // The round window over the door.
    let (at, r) = (k(0.0, h * 0.79, 0.1), 0.95);
    let ring = |r: f32, z: f32| -> Vec<Vec3> { (0..16).map(|i| i as f32 / 16.0 * TAU).map(|a| at + v(a.cos() * r, a.sin() * r, z)).collect() };
    s.poly(&ring(r, 0.0), inside, hex("#ffb850"), Paint::Glow);
    let (a, b) = (ring(r, 0.2), ring(r + 0.3, 0.2));
    for i in 0..16 {
        let j = (i + 1) % 16;
        s.poly(&[a[i], a[j], b[j], b[i]], inside, stone, Paint::Slabs);
        if i % 4 == 0 {
            s.limb(at + Vec3::Z * 0.08, a[i] - Vec3::Z * 0.1, 0.05, 0.05, hex("#4a2c22"), Paint::Plain);
        }
    }
    // Two halves of the door, with nails.
    s.block(k(0.0, 0.0, 0.12), v(0.07, 3.8, 0.12), hex("#2a1816"), Paint::Plain);
    for x in [-1.1, -0.45, 0.45, 1.1] {
        for y in [0.7, 1.6, 2.5] {
            s.block(k(x, y, 0.12), v(0.12, 0.12, 0.12), hex("#c8923a"), Paint::Metal);
        }
    }
    g.lamp(k(0.0, 5.6, 1.6), FLAME, 4.0, 10.0);
}

fn bell(s: &mut Shape, at: Vec3) {
    let brass = hex("#c8923a");
    s.lathe(at, &[[0.0, 0.12, 0.12], [0.05, 0.42, 0.42], [0.2, 0.55, 0.55], [0.5, 0.42, 0.42], [0.8, 0.0, 0.0]], 12, &[brass], 0.0, &mut Rng::new(1));
}

fn bunting(s: &mut Shape, g: &mut Glow, a: Vec3, b: Vec3, lights: bool) {
    let cols = ["#d8402f", "#f2b632", "#3f8f86", "#f0dcae", "#6b3379", "#6b8fc0"].map(hex);
    let n = 22;
    let p = |i: usize| {
        let t = i as f32 / n as f32;
        a.lerp(b, t) - Vec3::Y * (t * PI).sin() * 0.9
    };
    for i in 0..n {
        let (q, w) = (p(i), p(i + 1));
        s.limb(q, w, 0.012, 0.012, hex("#1e1420"), Paint::Plain);
        if lights && i % 3 == 1 {
            s.block(w - Vec3::Y * 0.2, Vec3::splat(0.13), hex(["#ffd98a", "#ff9a6a", "#ffe9b0"][i / 3 % 3]), Paint::Glow);
            continue;
        }
        let tip = (q + w) * 0.5 - Vec3::Y * 0.42;
        s.tri([q, w, tip], q + v(0.0, 0.0, 9.0), cols[i % cols.len()], Paint::Plain);
    }
    if lights {
        for t in [0.2, 0.5, 0.8] {
            g.lamp(p((n as f32 * t) as usize) - Vec3::Y * 0.4, FLAME, 1.6, 11.0);
        }
    }
}

/// Washing on a line. Nothing stops you there, but you can't see through it.
fn sheets(s: &mut Shape, a: Vec3, b: Vec3, r: &mut Rng) {
    let cols = ["#e8dcc4", "#d9cbb0", "#c98aa0", "#8fa6c8", "#e0b45c", "#e8dcc4"].map(hex);
    let long = a.distance(b);
    let sag = |t: f32| a.lerp(b, t) - Vec3::Y * (t * PI).sin() * 0.35;
    for i in 0..16 {
        s.limb(sag(i as f32 / 16.0), sag((i + 1) as f32 / 16.0), 0.012, 0.012, hex("#1e1420"), Paint::Plain);
    }
    let out = (b - a).cross(Vec3::Y).normalize();
    let mut x = r.range(0.6, 2.0);
    while x < long - 2.4 {
        let wide = r.range(1.5, 2.5);
        let (high, c) = (r.range(1.9, 2.7), cols[r.next_u32() as usize % cols.len()]);
        // Soft folds, deeper at the bottom.
        let n = 6;
        let turn = r.range(0.0, 6.0);
        let q = |k: usize, y: f32| {
            let t = k as f32 / n as f32;
            sag((x + wide * t) / long) - Vec3::Y * high * y + out * (t * 9.0 + turn).sin() * (0.05 + 0.13 * y)
        };
        for k in 0..n {
            let c = shade(c, if k % 2 == 0 { 1.0 } else { 0.86 });
            for (y0, y1) in [(0.0, 0.5), (0.5, 1.0)] {
                s.poly(&[q(k, y0), q(k + 1, y0), q(k + 1, y1), q(k, y1)], q(k, y0) - out, c, Paint::Plain);
            }
        }
        x += wide + r.range(0.15, 1.6);
    }
}

/// What the candle stands in: two rods as tall as a whole candle, and a ring on top. The empty part is what has burned.
/// One unit tall, like the wax. The lowest quarter is marked in red.
fn cage() -> Mesh {
    let mut s = Shape::default();
    let (brass, red) = (hex("#d09a48"), hex("#e0402c"));
    let n = 14;
    let r = 0.105;
    let at = |a: f32, y: f32, r: f32| v(a.cos() * r, y, a.sin() * r);
    for i in 0..n {
        let (a, b) = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU);
        s.limb(at(a, 1.0, r), at(b, 1.0, r), 0.010, 0.010, brass, Paint::Plain);
    }
    for a in [0.35, PI - 0.35] {
        s.limb(at(a, 0.0, r), at(a, 0.25, r), 0.011, 0.011, red, Paint::Plain);
        s.limb(at(a, 0.25, r), at(a, 1.0, r), 0.009, 0.009, brass, Paint::Plain);
        for (q, c, l) in [(0.25, red, 0.052), (0.5, brass, 0.034), (0.75, brass, 0.034)] {
            s.limb(at(a, q, r), at(a, q, r - l), 0.010, 0.006, c, if q < 0.3 { Paint::Glow } else { Paint::Plain });
        }
    }
    s.build()
}

/// The flame of the candle on your weapon.
fn flame() -> Mesh {
    let mut flame = Shape::default();
    flame.limb(Vec3::ZERO, v(0.0, 0.03, 0.0), 0.006, 0.006, hex("#2a1a14"), Paint::Plain);
    flame.limb(v(0.0, 0.02, 0.0), v(0.0, 0.07, 0.0), 0.012, 0.032, [255, 170, 60], Paint::Glow);
    flame.limb(v(0.0, 0.07, 0.0), v(0.0, 0.19, 0.0), 0.032, 0.002, [255, 236, 150], Paint::Glow);
    flame.build()
}

pub fn candle(s: &mut Shape, at: Vec3, size: f32, level: f32) {
    let q = |y: f32| at + Vec3::Y * y * size;
    let h = 0.05 + level * 0.3;
    s.limb(q(-0.02), q(0.02), 0.1 * size, 0.1 * size, hex("#b9803c"), Paint::Plain);
    s.limb(q(0.02), q(0.02 + h), 0.045 * size, 0.042 * size, hex("#f3e6c4"), Paint::Plain);
    s.limb(q(0.03 + h), q(0.07 + h), 0.008 * size, 0.024 * size, [255, 170, 60], Paint::Glow);
    s.limb(q(0.07 + h), q(0.16 + h), 0.024 * size, 0.002, [255, 236, 150], Paint::Glow);
}

/// Everything too far away to reach: sky, stars, hills, and the town on them.
pub fn sky(air: &Air, hills: bool) -> Mesh {
    let mut s = Shape::default();
    let (rows, cols) = (8, 24);
    let p = |i: usize, j: usize| {
        let (a, e) = (i as f32 / cols as f32 * TAU, (j as f32 / rows as f32 * 1.4 - 0.4) * PI * 0.5);
        v(a.cos() * e.cos(), e.sin(), a.sin() * e.cos()) * 100.0
    };
    for j in 0..rows {
        for i in 0..cols {
            s.poly(&[p(i, j), p(i, j + 1), p(i + 1, j + 1), p(i + 1, j)], Vec3::ZERO, [0; 3], Paint::Dome);
        }
    }
    let mix = |a: Rgb, b: Rgb, t: f32| -> Rgb { std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t) as u8) };
    let mut r = Rng::new(12);
    for _ in 0..170 {
        let (a, e) = (r.range(0.0, TAU), r.range(0.3, 1.45));
        let d = v(a.cos() * e.cos(), e.sin(), a.sin() * e.cos());
        if d.dot(air.night.moon_from) > 0.985 {
            continue;
        }
        let u = d.cross(Vec3::Y).normalize() * r.range(0.10, 0.24);
        let w = d.cross(u);
        let c = d * 98.0;
        let bright = r.range(0.35, 1.0) * ((e - 0.2) * 1.6).min(1.0);
        s.poly(&[c - u, c + w, c + u, c - w], Vec3::ZERO, mix(air.top, hex("#fff0d0"), bright), Paint::Flat);
    }
    // A map with land of its own has its own horizon.
    if !hills {
        return s.build();
    }
    // Two rows of hills. The near one has a town on it.
    let ink = hex("#120c22");
    let ground = |a: f32, seed: f32| {
        let w = |k: f32, o: f32| (a * k + o * seed).sin();
        w(2.0, 1.3) * 0.5 + w(5.0, 2.1) * 0.3 + w(11.0, 0.7) * 0.2
    };
    let at = |a: f32, y: f32, far: f32| v(a.cos() * far, y, a.sin() * far);
    for (far, high, vary, dark, seed) in [(95.0, 11.5, 4.5, 0.38, 1.0), (92.0, 8.0, 2.6, 0.66, 4.0)] {
        let c = mix(air.low, ink, dark);
        let n = 90;
        let y = |i: usize| high + ground(i as f32 / n as f32 * TAU, seed) * vary;
        for i in 0..n {
            let (a, b) = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU);
            s.poly(&[at(a, -12.0, far), at(a, y(i), far), at(b, y(i + 1), far), at(b, -12.0, far)], Vec3::ZERO, c, Paint::Flat);
        }
        if dark < 0.5 {
            continue;
        }
        let mut a = 0.0;
        while a < TAU {
            let base = high + ground(a, seed) * vary - 0.6;
            let wide = r.range(0.016, 0.034);
            let far = far - 0.5;
            let wall = |s: &mut Shape, a0: f32, a1: f32, y0: f32, y1: f32, c: Rgb, k: f32| {
                s.poly(&[at(a0, y0, far - k), at(a0, y1, far - k), at(a1, y1, far - k), at(a1, y0, far - k)], Vec3::ZERO, c, Paint::Flat);
            };
            match r.next_u32() % 11 {
                0 => {
                    // A church with two towers.
                    let t = base + 4.6;
                    wall(&mut s, a, a + 0.05, base - 3.0, base + 3.0, c, 0.0);
                    for q in [a, a + 0.036] {
                        wall(&mut s, q, q + 0.014, base, t, c, 0.0);
                        wall(&mut s, q + 0.005, q + 0.009, t - 1.2, t - 0.5, hex("#f0a860"), 0.4);
                        s.tri([at(q - 0.002, t, far), at(q + 0.016, t, far), at(q + 0.007, t + 1.9, far)], Vec3::ZERO, c, Paint::Flat);
                    }
                    a += 0.075;
                }
                1 | 2 => {
                    // A coconut palm.
                    let top = base + r.range(3.4, 5.2);
                    let lean = r.range(-0.012, 0.012);
                    s.poly(&[at(a, base - 2.0, far), at(a + lean, top, far), at(a + lean + 0.0025, top, far), at(a + 0.004, base - 2.0, far)], Vec3::ZERO, c, Paint::Flat);
                    for i in 0..7 {
                        let t = i as f32 / 6.0 * PI * 1.25 - 0.4;
                        let (x, y) = (t.cos(), t.sin());
                        let q = |k: f32, y: f32| at(a + lean + 0.001 + x * 0.021 * k, top + y, far - 0.2);
                        s.poly(&[q(0.0, -0.1), q(0.5, y * 1.0 + 0.45), q(1.0, y * 0.9 - 0.6), q(0.5, y * 1.0 - 0.05)], Vec3::ZERO, c, Paint::Flat);
                    }
                    a += 0.03;
                }
                _ => {
                    let t = base + r.range(1.0, 2.6);
                    wall(&mut s, a, a + wide, base - 3.0, t, c, 0.0);
                    s.tri([at(a - 0.002, t, far), at(a + wide + 0.002, t, far), at(a + wide * 0.5, t + r.range(0.5, 1.0), far)], Vec3::ZERO, c, Paint::Flat);
                    for i in 0..2 {
                        if r.unit() < 0.5 {
                            let q = a + wide * (0.2 + 0.42 * i as f32);
                            wall(&mut s, q, q + wide * 0.17, t - 0.75, t - 0.25, hex(["#f0a860", "#e8c070", "#c87850"][r.next_u32() as usize % 3]), 0.4);
                        }
                    }
                    a += wide + if r.unit() < 0.3 { r.range(0.01, 0.05) } else { 0.0 };
                }
            }
        }
    }
    s.build()
}

/// The middle of the land outside the walls.
const MIDDLE: Vec3 = Vec3::new(0.0, 0.0, 1.0);

/// How high the land is, and what lies on it.
struct Land {
    hills: Vec<(Vec3, f32, f32)>,
    roads: Vec<Vec<Vec3>>,
    /// Places the cane stays out of.
    bare: Vec<(Vec3, f32)>,
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn blend(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t.clamp(0.0, 1.0)) as u8)
}

impl Land {
    /// Flat near the walls, then rolling, then a ring of hills that hides where it ends.
    fn high(&self, x: f32, z: f32) -> f32 {
        let (dx, dz) = (x - MIDDLE.x, z - MIDDLE.z);
        let (far, a) = ((dx * dx + dz * dz).sqrt(), dz.atan2(dx));
        let roll = 3.0 + (x * 0.047 + 1.0).sin() * (z * 0.052).cos() * 2.6 + ((x + z) * 0.081).sin() * 1.3;
        let rim = 17.0 + (a * 3.0 + 1.0).sin() * 4.5 + (a * 7.0 + 2.0).sin() * 2.5 + (a * 13.0).sin() * 1.0;
        let mut y = roll * smooth(62.0, 105.0, far) + rim * smooth(125.0, 195.0, far);
        for &(at, wide, high) in &self.hills {
            y += high * (1.0 - smooth(0.0, wide, v(x - at.x, 0.0, z - at.z).length()));
        }
        y
    }
    fn on(&self, x: f32, z: f32, up: f32) -> Vec3 {
        v(x, self.high(x, z) + up, z)
    }
    /// A point on a ring around the walls. Near ones are square like the walls, far ones round.
    fn ring(&self, a: f32, r: f32) -> (f32, f32) {
        let (s, c) = a.sin_cos();
        let square = (c.powi(8) + s.powi(8)).powf(-0.125);
        let k = square + (1.0 - square) * smooth(45.0, 110.0, r);
        (MIDDLE.x + c * r * k, MIDDLE.z + s * r * k)
    }
    fn road_near(&self, p: Vec3) -> f32 {
        let mut best = f32::MAX;
        for road in &self.roads {
            for w in road.windows(2) {
                let d = w[1] - w[0];
                let t = ((p - w[0]).dot(d) / d.length_squared().max(0.01)).clamp(0.0, 1.0);
                best = best.min((p - w[0] - d * t).length());
            }
        }
        best
    }
}

fn flat_tri(s: &mut Shape, p: [Vec3; 3], c: Rgb) {
    s.tri(p, p[0] - Vec3::Y, c, Paint::Far);
}

fn flat_quad(s: &mut Shape, p: [Vec3; 4], c: Rgb) {
    s.poly(&p, p[0] - Vec3::Y, c, Paint::Far);
}

/// The sugar country outside the walls. Only maps with a `far_land` prop have it.
pub fn land(list: &[PropDef]) -> Option<Shape> {
    list.iter().find(|p| p.model == "far_land")?;
    let mut land = Land { hills: vec![], roads: vec![], bare: vec![] };
    let mut roads: BTreeMap<&str, Vec<Vec3>> = BTreeMap::new();
    for p in list {
        match p.model.as_str() {
            "far_hill" => land.hills.push((p.at, p.size.x.max(1.0), p.size.y)),
            "far_road" => roads.entry(p.look.as_str()).or_default().push(p.at),
            "far_mill" => land.bare.push((p.at, 17.0)),
            "far_chapel" => land.bare.push((p.at, 9.0)),
            "far_house" => land.bare.push((p.at, 7.0)),
            "far_palm" => land.bare.push((p.at, 1.5)),
            _ => {}
        }
    }
    // Soft bends through the points.
    for points in roads.values() {
        let at = |i: isize| points[i.clamp(0, points.len() as isize - 1) as usize];
        let mut line = vec![];
        for i in 0..points.len() as isize - 1 {
            let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
            let n = (b.distance(c) / 2.5).ceil().max(1.0) as usize;
            for k in 0..n {
                let t = k as f32 / n as f32;
                line.push(0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t));
            }
        }
        line.extend(points.last());
        land.roads.push(line);
    }
    let mut s = Shape::default();
    let mut r = Rng::new(41);
    ground(&mut s, &land, &mut r);
    for road in &land.roads {
        track(&mut s, &land, road);
    }
    fields(&mut s, &land, &mut r);
    for p in list {
        let foot = land.on(p.at.x, p.at.z, 0.0);
        match p.model.as_str() {
            "far_mill" => mill(&mut s, foot),
            "far_chapel" => chapel(&mut s, foot),
            "far_house" => cottage(&mut s, foot, &mut r),
            "far_palm" => palm(&mut s, foot, p.size.y.max(6.0), &mut r),
            _ => {}
        }
    }
    // A few windows very far off, on the last hills.
    for _ in 0..16 {
        let (a, far) = (r.range(0.0, TAU), r.range(135.0, 175.0));
        let at = land.on(MIDDLE.x + a.cos() * far, MIDDLE.z + a.sin() * far, 0.9);
        for k in 0..1 + r.next_u32() % 3 {
            let at = at + v(-a.sin(), 0.0, a.cos()) * (k as f32 * 2.2) + v(a.cos(), 0.0, a.sin()) * -0.5;
            lit(&mut s, at, v(-a.sin(), 0.0, a.cos()), 0.55, 0.45, hex("#c98a58"));
        }
    }
    Some(s)
}

fn ground(s: &mut Shape, land: &Land, r: &mut Rng) {
    let rings = [40.0, 44.0, 49.0, 55.0, 62.0, 70.0, 79.0, 89.0, 100.0, 112.0, 126.0, 141.0, 157.0, 175.0, 195.0, 220.0, 260.0];
    let n = 112;
    for (j, w) in rings.windows(2).enumerate() {
        for i in 0..n {
            let p = |i: usize, far: f32| {
                let (x, z) = land.ring(i as f32 / n as f32 * TAU, far);
                // A little under the earth inside, so the two never fight.
                land.on(x, z, if far < 44.0 { -0.06 } else { 0.0 })
            };
            let q = [p(i, w[0]), p(i + 1, w[0]), p(i + 1, w[1]), p(i, w[1])];
            // Patches of young cane, old cane and ploughed red earth.
            let m = (q[0] + q[2]) * 0.5;
            let patch = (m.x * 0.061 + (m.z * 0.043).sin() * 2.0).sin() + (m.z * 0.057 - m.x * 0.021).sin();
            let c = if patch > 0.7 {
                hex("#4c2830")
            } else if patch > -0.3 {
                hex("#27262c")
            } else {
                hex("#333030")
            };
            // Right behind the walls it's the same red as inside.
            let c = blend(hex("#4a222c"), c, smooth(0.0, 3.0, j as f32));
            let c = blend(c, hex("#1c1830"), r.range(0.0, 0.25) + smooth(8.0, 14.0, j as f32) * 0.3);
            flat_quad(s, q, c);
        }
    }
}

/// A dirt road with two ruts. The strips lie side by side, never on each other.
fn track(s: &mut Shape, land: &Land, road: &[Vec3]) {
    let side = |i: usize| {
        let d = road[(i + 1).min(road.len() - 1)] - road[i.saturating_sub(1)];
        v(-d.z, 0.0, d.x).normalize_or(Vec3::X)
    };
    let strips = [(-2.6, "#4c2630"), (-1.45, "#2a1620"), (-0.75, "#64383e"), (0.75, "#2a1620"), (1.45, "#4c2630")];
    let ends = [-1.45, -0.75, 0.75, 1.45, 2.6];
    for i in 0..road.len() - 1 {
        for (k, &(from, c)) in strips.iter().enumerate() {
            let p = |i: usize, o: f32| {
                let q = road[i] + side(i) * o;
                // Higher further off, where the eye can't tell two close things apart.
                land.on(q.x, q.z, 0.06 + (q - MIDDLE).length() * 0.002)
            };
            flat_quad(s, [p(i, from), p(i, ends[k]), p(i + 1, ends[k]), p(i + 1, from)], blend(hex("#46202a"), hex(c), 0.1 + i as f32 / 12.0));
        }
    }
}

/// Cane as rows of pointed tufts around the walls, so you always see them from the front.
fn fields(s: &mut Shape, land: &Land, r: &mut Rng) {
    let greens = ["#2f4434", "#40502f", "#545638", "#2a3c38", "#605a3a"].map(hex);
    let rows = [39.6, 41.6, 43.8, 46.4, 49.5, 53.0, 57.5, 63.0, 69.5, 77.0, 85.5, 95.0, 106.0, 119.0, 134.0];
    for (j, &row) in rows.iter().enumerate() {
        let wide = 0.42 + (row - 40.0) * 0.022;
        // Young cane, seen from above the older one.
        let low = if j % 3 == 1 { 0.82 } else { 1.0 };
        let n = (row * 7.4 / wide) as usize;
        for i in 0..n {
            let a = i as f32 / n as f32 * TAU;
            let far = row + r.range(-0.7, 0.7) + if i % 2 == 0 { 0.2 } else { -0.2 };
            let (x, z) = land.ring(a, far);
            let at = v(x, 0.0, z);
            // Gaps for the roads, the houses, the rooms behind the ways out, and some fields left bare.
            let patch = (x * 0.061 + (z * 0.043).sin() * 2.0).sin() + (z * 0.057 - x * 0.021).sin();
            if land.road_near(at) < 3.0 + wide * 0.5
                || land.bare.iter().any(|b| v(x - b.0.x, 0.0, z - b.0.z).length() < b.1)
                || (x.abs() < 23.0 && z > -44.0 && z < -33.0)
            {
                continue;
            }
            let (nx, nz) = land.ring(a + 0.01, far);
            let along = v(nx - x, 0.0, nz - z).normalize_or(Vec3::X);
            let foot = |o: f32| land.on(x + along.x * o, z + along.z * o, -0.2);
            // A ploughed field only has its furrows.
            if far > 60.0 && patch > 0.7 {
                let p = |o: f32, k: f32| {
                    let q = land.ring(a, row + k);
                    land.on(q.0 + along.x * o, q.1 + along.z * o, 0.25)
                };
                flat_quad(s, [p(-wide * 0.6, 0.0), p(wide * 0.6, 0.0), p(wide * 0.6, 1.6), p(-wide * 0.6, 1.6)], hex("#301a26"));
                continue;
            }
            let tall = r.range(2.0, 3.3) * low * (1.0 + (x * 0.13).sin() * (z * 0.11).sin() * 0.15);
            let c = greens[r.next_u32() as usize % greens.len()];
            let c = blend(c, hex("#1a1a30"), smooth(60.0, 150.0, far) * 0.55 + if j % 2 == 0 { 0.0 } else { 0.22 });
            let lean = along * r.range(-0.5, 0.5) * wide;
            let front = (MIDDLE - at).normalize_or_zero();
            let turn = if r.unit() < 0.5 { -1.0 } else { 1.0 };
            if row < 48.0 {
                // Close enough to see the stalks: two thin ones with bent leaves.
                for k in [-0.5f32, 0.5] {
                    let base = foot(k * wide * 0.7) + front * k * 0.3;
                    let h = tall * r.range(0.75, 1.1);
                    let top = base + Vec3::Y * h * 0.8 + lean;
                    let w = along * 0.035;
                    flat_quad(s, [base - w, base + w, top + w, top - w], shade(c, 0.75));
                    for (i, up) in [0.35, 0.62, 0.95].into_iter().enumerate() {
                        let side = along * if i % 2 == 0 { turn } else { -turn };
                        let from = base.lerp(top, up) + front * 0.04 * i as f32;
                        let mid = from + side * r.range(0.2, 0.45) + Vec3::Y * r.range(0.25, 0.55);
                        let end = mid + side * r.range(0.25, 0.5) - Vec3::Y * r.range(0.1, 0.55);
                        flat_tri(s, [from - Vec3::Y * 0.09, from + Vec3::Y * 0.09, mid], c);
                        flat_tri(s, [mid + Vec3::Y * 0.05, mid - Vec3::Y * 0.07, end], shade(c, 1.15));
                    }
                }
                // The dark thick of it behind.
                let back = |o: f32| foot(o) - front * 0.35;
                let (a0, b0) = (back(-wide * 0.6), back(wide * 0.6));
                flat_tri(s, [a0, b0, back(0.0) + Vec3::Y * tall * r.range(0.45, 0.75) + lean], shade(c, 0.5));
                continue;
            }
            // Further off, a ragged clump: a body and two uneven points.
            let (a0, b0) = (foot(-wide * 0.62), foot(wide * 0.62));
            let mid = foot(0.0) + Vec3::Y * tall * 0.68 + lean * 0.4;
            let (a1, b1) = (mid - along * wide * 0.6, mid + along * wide * 0.6);
            flat_quad(s, [a0, b0, b1, a1], shade(c, 0.72));
            flat_tri(s, [a1, mid, a1 + Vec3::Y * tall * r.range(0.15, 0.42) + lean], c);
            flat_tri(s, [mid, b1, b1 + Vec3::Y * tall * r.range(0.1, 0.36) - lean], shade(c, 0.9));
            // A long leaf hanging out to one side.
            if far < 100.0 {
                let from = foot(0.0) + Vec3::Y * tall * r.range(0.45, 0.75) + front * 0.12;
                let end = from + along * turn * (wide * 1.3 + 0.25) + Vec3::Y * r.range(-0.1, 0.7);
                flat_tri(s, [from - Vec3::Y * 0.12, from + Vec3::Y * 0.12, end], shade(c, 1.2));
            }
        }
    }
}

/// The moon's side of a wall is brighter.
fn moonlit(c: Rgb, n: Vec3) -> Rgb {
    shade(c, 0.62 + 0.5 * n.dot(v(-0.5, 0.4, -0.76).normalize()).max(0.0))
}

/// A lit window. `along` goes along the wall.
fn lit(s: &mut Shape, at: Vec3, along: Vec3, wide: f32, high: f32, c: Rgb) {
    let w = along * wide * 0.5;
    s.poly(&[at - w, at + w, at + w + Vec3::Y * high, at - w + Vec3::Y * high], at - Vec3::Y, c, Paint::Glow);
}

/// A house with a tiled roof, its front towards the walls. Returns where its front is and which way is along it.
fn hall(s: &mut Shape, at: Vec3, long: f32, deep: f32, high: f32, roof: f32, wall: Rgb) -> (Vec3, Vec3, Vec3) {
    let to = MIDDLE - at;
    let front = v(to.x, 0.0, to.z).normalize_or(Vec3::Z);
    let along = v(front.z, 0.0, -front.x);
    let k = |x: f32, y: f32, z: f32| at + along * x + Vec3::Y * y + front * z;
    let (l, d) = (long * 0.5, deep * 0.5);
    let tiles = hex("#5a2c30");
    for (n, a, b) in [(front, (-l, d), (l, d)), (-front, (l, -d), (-l, -d)), (along, (l, d), (l, -d)), (-along, (-l, -d), (-l, d))] {
        flat_quad(s, [k(a.0, -2.0, a.1), k(b.0, -2.0, b.1), k(b.0, high, b.1), k(a.0, high, a.1)], moonlit(wall, n));
    }
    let (e, o) = (0.5, d + 0.5);
    for side in [1.0, -1.0] {
        let n = (front * side + Vec3::Y).normalize();
        flat_quad(s, [k(-l - e, high - 0.1, o * side), k(l + e, high - 0.1, o * side), k(l, high + roof, 0.0), k(-l, high + roof, 0.0)], moonlit(tiles, n));
    }
    for side in [1.0f32, -1.0] {
        flat_tri(s, [k(l * side, high, d), k(l * side, high, -d), k(l * side, high + roof, 0.0)], moonlit(wall, along * side));
    }
    (k(0.0, 0.0, d + 0.12), along, front)
}

fn cottage(s: &mut Shape, at: Vec3, r: &mut Rng) {
    let wall = hex(["#6c5a68", "#75584c", "#5c6070"][r.next_u32() as usize % 3]);
    let (face, along, _) = hall(s, at, 6.5, 4.5, 2.8, 1.8, wall);
    lit(s, face + along * 1.4 + Vec3::Y * 1.0, along, 0.8, 1.0, hex("#f0a860"));
    lit(s, face - along * 1.1, along, 1.0, 2.0, hex("#8a4a38"));
}

/// The sugar mill: the boiling house with the fire in it, the big house, and the chimney.
fn mill(s: &mut Shape, at: Vec3) {
    let (face, along, front) = hall(s, at, 18.0, 8.0, 5.0, 3.4, hex("#554458"));
    // Open arches, lit red by the furnaces.
    for i in 0..5 {
        let q = face + along * (i as f32 * 3.2 - 6.4);
        lit(s, q, along, 1.7, 2.4, hex("#b8602e"));
        flat_tri(s, [q - along * 0.85 + Vec3::Y * 2.4 + front * 0.05, q + along * 0.85 + Vec3::Y * 2.4 + front * 0.05, q + Vec3::Y * 3.2 + front * 0.05], hex("#3a2030"));
    }
    let house = at + along * 14.5 - front * 1.0;
    let (face, side, _) = hall(s, house, 8.0, 6.0, 6.2, 2.4, hex("#776a78"));
    for (x, y, on) in [(-2.4, 3.9, true), (0.0, 3.9, false), (2.4, 3.9, true), (-2.4, 1.2, false), (2.4, 1.2, false)] {
        lit(s, face + side * x + Vec3::Y * y, side, 0.9, 1.3, if on { hex("#e8b068") } else { hex("#2c2438") });
    }
    // The chimney, square and tapering, with a lip and the glow of the fire in its mouth.
    let foot = at - along * 13.0 - front * 1.5;
    let brick = hex("#7a4448");
    let square = |s: &mut Shape, y0: f32, y1: f32, w0: f32, w1: f32, c: Rgb| {
        for (n, t) in [(front, along), (along, -front), (-front, -along), (-along, front)] {
            let p = |y: f32, w: f32, side: f32| foot + (n + t * side) * w * 0.5 + Vec3::Y * y;
            flat_quad(s, [p(y0, w0, -1.0), p(y0, w0, 1.0), p(y1, w1, 1.0), p(y1, w1, -1.0)], moonlit(c, n));
        }
    };
    square(s, -2.0, 6.0, 3.8, 3.4, shade(brick, 0.85));
    square(s, 6.0, 25.0, 2.7, 1.8, brick);
    square(s, 25.0, 25.7, 2.5, 2.5, shade(brick, 0.8));
    s.tube::<6>(foot + Vec3::Y * 25.6, foot + Vec3::Y * 26.3, 0.85, 0.55, hex("#e07038"), Paint::Glow);
    // Thin smoke, leaning with the wind.
    for i in 0..7 {
        let t = i as f32;
        let q = foot + Vec3::Y * (27.0 + t * 1.5 - t * t * 0.06) + along * (t * t * 0.28 + t * 0.6);
        let (w, h) = (along * (0.8 + t * 0.34), Vec3::Y * (0.5 + t * 0.17));
        flat_quad(s, [q - w, q - h + front * 0.05 * t, q + w, q + h], blend(hex("#4a3450"), hex("#62406a"), t / 6.0));
    }
}

/// A small white chapel with one tower and a cross.
fn chapel(s: &mut Shape, at: Vec3) {
    let white = hex("#aaa2bc");
    let (face, along, front) = hall(s, at, 5.0, 8.0, 4.6, 2.4, white);
    let n = front;
    // The front rises above the roof.
    let k = |x: f32, y: f32, o: f32| face + along * x + Vec3::Y * y + front * o;
    s.poly(&[k(-2.6, 4.4, 0.55), k(2.6, 4.4, 0.55), k(0.0, 7.6, 0.55)], k(0.0, 0.0, 0.0), moonlit(white, n), Paint::Far);
    flat_quad(s, [k(-2.6, -2.0, 0.55), k(2.6, -2.0, 0.55), k(2.6, 4.4, 0.55), k(-2.6, 4.4, 0.55)], moonlit(white, n));
    for (a, b) in [((0.0, 7.5), (0.0, 9.1)), ((-0.55, 8.55), (0.55, 8.55))] {
        s.limb(k(a.0, a.1, 0.55), k(b.0, b.1, 0.55), 0.11, 0.11, hex("#c8bcc8"), Paint::Far);
    }
    lit(s, k(0.0, 0.0, 0.65), along, 1.3, 2.3, hex("#d8904c"));
    lit(s, k(0.0, 4.0, 0.65), along, 0.8, 0.8, hex("#e8b870"));
    // The tower at its side.
    let foot = at + along * 3.7 + front * 3.2;
    let block = |s: &mut Shape, y0: f32, y1: f32, w: f32, c: Rgb| {
        for (n, t) in [(front, along), (along, -front), (-front, -along), (-along, front)] {
            let p = |y: f32, side: f32| foot + (n + t * side) * w * 0.5 + Vec3::Y * y;
            flat_quad(s, [p(y0, -1.0), p(y0, 1.0), p(y1, 1.0), p(y1, -1.0)], moonlit(c, n));
        }
    };
    block(s, -2.0, 8.4, 2.4, white);
    block(s, 8.4, 8.7, 2.8, shade(white, 0.8));
    let top = foot + Vec3::Y * 11.4;
    for (n, t) in [(front, along), (along, -front), (-front, -along), (-along, front)] {
        let p = |side: f32| foot + (n + t * side) * 1.2 + Vec3::Y * 8.7;
        flat_tri(s, [p(-1.0), p(1.0), top], moonlit(hex("#5a3048"), n));
    }
    lit(s, foot + front * 1.3 + Vec3::Y * 6.6, along, 0.5, 1.0, hex("#2c2438"));
}

/// An imperial palm: a tall pale straight trunk, a green neck and long leaves.
fn palm(s: &mut Shape, at: Vec3, tall: f32, r: &mut Rng) {
    let trunk = hex("#64586c");
    s.tube::<6>(at - Vec3::Y, at + Vec3::Y * tall * 0.3, 0.34, 0.40, trunk, Paint::Far);
    s.tube::<6>(at + Vec3::Y * tall * 0.3, at + Vec3::Y * tall * 0.84, 0.40, 0.22, shade(trunk, 1.1), Paint::Far);
    let top = at + Vec3::Y * tall;
    s.tube::<6>(at + Vec3::Y * tall * 0.84, top, 0.27, 0.15, hex("#34483c"), Paint::Far);
    let size = tall * 0.27;
    let turn = r.range(0.0, 1.0);
    for i in 0..11 {
        let a = (i as f32 + turn) / 11.0 * TAU;
        let out = v(a.cos(), 0.0, a.sin());
        let side = v(out.z, 0.0, -out.x);
        let up = r.range(0.15, 0.85);
        let c = if i % 2 == 0 { hex("#1f2c30") } else { hex("#2b3a34") };
        let mid = top + out * size * 0.55 + Vec3::Y * size * up * 0.7;
        let end = top + out * size + Vec3::Y * size * (up - 0.55);
        flat_tri(s, [top, mid + side * size * 0.17, mid - side * size * 0.17], c);
        flat_tri(s, [mid + side * size * 0.17, mid - side * size * 0.17, end], c);
        flat_tri(s, [mid - side * size * 0.17, mid - Vec3::Y * size * 0.22 + out * 0.2, end], shade(c, 0.85));
    }
}

/// Your arms, and the candle.
pub struct Held {
    /// What the candle stands on in your other hand. The plate goes on top, at the origin.
    pub stick: Mesh,
    /// Your arms, above and below the elbow. Each is one long, to -z.
    pub arm: [Mesh; 2],
    pub cuff: Mesh,
    pub boot: Mesh,
    pub plate: Mesh,
    pub cage: Mesh,
    /// One unit tall when it is full.
    pub wax: Mesh,
    pub flame: Mesh,
}

impl Held {
    pub fn new(files: &Files) -> Result<Held, String> {
        let t = |n| thing(files, n);
        Ok(Held { stick: t("candlestick")?, arm: [t("arm_top")?, t("arm_low")?], cuff: t("cuff")?, boot: t("boot")?, plate: t("plate")?, cage: cage(), wax: t("wax")?, flame: flame() })
    }
}

/// A blood splat, one metre across, flat on the ground.
pub fn splat(seed: u64) -> Mesh {
    let mut r = Rng::new(seed);
    let mut s = Shape::default();
    // A pool with soft bulges, and long drops thrown outwards.
    let n = 26;
    let waves: Vec<[f32; 3]> = (2..7).map(|k| [k as f32, r.range(0.0, TAU), r.range(0.02, 0.17) / (k as f32).sqrt()]).collect();
    let edge = |a: f32| 0.36 + waves.iter().map(|w| (a * w[0] + w[1]).sin() * w[2]).sum::<f32>();
    let at = |a: f32, k: f32| v(a.cos() * k, 0.0, a.sin() * k);
    let c = hex("#7a0f1a");
    for i in 0..n {
        let (a, b) = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU);
        s.tri([Vec3::ZERO, at(a, edge(a)), at(b, edge(b))], -Vec3::Y, c, Paint::Blood);
    }
    for _ in 0..9 {
        let a = r.range(0.0, TAU);
        let from = edge(a) + r.range(0.02, 0.22);
        let (long, wide) = (r.range(0.04, 0.20), r.range(0.015, 0.045));
        let side = at(a + PI * 0.5, wide);
        let (p, q) = (at(a, from), at(a, from + long));
        s.poly(&[p, p + (q - p) * 0.55 + side, q + side * 0.4, q - side * 0.4, p + (q - p) * 0.55 - side], p - Vec3::Y, c, Paint::Blood);
    }
    s.build()
}

/// A round shadow, one metre across.
pub fn blob() -> Mesh {
    let mut s = Shape::default();
    s.poly(&[v(-0.5, 0.0, -0.5), v(0.5, 0.0, -0.5), v(0.5, 0.0, 0.5), v(-0.5, 0.0, 0.5)], -Vec3::Y, [0; 3], Paint::Shadow);
    s.build()
}

/// Turns something flat on the ground so it lies on a slope.
pub fn lay(at: Vec3, n: Vec3, yaw: f32, size: f32) -> Mat4 {
    let q = glam::Quat::from_rotation_arc(Vec3::Y, n) * glam::Quat::from_rotation_y(yaw);
    Mat4::from_scale_rotation_translation(Vec3::splat(size), q, at)
}
