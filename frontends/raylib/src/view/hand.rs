//! Your hands, what they hold and what sits on it, in your own eyes and seen from outside.
//! data/mounts.toml says which model a part is and where it goes.

use super::*;
use crate::mounted::{Cord, Mounts, On, Weapon};

/// Models that are drawn together, and where.
type Set<'a> = Vec<(&'a Mesh, Mat4)>;

/// Everything a weapon can wear.
pub struct Kit {
    mounts: Mounts,
    models: BTreeMap<String, Mesh>,
}

impl Kit {
    pub fn new(sim: &Sim, files: &Files) -> Result<Kit, String> {
        let mounts = Mounts::load(&sim.data.raw)?;
        let mut models = BTreeMap::new();
        for p in mounts.0.values().flat_map(|w| w.parts.values()) {
            for file in p.hand.iter().map(|q| &q.file).chain(p.cord.iter().filter_map(|c| Some(&c.strung.as_ref()?.file))) {
                if !models.contains_key(file) {
                    models.insert(file.clone(), models::thing(files, file)?);
                }
            }
        }
        Ok(Kit { mounts, models })
    }
    fn weapon(&self, name: &str) -> &Weapon {
        static NONE: Weapon = Weapon { places: BTreeMap::new(), parts: BTreeMap::new() };
        self.mounts.0.get(name).unwrap_or(&NONE)
    }
}

/// The weapon as it's held right now.
struct Gun<'a> {
    name: &'a str,
    /// The parts on it.
    parts: &'a [String],
    to_world: Mat4,
    /// How large `to_world` makes a metre.
    unit: f32,
    /// How far the wood slid back.
    slid: f32,
    /// How far through a reload, 0 to 1.
    reload: f32,
    /// Your other hand is on the wood, this far away from it.
    pumping: Option<Vec3>,
    /// Seen from outside, the arms are drawn by somebody else.
    outside: bool,
    /// Held out to be looked at: your other hand comes from behind it.
    shown: bool,
}
impl Gun<'_> {
    fn hand(&self) -> Mat4 {
        self.to_world
    }
    /// Your other hand on the wood.
    fn other(&self, off: Vec3) -> Mat4 {
        self.to_world * Mat4::from_translation(Vec3::Z * self.slid + off) * Mat4::from_scale(Vec3::new(if self.shown { -1.0 } else { 1.0 }, 1.0, 1.0))
    }
}

/// Where the glove ends, on each of the hands that tools/models/build.py makes.
const WRIST: Vec3 = Vec3::new(0.053, -0.115, 0.186);
const GRIP: Vec3 = Vec3::new(0.0, -0.052, 0.030);
const PUMP_WRIST: Vec3 = Vec3::new(-0.137, -0.063, -0.227);
const CANDLE_WRIST: Vec3 = Vec3::new(-0.035, -0.328, -0.071);

