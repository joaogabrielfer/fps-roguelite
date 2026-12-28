//! Burning the candle on purpose: fire that wraps your arms and hands, wax that flies off, sparks at your feet, a trail
//! behind you and small flames where the wax came down. Also the fires of the rules and what only shows in good light.

use super::*;

/// Three colours from the middle of a flame outwards.
const HOT: [Rgb; 3] = [[255, 214, 104], [255, 146, 34], [236, 66, 14]];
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
    /// Seconds since you began.
    since: f32,
    /// How much is still paid for, 0 to 1, when every press adds a bit. The fire is as large as that.
    fuel: Option<f32>,
    size: f32,
    /// You just pressed again: 1, and gone in a moment.
    pulse: f32,
    trail: VecDeque<(Vec3, f32, u32)>,
    steps: u32,
    drops: Vec<(Vec3, f32, f32)>,
    due: f32,
    spark: f32,
    /// How much of what needs good light can be seen.
    pub shows: f32,
    /// Where you lit it, and how long ago: a ring of fire runs away from there.
    wave: Option<(Vec3, f32)>,
    /// How wide the last one was that hurt.
    pub(super) wide: f32,
    ember: f32,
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
        b.since = if burning || b.on > 0.05 { b.since + dt } else { 0.0 };
        b.pulse *= (-dt * 6.0).exp();
        b.size = ease(b.size, b.fuel.map_or(1.0, |f| 0.80 + 0.75 * f), 14.0, dt);
        b.out = ease(b.out, out as u8 as f32, 16.0, dt);
        b.shows = ease(b.shows, (light >= good) as u8 as f32, 5.0, dt);
        b.wave = b.wave.map(|w| (w.0, w.1 + dt)).filter(|w| w.1 < 0.5);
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
        // Embers that fly past you, never through the middle.
        b.ember += dt * (16.0 + p.speed() * 2.0);
        while self.blaze.ember >= 1.0 {
            self.blaze.ember -= 1.0;
            let r = &mut self.rng;
            let ahead = look_dir(p.yaw, 0.0);
            let out = r.range(1.3, 4.5) * if r.unit() < 0.5 { 1.0 } else { -1.0 };
            let at = p.pos + ahead * r.range(3.0, 11.0) + side * out + Vec3::Y * r.range(0.2, 3.4);
            let vel = -ahead * r.range(2.0, 7.0) + Vec3::Y * r.range(0.5, 2.5) + side * r.range(-1.0, 1.0);
            let color = HOT[r.next_u32() as usize % 3];
            self.bits.push(Bit { at, vel, size: r.range(0.014, 0.034), color, left: r.range(0.35, 0.8), spin: 0.0, wet: false, dust: true, glow: true });
        }
        // Sparks where your feet touch the ground.
        self.blaze.spark += if p.on_ground && p.speed() > 3.0 { dt * 46.0 } else { 0.0 };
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

    /// You lit it.
    pub(super) fn ignite(&mut self, at: Vec3) {
        self.blaze.since = 0.0;
        self.blaze.wave = Some((at, 0.0));
        for i in 0..44 {
            let r = &mut self.rng;
            let a = i as f32 / 44.0 * TAU + r.range(-0.06, 0.06);
            let vel = Vec3::new(a.cos(), 0.0, a.sin()) * r.range(9.0, 15.0) + Vec3::Y * r.range(1.0, 5.5);
            let color = HOT[r.next_u32() as usize % 3];
            self.bits.push(Bit { at: at + Vec3::Y * 0.5 + vel * 0.05, vel, size: r.range(0.02, 0.05), color, left: r.range(0.3, 0.6), spin: 0.0, wet: false, dust: false, glow: true });
        }
    }
    /// You pressed again while it burned: another ring, sparks all around, and more fire on you. `full` is how much is paid
    /// for now, and every press sounds a step higher.
    pub fn feed(&mut self, snd: &mut Sounds, at: Vec3, full: f32) {
        snd.play("feed", 0.85 + 0.15 * full, [1.0, 1.122, 1.26, 1.335, 1.498][((full * 4.0 - 0.6).max(0.0) as usize).min(4)]);
        self.flare = self.flare.max(0.8 + 0.5 * full);
        self.rumble = (0.5, 0.10);
        self.shake = self.shake.max(0.35);
        self.fov_extra += 3.0;
        self.blaze.pulse = 1.0;
        self.blaze.wave = Some((at, 0.10));
        for i in 0..26 {
            let r = &mut self.rng;
            let a = i as f32 / 26.0 * TAU + r.range(-0.1, 0.1);
            let vel = Vec3::new(a.cos(), 0.0, a.sin()) * r.range(6.0, 12.0) + Vec3::Y * r.range(1.5, 6.0);
            let color = HOT[r.next_u32() as usize % 3];
            self.bits.push(Bit { at: at + Vec3::Y * 0.6 + vel * 0.06, vel, size: r.range(0.02, 0.045), color, left: r.range(0.25, 0.5), spin: 0.0, wet: false, dust: false, glow: true });
        }
    }
    pub fn fuel(&mut self, left: Option<f32>) {
        self.blaze.fuel = left;
    }
    /// How large the fire on you is.
    fn large(&self) -> f32 {
        self.blaze.size * (1.0 + 0.45 * self.blaze.pulse)
    }
    /// And it's a candle again: smoke, and nothing at the sides any more.
    pub(super) fn quench(&mut self, sim: &Sim) {
        let p = &sim.player;
        let ahead = look_dir(p.yaw, 0.0);
        for i in 0..16 {
            self.puff(p.pos + ahead * 1.2 + Vec3::Y * 0.7, 2.2);
            let b = self.bits.last_mut().unwrap();
            (b.vel, b.color, b.left) = (b.vel + flat(p.vel) * 0.8 + Vec3::Y * 1.2, hex(if i % 2 == 0 { "#6a606c" } else { "#453d48" }), b.left * 1.6);
        }
    }
    /// How much it burns, for how long already, and whether it just got more.
    pub fn burning(&self) -> (f32, f32, f32) {
        (self.blaze.on, self.blaze.since, self.blaze.pulse)
    }

    pub(super) fn calm(&mut self) {
        self.blaze = Blaze::default();
    }

    /// Everything of it that lies or stands in the street.
    pub(super) fn embers(&self, g: &Gfx, sim: &Sim, feel: &Feel, eye: Vec3, look: (f32, f32), loose: &mut Loose, fire: &mut Fire) {
        for (i, (at, age, size)) in self.blaze.drops.iter().enumerate() {
            let k = (age * 9.0).min(1.0) * ((WAX - age) / 1.1).min(1.0);
            // Not right under your eyes, where they would hide the ground you land on.
            let near = ((at.distance(eye) - 1.4) / 1.6).clamp(0.25, 1.0);
            flame(loose, *at, size * k * near, self.time, i as f32);
            fire.leaf(*at, Vec3::Y * size * 2.1 * k, eye, size * 1.1 * k, (size * 0.3, i as f32 + self.time * 8.0), 0.85, 0.8 * near);
        }
        // A wall of fire where you were, that sinks to the ground. You see it when you turn around.
        for (at, age, n) in &self.blaze.trail {
            let left = 1.0 - age / STAYS;
            // It must never burn in front of your own eyes.
            let near = ((at.distance(eye) - 1.8) / 2.0).clamp(0.0, 1.0);
            for q in 0..2 {
                let seed = (n * 2 + q) as f32 * 2.4;
                let side = Vec3::new(seed.cos(), 0.0, seed.sin()) * 0.34;
                let foot = *at + side - Vec3::Y * (0.35 + 0.35 * (1.0 - left)) + Vec3::Y * 0.5 * (seed * 0.61).fract();
                let high = (0.55 + 0.5 * (seed * 0.37).fract()) * (0.4 + 0.6 * left);
                fire.leaf(foot, Vec3::Y * high, eye, 0.34 * (0.5 + 0.5 * left), (0.12, seed + self.time * 8.0), 0.35 + 0.65 * left, left.sqrt() * near * 0.8);
            }
        }
        // The ring that runs away from where you lit it. One that hurts goes exactly as far as it hurts.
        if let Some((at, age)) = self.blaze.wave {
            let far = if sim.run.as_ref().is_some_and(|r| r.fire_ring()) { self.blaze.wide.max(2.0) } else { 8.3 };
            let q = age / 0.5;
            let r = 0.8 + (far - 0.8) * (1.0 - (1.0 - q) * (1.0 - q));
            for i in 0..46 {
                let a = i as f32 / 46.0 * TAU;
                let foot = at + Vec3::new(a.cos() * r, 0.02, a.sin() * r);
                let near = ((foot.distance(eye) - 1.5) / 1.2).clamp(0.0, 1.0);
                fire.leaf(foot, Vec3::Y * (1.15 - 0.6 * q) * (0.8 + 0.2 * (i as f32 * 1.9).sin()), eye, 0.62 * (1.0 - 0.5 * q), (0.16, i as f32 * 1.7 + self.time * 9.0), 1.0 - 0.6 * q, (1.0 - q).sqrt() * near);
            }
        }
        // Ground that really burns, as wide as it hurts.
        for (i, f) in sim.fires.iter().enumerate() {
            let k = (f.left / 0.5).min(1.0);
            for n in 0..7 {
                let a = n as f32 * 2.4 + i as f32;
                let r = f.wide * (0.18 + 0.72 * (n as f32 / 6.0).sqrt());
                flame(loose, f.at + Vec3::new(a.cos() * r, 0.02, a.sin() * r), (0.62 - 0.05 * n as f32) * k, self.time, (i * 7 + n) as f32);
                let seed = (i * 7 + n) as f32;
                fire.leaf(f.at + Vec3::new(a.cos() * r, 0.0, a.sin() * r), Vec3::Y * (0.8 + 0.25 * (self.time * 7.0 + seed).sin()) * k, eye, 0.5 * k, (0.14, seed + self.time * 7.0), 0.9, 0.8);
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

    /// Fire that runs from the candle down your arm and wraps it, and your hand with it. `line` is the way it takes, `from`
    /// how long after the first moment it gets there, `thick` how far from the middle of the arm it stands.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn wrapped(&self, line: &[Vec3], from: f32, thick: (f32, f32), size: f32, eye: Vec3, up: Vec3, f: &mut Fire) {
        let k = self.blaze.on;
        let size = size * self.large();
        if k < 0.02 || line.len() < 2 {
            return;
        }
        // How far down the arm it has come.
        let there = ((self.blaze.since - from) / 0.22).clamp(0.0, 1.0);
        if there <= 0.0 {
            return;
        }
        let along = |t: f32| {
            let x = t.clamp(0.0, 0.9999) * (line.len() - 1) as f32;
            let i = x as usize;
            (line[i].lerp(line[i + 1], x.fract()), (line[i + 1] - line[i]).normalize_or(up))
        };
        let on = |t: f32, a: f32| {
            let (p, d) = along(t);
            let u = d.cross(up).normalize_or(Vec3::X);
            let out = u * a.cos() + d.cross(u) * a.sin();
            // Wide around the candle, and close to the arm further down.
            (p + out * (thick.0 + (thick.1 - thick.0) * (t * 2.2).min(1.0)), out, d)
        };
        // Two bands that wind around it, one each way, made of flames that overlap.
        for n in 0..2 {
            let way = if n == 0 { 1.0 } else { -1.0 };
            for i in 0..34 {
                let t = (i as f32 / 34.0 + self.time * 0.28).fract();
                if t > there {
                    continue;
                }
                let a = way * (t * 11.0 - self.time * 2.6) + n as f32 * 2.0;
                let (at, out, d) = on(t, a);
                let next = on((t + 0.05).min(1.0), way * ((t + 0.05) * 11.0 - self.time * 2.6) + n as f32 * 2.0).0;
                let lick = 0.75 + 0.35 * (self.time * 13.0 + i as f32 * 1.9).sin();
                let flow = (next - at).normalize_or(d) * 0.085 + (up * 0.050 + out * 0.026) * lick;
                f.leaf(at, flow * size, eye, 0.050 * size, (0.010 * size, self.time * 9.0 + i as f32), 0.92, k * 0.85);
            }
        }
        // And tongues that let go of it and rise.
        for i in 0..30 {
            let beat = self.time * (1.5 + 0.5 * (i as f32 * 0.618).fract()) + i as f32 * 0.37;
            let (t, seed) = (beat.fract(), beat.floor() * 7.31 + i as f32 * 12.9);
            let (s, a) = ((seed * 0.7548).fract(), (seed * 0.5698).fract() * TAU);
            if s > there {
                continue;
            }
            let (at, out, d) = on(s, a);
            let life = (t * PI).sin();
            let flow = (up + out * 0.45 + d * 0.30).normalize_or(up) * (0.05 + 0.075 * (seed * 0.31).fract()) * (0.35 + 0.65 * life);
            f.leaf(at + up * 0.05 * t * size, flow * size, eye, (0.026 + 0.022 * life) * size, (0.016 * size, seed + self.time * 6.0), 1.0 - 0.55 * t, k * life.sqrt());
        }
    }

    /// What the flame of the candle becomes: tall, wide and warm, and leaning over the hand that holds it.
    pub(super) fn torch(&self, foot: Vec3, size: f32, eye: Vec3, up: Vec3, right: Vec3, f: &mut Fire) {
        let k = self.blaze.on;
        let size = size * self.large();
        if k < 0.02 {
            return;
        }
        for i in 0..15 {
            let beat = self.time * (1.9 + 0.5 * (i as f32 * 0.618).fract()) + i as f32 / 15.0;
            let (t, seed) = (beat.fract(), i as f32 * 2.4 + beat.floor() * 1.7);
            let life = (t * PI).sin();
            let at = foot + (right * seed.cos() * 0.026 + (right.cross(up)) * seed.sin() * 0.026) * size + up * (0.07 * t - 0.02) * size;
            let flow = (up + right * (0.30 * (seed * 1.3 + self.time * 3.0).sin())).normalize_or(up) * (0.09 + 0.13 * life) * (0.55 + 0.45 * k);
            f.leaf(at, flow * size, eye, (0.042 + 0.034 * life) * size, (0.016 * size, seed + self.time * 8.0), 1.0 - 0.45 * t, k * life.sqrt());
        }
    }

    /// Fire along both sides of what you see. The middle stays free, so it hides nobody. `half` is half of the picture,
    /// this far away: to the side and up.
    pub(super) fn at_the_sides(&self, middle: Vec3, half: (f32, f32), eye: Vec3, up: Vec3, right: Vec3, f: &mut Fire) {
        let k = self.blaze.on;
        if k < 0.02 {
            return;
        }
        // It jumps up when you light it, and then stands lower.
        let burst = (-self.blaze.since * 4.0).exp().max(self.blaze.pulse);
        for side in [-1.0f32, 1.0] {
            for i in 0..26 {
                let beat = self.time * (1.1 + 0.5 * (i as f32 * 0.618).fract()) + i as f32 * 0.31 + side;
                let (t, seed) = (beat.fract(), beat.floor() * 7.31 + i as f32 * 12.9 + side * 3.0);
                let life = (t * PI).sin();
                // Most of it low down.
                let y = -1.05 + 1.75 * (i as f32 / 26.0).powf(1.25) + 0.25 * t;
                let low = 1.0 - 0.55 * ((y + 1.0) / 1.8).clamp(0.0, 1.0);
                let size = half.1 * (0.20 + 0.10 * (seed * 0.37).fract()) * low * (0.55 + 0.45 * life) * (1.0 + 0.9 * burst);
                let at = middle + right * side * (half.0 * 1.01 - size * 0.10) + up * half.1 * y;
                let flow = (up - right * side * (0.30 + 0.25 * (seed + self.time * 3.0).sin())).normalize_or(up) * size * 1.9;
                f.leaf(at, flow, eye, size, (size * 0.25, seed + self.time * 7.0), 1.0 - 0.45 * t, k * life.sqrt() * 0.9);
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
