//! Burning the candle on purpose: strings of flame around your arms, wax that flies off, sparks at your feet, a trail
//! behind you and small flames where the wax came down. Also the fires of the rules and what only shows in good light.

use super::*;

/// Three colours from the middle of a flame outwards.
const HOT: [Rgb; 3] = [[255, 208, 96], [255, 166, 48], [226, 84, 28]];
/// How many places of your way the trail remembers, how long it stays, and how long wax burns on the ground.
const TRAIL: usize = 90;
const STAYS: f32 = 0.75;
const WAX: f32 = 3.6;

/// What burning leaves behind. Only for the eyes.
#[derive(Default)]
pub(super) struct Blaze {
    /// 0 to 1: how much you burn, and how much the candle is put out.
    pub on: f32,
    pub out: f32,
    trail: VecDeque<(Vec3, f32, u32)>,
    steps: u32,
    drops: Vec<(Vec3, f32, f32)>,
    due: f32,
    spark: f32,
    /// How much of what needs good light can be seen.
    pub shows: f32,
}

/// One small flame that stands on the ground: a dark orange outside and a light inside, both cut in flat planes.
fn flame(l: &mut Loose, at: Vec3, high: f32, time: f32, seed: f32) {
    if high < 0.01 {
        return;
    }
    // Poses, not a smooth wave: ten a second, like everything else that lives here.
    let t = (time * 10.0).floor() * 0.7 + seed * 3.7;
    let lean = Vec3::new((t * 1.9).sin(), 0.0, (t * 2.3).cos()) * high * 0.16;
    let tall = high * (0.82 + 0.18 * (t * 3.1).sin());
    let mid = at + lean * 0.4 + Vec3::Y * tall * 0.36;
    l.stick(at, mid, high * 0.13, high * 0.25, HOT[2], Paint::Glow);
    l.stick(mid, at + lean + Vec3::Y * tall, high * 0.25, 0.0, HOT[1], Paint::Glow);
    l.stick(at + Vec3::Y * high * 0.06, at + lean * 0.5 + Vec3::Y * tall * 0.52, high * 0.13, 0.0, HOT[0], Paint::Glow);
}

impl View {
    /// Moves it along. `dt` is real time.
    pub(super) fn blaze(&mut self, sim: &Sim, dt: f32) {
        let p = &sim.player;
        let burning = sim.run.as_ref().is_some_and(|r| r.flame.burning);
        let out = sim.run.as_ref().is_some_and(|r| r.flame.out > 0.0);
        let light = sim.run.as_ref().map_or(0.0, |r| r.light());
        let good = sim.data.run.burn.offer_light;
        let b = &mut self.blaze;
        b.on = ease(b.on, burning as u8 as f32, if burning { 13.0 } else { 6.0 }, dt);
        b.out = ease(b.out, out as u8 as f32, 16.0, dt);
        b.shows = ease(b.shows, (light >= good) as u8 as f32, 5.0, dt);
        b.trail.iter_mut().for_each(|t| t.1 += dt);
        b.trail.retain(|t| t.1 < STAYS);
        b.drops.iter_mut().for_each(|d| d.1 += dt);
        b.drops.retain(|d| d.1 < WAX);
        if !burning || dt <= 0.0 {
            return;
        }
        let at = p.pos + Vec3::Y * if p.low { 0.35 } else { 0.85 };
        // A place every 30 cm, also when a slow picture skips over a few of them.
        let last = b.trail.back().map_or(at, |t| t.0);
        let count = if last.distance(at) > 6.0 { 1 } else { (last.distance(at) / 0.3) as u32 };
        for i in 1..=count.max(b.trail.is_empty() as u32) {
            b.steps = b.steps.wrapping_add(1);
            let q = i as f32 / count.max(1) as f32;
            b.trail.push_back((last.lerp(at, q), dt * (1.0 - q), b.steps));
        }
        while b.trail.len() > TRAIL {
            b.trail.pop_front();
        }
        // Wax comes down to both sides of you, and goes on burning there.
        let side = Vec3::new(p.yaw.cos(), 0.0, -p.yaw.sin());
        b.due += dt * (7.0 + p.speed() * 0.8);
        while b.due >= 1.0 {
            b.due -= 1.0;
            let from = at + side * self.rng.range(-1.5, 1.5) + flat(p.vel) * self.rng.range(-0.05, 0.12);
            if let (down, Some(h)) = sim.solid.ray(from, Vec3::NEG_Y, 9.0)
                && h.n.y > 0.6
            {
                b.drops.push((from - Vec3::Y * (down - 0.01), 0.0, self.rng.range(0.16, 0.34)));
            }
        }
        // Sparks where your feet touch the ground.
        b.spark += if p.on_ground && p.speed() > 3.0 { dt * 46.0 } else { 0.0 };
        let (ahead, vel) = (flat(p.vel).normalize_or_zero(), flat(p.vel));
        while self.blaze.spark >= 1.0 {
            self.blaze.spark -= 1.0;
            let r = &mut self.rng;
            let at = p.pos + ahead * r.range(0.6, 1.8) + side * r.range(-0.7, 0.7) + Vec3::Y * 0.05;
            let up = r.range(1.5, 5.0);
            let vel = vel * r.range(0.55, 0.95) + side * r.range(-3.0, 3.0) + Vec3::Y * up;
            let color = HOT[r.next_u32() as usize % 3];
            self.bits.push(Bit { at, vel, size: r.range(0.012, 0.030), color, left: r.range(0.25, 0.5), spin: 0.0, wet: false, dust: false, glow: true });
        }
    }