/// You showing what you have.
struct Shown {
    to_world: Mat4,
    unit: f32,
    line: Vec<Vec3>,
    /// Your other hand, if it holds the cord.
    left: Option<Mat4>,
    /// Where every place is.
    places: Vec<(String, Vec3)>,
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Between two places, turning and growing on the way.
fn between(a: Mat4, b: Mat4, k: f32) -> Mat4 {
    let ((sa, ra, ta), (sb, rb, tb)) = (a.to_scale_rotation_translation(), b.to_scale_rotation_translation());
    Mat4::from_scale_rotation_translation(sa.lerp(sb, k), ra.slerp(rb, k), ta.lerp(tb, k))
}
/// Something that points along `d`, like the weapon points to -z.
fn along(d: Vec3, up: Vec3) -> Mat4 {
    let z = -d.normalize_or(Vec3::NEG_Z);
    let x = up.cross(z).normalize_or(z.any_orthonormal_vector());
    Mat4::from_cols(x.extend(0.0), z.cross(x).extend(0.0), z.extend(0.0), Vec3::ZERO.extend(1.0))
}

/// The cord at your side, from the end of the handle, in metres. `tail` is 0, or 1 and -1 for the ones next to it.
fn coil(c: &Cord, start: Vec3, tail: f32, lag: f32) -> Vec<Vec3> {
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
    fn weapon_parts<'a>(&self, sim: &'a Sim) -> &'a [String] {
        sim.run.as_ref().map_or(&[], |r| &r.parts)
    }

    /// The weapon and everything on it, but not the cord.
    fn armed<'a>(&'a self, w: &Gun, sim: &Sim, set: &mut Set<'a>) {
        let wear = self.kit.weapon(w.name);
        let whip = w.name == "whip";
        for (name, m) in if whip { &self.held.whip } else { &self.held.shotgun } {
            if name == "sleeve" && w.outside {
                continue;
            }
            if name == "hand" || name == "sleeve" {
                set.push((m, w.hand()));
            } else if !wear.hides(w.parts, name) {
                set.push((m, w.to_world));
            }
        }
        let slid = Vec3::Z * w.slid;
        for (name, m) in self.held.pump.iter().filter(|_| !whip) {
            match w.pumping {
                _ if name == "sleeve" && w.outside => {}
                Some(off) if name == "hand" || name == "sleeve" => set.push((m, w.other(off))),
                None if name == "hand" || name == "sleeve" => {}
                _ if wear.hides(w.parts, name) => {}
                _ => set.push((m, w.to_world * Mat4::from_translation(slid))),
            }
        }
        for on in wear.on(w.parts, false) {
            if wear.parts[on.part].place == "Tip" {
                continue;
            }
            if let Some(m) = self.kit.models.get(&on.piece.file) {
                set.push((m, w.to_world * self.sits(&on, w.reload, sim)));
            }
        }
    }
    /// An arm from the shoulder to a wrist. The elbow goes to where `out` points.
    fn reach<'a>(&'a self, from: Vec3, to: Vec3, out: Vec3, size: f32, set: &mut Set<'a>) {
        let d = to - from;
        let long = (0.37 * size).max(d.length() * 0.5 + 0.004);
        let out = (out - d * out.dot(d) / d.length_squared().max(1e-6)).normalize_or(Vec3::NEG_Y);
        let elbow = from + d * 0.5 + out * (long * long - d.length_squared() * 0.25).max(0.0).sqrt();
        for (m, a, b) in [(&self.held.arm[0], from, elbow), (&self.held.arm[1], elbow, to)] {
            set.push((m, Mat4::from_translation(a) * along(b - a, out) * Mat4::from_scale(Vec3::new(size, size, a.distance(b)))));
        }
    }
    /// Where a part is on the weapon at this moment.
    fn sits(&self, on: &On, reload: f32, sim: &Sim) -> Mat4 {
        // Two turns more after every attack, fast and then slower.
        let more = 2.0 * (1.0 - (-3.0 * sim.arms.since_attack.min(9.0)).exp());
        let turn = |speed: f32| if speed == 0.0 { 0.0 } else { (self.time * speed + more * speed.signum()) * TAU };
        let leap = on.piece.jump * (-(reload * 5.0)).exp() * (reload * 40.0).min(1.0) * (1.0 + 0.35 * (reload * 34.0).cos()) * (reload > 0.0) as u8 as f32;
        Mat4::from_scale_rotation_translation(Vec3::splat(on.size), on.turn, on.at + Vec3::Y * leap) * Mat4::from_rotation_z(turn(on.piece.spin)) * Mat4::from_rotation_x(turn(on.piece.roll))
    }

    /// The cord of the whip along these points, with what hangs from it and what sits on its end.
    /// `unit` is a metre, and `big` makes the end larger when it's far away.
    #[allow(clippy::too_many_arguments)]
    fn cord<'a>(&'a self, parts: &[String], line: &[Vec3], unit: f32, thick: f32, big: f32, up: Vec3, l: &mut Loose, set: &mut Set<'a>) {
        let wear = self.kit.weapon("whip");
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
        if let Some((s, m)) = c.strung.as_ref().and_then(|s| Some((s, self.kit.models.get(&s.file)?))) {
            for &t in &s.at {
                let size = unit * s.size * big;
                if t >= 1.0 {
                    set.push((m, Mat4::from_translation(end) * along(way, up) * Mat4::from_scale(Vec3::splat(size))));
                    end += way * 0.105 * size;
                } else {
                    let (p, d) = at(t);
                    // It hangs, whichever way the cord goes.
                    let d = (d - up * d.dot(up)).normalize_or(up.any_orthonormal_vector());
                    set.push((m, Mat4::from_translation(p - up * fat(t) * 0.8) * along(d.cross(up), up) * Mat4::from_scale(Vec3::splat(size))));
                }
            }
        }
        let mut bare = true;
        for on in wear.on(parts, false) {
            let Some(m) = self.kit.models.get(&on.piece.file).filter(|_| wear.parts[on.part].place == "Tip") else { continue };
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
    fn candle(&self, g: &Gfx, feel: &Feel, stand: Mat4, wide: f32, unit: f32, loose: &mut Loose) {
        let (full, breath) = (self.wax, self.breath(feel));
        // Fed, it swells for a moment.
        let (fat, high) = (0.50 * wide * (1.0 + self.flare * 0.22), self.high(wide));
        g.draw(&self.held.plate, stand * Mat4::from_scale(Vec3::splat(0.34 * wide)));
        g.draw(&self.held.cage, stand * Mat4::from_scale(Vec3::new(0.62 * wide, (0.010 + TALL) * wide, 0.62 * wide)));
        g.draw(&self.held.wax, stand * Mat4::from_scale(Vec3::new(fat, high, fat)));
        if full > 0.0 {
            // Fed, it leaps. Nearly out, it shrinks and grows with the light.
            let wild = (1.0 + self.flare * 0.9) * (1.0 - self.dying * 0.4) * (0.6 + 0.4 * breath.min(3.0));
            let grow = 0.44 * (0.42 + 0.58 * (full * 1.6).min(1.0)) * wild;
            let lean = Quat::from_rotation_z((self.time * 7.0).sin() * 0.12 - self.sway.0 * 1.5);
            g.draw(&self.held.flame, stand * Mat4::from_scale_rotation_translation(Vec3::new(0.30 + grow * 0.3, grow, 0.30 + grow * 0.3) * wide, lean, Vec3::Y * high));
        }
        if self.dying > 0.0 || full <= 0.0 {
            // Smoke from a wick that wants to go out.
            for i in 0..22 {
                let t = (self.time * 0.45 + i as f32 / 22.0).fract();
                let wave = (t * 8.0 - self.time * 3.0).sin() * 0.020 * t;
                let at = stand.transform_point3(Vec3::new(wave, high + 0.035 + t * 0.17, wave * 0.6));
                let r = unit * (0.0025 + 0.0045 * t) * (1.0 - t).sqrt() * (0.5 + 0.5 * self.dying.max((full <= 0.0) as u32 as f32));
                loose.cube(at, r, t * 5.0 + i as f32, hex("#b9aebb"), Paint::Glow);
            }
        }
    }
    /// How high the wax is right now.
    fn high(&self, wide: f32) -> f32 {
        (0.010 + self.wax * TALL) * wide * (1.0 + self.flare * 0.08)
    }
    /// Where the candle stands when it's on the weapon, and how large it is there.
    fn stand(&self, whip: bool, parts: &[String]) -> (Vec3, f32) {
        if whip { (Vec3::new(0.0, 0.028, -0.18), 0.95) } else { (self.kit.weapon("shotgun").place(parts, "Candle", false).0, 0.76) }
    }
    /// How far your other hand has put the candle onto the barrels, to be free for a reload.
    fn put_down(reload: f32) -> f32 {
        smooth(reload / 0.16) * (1.0 - smooth((reload - 0.84) / 0.16))
    }

    /// Your hand and weapon. Drawn very small right in front of the eye, so walls never cut through it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn weapon(&self, g: &mut Gfx, sim: &Sim, feel: &Feel, eye: Vec3, fwd: Vec3, up: Vec3, aspect: f32) {
        const TINY: f32 = 0.08;
        let a = &sim.arms;
        let Some(def) = sim.weapon() else { return };
        let whip = def.model == "whip";
        let parts = self.weapon_parts(sim);
        let wear = self.kit.weapon(&def.model);
        // The candle has a hand of its own.
        let apart = feel.get("candle", "hand") > 0.0;
        let right = fwd.cross(up);
        let frame = Mat4::from_cols(right.extend(0.0), up.extend(0.0), (-fwd).extend(0.0), eye.extend(1.0));

        let bob = |key: &str| feel.get("weapon_bob", key) * self.moving;
        let step = self.stride * feel.get("weapon_bob", "rate");
        let sl = self.weapon_slide;
        let mut at = if whip { Vec3::new(0.27, -0.235, -0.72) } else { Vec3::new(0.25, -0.275, -0.64) };
        at += wear.holds(parts);
        let fall = (sim.player.vel.y / 40.0).clamp(-0.5, 0.5) * 0.06 - self.dip * 0.3;
        at.x += bob("side") * step.sin() + self.sway.0 * 0.5;
        at.y += bob("up") * (step * 2.0).sin() - self.sway.1 * 0.4 + feel.get("weapon_slide", "lift") * sl;
        at.z += feel.get("weapon_slide", "back") * sl;
        at.y -= fall;
        let mut turn = Vec3::new(self.sway.1 * 0.8, self.sway.0 * 0.9, 0.0); // pitch, yaw, roll
        turn.z = (feel.get("weapon_slide", "roll") * sl).to_radians();
        let mut slid = 0.0;
        let mut reload = 0.0;
        let kick_soon = def.second.as_ref().is_some_and(|s| s.flings) && a.since_second < 0.34;
        if whip {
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
            at.z += back * 0.13;
            at.y += back * 0.025;
            turn.x += back * 0.26;
            if kick_soon {
                // Out of the way of the boot.
                let q = (a.since_second / 0.34 * PI).sin();
                at += Vec3::new(0.09, 0.02, 0.05) * q;
                turn.z -= q * 0.35;
            } else if a.since_second < 0.3 && def.second.as_ref().is_some_and(|s| s.fuse <= 0.0) {
                // The shove.
                let q = (a.since_second / 0.3 * PI).sin();
                at += Vec3::new(-0.12, 0.05, -0.3) * q;
                turn.y += q * 1.0;
            }
            if a.reloading > 0.0 && def.reload > 0.0 {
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
        // The boot comes from below, straight ahead, and goes back.
        let kick = def.second.as_ref().is_some_and(|s| s.flings) && a.since_second < 0.34;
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
        let (foot, wide) = self.stand(whip, parts);
        let on_it = local * Mat4::from_translation(foot);
        let down = if apart { Self::put_down(reload) } else { 1.0 };
        let small = 0.86;
        let resting = {
            let at = Vec3::new(-0.375, -0.225, -0.80)
                + Vec3::new(bob("side") * (step + 0.7).sin() + self.sway.0 * 0.4, bob("up") * (step * 2.0 + 0.9).sin() - self.sway.1 * 0.3 - fall + self.weapon_kick * 0.012, 0.0)
                + Vec3::new(0.03, -0.045, 0.02) * sl;
            Mat4::from_rotation_translation(Quat::from_euler(EulerRot::YXZ, 0.12 + self.sway.0 * 0.5, 0.05, 0.05 - self.sway.0 * 0.8), at)
        };
        let candle = tiny * between(resting * Mat4::from_scale(Vec3::splat(small / wide)), on_it, down);
        let other = (apart && down < 0.999).then(|| tiny * between(resting, on_it, down));

        let mut loose = Loose::default();
        let mut set: Set = vec![];
        // The hand comes in from the side once the candle stands.
        let reaching = (1.0 - smooth((reload - 0.12) / 0.08)) + smooth((reload - 0.80) / 0.08);
        let pumping = (!apart || down > 0.999).then(|| if apart { Vec3::new(-0.10, -0.16, 0.05) * reaching } else { Vec3::ZERO });
        self.armed(&Gun { name: &def.model, parts, to_world, unit: TINY, slid, reload, pumping, outside: false, shown: false }, sim, &mut set);

        let hold = a.holding.and_then(|id| sim.enemy(id));
        let muzzle = to_world.transform_point3(wear.place(parts, if whip { "Cord" } else { "Muzzle" }, false).0);
        if whip {
            let thick = feel.get("whip_trail", "thick").max(0.2);
            let curl = feel.get("whip_trail", "curl");
            let time = feel.get("whip_trail", "time").max(0.05);
            let newest = self.cracks.iter().rev().find(|c| c.whip && c.age < time).map(|c| c.age);
            // Far away everything is small, and the end is what hurts.
            let big = 1.9;
            if let Some(e) = hold {
                let d = &sim.data.enemies[&e.kind];
                let line = rope(muzzle, self.near(eye, e.pos + Vec3::Y * d.height * 0.25, fwd, up), up, right, 0.02, 0.0);
                self.cord(parts, &line, TINY, thick, big, up, &mut loose, &mut set);
            } else if let Some(age) = newest {
                let q = age / time;
                let reach = (q * 3.2).min(1.0);
                for c in self.cracks.iter().filter(|c| c.whip && c.age == age) {
                    let end = muzzle.lerp(self.near(eye, c.to, fwd, up), reach);
                    let bend = (1.0 - q * 2.2).max(0.0) * curl * 0.045;
                    let line = rope(muzzle, end, up, right, bend, c.side);
                    self.cord(parts, &line, TINY, thick, big, up, &mut loose, &mut set);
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
                    self.cord(parts, line, TINY, thick, 1.0, up, &mut loose, &mut set);
                }
            }
        } else {
            for c in self.cracks.iter().filter(|c| !c.whip && c.age < 0.06) {
                let to = self.near(eye, c.to, fwd, up);
                let (a, b) = (muzzle.lerp(to, 0.15 + c.age * 8.0), muzzle.lerp(to, 0.45 + c.age * 9.0));
                loose.stick(a, b, 0.0006, 0.0002, hex("#ffe0a0"), Paint::Glow);
            }
            if a.since_attack < 0.05 && self.cracks.iter().any(|c| !c.whip && c.age < 0.06) {
                for i in 0..7 {
                    let ang = i as f32 / 7.0 * PI * 2.0 + self.time * 50.0;
                    let r = 0.13 * TINY * if i % 2 == 0 { 1.4 } else { 0.8 };
                    let s = (right * ang.cos() + up * ang.sin()) * r;
                    let t = (right * (ang + 0.5).cos() + up * (ang + 0.5).sin()) * r * 0.35;
                    loose.tri([muzzle, muzzle + s, muzzle + t], hex("#ffd070"), Paint::Glow);
                }
            }
        }
        let cam = Camera { at: eye, to: eye + fwd, up, fov: Self::tall(self.pic.weapon_fov, aspect) };
        // Everything here is tiny, so the flame's light is the same strength on all of it.
        let full = self.wax;
        let breath = self.breath(feel);
        g.candle(candle.transform_point3(Vec3::new(-0.03, self.high(wide) + 0.03, 0.0)), 0.75 * (1.0 + self.flare * 0.8) * breath.min(1.7) * if full > 0.0 { 0.2 + 0.8 * self.level(sim) } else { 0.10 });
        g.probe(&self.light_of(ME));
        g.in_front(if whip { 0.5 } else { 0.7 });
        g.camera(&cam, 0.004, 40.0, |g| {
            set.iter().for_each(|(m, at)| g.draw(m, *at));
            self.candle(g, feel, candle, wide, TINY, &mut loose);
            if let Some(m) = other {
                self.held.candle.iter().for_each(|(_, h)| g.draw(h, m));
            }
            if let Some(leg) = leg {
                g.draw(&self.held.boot, leg);
            }
            g.loose(&loose);
        });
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
        let whip = def.model == "whip";
        let parts = self.weapon_parts(sim);
        let wear = self.kit.weapon(&def.model);
        let unit = 1.02;
        // Your left is on the right of the picture. The side of the weapon that you always see faces out.
        let (way, middle, deep) = if whip { (Vec3::new(-0.92, 0.30, -0.16), Vec3::new(0.30, 1.06, -0.56), 0.0) } else { (Vec3::new(-0.97, 0.13, -0.16), Vec3::new(0.05, 1.03, -0.56), -0.20) };
        let f = way.normalize();
        let r = f.cross(Vec3::Y).normalize();
        let u = r.cross(f);
        // From below a little, so that you also see its top.
        let u = Quat::from_axis_angle(f, if whip { 0.0 } else { -0.16 }) * u;
        let r = f.cross(u);
        let you = Mat4::from_rotation_y(yaw);
        let to_world = you * Mat4::from_cols((-r * unit).extend(0.0), (u * unit).extend(0.0), (-f * unit).extend(0.0), (middle + f * deep * unit).extend(1.0));
        let mut out = Shown { to_world, unit, line: vec![], left: None, places: vec![] };
        let mut put = |name: &str, at: Vec3| out.places.push((name.into(), at));
        if whip {
            let c = wear.cord(parts);
            let start = to_world.transform_point3(wear.place(parts, "Cord", false).0);
            // Down in loops between your hands, over the left one, and the end hangs free.
            let s = you.inverse().transform_point3(start);
            let hand = Vec3::new(-0.40, 1.02, -0.54);
            let r = 0.150 * c.wide.min(1.25);
            let mid = Vec3::new((s.x + hand.x) * 0.5, s.y - r * 1.05, -0.56);
            let loops = c.loops.floor().max(1.0);
            let mut p = vec![s];
            let n = (loops * 14.0) as usize;
            for i in 0..=n {
                let t = i as f32 / n as f32;
                let a = FRAC_PI_2 + 0.5 - t * (loops * TAU + 0.9);
                let r = r * (1.0 - 0.13 * t);
                p.push(mid + Vec3::new(-a.cos() * r, a.sin() * r, (0.5 - t) * 0.05));
            }
            p.extend([Vec3::new(0.05, 0.02, -0.01), Vec3::ZERO, Vec3::new(-0.055, 0.0, -0.01), Vec3::new(-0.085, -0.06, -0.01), Vec3::new(-0.092, -0.15, 0.0), Vec3::new(-0.088, -0.24, 0.0)].map(|q| hand + q));
            out.line = p.iter().map(|q| you.transform_point3(*q)).collect();
            out.left = Some(you * Mat4::from_translation(hand) * Mat4::from_rotation_y(0.5) * Mat4::from_rotation_z(0.15) * Mat4::from_scale(Vec3::splat(unit)));
            put("Handle", to_world.transform_point3(wear.place(parts, "Handle", false).0 + wear.places.get("Handle").map_or(Vec3::ZERO, |p| Vec3::from(p.point))));
            put("Cord", you.transform_point3(mid - Vec3::Y * r * 0.8));
            put("Tip", you.transform_point3(hand + Vec3::new(-0.088, -0.30, 0.0)));
        } else {
            for (name, p) in wear.places.iter().filter(|(name, _)| wear.parts.values().any(|p| p.place == **name)) {
                put(name, to_world.transform_point3(wear.place(parts, name, false).0 + Vec3::from(p.point)));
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
        let aside = Vec3::NEG_X * slope * aspect * (0.60 - 0.42 * self.looked_at) * pose.far;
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
        let whip = def.model == "whip";
        let parts = self.weapon_parts(sim);
        let wear = self.kit.weapon(&def.model);
        let who = self.people.last().unwrap();
        let s = 1.95 / PERSON_HEIGHT;
        let t = (self.time * self.pic.poses).floor() / self.pic.poses;
        let a = &sim.arms;
        let reload = if a.reloading > 0.0 && def.reload > 0.0 && !whip && !posing { (1.0 - a.reloading / def.reload).clamp(0.001, 1.0) } else { 0.0 };
        let apart = feel.get("candle", "hand") > 0.0 && !posing;
        let down = if apart { Self::put_down(reload) } else { 1.0 };
        // The body follows where you go, the arms where you aim.
        let go = flat(p.vel);
        let turned = if go.length() > 2.0 { angle_diff(sim::angles_to(go).0, look.0) } else { 0.0 };
        // Running backwards isn't running the other way.
        let back = turned.abs() > 1.9;
        let twist = if back { turned - PI * turned.signum() } else { turned };
        let mut lean = Vec3::new(0.0, twist.clamp(-0.9, 0.9) * 0.5, 0.0);
        let (mut lift, mut left) = (0.0, ((t * 1.6).sin() * 0.1 + 0.15, 0.1));
        if p.sliding {
            lean.x = 0.95;
            lift = 0.12;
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
        let base = Mat4::from_scale_rotation_translation(Vec3::splat(s), Quat::from_euler(EulerRot::YXZ, look.0 + lean.y, lean.x, lean.z), feet + Vec3::Y * lift);
        g.draw(&who.body, base);
        self.belt(g, sim, base, lean.z * 6.0 + (t * 1.6).sin() * 0.1);
        // The head looks where you look, however the body leans.
        let neck = base.transform_point3(NECK);
        let head = Quat::from_euler(EulerRot::YXZ, look.0, look.1 * 0.7, 0.0);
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
            let gun = Gun { name: &def.model, parts, to_world: to * shown.to_world, unit: shown.unit, slid: 0.0, reload: 0.0, pumping: Some(Vec3::ZERO), outside: true, shown: true };
            self.armed(&gun, sim, &mut set);
            self.reach(shoulder(1.0), gun.hand().transform_point3(WRIST + if whip { Vec3::ZERO } else { GRIP }), side * Vec3::new(0.8, -1.0, 0.2), s, &mut set);
            let wrist = match shown.left {
                Some(m) => {
                    let m = to * m * Mat4::from_translation(Vec3::Y * 0.118);
                    self.held.candle.iter().filter(|(n, _)| n == "hand").for_each(|(_, h)| set.push((h, m)));
                    m.transform_point3(CANDLE_WRIST)
                }
                None => gun.other(Vec3::ZERO).transform_point3(PUMP_WRIST),
            };
            self.reach(shoulder(-1.0), wrist, side * Vec3::new(-0.8, -1.0, 0.2), s, &mut set);
            if whip {
                let line: Vec<Vec3> = shown.line.iter().map(|p| to.transform_point3(*p)).collect();
                self.cord(parts, &line, gun.unit, 1.25, 1.0, Vec3::Y, loose, &mut set);
                let c = wear.cord(parts);
                for tail in [1.0, -1.0].into_iter().take(c.tails.clamp(1, 3) - 1) {
                    let hang = &line[line.len() - 4..];
                    let fan: Vec<Vec3> = hang.iter().enumerate().map(|(i, p)| *p + Quat::from_rotation_y(look.0) * Vec3::new(tail * 0.032 * i as f32, 0.012 * i as f32, 0.0)).collect();
                    self.cord(parts, &fan, gun.unit, 1.25, 1.0, Vec3::Y, loose, &mut set);
                }
            }
            set.iter().for_each(|(m, at)| g.draw(m, *at));
            g.draw(&self.blob, models::lay(feet + Vec3::Y * 0.02, Vec3::Y, 0.0, 1.2));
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
        let unit = s * 1.12;
        let aim = Quat::from_euler(EulerRot::YXZ, look.0, turn, 0.0);
        let hold = |mirror: f32, at: Vec3, aim: Quat| Mat4::from_scale_rotation_translation(Vec3::splat(unit), aim, base.transform_point3(SHOULDER * Vec3::new(mirror, 1.0, 1.0)) + aim * (at * s));
        let to_world = hold(1.0, at, aim);
        let gun = Gun { name: &def.model, parts, to_world, unit, slid, reload, pumping: (down > 0.999).then_some(Vec3::ZERO), outside: true, shown: false };
        self.armed(&gun, sim, &mut set);
        self.reach(shoulder(1.0), gun.hand().transform_point3(WRIST + if whip { Vec3::ZERO } else { GRIP }), side * Vec3::new(0.7, -1.0, 0.3), s, &mut set);
        // The candle, in your other hand or on the weapon.
        let (foot, wide) = self.stand(whip, parts);
        let on_it = to_world * Mat4::from_translation(foot);
        let resting = hold(-1.0, Vec3::new(0.02, -0.16, -0.60), Quat::from_rotation_y(look.0));
        self.candle(g, feel, between(resting * Mat4::from_scale(Vec3::splat(0.95 / wide)), on_it, down), wide, unit, loose);
        if down < 0.999 {
            let m = between(resting, on_it, down);
            self.held.candle.iter().filter(|(n, _)| n != "sleeve").for_each(|(_, h)| set.push((h, m)));
            self.reach(shoulder(-1.0), m.transform_point3(CANDLE_WRIST), side * Vec3::new(-0.7, -1.0, 0.3), s, &mut set);
        } else if !whip {
            self.reach(shoulder(-1.0), gun.other(Vec3::ZERO).transform_point3(PUMP_WRIST), side * Vec3::new(-0.7, -1.0, 0.3), s, &mut set);
        }

        let muzzle = to_world.transform_point3(wear.place(parts, if whip { "Cord" } else { "Muzzle" }, false).0);
        let held = a.holding.and_then(|id| sim.enemy(id)).map(|e| (e.pos + Vec3::Y * 0.6, 1.0));
        let newest = self.cracks.iter().rev().find(|c| c.whip && c.age < 0.22).map_or(9.0, |c| c.age);
        let all: Vec<(Vec3, f32)> = held.map_or_else(|| self.cracks.iter().filter(|c| c.whip && c.age == newest).map(|c| (c.to, c.age / 0.22)).collect(), |h| vec![h]);
        for &(to, q) in all.iter().filter(|_| whip) {
            let end = muzzle.lerp(to, (q * 3.2).min(1.0));
            let wave = (1.0 - q * 2.0).max(0.0) * 0.5;
            let line: Vec<Vec3> = (0..=18)
                .map(|i| {
                    let u = i as f32 / 18.0;
                    muzzle.lerp(end, u) + Vec3::Y * ((u * 9.0 - q * 14.0).sin() * wave * u * (1.0 - u) * 3.0)
                })
                .collect();
            self.cord(parts, &line, unit, 2.4, 1.7, Vec3::Y, loose, &mut set);
            if q >= 0.3 && held.is_none() {
                loose.cube(end, 0.12 * (1.0 - q), self.time * 9.0, hex("#ffe0a0"), Paint::Glow);
            }
        }
        if whip && all.is_empty() {
            let c = wear.cord(parts);
            let start = wear.place(parts, "Cord", false).0;
            for tail in [0.0, 1.0, -1.0].into_iter().take(c.tails.clamp(1, 3)) {
                let line: Vec<Vec3> = coil(&c, start, tail, lean.z * 6.0).into_iter().map(|p| to_world.transform_point3(p)).collect();
                self.cord(parts, if tail == 0.0 { &line } else { &line[line.len().saturating_sub(9)..] }, unit, 1.25, 1.0, Vec3::Y, loose, &mut set);
            }
        }
        set.iter().for_each(|(m, at)| g.draw(m, *at));
        if !whip {
            for c in self.cracks.iter().filter(|c| !c.whip && c.age < 0.06) {
                let (a, b) = (muzzle.lerp(c.to, (c.age * 8.0).min(0.7)), muzzle.lerp(c.to, (0.3 + c.age * 9.0).min(1.0)));
                loose.stick(a, b, 0.012, 0.004, hex("#ffe0a0"), Paint::Glow);
            }
            if a.since_attack < 0.05 {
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
            g.draw(&self.blob, models::lay(feet + Vec3::Y * (0.3 - far) + h.n * 0.03, h.n, 0.0, 1.2 * (1.0 - far / 16.0)));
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
