//! Plays the files in data/sounds. How loud and how varied they are is in data/sound.toml, and so is what the band
//! does: one piece of music in layers that always run together. What happens in the game brings them in and out on the
//! beat, and many rewards are notes that the band itself plays, in time and in the chord it's on.

use crate::files::Files;
use raylib::ffi;
use sim::Rng;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock, TryLockError};
use std::thread::JoinHandle;
use toml::Table;

mod show;

/// How many times each file can sound at once.
const VOICES: usize = 3;
const ONCE: [&str; 146] = [
    "shot", "whip", "snap", "caught", "throw", "swing", "reload", "hit", "sweet", "crit", "kill", "pop", "streak", "ram", "crash", "shell", "fuse", "rocket", "hurt", "step", "jump", "land", "kick", "slam", "bounce",
    "perfect", "landed", "late", "gate", "claw", "rush", "breath", "spit", "burst", "flare", "heart", "level", "known", "gone", "pulled", "won", "lost",
    "open", "door", "tooth", "paid", "poor", "grew", "bell", "bang", "curse", "blocked", "cleared", "fill", "wave", "drop",
    "deal", "hover", "note", "read", "flip", "flip_worn", "flip_fine", "flip_royal", "take_worn", "take_fine", "take_royal", "take_mask", "take_stitch", "take_part", "sack", "take_hook", "take_drink", "leave",
    "take_item", "take_relic", "take_single", "drum", "drum_all", "crow", "again", "shared", "kneel", "stub", "letter", "along",
    "ignite", "feed", "reel", "hiss", "fizzle", "singe", "ring", "snuffed", "comet", "dash", "offering", "wax",
    "heavy", "cock", "pull", "opened", "chamber", "shut", "bounced", "echoed", "marked", "inhale", "exhale", "twirl", "ready", "aces",
    "nought", "creak", "collapse", "rising", "drains", "splash", "back", "silence", "quake", "cork", "shoved", "buffer", "got_up", "borrowed", "small", "stroll", "passing", "small_down", "heave", "clang", "through",
    "spur_spin", "ninth_ready", "ninth_shot", "nose_ring", "bell_row", "bell_lost", "horn_shot", "slugs", "fist", "punch", "lift", "lifted", "smash",
];
const MORE: [&str; 4] = ["tick", "wind", "scrape", "dread"];
/// How each kind of enemy warns you, if that is on.
const CALLS: [&str; 12] = [
    "call_reveller", "call_latecomer", "call_fire_eater", "call_barrel", "call_huddle", "call_triplets", "call_big_head", "call_big_mouth", "call_gentleman", "call_godmother", "call_judge", "call_king",
];
/// The layers of the band, `band_pulse.ogg` and so on. The night and the rain are two more, they only have no beat.
const LAYERS: [&str; 13] = ["pulse", "street", "drums", "bass", "guitars", "heat", "flow", "near", "solo", "menu", "stall", "night", "rain"];
const NIGHT: usize = LAYERS.len() - 2;
/// The layers that every song has for itself. The menu and the stall sound the same in all of them.
const OWN: usize = 9;
const SOLO: usize = 8;
const RAIN: usize = LAYERS.len() - 1;

/// How long the little bell of a kill rings, in seconds.
const TING: f32 = 0.18;
/// How many of those bells can ever ring at once, whatever data/sound.toml says.
const TINGS: usize = 8;
/// The note the bell is made on: the D above the staff. The notes in data/sound.toml are counted from it.
const TING_HZ: f32 = 1174.66;

/// The little bell of a kill. It's made here, so there is no file for it: a small agogô, dry and soft, with the tick of
/// the stick. The bright one has the octave in it too and more of the high ring.
fn ting(bright: bool) -> Vec<[f32; 2]> {
    let mut rng = Rng::new(11);
    let n = (TING * RATE as f32) as usize;
    // How high, how loud, how fast it dies.
    let mut parts = vec![(1.0, 1.0, 24.0), (2.76, 0.16, 55.0), (5.4, 0.05, 90.0)];
    if bright {
        parts.extend([(2.0, 0.4, 30.0), (2.76, 0.14, 40.0), (5.4, 0.1, 60.0)]);
    }
    let mut before = 0.0;
    let mut all: Vec<f32> = (0..n)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let ring: f32 = parts.iter().map(|&(high, loud, fast)| (std::f32::consts::TAU * TING_HZ * high * t).sin() * loud * (-t * fast).exp()).sum();
            let noise = rng.range(-1.0, 1.0);
            let stick = (noise - before) * 0.12 * (-t * 900.0).exp();
            before = noise;
            // No click where it starts and stops.
            (ring + stick) * (t / 0.002).min(1.0) * ((TING - t) / 0.02).min(1.0)
        })
        .collect();
    let top = all.iter().fold(0.0f32, |a, x| a.max(x.abs()));
    let as_loud = if bright { 0.6 } else { 0.5 };
    all.iter_mut().for_each(|x| *x *= as_loud / top);
    all.into_iter().map(|x| [x; 2]).collect()
}

/// Which bells ring for the kills, and when.
#[derive(Default)]
struct Kills {
    /// How many bells rang one after another, and when somebody last died.
    row: usize,
    at: Option<f64>,
    /// When the ones that ring or still have to start did or will.
    starts: Vec<f64>,
}
impl Kills {
    /// Somebody died. Gives when its bell starts, how loud it is compared with one alone, and which of the notes it
    /// is. Nothing when there are enough of them already.
    fn add(&mut self, now: f64, forget: f64, gap: f64, most: usize, less: f32, notes: usize) -> Option<(f64, f32, usize)> {
        if self.at.is_none_or(|at| now - at >= forget || now < at) {
            self.row = 0;
            self.starts.clear();
        }
        self.at = Some(now);
        self.starts.retain(|s| s + TING as f64 > now);
        let start = self.starts.last().map_or(now, |s| now.max(s + gap));
        let ringing = self.starts.iter().filter(|s| **s + TING as f64 > start).count();
        // Also not one that would come so late that it isn't about this kill any more.
        if self.starts.iter().filter(|s| **s + TING as f64 > now).count() >= most.min(TINGS) || start - now > 0.15 {
            return None;
        }
        self.starts.push(start);
        let note = self.row.min(notes.saturating_sub(1));
        self.row += 1;
        Some((start, less.clamp(0.0, 1.0).powi(ringing as i32), note))
    }
}

/// A bell that waits for its turn.
struct Waiting {
    at: f64,
    bright: bool,
    volume: f32,
    pitch: f32,
    side: f32,
}

/// What of the song is in the sounds of a fight. Each is a switch in the menu, under Sound.
#[derive(Clone, Copy, Default)]
pub struct Ideas {
    /// Kills play the tune of the song, and the last one of a fight ends it.
    pub tune: bool,
    pub end: bool,
    /// A shot pushes only the guitars and the brass aside.
    pub room: bool,
    /// Every fifth kill the brass plays the chord of the bar.
    pub brass: bool,
    /// The bell of a kill follows the chords.
    pub key: bool,
    /// More takes of what you hear all the time.
    pub takes: bool,
    /// Every kind of enemy has its own warning.
    pub calls: bool,
    /// Kills in a row without a hit bring one more player, and a hit sends one home.
    pub lineup: bool,
    /// With the candle nearly out, only the bass and one voice play.
    pub tired: bool,
    /// A solo layer plays over the band while you burn your candle.
    pub solo: bool,
    /// A song with a calm set of layers plays it in a cleared street, the shop and while you choose.
    pub calm: bool,
    /// Each act has its own song instead of taking turns every few rooms.
    pub acts: bool,
}
impl Ideas {
    pub fn of(feel: &crate::feel::Feel) -> Ideas {
        let on = |id: &str| feel.get(id, "on") > 0.0;
        Ideas {
            tune: on("song_tune"),
            end: on("song_end"),
            room: on("song_room"),
            brass: on("song_brass"),
            key: on("song_key"),
            takes: on("more_takes"),
            calls: on("enemy_calls"),
            lineup: on("band_lineup"),
            tired: on("band_tired"),
            solo: on("band_solo"),
            calm: on("band_calm"),
            acts: on("band_acts"),
        }
    }
}

/// An instrument: a take every few keys, from the lowest one up. What is between them is bent a little.
struct Keys {
    takes: Vec<Arc<Vec<[f32; 2]>>>,
    /// In piano keys above D.
    low: f32,
    apart: f32,
    loud: f32,
}
impl Keys {
    /// The take that is closest to this key, and how much faster it has to be.
    fn at(&self, key: f32) -> (Arc<Vec<[f32; 2]>>, f32) {
        let i = (((key - self.low) / self.apart).round().max(0.0) as usize).min(self.takes.len() - 1);
        (self.takes[i].clone(), 2f32.powf((key - self.low - i as f32 * self.apart) / 12.0))
    }
}

/// The key closest to `want` that is one of these notes, in any octave. The lower one if two are as close.
fn nearest(notes: &[f32], want: f32) -> f32 {
    let near = |n: &f32| n + 12.0 * ((want - n - 0.1) / 12.0).round();
    notes.iter().map(near).min_by(|a, b| (a - want).abs().total_cmp(&(b - want).abs()).then(a.total_cmp(b))).unwrap_or(want)
}

struct Sound {
    /// How many of the takes there were from the start. The rest only plays when more of them are wanted.
    own: usize,
    /// Every take, with its voices.
    takes: Vec<Vec<ffi::Sound>>,
    /// The same as numbers, for films and for the band. Left and right.
    plain: Vec<Arc<Vec<[f32; 2]>>>,
    /// The take that played last, and the voice each take plays next.
    last: usize,
    next: Vec<usize>,
    /// When it last started.
    at: f64,
    /// How many came one after another, and when the last of them did.
    row: usize,
    row_at: f64,
    /// For an endless sound: how far it is, in halves, and how long a half is.
    along: f32,
    half: f32,
}

type Piece = Vec<[i16; 2]>;

/// Every layer of the band, as numbers. They are read once and never change. First come all layers with the first song,
/// and then for each other song only its own ones.
static BAND: OnceLock<Vec<Piece>> = OnceLock::new();

/// Something for the band to play as soon as the beat allows it.
struct Put {
    name: &'static str,
    take: Arc<Vec<[f32; 2]>>,
    loud: [f32; 2],
    pitch: f32,
    /// It starts on a sixteenth that this divides: 1 is the next one, 4 the next beat, 16 the next bar.
    grid: i64,
    /// Which note, from the lowest up, of the notes that go with each bar.
    note: Option<(usize, Arc<Vec<Vec<f32>>>)>,
    /// All layers change with it at once.
    turn: bool,
    /// The band is silent until it comes, and that takes at least this many beats.
    hold: f32,
    /// How many of the same name may wait. The rest is dropped.
    line: usize,
    /// Played on an instrument: the note it would like, and which ones go with each bar.
    sing: Option<(f32, Arc<Keys>, Arc<Vec<Vec<f32>>>)>,
    /// Together with others that were put there at the same moment. The sixteenth is worked out when the speakers see it.
    when: When,
    due: Option<i64>,
    /// Until this one comes the drums and the guitars step back, and the others a little.
    hush: bool,
}
impl Put {
    fn new(name: &'static str, take: Arc<Vec<[f32; 2]>>, loud: [f32; 2]) -> Put {
        Put { name, take, loud, pitch: 1.0, grid: 1, note: None, turn: false, hold: 0.0, line: 1, sing: None, when: When::Grid, due: None, hush: false }
    }
}
#[derive(Clone, Copy, PartialEq)]
enum When {
    /// By its `grid`, one of each name.
    Grid,
    /// So many sixteenths after the next one that the first number divides.
    After(i64, i64),
    /// So many sixteenths before a bar begins: the next one, or the one after it if that is too soon.
    Before(i64),
}
/// This many sixteenths at least until everybody lands together.
const BREATH: i64 = 4;
/// And this many before it they step back.
const HUSH: i64 = 8;
/// What the game put there and the speakers haven't seen yet.
static PUT: Mutex<Vec<Put>> = Mutex::new(vec![]);
/// What an example of the menu still had to play should be forgotten.
static WIPE: AtomicBool = AtomicBool::new(false);
/// The names of that.
const EXAMPLES: [&str; 6] = ["lead", "run", "land", "shout", "fill", "streak"];

/// A number that the game writes and the speakers read.
struct Dial(AtomicU32);
impl Dial {
    const fn new(bits: u32) -> Dial {
        Dial(AtomicU32::new(bits))
    }
    fn get(&self) -> f32 {
        f32::from_bits(self.0.load(Ordering::Relaxed))
    }
    fn set(&self, v: f32) {
        self.0.store(v.to_bits(), Ordering::Relaxed);
    }
}
const ONE: u32 = 0x3f80_0000;

/// What the game asks of the band. It gets there by itself, in time with the music.
struct Asked {
    /// How loud each layer should be, and all of them together.
    layers: [Dial; LAYERS.len()],
    all: Dial,
    /// How fast. It also gets lower, like a tape.
    speed: Dial,
    /// Everything above this many Hz is gone, and everything below that many.
    top: Dial,
    bottom: Dial,
    /// Which song. They change at the start of a bar, and a new one starts from its beginning.
    song: AtomicU32,
    /// Which bars of it, packed by `pages`. 0 is all of it, round and round.
    part: AtomicU32,
    /// How far it steps back for a moment, 0 to 1.
    dip: Dial,
    /// The same for the guitars and the brass alone.
    room: Dial,
    /// How hard it was knocked, 0 to 1: slower, lower and dull, like a hand on the record.
    knock: Dial,
    /// Samples in a beat, and the beats on which layers come and go.
    beat: Dial,
    come: Dial,
    go: Dial,
    /// Seconds the solo takes to fade when the burn ends.
    solo_tail: Dial,
    /// 1 while a calm set of layers should play. It only changes on a bar.
    calm: AtomicU32,
    /// How many beats there were, and which bar it is. The game reads them.
    beats: AtomicU32,
    bar: AtomicU32,
}
static ASKED: Asked = Asked {
    layers: [const { Dial::new(0) }; LAYERS.len()],
    all: Dial::new(0),
    speed: Dial::new(ONE),
    top: Dial::new(0x469c_4000), // 20000
    bottom: Dial::new(0x41a0_0000), // 20
    song: AtomicU32::new(0),
    part: AtomicU32::new(0),
    dip: Dial::new(0),
    room: Dial::new(0),
    knock: Dial::new(0),
    beat: Dial::new(0x4693_a800), // 18900: 140 beats a minute
    come: Dial::new(0x4000_0000), // 2
    go: Dial::new(0x4080_0000), // 4
    solo_tail: Dial::new(0x3eb3_3333), // 0.35
    calm: AtomicU32::new(0),
    beats: AtomicU32::new(0),
    bar: AtomicU32::new(0),
};

