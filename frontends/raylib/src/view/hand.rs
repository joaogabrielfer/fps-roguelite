//! Your hands, what they hold and what sits on it, in your own eyes and seen from outside.
//! data/mounts.toml says which model a part is and where it goes.

use super::*;
use crate::grasp::{self, Body, FINGERS, Glove, Hold, Surfaces};
use crate::mounted::{Cord, Grip, Mounts, On, Weapon, turned};
use crate::models::Model;
use super::fists::Fist;
use super::six::Loosely;
use super::outside::Name;

pub mod fallen;

/// Models that are drawn together, and where.
type Set<'a> = Vec<(&'a Mesh, Mat4)>;

/// Where the elbow goes between a shoulder and a wrist, and which way it really points.
fn elbow(from: Vec3, to: Vec3, out: Vec3, size: f32) -> (Vec3, Vec3) {
    let d = to - from;
    let long = (0.37 * size).max(d.length() * 0.5 + 0.004 * size);
    let out = (out - d * out.dot(d) / d.length_squared().max(1e-9)).normalize_or(Vec3::NEG_Y);
    (from + d * 0.5 + out * (long * long - d.length_squared() * 0.25).max(0.0).sqrt(), out)
}

/// One hand that holds something, in the space of what it holds.
struct Hand {
    closed: Mesh,
    wrist: Vec3,
}

/// Both hands on a weapon with these parts. In a mirror for showing it.
struct Fit {
    weapon: String,
    parts: Vec<String>,
    shown: bool,
    right: Option<Hand>,
    left: Option<Hand>,
    /// Where you stand when you show it.
    present: Mat4,
}

/// Everything a weapon can wear, and the hands that hold it.
pub struct Kit {
    mounts: Mounts,
    pub(super) models: BTreeMap<String, Vec<(String, Mesh)>>,
    surfaces: Surfaces,
    body: Body,
    glove: Model,
    bones: Glove,
    /// Hands that were worked out already. The newest is last.
    fits: Vec<Fit>,
    candle: Option<Hand>,
    cord: Hand,
}

impl Kit {
    pub fn new(sim: &Sim, files: &Files) -> Result<Kit, String> {
        let mounts = Mounts::load(&sim.data.raw)?;
        let mut surfaces = Surfaces::default();
        let mut models = BTreeMap::new();
        let strung = |p: &crate::mounted::Part| p.cord.iter().filter_map(|c| Some(c.strung.as_ref()?.file.clone())).collect::<Vec<_>>();
        // The one thing that leaves the weapon.
        models.insert("on_grapnel".to_string(), models::pieces(files, "on_grapnel")?);
        for w in mounts.0.values() {
            for file in w.bare.models.iter().chain(&w.bare.left).cloned().chain(w.parts.values().flat_map(|p| p.hand.iter().map(|q| q.file.clone()).chain(p.left.iter().map(|q| q.file.clone())).chain(strung(p)))) {
                if !models.contains_key(&file) {
                    surfaces.0.insert(file.clone(), Model::read(files, &file)?.surfaces());
                    models.insert(file.clone(), models::pieces(files, &file)?);
                }
            }
        }
        let bones = sim.data.raw.get("hands").and_then(|h| h.get("glove")).ok_or("data/hands.toml has no [glove]")?.clone().try_into().map_err(|e| format!("hands: {e}"))?;
        let glove = Model::read(files, "glove")?;
        let cord = hand(&glove, &grasp::hold(&bones, &loops(), true, &grasp::bar(Vec3::ZERO, Vec3::X, 0.015)));
        let mut kit = Kit { mounts, models, surfaces, body: grasp::you(files)?, glove, bones, fits: vec![], candle: None, cord };
        kit.candle = kit.fit("candle", &[], false).left;
        for (name, _) in kit.mounts.0.iter().filter(|(_, w)| w.grips.is_empty() && !w.pair()) {
            eprintln!("mounts: {name} has no [{name}.grips], so your hands go where they seem to fit");
        }
        Ok(kit)
    }
    /// Works out how your hands hold a weapon. This takes a moment, so it's kept.
    fn fit(&self, weapon: &str, parts: &[String], shown: bool) -> Fit {
        let w = self.mounts.weapon(weapon);
        if w.pair() {
            return Fit { weapon: weapon.into(), parts: parts.to_vec(), shown, right: None, left: None, present: View::fists_shown()[0] };
        }
        let thing = self.surfaces.weapon(&self.mounts, weapon, parts);
        let guess = if w.grips.is_empty() { grasp::guess(&thing) } else { BTreeMap::new() };
        let one = |name: &str| {
            let grip = w.grip(parts, name).or_else(|| guess.get(name).cloned())?;
            Some(grasp::hold(&self.bones, &if shown { grip.mirrored() } else { grip }, (name == "left") != shown, &thing))
        };
        let (right, left) = (one("right"), one("left"));
        let present = grasp::present(&self.body, &thing, right.as_ref().map_or(Vec3::ZERO, |h| h.at), left.as_ref().map(|h| h.at));
        let made = |h: Option<Hold>| h.map(|h| hand(&self.glove, &h));
        Fit { weapon: weapon.into(), parts: parts.to_vec(), shown, right: made(right), left: made(left), present }
    }
    /// Makes sure that `held` finds something.
    pub(super) fn ready(&mut self, sim: &Sim, shown: bool) {
        let Some(def) = sim.weapon() else { return };
        let parts = sim.run.as_ref().map_or(&[][..], |r| &r.parts);
        if self.held(&def.model, parts, shown).is_none() {
            let fit = self.fit(&def.model, parts, shown);
            self.fits.push(fit);
            if self.fits.len() > 6 {
                self.fits.remove(0);
            }
        }
    }
    fn held(&self, weapon: &str, parts: &[String], shown: bool) -> Option<&Fit> {
        self.fits.iter().find(|f| f.shown == shown && f.weapon == weapon && f.parts == parts)
    }
    /// One for each hand?
    pub(super) fn pair(&self, name: &str) -> bool {
        self.weapon(name).pair()
    }
    fn weapon(&self, name: &str) -> &Weapon {
        self.mounts.weapon(name)
    }
}

/// The glove with every finger where it belongs.
fn hand(glove: &Model, h: &Hold) -> Hand {
    let pose = |f: &[[Mat4; 3]; 5]| {
        glove.posed(|name| {
            let finger = name.rsplit_once('_').and_then(|(f, k)| Some((FINGERS.iter().position(|n| *n == f)?, k.parse::<usize>().ok()?.min(2))));
            finger.map_or(h.palm, |(i, k)| f[i][k])
        })
    };
    Hand { closed: pose(&h.fingers), wrist: h.wrist }
}
/// How your left hand holds the loops of a cord. They go from side to side in it.
fn loops() -> Grip {
    Grip { along: Some([1.0, 0.0, 0.0]), kind: Some("cord".into()), ..Default::default() }
}

/// Where your sleeve goes into an iron cuff.
const WRIST: Vec3 = Vec3::new(0.0, 0.0, 0.190);

/// The weapon as it's held right now.
struct Gun<'a> {
    name: &'a str,
    /// The parts on it.
    parts: &'a [String],
    to_world: Mat4,
    /// How large `to_world` makes a metre.
    unit: f32,
    /// It's the one on your left hand.
    left: bool,
    /// How far the wood slid back.
    slid: f32,
    /// How far through a reload, 0 to 1.
    reload: f32,
    /// What swings, turns and falls on it.
    loosely: Loosely,
}

/// You showing what you have.
struct Shown {
    to_world: Mat4,
    unit: f32,
    line: Vec<Vec3>,
    /// Your other hand, if it holds the cord.
    left: Option<Mat4>,
    /// The iron ball, if that's what hangs on it. It stands next to your foot.
    ball: Option<Vec3>,
    /// Where every place is.
    places: Vec<(String, Vec3)>,
}

/// Something that points along `d`, like the weapon points to -z.
pub(super) fn along(d: Vec3, up: Vec3) -> Mat4 {
    let z = -d.normalize_or(Vec3::NEG_Z);
    let x = up.cross(z).normalize_or(z.any_orthonormal_vector());
    Mat4::from_cols(x.extend(0.0), z.cross(x).extend(0.0), z.extend(0.0), Vec3::ZERO.extend(1.0))
}

/// The cord at your side, from the end of the handle, in metres. `tail` is 0, or 1 and -1 for the ones next to it.
fn coil(c: &Cord, start: Vec3, tail: f32, lag: f32) -> Vec<Vec3> {
    if c.stiff > 0.0 {
        // A stick, that bends a little when you turn.
        return (0..=14).map(|i| i as f32 / 14.0).map(|t| start + Vec3::new(lag * t * t * 0.04, 0.02 * t, -c.stiff * t)).collect();
    }
    let r = 0.080 * c.wide;
    let mid = start + Vec3::new(-0.030, -r * 1.05, -0.020);
    let loops = c.loops.max(1.0).floor() + 0.70;
    let n = (loops * 11.0) as usize;
    let mut p = vec![start, start + Vec3::new(0.0, 0.012, -0.030)];
    for i in 0..=n {
        let u = i as f32 / n as f32;
        let a = FRAC_PI_2 - u * loops * TAU;
        let r = r * (1.0 - 0.10 * u * loops.min(3.0) / 3.0) * (1.0 + 0.05 * (u * 37.0).sin());
        let low = (1.0 - a.sin()) * 0.5;
        p.push(mid + Vec3::new(a.cos() * r * 0.92 + lag * low * 0.05, a.sin() * r, (u - 0.5) * 0.045 * loops.min(3.0) / 2.0));
    }
    // It lets go on the left, and the end bows down there where you can see it.
    let from = *p.last().unwrap();
    let out = Vec3::new(-0.115, -0.035, -0.055) + Vec3::new(tail * 0.030, tail * 0.075, tail * -0.02);
    for i in 1..=7 {
        let t = i as f32 / 7.0;
        p.push(from + out * t + Vec3::new(lag * t * 0.05, (t * PI).sin() * (0.050 + tail * 0.012), 0.0));
    }
    p
}

