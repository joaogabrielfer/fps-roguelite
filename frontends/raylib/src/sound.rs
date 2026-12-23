//! Plays the files in data/sounds. How loud and how varied they are is in data/sound.toml.

use crate::files::Files;
use raylib::ffi;
use sim::Rng;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU32, Ordering};
use toml::Table;

/// How many times each file can sound at once.
const VOICES: usize = 3;
const ONCE: [&str; 38] = [
    "shot", "whip", "snap", "caught", "throw", "swing", "reload", "hit", "sweet", "kill", "hurt", "step", "jump", "land", "kick", "slam", "bounce",
    "perfect", "late", "gate", "claw", "rush", "breath", "spit", "burst", "flare", "heart", "level", "open", "known", "gone", "pulled", "won", "lost",
    "deal", "flip", "pick", "hover",
];
const MORE: [&str; 4] = ["tick", "wind", "scrape", "dread"];
const MUSIC: [&str; 2] = ["night", "band"];

struct Sound {
    /// Every take, with its voices.
    takes: Vec<Vec<ffi::Sound>>,
    /// The same as numbers, for films. Left and right.
    plain: Vec<Vec<[f32; 2]>>,
    /// The take that played last, and the voice each take plays next.
    last: usize,
    next: Vec<usize>,
    /// When it last started.
    at: f64,
    /// For an endless sound: how far it is, in halves, and how long a half is.
    along: f32,
    half: f32,
}

struct Music {
    music: ffi::Music,
    /// raylib reads from this while it plays.
    _file: Vec<u8>,
    volume: f32,
    pitch: f32,
}

#[derive(Clone, Copy)]
struct Mixed {
    loud: f32,
    vary: f32,
    rest: f32,
}

pub struct Sounds {
    list: BTreeMap<&'static str, Sound>,
    music: BTreeMap<&'static str, Music>,
    table: Table,
    rng: Rng,
    pub volume: f32,
    set: f32,
    /// Slow motion also sounds slow.
    pub slow: f32,
    /// While filming, sounds go in here instead, at this many seconds.
    pub film: Option<Vec<[f32; 2]>>,
    pub at: f32,
    /// What couldn't be read, to show once.
    pub fault: Option<String>,
}

/// Samples per second in the files and in films.
pub const RATE: u32 = 44100;

/// The loudness that `limit` has turned everything down to, as bits, because it runs beside the game.
static DOWN: AtomicU32 = AtomicU32::new(0x3f80_0000);

/// One step of `limit`: how far down now.
fn calm(s: &mut [f32], down: &mut f32) {
    let top = s[0].abs().max(s[1].abs());
    let want = if top > 0.92 { 0.92 / top } else { 1.0 };
    // At once down, slowly back up: about a sixth of a second.
    *down = if want < *down { want } else { *down + (want - *down) * 0.00013 };
    s[0] *= *down;
    s[1] *= *down;
}

/// When a lot happens at once it gets turned down for a moment instead of crackling.
unsafe extern "C" fn limit(data: *mut std::ffi::c_void, frames: u32) {
    let all = unsafe { std::slice::from_raw_parts_mut(data as *mut f32, frames as usize * 2) };
    let mut down = f32::from_bits(DOWN.load(Ordering::Relaxed));
    for s in all.chunks_exact_mut(2) {
        calm(s, &mut down);
    }
    DOWN.store(down.to_bits(), Ordering::Relaxed);
}