impl Asked {
    /// A copy for the band played into a film, so it doesn't take the dips that the game's own band gets.
    fn copy(&self) -> Asked {
        let bits = |d: &Dial| d.0.load(Ordering::Relaxed);
        Asked {
            layers: std::array::from_fn(|i| Dial::new(bits(&self.layers[i]))),
            all: Dial::new(bits(&self.all)),
            speed: Dial::new(bits(&self.speed)),
            top: Dial::new(bits(&self.top)),
            bottom: Dial::new(bits(&self.bottom)),
            song: AtomicU32::new(self.song.load(Ordering::Relaxed)),
            part: AtomicU32::new(self.part.load(Ordering::Relaxed)),
            dip: Dial::new(bits(&self.dip)),
            room: Dial::new(bits(&self.room)),
            knock: Dial::new(bits(&self.knock)),
            beat: Dial::new(bits(&self.beat)),
            come: Dial::new(bits(&self.come)),
            go: Dial::new(bits(&self.go)),
            solo_tail: Dial::new(bits(&self.solo_tail)),
            calm: AtomicU32::new(self.calm.load(Ordering::Relaxed)),
            beats: AtomicU32::new(0),
            bar: AtomicU32::new(0),
        }
    }
}

/// Lets low sounds through, or high ones. Simper's filter, which stays calm while it is being turned.
#[derive(Clone, Copy, Default)]
struct Sieve {
    a: f32,
    b: f32,
}
impl Sieve {
    /// Gives what is below and what is above. `g` says where that is.
    fn split(&mut self, x: f32, g: f32) -> (f32, f32) {
        let k = 1.25;
        let high = (x - self.a * (g + k) - self.b) / (1.0 + g * (g + k));
        let mid = self.a + g * high;
        let low = self.b + g * mid;
        (self.a, self.b) = (mid + g * high, low + g * mid);
        (low, high)
    }
}

/// Plays the band beside the game and not from it. When the window is hidden the game may only draw once a second, and
/// anything it has to feed would stop and start.
struct Player {
    /// How far into the piece, in samples. All layers are read from this one place, so they can't drift apart.
    at: f64,
    night: f64,
    /// The song, the one before it, how much of that one is still heard, and how far it was ahead.
    song: usize,
    left: usize,
    leaving: f32,
    ahead: f64,
    /// The part it's in, and that it was an end and is over.
    part: u32,
    done: bool,
    beat: i64,
    now: [f32; LAYERS.len()],
    /// Where each layer is going. This only changes on a beat.
    goal: [f32; LAYERS.len()],
    all: f32,
    speed: f32,
    top: f32,
    bottom: f32,
    dip: f32,
    pushed: f32,
    room: f32,
    roomy: f32,
    /// 0 while the drums wait for the last note of a fight.
    hush: f32,
    knock: f32,
    knocked: f32,
    /// 0 while it holds its breath.
    breath: f32,
    /// How loud the solo layer is now, and if it is still on.
    solo: f32,
    solo_on: bool,
    /// Whether the calm set of layers is playing now.
    calm: bool,
    sieves: [[Sieve; 2]; 2],
    /// Which sixteenth it is, what waits for one and since when, what sounds and how far it is, and when each name last started.
    step: i64,
    waiting: Vec<(Put, f64)>,
    voices: Vec<(Put, f64)>,
    begun: Vec<(&'static str, i64)>,
}
impl Player {
    const fn new() -> Player {
        Player {
            at: 0.0,
            night: 0.0,
            song: 0,
            left: 0,
            leaving: 0.0,
            ahead: 0.0,
            part: 0,
            done: false,
            beat: -1,
            now: [0.0; LAYERS.len()],
            goal: [0.0; LAYERS.len()],
            all: 0.0,
            speed: 1.0,
            top: 20000.0,
            bottom: 20.0,
            dip: 0.0,
            pushed: 0.0,
            room: 0.0,
            roomy: 0.0,
            hush: 1.0,
            knock: 0.0,
            knocked: 0.0,
            breath: 1.0,
            solo: 0.0,
            solo_on: false,
            calm: false,
            sieves: [[Sieve { a: 0.0, b: 0.0 }; 2]; 2],
            step: -1,
            waiting: vec![],
            voices: vec![],
            begun: vec![],
        }
    }

    /// Starts what may start on this sixteenth, one of each name. Gives whether all layers should change with it.
    fn start(&mut self, beat: f64) -> bool {
        let mut turn = false;
        let mut i = 0;
        while i < self.waiting.len() {
            let (p, since) = &self.waiting[i];
            let old = self.begun.iter().position(|b| b.0 == p.name);
            let ready = match p.due {
                Some(due) => self.step >= due,
                None => self.step % p.grid == 0 && self.at >= since + p.hold as f64 * beat && old.is_none_or(|o| self.begun[o].1 != self.step),
            };
            if !ready {
                i += 1;
                continue;
            }
            let (mut p, _) = self.waiting.remove(i);
            match old {
                Some(o) => self.begun[o].1 = self.step,
                None => self.begun.push((p.name, self.step)),
            }
            if let Some((n, bars)) = p.note.take()
                && !bars.is_empty()
            {
                p.pitch *= step_up(&bars[(self.step / 16) as usize % bars.len()], n);
            }
            if let Some((want, keys, bars)) = p.sing.take() {
                let bar = (self.step / 16) as usize;
                let key = if bars.is_empty() { want } else { nearest(&bars[bar % bars.len()], want) };
                let (take, faster) = keys.at(key);
                (p.take, p.pitch) = (take, p.pitch * faster);
            }
            turn |= p.turn;
            if self.voices.len() < 40 {
                self.voices.push((p, 0.0));
            }
        }
        turn
    }

    /// Something new from the game. What belongs together gets its sixteenth here, so that it stays together.
    fn take(&mut self, mut x: Put) {
        x.due = match x.when {
            When::Grid => None,
            When::After(grid, more) => Some((self.step.div_euclid(grid) + 1) * grid + more),
            When::Before(n) => {
                let left = 16 - self.step.rem_euclid(16);
                Some(self.step + left + if left < BREATH { 16 } else { 0 } - n)
            }
        };
        if x.due.is_some_and(|d| d <= self.step) {
            return;
        }
        if x.due.is_some() || self.waiting.iter().filter(|w| w.0.name == x.name).count() < x.line {
            self.waiting.push((x, self.at));
        }
    }

    /// At the start of every bar: which song and which part of it goes on. Gives how far to jump, in samples. It only
    /// ever goes forward, because everything that waits counts on that.
    fn turn_page(&mut self, band: &[Piece], song: usize, part: u32, bar: f64) -> f64 {
        let long = of_song(band, song, 0).or(band.first()).map_or(1, |b| b.len().max(1)) as f64;
        let (from, to, end) = open_pages(part);
        let here = (self.at.rem_euclid(long) / bar) as usize;
        let (other, new) = (song != self.song, part != self.part);
        if other || new {
            self.done = false;
        }
        self.part = part;
        let go = if other || new && end {
            true
        } else if from == to || self.done || (from..to).contains(&here) {
            false
        } else {
            // An end is only played once.
            self.done = end;
            !end
        };
        if !go {
            return 0.0;
        }
        let on = (from as f64 * bar - self.at).rem_euclid(long);
        // A little too far into the bar is not a whole round.
        let on = if long - on < bar * 0.5 { 0.0 } else { on };
        (self.left, self.song, self.leaving, self.ahead) = (self.song, song, 1.0, on);
        for w in &mut self.waiting {
            w.1 += on;
            if let Some(due) = &mut w.0.due {
                *due += (on / bar * 16.0).round() as i64;
            }
        }
        on
    }