    pub(super) fn calm(&mut self) {
        self.blaze = Blaze::default();
    }

    /// Everything of it that lies or stands in the street.
    pub(super) fn embers(&self, g: &Gfx, sim: &Sim, feel: &Feel, eye: Vec3, look: (f32, f32), loose: &mut Loose) {
        for (i, (at, age, size)) in self.blaze.drops.iter().enumerate() {
            let k = (age * 9.0).min(1.0) * ((WAX - age) / 1.1).min(1.0);
            // Not right under your eyes, where they would hide the ground you land on.
            let near = ((at.distance(eye) - 1.4) / 1.6).clamp(0.25, 1.0);
            flame(loose, *at, size * k * near, self.time, i as f32);
        }
        // Threads of fire and small flames where you were. You see them when you turn around.
        let trail: Vec<_> = self.blaze.trail.iter().collect();
        for w in trail.windows(2) {
            let (a, b) = (w[0], w[1]);
            let left = 1.0 - a.1 / STAYS;
            let d = flat(b.0 - a.0).normalize_or(Vec3::X);
            let side = Vec3::new(d.z, 0.0, -d.x);
            for n in 0..3 {
                let at = |q: Vec3, seed: u32| {
                    let t = seed as f32 * 0.42 + n as f32 * 2.094;
                    q + side * 0.36 * t.sin() + Vec3::Y * (0.30 * t.cos() + 0.35 * (1.0 - left))
                };
                let (from, to) = (at(a.0, a.2), at(b.0, b.2));
                // It must never run through your own eyes, and it grows out of nothing close to them.
                let near = ((to.distance(eye).min(from.distance(eye)) - 1.6) / 2.0).clamp(0.0, 1.0);
                if near <= 0.0 {
                    continue;
                }
                let left = left * near;
                let heat = HOT[if left > 0.75 { 0 } else if left > 0.4 { 1 } else { 2 }];
                // The same width in the picture from near and far.
                let thick = (0.014 + 0.0022 * to.distance(eye)) * left;
                loose.stick(from, to, thick, thick, heat, Paint::Glow);
                if (a.2 + n * 2) % 6 == 0 {
                    flame(loose, from, 0.46 * left, self.time, a.2 as f32);
                }
            }
        }
        // Ground that really burns, as wide as it hurts.
        for (i, f) in sim.fires.iter().enumerate() {
            let k = (f.left / 0.5).min(1.0);
            for n in 0..7 {
                let a = n as f32 * 2.4 + i as f32;
                let r = f.wide * (0.18 + 0.72 * (n as f32 / 6.0).sqrt());
                flame(loose, f.at + Vec3::new(a.cos() * r, 0.02, a.sin() * r), (0.62 - 0.05 * n as f32) * k, self.time, (i * 7 + n) as f32);
            }
        }
        let Some(r) = &sim.run else { return };
        // The copy of you that everyone runs at.
        if let Some((at, left)) = r.flame.lure.filter(|_| r.flame.out <= 0.0) {
            let mut p = sim.player.clone();
            (p.pos, p.vel, p.on_ground, p.sliding, p.low) = (at, Vec3::ZERO, true, false, false);
            self.you(g, sim, feel, &p, at, look, loose, false);
            let k = (left / 0.4).min(1.0);
            for n in 0..12 {
                let a = n as f32 * 2.4;
                let y = 0.1 + 1.5 * (n as f32 / 11.0);
                let r = 0.42 - 0.16 * (n as f32 / 11.0);
                flame(loose, at + Vec3::new(a.cos() * r, y, a.sin() * r), 0.42 * k, self.time, n as f32);
            }
        }
        for (i, at) in r.flame.offers.iter().enumerate() {
            self.offer(*at, i as f32, eye, loose);
        }
    }

