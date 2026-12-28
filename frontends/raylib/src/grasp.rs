//! Closes a jointed hand around whatever is there. A grip only says where a hand goes and what sort of hold it is
//! (data/mounts.toml). The palm then moves in until it touches, and every finger closes until it does too.
//! Nothing here draws, so the tests can measure every weapon with every part.

use crate::mounted::{Grip, Mounts, turned};
use glam::{Mat3, Mat4, Quat};
use serde::Deserialize;
use sim::Vec3;
use std::collections::BTreeMap;

pub type Tri = [Vec3; 3];

/// One finger: where it starts on the palm, which way it points, where to it closes, and how long each part is.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bone {
    pub at: [f32; 3],
    #[serde(default = "ahead")]
    pub way: [f32; 3],
    #[serde(default = "inwards")]
    pub close: [f32; 3],
    pub long: [f32; 3],
    pub thick: f32,
    /// How far each joint can close, in degrees.
    pub bend: [f32; 3],
}
fn ahead() -> [f32; 3] {
    [0.0, 1.0, 0.0]
}
fn inwards() -> [f32; 3] {
    [0.0, 0.0, 1.0]
}

/// The skeleton of the glove, from data/hands.toml. x goes to the first finger, y along the fingers, z out of the palm.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Glove {
    pub first: Bone,
    pub middle: Bone,
    pub ring: Bone,
    pub little: Bone,
    pub thumb: Bone,
    /// Half as wide and half as long as the palm.
    pub palm: [f32; 2],
    pub wrist: [f32; 3],
}
pub const FINGERS: [&str; 5] = ["first", "middle", "ring", "little", "thumb"];
impl Glove {
    fn bones(&self) -> [&Bone; 5] {
        [&self.first, &self.middle, &self.ring, &self.little, &self.thumb]
    }
}

impl Bone {
    /// Its first joint, with y along it and z where it closes to.
    fn rest(&self) -> Mat4 {
        let y = Vec3::from(self.way).normalize_or(Vec3::Y);
        let z = Vec3::from(self.close);
        let z = (z - y * z.dot(y)).normalize_or(Vec3::Z);
        Mat4::from_mat3(Mat3::from_cols(y.cross(z), y, z)).with_at(self.at.into())
    }
    /// Where the three parts are when the joints are bent this much.
    fn bent(&self, a: [f32; 3]) -> [Mat4; 3] {
        let mut m = self.rest();
        std::array::from_fn(|i| {
            m *= Mat4::from_rotation_x(a[i]);
            let here = m;
            m *= Mat4::from_translation(Vec3::Y * self.long[i]);
            here
        })
    }
}
trait At {
    fn with_at(self, at: Vec3) -> Self;
}
impl At for Mat4 {
    fn with_at(mut self, at: Vec3) -> Mat4 {
        self.w_axis = at.extend(1.0);
        self
    }
}

/// The nearest point of a triangle.
fn nearest(p: Vec3, [a, b, c]: Tri) -> Vec3 {
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return a + ab * (d1 / (d1 - d3));
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let k = 1.0 / (va + vb + vc);
    a + ab * (vb * k) + ac * (vc * k)
}

/// How far the nearest surface is.
pub fn far(p: Vec3, tris: &[Tri]) -> f32 {
    tris.iter().map(|t| p.distance_squared(nearest(p, *t))).fold(f32::MAX, f32::min).sqrt()
}

/// Whether a point is inside of closed things: how much of the sky around it they cover.
#[cfg(test)]
pub fn inside(p: Vec3, tris: &[Tri]) -> bool {
    let sum: f32 = tris
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|q| q - p);
            let (x, y, z) = (a.length(), b.length(), c.length());
            2.0 * a.dot(b.cross(c)).atan2(x * y * z + a.dot(b) * z + b.dot(c) * x + c.dot(a) * y)
        })
        .sum();
    sum.abs() > std::f32::consts::TAU
}

/// The things close to a point, so there is less to look through.
fn around(tris: &[Tri], at: Vec3, r: f32) -> Vec<Tri> {
    tris.iter().filter(|t| at.distance_squared(nearest(at, **t)) < r * r).copied().collect()
}