    /// Adds the next piece of music. `rate` is how many samples a second the speakers take.
    fn add(&mut self, band: &[Piece], asked: &Asked, all: &mut [f32], rate: f32) {
        let per = |seconds: f32| 1.0 - (-1.0 / (seconds * rate)).exp();
        let (soon, slow, up, down) = (per(0.09), per(0.35), per(0.006), per(0.22));
        let (all_goal, speed_goal) = (asked.all.get(), asked.speed.get());
        let (top_goal, bottom_goal) = (asked.top.get(), asked.bottom.get());
        let beat = asked.beat.get().max(1000.0) as f64;
        let (come, go) = (asked.come.get().max(1.0) as i64, asked.go.get().max(1.0) as i64);
        let solo_want = asked.layers[SOLO].get();
        let want_calm = asked.calm.load(Ordering::Relaxed) != 0;
        let (solo_up, solo_down) = (per(0.01), per(asked.solo_tail.get().max(0.02)));
        if solo_want <= 0.0 {
            self.solo_on = false;
        }
        let step = RATE as f64 / rate as f64;
        self.dip = self.dip.max(f32::from_bits(asked.dip.0.swap(0, Ordering::Relaxed)));
        self.room = self.room.max(f32::from_bits(asked.room.0.swap(0, Ordering::Relaxed)));
        self.knock = self.knock.max(f32::from_bits(asked.knock.0.swap(0, Ordering::Relaxed)));
        // Somebody who is a few milliseconds late is still on time.
        if self.step >= 0 && self.at - self.step as f64 * beat / 4.0 < 0.022 * RATE as f64 && !self.waiting.is_empty() && self.start(beat) {
            self.goal = std::array::from_fn(|i| asked.layers[i].get());
        }
        let (mut low, mut high) = (0.0, 0.0);
        for (n, s) in all.chunks_exact_mut(2).enumerate() {
            let mut sixteenth = (self.at / beat * 4.0) as i64;
            let (mut turn, mut switch) = (false, false);
            let song = asked.song.load(Ordering::Relaxed) as usize;
            if sixteenth != self.step && sixteenth % 16 == 0 {
                let on = self.turn_page(band, song, asked.part.load(Ordering::Relaxed), beat * 4.0);
                if on != 0.0 {
                    self.at += on;
                    sixteenth = (self.at / beat * 4.0) as i64;
                }
            }
            if sixteenth != self.step {
                self.step = sixteenth;
                asked.bar.store((sixteenth / 16) as u32, Ordering::Relaxed);
                turn = self.start(beat);
                // The solo starts on the next eighth.
                if solo_want > 0.0 && !self.solo_on && sixteenth.rem_euclid(2) == 0 {
                    self.solo_on = true;
                }
                // The calm set of layers and the full song swap on the next bar.
                if want_calm != self.calm && sixteenth.rem_euclid(16) == 0 {
                    self.calm = want_calm;
                    switch = true;
                }
            }
            let b = sixteenth.div_euclid(4);
            let pending = want_calm != self.calm;
            if b != self.beat || turn || switch {
                if b != self.beat {
                    asked.beats.fetch_add(1, Ordering::Relaxed);
                }
                self.beat = b;
                let force = turn || switch;
                for (i, goal) in self.goal.iter_mut().enumerate() {
                    if i == SOLO {
                        continue;
                    }
                    let want = asked.layers[i].get();
                    // Louder sooner than quieter. And when something big falls on this beat, everything follows it at once.
                    if force || (!pending && b % if want > *goal { come } else { go } == 0) {
                        *goal = want;
                    }
                }
            }
            for i in [NIGHT, RAIN] {
                self.goal[i] = asked.layers[i].get();
            }
            self.all += (all_goal - self.all) * soon;
            self.speed += (speed_goal - self.speed) * slow;
            // The first moment of a step back is quick but not a click.
            self.dip -= self.dip * slow;
            self.pushed += (self.dip - self.pushed) * up;
            self.room -= self.room * soon;
            self.roomy += (self.room - self.roomy) * up;
            let hush = if self.waiting.iter().any(|w| w.0.hush && w.0.due.is_some_and(|d| d - self.step <= HUSH)) { 0.0 } else { 1.0 };
            self.hush += (hush - self.hush) * if hush > self.hush { up } else { soon };
            self.knock -= self.knock * slow;
            self.knocked += (self.knock - self.knocked) * up;
            let breath = if self.done || self.waiting.iter().any(|w| w.0.hold > 0.0) { 0.0 } else { 1.0 };
            self.breath += (breath - self.breath) * if breath > self.breath { up } else { soon };
            let solo_goal = if self.solo_on { solo_want } else { 0.0 };
            self.solo += (solo_goal - self.solo) * if solo_goal > self.solo { solo_up } else { solo_down };
            if n % 16 == 0 {
                self.top *= (top_goal / self.top).powf(1.0 - (1.0 - soon).powi(16));
                self.bottom *= (bottom_goal / self.bottom).powf(1.0 - (1.0 - slow).powi(16));
                let top = self.top.min(20000.0 * 0.02f32.powf(self.knocked));
                low = (std::f32::consts::PI * (top / rate).min(0.45)).tan();
                high = (std::f32::consts::PI * self.bottom / rate).tan();
            }
            let mut out = [0.0; 2];
            self.leaving -= self.leaving * up;
            for (i, piece) in band.iter().enumerate().take(LAYERS.len()) {
                if i == SOLO {
                    continue;
                }
                let (now, goal) = (&mut self.now[i], self.goal[i]);
                *now += (goal - *now) * if goal > *now { up } else { down };
                if *now < 0.0002 || i >= NIGHT {
                    continue;
                }
                let (piece, old) = (of_song(band, self.song, i).unwrap_or(piece), of_song(band, self.left, i).unwrap_or(piece));
                if piece.is_empty() {
                    continue;
                }
                let mut x = read(piece, self.at);
                if self.leaving > 0.001 && !old.is_empty() {
                    let o = read(old, self.at - self.ahead);
                    x = [0, 1].map(|k| x[k] + (o[k] - x[k]) * self.leaving);
                }
                let now = *now * step_back(i, self.roomy, self.hush);
                (out[0], out[1]) = (out[0] + x[0] * now, out[1] + x[1] * now);
            }
            if self.solo > 0.0002 && let Some(piece) = solo_of(band, self.song) {
                let x = read(piece, self.at);
                (out[0], out[1]) = (out[0] + x[0] * self.solo, out[1] + x[1] * self.solo);
            }
            for (k, x) in out.iter_mut().enumerate() {
                *x = self.sieves[k][0].split(*x, low).0;
                *x = self.sieves[k][1].split(*x, high).1;
            }
            let speed = (self.speed * (1.0 - 0.3 * self.knocked)) as f64;
            let mut notes = [0.0; 2];
            for (p, at) in &mut self.voices {
                let i = *at as usize;
                if let Some(b) = p.take.get(i + 1) {
                    let (a, u) = (p.take[i], (*at - i as f64) as f32);
                    for k in 0..2 {
                        notes[k] += (a[k] * (1.0 - u) + b[k] * u) * p.loud[k];
                    }
                }
                *at += step * speed * p.pitch as f64;
            }
            let mut around = [0.0; 2];
            for i in [NIGHT, RAIN] {
                if self.now[i] >= 0.0002 && band.get(i).is_some_and(|b| !b.is_empty()) {
                    let x = read(&band[i], self.night);
                    (around[0], around[1]) = (around[0] + x[0] * self.now[i], around[1] + x[1] * self.now[i]);
                }
            }
            for k in 0..2 {
                s[k] += out[k] * self.all * (1.0 - self.pushed) * self.breath + notes[k] + around[k];
            }
            self.at += step * speed;
            self.night += step;
        }
        self.voices.retain(|(p, at)| (*at as usize) + 1 < p.take.len());
    }
}

/// How loud a layer still is when a shot pushes at it, and when the drums wait for the last note.
fn step_back(layer: usize, room: f32, hush: f32) -> f32 {
    match LAYERS[layer] {
        "guitars" => (1.0 - room) * (0.1 + 0.9 * hush),
        "heat" => (1.0 - room * 0.6) * (0.5 + 0.5 * hush),
        "drums" | "bass" => 0.1 + 0.9 * hush,
        _ => 0.5 + 0.5 * hush,
    }
}

/// The nth note of a few that repeat in every octave, as how much faster to play something.
fn step_up(notes: &[f32], n: usize) -> f32 {
    if notes.is_empty() { 1.0 } else { 2f32.powf((notes[n % notes.len()] + 12.0 * (n / notes.len()) as f32) / 12.0) }
}

/// Bars of a song as one number: from, up to but without, and whether it's an end, which is played only once.
fn pages(from: usize, to: usize, end: bool) -> u32 {
    (from as u32) << 16 | (to as u32 & 0x7fff) | if end { 0x8000 } else { 0 }
}
fn open_pages(p: u32) -> (usize, usize, bool) {
    ((p >> 16) as usize, (p & 0x7fff) as usize, p & 0x8000 != 0)
}

/// A layer as this song has it, or nothing if it has none of its own.
fn of_song(band: &[Piece], song: usize, layer: usize) -> Option<&Piece> {
    if song == 0 || layer >= OWN {
        return None;
    }
    band.get(LAYERS.len() + (song - 1) * OWN + layer).filter(|p| !p.is_empty())
}

/// The solo layer of this song, also when it is the first one.
fn solo_of(band: &[Piece], song: usize) -> Option<&Piece> {
    (if song == 0 { band.get(SOLO) } else { of_song(band, song, SOLO) }).filter(|p| !p.is_empty())
}

/// A sample between samples. Pieces are circles: after the end comes the start.
fn read(piece: &Piece, at: f64) -> [f32; 2] {
    let n = piece.len();
    let i = at as usize;
    let u = (at - i as f64) as f32;
    let p = [(i + n - 1) % n, i % n, (i + 1) % n, (i + 2) % n].map(|i| piece[i].map(|x| x as f32 / 32768.0));
    [0, 1].map(|k| {
        let [a, b, c, d] = p.map(|x| x[k]);
        b + 0.5 * u * (c - a + u * (2.0 * a - 5.0 * b + 4.0 * c - d + u * (3.0 * (b - c) + d - a)))
    })
}

/// Only the speakers use it while the game runs.
static PLAYER: Mutex<Player> = Mutex::new(Player::new());
/// Samples per second of the speakers.
static SPEAKERS: AtomicU32 = AtomicU32::new(48000);

#[derive(Clone, Copy)]
struct Mixed {
    loud: f32,
    vary: f32,
    rest: f32,
    /// How many notes it climbs when it comes again and again, and after how many seconds it starts over.
    climb: f32,
    forget: f32,
    /// This many wait in line instead of being swallowed when they come at once.
    line: f32,
    /// It's in tune with the band, so it goes along when the band gets slower and lower.
    tuned: bool,
    /// How far the band steps back for it, and how hard it knocks the band.
    dip: f32,
    knock: f32,
    /// How far only the guitars and the brass step back for it, instead of `dip`, if that is on.
    room: f32,
    /// The band plays it, on a sixteenth that this divides. 0 is at once.
    grid: i64,
    /// It's one of the notes of the bar, and this many of them follow each other.
    chord: bool,
    run: usize,
    /// What it does to the heat of the fight and to your flow.
    heat: f32,
    flow: f32,
    /// All layers change with it, and before it the band is silent for this many beats.
    turn: bool,
    hold: f32,
}

/// What the band should know, every frame.
#[derive(Clone, Copy)]
pub struct Scene {
    /// A name from data/sound.toml, like `menu` or `stall`. What each layer does then is written there.
    pub mood: &'static str,
    /// How many rooms of this run you have been in. With "Each act has its own song" off the songs take turns.
    pub room: usize,
    /// Which act of the night.
    pub act: usize,
    /// Kills in a row without a hit, less the hits. Each one brings a player into the band, each hit sends one home.
    pub clean: u32,
    /// How far the song may go: `small`, `middle`, `big`, `boss` or `end`. Nothing if it doesn't matter.
    pub part: &'static str,
    /// How many are after you, and how many of them are close. Somebody at arm's length is 1.
    pub people: usize,
    pub near: f32,
    /// How fast you are, in metres a second.
    pub speed: f32,
    /// 1, and down to 0 when the candle is nearly out.
    pub life: f32,
    /// There is something to read or to choose, so the band goes behind a door.
    pub under: bool,
    pub volume: f32,
    pub night: f32,
    /// How much rain falls, and how much of a storm it is: 1 is one, -1 is a dry night.
    pub rain: f32,
    pub storm: f32,
    /// How drunk the band is: -1 too slow, 1 too fast.
    pub drunk: f32,
    /// You burn your candle: they play faster.
    pub burning: bool,
}

pub struct Sounds {
    list: BTreeMap<&'static str, Sound>,
    table: Table,
    rng: Rng,
    /// For everything, for the band, and for all the rest.
    pub volume: f32,
    pub music: f32,
    pub effects: f32,
    set: f32,
    /// How hot the fight is, and how well you move, 0 to 1.
    pub heat: f32,
    pub flow: f32,
    speed: f32,
    /// The bell of a kill, plain and bright, and its voices when there is something to play on.
    tings: [Arc<Vec<[f32; 2]>>; 2],
    ting_voices: [Vec<ffi::Sound>; 2],
    ting_next: usize,
    kills: Kills,
    pub ideas: Ideas,
    /// The instruments of [keys] in data/sound.toml.
    keys: BTreeMap<String, Arc<Keys>>,
    waiting: Vec<Waiting>,
    /// What the menu plays when you turn something on.
    show: Option<show::Show>,
    /// When the last bell was given to the speakers.
    rang: f64,
    /// The notes that go with each bar of what is playing, and for which part of the table that was worked out.
    bars: Arc<Vec<Vec<f32>>>,
    bars_of: (&'static str, usize, bool),
    /// The three notes of the chord of each bar, and which song it is.
    chords: Arc<Vec<Vec<f32>>>,
    /// How many players of the song are there, and the kills without a hit that was counted from.
    here: (usize, u32),
    song: usize,
    /// The names of the songs in data/sound.toml, in the order they were read.
    songs: Vec<String>,
    /// Who goes on playing after a fight, and what it was a moment ago.
    rest: Option<usize>,
    rested: usize,
    mood: &'static str,
    reading: Option<JoinHandle<Result<(), String>>>,
    /// Slow motion also sounds slow.
    pub slow: f32,
    /// While filming, sounds go in here instead, at this many seconds.
    pub film: Option<Vec<[f32; 2]>>,
    /// The band played into a film, and how far it has walked.
    film_band: Option<Player>,
    film_time: f64,
    film_done: usize,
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
    let rate = SPEAKERS.load(Ordering::Relaxed) as f32;
    if let Some(band) = BAND.get()
        && let Some(mut p) = match PLAYER.try_lock() {
            Ok(p) => Some(p),
            Err(TryLockError::Poisoned(p)) => Some(p.into_inner()),
            Err(TryLockError::WouldBlock) => None,
        }
    {
        // When the game is just writing something down, it's read the next time.
        if let Ok(mut put) = PUT.try_lock() {
            if WIPE.swap(false, Ordering::Relaxed) {
                put.retain(|x| !EXAMPLES.contains(&x.name));
                p.waiting.retain(|w| !EXAMPLES.contains(&w.0.name));
            }
            for x in put.drain(..) {
                p.take(x);
            }
        }
        p.add(band, &ASKED, all, rate);
    }
    let mut down = f32::from_bits(DOWN.load(Ordering::Relaxed));
    for s in all.chunks_exact_mut(2) {
        calm(s, &mut down);
    }
    DOWN.store(down.to_bits(), Ordering::Relaxed);
}

impl Sounds {
    pub fn new(on: bool, files: &Files, raw: &Table) -> Sounds {
        let mut s = Sounds {
            list: BTreeMap::new(),
            table: Table::new(),
            rng: Rng::new(5),
            volume: 0.6,
            music: 1.0,
            effects: 1.0,
            set: -1.0,
            heat: 0.0,
            flow: 0.0,
            speed: 1.0,
            tings: [Arc::new(ting(false)), Arc::new(ting(true))],
            ting_voices: [vec![], vec![]],
            ting_next: 0,
            kills: Kills::default(),
            ideas: Ideas::default(),
            keys: BTreeMap::new(),
            waiting: vec![],
            show: None,
            rang: -1.0,
            bars: Arc::default(),
            bars_of: ("", 0, false),
            chords: Arc::default(),
            here: (0, 0),
            song: 0,
            songs: vec![],
            rest: None,
            rested: usize::MAX,
            mood: "",
            reading: None,
            slow: 1.0,
            film: None,
            film_band: None,
            film_time: 0.0,
            film_done: 0,
            at: 0.0,
            fault: None,
        };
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
            ffi::AttachAudioMixedProcessor(Some(limit));
        }
        for name in ONCE.into_iter().chain(MORE).chain(CALLS) {
            match load(files, name) {
                Ok(x) => {
                    s.list.insert(name, x);
                }
                Err(e) => s.fault = Some(e),
            }
        }
        s.read_keys(files);
        for (take, voices) in s.tings.iter().zip(&mut s.ting_voices) {
            let w = ffi::Wave { frameCount: take.len() as u32, sampleRate: RATE, sampleSize: 32, channels: 2, data: take.as_ptr() as *mut _ };
            // It takes a copy, so the numbers stay ours.
            unsafe {
                let first = ffi::LoadSoundFromWave(w);
                voices.push(first);
                voices.extend((1..TINGS).map(|_| ffi::LoadSoundAlias(first)));
            }
        }
        // raylib turns every sound into what the speakers take, so any of them says what that is.
        if let Some(x) = s.list.values().next() {
            SPEAKERS.store(x.takes[0][0].stream.sampleRate.max(8000), Ordering::Relaxed);
        }
        // Reading minutes of music takes a while, so it happens on the side and the band starts when it's ready.
        let mut open = |name: String| {
            files.read(&format!("sounds/{name}.ogg")).unwrap_or_else(|e| {
                s.fault = Some(e);
                vec![]
            })
        };
        // Without a list there's one song, and its files have no name in them.
        s.songs = s.table.get("band").and_then(|b| b.get("songs")?.as_array()).map(|l| l.iter().filter_map(|v| Some(v.as_str()?.to_string())).collect()).unwrap_or_default();
        if s.songs.is_empty() {
            s.songs.push(String::new());
        }
        let solo = s.table.get("band").and_then(|b| b.get("solo")?.get("use")?.as_str()).unwrap_or("").to_string();
        let names = files_of(&s.songs, &solo);
        let layers: Vec<_> = names.iter().map(|n| open(n.clone())).collect();
        s.reading = Some(std::thread::spawn(move || {
            let each: Vec<_> = layers.into_iter().map(|f| std::thread::spawn(move || piece(&f))).collect();
            let layers: Vec<_> = each.into_iter().map(|t| t.join().ok().flatten()).collect();
            let bad = names.into_iter().zip(&layers).find(|x| x.1.is_none()).map(|x| x.0);
            let _ = BAND.set(layers.into_iter().map(Option::unwrap_or_default).collect());
            bad.map_or(Ok(()), |n| Err(format!("The band's file \"{n}\" in data/sounds can't be read")))
        }));
        s
    }