impl View {
    pub(super) fn weapon_parts<'a>(&self, sim: &'a Sim) -> &'a [String] {
        sim.run.as_ref().map_or(&[], |r| &r.parts)
    }

    /// The weapon and everything on it, but not the cord and not your hands.
    fn armed<'a>(&'a self, w: &Gun, sim: &Sim, set: &mut Set<'a>) {
        let wear = self.kit.weapon(w.name);
        let slid = w.to_world * Mat4::from_translation(Vec3::Z * w.slid);
        // With one for each hand, each carries only the parts that sit on it.
        let parts: Vec<String> = if wear.pair() {
            w.parts
                .iter()
                .filter(|id| {
                    let place = sim.run.as_ref().and_then(|r| r.slot_of(&sim.data, id)).or_else(|| wear.parts.get(*id).map(|p| p.place.clone())).unwrap_or_default();
                    wear.places.get(&place).is_some_and(|p| p.both || p.left == w.left)
                })
                .cloned()
                .collect()
        } else {
            w.parts.to_vec()
        };
        for (name, m) in if w.left { &wear.bare.left } else { &wear.bare.models }.iter().filter_map(|m| self.kit.models.get(m)).flatten() {
            if !wear.hides(&parts, name) {
                set.push((m, if wear.bare.slides.contains(name) { slid } else { w.to_world * w.loosely.moves(wear, name, false) }));
            }
        }
        let spots = sim.run.as_ref().map(|r| &r.spots);
        for on in wear.on_side(&parts, spots, false, w.left) {
            if wear.bare.cord && on.seat == "Tip" || on.piece.loaded && sim.arms.loaded == 0 || self.grapple.is_some() && on.piece.file == "on_reverse_choke" || self.catch.out() && on.piece.file == "on_claw_finger" {
                continue;
            }
            let moves = w.loosely.moves(wear, on.piece.with.as_ref().unwrap_or(&wear.parts[on.part].place), true);
            let mut pose = moves * self.sits(&on, w.reload, sim);
            if on.piece.file == "on_glass_eye_ball"
                && sim.run.as_ref().is_some_and(|r| r.weapon == sim.arms.weapon && r.part("glass_eye"))
                && let Some(id) = sim.arms.six.eye
                && let Some(e) = sim.enemy(id).filter(|e| e.alive())
            {
                // The ball looks to -z when it isn't turned: turn it to the one the eye watches.
                let mid = e.middle(&sim.data.enemies[&e.kind]);
                let local = w.to_world.inverse().transform_point3(mid);
                let (scale, rot, at) = pose.to_scale_rotation_translation();
                let to = local - at;
                if to.length_squared() > 1e-8 {
                    let delta = Quat::from_rotation_arc(rot * Vec3::NEG_Z, to.normalize());
                    pose = Mat4::from_scale_rotation_translation(scale, delta * rot, at);
                }
            }
            if on.piece.file == "on_lazy_susan_shell"
                && let Some(def) = sim.weapon()
            {
                // One for every shell that is left, and the next one that you put on it.
                let shells = self.susan.shells(&sim.arms, def.magazine, def.by_one, self.six.fed);
                for (_, m) in self.kit.models.get(&on.piece.file).into_iter().flatten() {
                    set.extend(shells.iter().map(|at| (m, w.to_world * pose * *at)));
                }
                continue;
            }
            let flip = if on.flip { Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0)) } else { Mat4::IDENTITY };
            for (_, m) in self.kit.models.get(&on.piece.file).into_iter().flatten() {
                set.push((m, w.to_world * pose * flip));
            }
        }
    }
    /// A hand on something, and the arm that reaches for it from the shoulder.
    fn holding<'a>(&'a self, h: &'a Hand, at: Mat4, shoulder: Vec3, out: Vec3, size: f32, set: &mut Set<'a>) {
        set.push((&h.closed, at));
        self.reach(shoulder, at.transform_point3(h.wrist), out, size, set);
    }
    /// An arm from the shoulder to a wrist. The elbow goes to where `out` points.
    fn reach<'a>(&'a self, from: Vec3, to: Vec3, out: Vec3, size: f32, set: &mut Set<'a>) {
        let (elbow, out) = elbow(from, to, out, size);
        for (m, a, b) in [(&self.held.arm[0], from, elbow), (&self.held.arm[1], elbow, to)] {
            set.push((m, Mat4::from_translation(a) * along(b - a, out) * Mat4::from_scale(Vec3::new(size, size, a.distance(b)))));
        }
        set.push((&self.held.cuff, Mat4::from_translation(to) * along(to - elbow, out) * Mat4::from_scale(Vec3::splat(size))));
    }
    /// Where a part is on the weapon at this moment.
    fn sits(&self, on: &On, reload: f32, sim: &Sim) -> Mat4 {
        // Two turns more after every attack, fast and then slower.
        let more = 2.0 * (1.0 - (-3.0 * sim.arms.since_attack.min(9.0)).exp());
        let turn = |speed: f32| if speed == 0.0 { 0.0 } else { (self.time * speed + more * speed.signum()) * TAU };
        let leap = on.piece.jump * (-(reload * 5.0)).exp() * (reload * 40.0).min(1.0) * (1.0 + 0.35 * (reload * 34.0).cos()) * (reload > 0.0) as u8 as f32;
        let roll = if on.piece.driven == "spur" { self.spur.turn * TAU } else { turn(on.piece.roll) };
        let mut face = on.turn;
        let mut at = on.at + Vec3::Y * leap;
        if on.piece.file == "on_claw_finger" {
            // Positive turns a finger out from the middle: open when nothing is caught, shut when it is.
            face = face * Quat::from_rotation_x(-0.30 + 0.85 * self.claw);
        } else if on.piece.file.starts_with("on_lazy_susan_") {
            face = on.turn * Quat::from_rotation_y(self.susan.turned());
        } else if on.piece.file == "on_giant_screw" {
            (at, face) = self.screw.sits(at, on.turn, self.time);
        }
        // The piston's rod slides out behind the elbow as steam builds, and shoots forward on the launch.
        let slide = if on.piece.driven == "piston" {
            if self.piston_armed {
                0.070 + 0.070 * (self.piston_launch / 0.07).clamp(0.0, 1.0)
            } else if self.piston_fired < 0.36 {
                let t = self.piston_fired;
                if t < 0.045 {
                    0.140 - 0.360 * (t / 0.045)
                } else {
                    let k = ((t - 0.045) / 0.315).clamp(0.0, 1.0);
                    -0.220 * (1.0 - k * k * (3.0 - 2.0 * k))
                }
            } else {
                sim.run.as_ref().map_or(0.0, |r| r.steam) * 0.045
            }
        } else {
            0.0
        };
        at += Vec3::Z * slide;
        Mat4::from_scale_rotation_translation(Vec3::splat(on.size), face, at) * Mat4::from_rotation_z(turn(on.piece.spin)) * Mat4::from_rotation_x(roll)
    }

    /// The Piston's dial, needle and steam, built on the right place of the gauntlet in your hand.
    fn piston_face(&self, m: Mat4, sim: &Sim, eye: Vec3, loose: &mut Loose) {
        let steam = sim.run.as_ref().map_or(0.0, |r| r.steam.clamp(0.0, 1.0));
        let needle = if self.piston_armed {
            1.0
        } else if self.piston_fired < 0.20 {
            1.0 - self.piston_fired / 0.20
        } else {
            steam
        };
        let smoke = if self.piston_armed {
            1.0
        } else if self.piston_fired < 0.36 {
            1.0 - self.piston_fired / 0.36
        } else {
            steam
        };
        let c = Vec3::new(0.0, 0.158, 0.095);
        let radius = 0.036;
        let at = |x: f32, z: f32, lift: f32| m.transform_point3(c + Vec3::new(x, lift, z));
        let disc = |rad: f32, lift: f32, color: Rgb, paint: Paint, loose: &mut Loose| {
            let n = 20;
            let center = at(0.0, 0.0, lift);
            for i in 0..n {
                let a0 = i as f32 / n as f32 * TAU;
                let a1 = (i + 1) as f32 / n as f32 * TAU;
                loose.tri([center, at(a0.cos() * rad, a0.sin() * rad, lift), at(a1.cos() * rad, a1.sin() * rad, lift)], color, paint);
            }
        };
        let ring = |lo: f32, hi: f32, lift: f32, color: Rgb, paint: Paint, loose: &mut Loose| {
            let n = 20;
            for i in 0..n {
                let a0 = i as f32 / n as f32 * TAU;
                let a1 = (i + 1) as f32 / n as f32 * TAU;
                loose.quad(
                    [at(a0.cos() * lo, a0.sin() * lo, lift), at(a1.cos() * lo, a1.sin() * lo, lift), at(a1.cos() * hi, a1.sin() * hi, lift), at(a0.cos() * hi, a0.sin() * hi, lift)],
                    color,
                    paint,
                );
            }
        };
        let sector = |lo: f32, hi: f32, from: f32, to: f32, lift: f32, color: Rgb, paint: Paint, loose: &mut Loose| {
            let steps = ((to - from).abs() * 0.35).ceil().max(1.0) as usize;
            for i in 0..steps {
                let a0 = (from + (to - from) * i as f32 / steps as f32).to_radians();
                let a1 = (from + (to - from) * (i + 1) as f32 / steps as f32).to_radians();
                loose.quad(
                    [at(a0.cos() * lo, a0.sin() * lo, lift), at(a1.cos() * lo, a1.sin() * lo, lift), at(a1.cos() * hi, a1.sin() * hi, lift), at(a0.cos() * hi, a0.sin() * hi, lift)],
                    color,
                    paint,
                );
            }
        };
        let bar = |a: Vec3, b: Vec3, wide: f32, lift: f32, color: Rgb, loose: &mut Loose| {
            let d = (b - a).normalize_or(Vec3::X);
            let side = Vec3::new(-d.z, 0.0, d.x) * wide * 0.5;
            let m = Mat4::from_translation(c + Vec3::Y * lift);
            let (a, b) = (m.transform_point3(a), m.transform_point3(b));
            let side = m.transform_vector3(side);
            loose.quad([a - side, a + side, b + side, b - side], color, Paint::Glow);
            loose.quad([a + side, a - side, b - side, b + side], color, Paint::Glow);
        };
        let full = needle >= 0.999;
        disc(radius + 0.004, 0.0, hex("#211611"), Paint::Glow, loose);
        disc(radius, 0.0008, hex("#d9c9a2"), Paint::Glow, loose);
        ring(radius - 0.0018, radius + 0.0005, 0.0018, hex("#b37f31"), Paint::Glow, loose);
        // The filled part of the dial.
        if needle > 0.005 {
            sector(radius * 0.76, radius * 0.89, 150.0, 150.0 + 240.0 * needle, 0.0018, if full { hex("#ffd873") } else { hex("#c9862c") }, Paint::Glow, loose);
        }
        for k in 0..=4 {
            let a = (150.0 + 60.0 * k as f32).to_radians();
            let (cx, sz) = (a.cos(), a.sin());
            let p = |r: f32| Vec3::new(cx * r, 0.0, sz * r);
            let on = full && k == 4;
            bar(p(radius * 0.90), p(radius * 0.98), 0.0038, 0.0022, if on { hex("#ffd873") } else { hex("#3b2a20") }, loose);
        }
        // The needle.
        let a = (150.0 + 240.0 * needle).to_radians();
        let tip = Vec3::new(a.cos() * radius * 0.86, 0.0, a.sin() * radius * 0.86);
        let back = Vec3::new(-a.cos() * radius * 0.20, 0.0, -a.sin() * radius * 0.20);
        bar(back, tip, 0.0080, 0.0028, hex("#21130f"), loose);
        bar(back, tip, 0.0034, 0.0034, if full { hex("#ffd873") } else { hex("#e2b96c") }, loose);
        disc(0.0072, 0.0038, hex("#21130f"), Paint::Glow, loose);
        disc(0.0038, 0.0045, hex("#d29a45"), Paint::Glow, loose);
        // Steam rising from the chimney of the part itself.
        if smoke > 0.02 {
            let k = m.transform_vector3(Vec3::Y).length().max(1e-5);
            let up = m.transform_vector3(Vec3::Y).normalize_or(Vec3::Y);
            let side = m.transform_vector3(Vec3::X).normalize_or(Vec3::X);
            let hole = m.transform_point3(Vec3::new(0.0, 0.184, 0.1675));
            let n = if smoke >= 0.999 { 9 } else { 5 };
            for i in 0..n {
                let phase = (self.time * (1.05 + 0.35 * smoke) + i as f32 / n as f32).fract();
                let drift = ((i % 3) as f32 - 1.0) * 0.005 + (i as f32 * 1.9).sin() * 0.003;
                let at = hole + up * ((0.003 + phase * (0.040 + 0.032 * smoke)) * k) + side * (drift * (0.35 + phase) * k);
                let r = (0.005 + 0.010 * phase) * (0.50 + 0.50 * smoke) * k;
                let alpha = ((1.0 - phase).powf(0.65) * (0.20 + 0.40 * smoke)).clamp(0.0, 0.65);
                let pale = if full { hex("#ffe9ba") } else { hex("#eee9df") };
                loose.thread(at, at + up * r * 1.05, r * 2.4, eye, pale, alpha * 0.55);
                loose.thread(at, at + side * r * 0.85, r * 1.9, eye, pale, alpha * 0.40);
            }
        }
    }

    /// The dead arms of Too Many Hands, floating on their own beside you.
    fn floating<'a>(&'a self, wear: &'a Weapon, sim: &Sim, parts: &[String], base: Mat4, set: &mut Set<'a>) {
        if !wear.pair() || !sim.run.as_ref().is_some_and(|r| r.part("too_many_hands")) {
            return;
        }
        let Some(p) = wear.parts.get("too_many_hands") else { return };
        let place = wear.place(parts, "Right arm", false).0;
        let lunge = (1.0 - (self.fists.copy / 0.24).clamp(0.0, 1.0)) * 0.10;
        for (i, piece) in p.hand.iter().enumerate() {
            let sway = (self.time * 1.5 + i as f32 * 1.8).sin() * 0.045;
            let bob = (self.time * 1.9 + i as f32 * 2.3).sin() * 0.012;
            let at = place + Vec3::from(piece.at) + Vec3::new(sway * 0.5, bob + lunge * 0.15, -lunge);
            let turn = turned(piece.turn) * Quat::from_euler(EulerRot::YXZ, sway, 0.0, 0.0);
            let m = base * Mat4::from_scale_rotation_translation(Vec3::splat(piece.size), turn, at);
            for (_, mesh) in self.kit.models.get(&piece.file).into_iter().flatten() {
                set.push((mesh, m));
            }
        }
    }

    /// The whip while you spin: stretched out as far as it hits, bent back by the turn, with a streak behind its end.
    #[allow(clippy::too_many_arguments)]
    fn whirl<'a>(&'a self, (wear, parts): (&Weapon, &[String]), hand: Vec3, feet: Vec3, yaw: f32, far: f32, unit: f32, l: &mut Loose, set: &mut Set<'a>) {
        let near = flat(hand - feet).length();
        let at = |u: f32, late: f32| {
            let out = near + (far - near).max(0.0) * u;
            let wave = (u * 7.0 - self.time * 16.0).sin() * 0.10 * u;
            feet + look_dir(yaw - 1.5 * u * u - late, 0.0) * out + Vec3::Y * (hand.y - feet.y + wave - 0.25 * u)
        };
        let tails = wear.cord(parts).tails.clamp(1, 3);
        for tail in [0.0, 1.0, -1.0].into_iter().take(tails) {
            let line: Vec<Vec3> = (0..=22)
                .map(|i| {
                    let u = i as f32 / 22.0;
                    if i == 0 { hand } else { at(u, 0.0) + Vec3::Y * tail * 0.35 * (u - 0.6).max(0.0) }
                })
                .collect();
            self.cord(wear, parts, if tail == 0.0 { &line } else { &line[13..] }, unit, 3.4, 2.2, Vec3::Y, l, set);
        }
        // A flat blade of light, widest at the end of the whip.
        const STREAK: usize = 14;
        let edge = |i: usize| {
            let q = i as f32 / STREAK as f32;
            let (tip, wide) = (at(1.0, q * 2.3), 0.42 * (1.0 - q) * (1.0 - q));
            (tip, tip - flat(tip - feet).normalize_or_zero() * wide)
        };
        for i in 0..STREAK {
            let ((a, b), (c, d)) = (edge(i), edge(i + 1));
            let ink = hex(if i < 4 { "#ffe0a0" } else if i < 9 { "#c98a4a" } else { "#7a4a3a" });
            for t in [[a, b, c], [b, d, c]] {
                l.tri(t, ink, Paint::Glow);
                l.tri([t[0], t[2], t[1]], ink, Paint::Glow);
            }
        }
    }

    /// The cord of the whip along these points, with what hangs from it and what sits on its end.
    /// `unit` is a metre, and `big` makes the end larger when it's far away.
    #[allow(clippy::too_many_arguments)]
    fn cord<'a>(&'a self, wear: &Weapon, parts: &[String], line: &[Vec3], unit: f32, thick: f32, big: f32, up: Vec3, l: &mut Loose, set: &mut Set<'a>) {
        let c = wear.cord(parts);
        let n = line.len().saturating_sub(1);
        if n < 2 {
            return;
        }
        let inks: Vec<Rgb> = c.colours.iter().map(|h| hex(h)).collect();
        // A tail is thickest a little way down.
        let fat = |t: f32| 0.0098 * unit * thick * c.thick * (1.0 - t * c.thin) * if c.thick > 2.5 { 0.45 + 0.55 * (t * 7.0).min(1.0) } else { 1.0 };
        for i in 0..n {
            let (t, u) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            l.stick(line[i], line[i + 1], fat(t), fat(u), inks.get(i % inks.len().max(1)).copied().unwrap_or([90, 52, 32]), Paint::Plain);
            if let Some(k) = c.spikes.as_ref().filter(|_| i % 2 == 1 && i + 3 < n) {
                let d = (line[i + 1] - line[i]).normalize_or_zero();
                let out = (up - d * up.dot(d)).normalize_or(up);
                l.stick(line[i] + out * fat(t) * 0.4, line[i] + out * fat(t) * 2.5 + d * fat(t) * 1.2, fat(t) * 0.62, 0.0, hex(k), Paint::Plain);
            }
        }
        let at = |t: f32| {
            let f = t.clamp(0.0, 0.999) * n as f32;
            let i = f as usize;
            (line[i].lerp(line[i + 1], f - i as f32), (line[i + 1] - line[i]).normalize_or(Vec3::NEG_Z))
        };
        let (mut end, way) = (line[n], (line[n] - line[n - 1]).normalize_or(Vec3::NEG_Z));
        if let Some((s, m)) = c.strung.as_ref().and_then(|s| Some((s, &self.kit.models.get(&s.file)?.first()?.1))) {
            for &t in &s.at {
                let size = unit * s.size * big;
                if t >= 1.0 {
                    set.push((m, Mat4::from_translation(end) * along(way, up) * Mat4::from_scale(Vec3::splat(size))));
                    end += way * 0.105 * size;
                } else if s.threaded {
                    let (p, d) = at(t);
                    set.push((m, Mat4::from_translation(p) * along(d, up) * Mat4::from_scale(Vec3::splat(size))));
                } else {
                    let (p, d) = at(t);
                    // It hangs, whichever way the cord goes.
                    let d = (d - up * d.dot(up)).normalize_or(up.any_orthonormal_vector());
                    set.push((m, Mat4::from_translation(p - up * fat(t) * 0.8) * along(-up, d) * Mat4::from_scale(Vec3::splat(size))));
                }
            }
        }
        let mut bare = !wear.hides(parts, "tip");
        for on in wear.on(parts, false) {
            let Some((_, m)) = self.kit.models.get(&on.piece.file).and_then(|m| m.first()).filter(|_| on.seat == "Tip") else { continue };
            bare = false;
            set.push((m, Mat4::from_translation(end) * along(way, up) * Mat4::from_scale(Vec3::splat(unit * big)) * Mat4::from_scale_rotation_translation(Vec3::splat(on.size), on.turn, on.at)));
        }
        if bare {
            // The knot and the tuft it always had.
            let (x, y) = { let x = way.cross(up).normalize_or(way.any_orthonormal_vector()); (x, x.cross(way)) };
            let k = unit * big;
            l.stick(end - way * 0.012 * k, end + way * 0.010 * k, 0.010 * k, 0.012 * k, hex("#c0893a"), Paint::Metal);
            for i in 0..4 {
                let a = i as f32 * FRAC_PI_2 + 0.5;
                l.stick(end, end + (way * 0.075 + (x * a.cos() + y * a.sin()) * 0.026) * k, 0.0050 * k, 0.0004 * k, hex(["#a8302c", "#c94a34"][i % 2]), Paint::Plain);
            }
        }
    }

    /// The candle, standing here. `wide` is how large it is.
    pub(super) fn candle(&self, g: &Gfx, feel: &Feel, stand: Mat4, wide: f32, unit: f32, loose: &mut Loose) {
        let (full, breath) = (self.wax, self.breath(feel));
        // Fed, it swells for a moment.
        let (fat, high) = (0.50 * wide * (1.0 + self.flare * 0.22), self.high(wide));
        g.draw(&self.held.plate, stand * Mat4::from_scale(Vec3::splat(0.34 * wide)));
        let tall = TALL * self.squeeze();
        g.draw(&self.held.cage, stand * Mat4::from_scale(Vec3::new(0.62 * wide, (0.010 + tall) * wide, 0.62 * wide)));
        self.cage_top(stand, tall * wide, wide, unit, loose);
        g.draw(&self.held.wax, stand * Mat4::from_scale(Vec3::new(fat, high, fat)));
        let out = self.blaze.out.max(self.fallen.as_ref().map_or(0.0, |f| f.out));
        if full > 0.0 && out < 0.9 {
            // Fed, it leaps. Nearly out, it shrinks and grows with the light.
            let wild = (1.0 + self.flare * 0.9) * (1.0 - self.dying * 0.4) * (1.0 - out) * (1.0 + 0.95 * self.blaze.on * (1.0 + 0.12 * (self.time * 23.0).sin())) * (0.6 + 0.4 * breath.min(3.0));
            let grow = 0.44 * (0.42 + 0.58 * (full * 1.6).min(1.0)) * wild;
            let lean = Quat::from_rotation_z((self.time * 7.0).sin() * 0.12 - self.sway.0 * 1.5);
            // Hotter, and more orange than yellow, while you burn it.
            g.tint([255, 104, 20], 0.55 * self.blaze.on);
            g.draw(&self.held.flame, stand * Mat4::from_scale_rotation_translation(Vec3::new(0.30 + grow * 0.3, grow, 0.30 + grow * 0.3) * wide, lean, Vec3::Y * high));
            g.tint([0; 3], 0.0);
        }
        self.melting(stand, high, fat, wide, unit, loose);
        if self.dying > 0.0 || full <= 0.0 || out > 0.1 {
            // Smoke from a wick that wants to go out.
            for i in 0..22 {
                let t = (self.time * 0.45 + i as f32 / 22.0).fract();
                let wave = (t * 8.0 - self.time * 3.0).sin() * 0.020 * t;
                let at = stand.transform_point3(Vec3::new(wave, high + 0.035 + t * 0.17, wave * 0.6));
                let r = unit * (0.0025 + 0.0045 * t) * (1.0 - t).sqrt() * (0.5 + 0.5 * self.dying.max((full <= 0.0) as u32 as f32).max(out * 1.6));
                loose.cube(at, r, t * 5.0 + i as f32, hex("#b9aebb"), Paint::Glow);
            }
        }
    }
    /// A taller candle is drawn taller, but not by all of it, or it would stand in front of the street.
    fn squeeze(&self) -> f32 {
        (1.0 + 0.45 * (self.most - 1.0)) / self.most
    }
    /// What a taller candle adds to the cage, and how much wax makes the Neighbour go.
    fn cage_top(&self, stand: Mat4, one: f32, wide: f32, unit: f32, l: &mut Loose) {
        let r = 0.105 * 0.62 * wide;
        let at = |a: f32, y: f32, k: f32| stand.transform_point3(Vec3::new(a.cos() * r * k, y, a.sin() * r * k));
        let ring = |y: f32, thick: f32, c: Rgb, paint: Paint, l: &mut Loose| {
            for i in 0..12 {
                let q = |i: usize| i as f32 / 12.0 * TAU;
                l.stick(at(q(i), y, 1.0), at(q(i + 1), y, 1.0), unit * thick, unit * thick, c, paint);
            }
        };
        if self.most > 1.01 {
            let brass = hex("#d09a48");
            for a in [0.35, PI - 0.35] {
                l.stick(at(a, one, 1.0), at(a, one * self.most, 1.0), unit * 0.005, unit * 0.005, brass, Paint::Plain);
            }
            ring(one * self.most, 0.006, brass, Paint::Plain, l);
        }
        if let Some(goes) = self.goes_at {
            // Up to here, and they're gone.
            let shine = 0.5 + 0.5 * (self.time * 6.0).sin();
            ring(one * goes, 0.007 + 0.003 * shine, if shine > 0.5 { [255, 240, 176] } else { [255, 200, 90] }, Paint::Glow, l);
        }
    }
    /// How high the wax is right now.
    fn high(&self, wide: f32) -> f32 {
        (0.010 + self.wax * TALL * self.squeeze()) * wide * (1.0 + self.flare * 0.08)
    }
    /// Where the candle stands when it's on the weapon, and how large it is there.
    fn stand(&self, wear: &Weapon, parts: &[String]) -> (Vec3, f32) {
        (wear.place(parts, "Candle", false).0, 0.80)
    }
    /// Your hand and weapon. Drawn very small right in front of the eye, so walls never cut through it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn weapon(&self, g: &mut Gfx, sim: &Sim, feel: &Feel, eye: Vec3, fwd: Vec3, up: Vec3, aspect: f32, drop: f32) {
        const TINY: f32 = 0.08;
        let a = &sim.arms;
        let Some(def) = sim.weapon() else { return };
        let parts = self.weapon_parts(sim);
        let wear = self.kit.weapon(&def.model);
        let whip = wear.bare.cord;
        let six = def.by_one > 0.0;
        let pair = wear.pair();
        // The candle has a hand of its own.
        let apart = feel.get("candle", "hand") > 0.0;
        let right = fwd.cross(up);
        let frame = Mat4::from_cols(right.extend(0.0), up.extend(0.0), (-fwd).extend(0.0), eye.extend(1.0));

        let bob = |key: &str| feel.get("weapon_bob", key) * self.moving;
        let step = self.stride * feel.get("weapon_bob", "rate");
        let sl = self.weapon_slide;
        let mut at = Vec3::from(wear.bare.held) + wear.holds(parts);
        at.y -= drop;
        let fall = (sim.player.vel.y / 40.0).clamp(-0.5, 0.5) * 0.06 - self.dip * 0.3;
        at.x += bob("side") * step.sin() + self.sway.0 * 0.5;
        at.y += bob("up") * (step * 2.0).sin() - self.sway.1 * 0.4 + feel.get("weapon_slide", "lift") * sl;
        at.z += feel.get("weapon_slide", "back") * sl;
        at.y -= fall;
        let mut turn = Vec3::new(self.sway.1 * 0.8, self.sway.0 * 0.9, 0.0); // pitch, yaw, roll
        turn.z = (feel.get("weapon_slide", "roll") * sl).to_radians();
        let mut slid = 0.0;
        let mut reload = 0.0;
        let kick_soon = !pair && def.second.as_ref().is_some_and(|s| s.flings) && a.since_second < 0.34;
        if let Some(w) = sim.iron.as_ref().and_then(|i| i.swing.as_ref()).filter(|_| whip) {
            // The whole arm goes around with it.
            let q = w.turn.clamp(-1.6, 1.6);
            turn += Vec3::new(0.20, -q * 0.55, -q * 0.30);
            at += Vec3::new(q * 0.10 - 0.05, 0.04, -0.10 * (1.0 - q.abs() / 1.6));
        } else if whip && sim.iron.is_some() {
            turn.x += 0.10;
        } else if whip {
            turn.x += 0.35;
            // Back, then through, then home.
            let t = a.since_attack.min(a.since_second);
            let w = def.attack.windup.max(0.02);
            let swing = if t < w {
                t / w * 0.9
            } else if t < w + 0.09 {
                0.9 - (t - w) / 0.09 * 2.0
            } else {
                -1.1 * (1.0 - ((t - w - 0.09) / 0.22).min(1.0))
            };
            if t < 0.6 {
                turn.x += swing * 0.95;
                at.z += swing.max(0.0) * 0.12 + swing.min(0.0) * 0.2;
                at.y += swing.abs() * 0.05;
            }
            if a.holding.is_some() {
                at += Vec3::new(0.0, 0.03, -0.1);
                turn.x -= 0.4;
            }
        } else {
            let back = self.weapon_kick;
            at.z += back * if six { 0.09 } else { 0.13 };
            at.y += back * if six { 0.050 } else { 0.025 };
            turn.x += back * if six { 0.40 } else { 0.26 };
            if six {
                self.six_pose(a, apart, sim.run.as_ref().is_some_and(|r| r.part("lazy_susan")), &mut at, &mut turn);
            }
            if kick_soon {
                // Out of the way of the boot.
                let q = (a.since_second / 0.34 * PI).sin();
                at += Vec3::new(0.09, 0.02, 0.05) * q;
                turn.z -= q * 0.35;
            } else if !six && a.since_second < 0.3 && def.second.as_ref().is_some_and(|s| s.fuse <= 0.0) {
                // The shove.
                let q = (a.since_second / 0.3 * PI).sin();
                at += Vec3::new(-0.12, 0.05, -0.3) * q;
                turn.y += q * 1.0;
            }
            let broke = self.six.broke;
            if six {
                // It has its own way of all that.
            } else if broke > 0.001 {
                // Hangs open: up in front of you and leaning in, so you see that nothing's in there.
                at += Vec3::new(-0.045, 0.030, 0.010) * broke;
                turn += Vec3::new(0.16, 0.16, 0.24) * broke;
            } else if a.reloading > 0.0 && def.reload > 0.0 {
                reload = (1.0 - a.reloading / def.reload).clamp(0.001, 1.0);
                let dip = (reload * PI).sin().powf(0.6);
                if apart {
                    // Upright, because there's a candle on it.
                    at += Vec3::new(-0.03, -0.035, 0.0) * dip;
                    turn += Vec3::new(-0.10, 0.10, 0.10) * dip;
                    slid = (((reload - 0.18) / 0.64).clamp(0.0, 1.0) * PI * 4.0).sin().max(0.0) * 0.1;
                } else {
                    at.y -= dip * 0.1;
                    turn.x -= dip * 0.55;
                    turn.z += dip * 0.5;
                    slid = (reload * PI * 4.0).sin().max(0.0) * 0.1;
                }
            } else if a.since_attack > 0.2 && a.since_attack < 0.5 {
                let q = ((a.since_attack - 0.2) / 0.3 * PI).sin();
                slid = q * 0.13;
                if apart {
                    // With one hand: a jerk upwards, and the wood slides by itself.
                    turn.x += q * 0.20;
                    at.y += q * 0.020;
                }
            }
        }
        // The Loose Screw rattles more the further it is out.
        if loose_screw(sim) {
            let out = self.screw.loose() * 7.0;
            // The new one lands in its hole, and every pull that screws it in turns the gun a little.
            let jolt = self.screw.jolt();
            at.y -= 0.012 * jolt;
            turn.z += 0.055 * jolt;
            turn.x -= 0.020 * jolt;
            let rattle = (self.time * (27.0 + 6.0 * out)).sin() * 0.0016 * out;
            at.x += rattle;
            at.y += rattle * 0.4;
            turn.z += rattle * 2.2;
            if out > 4.0 {
                at.x += (self.time * 43.0).sin() * 0.0007 * (out - 4.0);
            }
        }
        // The boot comes from below, straight ahead, and goes back.
        let kick = !pair && def.second.as_ref().is_some_and(|s| s.flings) && a.since_second < 0.34;
        let leg = kick.then(|| {
            let t = a.since_second;
            let out = if t < 0.05 { t / 0.05 } else if t < 0.13 { 1.0 } else { (1.0 - (t - 0.13) / 0.21).max(0.0) };
            let out = out * out * (3.0 - 2.0 * out);
            let at = Vec3::new(0.02 - 0.06 * out, -0.85 + 0.63 * out, 0.02 - 0.42 * out);
            frame * Mat4::from_scale(Vec3::splat(TINY)) * Mat4::from_rotation_translation(Quat::from_euler(EulerRot::YXZ, 0.10, -0.55 + 0.67 * out, 0.12), at) * Mat4::from_scale(Vec3::splat(1.25))
        });
        let local = Mat4::from_rotation_translation(Quat::from_euler(EulerRot::YXZ, turn.y, turn.x, turn.z), at);
        let tiny = frame * Mat4::from_scale(Vec3::splat(TINY));
        let to_world = tiny * local;

        // Your other hand and the candle.
        let (foot, wide) = self.stand(wear, parts);
        let on_it = local * Mat4::from_translation(foot);
        let small = 0.86;
        let resting = {
            let at = Vec3::new(-0.40, -0.195, -0.92)
                + Vec3::new(bob("side") * (step + 0.7).sin() + self.sway.0 * 0.4, bob("up") * (step * 2.0 + 0.9).sin() - self.sway.1 * 0.3 - fall + self.weapon_kick * 0.012, 0.0)
                + Vec3::new(0.03, -0.045, 0.02) * sl;
            Mat4::from_rotation_translation(Quat::from_euler(EulerRot::YXZ, 0.12 + self.sway.0 * 0.5, 0.05, 0.05 - self.sway.0 * 0.8), at)
        };
        // With a fist on each hand the candle stands on the left one.
        let fists = pair.then(|| self.fist_pose(def, Vec3::from(wear.bare.held), false).map(|f| Mat4::from_translation(at - Vec3::from(wear.bare.held)) * f.mat()));
        let to_world = fists.map_or(to_world, |f| tiny * f[0]);
        let on_it = fists.map_or(on_it, |f| f[1] * Mat4::from_translation(foot * Vec3::new(-1.0, 1.0, 1.0)));
        let apart = apart && !pair;
        let candle = tiny * if apart { resting * Mat4::from_scale(Vec3::splat(small / wide)) } else { on_it };

        let mut loose = Loose::default();
        let mut set: Set = vec![];
        let mut lines: Vec<Vec<Vec3>> = vec![];
        // On your finger it goes around, and your hand doesn't.
        let gun = if self.six.spin > 0.0 && six { to_world * six::around(Vec3::from(wear.bare.spins), Mat4::from_rotation_x(-self.six.spin * TAU)) } else { to_world };
        self.armed(&Gun { name: &def.model, parts, to_world: gun, unit: TINY, left: false, slid, reload, loosely: self.loosely() }, sim, &mut set);
        if pair {
            let rest = Fist { at: Vec3::from(wear.bare.held), turn: Vec3::new(0.36, 0.16, -0.16) };
            self.floating(wear, sim, parts, tiny * rest.mat(), &mut set);
        }
        if six {
            self.six_shells(sim, def, wear, to_world, TINY, &mut loose);
        }
        // Your arms come from below, and the elbows go out.
        let arm = |side: f32| (tiny.transform_point3(Vec3::new(side * 0.44, -0.74, -0.06)), tiny.transform_vector3(Vec3::new(side, -0.8, 0.0)));
        let fit = self.kit.held(&def.model, parts, false);
        if let Some(h) = fit.and_then(|f| f.right.as_ref()) {
            self.holding(h, to_world, arm(1.0).0, arm(1.0).1, TINY, &mut set);
            let wrist = to_world.transform_point3(h.wrist);
            let bend = elbow(arm(1.0).0, wrist, arm(1.0).1, TINY).0;
            // From the knuckles on, because that is what you see of this arm.
            lines.push(vec![to_world.transform_point3(Vec3::ZERO), wrist, wrist.lerp(bend, 0.5), bend]);
        }
        if let Some(f) = fists {
            self.armed(&Gun { name: &def.model, parts, to_world: tiny * f[1], unit: TINY, left: true, slid: 0.0, reload: 0.0, loosely: Loosely::rest() }, sim, &mut set);
            for (i, side) in [1.0, -1.0].into_iter().enumerate() {
                let m = tiny * f[i];
                let wrist = m.transform_point3(WRIST);
                let (mut from, mut bow) = arm(side);
                if i == 0 {
                    // A blow from below: the arm stands right under the fist.
                    let k = self.from_below();
                    from = from.lerp(tiny.transform_point3(Vec3::new(0.20, -1.02, -0.52)), k);
                    bow = bow.lerp(tiny.transform_vector3(Vec3::new(0.25, -1.0, 0.35)), k);
                }
                self.reach(from, wrist, bow, TINY, &mut set);
                let bend = elbow(from, wrist, bow, TINY).0;
                if i == 0 {
                    lines.push(vec![m.transform_point3(Vec3::NEG_Z * 0.09), m.transform_point3(Vec3::Z * 0.05), wrist, bend]);
                } else {
                    let top = candle.transform_point3(Vec3::Y * self.high(wide));
                    lines.push(vec![top, top.lerp(wrist, 0.5), wrist, bend, arm(side).0]);
                }
            }
        } else if apart {
            set.push((&self.held.stick, tiny * resting));
            if let Some(h) = &self.kit.candle {
                self.holding(h, tiny * resting, arm(-1.0).0, arm(-1.0).1, TINY, &mut set);
                let wrist = (tiny * resting).transform_point3(h.wrist);
                // They come out of the flame, bend over the plate and go down the arm.
                let top = candle.transform_point3(Vec3::Y * self.high(wide));
                lines.push(vec![top, top.lerp(wrist, 0.5), wrist, elbow(arm(-1.0).0, wrist, arm(-1.0).1, TINY).0, arm(-1.0).0]);
            }
        } else if let Some(h) = fit.and_then(|f| f.left.as_ref()) {
            self.holding(h, to_world * Mat4::from_translation(Vec3::Z * slid), arm(-1.0).0, arm(-1.0).1, TINY, &mut set);
        }

        let hold = a.holding.and_then(|id| sim.enemy(id));
        let muzzle = to_world.transform_point3(wear.place(parts, if whip { "Cord" } else { "Muzzle" }, false).0);
        if six {
            // Where the world sees the end of the barrel, 0.9 m ahead. The next shot leaves from there.
            let d = muzzle - eye;
            let k = 0.9 / d.dot(fwd).max(0.001) / self.lens.max(0.01);
            self.six.tip.set((d.dot(right) * k, d.dot(up) * k));
        }
        if pair {
            let sways = Mat4::from_translation(at - Vec3::from(wear.bare.held));
            self.fist_light(def, Vec3::from(wear.bare.held), false, [tiny * sways; 2], TINY, &mut loose);
            if let Some(f) = fists.filter(|_| sim.run.as_ref().is_some_and(|r| r.part("piston"))) {
                let left = sim.run.as_ref().and_then(|r| r.slot_of(&sim.data, "piston")).is_some_and(|p| p == "Left arm");
                let m = tiny * f[if left { 1 } else { 0 }];
                let m = if left { m * Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0)) } else { m };
                self.piston_face(m, sim, eye, &mut loose);
            }
            if let Some((q, hard)) = self.fist_flash() {
                // Where you look, right behind the knuckles.
                let c = eye + (fwd * 1.45 - up * 0.05) * TINY;
                let turned = hard * 1.7;
                for i in 0..8 {
                    let ang = i as f32 / 8.0 * TAU + turned;
                    let far = TINY * (0.16 + 0.10 * hard) * (0.45 + 0.75 * q) * if i % 2 == 0 { 1.0 } else { 0.62 };
                    let (d, n) = (right * ang.cos() + up * ang.sin(), up * ang.cos() - right * ang.sin());
                    let (near, wide) = (far * (0.35 + 0.5 * q), far * 0.10 * (1.0 - q));
                    loose.tri([c + d * near + n * wide, c + d * near - n * wide, c + d * far], hex(if i % 2 == 0 { "#fff0c0" } else { "#ffb050" }), Paint::Glow);
                    loose.tri([c + d * near - n * wide, c + d * near + n * wide, c + d * far], hex(if i % 2 == 0 { "#fff0c0" } else { "#ffb050" }), Paint::Glow);
                }
            }
        } else if whip {
            let thick = feel.get("whip_trail", "thick").max(0.2);
            let curl = feel.get("whip_trail", "curl");
            let time = feel.get("whip_trail", "time").max(0.05);
            let newest = self.cracks.iter().rev().find(|c| c.whip && c.age < time).map(|c| c.age);
            // Far away everything is small, and the end is what hurts.
            let big = 1.9;
            if let Some((ball, None)) = self.iron.get().map(|b| (b, hold)) {
                let end = super::movers::eye_of(ball, sim.player.pos + Vec3::Y);
                let z = (end - eye).dot(fwd).max(0.3);
                let to = self.near(eye, end, fwd, up);
                let slack = (2.6 - ball.distance(eye)).clamp(0.0, 1.6) * if sim.iron.as_ref().is_some_and(|i| i.swing.is_some()) { 0.0 } else { 0.10 };
                let small = self.lens * (0.12 + (z / 30.0).min(1.0) * 0.2) / z;
                let line = rope(muzzle, to, up, right, -slack * TINY * 2.0 - 0.001, 0.0);
                self.cord(wear, parts, &line[..=LINKS], TINY, thick, 1.0, up, &mut loose, &mut set);
                chain(&line[LINKS..], 9, (TINY * 0.46 * 0.4 + small * 0.6, small), &mut loose);
            } else if let Some((to, swings)) = self.catch.end(eye - up * 0.35 + right * 0.30) {
                // The claw is out there, and the cord runs to it.
                let line = rope(muzzle, self.near(eye, to, fwd, up), up, right, 0.012 + 0.030 * swings, 0.35 * swings);
                self.cord(wear, parts, &line, TINY, thick, big, up, &mut loose, &mut set);
            } else if let Some(e) = hold {
                let d = &sim.data.enemies[&e.kind];
                let line = rope(muzzle, self.near(eye, e.pos + Vec3::Y * d.height * 0.25, fwd, up), up, right, 0.02, 0.0);
                self.cord(wear, parts, &line, TINY, thick, big, up, &mut loose, &mut set);
            } else if let Some((to, bent)) = self.tails.end(eye).filter(|_| newest.is_none_or(|age| age > 0.09)) {
                // The tail lies out there. It trails behind your turn, so it bends the other way.
                let line = rope(muzzle, self.near(eye, to, fwd, up), right * bent - up * 0.35, right, 0.034, 0.25);
                self.cord(wear, parts, &line, TINY, thick, big, up, &mut loose, &mut set);
            } else if let Some(age) = newest {
                let q = age / time;
                let reach = (q * 3.2).min(1.0);
                for c in self.cracks.iter().filter(|c| c.whip && c.age == age) {
                    let end = muzzle.lerp(self.near(eye, c.to, fwd, up), reach);
                    let bend = (1.0 - q * 2.2).max(0.0) * curl * 0.045;
                    let line = rope(muzzle, end, up, right, bend, c.side);
                    self.cord(wear, parts, &line, TINY, thick, big, up, &mut loose, &mut set);
                    if reach >= 1.0 && feel.get("whip_trail", "tip") > 0.0 {
                        star(&mut loose, end, up, right, q);
                    }
                }
            } else {
                // Coiled at your side.
                let c = wear.cord(parts);
                let start = wear.place(parts, "Cord", false).0;
                for tail in [0.0, 1.0, -1.0].into_iter().take(c.tails.clamp(1, 3)) {
                    let line: Vec<Vec3> = coil(&c, start, tail, self.sway.0 * 6.0).into_iter().map(|p| to_world.transform_point3(p)).collect();
                    // The tails only part where they leave the coil.
                    let line = if tail == 0.0 { &line[..] } else { &line[line.len().saturating_sub(9)..] };
                    self.cord(wear, parts, line, TINY, thick, 1.0, up, &mut loose, &mut set);
                }
            }
            for (to, tight) in hooks::ends(sim) {
                let z = (to - eye).dot(fwd);
                if z < 0.4 {
                    continue;
                }
                let end = self.near(eye, to, fwd, up);
                let line = rope(muzzle, end, up, right, -0.012 * (1.0 - tight), 0.0);
                let ink = hex(if tight > 0.75 { "#e8b050" } else { "#b8a684" });
                for w in line.windows(2) {
                    loose.stick(w[0], w[1], 0.00016, 0.00016, ink, Paint::Plain);
                }
                // The hook sits in them, as large as things are out there.
                if let Some((_, m)) = self.kit.models.get("on_fish_hooks").and_then(|m| m.first()) {
                    let size = 2.6 * self.lens * (end - eye).dot(fwd) / z;
                    set.push((m, Mat4::from_translation(end) * along((end - muzzle).normalize_or(fwd), up) * Mat4::from_scale(Vec3::splat(size))));
                }
            }
        } else {
            if let Some((to, out)) = self.grapple.as_ref().map(|g| g.out()) {
                // Two strands twisted into one tight rope, from the muzzle to the hook in them.
                let end = muzzle.lerp(self.near(eye, to, fwd, up), out);
                let way = (end - muzzle).normalize_or(fwd);
                let (x, y) = way.any_orthonormal_pair();
                let n = 40;
                let z = (to - eye).dot(fwd).max(1.5);
                let small = (2.4 * self.lens * (end - eye).dot(fwd) / z).max(TINY * 0.35);
                for (s, ink) in [(0.0, "#d8b47a"), (PI, "#a07842")] {
                    let at = |i: usize| {
                        let t = i as f32 / n as f32;
                        let a = t * 46.0 + s;
                        let r = 0.0075 * (TINY * (1.0 - t) + small * t);
                        (muzzle.lerp(end, t) + (x * a.cos() + y * a.sin()) * r, r * 1.25)
                    };
                    for i in 0..n {
                        let ((a, ra), (b, rb)) = (at(i), at(i + 1));
                        loose.stick(a, b, ra, rb, hex(ink), Paint::Cloth);
                    }
                }
                if let Some((_, m)) = self.kit.models.get("on_grapnel").and_then(|m| m.first()) {
                    set.push((m, Mat4::from_translation(end) * along(way, up) * Mat4::from_scale(Vec3::splat(small * 1.3))));
                }
            }
            for c in self.cracks.iter().filter(|c| !c.whip && c.age < 0.06) {
                let to = self.near(eye, c.to, fwd, up);
                let (a, b) = (muzzle.lerp(to, 0.15 + c.age * 8.0), muzzle.lerp(to, 0.45 + c.age * 9.0));
                loose.stick(a, b, 0.0006, 0.0002, hex("#ffe0a0"), Paint::Glow);
            }
            if a.since_attack.min(if six { a.since_second } else { 9.0 }) < 0.05 && self.cracks.iter().any(|c| !c.whip && c.age < 0.06) {
                for i in 0..7 {
                    let ang = i as f32 / 7.0 * PI * 2.0 + self.time * 50.0;
                    let r = 0.13 * TINY * if i % 2 == 0 { 1.4 } else { 0.8 };
                    let s = (right * ang.cos() + up * ang.sin()) * r;
                    let t = (right * (ang + 0.5).cos() + up * (ang + 0.5).sin()) * r * 0.35;
                    loose.tri([muzzle, muzzle + s, muzzle + t], hex("#ffd070"), Paint::Glow);
                }
            }
        }
        if !pair && self.screw.loose() > 0.03 && loose_screw(sim) {
            self.steam(gun.transform_point3(Vec3::new(-0.012, 0.092, -0.024)), eye, right, self.screw.loose(), TINY, &mut loose);
        }
        let cam = Camera { at: eye, to: eye + fwd, up, fov: Self::tall(self.pic.weapon_fov, aspect) };
        // Everything here is tiny, so the flame's light is the same strength on all of it.
        let full = self.wax;
        let breath = self.breath(feel);
        g.candle(candle.transform_point3(Vec3::new(-0.03, self.high(wide) + 0.03, 0.0)), 0.75 * (1.0 + self.flare * 0.8) * breath.min(1.7) * if full > 0.0 { 0.2 + 0.8 * self.level(sim) } else { 0.10 });
        g.probe(&self.light_of(ME));
        let mut fire = Fire::default();
        self.torch(candle.transform_point3(Vec3::Y * self.high(wide)), TINY, eye, up, right, &mut fire);
        let tall = (cam.fov.to_radians() * 0.5).tan() * TINY * 1.1;
        self.at_the_sides(eye + fwd * TINY * 1.1, (tall * aspect, tall), eye, up, right, &mut fire);
        for line in &lines {
            // The one that starts at the flame has the candle to go around, and the other arm catches fire a moment later.
            let (wide, arm) = if line.len() > 4 { (0.074, 0.052) } else { (0.058, 0.066) };
            self.wrapped(line, if line.len() > 4 { 0.0 } else { 0.14 }, (wide * TINY, arm * TINY), TINY, eye, up, &mut fire);
        }
        g.in_front(if whip { 0.5 } else { 0.7 });
        g.camera(&cam, 0.004, 40.0, |g| {
            // The Dead Eye sits right where you look along the barrel, so it's nearly gone while you aim.
            let spyglass = self.kit.models.get("on_dead_eye").filter(|_| self.six.closer > 0.01);
            for (m, at) in &set {
                let thin = spyglass.is_some_and(|all| all.iter().any(|(_, e)| std::ptr::eq(e, *m)));
                if thin {
                    g.thin(0.90 * self.six.closer);
                }
                g.draw(m, *at);
                if thin {
                    g.thin(0.0);
                }
            }
            self.candle(g, feel, candle, wide, TINY, &mut loose);
            self.fly(candle.transform_point3(Vec3::Y * (self.high(wide) + 0.045)), eye, fwd, up, &mut loose);
            if let Some(leg) = leg {
                g.draw(&self.held.boot, leg);
            }
            g.loose(&loose);
            g.fire(&fire);
        });
    }

    /// Steam that hisses out from under the Loose Screw: thin jets to both sides. `much` goes from 0 to 1.
    fn steam(&self, at: Vec3, eye: Vec3, right: Vec3, much: f32, unit: f32, l: &mut Loose) {
        for i in 0..(2.0 + much * 10.0) as usize {
            let t = (self.time * (1.5 + much) + i as f32 * 0.381).fract();
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let way = (right * side + Vec3::Y * (0.35 + 0.25 * (i as f32 * 1.7).sin())).normalize();
            // Fast at first, and then it only rises. Drawn as one long wisp that gets thinner to both ends.
            let go = |t: f32| at + (way * (1.0 - (1.0 - t).powi(3)) * 0.085 + Vec3::Y * t * t * 0.05) * unit * (0.5 + much);
            for k in 0..6 {
                let (a, b) = (t + k as f32 * 0.05, t + (k + 1) as f32 * 0.05);
                let thick = ((k as f32 + 0.5) / 6.0 * PI).sin();
                l.thread(go(a), go(b), unit * (0.002 + 0.006 * t) * thick, eye, hex("#cfc4bc"), (1.0 - t) * (0.15 + 0.30 * much));
            }
        }
    }

    /// A point in the world, moved close to the eye and to where the weapon's narrower view needs it,
    /// so a rope from your hand really ends on what it hit.
    fn near(&self, eye: Vec3, at: Vec3, fwd: Vec3, up: Vec3) -> Vec3 {
        let right = fwd.cross(up);
        let d = at - eye;
        let z = d.dot(fwd).max(0.3);
        let (x, y) = (d.dot(right) / z, d.dot(up) / z);
        let k = self.lens;
        // Further things end further away, but never far enough to look flat.
        let deep = 0.12 + (z / 30.0).min(1.0) * 0.2;
        eye + (fwd + right * x * k + up * y * k) * deep
    }

    /// Light from the people you killed, on its way to this flame.
    fn fly(&self, flame: Vec3, eye: Vec3, fwd: Vec3, up: Vec3, loose: &mut Loose) {
        for s in &self.souls {
            let from = self.near(eye, s.from + Vec3::Y * 0.3, fwd, up);
            let far = from.distance(flame);
            // It rises out of them first, hangs for a moment, and then it's pulled in.
            let by = (up * 0.55 + fwd.cross(up) * s.side * 0.35) * far * 0.8;
            let at = |t: f32| {
                let t = t.clamp(0.0, 1.0);
                let t = t * t * (1.6 - 0.6 * t);
                from * (1.0 - t).powi(2) + (from + by) * 2.0 * t * (1.0 - t) + flame * t * t
            };
            let big = 0.0017 * s.strong * (s.t * 7.0).min(1.0) * (1.0 - 0.35 * s.t);
            let colour = if s.strong > 0.85 { [255, 246, 214] } else { [255, 226, 140] };
            // A small flame that flies nose first, and what it leaves behind.
            let (head, tail) = (at(s.t), 0.22);
            let way = (at(s.t + 0.03) - head).normalize_or(up);
            loose.stick(head + way * big * 1.9, head, big * 0.05, big, colour, Paint::Glow);
            for i in 0..8 {
                let (k, l) = (i as f32 / 8.0, (i + 1) as f32 / 8.0);
                let c = if i < 2 { colour } else if i < 5 { [255, 184, 70] } else { [226, 110, 44] };
                loose.stick(at(s.t - k * tail), at(s.t - l * tail), big * (1.0 - k), big * (1.0 - l), c, Paint::Glow);
            }
        }
    }

    /// The masks on your belt. They get bigger as they grow.
    fn belt(&self, g: &Gfx, sim: &Sim, body: Mat4, swing: f32) {
        let Some(r) = &sim.run else { return };
        for (i, m) in r.masks.iter().enumerate().take(HOOKS.len()) {
            let Some(mesh) = self.masks.get(&m.id) else { continue };
            let a = HOOKS[i];
            let size = 0.36 + 0.012 * m.level as f32;
            // Where the robe is at that angle, and a little out.
            let out = Vec3::new(a.sin() * 0.46, BELT, -a.cos() * 0.39);
            let turn = Quat::from_euler(EulerRot::YXZ, -a, 0.10 + swing.abs() * 0.12, swing * 0.10 + if i % 2 == 0 { 0.10 } else { -0.08 });
            g.draw(mesh, body * Mat4::from_scale_rotation_translation(Vec3::splat(size), turn, out));
        }
    }

    /// How you hold your weapon out to show it. You stand at the origin and look along `yaw`.
    fn shown(&self, sim: &Sim, yaw: f32) -> Option<Shown> {
        let def = sim.weapon()?;
        let parts = self.weapon_parts(sim);
        let wear = self.kit.weapon(&def.model);
        let you = Mat4::from_rotation_y(yaw);
        let to_world = you * self.kit.held(&def.model, parts, true)?.present;
        let left_hand = you * Self::fists_shown()[1];
        let mut out = Shown { to_world, unit: to_world.x_axis.truncate().length(), line: vec![], left: None, ball: None, places: vec![] };
        let mut put = |name: &str, at: Vec3| out.places.push((name.into(), at));
        if wear.bare.cord && wear.drags(parts) {
            // Your other hand carries the chain, and the ball waits on the ground.
            let s = you.inverse().transform_point3(to_world.transform_point3(wear.place(parts, "Cord", false).0));
            let hand = Vec3::new(-0.33, 1.10, s.z.min(-0.50));
            let ball = Vec3::new(-0.52, BALL, -0.42);
            let end = super::movers::eye_of(Vec3::ZERO, Vec3::new(0.0, 0.7, -1.0)) * (BALL / sim::heavy::IRON) + ball;
            let bow = |a: Vec3, b: Vec3, d: f32| (0..=8).map(move |i| i as f32 / 8.0).map(move |t| a.lerp(b, t) - Vec3::Y * (t * PI).sin() * d);
            out.line = bow(s, hand, 0.10).chain(bow(hand, end, 0.0).skip(1)).map(|q| you.transform_point3(q)).collect();
            out.left = Some(you * Mat4::from_translation(hand) * Mat4::from_scale(Vec3::splat(out.unit)));
            out.ball = Some(ball);
            put("Handle", to_world.transform_point3(wear.place(parts, "Handle", false).0 + wear.places.get("Handle").map_or(Vec3::ZERO, |p| Vec3::from(p.point))));
            put("Cord", you.transform_point3(hand.lerp(end, 0.4)));
            put("Tip", you.transform_point3(ball));
        } else if wear.bare.cord && wear.cord(parts).stiff > 0.0 {
            // A stick, straight out of the handle.
            let start = wear.place(parts, "Cord", false).0;
            out.line = coil(&wear.cord(parts), start, 0.0, 0.0).into_iter().map(|p| to_world.transform_point3(p)).collect();
            put("Handle", to_world.transform_point3(wear.place(parts, "Handle", false).0 + wear.places.get("Handle").map_or(Vec3::ZERO, |p| Vec3::from(p.point))));
            put("Cord", out.line[out.line.len() / 2]);
            put("Tip", *out.line.last().unwrap());
        } else if wear.bare.cord {
            let c = wear.cord(parts);
            // From the handle to your left hand, in loops down from there, and the end hangs free.
            let s = you.inverse().transform_point3(to_world.transform_point3(wear.place(parts, "Cord", false).0));
            let (rx, ry) = (0.105 * c.wide.min(1.25), 0.150 * c.wide.min(1.25));
            let hand = Vec3::new(-0.33, 1.10, s.z.min(-0.50));
            let loops = c.loops.floor().max(1.0);
            let mut p: Vec<Vec3> = (0..=8).map(|i| i as f32 / 8.0).map(|t| s.lerp(hand + Vec3::X * 0.06, t) - Vec3::Y * (t * PI).sin() * 0.10).collect();
            let n = (loops * 16.0) as usize;
            for i in 0..=n {
                let t = i as f32 / n as f32;
                let (a, k) = (t * loops * TAU, 1.0 - 0.18 * t);
                // Every loop hangs a little further forward and to the side.
                let low = (1.0 - a.cos()) * 0.5;
                p.push(hand + Vec3::new(-a.sin() * rx * k + (t - 0.5) * 0.09 * low, -low * 2.0 * ry * k, (0.5 - t) * 0.018 - low * 0.05 * (t - 0.3)));
            }
            p.extend([Vec3::new(-0.055, 0.004, -0.01), Vec3::new(-0.095, -0.05, -0.01), Vec3::new(-0.108, -0.14, 0.0), Vec3::new(-0.104, -0.23, 0.0)].map(|q| hand + q));
            out.line = p.iter().map(|q| you.transform_point3(*q)).collect();
            out.left = Some(you * Mat4::from_translation(hand) * Mat4::from_scale(Vec3::splat(out.unit)));
            put("Handle", to_world.transform_point3(wear.place(parts, "Handle", false).0 + wear.places.get("Handle").map_or(Vec3::ZERO, |p| Vec3::from(p.point))));
            put("Cord", you.transform_point3(hand - Vec3::Y * ry * 1.7));
            put("Tip", you.transform_point3(hand + Vec3::new(-0.104, -0.29, 0.0)));
        } else {
            let on = if wear.pair() { left_hand } else { to_world };
            for (name, p) in wear.places.iter().filter(|(_, p)| p.shown) {
                let at = (if p.left && wear.pair() { left_hand } else if p.left { on } else { to_world }).transform_point3(wear.place(parts, name, false).0 + Vec3::from(p.point));
                put(name, at);
            }
        }
        Some(out)
    }

    /// Where each place of the weapon is on the picture of `on_stage`, from -1 to 1 across and up.
    pub fn places_on_stage(&self) -> Vec<(String, (f32, f32))> {
        self.stage_places.clone()
    }

    /// You on your own little stage, for the screen that shows what you carry. `turn` is how far you turned yourself.
    #[allow(clippy::too_many_arguments)]
    pub fn on_stage(&mut self, g: &mut Gfx, sim: &Sim, feel: &Feel, window: (i32, i32), focus: Focus, turn: f32, new: bool, dt: f32) -> Finish {
        self.time += dt;
        self.kit.ready(sim, true);
        let s = 1.95 / PERSON_HEIGHT;
        let hook = |i: usize| HOOKS[i.min(HOOKS.len() - 1)];
        let slope = (38.0f32.to_radians() * 0.5).tan();
        // Turned so that what matters faces you.
        let want = match &focus {
            Focus::You => Pose { turn: 0.12, at: Vec3::new(0.0, 1.14, 0.0), far: 4.7 },
            Focus::Belt => Pose { turn: 0.0, at: Vec3::new(0.0, BELT * s, -0.3), far: 2.6 },
            Focus::Mask(i) => Pose { turn: hook(*i), at: Vec3::new(0.0, BELT * s + 0.08, -0.3), far: 1.9 },
            Focus::Weapon => Pose { turn: 0.10, at: Vec3::new(0.0, 1.05, -0.5), far: 2.9 },
            Focus::Place(name) => {
                let (turned, tall) = sim.weapon().and_then(|d| self.kit.weapon(&d.model).places.get(name)).map_or((0.0, 1.0), |p| (p.show.to_radians(), p.tall));
                let at = self.shown(sim, turned + turn).and_then(|s| s.places.into_iter().find(|p| p.0 == *name)).map_or(Vec3::Y, |p| p.1);
                Pose { turn: turned, at, far: tall * 0.5 / slope }
            }
        };
        let want = Pose { turn: want.turn + turn, ..want };
        let k = if new || dt <= 0.0 { 1.0 } else { 1.0 - (-dt * 7.0).exp() };
        let p = &mut self.pose;
        *p = Pose { turn: p.turn + (want.turn - p.turn) * k, at: p.at.lerp(want.at, k), far: p.far + (want.far - p.far) * k };
        let pose = *p;
        self.looked_at += (matches!(focus, Focus::Place(_)) as u8 as f32 - self.looked_at) * k;

        surfaces(g, feel, &self.pic, window);
        let aspect = g.width as f32 / g.height as f32;
        // The right side of the screen is for everything else, so you stand in the left part of it. It makes room when the camera is at your weapon.
        let aside = Vec3::NEG_X * slope * aspect * 0.60 * (1.0 - self.looked_at) * pose.far;
        let eye = pose.at + aside + Vec3::new(0.0, 0.06 * pose.far, -pose.far);
        let cam = Camera { at: eye, to: pose.at + aside, up: Vec3::Y, fov: 38.0 };
        let flicker = 1.0 + (self.time * 11.0).sin() * 0.04 + (self.time * 17.3).sin() * 0.05;
        let lit = self.level(sim) * self.breath(feel);
        let look = (pose.turn, -0.04);
        let mine = Vec3::Y * 1.35 + look_dir(look.0, 0.0) * 0.75 + Vec3::NEG_Z * 0.35;
        // What you look at closely gets more of the light.
        let mine = mine.lerp(pose.at + Vec3::new(-0.25, 0.32, -0.55), self.looked_at);
        let air = Air { candle: self.pic.air.candle * flicker * (0.35 + lit * 0.5) * (1.0 - 0.45 * self.looked_at), far: 60.0, ..self.pic.air };
        // Standing still, whatever you were doing.
        let mut calm = sim.player.clone();
        (calm.vel, calm.sliding, calm.slamming, calm.on_ground) = (Vec3::ZERO, false, false, true);
        let feet = Vec3::Y * 0.01;
        self.stage_places = {
            let fwd = (cam.to - cam.at).normalize();
            let right = fwd.cross(Vec3::Y).normalize();
            let up = right.cross(fwd);
            let on = |at: Vec3| {
                let d = at + feet - cam.at;
                let z = d.dot(fwd).max(0.01) * slope;
                (d.dot(right) / z / aspect, d.dot(up) / z)
            };
            self.shown(sim, look.0).map_or(vec![], |s| s.places.into_iter().map(|(n, at)| (n, on(at))).collect())
        };
        g.begin(eye, mine, &air);
        g.camera(&cam, 0.1, 60.0, |g| {
            let warm = |k: f32| Probe { around: Vec3::new(0.24, 0.17, 0.20) * k, lamps: Vec3::new(0.40, 0.25, 0.12) * k, moon: 0.0 };
            g.probe(&warm(0.75));
            g.draw(&self.stage, Mat4::IDENTITY);
            g.probe(&warm(1.35));
            let mut loose = Loose::default();
            self.you(g, sim, feel, &calm, feet, look, &mut loose, true);
            // The candle waits next to you.
            self.candle(g, feel, Mat4::from_translation(Vec3::new(-0.62, 0.03, -0.30)) * Mat4::from_scale(Vec3::splat(1.9)), 1.0, 1.9, &mut loose);
            g.loose(&loose);
        });
        g.end();
        polish(feel, slope, self.time)
    }

    /// You, seen from outside. `posing` is for the stage, where nothing of the world is drawn.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn you(&self, g: &Gfx, sim: &Sim, feel: &Feel, p: &sim::player::Player, feet: Vec3, look: (f32, f32), loose: &mut Loose, posing: bool) {
        let Some(def) = sim.weapon() else { return };
        let parts = self.weapon_parts(sim);
        let wear = self.kit.weapon(&def.model);
        let whip = wear.bare.cord;
        let who = &self.myself;
        let s = 1.95 / PERSON_HEIGHT;
        let t = (self.time * self.pic.poses).floor() / self.pic.poses;
        let a = &sim.arms;
        let reload = if a.reloading > 0.0 && def.reload > 0.0 && def.by_one <= 0.0 && !whip && !posing { (1.0 - a.reloading / def.reload).clamp(0.001, 1.0) } else { 0.0 };
        let apart = feel.get("candle", "hand") > 0.0 && !posing;
        // The body follows where you go, the arms where you aim.
        let go = flat(p.vel);
        let turned = if go.length() > 2.0 { angle_diff(sim::angles_to(go).0, look.0) } else { 0.0 };
        // Running backwards isn't running the other way.
        let back = turned.abs() > 1.9;
        let twist = if back { turned - PI * turned.signum() } else { turned };
        let mut lean = Vec3::new(0.0, twist.clamp(-0.9, 0.9) * 0.5, 0.0);
        let (mut lift, mut left) = (0.0, ((t * 1.6).sin() * 0.1 + 0.15, 0.1));
        // A copy of you that stands somewhere else has no movement of its own.
        let slid = if posing { 0.0 } else if std::ptr::eq(p, &sim.player) { self.slid } else { p.sliding as u8 as f32 };
        let mut bent = who.slides.at(slid, (self.time * 11.0) as usize);
        if bent.is_some() {
            // The legs go where you go, and you lie down into the curve.
            // Half on your side, so that whoever is behind you sees the legs too.
            lean.y = twist.clamp(-1.3, 1.3) - 0.62 * slid;
            lean.z = (-self.slide_roll * 2.2 - self.turn_roll * 1.5).to_radians().clamp(-0.30, 0.30) - 0.16 * slid + (t * 17.0).sin() * 0.012;
            lift = (t * 23.0).sin().abs() * 0.012;
            left = (-0.4, 1.1);
        } else if p.slamming {
            lean.x = -0.5;
            left = (0.3, 2.5);
        } else if !p.on_ground {
            lean.x = (-go.length() / 60.0).max(-0.35);
            left = (0.2, 1.3 + (t * 9.0).sin() * 0.15);
        } else if go.length() > 1.0 {
            let a = t * 13.0;
            lift = a.sin().abs() * 0.14;
            lean.x = if back { 0.10 } else { -0.20 };
            lean.z = a.sin() * 0.10;
            left = (a.sin() * 0.9, 0.05);
        }
        let smooth = |q: f32| {
            let q = q.clamp(0.0, 1.0);
            q * q * (3.0 - 2.0 * q)
        };
        let pose = if posing { None } else { self.outside.pose() };
        let mut aim_yaw = None;
        let mut spin_yaw = 0.0;
        let mut whirl = None;
        let mut umbrella = 0.0;
        let (mut feet_first, mut nod) = (0.0, 0.0);
        let mut headstand = 0.0;
        if let Some(p) = pose {
            let k = p.mix;
            match p.name {
                Name::Stomp => {
                    let w = def.second.as_ref().map_or(0.06, |s| s.windup).max(0.01);
                    let age = p.age;
                    let end = 1.0 - smooth((age - 0.45) / 0.17);
                    let (up, forward) = if age < w {
                        let q = smooth(age / w);
                        (0.17 * q, -0.08 * q)
                    } else {
                        let q = smooth((age - w) / 0.06);
                        let back = smooth((age - w - 0.06) / 0.30);
                        ((0.17 - 0.38 * q) * (1.0 - 0.35 * back), (-0.08 - 0.55 * q) * (1.0 - 0.45 * back))
                    };
                    lift = lift + (up * end - lift) * k;
                    lean.x += (forward * end - lean.x) * k;
                }
                Name::Umbrella => {
                    // Hangs from it, and the legs swing a little.
                    umbrella = k;
                    lean.x += (0.16 + (t * 2.6).sin() * 0.06 - lean.x) * k;
                    lean.z += ((t * 2.1).sin() * 0.07 - lean.z) * k;
                }
                Name::BothFeet => {
                    // A real one: the knees come up, both feet go out, and you hang flat in the air behind them. The legs
                    // come in again before you land.
                    let age = p.age;
                    let out = if age < 0.30 { smooth((age - 0.05) / 0.07) } else { 1.0 - smooth((age - 0.30) / 0.14) };
                    let tuck = if age < 0.30 { smooth((age + 0.03) / 0.07) } else { 1.0 - smooth((age - 0.42) / 0.16) };
                    bent = who.kicks.at(out, (self.time * 11.0) as usize).or_else(|| who.tucks.at(tuck, 0));
                    feet_first = tuck * k;
                    // Turned a little to the side, so that you see the legs past your own back.
                    lean.y += (-0.95 * out - lean.y) * k;
                    lean.x += (look.1.clamp(-0.6, 0.6) * 0.7 + 0.24 * out - lean.x) * k;
                    nod = 0.46 * out * k;
                    lean.z += (-0.30 * out - lean.z) * k;
                    lift += (0.12 * tuck - lift) * k;
                    left = (left.0 + (0.5 - left.0) * tuck * k, left.1 + (1.5 - left.1) * tuck * k);
                }
                Name::Handstand => {
                    // Down onto your hands, hold the weight for a breath, then turn over and come off them.
                    let age = p.age;
                    let down = smooth(age / 0.14);
                    let over = smooth((age - 0.18) / 0.27);
                    let up = down * (1.0 - over);
                    bent = if age < 0.18 { who.hands.at(down, (self.time * 11.0) as usize) } else { who.rolls.nearest(over, 0) };
                    headstand = up * k;
                    lean.y += (0.35 * (down - over) - lean.y) * k;
                    // A small drop when the hands catch you, and a lift as you come off them.
                    let dip = smooth(age / 0.09) * (1.0 - smooth((age - 0.14) / 0.12));
                    lift += (0.09 * up - 0.06 * dip - lift) * k;
                    left = (left.0 + (0.3 - left.0) * down * k, left.1 + (2.4 - left.1) * down * k);
                }
                Name::WreckingBall => {
                    let to = a
                        .holding
                        .and_then(|id| sim.enemy(id))
                        .map(|e| flat(e.middle(&sim.data.enemies[&e.kind]) - (feet + Vec3::Y)))
                        .unwrap_or_else(|| look_dir(sim.player.yaw + a.around, 0.0));
                    if to.length() > 0.05 {
                        let right = Vec3::new(look.0.cos(), 0.0, -look.0.sin());
                        let rel = angle_diff(sim::angles_to(to).0, look.0);
                        let side = to.normalize_or_zero().dot(right);
                        lean.y += (-rel.clamp(-0.8, 0.8) * 0.35 - lean.y) * k;
                        lean.z += (-side * 0.30 - lean.z) * k;
                        lean.x += (0.15 - lean.x) * k;
                        aim_yaw = Some(sim::angles_to(to).0);
                    }
                }
                Name::SpinningTop => {
                    spin_yaw = p.spin * k;
                    aim_yaw = Some(look.0 + spin_yaw);
                    whirl = Some(k);
                    left = (left.0 * (1.0 - k), left.1 + (1.5 - left.1) * k);
                }
                Name::Watch => {}
            }
        }
        if wear.pair() {
            // Your whole body goes into it.
            let (turns, bends) = self.fist_body(def);
            (lean.y, lean.x) = (lean.y + turns, lean.x + bends);
        }
        let base = Mat4::from_scale_rotation_translation(Vec3::splat(s), Quat::from_euler(EulerRot::YXZ, look.0 + lean.y + spin_yaw, lean.x, lean.z), feet + Vec3::Y * lift);
        g.draw(bent.as_ref().map_or(&who.body, |b| b.0), base);
        // Everything else sits on the chest.
        let base = bent.map_or(base, |b| base * b.1.top());
        self.belt(g, sim, base, lean.z * 6.0 + (t * 1.6).sin() * 0.1);
        // The head looks where you look, however the body leans.
        let neck = base.transform_point3(NECK);
        let head = Quat::from_euler(EulerRot::YXZ, look.0 + spin_yaw + lean.y * nod, look.1 * 0.7 + nod, 0.0) * Quat::from_rotation_x(headstand * PI);
        g.draw(&who.head, Mat4::from_scale_rotation_translation(Vec3::splat(s), head, neck));
        let arm = |mirror: f32, (swing, raise): (f32, f32), long: f32| {
            let q = Quat::from_euler(EulerRot::ZXY, raise * mirror, swing, 0.0);
            base * Mat4::from_scale_rotation_translation(Vec3::new(mirror, long, 1.0), q, Vec3::new(SHOULDER.x * mirror, SHOULDER.y, SHOULDER.z))
        };
        // A hand that holds something has an arm that reaches for it.
        if whip && !apart && !posing {
            g.draw(&who.arm, arm(-1.0, left, 1.0));
        }
        let shoulder = |mirror: f32| base.transform_point3(SHOULDER * Vec3::new(mirror, 1.0, 1.0));
        let side = Quat::from_rotation_y(look.0);

        let mut set: Set = vec![];
        if posing {
            let Some(shown) = self.shown(sim, look.0) else { return };
            let to = Mat4::from_translation(feet);
            let gun = Gun { name: &def.model, parts, to_world: to * shown.to_world, unit: shown.unit, left: false, slid: 0.0, reload: 0.0, loosely: Loosely::rest() };
            self.armed(&gun, sim, &mut set);
            let elbow = |mirror: f32| side * Vec3::new(0.9 * mirror, -1.0, 0.25);
            if wear.pair() {
                let left = to * Mat4::from_rotation_y(look.0) * Self::fists_shown()[1];
                self.armed(&Gun { to_world: left, left: true, parts, loosely: Loosely::rest(), ..gun }, sim, &mut set);
                for (mirror, m) in [(1.0, to * shown.to_world), (-1.0, left)] {
                    self.reach(shoulder(mirror), m.transform_point3(WRIST), elbow(mirror), s, &mut set);
                }
            }
            let fit = self.kit.held(&def.model, parts, true);
            if let Some(h) = fit.and_then(|f| f.right.as_ref()) {
                self.holding(h, gun.to_world, shoulder(1.0), elbow(1.0), s, &mut set);
            }
            if let Some(m) = shown.left {
                self.holding(&self.kit.cord, to * m, shoulder(-1.0), elbow(-1.0), s, &mut set);
            } else if let Some(h) = fit.and_then(|f| f.left.as_ref()) {
                self.holding(h, gun.to_world, shoulder(-1.0), elbow(-1.0), s, &mut set);
            }
            if let Some(b) = shown.ball {
                let line: Vec<Vec3> = shown.line.iter().map(|p| to.transform_point3(*p)).collect();
                let k = line.len() * 6 / 10;
                self.cord(wear, parts, &line[..=k], gun.unit, 1.25, 1.0, Vec3::Y, loose, &mut set);
                chain(&line[k..], 9, (0.75, 0.8), loose);
                if let Some(m) = self.things.get("iron_ball") {
                    let turn = Mat4::from_mat3(super::movers::faces(Vec3::ZERO, Vec3::new(0.0, 0.7, -1.0)));
                    set.push((m.first(), to * Mat4::from_rotation_y(look.0) * Mat4::from_translation(b) * turn * Mat4::from_scale(Vec3::splat(BALL))));
                }
            } else if whip {
                let line: Vec<Vec3> = shown.line.iter().map(|p| to.transform_point3(*p)).collect();
                self.cord(wear, parts, &line, gun.unit, 1.25, 1.0, Vec3::Y, loose, &mut set);
                let c = wear.cord(parts);
                for tail in [1.0, -1.0].into_iter().take(c.tails.clamp(1, 3) - 1) {
                    let hang = &line[line.len() - 4..];
                    let fan: Vec<Vec3> = hang.iter().enumerate().map(|(i, p)| *p + Quat::from_rotation_y(look.0) * Vec3::new(tail * 0.032 * i as f32, 0.012 * i as f32, 0.0)).collect();
                    self.cord(wear, parts, &fan, gun.unit, 1.25, 1.0, Vec3::Y, loose, &mut set);
                }
            }
            set.iter().for_each(|(m, at)| g.draw(m, *at));
            g.draw(self.blob.first(), models::lay(feet + Vec3::Y * 0.02, Vec3::Y, 0.0, 1.2));
            return;
        }

        // The same hand and weapon as in your own eyes, held out from the shoulder.
        let mut turn = look.1 * 0.8;
        let mut at = Vec3::new(-0.12, -0.12, -0.78);
        let mut slid = 0.0;
        if whip {
            let t = a.since_attack.min(a.since_second);
            if t < 0.35 {
                turn += if t < 0.05 { 1.3 } else { -0.9 * (1.0 - (t - 0.05) / 0.30) };
            }
        } else {
            at.z += self.weapon_kick * 0.2;
            turn += self.weapon_kick * 0.5;
            if reload > 0.0 {
                turn -= (reload * PI).sin() * if apart { 0.15 } else { 0.5 };
                slid = (reload * PI * 4.0).sin().max(0.0) * 0.1;
            }
        }
        // The weapon is out of the way of your legs, unless you shoot.
        let away = feet_first * smooth((a.since_attack - 0.22) / 0.16);
        at += (Vec3::new(0.12, 0.02, -0.42) - at) * away;
        turn += 0.75 * away;
        if aim_yaw.is_some() {
            at = Vec3::new(0.0, -0.05, -1.0);
            turn = 0.0;
        }
        let unit = s * 1.12;
        let aim = Quat::from_euler(EulerRot::YXZ, aim_yaw.unwrap_or(look.0), turn, 0.0);
        let hold = |mirror: f32, at: Vec3, aim: Quat| Mat4::from_scale_rotation_translation(Vec3::splat(unit), aim, base.transform_point3(SHOULDER * Vec3::new(mirror, 1.0, 1.0)) + aim * (at * s));
        let to_world = hold(1.0, at, aim);
        let pair = wear.pair().then(|| {
            // Each from its own shoulder, and where you aim.
            let aim = Quat::from_euler(EulerRot::YXZ, look.0, look.1 * 0.8, 0.0);
            let from = |mirror: f32| Mat4::from_scale_rotation_translation(Vec3::splat(unit), aim, base.transform_point3(SHOULDER * Vec3::new(mirror, 1.0, 1.0)));
            let f = self.fist_pose(def, Vec3::new(-0.08, -0.02, -0.52), true);
            self.fist_light(def, Vec3::new(-0.08, -0.02, -0.52), true, [from(1.0), from(-1.0)], unit, loose);
            [from(1.0) * f[0].mat(), from(-1.0) * f[1].mat()]
        });
        let to_world = pair.map_or(to_world, |f| f[0]);
        let apart = apart && pair.is_none();
        self.armed(&Gun { name: &def.model, parts, to_world, unit, left: false, slid, reload, loosely: self.loosely() }, sim, &mut set);
        if pair.is_some() {
            let rest = Fist { at: Vec3::new(-0.08, -0.02, -0.52), turn: Vec3::new(0.55, 0.30, -0.25) };
            let base = Mat4::from_scale_rotation_translation(Vec3::splat(unit), Quat::from_rotation_y(look.0), shoulder(1.0)) * rest.mat();
            self.floating(wear, sim, parts, base, &mut set);
        }
        let elbow = |mirror: f32| side * Vec3::new(0.7 * mirror, -1.0, 0.3);
        let fit = self.kit.held(&def.model, parts, false);
        if let Some(h) = fit.and_then(|f| f.right.as_ref()) {
            self.holding(h, to_world, shoulder(1.0), elbow(1.0), unit, &mut set);
        }
        // The candle, in your other hand or on the weapon.
        let mut over = None;
        let (foot, wide) = self.stand(wear, parts);
        if apart {
            let up = Vec3::new(0.02, -0.16, -0.60).lerp(Vec3::new(-0.34, 0.24, -0.34), umbrella);
            let resting = hold(-1.0, up, Quat::from_rotation_y(look.0));
            if umbrella > 0.0 {
                // In the same hand as the candle, which lights it from below.
                over = Some(resting * Mat4::from_translation(Vec3::new(-0.055, 0.0, 0.055)));
            }
            self.candle(g, feel, resting * Mat4::from_scale(Vec3::splat(0.95 / wide)), wide, unit, loose);
            set.push((&self.held.stick, resting));
            if let Some(h) = &self.kit.candle {
                self.holding(h, resting, shoulder(-1.0), elbow(-1.0), unit, &mut set);
            }
        } else {
            let on = pair.map_or(to_world * Mat4::from_translation(foot), |f| f[1] * Mat4::from_translation(foot * Vec3::new(-1.0, 1.0, 1.0)));
            self.candle(g, feel, on, wide, unit, loose);
            if let Some(f) = pair {
                self.armed(&Gun { name: &def.model, parts, to_world: f[1], unit, left: true, slid: 0.0, reload: 0.0, loosely: Loosely::rest() }, sim, &mut set);
                for (mirror, m) in [(1.0, f[0]), (-1.0, f[1])] {
                    self.reach(shoulder(mirror), m.transform_point3(WRIST), elbow(mirror), unit, &mut set);
                }
            }
            if let Some(h) = fit.and_then(|f| f.left.as_ref()) {
                self.holding(h, to_world * Mat4::from_translation(Vec3::Z * slid), shoulder(-1.0), elbow(-1.0), unit, &mut set);
            }
        }

        if umbrella > 0.0
            && let Some(m) = self.things.get("open_umbrella")
        {
            // With both hands full it stands in your belt, behind you.
            let at = over.unwrap_or_else(|| base * Mat4::from_translation(Vec3::new(-0.34, 1.78, 0.30)) * Mat4::from_rotation_y(-lean.y));
            let sway = Quat::from_euler(EulerRot::ZXY, 0.20 + (t * 2.1).sin() * 0.05, 0.08 + (t * 2.6).cos() * 0.04, (t * 1.3).sin() * 0.25);
            let open = 0.18 + 0.82 * umbrella;
            let (_, _, middle) = at.to_scale_rotation_translation();
            set.push((m.first(), Mat4::from_scale_rotation_translation(Vec3::new(open, 1.0, open), Quat::from_rotation_y(look.0) * sway, middle)));
        }

        let muzzle = to_world.transform_point3(wear.place(parts, if whip { "Cord" } else { "Muzzle" }, false).0);
        let out = self.tails.end(feet + Vec3::Y * 1.5).filter(|_| whip && !posing && self.iron.get().is_none());
        let held = self.catch.end(muzzle).map(|c| (c.0, 1.0)).or(out.map(|t| (t.0, 0.5))).or_else(|| a.holding.and_then(|id| sim.enemy(id)).map(|e| (e.pos + Vec3::Y * 0.6, 1.0)));
        let newest = self.cracks.iter().rev().find(|c| c.whip && c.age < 0.22).map_or(9.0, |c| c.age);
        let all: Vec<(Vec3, f32)> = held.map_or_else(|| self.cracks.iter().filter(|c| c.whip && c.age == newest).map(|c| (c.to, c.age / 0.22)).collect(), |h| vec![h]);
        let ball = self.iron.get().filter(|_| whip && !posing && held.is_none());
        if let Some(b) = ball {
            let end = super::movers::eye_of(b, feet + Vec3::Y);
            let line = rope(muzzle, end, Vec3::Y, Vec3::X, -0.25, 0.0);
            self.cord(wear, parts, &line[..=LINKS], unit, 2.0, 1.4, Vec3::Y, loose, &mut set);
            chain(&line[LINKS..], 9, (0.9, 1.0), loose);
        }
        for &(to, q) in all.iter().filter(|_| whip && ball.is_none() && whirl.is_none()) {
            let end = muzzle.lerp(to, (q * 3.2).min(1.0));
            let wave = (1.0 - q * 2.0).max(0.0) * 0.5;
            let line: Vec<Vec3> = (0..=18)
                .map(|i| {
                    let u = i as f32 / 18.0;
                    muzzle.lerp(end, u) + Vec3::Y * ((u * 9.0 - q * 14.0).sin() * wave * u * (1.0 - u) * 3.0)
                })
                .collect();
            self.cord(wear, parts, &line, unit, 2.4, 1.7, Vec3::Y, loose, &mut set);
            if q >= 0.3 && held.is_none() {
                loose.cube(end, 0.12 * (1.0 - q), self.time * 9.0, hex("#ffe0a0"), Paint::Glow);
            }
        }
        if let Some(k) = whirl.filter(|_| whip) {
            self.whirl((wear, parts), muzzle, feet, look.0 + spin_yaw, def.attack.range * 0.55 * k, unit, loose, &mut set);
        }
        if whip && whirl.is_none() && all.is_empty() && ball.is_none() && !(posing && wear.drags(parts)) {
            let c = wear.cord(parts);
            let start = wear.place(parts, "Cord", false).0;
            for tail in [0.0, 1.0, -1.0].into_iter().take(c.tails.clamp(1, 3)) {
                let line: Vec<Vec3> = coil(&c, start, tail, lean.z * 6.0).into_iter().map(|p| to_world.transform_point3(p)).collect();
                self.cord(wear, parts, if tail == 0.0 { &line } else { &line[line.len().saturating_sub(9)..] }, unit, 1.25, 1.0, Vec3::Y, loose, &mut set);
            }
        }
        set.iter().for_each(|(m, at)| g.draw(m, *at));
        if !whip {
            for c in self.cracks.iter().filter(|c| !c.whip && c.age < 0.06) {
                let (a, b) = (muzzle.lerp(c.to, (c.age * 8.0).min(0.7)), muzzle.lerp(c.to, (0.3 + c.age * 9.0).min(1.0)));
                loose.stick(a, b, 0.012, 0.004, hex("#ffe0a0"), Paint::Glow);
            }
            if a.since_attack < 0.05 && pair.is_none() {
                // Two stars through each other, so it looks like fire from every side.
                let (x, y, z) = (aim * Vec3::X, aim * Vec3::Y, aim * Vec3::NEG_Z);
                for i in 0..9 {
                    let ang = i as f32 / 9.0 * TAU + a.since_attack * 40.0;
                    let r = if i % 2 == 0 { 0.42 } else { 0.24 };
                    let out = |a: f32| x * a.cos() + y * a.sin();
                    loose.tri([muzzle, muzzle + out(ang) * r + z * 0.18, muzzle + out(ang + 0.55) * r * 0.35], hex("#ffd070"), Paint::Glow);
                }
                for turned in [x, y] {
                    loose.tri([muzzle + turned * 0.09, muzzle - turned * 0.09, muzzle + z * 0.85], hex("#fff2c8"), Paint::Glow);
                }
            }
        }
        let (far, hit) = sim.solid.ray(feet + Vec3::Y * 0.3, Vec3::NEG_Y, 14.0);
        if let Some(h) = hit {
            g.draw(self.blob.first(), models::lay(feet + Vec3::Y * (0.3 - far) + h.n * 0.03, h.n, 0.0, 1.2 * (1.0 - far / 16.0)));
        }
    }
}

