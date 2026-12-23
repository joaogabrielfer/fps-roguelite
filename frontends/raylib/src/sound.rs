//! Every sound is made from numbers when the game starts, so there are no files to load yet.

use raylib::ffi;
use sim::Rng;
use std::collections::BTreeMap;
use std::f32::consts::TAU;

const RATE: f32 = 22050.0;

pub struct Sounds {
    list: BTreeMap<&'static str, Vec<ffi::Sound>>,
    next: BTreeMap<&'static str, usize>,
    /// How far each endless sound is, in halves.
    loops: BTreeMap<&'static str, f32>,
    pub volume: f32,
    on: bool,
}

fn make(seconds: f32, f: impl FnMut(f32) -> f32) -> ffi::Sound {
    let n = (seconds * RATE) as usize;
    let mut f = f;
    // Fades the last bit so nothing clicks.
    let mut data: Vec<i16> = (0..n)
        .map(|i| (f(i as f32 / RATE) * ((n - i) as f32 / 200.0).min(1.0)).clamp(-1.0, 1.0))
        .map(|v| (v * 30000.0) as i16)
        .collect();
    // Copied by raylib, so ours can go away afterwards.
    unsafe {
        ffi::LoadSoundFromWave(ffi::Wave {
            frameCount: n as u32,
            sampleRate: RATE as u32,
            sampleSize: 16,
            channels: 1,
            data: data.as_mut_ptr() as *mut _,
        })
    }
}

/// Noise that only keeps what is below (low) or above (high) a pitch.
struct Hiss {
    r: Rng,
    low: f32,
}
impl Hiss {
    fn new(seed: u64) -> Self {
        Hiss { r: Rng::new(seed), low: 0.0 }
    }
    fn low(&mut self, cut: f32) -> f32 {
        let x = self.r.range(-1.0, 1.0);
        self.low += (x - self.low) * (cut * TAU / RATE).min(1.0);
        self.low
    }
    fn high(&mut self, cut: f32) -> f32 {
        let x = self.r.range(-1.0, 1.0);
        self.low += (x - self.low) * (cut * TAU / RATE).min(1.0);
        x - self.low
    }
}