    /// The instruments in [keys]: NAME_1.ogg is the lowest note.
    fn read_keys(&mut self, files: &Files) {
        for (name, t) in self.table.get("keys").and_then(|k| k.as_table()).cloned().unwrap_or_default() {
            let get = |key: &str, or: f32| t.get(key).and_then(number).unwrap_or(or);
            let mut takes = vec![];
            while let Some(w) = files.read(&format!("sounds/{name}_{}.ogg", takes.len() + 1)).ok().and_then(|f| wave(&f)) {
                takes.push(Arc::new(plain(w)));
            }
            if takes.is_empty() {
                self.fault = Some(format!("data/sounds/{name}_1.ogg is missing"));
                continue;
            }
            self.keys.insert(name, Arc::new(Keys { takes, low: get("low", 0.0), apart: get("apart", 3.0).max(0.1), loud: get("loud", 1.0) }));
        }
    }

    pub fn reload(&mut self, raw: &Table) {
        self.table = raw.get("sound").and_then(|v| v.as_table()).cloned().unwrap_or_default();
        self.bars_of = ("", 0, false);
        if self.table.get("band").and_then(|b| b.get("calm")).is_none() {
            self.fault = Some("data/sound.toml has no [band.calm], so there's no music".into());
        }
    }

    /// A number from data/sound.toml.
    pub fn get(&self, name: &str, key: &str, or: f32) -> f32 {
        let from = |n: &str| self.table.get(n)?.get(key).and_then(number);
        from(name).or(from("usual")).unwrap_or(or)
    }
    fn mixed(&self, name: &str) -> Mixed {
        let get = |key: &str| self.get(name, key, 0.0);
        Mixed {
            loud: self.get(name, "loud", 1.0),
            vary: get("vary"),
            rest: get("rest"),
            climb: get("climb"),
            forget: get("forget"),
            line: get("line"),
            tuned: get("tuned") > 0.0,
            dip: get("dip"),
            room: get("room"),
            knock: get("knock"),
            grid: get("grid") as i64,
            chord: get("chord") > 0.0,
            run: (get("run") as usize).max(1),
            heat: get("heat"),
            flow: get("flow"),
            turn: get("turn") > 0.0,
            hold: get("hold"),
        }
    }
    fn time(&self) -> f64 {
        if self.film.is_some() { self.at as f64 } else { unsafe { ffi::GetTime() } }
    }
    /// How many of these came in a row. Too long ago is none.
    pub fn row(&self, name: &str) -> usize {
        let forget = self.get(name, "forget", 0.0) as f64;
        self.list.get(name).filter(|s| (self.time() - s.row_at).abs() < forget).map_or(0, |s| s.row + 1)
    }

    /// It starts from the lowest note again.
    pub fn forget(&mut self, name: &str) {
        if let Some(s) = self.list.get_mut(name) {
            s.row_at = -100.0;
        }
    }

    pub fn play(&mut self, name: &'static str, volume: f32, pitch: f32) {
        self.play_from(name, volume, pitch, 0.0);
    }

    /// `side` is where it comes from: -1 left, 1 right.
    pub fn play_from(&mut self, name: &'static str, volume: f32, pitch: f32, side: f32) {
        let m = self.mixed(name);
        let now = self.time();
        let (filming, silent) = (self.film.is_some(), self.music <= 0.0);
        // Without music there is no beat to wait for.
        let by_band = m.grid > 0 && !filming && !silent && BAND.get().is_some();
        let Some(s) = self.list.get_mut(name) else { return };
        // In a film the ones that wait in line are put behind each other right away.
        let mut start = now;
        if (!by_band || m.line == 0.0) && (now - s.at).abs() < m.rest as f64 || filming && s.at > now && s.at < now + 1.0 {
            start = s.at + m.rest as f64;
            if !filming || start - now > (m.line * m.rest) as f64 {
                return;
            }
        }
        s.at = start;
        let mut note = None;
        if m.climb > 0.0 {
            s.row = if (now - s.row_at).abs() < m.forget as f64 { s.row + 1 } else { 0 };
            s.row_at = now;
            // At the top it plays around the last notes, because one note again and again gets on your nerves.
            let (n, most) = (s.row, m.climb as usize);
            note = Some(if n <= most { n } else { most - [2, 1, 0][(n - most - 1) % 3].min(most) });
        } else if m.chord {
            note = Some(0);
        }
        // Never the same take twice in a row.
        let n = if self.ideas.takes { s.takes.len() } else { s.own };
        if n < 2 {
            s.last = 0;
        } else if self.show.is_some() && n > s.own {
            // In the menu you hear the new ones, one after the other.
            s.last = if s.last >= s.own && s.last + 1 < n { s.last + 1 } else { s.own };
        } else {
            s.last = (s.last + 1 + self.rng.next_u32() as usize % (n - 1)) % n;
        }
        let pitch = pitch * self.slow.powf(0.6) * (1.0 + self.rng.range(-m.vary, m.vary));
        if !filming {
            self.heat = (self.heat + m.heat * volume).clamp(0.0, 1.0);
            self.flow = (self.flow + m.flow * volume).clamp(0.0, 1.0);
            let (dip, room) = if self.ideas.room && m.room > 0.0 { (0.0, m.room) } else { (m.dip, 0.0) };
            for (dial, x) in [(&ASKED.dip, dip), (&ASKED.room, room), (&ASKED.knock, m.knock)] {
                // Not less for something far away: it's the quiet ones that need the room.
                if volume > 0.0 && x > dial.get() {
                    dial.set(x.min(0.9));
                }
            }
        }
        if m.hold > 0.0 && !filming {
            self.drop(m.hold);
        }
        let Some(s) = self.list.get_mut(name) else { return };
        if by_band {
            let side = side.clamp(-0.8, 0.8);
            let loud = [1.0 - side.max(0.0), 1.0 + side.min(0.0)].map(|k| k * volume * m.loud * self.effects * MIDDLE);
            let mut put = PUT.lock().unwrap_or_else(|e| e.into_inner());
            for i in 0..m.run {
                put.push(Put { pitch, grid: m.grid, note: note.map(|n| (n + i, self.bars.clone())), turn: m.turn, line: m.line as usize + m.run, ..Put::new(name, s.plain[s.last].clone(), loud) });
            }
            return;
        }
        let chord = self.bars.first().filter(|_| !filming).cloned().unwrap_or_else(|| self.scale());
        let pitch = note.map_or(pitch, |n| pitch * step_up(&chord, n)) * if m.tuned && !filming { self.speed } else { 1.0 };
        let Some(s) = self.list.get_mut(name) else { return };
        let voice = s.takes[s.last][s.next[s.last] % VOICES];
        s.next[s.last] += 1;
        if let Some(film) = &mut self.film {
            let from = (start.max(0.0) * RATE as f64) as usize;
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
            ffi::SetSoundVolume(voice, (volume * m.loud * self.effects).clamp(0.0, 2.0));
            ffi::SetSoundPitch(voice, pitch.clamp(0.3, 6.0));
            ffi::SetSoundPan(voice, side.clamp(-0.8, 0.8));
            ffi::PlaySound(voice);
        }
    }

    /// Somebody died: a little bell on top of the thud, a note higher for each one that follows soon. `bright` is for
    /// a special one. All about it is under [ting] in data/sound.toml.
    pub fn kill(&mut self, volume: f32, bright: bool, side: f32) {
        let m = self.mixed("ting");
        let volume = volume * m.loud;
        if volume <= 0.0 {
            return;
        }
        let notes = self.table.get("ting").and_then(|t| numbers(t.get("notes")?)).filter(|n| !n.is_empty()).unwrap_or_else(|| vec![0.0]);
        let now = self.time();
        let (most, less) = (self.get("ting", "most", 3.0) as usize, self.get("ting", "less", 0.65));
        let Some((at, quieter, n)) = self.kills.add(now, m.forget as f64, m.rest as f64, most, less, notes.len()) else { return };
        let in_tune = if self.film.is_some() { 1.0 } else { self.speed };
        // In the chord the band is on, or always the same notes.
        let chord = self.bars.get(ASKED.bar.load(Ordering::Relaxed) as usize % self.bars.len().max(1)).filter(|c| !c.is_empty() && self.ideas.key && self.by_band());
        let pitch = chord.map_or(2f32.powf(notes[n] / 12.0), |c| step_up(c, n)) * self.slow.powf(0.6) * in_tune * (1.0 + self.rng.range(-m.vary, m.vary));
        let bell = Waiting { at, bright, volume: volume * quieter, pitch, side: side.clamp(-0.8, 0.8) };
        if let Some(film) = &mut self.film {
            let take = &self.tings[bright as usize];
            let from = (at.max(0.0) * RATE as f64) as usize;
            let long = (take.len() as f32 / pitch) as usize;
            let loud = [1.0 - bell.side.max(0.0), 1.0 + bell.side.min(0.0)].map(|k| k * bell.volume);
            film.resize(film.len().max(from + long), [0.0; 2]);
            for (i, out) in film[from..from + long].iter_mut().enumerate() {
                let x = i as f32 * pitch;
                let (a, u) = (x as usize, x.fract());
                let Some(b) = take.get(a + 1) else { break };
                for k in 0..2 {
                    out[k] += (take[a][k] * (1.0 - u) + b[k] * u) * loud[k];
                }
            }
            return;
        }
        self.waiting.push(bell);
        self.ring();
    }

    /// The band plays, and not into a film.
    fn by_band(&self) -> bool {
        self.film.is_none() && self.music > 0.0 && BAND.get().is_some()
    }
    /// Something about the song that is on, like its `tune`, as keys above D.
    fn line(&self, key: &str) -> Option<Vec<f32>> {
        numbers(self.table.get("band")?.get("song")?.get(self.songs.get(self.song)?)?.get(key)?).filter(|l| !l.is_empty())
    }
    /// The instrument that leads this song, short (`lead`) or long (`held`).
    fn leads(&self, how: &str) -> Option<Arc<Keys>> {
        self.keys.get(&format!("{how}_{}", self.songs.get(self.song)?)).cloned()
    }
    fn note(&self, name: &'static str, keys: &Arc<Keys>, want: f32, bars: &Arc<Vec<Vec<f32>>>, loud: f32, side: f32) -> Put {
        let loud = [1.0 - side.max(0.0), 1.0 + side.min(0.0)].map(|k| k * loud * keys.loud * self.effects * MIDDLE);
        Put { sing: Some((want, keys.clone(), bars.clone())), ..Put::new(name, keys.takes[0].clone(), loud) }
    }

    /// A kill plays the next note of the song's tune, on the next sixteenth. False if that's off or can't be.
    pub fn sing(&mut self, volume: f32, side: f32) -> bool {
        if !self.ideas.tune || !self.by_band() {
            return false;
        }
        let (Some(tune), Some(lead)) = (self.line("tune"), self.leads("lead")) else { return false };
        let (m, now) = (self.mixed("pop"), self.time());
        let Some(s) = self.list.get_mut("pop") else { return false };
        // It counts together with [pop], because the rewards for many in a row do too.
        s.row = if (now - s.row_at).abs() < m.forget as f64 { s.row + 1 } else { 0 };
        (s.row_at, s.last) = (now, (s.last + 1) % s.own);
        let (row, voice) = (s.row, s.takes[s.last][s.next[s.last] % VOICES]);
        let knock = (now - s.at).abs() >= m.rest as f64;
        if knock {
            s.at = now;
            s.next[s.last] += 1;
            // The crack of it is there at once, so that you feel which kill it was.
            unsafe {
                ffi::SetSoundVolume(voice, (volume * m.loud * 0.45 * self.effects).clamp(0.0, 2.0));
                ffi::SetSoundPitch(voice, self.slow.powf(0.6));
                ffi::SetSoundPan(voice, side.clamp(-0.8, 0.8));
                ffi::PlaySound(voice);
            }
        }
        let put = Put { line: m.line as usize, ..self.note("lead", &lead, tune[row % tune.len()], &self.bars, volume, side.clamp(-0.8, 0.8)) };
        PUT.lock().unwrap_or_else(|e| e.into_inner()).push(put);
        true
    }

    /// The Bell Cord rings the next note of the song's tune, on the next sixteenth. False if the band isn't playing.
    pub fn bell_note(&mut self, note: usize, volume: f32) -> bool {
        if !self.by_band() {
            return false;
        }
        let (Some(tune), Some(lead)) = (self.line("tune"), self.leads("lead")) else { return false };
        let m = self.mixed("bell_row");
        let want = tune[note % tune.len()];
        let put = Put { line: m.line.max(1.0) as usize, ..self.note("bell_row", &lead, want, &self.bars, volume, 0.0) };
        PUT.lock().unwrap_or_else(|e| e.into_inner()).push(put);
        true
    }

    /// Every fifth in a row: the brass shouts the chord of the bar, twice. False if that's off or can't be.
    pub fn shout(&mut self) -> bool {
        let Some(brass) = self.keys.get("brass").cloned().filter(|_| self.ideas.brass && self.by_band()) else { return false };
        let m = self.mixed("streak");
        self.heat = (self.heat + m.heat).clamp(0.0, 1.0);
        ASKED.dip.set(ASKED.dip.get().max(m.dip));
        let both = [0, 3].into_iter().flat_map(|after| [-12.0, -5.0, 0.0, 4.0, 7.0].into_iter().enumerate().map(move |x| (after, x)));
        let puts: Vec<Put> = both.map(|(after, (i, want))| Put { when: When::After(2, after), ..self.note("shout", &brass, want, &self.chords, 1.0, [-0.4, 0.3, -0.2, 0.4, 0.0][i]) }).collect();
        PUT.lock().unwrap_or_else(|e| e.into_inner()).extend(puts);
        true
    }