impl Sounds {
    pub fn new(on: bool, files: &Files, raw: &Table) -> Sounds {
        let mut s = Sounds { list: BTreeMap::new(), music: BTreeMap::new(), table: Table::new(), rng: Rng::new(5), volume: 0.6, set: -1.0, slow: 1.0, film: None, at: 0.0, fault: None };
        s.reload(raw);
        if !on {
            return s;
        }
        unsafe {
            ffi::InitAudioDevice();
            if !ffi::IsAudioDeviceReady() {
                s.fault = Some("No sound: there is nothing to play it on".into());
                return s;
            }
            // Enough for the music to go on while something loads.
            ffi::SetAudioStreamBufferSizeDefault(8192);
            ffi::AttachAudioMixedProcessor(Some(limit));
        }
        for name in ONCE.into_iter().chain(MORE) {
            match load(files, name) {
                Ok(x) => {
                    s.list.insert(name, x);
                }
                Err(e) => s.fault = Some(e),
            }
        }
        for name in MUSIC {
            let read = files.read(&format!("sounds/{name}.ogg"));
            let music = read.and_then(|file| {
                let music = unsafe { ffi::LoadMusicStreamFromMemory(c".ogg".as_ptr(), file.as_ptr(), file.len() as i32) };
                if music.frameCount == 0 { Err(format!("data/sounds/{name}.ogg can't be read")) } else { Ok(Music { music, _file: file, volume: 0.0, pitch: 1.0 }) }
            });
            match music {
                Ok(m) => {
                    unsafe {
                        ffi::SetMusicVolume(m.music, 0.0);
                        ffi::PlayMusicStream(m.music);
                    }
                    s.music.insert(name, m);
                }
                Err(e) => s.fault = Some(e),
            }
        }
        s
    }

    pub fn reload(&mut self, raw: &Table) {
        self.table = raw.get("sound").and_then(|v| v.as_table()).cloned().unwrap_or_default();
    }

    /// A number from data/sound.toml.
    pub fn get(&self, name: &str, key: &str, or: f32) -> f32 {
        let from = |n: &str| self.table.get(n)?.get(key).and_then(|v| v.as_float().or(v.as_integer().map(|i| i as f64)));
        from(name).or(from("usual")).map_or(or, |v| v as f32)
    }
    fn mixed(&self, name: &str) -> Mixed {
        Mixed { loud: self.get(name, "loud", 1.0), vary: self.get(name, "vary", 0.0), rest: self.get(name, "rest", 0.0) }
    }

    pub fn play(&mut self, name: &'static str, volume: f32, pitch: f32) {
        self.play_from(name, volume, pitch, 0.0);
    }

    /// `side` is where it comes from: -1 left, 1 right.
    pub fn play_from(&mut self, name: &'static str, volume: f32, pitch: f32, side: f32) {
        let m = self.mixed(name);
        let now = if self.film.is_some() { self.at as f64 } else { unsafe { ffi::GetTime() } };
        let Some(s) = self.list.get_mut(name) else { return };
        if (now - s.at).abs() < m.rest as f64 {
            return;
        }
        s.at = now;
        // Never the same take twice in a row.
        let n = s.takes.len();
        if n > 1 {
            s.last = (s.last + 1 + self.rng.next_u32() as usize % (n - 1)) % n;
        }
        let voice = s.takes[s.last][s.next[s.last] % VOICES];
        s.next[s.last] += 1;
        let pitch = pitch * self.slow.powf(0.6) * (1.0 + self.rng.range(-m.vary, m.vary));
        if let Some(film) = &mut self.film {
            let from = (self.at * RATE as f32) as usize;
            let (take, side) = (&s.plain[s.last], side.clamp(-0.8, 0.8));
            let loud = [1.0 - side.max(0.0), 1.0 + side.min(0.0)].map(|k| k * volume * m.loud);
            let long = (take.len() as f32 / pitch) as usize;
            film.resize(film.len().max(from + long), [0.0; 2]);
            for (i, out) in film[from..from + long].iter_mut().enumerate() {
                let at = i as f32 * pitch;
                let (a, u) = (at as usize, at.fract());
                let Some(b) = take.get(a + 1) else { break };
                for k in 0..2 {
                    out[k] += (take[a][k] * (1.0 - u) + b[k] * u) * loud[k];
                }
            }
            return;
        }
        unsafe {
            ffi::SetSoundVolume(voice, (volume * m.loud).clamp(0.0, 2.0));
            ffi::SetSoundPitch(voice, pitch.clamp(0.3, 3.0));
            ffi::SetSoundPan(voice, side.clamp(-0.8, 0.8));
            ffi::PlaySound(voice);
        }
    }