impl Sounds {
    pub fn new(on: bool) -> Sounds {
        let mut s = Sounds { list: BTreeMap::new(), next: BTreeMap::new(), loops: BTreeMap::new(), volume: 0.6, on };
        if !on {
            return s;
        }
        unsafe { ffi::InitAudioDevice() };
        let fall = |t: f32, k: f32| (-t * k).exp();
        let sine = |t: f32, f: f32| (t * f * TAU).sin();
        let mut add = |name, copies: usize, snd: ffi::Sound| {
            let mut v = vec![snd];
            v.extend((1..copies).map(|_| unsafe { ffi::LoadSoundAlias(snd) }));
            s.list.insert(name, v);
        };
        let (mut a, mut b) = (Hiss::new(1), Hiss::new(2));
        add("whip", 3, make(0.35, move |t| {
            // A rising swish, then the crack.
            if t < 0.07 { a.low(600.0 + t * 30000.0) * t * 9.0 } else {
                let u = t - 0.07;
                b.high(2500.0) * fall(u, 55.0) * 1.3 + b.low(900.0) * fall(u, 16.0) * 0.5
            }
        }));
        let (mut a, mut b) = (Hiss::new(3), Hiss::new(4));
        add("shot", 3, make(0.7, move |t| {
            let boom = sine(t, 95.0 * fall(t, 9.0) + 38.0) * fall(t, 9.0);
            (a.low(5200.0) * fall(t, 22.0) * 1.5 + b.low(700.0) * fall(t, 7.0) * 1.4 + boom * 0.9) * 0.9
        }));
        let mut a = Hiss::new(5);
        add("hit", 4, make(0.16, move |t| a.low(1500.0) * fall(t, 32.0) * 1.7 + sine(t, 150.0) * fall(t, 36.0) * 0.5));
        let mut a = Hiss::new(6);
        add("sweet", 3, make(0.3, move |t| {
            a.high(1800.0) * fall(t, 60.0) + sine(t, 210.0 - t * 300.0) * fall(t, 17.0) * 0.8 + sine(t, 1320.0) * fall(t, 20.0) * 0.18
        }));
        let mut a = Hiss::new(7);
        add("kill", 4, make(0.42, move |t| {
            let wet = (sine(t, 23.0) * 0.5 + 0.6).max(0.0);
            a.low(900.0 + 900.0 * fall(t, 6.0)) * wet * fall(t, 9.0) * 2.0 + sine(t, 90.0 - t * 90.0) * fall(t, 13.0) * 0.8
        }));
        let mut a = Hiss::new(8);
        add("jump", 2, make(0.14, move |t| a.low(700.0) * fall(t, 26.0) * 0.9 + sine(t, 170.0 + t * 500.0) * fall(t, 26.0) * 0.16));
        let mut a = Hiss::new(9);
        add("land", 3, make(0.22, move |t| a.low(420.0) * fall(t, 20.0) * 2.0 + sine(t, 62.0) * fall(t, 20.0) * 0.9));
        let mut a = Hiss::new(10);
        add("slam", 2, make(0.6, move |t| {
            a.low(500.0) * fall(t, 9.0) * 2.0 + sine(t, 52.0 - t * 30.0) * fall(t, 7.0) * 1.1
        }));
        add("bounce", 3, make(0.32, move |t| sine(t, 160.0 + 420.0 * (t * 3.2).min(1.0)) * fall(t, 9.0) * 0.55 + sine(t, 81.0) * fall(t, 24.0) * 0.6));
        // An agogô: two short bells.
        add("perfect", 3, make(0.5, move |t| {
            let bell = |t: f32, f: f32| if t < 0.0 { 0.0 } else {
                (sine(t, f) + sine(t, f * 2.71) * 0.45 + sine(t, f * 4.2) * 0.2) * fall(t, 13.0) * 0.36
            };
            bell(t, 830.0) + bell(t - 0.075, 1245.0)
        }));
        add("late", 2, make(0.14, move |t| sine(t, 240.0 - t * 500.0) * fall(t, 22.0) * 0.25));
        add("tick", 2, make(0.05, move |t| sine(t, 620.0) * fall(t, 80.0) * 0.4));
        add("gate", 2, make(0.4, move |t| (sine(t, 660.0) + sine(t, 990.0) * 0.5) * fall(t, 9.0) * 0.3));
        // One sound for each attack, always the same, at least half a second before it.
        let mut a = Hiss::new(31);
        add("claw", 3, make(0.5, move |t| {
            let growl = (sine(t, 74.0 + t * 90.0) + sine(t, 111.0 + t * 130.0) * 0.6) * (0.6 + 0.4 * sine(t, 31.0));
            (growl * 0.5 + a.low(700.0) * 0.6) * (t * 5.0).min(1.0) * fall((t - 0.35).max(0.0), 14.0)
        }));
        add("rush", 3, make(0.55, move |t| {
            // Two notes on a whistle.
            let f = if t < 0.22 { 1180.0 } else { 1570.0 };
            sine(t, f + 24.0 * sine(t, 27.0)) * 0.3 * (t * 40.0).min(1.0) * fall((t - 0.42).max(0.0), 20.0) * if (t - 0.22).abs() < 0.015 { 0.0 } else { 1.0 }
        }));
        let mut a = Hiss::new(32);
        add("breath", 3, make(1.0, move |t| a.high(700.0 + t * 1500.0) * (t * 1.1).powf(1.5) * 0.75 * if t > 0.95 { 0.2 } else { 1.0 }));
        let (mut a, mut b) = (Hiss::new(33), Hiss::new(34));
        add("burst", 3, make(0.6, move |t| (a.low(1500.0) * fall(t, 9.0) * 1.9 + b.low(260.0) * fall(t, 5.0) * 2.2) * (t * 90.0).min(1.0)));
        let mut a = Hiss::new(35);
        add("hurt", 2, make(0.3, move |t| sine(t, 130.0 - t * 160.0) * fall(t, 12.0) * 0.8 + a.low(900.0) * fall(t, 20.0) * 1.2));
        add("level", 1, make(0.9, move |t| {
            let n = |t: f32, f: f32| if t < 0.0 { 0.0 } else { (sine(t, f) + sine(t, f * 2.0) * 0.4) * fall(t, 6.0) * 0.26 };
            n(t, 523.0) + n(t - 0.08, 659.0) + n(t - 0.16, 784.0) + n(t - 0.24, 1046.0)
        }));
        add("open", 1, make(1.4, move |t| (sine(t, 392.0) + sine(t, 588.0) * 0.6 + sine(t, 1063.0) * 0.3) * fall(t, 3.2) * 0.34));
        // The candle going out: a low bell and a breath of air.
        let mut a = Hiss::new(36);
        add("out", 1, make(2.4, move |t| {
            (sine(t, 98.0) + sine(t, 103.8) * 0.8 + sine(t, 233.0) * 0.3) * fall(t, 1.6) * 0.42 + a.low(1200.0) * fall(t, 7.0) * 0.8
        }));
        // The candle: a kill feeds it, and a heart when it's nearly out.
        let mut a = Hiss::new(37);
        add("flare", 3, make(0.4, move |t| a.low(900.0 + 2600.0 * fall(t, 7.0)) * (t * 30.0).min(1.0) * fall(t, 8.0) * 1.5));
        let mut a = Hiss::new(38);
        add("heart", 3, make(0.28, move |t| (sine(t, 64.0 - t * 70.0) * 1.1 + a.low(240.0) * 0.8) * (t * 120.0).min(1.0) * fall(t, 15.0)));
        let mut a = Hiss::new(11);
        add("reload", 1, make(1.0, move |t| {
            let click = |t: f32, a: &mut Hiss| if t < 0.0 { 0.0 } else { a.high(1500.0) * fall(t, 75.0) };
            click(t - 0.12, &mut a) * 0.6 + click(t - 0.5, &mut a) * 0.6 + click(t - 0.86, &mut a) * 1.1
        }));
        // Loops: two copies of a swell, half a turn apart, always add up to the same loudness.
        for (name, seed, cut) in [("wind", 21, 900.0), ("scrape", 22, 2600.0), ("dread", 23, 160.0)] {
            let mut a = Hiss::new(seed);
            let long = 2.0;
            add(name, 2, make(long, move |t| {
                let swell = (t / long * std::f32::consts::PI).sin();
                (if name == "dread" { a.low(cut) * 1.6 + (sine(t, 55.0) + sine(t, 58.5)) * 0.3 } else if name == "wind" { a.low(cut) * 1.8 } else { a.high(cut) * 0.35 + a.low(cut) * 0.3 }) * swell
            }));
        }
        s
    }