/// A hand that holds something, in the same space as the thing.
#[derive(Clone, Debug)]
pub struct Hold {
    /// Where each part of the hand goes: the palm, then three for each finger.
    pub palm: Mat4,
    pub fingers: [[Mat4; 3]; 5],
    /// The same with the fingers open, for a thing that is in the air. Nothing is thrown yet.
    #[allow(dead_code)]
    pub open: [[Mat4; 3]; 5],
    pub wrist: Vec3,
    /// The middle of what it holds.
    pub at: Vec3,
}

/// How a kind of hold is, before anything of `Grip` changes it: where the palm sits, how far the wrist is turned
/// back, and how much the fingers close at most.
fn kind(name: &str, left: bool) -> (Vec3, f32, f32) {
    let side = if left { -1.0 } else { 1.0 };
    match name {
        "under" => (Vec3::new(side * 0.25, -1.0, 0.0), 30.0, 1.0),
        "over" => (Vec3::new(side * 0.25, 1.0, 0.0), 20.0, 1.0),
        "cord" => (Vec3::new(0.0, 1.0, 0.45), 0.0, 0.9),
        "grip" => (Vec3::new(side, 0.30, 0.0), 38.0, 1.0),
        _ => (Vec3::new(side, -0.45, 0.0), 40.0, 1.0),
    }
}

pub fn hold(g: &Glove, grip: &Grip, left: bool, thing: &[Tri]) -> Hold {
    let sort = grip.kind.as_deref().unwrap_or("around");
    let (palm, tilt, most) = kind(sort, left);
    let at = Vec3::from(grip.at.unwrap_or_default());
    let a = Vec3::from(grip.along.unwrap_or([0.0, 0.0, -1.0])).normalize_or(Vec3::NEG_Z);
    let out = grip.palm.map_or(palm, Vec3::from);
    let out = (out - a * out.dot(a)).normalize_or(a.any_orthonormal_vector());
    let tris = around(thing, at, 0.26);

    // The first finger to the front, the palm to the thing. A left hand is a right one in a mirror.
    let n = -out;
    let fingers = if left { a.cross(n) } else { n.cross(a) };
    let q = grip.tilt.unwrap_or(tilt).to_radians();
    let (x, y) = (a * q.cos() - fingers * q.sin(), fingers * q.cos() + a * q.sin());
    // How thick it is on the side of the thumb, so that the thumb has room.
    let thick = (0..5).filter_map(|i| ray(at + a * (i as f32 - 2.0) * 0.012 - fingers * 0.2, fingers, &tris)).fold(0.2, f32::min);
    let middle = (0.2 - thick - 0.007).clamp(0.010, 0.045);
    let frame = |off: f32| Mat4::from_mat3(Mat3::from_cols(x, y, n)).with_at(at + out * off - y * middle);
    // In from outside until the palm touches.
    let spots: Vec<Vec3> = (0..5).flat_map(|i| (0..5).map(move |j| (i, j))).map(|(i, j)| Vec3::new((i as f32 / 2.0 - 1.0) * g.palm[0] * 0.8, (j as f32 / 2.0 - 1.0) * g.palm[1] * 0.85, 0.0)).collect();
    let mut off = 0.20;
    for _ in 0..60 {
        let m = frame(off);
        let gap = spots.iter().map(|s| far(m.transform_point3(*s), &tris)).fold(f32::MAX, f32::min);
        if gap < 0.0008 || off < -0.05 {
            break;
        }
        off -= gap.min(0.25);
    }
    let palm = frame(if off < -0.05 { 0.02 } else { off });
    let mut done: Vec<[Mat4; 3]> = vec![];
    for (i, b) in g.bones().into_iter().enumerate() {
        let near = around(&tris, palm.transform_point3(b.at.into()), b.long.iter().sum::<f32>() + b.thick * 2.0);
        let reach = grip.finger.filter(|_| i == 0).and_then(|t| point(b, &palm, t.into(), &near));
        done.push(reach.unwrap_or_else(|| close(b, &palm, &near, most)));
    }
    let ease = |b: &Bone| b.bent([b.bend[0] * 0.22, b.bend[1] * 0.38, b.bend[2] * 0.40].map(f32::to_radians)).map(|m| palm * m);
    let rest = g.bones().map(|b| b.bent([0.0; 3]).map(|m| m.inverse()));
    let whole = |f: [[Mat4; 3]; 5]| std::array::from_fn(|i| std::array::from_fn(|k| f[i][k] * rest[i][k]));
    Hold { palm, fingers: whole(done.try_into().unwrap()), open: whole(g.bones().map(ease)), wrist: palm.transform_point3(g.wrist.into()), at }
}