    /// Call every frame for a sound that never stops. The file swells and fades, and two of them half a turn apart
    /// always add up to the same loudness.
    pub fn hum(&mut self, name: &'static str, volume: f32, pitch: f32, dt: f32) {
        let loud = self.mixed(name).loud;
        let Some(s) = self.list.get_mut(name) else { return };
        let pitch = pitch.clamp(0.3, 3.0);
        let before = s.along as usize;
        s.along += dt * pitch / s.half;
        let l = &s.takes[0][..2];
        unsafe {
            for v in l {
                ffi::SetSoundVolume(*v, (volume * loud).clamp(0.0, 2.0));
                ffi::SetSoundPitch(*v, pitch);
            }
            // The next one starts when this one is loudest.
            if s.along as usize != before {
                ffi::PlaySound(l[s.along as usize % 2]);
            }
        }
    }

    /// Call every frame. Changes of the music take a while.
    pub fn music(&mut self, name: &'static str, volume: f32, pitch: f32, dt: f32) {
        let loud = self.mixed(name).loud;
        let Some(m) = self.music.get_mut(name) else { return };
        let k = 1.0 - (-dt * 0.9).exp();
        m.volume += (volume * loud - m.volume) * k;
        m.pitch += (pitch - m.pitch) * k;
        unsafe {
            ffi::SetMusicVolume(m.music, m.volume.max(0.0));
            ffi::SetMusicPitch(m.music, m.pitch.clamp(0.3, 2.0));
            ffi::UpdateMusicStream(m.music);
        }
    }

    /// Everything that was heard in the film, calmed down like the game's own sound.
    pub fn end_film(&mut self) -> Vec<[f32; 2]> {
        let mut all = self.film.take().unwrap_or_default();
        let long = ((self.at + 0.1) * RATE as f32) as usize;
        all.resize(long, [0.0; 2]);
        let mut down = 1.0;
        for s in &mut all {
            calm(s, &mut down);
        }
        all
    }

    /// Once a frame.
    pub fn update(&mut self) {
        if self.set != self.volume {
            self.set = self.volume;
            unsafe { ffi::SetMasterVolume(self.volume) };
        }
    }
}

/// NAME.ogg, or NAME_1.ogg, NAME_2.ogg and so on.
fn load(files: &Files, name: &str) -> Result<Sound, String> {
    let (mut takes, mut plain) = (vec![], vec![]);
    let mut long = 1.0;
    let mut add = |file: Vec<u8>| unsafe {
        let mut w = ffi::LoadWaveFromMemory(c".ogg".as_ptr(), file.as_ptr(), file.len() as i32);
        if w.frameCount == 0 {
            return Err(format!("data/sounds/{name}: one of its files can't be read"));
        }
        long = w.frameCount as f32 / w.sampleRate as f32;
        let s = ffi::LoadSoundFromWave(w);
        ffi::WaveFormat(&mut w, RATE as i32, 32, 2);
        plain.push(std::slice::from_raw_parts(w.data as *const [f32; 2], w.frameCount as usize).to_vec());
        ffi::UnloadWave(w);
        let mut voices = vec![s];
        voices.extend((1..VOICES).map(|_| ffi::LoadSoundAlias(s)));
        takes.push(voices);
        Ok(())
    };
    match files.read(&format!("sounds/{name}.ogg")) {
        Ok(f) => add(f)?,
        Err(_) => {
            let mut i = 1;
            while let Ok(f) = files.read(&format!("sounds/{name}_{i}.ogg")) {
                add(f)?;
                i += 1;
            }
            if i == 1 {
                return Err(format!("data/sounds/{name}.ogg is missing"));
            }
        }
    }
    let n = takes.len();
    Ok(Sound { takes, plain, last: 0, next: vec![0; n], at: -1.0, along: 0.0, half: long / 2.0 })
}