    pub fn play(&mut self, name: &'static str, volume: f32, pitch: f32) {
        self.play_from(name, volume, pitch, 0.0);
    }

    /// `side` is where it comes from: -1 left, 1 right.
    pub fn play_from(&mut self, name: &'static str, volume: f32, pitch: f32, side: f32) {
        let Some(l) = self.list.get(name).filter(|_| self.on) else { return };
        let i = self.next.entry(name).or_insert(0);
        let s = l[*i % l.len()];
        *i += 1;
        unsafe {
            ffi::SetSoundVolume(s, (volume * self.volume).clamp(0.0, 1.0));
            ffi::SetSoundPitch(s, pitch.clamp(0.3, 3.0));
            ffi::SetSoundPan(s, side.clamp(-0.8, 0.8));
            ffi::PlaySound(s);
        }
    }

    /// Call every frame for a sound that never stops.
    pub fn hum(&mut self, name: &'static str, volume: f32, pitch: f32, dt: f32) {
        let Some(l) = self.list.get(name).filter(|_| self.on) else { return };
        let pitch = pitch.clamp(0.3, 3.0);
        let at = self.loops.entry(name).or_insert(0.0);
        let before = *at as usize;
        *at += dt * pitch;
        let v = (volume * self.volume).clamp(0.0, 1.0);
        unsafe {
            for s in l {
                ffi::SetSoundVolume(*s, v);
                ffi::SetSoundPitch(*s, pitch);
            }
            // The next copy starts when this one is loudest.
            if *at as usize != before {
                ffi::PlaySound(l[*at as usize % l.len()]);
            }
        }
    }
}