/// The cord in the air, from your hand to where it hits.
fn rope(a: Vec3, b: Vec3, up: Vec3, right: Vec3, bend: f32, side: f32) -> Vec<Vec3> {
    (0..=18)
        .map(|i| {
            let t = i as f32 / 18.0;
            a.lerp(b, t) + up * (t * PI).sin() * bend + right * side * (t * TAU).sin() * bend * 0.8
        })
        .collect()
}

/// How thick the iron ball is when you show it. Smaller, or nobody would see your feet.
const BALL: f32 = 0.27;

/// From here on, of the 18 pieces of a `rope`, the cord with the iron ball is a chain.
const LINKS: usize = 10;

/// This many links along a line, each turned against the last. `size` is a metre at its start and at its end.
fn chain(line: &[Vec3], n: usize, size: (f32, f32), l: &mut Loose) {
    let at = |t: f32| {
        let f = t.clamp(0.0, 0.9999) * (line.len() - 1) as f32;
        line[f as usize].lerp(line[f as usize + 1], f.fract())
    };
    for i in 0..n {
        let t = i as f32 / n as f32;
        let (a, b) = (at(t - 0.012), at(t + 1.0 / n as f32 + 0.012));
        let d = (b - a).normalize_or(Vec3::Y);
        let (x, y) = d.any_orthonormal_pair();
        let m = size.0 + (size.1 - size.0) * (t + 0.5 / n as f32);
        let out = if i % 2 == 0 { x } else { y } * 0.034 * m;
        let c = hex(if i % 2 == 0 { "#565864" } else { "#3f414b" });
        let (p, q) = (a + (b - a) * 0.18, b - (b - a) * 0.18);
        for s in [-1.0, 1.0] {
            l.stick(p + out * s, q + out * s, 0.0125 * m, 0.0125 * m, c, Paint::Metal);
            l.stick(p + out * s, a, 0.0125 * m, 0.0115 * m, c, Paint::Metal);
            l.stick(q + out * s, b, 0.0125 * m, 0.0115 * m, c, Paint::Metal);
        }
    }
}

/// The crack itself, a small star.
fn star(l: &mut Loose, at: Vec3, up: Vec3, right: Vec3, age: f32) {
    if age >= 0.7 {
        return;
    }
    let r = 0.006 * (1.0 - age);
    for i in 0..4 {
        let ang = i as f32 * PI * 0.5 + 0.4;
        let d = right * ang.cos() + up * ang.sin();
        let e = right * (ang + PI * 0.5).cos() + up * (ang + PI * 0.5).sin();
        l.tri([at + d * r * 1.8, at + e * r * 0.3, at - e * r * 0.3], hex("#fff0c0"), Paint::Glow);
    }
}