    /// The last one of a room: the band steps back, the lead runs up, and all land together on the bar. False if that's
    /// off or can't be.
    pub fn ending(&mut self) -> bool {
        if !self.ideas.end || !self.by_band() {
            return false;
        }
        let (Some(run), Some(lead), Some(held), Some(chord)) = (self.line("run"), self.leads("lead"), self.leads("held"), self.keys.get("chord").cloned()) else { return false };
        self.heat = (self.heat + self.mixed("cleared").heat).clamp(0.0, 1.0);
        let mut puts: Vec<Put> = run.iter().rev().enumerate().map(|(i, n)| Put { when: When::Before(i as i64 + 1), ..self.note("run", &lead, *n, &self.bars, 0.7, 0.0) }).collect();
        let land = |p: Put| Put { when: When::Before(0), ..p };
        for (i, want) in [-12.0, -5.0, 0.0, 4.0, 7.0, 12.0].into_iter().enumerate() {
            puts.push(land(self.note("land", &chord, want, &self.chords, 1.0, [0.0, 0.3, -0.3, 0.45, -0.45, 0.1][i])));
        }
        // All layers change with this one: the drums are gone and somebody else goes on.
        puts.push(Put { turn: true, hush: true, ..land(self.note("land", &held, 12.0, &self.chords, 1.0, 0.0)) });
        if let Some(s) = self.list.get("fill") {
            puts.push(land(Put::new("land", s.plain[0].clone(), [self.mixed("fill").loud * self.effects * MIDDLE; 2])));
        }
        PUT.lock().unwrap_or_else(|e| e.into_inner()).extend(puts);
        true
    }

    /// This kind of enemy is about to hit. At once, because you have to do something about it.
    pub fn call(&mut self, kind: &str, volume: f32, side: f32) {
        if let Some(name) = CALLS.into_iter().find(|c| c[5..] == *kind).filter(|_| self.ideas.calls) {
            self.play_from(name, volume, 1.0, side);
        }
    }

    /// Plays the next bell if its time has come. Never two at once, also not after a slow frame.
    fn ring(&mut self) {
        if self.waiting.is_empty() {
            return;
        }
        let now = self.time();
        // One that is very late says nothing any more.
        self.waiting.retain(|w| now - w.at < 0.2);
        if self.waiting.first().is_none_or(|w| w.at > now) || now - self.rang < self.get("ting", "rest", 0.045) as f64 {
            return;
        }
        let w = self.waiting.remove(0);
        self.rang = now;
        let voices = &self.ting_voices[w.bright as usize];
        if voices.is_empty() {
            return;
        }
        let voice = voices[self.ting_next % voices.len()];
        self.ting_next += 1;
        unsafe {
            ffi::SetSoundVolume(voice, (w.volume * self.effects).clamp(0.0, 2.0));
            ffi::SetSoundPitch(voice, w.pitch.clamp(0.3, 6.0));
            ffi::SetSoundPan(voice, w.side);
            ffi::PlaySound(voice);
        }
    }

    /// The band holds its breath for this many beats, and then comes down with everything on the next bar.
    fn drop(&mut self, beats: f32) {
        let m = self.mixed("drop");
        let Some(s) = self.list.get("drop").filter(|_| self.music > 0.0 && BAND.get().is_some()) else { return };
        let put = Put { grid: 16, turn: true, hold: beats, ..Put::new("drop", s.plain[0].clone(), [m.loud * self.music * MIDDLE; 2]) };
        PUT.lock().unwrap_or_else(|e| e.into_inner()).push(put);
    }

    /// The notes that climbing sounds use when no chord is known.
    fn scale(&self) -> Vec<f32> {
        self.table.get("band").and_then(|b| numbers(b.get("scale")?)).unwrap_or_default()
    }