/// Along a line, the first thing it meets.
fn ray(from: Vec3, way: Vec3, tris: &[Tri]) -> Option<f32> {
    tris.iter()
        .filter_map(|[a, b, c]| {
            let (e, f) = (*b - *a, *c - *a);
            let h = way.cross(f);
            let d = e.dot(h);
            if d.abs() < 1e-10 {
                return None;
            }
            let s = from - *a;
            let u = s.dot(h) / d;
            let q = s.cross(e);
            let w = way.dot(q) / d;
            (u >= 0.0 && w >= 0.0 && u + w <= 1.0).then_some(f.dot(q) / d).filter(|t| *t > 0.0)
        })
        .reduce(f32::min)
}

/// How much room there is around a finger. Less than nothing if it's in something.
fn room(b: &Bone, parts: &[Mat4; 3], from: usize, tris: &[Tri]) -> f32 {
    (from..3)
        .flat_map(|i| [0.35, 0.7, 1.0].map(|t| (i, t)))
        .map(|(i, t)| far(parts[i].transform_point3(Vec3::Y * b.long[i] * t), tris) - b.thick * (0.98 - 0.06 * (i as f32 + t)))
        .fold(f32::MAX, f32::min)
}

fn close(b: &Bone, palm: &Mat4, tris: &[Tri], most: f32) -> [Mat4; 3] {
    let put = |a: [f32; 3]| b.bent(a).map(|m| *palm * m);
    let mut a = [-0.45, 0.0, 0.0];
    // Something is in the way already: open wider.
    while a[0] > -2.0 && room(b, &put(a), 0, tris) < 0.0 {
        a[0] -= 0.06;
    }
    for i in 0..3 {
        let end = b.bend[i].to_radians() * most;
        let lever: f32 = b.long[i..].iter().sum();
        loop {
            let left = room(b, &put(a), i, tris);
            if left < 0.0006 || a[i] >= end {
                break;
            }
            a[i] = (a[i] + (left / lever).clamp(0.012, 0.25)).min(end);
        }
    }
    put(a)
}