    /// Something somebody left for the dead: a clay plate with teeth around the stump of a candle. It grows out of the
    /// dark when yours is bright enough.
    fn offer(&self, at: Vec3, seed: f32, eye: Vec3, l: &mut Loose) {
        let k = self.blaze.shows;
        if k < 0.02 {
            return;
        }
        let y = |h: f32| at + Vec3::Y * h * k;
        l.stick(y(0.0), y(0.05), 0.24 * k, 0.34 * k, hex("#a0583a"), Paint::Glow);
        l.stick(y(0.05), y(0.06), 0.34 * k, 0.29 * k, hex("#7a3e2a"), Paint::Glow);
        l.stick(y(0.06), y(0.26), 0.060 * k, 0.052 * k, hex("#f3e6c4"), Paint::Glow);
        flame(l, y(0.27), 0.22 * k, self.time, seed);
        for i in 0..7 {
            let a = i as f32 * 0.9 + seed;
            l.cube(y(0.10) + Vec3::new(a.cos(), 0.0, a.sin()) * 0.19 * k, 0.040 * k, a * 2.0, hex(["#f2b632", "#d8952a"][i % 2]), Paint::Glow);
        }
        // Sparks that rise, so you notice it from across the street.
        for i in 0..10 {
            let t = (self.time * 0.3 + i as f32 / 10.0 + seed * 0.37).fract();
            let a = i as f32 * 2.4 + t * 2.0;
            let p = y(0.4) + Vec3::new(a.cos() * 0.2, t * 2.6, a.sin() * 0.2);
            l.cube(p, (0.012 + 0.0018 * p.distance(eye)) * (1.0 - t).sqrt() * k, a, HOT[0], Paint::Glow);
        }
    }