    /// Call every frame for a sound that never stops. The file swells and fades, and two of them half a turn apart
    /// always add up to the same loudness.
    pub fn hum(&mut self, name: &'static str, volume: f32, pitch: f32, dt: f32) {
        let loud = self.mixed(name).loud * self.effects;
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

    /// Call every frame: what the band should follow. What it makes of it is under [band] in data/sound.toml.
    pub fn band(&mut self, scene: &Scene, dt: f32) {
        // When a fight is over the drums stop and somebody goes on alone, never the same as the last time.
        let rests = self.table.get("band").and_then(|b| b.get("rest")?.as_array()).map_or(0, |r| r.len());
        if scene.mood != self.mood {
            if matches!(self.mood, "fight" | "ash") && scene.mood == "calm" && rests > 0 {
                let mut n = self.rng.next_u32() as usize % rests;
                if n == self.rested {
                    n = (n + 1) % rests;
                }
                (self.rest, self.rested) = (Some(n), n);
            } else if !matches!(scene.mood, "calm" | "photo" | "menu") {
                self.rest = None;
            }
            self.mood = scene.mood;
        }
        let scene = &self.staged(scene);
        let get = |key: &str, or: f32| self.get("band", key, or);
        // Nothing cools down while you read cards.
        let (mut heat, mut flow) = (self.heat, self.flow);
        if !scene.under {
            heat -= get("heat_cools", 0.06) * dt;
            flow -= get("flow_cools", 0.15) * dt;
        }
        if matches!(scene.mood, "fight" | "boss") {
            heat = heat.max((scene.people as f32 * get("heat_people", 0.03) + scene.near * get("heat_near", 0.05)).min(get("heat_most", 0.6)));
        }
        let (from, full) = (get("flow_from", 14.0), get("flow_full", 34.0));
        flow = flow.max(((scene.speed - from) / (full - from).max(0.1)).clamp(0.0, 1.0) * get("flow_speed", 0.5));
        let (heat, flow) = (heat.clamp(0.0, 1.0), flow.clamp(0.0, 1.0));
        let gone = 1.0 - scene.life.clamp(0.0, 1.0);
        let near = scene.near;

        let table = self.table.get("band").and_then(|b| b.as_table());
        let mood = table.and_then(|b| b.get(scene.mood)?.as_table());
        let rest = self.rest.filter(|_| scene.mood == "calm").and_then(|n| table?.get("rest")?.as_array()?.get(n)?.as_table());
        // Each act has its own song, or with that off they take turns, a few rooms each.
        let song = if self.ideas.acts && let Some(acts) = table.and_then(|b| b.get("acts")).and_then(|a| a.as_array()) {
            let name = acts.get(scene.act).or_else(|| acts.last()).and_then(|v| v.as_str());
            name.and_then(|n| self.songs.iter().position(|s| s == n)).unwrap_or_else(|| scene.act % self.songs.len().max(1))
        } else {
            scene.room / get("song_rooms", 2.0).max(1.0) as usize % self.songs.len().max(1)
        };
        let song_name = self.songs.get(song).map(String::as_str).unwrap_or("");
        let song_def = table.and_then(|b| b.get("song")).and_then(|s| s.get(song_name)).and_then(|v| v.as_table());
        ASKED.song.store(song as u32, Ordering::Relaxed);
        let bars = self.songs.get(song).and_then(|n| numbers(table?.get("song")?.get(n)?.get(scene.part)?)).filter(|b| b.len() == 2);
        ASKED.part.store(bars.map_or(0, |b| pages(b[0] as usize, b[1] as usize, scene.part == "end")), Ordering::Relaxed);
        // In the first rooms not everybody is there yet.
        let few = table.filter(|_| self.show.as_ref().is_none_or(|s| !s.band)).and_then(|b| b.get("few")?.get(scene.part)?.as_table());
        // A song with a calm set plays it in a cleared street, the shop and while you choose cards.
        let calm_here = matches!(scene.mood, "calm" | "stall") || scene.under;
        let calm_set = song_def.and_then(|s| s.get("calm")).and_then(|v| v.as_table());
        let use_calm = self.ideas.calm && calm_here && calm_set.is_some();
        ASKED.calm.store(use_calm as u32, Ordering::Relaxed);
        let source = if use_calm { calm_set } else { rest.or(mood) };
        // The players of the song, in the order kills in a row without a hit bring them in.
        let players: Vec<&str> = song_def.and_then(|s| s.get("players")).and_then(|p| p.as_array()).map(|l| l.iter().filter_map(|v| v.as_str()).collect()).unwrap_or_default();
        let fights = scene.mood == "fight" && !use_calm;
        let lineup = self.ideas.lineup && matches!(scene.mood, "fight" | "ash") && !use_calm && !players.is_empty();
        // Everybody who is there after a long row can still be sent home by the next hit.
        let first = (get("players_start", 1.0).max(0.0) as usize).min(players.len());
        let (was, kills) = self.here;
        let count = match scene.clean {
            0 => first,
            n if n >= kills => (was + (n - kills) as usize).clamp(first, players.len()),
            n => was.saturating_sub((kills - n) as usize).clamp(first, players.len()),
        };
        let (loud_players, least) = (get("players_loud", 1.0), get("players_least", 0.6));
        for (i, name) in LAYERS.iter().enumerate().filter(|l| l.0 < NIGHT && *l.1 != "solo") {
            let loud = source.and_then(|l| l.get(*name)).map_or(0.0, |v| layer_at(Some(v), heat, flow, near, gone));
            // A storm wakes the band up, and on a dry night it plays less.
            let more = table.and_then(|b| b.get(if scene.storm > 0.0 { "storm" } else { "dry" })?.get(*name)).and_then(number).unwrap_or(0.0);
            let storm = if fights { more * scene.storm.abs() } else { 0.0 };
            let loud = if lineup && let Some(k) = players.iter().position(|p| *p == *name) {
                // The songs still grow towards the boss, but you have to hear everybody who comes.
                let grown = few.and_then(|f| number(f.get(*name)?)).unwrap_or(1.0).max(least);
                if k < count { loud_players * grown + storm } else { 0.0 }
            } else {
                loud * if fights && !lineup { few.and_then(|f| number(f.get(*name)?)).unwrap_or(1.0) } else { 1.0 } + storm
            };
            // With the candle nearly out, only the bass and one voice are left, as much as the red quarter has gone.
            let loud = if self.ideas.tired && !use_calm && matches!(scene.mood, "fight" | "ash" | "boss") {
                let quiet = table.and_then(|b| b.get("tired")).and_then(|t| t.get(*name)).map_or(0.0, |v| layer_at(Some(v), heat, flow, near, gone));
                loud * (1.0 - gone) + quiet * gone
            } else {
                loud
            };
            ASKED.layers[i].set(loud.max(0.0));
        }
        // While you burn your candle the solo joins on the next eighth, and fades with a short tail afterwards.
        let solo = table.and_then(|b| b.get("solo"));
        let solo_loud = solo.and_then(|s| s.get("loud")).and_then(number).unwrap_or(0.9);
        let solo_tail = solo.and_then(|s| s.get("tail")).and_then(number).unwrap_or(0.35);
        // As long as another layer stands in for it, it only fills up what that one isn't playing yet.
        let there = solo.and_then(|s| s.get("use")).and_then(|u| u.as_str()).and_then(|u| LAYERS.iter().position(|l| *l == u)).map_or(0.0, |i| ASKED.layers[i].get());
        ASKED.layers[SOLO].set(if self.ideas.solo && scene.burning { (solo_loud - there).max(0.0) } else { 0.0 });
        ASKED.solo_tail.set(solo_tail);
        let crowd = (scene.people as f32 / get("crowd", 24.0)).min(1.0);
        let all = get("loud", 1.0) * (1.0 + get("crowd_louder", 0.0) * crowd) * (1.0 - (1.0 - get("tired_loud", 0.7)) * gone);
        ASKED.all.set(all * scene.volume * self.music * MIDDLE * if scene.under { get("under_loud", 0.7) } else { 1.0 });
        ASKED.layers[RAIN].set(scene.rain.max(0.0).powf(0.8) * scene.night.min(1.0) * self.get("rain", "loud", 1.0) * self.effects * MIDDLE);
        // The crickets don't like it.
        ASKED.layers[NIGHT].set(scene.night * (1.0 - 0.75 * scene.storm.max(0.0)) * self.get("night", "loud", 1.0) * self.effects * MIDDLE);
        let open = if scene.under { get("under_top", 500.0) } else { 20000.0 };
        ASKED.top.set(open.min(20000.0 * (get("tired_top", 2500.0) / 20000.0).powf(gone)).max(50.0));
        ASKED.bottom.set(20.0 * (get("tired_bottom", 300.0) / 20.0).max(1.0).powf(gone));
        let speed = ((1.0 - (1.0 - get("tired_speed", 0.84)) * gone) * (1.0 + 0.05 * scene.drunk) * if scene.burning { get("burn_speed", 1.09) } else { 1.0 }).clamp(0.3, 2.0);
        ASKED.speed.set(speed);
        ASKED.beat.set(RATE as f32 * 60.0 / get("beats", 140.0).max(20.0));
        ASKED.come.set(get("come", 1.0));
        ASKED.go.set(get("go", 4.0));
        if self.bars_of != (scene.mood, song, use_calm) {
            // Which notes fit is written once for each chord, and which chord each bar has for each piece.
            let own = self.songs.get(song).and_then(|n| table?.get("song")?.get(n)?.get("plan"));
            let plan_mood = if use_calm { None } else { mood };
            let plan = plan_mood.and_then(|m| m.get("plan")).or(own).or(table.and_then(|b| b.get("plan"))).and_then(|p| p.as_str()).unwrap_or("");
            let notes = |c: &str| table.and_then(|b| numbers(b.get("chords")?.get(c)?)).unwrap_or_else(|| self.scale());
            let three = |c: &str| table.and_then(|b| numbers(b.get("triads")?.get(c)?)).unwrap_or_else(|| notes(c));
            let (bars, chords) = (plan.split_whitespace().map(notes).collect(), plan.split_whitespace().map(three).collect());
            (self.bars, self.chords) = (Arc::new(bars), Arc::new(chords));
            self.bars_of = (scene.mood, song, use_calm);
        }
        (self.speed, self.heat, self.flow, self.song) = (speed, heat, flow, song);
        self.here = (count, scene.clean);
        // Into a film the band goes as numbers, step for step with the game's own time.
        if self.film.is_some() {
            self.film_time += dt as f64;
            let want = (self.film_time * RATE as f64).round() as usize;
            let n = want.saturating_sub(self.film_done);
            if n > 0 && let Some(band) = BAND.get() {
                let asked = ASKED.copy();
                let mut tmp = vec![0.0f32; n * 2];
                let p = self.film_band.get_or_insert_with(Player::new);
                p.add(band, &asked, &mut tmp, RATE as f32);
                let film = self.film.as_mut().unwrap();
                if film.len() < self.film_done + n {
                    film.resize(self.film_done + n, [0.0; 2]);
                }
                for i in 0..n {
                    film[self.film_done + i][0] += tmp[i * 2];
                    film[self.film_done + i][1] += tmp[i * 2 + 1];
                }
                self.film_done += n;
            }
        }
    }

    /// Waits until the band's files are read.
    pub fn wait(&mut self) {
        if let Some(r) = self.reading.take() {
            match r.join().unwrap_or(Ok(())) {
                Ok(()) => {}
                Err(e) => self.fault = Some(e),
            }
        }
    }

    /// How many beats the band has played, or nothing if you can't hear it.
    pub fn beats(&self) -> Option<u32> {
        (self.music > 0.0 && self.volume > 0.0 && ASKED.all.get() > 0.0 && BAND.get().is_some_and(|b| !b[0].is_empty())).then(|| ASKED.beats.load(Ordering::Relaxed))
    }

    /// Everything that was heard in the film, calmed down like the game's own sound.
    pub fn end_film(&mut self) -> Vec<[f32; 2]> {
        self.film_band = None;
        self.film_time = 0.0;
        self.film_done = 0;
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
        self.go_on();
        self.ring();
        if self.reading.as_ref().is_some_and(|r| r.is_finished())
            && let Some(Err(e)) = self.reading.take().map(|r| r.join().unwrap_or(Ok(())))
        {
            self.fault = Some(e);
        }
        if self.set != self.volume {
            self.set = self.volume;
            unsafe { ffi::SetMasterVolume(self.volume) };
        }
    }
}

/// raylib plays everything in the middle at 0.7, and the mix was made for that.
const MIDDLE: f32 = std::f32::consts::FRAC_1_SQRT_2;

/// The files of the band: everything with the first song in it, and then what each other song has for itself.
/// `solo` is the layer the solo plays until a song has a recording of its own, or nothing.
fn files_of(songs: &[String], solo: &str) -> Vec<String> {
    let name = |song: &str, i: usize| {
        let layer = if i == SOLO && !solo.is_empty() { solo } else { LAYERS[i] };
        match LAYERS[i] {
            n if i >= NIGHT => n.to_string(),
            _ if i >= OWN || song.is_empty() => format!("band_{layer}"),
            _ => format!("band_{song}_{layer}"),
        }
    };
    let first = songs.first().map_or("", |s| s);
    (0..LAYERS.len()).map(|i| name(first, i)).chain(songs.iter().skip(1).flat_map(|s| (0..OWN).map(move |i| name(s, i)))).collect()
}

/// One layer of a mood: a number, or a table that grows with heat, flow, near or how tired the candle is.
fn layer_at(v: Option<&toml::Value>, heat: f32, flow: f32, near: f32, gone: f32) -> f32 {
    let Some(v) = v else { return 0.0 };
    match v.as_table() {
        None => number(v).unwrap_or(0.0),
        // Louder with something: nothing at `from`, all of it at `full`.
        Some(t) => {
            let get = |key: &str, or: f32| t.get(key).and_then(number).unwrap_or(or);
            let x = match t.get("by").and_then(|b| b.as_str()) {
                Some("heat") => heat,
                Some("flow") => flow,
                Some("near") => near,
                Some("tired") => gone,
                _ => 1.0,
            };
            let (from, full) = (get("from", 0.0), get("full", 1.0));
            get("loud", 1.0) * ((x - from) / (full - from).max(0.001)).clamp(0.0, 1.0)
        }
    }
}

fn number(v: &toml::Value) -> Option<f32> {
    v.as_float().or(v.as_integer().map(|i| i as f64)).map(|v| v as f32)
}
fn numbers(v: &toml::Value) -> Option<Vec<f32>> {
    v.as_array()?.iter().map(number).collect()
}

fn wave(file: &[u8]) -> Option<ffi::Wave> {
    let w = unsafe { ffi::LoadWaveFromMemory(c".ogg".as_ptr(), file.as_ptr(), file.len() as i32) };
    (w.frameCount > 0).then_some(w)
}
/// As numbers, left and right.
fn plain(mut w: ffi::Wave) -> Vec<[f32; 2]> {
    unsafe {
        ffi::WaveFormat(&mut w, RATE as i32, 32, 2);
        let v = std::slice::from_raw_parts(w.data as *const [f32; 2], w.frameCount as usize).to_vec();
        ffi::UnloadWave(w);
        v
    }
}

/// Smaller numbers for music, because it's minutes long.
fn piece(file: &[u8]) -> Option<Piece> {
    if file.is_empty() {
        // It's missing, and that was already said.
        return Some(vec![]);
    }
    let mut w = wave(file)?;
    unsafe {
        ffi::WaveFormat(&mut w, RATE as i32, 16, 2);
        let v = std::slice::from_raw_parts(w.data as *const [i16; 2], w.frameCount as usize).to_vec();
        ffi::UnloadWave(w);
        Some(v)
    }
}

/// NAME.ogg, or NAME_1.ogg, NAME_2.ogg and so on.
fn load(files: &Files, name: &str) -> Result<Sound, String> {
    let (mut takes, mut plains) = (vec![], vec![]);
    let mut long = 1.0;
    let mut add = |file: Vec<u8>| unsafe {
        let Some(w) = wave(&file) else { return Err(format!("data/sounds/{name}: one of its files can't be read")) };
        long = w.frameCount as f32 / w.sampleRate as f32;
        let s = ffi::LoadSoundFromWave(w);
        plains.push(Arc::new(plain(w)));
        let mut voices = vec![s];
        voices.extend((1..VOICES).map(|_| ffi::LoadSoundAlias(s)));
        takes.push(voices);
        Ok(())
    };
    let own = match files.read(&format!("sounds/{name}.ogg")) {
        Ok(f) => {
            add(f)?;
            1
        }
        Err(_) => {
            let mut i = 1;
            while let Ok(f) = files.read(&format!("sounds/{name}_{i}.ogg")) {
                add(f)?;
                i += 1;
            }
            if i == 1 {
                return Err(format!("data/sounds/{name}.ogg is missing"));
            }
            i - 1
        }
    };
    // More of them, for whoever wants them.
    let mut i = 1;
    while let Ok(f) = files.read(&format!("sounds/{name}_more_{i}.ogg")) {
        add(f)?;
        i += 1;
    }
    let n = takes.len();
    Ok(Sound { own, takes, plain: plains, last: 0, next: vec![0; n], at: -1.0, row: 0, row_at: -100.0, along: 0.0, half: long / 2.0 })
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The band's plan is kept in one place, so tests that ask it take turns.
    static ASKED_LOCK: Mutex<()> = Mutex::new(());

    /// Two layers that count their own samples, one of them half as long as the other.
    fn counting() -> Vec<Piece> {
        let count = |n: usize| (0..n).map(|i| [(i % 1000) as i16 * 8, 0]).collect::<Piece>();
        let mut layers = vec![vec![]; LAYERS.len()];
        (layers[0], layers[1]) = (count(8000), count(4000));
        layers
    }
    fn put(name: &'static str, grid: i64) -> Put {
        Put { grid, line: 9, ..Put::new(name, Arc::new(vec![[0.1; 2]; 100_000]), [1.0; 2]) }
    }
    fn asked(first: f32, second: f32) -> Asked {
        let a = Asked {
            layers: [const { Dial::new(0) }; LAYERS.len()],
            all: Dial::new(ONE),
            speed: Dial::new(ONE),
            top: Dial::new(20000f32.to_bits()),
            bottom: Dial::new(20f32.to_bits()),
            dip: Dial::new(0),
            room: Dial::new(0),
            knock: Dial::new(0),
            beat: Dial::new(1000f32.to_bits()),
            come: Dial::new(2f32.to_bits()),
            go: Dial::new(4f32.to_bits()),
            solo_tail: Dial::new(0.05f32.to_bits()),
            calm: AtomicU32::new(0),
            song: AtomicU32::new(0),
            part: AtomicU32::new(0),
            beats: AtomicU32::new(0),
            bar: AtomicU32::new(0),
        };
        a.layers[0].set(first);
        a.layers[1].set(second);
        a
    }
    /// Plays this many samples in uneven pieces, like speakers ask for them.
    fn run(p: &mut Player, band: &[Piece], asked: &Asked, n: usize) {
        let mut left = n;
        for size in [64, 441, 1000, 7, 512].into_iter().cycle() {
            let mut out = vec![0.0; size.min(left) * 2];
            p.add(band, asked, &mut out, RATE as f32);
            left -= size.min(left);
            if left == 0 {
                break;
            }
        }
    }

    #[test]
    fn layers_come_on_the_beat_and_go_on_the_bar() {
        let (band, a) = (counting(), asked(1.0, 0.0));
        let mut p = Player::new();
        run(&mut p, &band, &a, 2500);
        a.layers[1].set(1.0);
        run(&mut p, &band, &a, 1400);
        assert_eq!(p.goal[1], 0.0, "it came before the second beat");
        run(&mut p, &band, &a, 200);
        assert_eq!(p.goal[1], 1.0);
        a.layers[0].set(0.0);
        run(&mut p, &band, &a, 3800);
        assert_eq!(p.goal[0], 1.0, "it left before the bar was over");
        run(&mut p, &band, &a, 200);
        assert_eq!(p.goal[0], 0.0);
        // Speed changes move all of them together, because there is only one place in the piece.
        assert!((p.at - 8100.0).abs() < 0.01, "{}", p.at);
    }

    #[test]
    fn another_song_starts_from_its_beginning_on_the_next_bar() {
        let (mut band, a) = (counting(), asked(1.0, 0.0));
        band.extend((0..OWN).map(|i| if i == 0 { vec![[-8000, 0]; 8000] } else { vec![] }));
        let mut p = Player::new();
        // A bar is 4000 samples here.
        run(&mut p, &band, &a, 4500);
        a.song.store(1, Ordering::Relaxed);
        run(&mut p, &band, &a, 3400);
        assert_eq!(p.song, 0, "it didn't wait for the bar");
        run(&mut p, &band, &a, 200);
        assert_eq!(p.song, 1);
        assert!((p.at - 8100.0).abs() < 2.0, "it's at {}", p.at);
        run(&mut p, &band, &a, 3000);
        a.song.store(0, Ordering::Relaxed);
        run(&mut p, &band, &a, 1000);
        // It was only half way through, so it went on to the next beginning.
        assert_eq!((p.song, p.at as i64 / 1000), (0, 16));
        run(&mut p, &band, &a, 2000);
        assert!(p.leaving < 0.01, "the old song is still there");
        assert_eq!(of_song(&band, 1, 0).unwrap()[0], [-8000, 0]);
        assert!(of_song(&band, 1, 1).is_none() && of_song(&band, 0, 0).is_none() && of_song(&band, 1, OWN).is_none());
    }

    #[test]
    fn a_part_goes_round_and_an_end_is_played_once() {
        // Four bars of 4000 samples.
        let mut band = counting();
        band[0] = vec![[1000, 1000]; 16000];
        let a = asked(1.0, 0.0);
        let mut p = Player::new();
        let bar = |p: &Player| (p.at / 4000.0) as usize % 4;
        a.part.store(pages(1, 3, false), Ordering::Relaxed);
        let mut heard = vec![];
        for _ in 0..6 {
            run(&mut p, &band, &a, 2000);
            heard.push(bar(&p));
            run(&mut p, &band, &a, 2000);
        }
        assert_eq!(heard, [1, 2, 1, 2, 1, 2]);
        // It gets bigger without a jump, and the end comes on the next bar.
        a.part.store(pages(1, 4, false), Ordering::Relaxed);
        run(&mut p, &band, &a, 2000);
        assert_eq!(bar(&p), 3);
        a.part.store(pages(2, 4, true), Ordering::Relaxed);
        run(&mut p, &band, &a, 4000);
        assert_eq!((bar(&p), p.done), (2, false));
        run(&mut p, &band, &a, 40000);
        assert!(p.done && p.breath < 0.01, "it didn't stop");
        run(&mut p, &band, &a, 20000);
        assert!(p.done, "it began again");
        a.part.store(pages(0, 2, false), Ordering::Relaxed);
        run(&mut p, &band, &a, 6000);
        assert!(!p.done && p.breath > 0.9 && bar(&p) < 2);
    }

    #[test]
    fn every_song_has_its_files_and_a_chord_for_every_bar() {
        let t: Table = std::fs::read_to_string(data().join("sound.toml")).unwrap().parse().unwrap();
        let band = &t["band"];
        let songs: Vec<String> = band["songs"].as_array().unwrap().iter().map(|s| s.as_str().unwrap().to_string()).collect();
        let solo = band.get("solo").and_then(|s| s.get("use")).and_then(|s| s.as_str()).unwrap_or("");
        for f in files_of(&songs, solo) {
            assert!(data().join(format!("sounds/{f}.ogg")).exists(), "{f}.ogg is missing");
        }
        for s in &songs {
            let plan: Vec<&str> = band["song"][s.as_str()]["plan"].as_str().unwrap().split_whitespace().collect();
            let file = piece(&std::fs::read(data().join(format!("sounds/band_{s}_pulse.ogg"))).unwrap()).unwrap();
            assert_eq!(plan.len() * 16 * 4725, file.len(), "{s}: a chord for every bar");
            for part in ["small", "middle", "big", "boss", "end"] {
                let b = numbers(&band["song"][s.as_str()][part]).unwrap();
                assert!(b[0] < b[1] && b[1] as usize <= plan.len(), "{s}: {part}");
            }
            for c in plan {
                assert!(band["chords"].get(c).is_some(), "{s}: no notes for {c}");
            }
        }
    }

    #[test]
    fn after_a_fight_the_drums_stop_and_somebody_goes_on() {
        let _lock = ASKED_LOCK.lock().unwrap();
        let mut s = filming(&[]);
        let t: Table = std::fs::read_to_string(data().join("sound.toml")).unwrap().parse().unwrap();
        s.table = t;
        s.songs = vec!["stomp".into(), "chase".into()];
        let at = |mood| Scene { mood, room: 0, act: 0, clean: 0, part: "", people: 0, near: 0.0, speed: 0.0, life: 1.0, under: false, volume: 1.0, night: 1.0, rain: 0.0, storm: 0.0, drunk: 0.0, burning: false };
        let mut last = None;
        for _ in 0..20 {
            s.heat = 1.0;
            s.band(&at("fight"), 0.016);
            assert_eq!(s.rest, None);
            s.heat = 1.0;
            s.band(&at("calm"), 0.016);
            assert!(s.rest.is_some() && s.rest != last, "twice the same");
            last = s.rest;
        }
        s.band(&at("stall"), 0.016);
        s.band(&at("calm"), 0.016);
        assert_eq!(s.rest, None);
    }

    #[test]
    fn kills_without_a_hit_bring_one_more_player_each() {
        let _lock = ASKED_LOCK.lock().unwrap();
        let mut s = filming(&[]);
        let t: Table = std::fs::read_to_string(data().join("sound.toml")).unwrap().parse().unwrap();
        s.table = t;
        s.songs = vec!["stomp".into(), "chase".into()];
        s.ideas = Ideas { lineup: true, ..Default::default() };
        let at = |clean| Scene { mood: "fight", room: 0, act: 0, clean, part: "", people: 0, near: 0.0, speed: 0.0, life: 1.0, under: false, volume: 1.0, night: 1.0, rain: 0.0, storm: 0.0, drunk: 0.0, burning: false };
        let layer = |name: &str| ASKED.layers[LAYERS.iter().position(|l| *l == name).unwrap()].get();
        let order = ["bass", "drums", "guitars", "heat"];
        for clean in 0..=order.len() {
            s.band(&at(clean as u32), 0.016);
            for (i, name) in order.iter().enumerate() {
                assert_eq!(layer(name) > 0.0, i < 2 + clean, "clean {clean}: {name} is {}", layer(name));
            }
        }
        // After a long row a hit still sends one home, and the next one another. The drums and the bass stay.
        for clean in 5..30 {
            s.band(&at(clean), 0.016);
        }
        for (clean, there) in [(29, 4), (28, 3), (27, 2), (26, 2), (27, 3)] {
            s.band(&at(clean), 0.016);
            assert_eq!(order.iter().filter(|n| layer(n) > 0.0).count(), there, "after the hit at {clean}");
        }
        s.band(&at(99), 0.016);
        assert!(layer("bass") > 0.5 && layer("heat") > 0.5, "the first and the last are clear");
        // Turned off, the band follows the heat again and has everybody there even with no kills.
        s.ideas.lineup = false;
        s.heat = 1.0;
        s.band(&at(0), 0.016);
        for name in order {
            assert!(layer(name) > 0.0, "off: {name}");
        }
    }

    #[test]
    fn with_the_candle_nearly_out_only_the_bass_and_a_voice_play() {
        let _lock = ASKED_LOCK.lock().unwrap();
        let mut s = filming(&[]);
        let t: Table = std::fs::read_to_string(data().join("sound.toml")).unwrap().parse().unwrap();
        s.table = t;
        s.songs = vec!["stomp".into(), "chase".into()];
        s.ideas = Ideas { lineup: true, tired: true, ..Default::default() };
        let at = |life| Scene { mood: "fight", room: 0, act: 0, clean: 99, part: "", people: 0, near: 0.0, speed: 0.0, life, under: false, volume: 1.0, night: 1.0, rain: 0.0, storm: 0.0, drunk: 0.0, burning: false };
        let layer = |name: &str| ASKED.layers[LAYERS.iter().position(|l| *l == name).unwrap()].get();
        s.band(&at(1.0), 0.016);
        assert!(layer("drums") > 0.0 && layer("guitars") > 0.0 && layer("heat") > 0.0);
        s.band(&at(0.0), 0.016);
        for (name, on) in LAYERS[..NIGHT].iter().map(|n| (*n, *n == "bass" || *n == "pulse")) {
            assert_eq!(layer(name) > 0.0, on, "{name} is {}", layer(name));
        }
        assert!(layer("bass") > 0.5);
        // Turned off, the rest of the band is still there.
        s.ideas.tired = false;
        s.band(&at(0.0), 0.016);
        assert!(layer("drums") > 0.0 && layer("guitars") > 0.0 && layer("heat") > 0.0);
    }

    #[test]
    fn the_solo_starts_on_the_next_eighth_and_fades_with_a_tail() {
        let mut band = vec![vec![]; LAYERS.len()];
        band[SOLO] = (0..8000).map(|_| [10000, 0]).collect();
        let a = asked(0.0, 0.0);
        let mut p = Player::new();
        // Halfway through an eighth, with no solo asked for yet.
        run(&mut p, &band, &a, 2600);
        assert_eq!(p.step % 2, 0);
        assert!(p.solo == 0.0 && !p.solo_on);
        a.layers[SOLO].set(1.0);
        run(&mut p, &band, &a, 350);
        assert_eq!(p.step % 2, 1, "still in that eighth");
        assert!(p.solo == 0.0 && !p.solo_on, "it didn't wait for the next eighth");
        run(&mut p, &band, &a, 100);
        assert!(p.solo_on && p.solo > 0.0, "it didn't start on the next eighth");
        run(&mut p, &band, &a, 500);
        let on = p.solo;
        assert!(on > 0.5, "the solo is {}", on);
        // It ends with a fade, not a cut.
        a.layers[SOLO].set(0.0);
        run(&mut p, &band, &a, 10);
        assert!(p.solo > 0.0 && p.solo < on, "it cut to {}", p.solo);
        run(&mut p, &band, &a, 7000);
        assert!(p.solo < on * 0.05, "the tail is too long: {}", p.solo);
        // A short solo that ends before the next eighth never starts.
        let a = asked(0.0, 0.0);
        let mut p = Player::new();
        run(&mut p, &band, &a, 2600);
        a.layers[SOLO].set(1.0);
        run(&mut p, &band, &a, 100);
        a.layers[SOLO].set(0.0);
        run(&mut p, &band, &a, 500);
        assert!(!p.solo_on && p.solo == 0.0);
        // The solo is a piece of the song, also for the first song.
        assert!(solo_of(&band, 0).is_some());
        let (mut many, a) = (vec![vec![]; LAYERS.len()], asked(1.0, 0.0));
        many[0] = vec![[1000, 0]; 8000];
        many[SOLO] = vec![[9000, 0]; 8000];
        a.layers[SOLO].set(1.0);
        let mut out = vec![0.0; 1000 * 2];
        Player::new().add(&many, &a, &mut out, RATE as f32);
        assert!(out.iter().any(|x| x.abs() > 0.0));
    }

    #[test]
    fn a_song_with_a_calm_set_waits_for_the_bar_to_go_back() {
        let (band, a) = (counting(), asked(1.0, 0.0));
        let mut p = Player::new();
        run(&mut p, &band, &a, 2600);
        assert_eq!(p.step, 10);
        a.calm.store(1, Ordering::Relaxed);
        a.layers[0].set(0.0);
        a.layers[1].set(1.0);
        run(&mut p, &band, &a, 1000);
        assert_eq!(p.step, 14);
        assert_eq!((p.goal[0], p.goal[1]), (1.0, 0.0), "it changed before the bar");
        run(&mut p, &band, &a, 500);
        assert_eq!(p.step % 16, 0);
        assert_eq!((p.goal[0], p.goal[1]), (0.0, 1.0), "it didn't change on the bar");
        assert!(p.calm);
        // And back to the full song on the bar after people come.
        a.calm.store(0, Ordering::Relaxed);
        a.layers[0].set(1.0);
        a.layers[1].set(0.0);
        run(&mut p, &band, &a, 2000);
        assert_eq!((p.goal[0], p.goal[1]), (0.0, 1.0), "it left the calm set before the bar");
        run(&mut p, &band, &a, 2100);
        assert!(!p.calm);
        assert_eq!((p.goal[0], p.goal[1]), (1.0, 0.0));
    }

    #[test]
    fn a_song_with_a_calm_set_plays_it_in_the_quiet_places() {
        let _lock = ASKED_LOCK.lock().unwrap();
        let mut s = filming(&[]);
        let mut t: Table = std::fs::read_to_string(data().join("sound.toml")).unwrap().parse().unwrap();
        s.songs = vec!["stomp".into(), "chase".into()];
        s.ideas = Ideas { calm: true, ..Default::default() };
        let at = |mood, under| Scene { mood, room: 0, act: 0, clean: 99, part: "", people: 0, near: 0.0, speed: 0.0, life: 1.0, under, volume: 1.0, night: 1.0, rain: 0.0, storm: 0.0, drunk: 0.0, burning: false };
        let layer = |name: &str| ASKED.layers[LAYERS.iter().position(|l| *l == name).unwrap()].get();
        // Until a song has a calm set, nothing changes.
        s.table = t.clone();
        s.band(&at("calm", false), 0.016);
        assert_eq!(ASKED.calm.load(Ordering::Relaxed), 0);
        // With one, it plays in a cleared street, the shop and while you choose cards.
        let mut calm = Table::new();
        calm.insert("pulse".into(), toml::Value::Float(0.9));
        calm.insert("bass".into(), toml::Value::Float(0.7));
        t["band"]["song"]["stomp"].as_table_mut().unwrap().insert("calm".into(), toml::Value::Table(calm));
        s.table = t;
        for (mood, under) in [("calm", false), ("stall", false), ("fight", true)] {
            s.band(&at(mood, under), 0.016);
            assert_eq!(ASKED.calm.load(Ordering::Relaxed), 1, "{mood} {under}");
            assert!(layer("pulse") > 0.0 && layer("bass") > 0.0 && layer("drums") == 0.0 && layer("heat") == 0.0, "{mood} {under}");
        }
        // When people come the full song is asked for again, and the player's bar is what changes it.
        s.band(&at("fight", false), 0.016);
        assert_eq!(ASKED.calm.load(Ordering::Relaxed), 0);
        assert!(layer("drums") > 0.0);
        // Turned off, the calm set is not used.
        s.ideas.calm = false;
        s.band(&at("calm", false), 0.016);
        assert_eq!(ASKED.calm.load(Ordering::Relaxed), 0);
        assert!(layer("pulse") > 0.0);
    }

    #[test]
    fn each_act_has_its_own_song() {
        let _lock = ASKED_LOCK.lock().unwrap();
        let t: Table = std::fs::read_to_string(data().join("sound.toml")).unwrap().parse().unwrap();
        let run: Table = std::fs::read_to_string(data().join("run.toml")).unwrap().parse().unwrap();
        let acts = t["band"]["acts"].as_array().unwrap();
        assert_eq!(acts.len(), run["act"].as_array().unwrap().len(), "one song for each act");
        assert_eq!(acts.iter().map(|v| v.as_str().unwrap()).collect::<Vec<_>>(), ["stomp", "stomp", "chase"]);
        let mut s = filming(&[]);
        s.songs = vec!["stomp".into(), "chase".into()];
        s.table = t;
        s.ideas = Ideas { acts: true, ..Default::default() };
        let at = |act, room| Scene { mood: "fight", room, act, clean: 99, part: "", people: 0, near: 0.0, speed: 0.0, life: 1.0, under: false, volume: 1.0, night: 1.0, rain: 0.0, storm: 0.0, drunk: 0.0, burning: false };
        for (act, room, song) in [(0, 0, 0), (0, 5, 0), (1, 1, 0), (1, 9, 0), (2, 2, 1), (2, 11, 1)] {
            s.band(&at(act, room), 0.016);
            assert_eq!(ASKED.song.load(Ordering::Relaxed) as usize, song, "act {act} room {room}");
        }
        // Turned off, the songs take turns every two rooms again.
        s.ideas.acts = false;
        s.band(&at(2, 2), 0.016);
        assert_eq!(ASKED.song.load(Ordering::Relaxed), 1);
        s.band(&at(2, 0), 0.016);
        assert_eq!(ASKED.song.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn burning_asks_for_the_solo_layer() {
        let _lock = ASKED_LOCK.lock().unwrap();
        let mut s = filming(&[]);
        let t: Table = std::fs::read_to_string(data().join("sound.toml")).unwrap().parse().unwrap();
        s.table = t;
        s.songs = vec!["stomp".into(), "chase".into()];
        s.ideas = Ideas { solo: true, ..Default::default() };
        let at = |burning| Scene { mood: "fight", room: 0, act: 0, clean: 0, part: "", people: 0, near: 0.0, speed: 0.0, life: 1.0, under: false, volume: 1.0, night: 1.0, rain: 0.0, storm: 0.0, drunk: 0.0, burning };
        s.band(&at(false), 0.016);
        assert_eq!(ASKED.layers[SOLO].get(), 0.0);
        s.band(&at(true), 0.016);
        assert!(ASKED.layers[SOLO].get() > 0.5);
        s.ideas.solo = false;
        s.band(&at(true), 0.016);
        assert_eq!(ASKED.layers[SOLO].get(), 0.0);
        // Until a song has its own solo recording, the busiest saxophone layer plays.
        let names = files_of(&["stomp".into(), "chase".into()], "heat");
        assert_eq!(names[SOLO], "band_stomp_heat");
        assert_eq!(names[LAYERS.len() + SOLO], "band_chase_heat");
    }

    #[test]
    fn what_waits_for_a_beat_takes_the_band_with_it() {
        let (band, a) = (counting(), asked(1.0, 1.0));
        let mut p = Player::new();
        run(&mut p, &band, &a, 4500);
        a.layers[0].set(0.0);
        p.waiting.push((Put { turn: true, ..put("cleared", 4) }, p.at));
        run(&mut p, &band, &a, 400);
        assert!(p.voices.is_empty() && p.goal[0] == 1.0);
        run(&mut p, &band, &a, 200);
        assert!(p.voices.len() == 1 && p.goal[0] == 0.0);
    }

    #[test]
    fn notes_follow_each_other_on_sixteenths_in_the_chord_of_the_bar() {
        let (band, a) = (counting(), asked(1.0, 0.0));
        let bars = Arc::new(vec![vec![0.0, 3.0], vec![2.0, 5.0]]);
        let mut p = Player::new();
        run(&mut p, &band, &a, 3600);
        for n in 0..3 {
            p.waiting.push((Put { note: Some((n, bars.clone())), ..put("tooth", 1) }, p.at));
        }
        run(&mut p, &band, &a, 700);
        // The first one was hardly late, so it came at once. The next is in the same bar, the last in the second one.
        let halves: Vec<_> = p.voices.iter().map(|v| (v.0.pitch.log2() * 12.0).round()).collect();
        assert_eq!(halves, [0.0, 3.0, 14.0]);
        assert!((p.voices[2].1 - 300.0 * p.voices[2].0.pitch as f64).abs() < 2.0, "{}", p.voices[2].1);
    }

    #[test]
    fn the_last_kill_lands_on_a_bar_with_everybody_also_when_the_part_turns_round() {
        // Four bars of 4000 samples, a sixteenth is 250. The first two go round and round.
        let mut band = counting();
        band[0] = vec![[1000, 1000]; 16000];
        band[2] = band[0].clone();
        let a = asked(1.0, 0.0);
        a.layers[2].set(1.0);
        a.part.store(pages(0, 2, false), Ordering::Relaxed);
        let mut p = Player::new();
        run(&mut p, &band, &a, 6100);
        assert_eq!(p.step, 24);
        let keys = Arc::new(Keys { takes: vec![Arc::new(vec![[0.1; 2]; 100_000]); 5], low: -6.0, apart: 3.0, loud: 1.0 });
        let bars = Arc::new(vec![vec![0.0, 3.0, 7.0], vec![1.0, 5.0], vec![0.0; 1], vec![0.0; 1]]);
        let note = |n: i64, want: f32| Put { when: When::Before(n), sing: Some((want, keys.clone(), bars.clone())), ..put("land", 1) };
        for x in [note(1, 4.4), note(9, 0.0), note(0, 2.0), Put { hush: true, turn: true, ..note(0, 8.0) }] {
            p.take(x);
        }
        // Nine before it was already over.
        assert_eq!(p.waiting.len(), 3);
        a.layers[2].set(0.0);
        run(&mut p, &band, &a, 1600);
        assert!(p.voices.is_empty() && p.hush < 0.7 && p.goal[2] == 1.0, "{} {}", p.hush, p.goal[2]);
        run(&mut p, &band, &a, 200);
        assert_eq!(p.voices.len(), 1, "the run up");
        run(&mut p, &band, &a, 300);
        assert_eq!((p.voices.len(), p.goal[2], p.step % 64), (3, 0.0, 0), "all of them on the first bar");
        assert!(p.hush > 0.5);
        // The first one was sung in the second bar, the others in the first: F, then D flat and G over D.
        let halves: Vec<_> = p.voices.iter().map(|v| (v.0.pitch.log2() * 12.0).round()).collect();
        assert_eq!(halves, [-1.0, 0.0, 1.0]);
        // Too close to the bar, so it's the one after it.
        run(&mut p, &band, &a, 3300);
        p.take(note(0, 0.0));
        assert_eq!(p.waiting[0].0.due.unwrap() - p.step, 16 + 3);
    }

    #[test]
    fn a_note_that_fits_is_never_far_away() {
        let c = [-1.0, 2.0, 5.0, 7.0, 9.0];
        assert_eq!([7.0, 8.0, 12.0, 10.0, -11.0, 23.2].map(|w| nearest(&c, w)), [7.0, 7.0, 11.0, 9.0, -10.0, 23.0]);
        assert_eq!(nearest(&[], 5.0), 5.0);
        // A shot leaves the drums alone, and the last note leaves a bit of everybody.
        assert_eq!((step_back(2, 0.5, 1.0), step_back(4, 0.5, 1.0)), (1.0, 0.5));
        assert!((0..LAYERS.len()).all(|i| step_back(i, 0.0, 0.0) >= 0.1 && step_back(i, 0.0, 1.0) > 0.999));
    }

    #[test]
    fn every_song_has_an_instrument_a_tune_and_chords() {
        let toml: Table = std::fs::read_to_string(data().join("sound.toml")).unwrap().parse().unwrap();
        let band = &toml["band"];
        let there = |f: String| assert!(data().join("sounds").join(&f).exists(), "{f} is missing");
        for s in band["songs"].as_array().unwrap().iter().map(|s| s.as_str().unwrap()) {
            for k in ["tune", "run"] {
                assert!(numbers(&band["song"][s][k]).unwrap().len() > 4, "{s}: {k}");
            }
            for c in band["song"][s]["plan"].as_str().unwrap().split_whitespace() {
                assert_eq!(numbers(&band["triads"][c]).unwrap().len(), 3, "{c}");
            }
            for how in ["lead", "held"] {
                assert!(toml["keys"].get(format!("{how}_{s}")).is_some(), "{how}_{s}");
            }
        }
        toml["keys"].as_table().unwrap().keys().for_each(|k| there(format!("{k}_1.ogg")));
        for c in CALLS {
            there(format!("{c}.ogg"));
            assert!(data().join(format!("enemies/{}.toml", &c[5..])).exists(), "{c}: nobody is called that");
        }
    }

    #[test]
    fn it_holds_its_breath_until_a_bar_begins() {
        let (band, a) = (counting(), asked(1.0, 0.0));
        let mut p = Player::new();
        run(&mut p, &band, &a, 2500);
        p.waiting.push((Put { hold: 2.0, turn: true, ..put("drop", 16) }, p.at));
        a.layers[1].set(1.0);
        run(&mut p, &band, &a, 5400);
        // The next bar was too soon.
        assert!(p.voices.is_empty() && p.breath < 0.4, "{}", p.breath);
        run(&mut p, &band, &a, 1200);
        assert!(p.voices.len() == 1 && p.breath > 0.9 && p.goal[1] == 1.0);
    }

    #[test]
    fn many_kills_at_once_are_a_few_bells_and_a_pause_starts_again() {
        let mut k = Kills::default();
        let burst: Vec<_> = (0..8).filter_map(|_| k.add(1.0, 1.5, 0.045, 3, 0.65, 6)).collect();
        assert_eq!(burst.len(), 3);
        assert!(burst.windows(2).all(|w| w[1].0 - w[0].0 > 0.04 && w[1].1 < w[0].1 && w[1].2 == w[0].2 + 1));
        // It goes up and stays on top.
        let notes: Vec<_> = (1..9).filter_map(|i| k.add(1.0 + i as f64 * 0.5, 1.5, 0.045, 3, 0.65, 6)).map(|x| x.2).collect();
        assert_eq!(notes, [3, 4, 5, 5, 5, 5, 5, 5]);
        assert_eq!(k.add(7.0, 1.5, 0.045, 3, 0.65, 6).map(|x| (x.1, x.2)), Some((1.0, 0)));
    }

    fn data() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")
    }

    /// The game's sounds as a film hears them, with nothing to play them on.
    fn filming(names: &[&'static str]) -> Sounds {
        let toml = std::fs::read_to_string(data().join("sound.toml")).unwrap();
        let raw = Table::from_iter([("sound".to_string(), toml::Value::Table(toml.parse().unwrap()))]);
        let files = Files::new(&data().join(".."), &[]);
        let mut s = Sounds::new(false, &files, &raw);
        for &name in names {
            let mut takes = vec![];
            let mut plains = vec![];
            for i in 1..10 {
                let Ok(f) = std::fs::read(data().join(format!("sounds/{name}_{i}.ogg"))) else { break };
                takes.push(vec![unsafe { std::mem::zeroed::<ffi::Sound>() }; VOICES]);
                plains.push(Arc::new(plain(wave(&f).unwrap())));
            }
            let n = takes.len();
            assert!(n > 0, "{name}");
            s.list.insert(name, Sound { own: n, takes, plain: plains, last: 0, next: vec![0; n], at: -1.0, row: 0, row_at: -100.0, along: 0.0, half: 1.0 });
        }
        s.film = Some(vec![]);
        s
    }

    /// Runs `what` at these moments and gives what was heard, as loud as the speakers would get it.
    fn hear(s: &mut Sounds, long: f32, moments: &[f32], mut what: impl FnMut(&mut Sounds, usize)) -> Vec<[f32; 2]> {
        s.film = Some(vec![]);
        s.kills = Kills::default();
        s.list.values_mut().for_each(|x| (x.at, x.row_at) = (-1.0, -100.0));
        for (i, &at) in moments.iter().enumerate() {
            s.at = at;
            what(s, i);
        }
        let mut all = s.film.take().unwrap();
        all.resize((long * RATE as f32) as usize, [0.0; 2]);
        all.iter_mut().for_each(|x| *x = x.map(|v| v * MIDDLE));
        all
    }

    /// Peak, and the loudness of the loudest tenth of a second, both in dB.
    fn levels(x: &[[f32; 2]]) -> (f32, f32) {
        let db = |v: f32| 20.0 * v.max(1e-9).log10();
        let peak = x.iter().flatten().fold(0.0f32, |a, v| a.max(v.abs()));
        let rms = x.chunks(RATE as usize / 10).map(|c| (c.iter().flatten().map(|v| v * v).sum::<f32>() / (RATE as f32 / 5.0)).sqrt()).fold(0.0f32, f32::max);
        (db(peak), db(rms))
    }

    #[test]
    fn the_bells_stay_under_the_shots_and_the_music() {
        let _lock = ASKED_LOCK.lock().unwrap();
        let mut s = filming(&["shot", "kill", "pop"]);
        // The band in a hot fight, eight seconds of it.
        let layers: Vec<Piece> = files_of(&["stomp".into()], "heat").iter().map(|n| piece(&std::fs::read(data().join(format!("sounds/{n}.ogg"))).unwrap()).unwrap()).collect();
        (s.heat, s.flow) = (0.7, 0.5);
        s.band(&Scene { mood: "fight", room: 0, act: 0, clean: 99, part: "", people: 40, near: 1.0, speed: 10.0, life: 1.0, under: false, volume: 1.0, night: 1.0, rain: 0.35, storm: 0.0, drunk: 0.0, burning: false }, 0.016);
        let mut music = vec![0.0; RATE as usize * 8 * 2];
        Player::new().add(&layers, &ASKED, &mut music, RATE as f32);
        let music: Vec<[f32; 2]> = music[RATE as usize * 4..].chunks(2).map(|c| [c[0], c[1]]).collect();

        let one = hear(&mut s, 1.0, &[0.0], |s, _| s.kill(1.0, false, 0.0));
        let special = hear(&mut s, 1.0, &[0.0], |s, _| s.kill(1.0, true, 0.0));
        let eight = hear(&mut s, 1.0, &[0.0; 8], |s, _| s.kill(1.0, false, 0.0));
        let many: Vec<f32> = (0..40).map(|i| i as f32 * 0.1).collect();
        let forty = hear(&mut s, 4.5, &many, |s, _| s.kill(1.0, false, 0.0));
        let shot = hear(&mut s, 1.0, &[0.0], |s, _| s.play("shot", 1.0, 1.0));
        let thud = hear(&mut s, 1.5, &[0.0], |s, _| s.play("kill", 1.0, 1.0));
        let pop = hear(&mut s, 1.0, &[0.0], |s, _| s.play("pop", 1.0, 1.0));
        for (name, x) in [("one bell", &one), ("bright bell", &special), ("8 at once", &eight), ("40 in 4 s", &forty), ("shot", &shot), ("thud", &thud), ("pop", &pop), ("music", &music)] {
            let (peak, rms) = levels(x);
            println!("{name:12} peak {peak:6.1} dB   rms {rms:6.1} dB");
        }
        for x in [&one, &special, &eight, &forty] {
            let (peak, rms) = levels(x);
            assert!(peak < levels(&shot).0 - 8.0 && rms < levels(&shot).1 - 8.0);
            assert!(rms < levels(&music).1 - 3.0);
        }

        // Six seconds to listen to: single shots and kills, a shotgun into a crowd, a run of them, a pause, one again.
        let band: Vec<[f32; 2]> = music.iter().cycle().take(RATE as usize * 6).copied().collect();
        let shots = [0.3, 0.9, 1.3, 2.0, 2.9, 3.1, 3.3, 3.5, 5.4];
        let kills: [(f32, usize, bool); 9] = [(0.3, 1, false), (0.9, 1, false), (1.3, 1, false), (2.0, 8, false), (2.9, 1, false), (3.1, 1, true), (3.3, 2, false), (3.5, 1, false), (5.4, 1, false)];
        let mut all = hear(&mut s, 6.0, &shots, |s, _| s.play("shot", 1.0, 1.0));
        let at = kills.map(|k| k.0);
        let dead = hear(&mut s, 6.0, &at, |s, i| {
            for _ in 0..kills[i].1 {
                s.play("kill", 0.8, 1.0);
                s.play("pop", 0.85, 1.0);
                s.kill(1.0, kills[i].2, 0.0);
            }
        });
        let mut down = 1.0;
        for i in 0..all.len() {
            all[i] = [0, 1].map(|k| all[i][k] + dead[i][k] + band[i][k]);
            calm(&mut all[i], &mut down);
        }
        let mut wav = b"RIFF".to_vec();
        let bytes = all.len() as u32 * 4;
        wav.extend((36 + bytes).to_le_bytes());
        wav.extend(b"WAVEfmt ");
        for x in [16, 0x0002_0001, RATE, RATE * 4, 0x0010_0004] {
            wav.extend(x.to_le_bytes());
        }
        wav.extend(b"data");
        wav.extend(bytes.to_le_bytes());
        for v in all.iter().flatten() {
            wav.extend(((v.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
        }
        let target = data().join("../target");
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(target.join("kill_sounds.wav"), wav).unwrap();
    }

    #[test]
    fn a_circle_has_no_seam() {
        let whole: Piece = (0..4410).map(|i| [((i as f32 / 4410.0 * 20.0 * std::f32::consts::TAU).sin() * 20000.0) as i16; 2]).collect();
        let mut last = read(&whole, 4300.0)[0];
        for i in 1..800 {
            let x = read(&whole, 4300.0 + i as f64 * 0.37)[0];
            assert!((x - last).abs() < 0.01);
            last = x;
        }
    }
}