/// Bends a finger so that its tip is at a point, around whatever is between.
fn point(b: &Bone, palm: &Mat4, to: Vec3, tris: &[Tri]) -> Option<[Mat4; 3]> {
    let from = palm.transform_point3(b.at.into());
    let d = to - from;
    let long: f32 = b.long.iter().sum();
    if d.length() > long * 1.25 {
        return None;
    }
    let way = d.normalize_or_zero();
    let chain = |bend: f32, side: Vec3| {
        // Three parts, each turned by the same angle, then turned as a whole so the end is right.
        let dirs = [0.0, bend, bend * 2.0].map(|q: f32| (q.cos(), q.sin()));
        let end = dirs.iter().zip(b.long).fold((0.0, 0.0), |e, (d, l)| (e.0 + d.0 * l, e.1 + d.1 * l));
        let turn = f32::atan2(end.1, end.0);
        (f32::hypot(end.0, end.1), dirs.map(|(c, s)| way * (c * turn.cos() + s * turn.sin()) - side * (s * turn.cos() - c * turn.sin())))
    };
    let (mut low, mut high) = (0.0, 1.5);
    for _ in 0..22 {
        let mid = (low + high) * 0.5;
        if chain(mid, Vec3::ZERO).0 > d.length() { low = mid } else { high = mid }
    }
    let back = palm.transform_vector3(Vec3::NEG_Z).normalize();
    let u = (back - way * back.dot(way)).normalize_or(way.any_orthonormal_vector());
    let w = way.cross(u);
    (0..32)
        .map(|k| {
            let q = k as f32 / 32.0 * std::f32::consts::TAU;
            let side = u * q.cos() + w * q.sin();
            let mut at = from;
            let parts: [Mat4; 3] = {
                let dirs = chain(low, side).1;
                std::array::from_fn(|i| {
                    let y = dirs[i].normalize_or(way);
                    let z = (-side - y * -side.dot(y)).normalize_or(y.any_orthonormal_vector());
                    let m = Mat4::from_mat3(Mat3::from_cols(y.cross(z), y, z)).with_at(at);
                    at += y * b.long[i];
                    m
                })
            };
            (room(b, &parts, 0, tris).min(0.002) + 0.0015 * side.dot(back), parts)
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|p| p.1)
}

/// Something round to hold, when there is nothing there yet: the loops of a cord.
pub fn bar(at: Vec3, along: Vec3, r: f32) -> Vec<Tri> {
    let a = along.normalize_or(Vec3::X);
    let (u, w) = a.any_orthonormal_pair();
    let p = |i: usize, t: f32| { let q = i as f32 / 10.0 * std::f32::consts::TAU; at + a * t + (u * q.cos() + w * q.sin()) * r };
    (0..10).flat_map(|i| [[p(i, -0.15), p(i + 1, -0.15), p(i + 1, 0.15)], [p(i, -0.15), p(i + 1, 0.15), p(i, 0.15)]]).collect()
}

/// The surfaces of every model, by its name and piece.
#[derive(Default)]
pub struct Surfaces(pub BTreeMap<String, Vec<(String, Vec<Tri>)>>);

impl Surfaces {
    /// A weapon with everything on it, in its own space.
    pub fn weapon(&self, mounts: &Mounts, name: &str, parts: &[String]) -> Vec<Tri> {
        let w = mounts.weapon(name);
        let mut out = vec![];
        for (piece, tris) in w.bare.models.iter().filter_map(|m| self.0.get(m)).flatten() {
            if !w.hides(parts, piece) {
                out.extend(tris);
            }
        }
        for on in w.on(parts, false).iter().filter(|on| on.seat != "Tip") {
            let m = Mat4::from_scale_rotation_translation(Vec3::splat(on.size), turned(on.piece.turn), on.at);
            for (_, tris) in self.0.get(&on.piece.file).into_iter().flatten() {
                out.extend(tris.iter().map(|t| t.map(|p| m.transform_point3(p))));
            }
        }
        out
    }
}

/// Where hands go on a weapon nobody wrote grips for: behind the middle, and further ahead from below if it's long.
pub fn guess(thing: &[Tri]) -> BTreeMap<String, Grip> {
    let (low, high) = thing.iter().flatten().fold((Vec3::MAX, Vec3::MIN), |b, p| (b.0.min(*p), b.1.max(*p)));
    let long = high.z - low.z;
    // The middle of what is there at this length.
    let at = |t: f32| {
        let z = high.z - long * t;
        let (l, h) = thing.iter().flatten().filter(|p| (p.z - z).abs() < long * 0.06).fold((Vec3::MAX, Vec3::MIN), |b, p| (b.0.min(*p), b.1.max(*p)));
        if l.x > h.x { [0.0, 0.0, z] } else { [(l.x + h.x) * 0.5, (l.y + h.y) * 0.5, z] }
    };
    let grip = |t: f32, kind: &str| Grip { at: Some(at(t)), kind: Some(kind.into()), ..Default::default() };
    let mut out = BTreeMap::from([("right".to_string(), grip(0.28, "around"))]);
    if long > 0.6 {
        out.insert("left".into(), grip(0.66, "under"));
    }
    out
}

/// You, standing at the origin and looking to -z: how far your front comes out, so nothing is held inside of you.
pub struct Body {
    #[cfg(test)]
    pub tris: Vec<Tri>,
    front: Vec<f32>,
}
const CELL: f32 = 0.025;
const WIDE: usize = 80;

impl Body {
    pub fn new(tris: Vec<Tri>) -> Body {
        let mut front = vec![0.0f32; WIDE * WIDE];
        for [a, b, c] in &tris {
            let n = ((a.distance(*b).max(a.distance(*c)).max(b.distance(*c)) / CELL * 1.5) as usize).clamp(1, 60);
            for i in 0..=n {
                for j in 0..=n - i {
                    let p = *a + (*b - *a) * (i as f32 / n as f32) + (*c - *a) * (j as f32 / n as f32);
                    if let Some(k) = Self::cell(p.x, p.y) {
                        front[k] = front[k].min(p.z);
                    }
                }
            }
        }
        Body {
            front,
            #[cfg(test)]
            tris,
        }
    }
    fn cell(x: f32, y: f32) -> Option<usize> {
        let (i, j) = ((x / CELL + WIDE as f32 * 0.5).floor(), (y / CELL).floor());
        (i >= 0.0 && j >= 0.0 && (i as usize) < WIDE && (j as usize) < WIDE).then(|| j as usize * WIDE + i as usize)
    }
    /// How far these points have to go to -z until they are in front of you.
    pub fn push(&self, points: impl Iterator<Item = Vec3>) -> f32 {
        points.filter_map(|p| Some(p.z - self.front[Self::cell(p.x, p.y)?] + 0.025)).fold(0.0, f32::max)
    }
}

/// How you hold something out to show it, for any weapon: across the chest with two hands, or out to your side with one.
/// The side you always see in your own hand faces out, so x is in a mirror.
pub fn present(body: &Body, thing: &[Tri], right: Vec3, left: Option<Vec3>) -> Mat4 {
    let size = 1.02;
    let (way, middle, lean) = match left {
        Some(_) => (Vec3::new(-0.97, 0.13, -0.16), Vec3::new(0.09, 1.03, -0.36), -0.16),
        None => (Vec3::new(-0.92, 0.30, -0.16), Vec3::new(0.30, 1.05, -0.36), 0.0),
    };
    let f = way.normalize();
    let r = f.cross(Vec3::Y).normalize();
    // From below a little, so that you also see its top.
    let u = Quat::from_axis_angle(f, lean) * r.cross(f);
    let turn = Mat3::from_cols(-f.cross(u), u, -f) * size;
    let at = middle - turn * left.map_or(right, |l| (l + right) * 0.5);
    let push = body.push(thing.iter().flatten().map(|p| turn * *p + at)).min(0.40);
    Mat4::from_mat3(turn).with_at(at - Vec3::Z * push)
}

/// You without your arms, as tall as you are on the stage.
pub fn you(files: &crate::files::Files) -> Result<Body, String> {
    use crate::models::{Model, NECK, PERSON_HEIGHT};
    let s = 1.95 / PERSON_HEIGHT;
    let mut tris = vec![];
    for (name, at) in [("body_2", Vec3::ZERO), ("head_2", NECK)] {
        for (_, t) in Model::read(files, name)?.surfaces() {
            tris.extend(t.into_iter().map(|t| t.map(|p| (p + at) * s)));
        }
    }
    Ok(Body::new(tris))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::Files;
    use crate::models::Model;
    use std::path::Path;

    /// How deep points are inside of something, at most.
    fn deep(points: &[Vec3], tris: &[Tri]) -> f32 {
        let (low, high) = tris.iter().flatten().fold((Vec3::MAX, Vec3::MIN), |b, p| (b.0.min(*p), b.1.max(*p)));
        points.iter().filter(|p| p.cmpge(low).all() && p.cmple(high).all() && inside(**p, tris)).map(|p| far(*p, tris)).fold(0.0, f32::max)
    }
    fn points(tris: &[Tri]) -> Vec<Vec3> {
        let mut p: Vec<Vec3> = tris.iter().flatten().copied().collect();
        p.sort_by(|a, b| (a.x, a.y, a.z).partial_cmp(&(b.x, b.y, b.z)).unwrap());
        p.dedup();
        p
    }

    /// Every weapon with every part, held and shown: no hand goes into the weapon, no weapon into you, and the hands
    /// touch what they hold. A new weapon or part is measured too, without a word here.
    /// `cargo test --release -p game hands -- --nocapture` prints the numbers, in millimetres.
    #[test]
    fn hands_hold_every_weapon() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let data = sim::data::Data::load(&root).unwrap();
        let files = Files::new(&root, &data.mods);
        let mounts = Mounts::load(&data.raw).unwrap();
        let bones: Glove = data.raw["hands"]["glove"].clone().try_into().unwrap();
        let glove = Model::read(&files, "glove").unwrap().surfaces();
        let body = you(&files).unwrap();
        let mut surfaces = Surfaces::default();
        for w in mounts.0.values() {
            for f in w.bare.models.iter().chain(w.parts.values().flat_map(|p| p.hand.iter().map(|q| &q.file))) {
                surfaces.0.insert(f.clone(), Model::read(&files, f).unwrap().surfaces());
            }
        }
        println!("{:42} {:>6} {:>6} {:>6} {:>6}", "", "right", "left", "gap", "body");
        let mut jobs: Vec<(&String, &crate::mounted::Weapon, Vec<String>)> = vec![];
        for (name, w) in &mounts.0 {
            let mut sets: Vec<Vec<String>> = vec![vec![]];
            // Floating pieces are not held, so they are not measured with the hands.
            sets.extend(w.parts.iter().filter(|(_, p)| !p.float).map(|(k, _)| vec![k.clone()]));
            // A few with a part in every place.
            for k in 0..5 {
                let mut full: Vec<String> = vec![];
                for place in w.places.keys() {
                    let here: Vec<&String> = w.parts.iter().filter(|p| !p.1.float && p.1.place == *place).map(|p| p.0).collect();
                    if !here.is_empty() {
                        full.extend(here.get(k % here.len()).map(|s| s.to_string()));
                    }
                }
                // Whatever you picked up first.
                sets.push(full.iter().rev().cloned().collect());
                sets.push(full);
            }
            sets.dedup();
            jobs.extend(sets.into_iter().map(|s| (name, w, s)));
        }
        let (next, bad) = (std::sync::atomic::AtomicUsize::new(0), std::sync::Mutex::new(vec![]));
        let measure = || {
            while let Some((name, w, parts)) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                let name = name.as_str();
                let thing = surfaces.weapon(&mounts, name, parts);
                for shown in [false, true] {
                    let guess = if w.grips.is_empty() { guess(&thing) } else { BTreeMap::new() };
                    let one = |hand: &str| {
                        let g = w.grip(parts, hand).or_else(|| guess.get(hand).cloned())?;
                        let h = hold(&bones, &if shown { g.mirrored() } else { g }, (hand == "left") != shown, &thing);
                        let mut depth = 0.0f32;
                        for (piece, tris) in &glove {
                            let m = piece.rsplit_once('_').map_or(h.palm, |(f, k)| h.fingers[FINGERS.iter().position(|n| *n == f).unwrap()][k.parse::<usize>().unwrap()]);
                            let at: Vec<Tri> = tris.iter().map(|t| t.map(|p| m.transform_point3(p))).collect();
                            let d = deep(&points(&at), &around(&thing, h.at, 0.35));
                            if d > 0.008 {
                                println!("{hand} {piece}: {:.1}", d * 1000.0);
                            }
                            depth = depth.max(d);
                        }
                        // The palm and the last part of every finger but the first one.
                        let palm = (0..25).map(|i| h.palm.transform_point3(Vec3::new((i / 5) as f32 * 0.024 - 0.048, (i % 5) as f32 * 0.019 - 0.038, 0.0))).map(|p| far(p, &thing)).fold(f32::MAX, f32::min);
                        Some((depth, palm, h.at))
                    };
                    let (r, l) = (one("right"), one("left"));
                    let mut into = 0.0;
                    if shown && name != "candle" {
                        let m = present(&body, &thing, r.map_or(Vec3::ZERO, |h| h.2), l.map(|h| h.2));
                        let at: Vec<Vec3> = points(&thing).into_iter().map(|p| m.transform_point3(p)).collect();
                        into = deep(&at, &body.tris);
                    }
                    let mm = |v: Option<f32>| v.map_or("-".into(), |v| format!("{:.1}", v * 1000.0));
                    let gap = r.map_or(0.0, |h| h.1).max(l.map_or(0.0, |h| h.1));
                    let label = format!("{name} {}{}", if shown { "shown " } else { "" }, parts.join(" "));
                    println!("{label:42} {:>6} {:>6} {:>6.1} {:>6.1}", mm(r.map(|h| h.0)), mm(l.map(|h| h.0)), gap * 1000.0, into * 1000.0);
                    if r.into_iter().chain(l).any(|h| h.0 > 0.008) || gap > 0.006 || into > 0.004 {
                        bad.lock().unwrap().push(label);
                    }
                }
            }
        };
        std::thread::scope(|s| (0..4).for_each(|_| drop(s.spawn(measure))));
        let bad = bad.into_inner().unwrap();
        assert!(bad.is_empty(), "these are not held well: {bad:#?}");
    }
}