    /// Strings of flame from the candle down your arm and around it. `line` is the way they take, `size` how large
    /// your hand is drawn.
    pub(super) fn strings(&self, line: &[Vec3], thick: (f32, f32), size: f32, up: Vec3, l: &mut Loose) {
        let k = self.blaze.on;
        if k < 0.02 || line.len() < 2 {
            return;
        }
        let along = |t: f32| {
            let x = t.clamp(0.0, 0.9999) * (line.len() - 1) as f32;
            let i = x as usize;
            (line[i].lerp(line[i + 1], x.fract()), (line[i + 1] - line[i]).normalize_or(up))
        };
        for n in 0..14 {
            let seed = n as f32 * 1.7;
            // Each one is only a piece that runs along the arm, and starts again.
            let head = (self.time * (0.62 + 0.09 * (n % 4) as f32) + seed * 0.61).fract() * 1.6;
            let long = 0.52;
            let at = |t: f32| {
                let (p, d) = along(t);
                let u = d.cross(up).normalize_or(Vec3::X);
                let v = d.cross(u);
                // Half of them wind the other way round, so they cross.
                let way = if n % 2 == 0 { 1.0 } else { -1.0 };
                let a = way * (t * (13.0 + (n % 3) as f32 * 3.0) + self.time * 2.0) + seed * 2.2;
                // Wide around the candle, and close to the arm further down.
                let thick = thick.0 + (thick.1 - thick.0) * (t * 2.2).min(1.0);
                p + (u * a.cos() + v * a.sin()) * thick * (0.88 + 0.06 * (n % 4) as f32) * (1.0 + 0.10 * (self.time * 9.0 + t * 20.0 + seed).sin())
            };
            const STEPS: usize = 26;
            for i in 0..STEPS {
                let (a, b) = (i as f32 / STEPS as f32, (i + 1) as f32 / STEPS as f32);
                let (from, to) = (head - long * a, head - long * b);
                if to < 0.0 || from > 1.0 {
                    continue;
                }
                // Thin in front, thick behind the head, and thin again at the end.
                let w = |q: f32| (q * 7.0).min(1.0) * (1.0 - q).powf(0.7) * (0.0036 + 0.0012 * (n % 3) as f32) * size * k;
                l.stick(at(from), at(to), w(a), w(b), HOT[if a < 0.3 { 0 } else if a < 0.65 { 1 } else { 2 }], Paint::Glow);
            }
        }
    }

    /// Wax that runs down the candle, and wax that flies off it to the back.
    pub(super) fn melting(&self, stand: Mat4, high: f32, fat: f32, wide: f32, unit: f32, l: &mut Loose) {
        let k = self.blaze.on;
        if k < 0.02 {
            return;
        }
        let cream = [hex("#fff0c0"), hex("#e6d6a6")];
        for i in 0..9 {
            let a = i as f32 * 0.70 + 0.3;
            let t = (self.time * (0.7 + 0.13 * (i % 4) as f32) + i as f32 * 0.37).fract();
            let q = |y: f32| stand.transform_point3(Vec3::new(a.cos() * fat * 0.114, y, a.sin() * fat * 0.114));
            let (top, end) = (q(high), q(high * (1.0 - t * 0.95)));
            l.stick(top, end, unit * 0.0022 * k, unit * 0.0038 * k, cream[1], Paint::Plain);
            l.drop(end, (end - top).normalize_or(-Vec3::Y) * 1.2, unit * 0.0055 * k, a, cream[0]);
        }
        for i in 0..10 {
            let whole = self.time * 1.6 + i as f32 / 10.0;
            let (t, a) = (whole.fract(), i as f32 * 2.4 + whole.floor());
            // Out, towards you, and then down.
            let at = |t: f32| stand.transform_point3(Vec3::Y * high + Vec3::new(a.cos() * (0.03 + 0.17 * t), 0.09 * t - 0.34 * t * t, 0.02 + 0.22 * t + 0.05 * a.sin()) * wide);
            let (p, q) = (at(t), at(t + 0.02));
            let r = unit * 0.0042 * k * (1.0 - t * 0.5) * (t * 12.0).min(1.0);
            if i % 3 == 0 {
                l.stick(p, p + (q - p).normalize_or(Vec3::Y) * r * 5.0, r, 0.0, HOT[1], Paint::Glow);
            } else {
                l.drop(p, (q - p).normalize_or(Vec3::Y) * 5.0, r, a, cream[i % 2]);
            }
        }
    }
}
