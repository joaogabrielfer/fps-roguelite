//! The level-up: cards that fall onto a string face down, turn around, and lean towards the mouse.
//! Every card is printed once, in layers. The layers stand at different depths, so they move against each other.

mod items;

use crate::controls::Controls;
use crate::feel::Feel;
use crate::fine::{Fine, Held, Laid};
use crate::gfx::{Program, Rgb, arc, disc, glow, hex, rect, rgba, shade, stroke, triangle};
use crate::hud::{BLOOD, Hud, INK, PAPER, RED, spread};
use crate::print::{Face, Print};
use raylib::ffi;
use sim::Sim;
use sim::data::DoorKind;
use crate::sack::Sack;
use crate::smith::Smith;
use sim::gifts::{self, Ask, Thing};
use sim::run::Card;
use std::collections::BTreeMap;
use toml::{Table, Value};

/// A card in the units it is laid out in. tools/models/cards.py uses the same.
const W: f32 = 640.0;
const H: f32 = 900.0;
/// Where the picture shows, and where its layers are.
const PANEL: [f32; 4] = [62.0, 74.0, 578.0, 545.0];
const SCENE: [f32; 4] = [36.0, 48.0, 604.0, 597.0];
const FIGURE: [f32; 4] = [104.0, 98.0, 536.0, 530.0];
/// A real mask doesn't stay inside its frame.
const SOLID: [f32; 4] = [50.0, 14.0, 590.0, 554.0];
/// What hangs there itself instead of a card, above its tag.
const THING: [f32; 4] = [72.0, 10.0, 568.0, 506.0];
/// The opening of a carved frame, and the mask in it.
const NICHE: [f32; 4] = [56.0, 72.0, 584.0, 600.0];
const HUNG: [f32; 4] = [40.0, -2.0, 600.0, 558.0];
/// Where a stitch says which mask it's for.
const BADGE: [f32; 4] = [47.0, 747.0, 181.0, 881.0];
/// When the cards can be chosen, in seconds.
pub const READY: f32 = 0.45;

/// What you did with the cards.
#[derive(Clone, Debug, PartialEq)]
pub enum Choice {
    Card(usize),
    Leave,
    /// At the smith's.
    Work(sim::Command),
}

#[derive(Clone, Default)]
struct Rank {
    paper: Rgb,
    metal: Rgb,
    plate: Rgb,
    /// The border of a level-up.
    frame: [Rgb; 2],
}
#[derive(Clone)]
struct Behind {
    scene: String,
    colors: [Rgb; 2],
    turn: f32,
    wave: f32,
}
#[derive(Clone, Default)]
struct Style {
    /// Worn, Fine, Royal, a mask and a stitch.
    ranks: [Rank; 5],
    back: Rank,
    cards: BTreeMap<String, Behind>,
    /// Level-ups are prints: the first two colours of each.
    levels: BTreeMap<String, [Rgb; 2]>,
    inks: Inks,
    /// Cloth and thread of every kind of border that a stitch sews on.
    sewn: Vec<[Rgb; 2]>,
    /// Where parts go on a weapon that lies on the bench.
    places: Vec<Spot>,
    /// Paint and cloth for each mask.
    wood: BTreeMap<String, [Rgb; 2]>,
}
/// A place for a part: its name, and the box around everything that belongs to it.
#[derive(Clone, Default)]
struct Spot {
    /// Only for this weapon, if there is one.
    weapon: Option<String>,
    name: String,
    from: [f32; 4],
}
/// What you picked in the picture lab.
#[derive(Clone, Default, PartialEq)]
pub struct Picks {
    /// The name of the inks for level-ups.
    inks: String,
    /// Masks are real, not cut in wood. And their cards too.
    masks: bool,
    altar: bool,
    /// The mask a stitch is for: 0 as it is, 1 printed, 2 cut in wood.
    badge: i32,
    /// Parts are things on a bench, not cards.
    parts: bool,
}
impl Picks {
    pub fn of(feel: &Feel) -> Picks {
        Picks { inks: feel.word("prints", "inks").into(), masks: feel.get("faces", "solid") > 0.0, altar: feel.get("faces", "altar") > 0.0, badge: feel.get("badge", "kind") as i32, parts: feel.get("parts", "bench") > 0.0 }
    }
}
/// What all level-ups are printed with.
#[derive(Clone, Default)]
struct Inks {
    /// Worn, Fine and Royal.
    papers: [Rgb; 3],
    line: Rgb,
    words: Rgb,
    number: Rgb,
    gold: Rgb,
}

impl Style {
    fn load(raw: &Table, inks: &str) -> Style {
        let deck = raw.get("look").and_then(|l| l.get("deck"));
        let col = |v: Option<&Value>, k: &str| v.and_then(|v| v.get(k)?.as_str()).map_or([200, 180, 150], hex);
        let rank = |v: Option<&Value>| Rank { paper: col(v, "paper"), metal: col(v, "metal"), plate: col(v, "plate"), frame: [0, 1].map(|i| v.and_then(|v| v.get("frame")?.get(i)?.as_str()).map_or([120, 100, 80], hex)) };
        let mut s = Style { back: rank(deck.and_then(|d| d.get("back"))), ..Default::default() };
        let ink = deck.and_then(|d| d.get("inks")).and_then(|i| i.get(inks).or(i.as_table()?.values().next()));
        let paper = |i: usize| ink.and_then(|v| v.get("papers")?.get(i)?.as_str()).map_or([200, 180, 150], hex);
        s.inks = Inks { papers: [paper(0), paper(1), paper(2)], line: col(ink, "line"), words: col(ink, "words"), number: col(ink, "number"), gold: col(ink, "gold") };
        for (k, v) in deck.and_then(|d| d.get("levels")?.as_table()).into_iter().flatten() {
            let name = |i: usize| v.get(i).and_then(Value::as_str).unwrap_or_default();
            // Some inks have the same second colour for all of them.
            let second = if ink.is_some_and(|i| i.get("second").is_some()) { "second" } else { name(1) };
            s.levels.insert(k.clone(), [col(ink, name(0)), col(ink, second)]);
        }
        for v in deck.and_then(|d| d.get("sewn")?.as_array()).into_iter().flatten() {
            s.sewn.push([col(Some(v), "cloth"), col(Some(v), "thread")]);
        }
        for v in deck.and_then(|d| d.get("places")?.as_array()).into_iter().flatten() {
            let n = |k: &str, i: usize| v.get(k).and_then(|a| a.get(i)?.as_float()).unwrap_or(0.0) as f32;
            s.places.push(Spot { weapon: v.get("weapon").and_then(Value::as_str).map(str::to_string), name: v.get("name").and_then(Value::as_str).unwrap_or_default().into(), from: [0, 1, 2, 3].map(|i| n("from", i)) });
        }
        for (k, v) in deck.and_then(|d| d.get("wood")?.as_table()).into_iter().flatten() {
            s.wood.insert(k.clone(), [col(Some(v), "paint"), col(Some(v), "cloth")]);
        }
        for i in 0..5 {
            s.ranks[i] = rank(deck.and_then(|d| d.get("ranks")?.get(i)));
        }
        for (k, v) in deck.and_then(|d| d.get("cards")?.as_table()).into_iter().flatten() {
            let num = |k: &str| v.get(k).and_then(|v| v.as_float().or(v.as_integer().map(|i| i as f64))).unwrap_or(0.0) as f32;
            let c = |i: usize| v.get("colors").and_then(|c| c.get(i)?.as_str()).map_or([150, 60, 50], hex);
            let scene = v.get("scene").and_then(Value::as_str).unwrap_or("rays").to_string();
            s.cards.insert(k.clone(), Behind { scene, colors: [c(0), c(1)], turn: num("turn").to_radians(), wave: num("wave") });
        }
        s
    }
    fn behind(&self, stat: &str) -> Behind {
        self.cards.get(stat).cloned().unwrap_or(Behind { scene: "rays".into(), colors: [[178, 50, 40], [232, 128, 56]], turn: 0.0, wave: 0.0 })
    }
}

/// The printed layers of one card.
pub struct Printed {
    paper: ffi::RenderTexture2D,
    scene: ffi::RenderTexture2D,
    figure: ffi::RenderTexture2D,
    behind: Behind,
    /// Which paper and metal, and how much it shines.
    look: usize,
    shine: usize,
    /// A level-up. Only its gold shines.
    level: bool,
    /// The model to draw on `figure` again and again, and where that is.
    solid: Option<String>,
    area: [f32; 4],
    form: Form,
    swing: items::Swing,
}
#[derive(Clone, Copy, PartialEq)]
enum Form {
    /// Printed on paper, with the same back as all others.
    Card,
    /// A mask in a carved frame.
    Altar,
    /// A stitch: cloth in a hoop.
    Patch,
    /// It hangs there itself, and `paper` is its tag.
    Bare,
    /// An item: a card on its side, and the thing on a chain. `scene` is its back.
    Sideways,
    /// One of a kind: the thing on a chain, and only its name.
    Name,
}

/// Where a card is and how it leans.
#[derive(Clone, Copy, Default)]
struct Pose {
    x: f32,
    y: f32,
    /// Pixels for one unit.
    size: f32,
    /// Around the upright line, around the level one, and flat, in radians.
    turn: f32,
    lean: f32,
    roll: f32,
}

impl Pose {
    /// Where a point of the card ends up. `z` goes away from you.
    fn at(&self, x: f32, y: f32, z: f32) -> (f32, f32) {
        let (x, y) = (x - W * 0.5, y - H * 0.5);
        let (s, c) = self.turn.sin_cos();
        let (x, z) = (x * c + z * s, z * c - x * s);
        let (s, c) = self.lean.sin_cos();
        let (y, z) = (y * c + z * s, z * c - y * s);
        let (s, c) = self.roll.sin_cos();
        let (x, y) = (x * c - y * s, x * s + y * c);
        let k = self.size * 2300.0 / (2300.0 + z);
        (self.x + x * k, self.y + y * k)
    }
}

/// Five cards from left to right are five notes of the band's scale: D, F, G, A and C.
const NOTES: [f32; 5] = [1.0, 1.189, 1.335, 1.498, 1.782];

/// What taking it sounds like. Everything has its own sound, and a better card adds more on top.
fn taking(card: &Card, sim: &Sim) -> Vec<(&'static str, f32, f32)> {
    let rank = ["take_worn", "take_fine", "take_royal"][card.rank.min(2)];
    match card.what {
        Thing::Stat(_) => vec![(rank, 1.0, 1.0)],
        Thing::Part(_) => vec![("take_part", 1.0, 1.0), (rank, 0.55, 1.0)],
        Thing::Mask(_) => vec![("take_mask", 1.0, 1.0)],
        Thing::Stitch { .. } => vec![("take_stitch", 1.0, 1.0)],
        Thing::Hook => vec![("take_hook", 1.0, 1.0)],
        Thing::Drink => vec![("take_drink", 1.0, 1.0)],
        Thing::Candles => vec![("wax", 1.0, 1.0)],
        Thing::Item(ref i) => vec![(["take_item", "take_relic", "take_single"][sort(sim, i)], 1.0, 1.0)],
    }
}

/// 0 for an item, 1 for a relic, 2 for what is one of a kind.
/// How much of an event it is when you get it: 0 to 2.
fn sort(sim: &Sim, id: &str) -> usize {
    use sim::data::ItemKind::*;
    sim.data.items.get(id).map_or(0, |d| match d.kind {
        Item => 0,
        Relic | Gear => 1,
        Single => 2,
    })
}

/// A place on the weapon that lies there, and what is on it.
struct On {
    place: String,
    /// Where it is on the picture of the weapon.
    at: [f32; 2],
    name: Option<String>,
    text: String,
    /// It's what you point at: it would be there.
    new: bool,
    /// You point at something for this place.
    lit: bool,
    /// What you point at can't have this place yet.
    stays: bool,
}
/// Your weapon on the bench. While you point at a part it already has it on.
struct Bench {
    weapon: String,
    picture: ffi::RenderTexture2D,
    /// The part it was last drawn with, and how much of 20.
    drawn: Option<(String, i32)>,
    on: Vec<On>,
}
impl Bench {
    fn drop(self) {
        drop_target(self.picture);
    }
}
/// How much wider than high the picture of your weapon is, on a tag and on the bench.
const LONG: f32 = 4.2;
const LAID: f32 = 4.0;
const WIDE: f32 = 4.6;

/// Where each of these lay on the full stall, if they're all from there.
fn places(all: &[Card], now: &[Card]) -> Option<Vec<usize>> {
    let mut from = 0;
    now.iter()
        .map(|c| {
            let i = from + all[from..].iter().position(|a| a == c)?;
            from = i + 1;
            Some(i)
        })
        .collect()
}

/// A card on its way out after you chose.
struct Leaving {
    card: Printed,
    from: Pose,
    age: f32,
    chosen: bool,
    side: f32,
}

pub struct Deck {
    program: Program,
    style: Style,
    picks: Picks,
    back: Option<ffi::RenderTexture2D>,
    printed: Vec<Printed>,
    cards: Vec<Card>,
    /// Where each of them lies. What is sold leaves its place empty, and nothing else moves.
    places: Vec<usize>,
    /// Everything that lay on the stall when you first came to it.
    stall: Vec<Card>,
    /// Why they are here.
    ask: Ask,
    /// How many cards you took before these.
    taken: usize,
    /// Pixels in a printed card from top to bottom.
    fine: i32,
    time: f32,
    pub age: f32,
    lean: Vec<(f32, f32)>,
    lift: Vec<f32>,
    over: Option<usize>,
    /// The one you moved to with the arrows or the stick. The mouse takes over again when it moves.
    at: Option<usize>,
    /// Where the mouse was when they fell, and whether it has moved since.
    mouse: Option<(f32, f32)>,
    moved: bool,
    last: (f32, f32),
    leaving: Vec<Leaving>,
    poses: Vec<Pose>,
    /// There are only parts to choose from, so they lie on the bench.
    bench: Option<Bench>,
    shown: Option<usize>,
    /// The smith has a table of their own instead of cards.
    pub smith: Smith,
    /// Shown while you point at a part that has to wait for one.
    sack: Sack,
    /// Where it stands, and how large.
    sack_at: (f32, f32, f32),
    /// Name, volume and pitch of what should be heard now.
    pub sounds: Vec<(&'static str, f32, f32)>,
}

pub fn drop_target(t: ffi::RenderTexture2D) {
    unsafe { ffi::UnloadRenderTexture(t) }
}
impl Printed {
    /// Draws the real thing on it again, turned the way the card is, and a little more.
    fn hold(&mut self, fine: &Fine, p: &Pose, time: f32, lift: f32) {
        if matches!(self.form, Form::Sideways | Form::Name) {
            return self.dangle(fine, p, time, lift);
        }
        let Some(name) = &self.solid else { return };
        let idle = (time * 0.8).sin() * 0.10 * (1.0 - lift * 0.6);
        let turn = if self.form == Form::Bare { p.turn * 1.4 + idle } else if p.turn.abs() < 1.2 { p.turn * 1.9 + idle } else { p.turn };
        fine.draw(&mut self.figure, name, Held { turn, lean: p.lean * 1.7 + 0.04, roll: 0.0, near: if self.form == Form::Bare { 0.86 } else { 0.93 }, ..Default::default() });
    }
    pub fn drop(self) {
        drop_target(self.paper);
        drop_target(self.scene);
        drop_target(self.figure);
    }
}

/// A round leather patch, sewn on: your sack, and an arrow into it.
fn sack_patch(sack: &ffi::RenderTexture2D, x: f32, y: f32, r: f32) {
    disc(x + r * 0.04, y + r * 0.07, r * 1.02, [16, 8, 8], 0.45);
    disc(x, y, r, [22, 48, 50], 1.0);
    disc(x, y, r * 0.94, [40, 92, 92], 1.0);
    for i in 0..16 {
        let a = i as f32 * 22.5;
        arc(x, y, r * 0.83, r * 0.05, a, a + 13.0, [226, 206, 150], 1.0);
    }
    let (w, h) = (sack.texture.width as f32, sack.texture.height as f32);
    let s = r * 1.16;
    let to = ffi::Rectangle { x: x - s * 0.5, y: y - s * 0.5 + r * 0.20, width: s, height: s };
    unsafe { ffi::DrawTexturePro(sack.texture, ffi::Rectangle { x: 0.0, y: 0.0, width: w, height: -h }, to, ffi::Vector2 { x: 0.0, y: 0.0 }, 0.0, rgba([255; 3], 1.0)) };
    // The arrow, with a dark edge.
    for (e, c) in [(r * 0.07, INK), (0.0, [255, 200, 72])] {
        let (top, neck, tip) = (y - r * 0.72 - e, y - r * 0.34, y + r * 0.04 + e * 1.5);
        rect(x - r * 0.12 - e, top, r * 0.24 + e * 2.0, neck - top + e, c, 1.0);
        triangle([(x - r * 0.32 - e * 1.8, neck - e), (x, tip), (x + r * 0.32 + e * 1.8, neck - e)], c, 1.0);
    }
}

/// Draws on a new, empty picture. What comes out has its colours already multiplied by how solid they are.
pub fn printed(w: f32, h: f32, draw: impl FnOnce()) -> ffi::RenderTexture2D {
    unsafe {
        let mut t = ffi::LoadRenderTexture(w.round() as i32, h.round() as i32);
        ffi::BeginTextureMode(t);
        ffi::ClearBackground(rgba([0; 3], 0.0));
        ffi::rlSetBlendFactorsSeparate(0x0302, 0x0303, 1, 0x0303, 0x8006, 0x8006);
        ffi::BeginBlendMode(7);
        draw();
        ffi::EndBlendMode();
        ffi::EndTextureMode();
        ffi::GenTextureMipmaps(&mut t.texture);
        ffi::SetTextureFilter(t.texture, 2);
        ffi::SetTextureWrap(t.texture, 1);
        t
    }
}

/// Splits text into lines that fit.
pub fn wrapped(print: &Print, text: &str, px: f32, wide: f32) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for w in text.split(' ') {
        match out.last_mut() {
            Some(l) if print.width(&format!("{l} {w}"), px, Face::Text) <= wide => *l = format!("{l} {w}"),
            _ => out.push(w.into()),
        }
    }
    out
}

/// A colour with this much of it gone, and this bright.
fn faded(c: Rgb, gone: f32, bright: f32) -> Rgb {
    let l = c[0] as f32 * 0.3 + c[1] as f32 * 0.55 + c[2] as f32 * 0.15;
    c.map(|c| ((c as f32 + (l - c as f32) * gone) * bright).min(255.0) as u8)
}
/// Writes something in the middle of a card.
fn middle(print: &Print, s: &str, y: f32, px: f32, f: Face, c: Rgb, q: f32) {
    print.write(s, W * 0.5 * q - print.width(s, px * q, f) * 0.5, (y - px * 0.5) * q, px * q, f, c, 1.0)
}
/// The words of a card: its name at this height and this large, what it does (that much lower), and what else there is to say.
fn words(print: &Print, say: &gifts::Words, q: f32, name: [f32; 3], [title, ink, number]: [Rgb; 3], quiet: Option<Rgb>) {
    // As large as fits.
    let mut px = name[1];
    let w = print.width(&say.name, px * q, Face::Title) / q;
    if w > 484.0 {
        px *= 484.0 / w;
    }
    middle(print, &say.name, name[0], px, Face::Title, title, q);
    // How much, and of what. Two or three lines, in smaller letters if it has to be.
    let small = |s: &str, wide: f32, most: usize, from: f32| {
        let mut px = from;
        while px > 26.0 && wrapped(print, s, px * q, wide * q).len() > most {
            px -= 1.5;
        }
        (px, wrapped(print, s, px * q, wide * q))
    };
    let body = if name[2] > 0.0 { 39.0 } else { 43.0 };
    let (y, big) = (if say.more.is_empty() { 712.0 } else { 677.0 } + name[2], 90.0);
    if say.much.is_empty() {
        let (px, lines) = small(&say.text, 492.0, if say.more.is_empty() { 4 } else { 3 }, body);
        for (i, l) in lines.iter().enumerate() {
            middle(print, l, y + 3.0 + (i as f32 - (lines.len() - 1) as f32 * 0.5) * px * 0.96, px, Face::Text, ink, q);
        }
    } else {
        let nw = print.width(&say.much, big * q, Face::Digits) / q;
        let (px, lines) = small(&say.text, 476.0 - nw, 2, body);
        let tw = lines.iter().map(|l| print.width(l, px * q, Face::Text) / q).fold(0.0, f32::max);
        let x = W * 0.5 - (nw + 18.0 + tw) * 0.5;
        print.write(&say.much, x * q, (y - big * 0.5) * q, big * q, Face::Digits, number, 1.0);
        for (i, l) in lines.iter().enumerate() {
            let ly = y + (i as f32 - (lines.len() - 1) as f32 * 0.5) * px * 0.96 - px * 0.5;
            print.write(l, (x + nw + 18.0) * q, ly * q, px * q, Face::Text, ink, 1.0);
        }
    }
    let (px, lines) = small(&say.more, 484.0, 2, if quiet.is_some() { 37.0 } else { body });
    for (i, l) in lines.iter().enumerate() {
        let y = 768.0 + name[2] * 0.4 + (i as f32 - (lines.len() - 1) as f32 * 0.5) * px * 0.96;
        middle(print, l, y, px, Face::Text, quiet.unwrap_or(ink), q);
    }
}

impl Deck {
    pub fn new(raw: &Table) -> Deck {
        Deck {
            smith: Smith::default(),
            sack: Sack::default(),
            sack_at: (0.0, 0.0, 0.0),
            program: Program::new(None, include_str!("shaders/card.fs")),
            style: Style::load(raw, ""),
            picks: Picks::default(),
            back: None,
            printed: vec![],
            cards: vec![],
            places: vec![],
            stall: vec![],
            ask: Ask::LevelUp,
            taken: 0,
            fine: 0,
            time: 0.0,
            age: 0.0,
            lean: vec![],
            lift: vec![],
            over: None,
            at: None,
            mouse: None,
            moved: false,
            last: (0.0, 0.0),
            leaving: vec![],
            poses: vec![],
            bench: None,
            shown: None,
            sounds: vec![],
        }
    }
    /// What is picked in the picture lab. True when it changed, and then all this has to be loaded again.
    pub fn pick(&mut self, new: Picks) -> bool {
        let old = std::mem::replace(&mut self.picks, new);
        old != self.picks
    }
    /// Files changed on disk, or the letters did.
    pub fn reload(&mut self, raw: &Table) {
        self.style = Style::load(raw, &self.picks.inks);
        self.forget();
    }
    pub fn forget(&mut self) {
        self.printed.drain(..).for_each(Printed::drop);
        self.leaving.drain(..).for_each(|l| l.card.drop());
        self.back.take().map(drop_target);
        self.bench.take().map(Bench::drop);
        self.sack.close();
        self.fine = 0;
    }

    /// Lays your weapon out when there are only parts to choose from.
    fn lay(&mut self, sim: &Sim, fine: &Fine, high: i32) {
        let run = sim.run.as_ref().filter(|r| self.picks.parts && self.ask != Ask::Stall && !r.cards.is_empty() && r.cards.iter().all(|c| matches!(c.what, Thing::Part(_))));
        let model = run.and_then(|_| Some(format!("laid_{}", sim.weapon()?.model))).filter(|m| fine.has(m));
        let (Some(run), Some(model)) = (run, model) else {
            if self.leaving.is_empty() {
                self.bench.take().map(Bench::drop);
            }
            return;
        };
        let weapon = model.trim_start_matches("laid_").to_string();
        let mut first = false;
        if self.bench.is_none() {
            let tall = (high as f32 * 0.30) as i32;
            let picture = unsafe { ffi::LoadRenderTexture((tall as f32 * WIDE) as i32, tall) };
            self.bench = Some(Bench { weapon, picture, drawn: None, on: vec![] });
            first = true;
        }
        let over = self.at.or(self.over);
        let new = over.and_then(|i| if let Thing::Part(id) = &self.cards.get(i)?.what { Some((id.clone(), self.lift.get(i).copied()?)) } else { None });
        // Nothing comes on here: this is about what goes off.
        let new = new.filter(|n| !run.part(&n.0));
        // And one that goes into the sack isn't on your weapon.
        let waits = |id: &str| gifts::goes(&sim.data, run, id).is_some_and(|g| g.waits);
        let stays = new.as_ref().is_some_and(|n| waits(&n.0));
        let new = new.filter(|_| !stays);
        let Some(b) = &mut self.bench else { return };
        let now = new.as_ref().map(|(id, k)| (id.clone(), (k * 20.0).round() as i32));
        // The new part glows a little, so that keeps going.
        if first || now.is_some() || now != b.drawn || over != self.shown {
            self.shown = over;
            b.drawn = now;
            let preview = new.as_ref().map(|n| gifts::preview(&sim.data, run, &n.0));
            let parts = preview.as_ref().map_or(run.parts.as_slice(), |p| p.0.as_slice());
            let spots = preview.as_ref().map_or(&run.spots, |p| &p.1);
            let from = fine.frame(&b.weapon, &run.parts, Some(&run.spots), WIDE);
            let frame = match &new {
                Some(n) => from.lerp(fine.frame(&b.weapon, parts, Some(spots), WIDE), n.1),
                None => from,
            };
            let o = Laid { new: new.as_ref().map(|n| n.0.as_str()), frame: Some(frame), held: Held { lean: 0.10, ..Default::default() } };
            fine.laid(&mut b.picture, &b.weapon, parts, Some(spots), &o);
            let all = sim.data.parts.get(&run.weapon);
            let part = |id: &str| all.and_then(|a| a.get(id));
            let lit = over.and_then(|i| if let Thing::Part(id) = &self.cards.get(i)?.what { Some(run.place_for(&sim.data, id)) } else { None });
            b.on = fine
                .places(&b.weapon, parts, Some(spots), WIDE, &o)
                .into_iter()
                .map(|(place, at)| {
                    let id = parts.iter().find(|id| spots.get(*id).map_or_else(|| run.slot_of(&sim.data, id).as_deref() == Some(place.as_str()), |s| *s == place));
                    let p = id.and_then(|id| part(id));
                    On { at, name: p.map(|p| p.name.clone()), text: p.map_or(String::new(), |p| p.text.clone()), new: new.as_ref().is_some_and(|n| Some(&n.0) == id), lit: lit.as_ref() == Some(&place), stays: stays && lit.as_ref() == Some(&place) && p.is_some(), place }
                })
                .collect();
            b.on.sort_by(|a, b| a.at[0].total_cmp(&b.at[0]));
        }
    }

    /// Call every frame before anything is drawn on the window: new cards are printed here.
    pub fn update(&mut self, sim: &Sim, print: &Print, fine: &Fine, high: i32, dt: f32) {
        self.time += dt;
        self.smith.update(sim, fine, high, dt);
        self.sounds.append(&mut self.smith.sounds);
        fine.time.set(self.time);
        self.leaving.iter_mut().for_each(|l| l.age += dt);
        let gone: Vec<usize> = (0..self.leaving.len()).rev().filter(|&i| self.leaving[i].age > 0.6).collect();
        for i in gone {
            self.leaving.remove(i).card.drop();
        }
        let none = vec![];
        let now = sim.run.as_ref().filter(|_| !self.smith.open).map_or(&none, |r| &r.cards);
        let tall = ((high as f32 * 0.52 * 2.0) as i32).clamp(600, 1800);
        let at = self.at.or(self.over).filter(|_| !matches!(self.ask, Ask::Smith | Ask::Swap(_))).and_then(|i| if let Thing::Part(id) = &self.cards.get(i)?.what { Some(id.clone()) } else { None });
        let goes = at.as_ref().zip(sim.run.as_ref()).and_then(|(id, r)| gifts::goes(&sim.data, r, id));
        self.sack.update(sim, fine, high, at.as_deref().zip(goes.as_ref()), dt);
        if self.sack.landed {
            self.sounds.push(("sack", 1.0, 1.0));
        }
        if now.is_empty() && self.cards.is_empty() {
            self.leaving.iter_mut().for_each(|l| l.card.hold(fine, &l.from, self.time, 1.0));
            if self.leaving.is_empty() {
                self.bench.take().map(Bench::drop);
            }
            return;
        }
        // One of these was sold, and the others stay where they are.
        let sold = (now.len() + 1 == self.cards.len()).then(|| (0..self.cards.len()).find(|i| self.cards.iter().enumerate().filter(|c| c.0 != *i).map(|c| c.1).eq(now))).flatten();
        if let Some(i) = sold.filter(|i| *i < self.printed.len() && *i < self.poses.len() && !now.is_empty()) {
            let card = self.printed.remove(i);
            self.leaving.push(Leaving { card, from: self.poses.remove(i), age: 0.0, chosen: true, side: 1.0 });
            self.sounds.extend(taking(&self.cards[i], sim));
            (self.lean.remove(i), self.lift.remove(i), self.cards.remove(i), self.places.remove(i));
            (self.over, self.at) = (None, None);
            self.sounds.push(("paid", 0.9, 1.0));
        } else if *now != self.cards {
            let taken = sim.run.as_ref().map_or(0, |r| r.taken.len());
            let last = sim.run.as_ref().and_then(|r| r.taken.last()).filter(|_| taken > self.taken);
            let chosen = self.cards.iter().position(|c| Some(c) == last);
            for (i, card) in self.printed.drain(..).enumerate() {
                match self.poses.get(i) {
                    Some(&from) if sim.run.is_some() => {
                        let side = if i < chosen.unwrap_or(self.cards.len() / 2) { -1.0 } else { 1.0 };
                        self.leaving.push(Leaving { card, from, age: 0.0, chosen: chosen == Some(i), side })
                    }
                    _ => card.drop(),
                }
            }
            if let Some(i) = chosen {
                if self.ask == Ask::Stall {
                    self.sounds.push(("paid", 0.8, 1.0));
                }
                self.sounds.extend(taking(&self.cards[i], sim));
                if let Thing::Part(id) = &self.cards[i].what {
                    self.sack.take(id);
                }
            } else if !self.cards.is_empty() && sim.run.is_some() {
                self.sounds.push(("leave", 1.0, 1.0));
            }
            self.cards = now.clone();
            self.places = if sim.run.as_ref().is_some_and(|r| r.ask == Ask::Stall) {
                places(&self.stall, now).unwrap_or_else(|| {
                    self.stall = now.clone();
                    (0..now.len()).collect()
                })
            } else {
                (0..now.len()).collect()
            };
            // What is on your weapon may be new.
            self.bench.take().map(Bench::drop);
            self.age = 0.0;
            self.lean = vec![(0.0, 0.0); now.len()];
            self.lift = vec![0.0; now.len()];
            self.poses.clear();
            (self.over, self.at) = (None, None);
            (self.mouse, self.moved) = (None, false);
        } else {
            // A sound for each one that lands and each one that turns.
            for (i, card) in now.iter().enumerate() {
                let high = match &card.what {
                    Thing::Mask(_) | Thing::Stitch { .. } => 1,
                    Thing::Item(id) => sort(sim, id),
                    _ => card.rank.min(2),
                };
                let turned = ["flip_worn", "flip_fine", "flip_royal"][high];
                for (at, name) in [(landed(i), "deal"), (turns(i) + 0.07, turned)] {
                    if self.age <= at && self.age + dt > at {
                        self.sounds.push((name, 1.0, if name == "flip_royal" { 1.0 } else { NOTES[i.min(4)] }));
                    }
                }
            }
            self.age += dt;
        }
        if let Some(r) = &sim.run {
            (self.ask, self.taken) = (r.ask.clone(), r.taken.len());
        }
        self.lay(sim, fine, high);
        if self.fine != tall {
            self.back.take().map(drop_target);
            self.printed.drain(..).for_each(Printed::drop);
            self.fine = tall;
        }
        if self.back.is_none() && !now.is_empty() {
            self.print_back(print);
        }
        // One a frame. They fall one after another, so each is ready in time.
        if let Some(c) = now.get(self.printed.len()) {
            let c = self.print_card(sim, print, fine, c, self.fine);
            self.printed.push(c);
        }
        for (i, c) in self.printed.iter_mut().enumerate() {
            // They cost a lot. The ones you don't point at only sway, and that needs no more than 40 pictures a second.
            let beat = |t: f32| (t * 40.0 + i as f32 / 3.0).floor();
            if self.age > 1.2 && self.lift.get(i).is_some_and(|l| *l < 0.02) && beat(self.time) == beat(self.time - dt) {
                continue;
            }
            c.hold(fine, &self.poses.get(i).copied().unwrap_or_default(), self.time + i as f32 * 1.7, self.lift.get(i).copied().unwrap_or(0.0));
        }
        self.leaving.iter_mut().for_each(|l| l.card.hold(fine, &l.from, self.time, 1.0));
    }

    fn print_back(&mut self, print: &Print) {
        let q = self.fine as f32 / H;
        let s = &self.style.back;
        self.back = Some(printed(W * q, H * q, || {
            print.layer("booklet", false, 6.0 * q, 6.0 * q, (W - 12.0) * q, (H - 12.0) * q, s.paper, 1.0);
            print.layer("card_back", true, 0.0, 0.0, W * q, H * q, s.metal, 1.0);
            print.layer("card_back", false, 0.0, 0.0, W * q, H * q, INK, 1.0);
        }));
    }
    /// A card for somewhere else, this many pixels high.
    pub fn print_small(&mut self, sim: &Sim, print: &Print, fine: &Fine, card: &Card, tall: i32) -> Printed {
        if self.back.is_none() {
            // It's also the shape of the shadow.
            self.fine = tall;
            self.print_back(print);
        }
        self.print_card(sim, print, fine, card, tall)
    }

    fn print_card(&self, sim: &Sim, print: &Print, fine: &Fine, card: &Card, tall: i32) -> Printed {
        let q = tall as f32 / H;
        let Some(run) = &sim.run else { return self.blank() };
        let say = gifts::words(&sim.data, run, card);
        let look = match card.what {
            Thing::Mask(_) => 3,
            Thing::Stitch { .. } => 4,
            _ => card.rank.min(2),
        };
        if let (Thing::Stat(_), Some(c)) = (&card.what, self.style.levels.get(&say.art)) {
            return self.print_level(print, &say, look, [c[0], c[1], self.style.inks.gold], q);
        }
        if matches!(card.what, Thing::Item(_) | Thing::Hook | Thing::Drink | Thing::Candles) && fine.cuts.shape(&say.art).is_some() {
            return if say.rank == "One of a kind" { self.print_name(print, &say, q) } else { self.print_item(sim, print, fine, &say, q) };
        }
        let mask = matches!(card.what, Thing::Mask(_) | Thing::Stitch { .. });
        let solid = (if mask { self.picks.masks } else { self.picks.parts } && fine.has(&say.art)).then(|| say.art.clone());
        if solid.is_some() && !mask {
            return self.print_tag(sim, print, fine, &say, card, solid, q);
        }
        if let (Some(solid), true) = (&solid, self.picks.altar) {
            return match &card.what {
                Thing::Stitch { mask, name } => self.print_patch(sim, print, fine, &say, mask, name, q),
                _ => self.print_altar(print, &say, solid, q),
            };
        }
        let rank = &self.style.ranks[look];
        let behind = self.style.behind(match card.what {
            Thing::Part(_) if !self.style.cards.contains_key(&say.art) => "part",
            Thing::Stitch { .. } => "stitch",
            _ => &say.art,
        });
        // Needle and thread go under what they are for.
        let art = say.art.clone();
        let size = |r: [f32; 4]| ((r[2] - r[0]) * q, (r[3] - r[1]) * q);
        let (w, h) = size(SCENE);
        let scene = printed(w, h, || {
            rect(0.0, 0.0, w, h, behind.colors[0], 1.0);
            let name = format!("scene_{}", behind.scene);
            print.layer(&name, true, 0.0, 0.0, w, h, behind.colors[1], 1.0);
            print.layer(&name, false, 0.0, 0.0, w, h, INK, 1.0);
        });
        let area = if solid.is_some() { SOLID } else { FIGURE };
        let (w, h) = size(area);
        let figure = printed(w, h, || {
            if solid.is_some() {
                return;
            }
            // Cut out of paper: a rim of ink, then the thing itself.
            let m = 0.045;
            let (x, y, iw, ih) = (w * m, h * m, w * (1.0 - m * 2.0), h * (1.0 - m * 2.0));
            for i in 0..16 {
                let (s, c) = (i as f32 / 16.0 * std::f32::consts::TAU).sin_cos();
                print.layer(&art, true, x + c * 9.0 * q, y + s * 9.0 * q, iw, ih, INK, 1.0);
            }
            let light = [[226, 210, 172], [238, 226, 194], [255, 236, 176], [240, 222, 190], [214, 206, 214]][look];
            print.layer(&art, true, x, y, iw, ih, light, 1.0);
            print.layer(&art, false, x, y, iw, ih, INK, 1.0);
            if look == 4 {
                let (s, at) = (w * 0.5, w * 0.5);
                print.layer("stitch", true, at, at, s, s, [240, 196, 90], 1.0);
                print.layer("stitch", false, at, at, s, s, INK, 1.0);
            }
        });
        let paper = printed(W * q, H * q, || {
            print.layer("booklet", false, 6.0 * q, 6.0 * q, (W - 12.0) * q, (H - 12.0) * q, rank.paper, 1.0);
            unsafe {
                ffi::BeginScissorMode((PANEL[0] * q) as i32, (PANEL[1] * q) as i32, ((PANEL[2] - PANEL[0]) * q) as i32, ((PANEL[3] - PANEL[1]) * q) as i32);
                ffi::ClearBackground(rgba([0; 3], 0.0));
                ffi::EndScissorMode();
            }
            print.layer("card_frame", true, 0.0, 0.0, W * q, H * q, rank.metal, 1.0);
            print.layer("card_frame", false, 0.0, 0.0, W * q, H * q, INK, 1.0);
            // What is sewn onto this mask, and what would be.
            let list = sim.data.masks.get(&say.art).map(|m| m.stitch.keys().collect::<Vec<_>>()).unwrap_or_default();
            let have = run.mask(&say.art).map_or(&[][..], |m| &m.stitches);
            let new = if let Thing::Stitch { name, .. } = &card.what { Some(name) } else { None };
            for (at, name) in have.iter().chain(new.filter(|n| !have.contains(n))).take(2).enumerate().filter(|_| solid.is_some()) {
                self.sew(print, list.iter().position(|n| *n == name).unwrap_or(0), at, 0.0, 0.0, W * q, H * q);
            }
            let plain = matches!(card.what, Thing::Part(_) | Thing::Stitch { .. });
            // The name, on its ribbon.
            words(print, &say, q, [567.0, 66.0, 0.0], [PAPER, INK, BLOOD], plain.then_some(rank.plate));
            // The rank, on a plate over the lower edge.
            let name = say.rank;
            let w = print.width(name, 50.0 * q, Face::Title) / q + 60.0;
            for (grow, c) in [(6.0, INK), (0.0, rank.metal), (-6.0, rank.plate)] {
                print.surface("block", (W * 0.5 - w * 0.5 - grow) * q, (828.0 - grow) * q, (w + grow * 2.0) * q, (56.0 + grow * 2.0) * q, 12.0 * q, c, 1.0);
            }
            middle(print, name, 856.0, 50.0, Face::Title, PAPER, q);
        });
        Printed { paper, scene, figure, behind, look, shine: [card.rank.min(2), 1][(look > 2) as usize], level: false, solid, area, form: Form::Card, swing: Default::default() }
    }
    /// A mask in its carved frame, with the print behind it.
    fn print_altar(&self, print: &Print, say: &gifts::Words, mask: &str, q: f32) -> Printed {
        let behind = self.style.behind(mask);
        let paint = self.style.wood.get(mask).map_or([140, 60, 46], |w| w[0]);
        let side = |r: [f32; 4]| (r[2] - r[0]) * q;
        let w = side(NICHE);
        let scene = printed(w, w, || {
            rect(0.0, 0.0, w, w, behind.colors[0], 1.0);
            let name = format!("scene_{}", behind.scene);
            print.layer(&name, true, 0.0, 0.0, w, w, behind.colors[1], 1.0);
            print.layer(&name, false, 0.0, 0.0, w, w, INK, 1.0);
        });
        let figure = printed(side(HUNG), side(HUNG), || {});
        let paper = printed(W * q, H * q, || {
            print.layer("real/niche", false, 0.0, 0.0, W * q, H * q, paint, 1.0);
            print.layer("real/gilt", false, 0.0, 0.0, W * q, H * q, [255; 3], 1.0);
            words(print, say, q, [599.0, 62.0, 15.0], [PAPER, INK, BLOOD], None);
            middle(print, say.rank, 856.0, 42.0, Face::Title, [226, 176, 92], q);
        });
        Printed { paper, scene, figure, behind, look: 3, shine: 0, level: false, solid: Some(mask.into()), area: HUNG, form: Form::Altar, swing: Default::default() }
    }
    /// A stitch on its cloth. What it does is embroidered in the hoop, and below is the mask it's for.
    #[allow(clippy::too_many_arguments)]
    fn print_patch(&self, sim: &Sim, print: &Print, fine: &Fine, say: &gifts::Words, mask: &str, name: &str, q: f32) -> Printed {
        let cloth = self.style.wood.get(mask).map_or([70, 90, 90], |w| w[1]);
        let m = sim.data.masks.get(mask);
        let kind = m.and_then(|m| m.stitch.keys().position(|k| k == name)).unwrap_or(0);
        let thread = self.style.sewn.get(kind).map_or(PAPER, |s| s[1]);
        let side = (BADGE[2] - BADGE[0]) * q;
        let mut face = printed(side, side, || {});
        let live = self.picks.badge == 0;
        // Nothing can be made while something else is being printed.
        let card = self.blank();
        if self.picks.badge == 1 {
            fine.draw(&mut face, mask, Held { turn: 0.32, lean: 0.05, near: 0.96, ..Default::default() });
        }
        let paper = printed(W * q, H * q, || {
            print.layer("real/patch", false, 0.0, 0.0, W * q, H * q, cloth, 1.0);
            let border = format!("sewn_{}_out", kind.min(2));
            print.layer(&border, false, 1.5 * q, 3.0 * q, W * q, H * q, INK, 0.6);
            print.layer(&border, false, 0.0, 0.0, W * q, H * q, thread, 1.0);
            print.layer("real/hoop", false, 0.0, 0.0, W * q, H * q, [255; 3], 1.0);
            let own = format!("real/sewn_{name}");
            let s = 430.0;
            print.layer(&own, false, (320.0 - s * 0.5) * q, (272.0 - s * 0.5) * q, s * q, s * q, [255; 3], 1.0);
            // Its name in the same thread as the border, on the cloth itself.
            let mut px = 66.0;
            px *= (520.0 / (print.width(&say.name, px * q, Face::Title) / q)).min(1.0);
            for (d, c) in [(3.0, INK), (0.0, PAPER)] {
                middle(print, &say.name, 541.0 + d, px, Face::Title, c, q);
            }
            let mut px = 43.0;
            while px > 28.0 && wrapped(print, &say.text, px * q, 500.0 * q).len() as f32 * px > 142.0 {
                px -= 1.0;
            }
            let lines = wrapped(print, &say.text, px * q, 500.0 * q);
            for (i, l) in lines.iter().enumerate() {
                middle(print, l, 666.0 + (i as f32 - (lines.len() - 1) as f32 * 0.5) * px * 0.96, px, Face::Text, INK, q);
            }
            let [x, y, ..] = BADGE;
            if self.picks.badge == 1 {
                self.pass(5.0, &card, &Pose::default(), 0.0, 0.0, || self.sheet_flat(&face, x * q, y * q, side));
            } else if self.picks.badge == 2 {
                print.layer(mask, true, x * q, y * q, side, side, PAPER, 1.0);
                print.layer(mask, false, x * q, y * q, side, side, INK, 1.0);
            }
            let mut px = 50.0;
            px *= (374.0 / (print.width(&say.more, px * q, Face::Title) / q)).min(1.0);
            print.write(&say.more, 196.0 * q, (818.0 - px * 0.5) * q, px * q, Face::Title, INK, 1.0);
        });
        drop_target(card.paper);
        drop_target(card.figure);
        Printed { paper, scene: card.scene, figure: face, behind: self.style.behind("stitch"), look: 4, shine: 0, level: false, solid: live.then(|| mask.into()), area: BADGE, form: Form::Patch, swing: Default::default() }
    }
    /// A square picture, straight onto whatever is being printed.
    fn sheet_flat(&self, t: &ffi::RenderTexture2D, x: f32, y: f32, side: f32) {
        let (w, h) = (t.texture.width as f32, t.texture.height as f32);
        let (from, to) = (ffi::Rectangle { x: 0.0, y: 0.0, width: w, height: -h }, ffi::Rectangle { x, y, width: side, height: side });
        unsafe { ffi::DrawTexturePro(t.texture, from, to, ffi::Vector2 { x: 0.0, y: 0.0 }, 0.0, rgba([255; 3], 1.0)) }
    }
    /// The box around everything that belongs to a place on a weapon, in the metres of its model.
    /// A card in your hand, turned however you like.
    pub fn draw_turned(&self, card: &Printed, x: f32, y: f32, size: f32, (turn, lean): (f32, f32), alpha: f32) {
        // Around the other side after half a turn.
        let turn = (turn + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        self.draw_card(card, &Pose { x, y, size, turn, lean, roll: 0.0 }, 0.6, 0.0, alpha, 0.0);
    }
    /// The colour of a mask's frame.
    pub fn paint(&self, mask: &str) -> Rgb {
        self.style.wood.get(mask).map_or([140, 60, 46], |w| w[0])
    }
    /// The print behind a mask, and its two colours.
    pub fn scene(&self, mask: &str) -> (String, [Rgb; 2]) {
        let b = self.style.behind(mask);
        (b.scene, b.colors)
    }
    /// A square picture of something real, in flat colours with a pale rim.
    pub fn stick(&self, t: &ffi::RenderTexture2D, x: f32, y: f32, side: f32) {
        let s = &self.program;
        s.set("layer", &[7.0]);
        s.set("flash", &[0.0]);
        unsafe {
            ffi::BeginShaderMode(s.raw);
            self.sheet_flat(t, x, y, side);
            ffi::EndShaderMode();
        }
    }
    /// Sews a border on: around the card for the first stitch, around the picture for the second.
    #[allow(clippy::too_many_arguments)]
    fn sew(&self, print: &Print, kind: usize, at: usize, x: f32, y: f32, w: f32, h: f32) {
        let Some([cloth, thread]) = self.style.sewn.get(kind) else { return };
        let name = format!("sewn_{}_{}", kind.min(2), ["out", "in"][at.min(1)]);
        let d = w / W;
        print.layer(&name, true, x + d * 2.0, y + d * 3.5, w, h, INK, 0.55);
        print.layer(&name, true, x, y, w, h, *cloth, 1.0);
        print.layer(&name, false, x + d * 1.5, y + d * 2.5, w, h, INK, 0.75);
        print.layer(&name, false, x, y, w, h, *thread, 1.0);
    }
    /// How rare something is, on a plate with one, two or three stones, around this height.
    fn plate(&self, print: &Print, name: &str, rank: usize, y: f32, q: f32) {
        let r = &self.style.ranks[rank];
        let px = [42.0, 46.0, 52.0][rank];
        let (stone, words) = (px * 0.40, print.width(name, px * q, Face::Title) / q);
        let (w, h) = (words + (rank + 1) as f32 * stone * 1.25 + 52.0, px * 1.12);
        let x = W * 0.5 - w * 0.5;
        for (grow, c) in [(7.0, INK), (1.5, r.metal), (-4.0, r.plate)] {
            print.surface("block", (x - grow) * q, (y - h * 0.5 - grow) * q, (w + grow * 2.0) * q, (h + grow * 2.0) * q, 12.0 * q, c, 1.0);
        }
        let light = [[206, 192, 170], [214, 240, 226], [255, 220, 120]][rank];
        for i in 0..=rank {
            let (sx, s) = ((x + 22.0 + (i as f32 + 0.5) * stone * 1.25) * q, stone * 0.62 * q);
            let y = y * q;
            for (s, c) in [(s, INK), (s * 0.78, r.metal), (s * 0.40, light)] {
                triangle([(sx - s, y), (sx, y + s * 1.25), (sx + s, y)], c, 1.0);
                triangle([(sx, y - s * 1.25), (sx - s, y), (sx + s, y)], c, 1.0);
            }
        }
        print.write(name, (x + 30.0 + (rank + 1) as f32 * stone * 1.25) * q, (y - px * 0.52) * q, px * q, Face::Title, light, 1.0);
    }
    /// Your weapon, with only one of its places lit up and the rest in one flat colour.
    fn weapon_map(&self, sim: &Sim, fine: &Fine, place: &str, rest: Rgb, tall: f32) -> Option<ffi::RenderTexture2D> {
        let weapon = &sim.weapon()?.model;
        let model = format!("laid_{weapon}");
        let here = |p: &&Spot, own: bool| p.name == place && if own { p.weapon.as_ref() == Some(weapon) } else { p.weapon.is_none() };
        let all = &self.style.places;
        let spot = all.iter().find(|p| here(p, true)).or(all.iter().find(|p| here(p, false))).filter(|_| fine.has(&model))?;
        let (at, size) = fine.fits(weapon, LONG);
        let mut t = unsafe { ffi::LoadRenderTexture((tall * LONG) as i32, tall as i32) };
        let rest = rest.map(|c| c as f32 / 255.0);
        fine.several(&mut t, &[(&model, at, size, Held { lean: 0.06, spot: Some((spot.from, 1.0, [rest[0], rest[1], rest[2], 0.93])), ..Default::default() })]);
        Some(t)
    }
    /// What is written about something that isn't on a card. For a part also where it goes, on your weapon.
    #[allow(clippy::too_many_arguments)]
    fn print_tag(&self, sim: &Sim, print: &Print, fine: &Fine, say: &gifts::Words, card: &Card, solid: Option<String>, q: f32) -> Printed {
        let run = sim.run.as_ref();
        let part = if let Thing::Part(id) = &card.what { run.and_then(|r| sim.data.parts.get(&r.weapon)?.get(id)) } else { None };
        let look = part.map_or(card.rank, |p| p.rank).min(2);
        let kind = if part.is_some() { look } else { 3 };
        // The name, the words, and where it goes. Each on its own paper.
        let [title, ink, accent]: [Rgb; 3] = [
            [[30, 14, 8], [34, 18, 12], [96, 18, 12]],
            [[226, 246, 214], [240, 240, 222], [150, 236, 208]],
            [[255, 216, 116], [250, 238, 212], [255, 216, 116]],
            [[250, 244, 226], [236, 234, 222], [255, 214, 120]],
        ][kind];
        let place = part.map(|p| run.map_or_else(|| p.place.clone(), |r| r.place_for(&sim.data, &say.art)));
        let goes = part.zip(run).and_then(|(_, r)| gifts::goes(&sim.data, r, &say.art));
        let map = part.and_then(|_| self.weapon_map(sim, fine, place.as_deref().unwrap_or(""), [[92, 62, 38], [70, 124, 116], [118, 62, 62], [90, 90, 90]][kind], (92.0 * q).max(40.0)));
        // It would wait in your sack: a patch with an arrow says so.
        let patch = goes.as_ref().filter(|g| g.waits).and_then(|_| part).map(|_| {
            let mut t = printed(110.0 * q, 110.0 * q, || {});
            fine.draw(&mut t, "sack", Held { turn: 0.2, lean: 0.35, near: 0.95, ..Default::default() });
            t
        });
        let waits = patch.is_some();
        let old = goes.as_ref().and_then(|g| g.off.as_ref()).filter(|_| !waits).and_then(|id| {
            let r = run?;
            sim.data.parts.get(&r.weapon)?.get(id)
        });
        let paper = printed(W * q, H * q, || {
            print.layer(&format!("real/tag_{kind}"), false, 0.0, 0.0, W * q, H * q, [255; 3], 1.0);
            let bold = |s: &str, y: f32, px: f32, f: Face, c: Rgb| {
                if kind > 0 {
                    middle(print, s, y + 2.5, px, f, [16, 6, 10], q);
                }
                middle(print, s, y, px, f, c, q);
            };
            let mut px = 66.0;
            px *= (490.0 / (print.width(&say.name, px * q, Face::Title) / q)).min(1.0);
            bold(&say.name, 594.0, px, Face::Title, title);
            let text = if say.much.is_empty() { say.text.clone() } else { format!("{} {}", say.much, say.text) };
            let mut px = 46.0;
            while px > 30.0 && wrapped(print, &text, px * q, 500.0 * q).len() as f32 * px > 122.0 {
                px -= 1.0;
            }
            let lines = wrapped(print, &text, px * q, 500.0 * q);
            for (i, l) in lines.iter().enumerate() {
                bold(l, 684.0 + (i as f32 - (lines.len() - 1) as f32 * 0.5) * px * 0.94, px, Face::Text, ink);
            }
            if let (Some(p), Some(t)) = (part, &map) {
                // Which weapon, where on it, and whether something is there already.
                let (w, h) = (300.0, 300.0 / LONG);
                let (tw, th) = (t.texture.width as f32, t.texture.height as f32);
                let to = ffi::Rectangle { x: 56.0 * q, y: (792.0 - h * 0.5) * q, width: w * q, height: h * q };
                unsafe { ffi::DrawTexturePro(t.texture, ffi::Rectangle { x: 0.0, y: 0.0, width: tw, height: -th }, to, ffi::Vector2 { x: 0.0, y: 0.0 }, 0.0, rgba([255; 3], 1.0)) };
                let under = old.map(|o| format!("replaces {}", o.name));
                if let Some(t) = &patch {
                    sack_patch(t, 556.0 * q, 806.0 * q, 74.0 * q);
                }
                let up = if under.is_some() { 13.0 } else { 0.0 };
                if let Some(t) = &under {
                    let px = 31.0 * (184.0 / (print.width(t, 31.0 * q, Face::Text) / q)).min(1.0);
                    print.write(t, 374.0 * q, (811.0 - px * 0.5) * q, px * q, Face::Text, ink, 1.0);
                }
                let place = place.as_deref().unwrap_or(&p.place);
                let mut px = if under.is_some() { 40.0 } else { 46.0 };
                px *= (if patch.is_some() { 104.0 } else { 204.0 } / (print.width(place, px * q, Face::Title) / q)).min(1.0);
                if kind > 0 {
                    print.write(place, 374.0 * q, (782.0 - up - px * 0.5 + 2.5) * q, px * q, Face::Title, [16, 6, 10], 1.0);
                }
                print.write(place, 374.0 * q, (782.0 - up - px * 0.5) * q, px * q, Face::Title, accent, 1.0);
            } else if !say.more.is_empty() {
                bold(&say.more, 790.0, 42.0, Face::Text, accent);
            }
            if part.is_some() {
                self.plate(print, say.rank, look, 852.0, q);
            }
        });
        map.map(drop_target);
        patch.map(drop_target);
        let side = (THING[2] - THING[0]) * q;
        let mut card = self.blank();
        drop_target(std::mem::replace(&mut card.paper, paper));
        drop_target(std::mem::replace(&mut card.figure, printed(side, side, || {})));
        Printed { look, solid, area: THING, form: Form::Bare, ..card }
    }
    /// Every block of a print that this rank gets, the black one last.
    fn blocks(&self, print: &Print, name: &str, rank: usize, colors: [Rgb; 3], [x, y, w, h]: [f32; 4]) {
        for (i, (file, under)) in [(1, true), (2, false), (2, true)].into_iter().take(rank + 1).enumerate() {
            print.layer(&format!("{name}_{file}"), under, x, y, w, h, colors[i], 1.0);
        }
        print.layer(&format!("{name}_1"), false, x, y, w, h, self.style.inks.line, 1.0);
    }
    /// A level-up as small as a stamp, with what you have of it.
    pub fn stamp(&self, hud: &Hud, art: &str, rank: usize, much: &str, [x, y, w, h]: [f32; 4]) {
        let Some(c) = self.style.levels.get(art) else { return };
        let (inks, print) = (&self.style.inks, hud.print);
        let colors = [c[0], c[1], inks.gold];
        let (e, paper) = (w * 0.05, inks.papers[rank]);
        rect(x, y, w, h, paper, 1.0);
        rect(x + e, y + e, w - e * 2.0, h - e * 2.0, inks.line, 1.0);
        let e = e * if rank == 2 { 1.4 } else { 1.7 };
        rect(x + e, y + e, w - e * 2.0, h - e * 2.0, if rank == 2 { inks.gold } else { paper }, 1.0);
        let e = w * 0.12;
        let (w1, h1) = (w - e * 2.0, (w - e * 2.0) * 0.966);
        rect(x + e, y + e, w1, h - e * 2.0, paper, 1.0);
        self.blocks(print, &format!("level_{art}"), rank, colors, [x + e, y + e, w1, h1]);
        let (s, d) = (w1 * 0.84, w1 * 0.07);
        let thing = format!("thing_{art}");
        print.layer(&format!("{thing}_3"), false, x + e + d, y + e + d * 0.8, s, s, paper, 1.0);
        self.blocks(print, &thing, rank, colors, [x + e + d, y + e + d * 0.8, s, s]);
        hud.fit_mid(much, x + w * 0.5, y + e + h1 + (h - e * 2.0 - h1) * 0.5 - w * 0.17, w1 - w * 0.04, w * 0.34, inks.number);
    }
    /// A level-up is a print with a block for ink and three for colours. A Worn one only has the first colour, a Fine
    /// one two, and a Royal one all of them, the last of them gold. tools/models/levels.py cuts the blocks.
    fn print_level(&self, print: &Print, say: &gifts::Words, rank: usize, colors: [Rgb; 3], q: f32) -> Printed {
        let inks = &self.style.inks;
        // Worn ones were printed with the last of the ink, on paper that lay in the sun.
        let (paper, colors) = if rank == 0 { (faded(inks.papers[0], 0.45, 0.86), colors.map(|c| faded(c, 0.62, 0.92))) } else { (inks.papers[rank], colors) };
        let border = self.style.ranks[rank].frame;
        let border = [border[0], border[1], inks.gold];
        let blocks = |name: &str, x: f32, y: f32, w: f32, h: f32| self.blocks(print, name, rank, if name.starts_with("level_frame") { border } else { colors }, [x, y, w, h]);
        let size = |r: [f32; 4]| ((r[2] - r[0]) * q, (r[3] - r[1]) * q);
        let (w, h) = size(SCENE);
        let scene = printed(w, h, || {
            rect(0.0, 0.0, w, h, paper, 1.0);
            blocks(&format!("level_{}", say.art), 0.0, 0.0, w, h);
        });
        let (w, h) = size(FIGURE);
        let figure = printed(w, h, || {
            let name = format!("thing_{}", say.art);
            print.layer(&format!("{name}_3"), false, 0.0, 0.0, w, h, paper, 1.0);
            blocks(&name, 0.0, 0.0, w, h);
        });
        let front = printed(W * q, H * q, || {
            let edge = format!("edge_{rank}");
            if rank == 2 {
                print.layer(&edge, true, 0.0, 0.0, W * q, H * q, inks.gold, 1.0);
            }
            print.layer("booklet", false, 6.0 * q, 6.0 * q, (W - 12.0) * q, (H - 12.0) * q, if rank == 2 { inks.gold } else { paper }, 1.0);
            // A Royal one has a second frame inside the first.
            let m = if rank == 2 { 9.0 } else { 0.0 };
            unsafe {
                ffi::BeginScissorMode(((PANEL[0] + m) * q) as i32, ((PANEL[1] + m) * q) as i32, ((PANEL[2] - PANEL[0] - m * 2.0) * q) as i32, ((PANEL[3] - PANEL[1] - m) * q) as i32);
                ffi::ClearBackground(rgba([0; 3], 0.0));
                ffi::EndScissorMode();
            }
            blocks(&format!("level_frame{rank}"), 0.0, 0.0, W * q, H * q);
            words(print, say, q, [599.0, 72.0, 0.0], [inks.words, inks.words, inks.number], None);
            // Everything outside of its outline is cut off.
            unsafe {
                ffi::EndBlendMode();
                ffi::rlSetBlendFactorsSeparate(0, 0x0302, 0, 0x0302, 0x8006, 0x8006);
                ffi::BeginBlendMode(7);
                print.layer(&edge, true, 0.0, 0.0, W * q, H * q, [255; 3], 1.0);
                ffi::EndBlendMode();
                ffi::rlSetBlendFactorsSeparate(0x0302, 0x0303, 1, 0x0303, 0x8006, 0x8006);
                ffi::BeginBlendMode(7);
            }
            print.layer(&edge, false, 0.0, 0.0, W * q, H * q, if rank == 0 { shade(paper, 0.62) } else { inks.line }, 1.0);
            self.plate(print, say.rank, rank, 850.0, q);
        });
        let still = Behind { scene: String::new(), colors: [paper; 2], turn: 0.0, wave: 0.0 };
        Printed { paper: front, scene, figure, behind: still, look: rank, shine: rank, level: true, solid: None, area: FIGURE, form: Form::Card, swing: Default::default() }
    }
    fn blank(&self) -> Printed {
        let none = || printed(4.0, 4.0, || {});
        Printed { paper: none(), scene: none(), figure: none(), behind: self.style.behind(""), look: 0, shine: 0, level: false, solid: None, area: FIGURE, form: Form::Card, swing: Default::default() }
    }

    /// One layer, as a grid so that it can lean.
    fn sheet(&self, t: &ffi::RenderTexture2D, area: [f32; 4], z: f32, p: &Pose, mirrored: bool, c: ffi::Color) {
        self.part(t, area, 0.0, z, p, mirrored, c)
    }
    /// The same, but only from this far down.
    #[allow(clippy::too_many_arguments)]
    fn part(&self, t: &ffi::RenderTexture2D, area: [f32; 4], top: f32, z: f32, p: &Pose, mirrored: bool, c: ffi::Color) {
        const N: usize = 8;
        unsafe {
            ffi::rlSetTexture(t.texture.id);
            ffi::rlBegin(7);
            ffi::rlColor4ub(c.r, c.g, c.b, c.a);
            for j in 0..N {
                for i in 0..N {
                    ffi::rlCheckRenderBatchLimit(4);
                    for (a, b) in [(0, 0), (0, 1), (1, 1), (1, 0)] {
                        let (u, v) = ((i + a) as f32 / N as f32, (j + b) as f32 / N as f32);
                        let (x, y) = p.at(area[0] + (area[2] - area[0]) * u, area[1] + (area[3] - area[1]) * v, z);
                        // They are stored upside down.
                        ffi::rlTexCoord2f(if mirrored { 1.0 - u } else { u }, (1.0 - v) * (1.0 - top));
                        ffi::rlVertex2f(x, y);
                    }
                }
            }
            ffi::rlEnd();
            ffi::rlSetTexture(0);
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn pass(&self, layer: f32, card: &Printed, p: &Pose, flash: f32, seed: f32, draw: impl FnOnce()) {
        let s = &self.program;
        s.set("layer", &[layer]);
        s.set("rank", &[card.shine as f32]);
        s.set("time", &[self.time + seed]);
        s.set("tilt", &[p.turn.sin(), p.lean.sin()]);
        s.set("metal", &if card.level { self.style.inks.gold } else { self.style.ranks[card.look.min(4)].metal }.map(|c| c as f32 / 255.0));
        s.set("level", &[card.level as u8 as f32]);
        s.set("turn", &[card.behind.turn]);
        s.set("wave", &[card.behind.wave]);
        s.set("flash", &[flash]);
        unsafe {
            ffi::BeginShaderMode(s.raw);
            draw();
            ffi::EndShaderMode();
        }
    }
    fn draw_card(&self, card: &Printed, p: &Pose, lift: f32, flash: f32, alpha: f32, seed: f32) {
        let Some(back) = &self.back else { return };
        let whole = [0.0, 0.0, W, H];
        let white = rgba([255; 3], alpha);
        unsafe {
            // Turned around, the corners go the other way.
            ffi::rlDrawRenderBatchActive();
            ffi::rlDisableBackfaceCulling();
            ffi::BeginBlendMode(5);
        }
        let far = (12.0 + lift * 34.0) * p.size;
        if card.form == Form::Bare {
            // The tag stays where you can read it, whatever the thing does.
            let flat = Pose { turn: if p.turn.abs() < 1.0 { p.turn * 0.5 } else { 0.0 }, lean: p.lean * 0.5, ..*p };
            let down = |p: &Pose, k: f32| Pose { x: p.x + 7.0 * k * p.size, y: p.y + 10.0 * k * p.size, ..*p };
            let still = Pose { turn: 0.0, lean: 0.0, ..*p };
            // On the bench it lies there, so nothing comes down from above.
            let from = 400.0;
            let tag = [0.0, from, W, H];
            self.pass(3.0, card, p, 0.0, seed, || self.part(&card.paper, tag, from / H, 0.0, &down(&flat, 1.0), false, rgba(INK, 0.5 * alpha)));
            self.pass(3.0, card, p, 0.0, seed, || self.sheet(&card.figure, card.area, 0.0, &down(&still, 1.6 + lift * 2.0), false, rgba(INK, 0.5 * alpha)));
            self.pass(4.0, card, p, flash, seed, || self.part(&card.paper, tag, from / H, 0.0, &flat, false, white));
            self.pass(4.0, card, p, flash, seed, || self.sheet(&card.figure, card.area, -20.0, &still, false, white));
            unsafe {
                ffi::EndBlendMode();
                ffi::rlDrawRenderBatchActive();
                ffi::rlEnableBackfaceCulling();
            }
            return;
        }
        if card.form == Form::Name {
            let flat = Pose { turn: if p.turn.abs() < 1.0 { p.turn * 0.5 } else { 0.0 }, lean: p.lean * 0.5, ..*p };
            let down = Pose { x: flat.x + 8.0 * p.size, y: flat.y + 12.0 * p.size, ..flat };
            self.pass(3.0, card, p, 0.0, seed, || self.sheet(&card.paper, card.area, 0.0, &down, false, rgba(INK, 0.5 * alpha)));
            self.pass(4.0, card, p, flash, seed, || self.sheet(&card.paper, card.area, 0.0, &flat, false, white));
            self.draw_charm(card, p, lift, flash, alpha, seed);
        }
        if card.form == Form::Sideways {
            let under = Pose { x: p.x + far * 0.7, y: p.y + far, ..*p };
            self.pass(3.0, card, p, 0.0, seed, || self.sheet(&card.paper, card.area, 0.0, &under, false, rgba(INK, (0.55 - lift * 0.15) * alpha)));
            let away = p.turn.cos() < 0.0;
            self.pass(4.0, card, p, flash, seed, || self.sheet(if away { &card.scene } else { &card.paper }, card.area, 0.0, p, away, white));
            self.draw_charm(card, p, lift, flash, alpha, seed);
        }
        if matches!(card.form, Form::Sideways | Form::Name) {
            unsafe {
                ffi::EndBlendMode();
                ffi::rlDrawRenderBatchActive();
                ffi::rlEnableBackfaceCulling();
            }
            return;
        }
        let under = Pose { x: p.x + far * 0.7, y: p.y + far, ..*p };
        let shape = if card.form == Form::Card { back } else { &card.paper };
        self.pass(3.0, card, p, 0.0, seed, || self.sheet(shape, whole, 0.0, &under, false, rgba(INK, (0.55 - lift * 0.15) * alpha)));
        if p.turn.cos() < 0.0 {
            // The back of wood and cloth is just darker.
            let tint = if card.form == Form::Card { white } else { rgba([92, 78, 78], alpha) };
            self.pass(if card.form == Form::Card { 2.0 } else { 6.0 }, card, p, flash, seed, || self.sheet(shape, whole, 0.0, p, true, tint));
        } else if card.form == Form::Altar {
            // Deep, so it moves a lot when the card leans. The frame throws its shadow inside.
            self.pass(1.0, card, p, flash, seed, || self.sheet(&card.scene, NICHE, 64.0, p, false, white));
            let shade = Pose { x: p.x + 16.0 * p.size, y: p.y + 24.0 * p.size, ..*p };
            unsafe { ffi::rlDrawRenderBatchActive() };
            self.pass(3.0, card, p, 0.0, seed, || self.sheet(&card.paper, [0.0, 0.0, W, 600.0], 50.0, &shade, false, rgba(INK, 0.55 * alpha)));
            let k = 1.0 + lift * 0.7;
            let deep = Pose { x: p.x + 24.0 * k * p.size, y: p.y + 30.0 * k * p.size, ..*p };
            self.pass(3.0, card, p, 0.0, seed, || self.sheet(&card.figure, card.area, 40.0, &deep, false, rgba(INK, 0.5 * alpha)));
            self.pass(4.0, card, p, flash, seed, || self.sheet(&card.paper, whole, 0.0, p, false, white));
            let near = Pose { x: p.x + 12.0 * k * p.size, y: p.y + 16.0 * k * p.size, ..*p };
            self.pass(3.0, card, p, 0.0, seed, || self.sheet(&card.figure, card.area, -4.0, &near, false, rgba(INK, 0.4 * alpha)));
            self.pass(4.0, card, p, flash, seed, || self.sheet(&card.figure, card.area, -34.0 - lift * 26.0, p, false, white));
        } else if card.form == Form::Patch {
            self.pass(4.0, card, p, flash, seed, || self.sheet(&card.paper, whole, 0.0, p, false, white));
            if card.solid.is_some() {
                let shade = Pose { x: p.x + 7.0 * p.size, y: p.y + 9.0 * p.size, ..*p };
                self.pass(3.0, card, p, 0.0, seed, || self.sheet(&card.figure, card.area, 0.0, &shade, false, rgba(INK, 0.55 * alpha)));
                self.pass(4.0, card, p, flash, seed, || self.sheet(&card.figure, card.area, -14.0, p, false, white));
            }
        } else {
            self.pass(1.0, card, p, flash, seed, || self.sheet(&card.scene, SCENE, 34.0, p, false, white));
            let shade = Pose { x: p.x + 11.0 * p.size, y: p.y + 14.0 * p.size, ..*p };
            if card.solid.is_none() {
                self.pass(3.0, card, p, 0.0, seed, || self.sheet(&card.figure, card.area, 10.0, &shade, false, rgba(INK, 0.5 * alpha)));
            }
            self.pass(0.0, card, p, flash, seed, || self.sheet(&card.paper, whole, 0.0, p, false, white));
            let z = -26.0 - lift * 26.0;
            if card.solid.is_some() {
                // It hangs in front of the whole card, so its shadow falls on the frame too.
                let k = 1.0 + lift * 0.7;
                let shade = Pose { x: p.x + 15.0 * k * p.size, y: p.y + 20.0 * k * p.size, ..*p };
                self.pass(3.0, card, p, 0.0, seed, || self.sheet(&card.figure, card.area, -4.0, &shade, false, rgba(INK, 0.55 * alpha)));
                self.pass(4.0, card, p, flash, seed, || self.sheet(&card.figure, card.area, z, p, false, white));
            } else {
                self.pass(2.0, card, p, flash, seed, || self.sheet(&card.figure, card.area, z, p, false, white));
            }
        }
        unsafe {
            ffi::EndBlendMode();
            ffi::rlDrawRenderBatchActive();
            ffi::rlEnableBackfaceCulling();
        }
    }

    /// How far the street steps back while there is something to choose: out of focus, and darker.
    pub fn hush(&self, feel: &Feel) -> [f32; 2] {
        let k = if self.smith.open { (self.smith.age * 7.0).min(1.0) } else if self.cards.is_empty() { 0.0 } else { (self.age * 7.0).min(1.0) };
        [feel.get("behind", "blur") * k, (1.0 - feel.get("behind", "dark")) * k]
    }
    /// Draws them all. Gives the one that was clicked.
    pub fn draw(&mut self, hud: &Hud, c: &Controls, mouse: (f32, f32), sim: &Sim, click: bool, dt: f32) -> Option<Choice> {
        if self.smith.open {
            return self.smith.draw(hud, c, mouse, sim).map(Choice::Work);
        }
        let n = self.cards.len();
        let mut clicked = None;
        if n > 0 {
            clicked = self.choose(hud, c, mouse, sim, click, dt);
        }
        let (sx, sy, side) = self.sack_at;
        if n == 0 && self.sack.swallows() {
            self.sack.draw(hud, sim, sx, sy, side);
        }
        // The one you took goes to your hands or into your sack, the others fall off the string.
        for l in &self.leaving {
            let t = l.age;
            let mut p = l.from;
            if l.chosen {
                let up = (t / 0.16).min(1.0);
                let go = ((t - 0.16) / 0.34).clamp(0.0, 1.0);
                let g = go * go * (3.0 - 2.0 * go);
                p.size *= (1.0 + 0.12 * (up * std::f32::consts::PI * 0.5).sin()) * (1.0 - g * 0.85);
                let (tx, ty) = if self.sack.swallows() { (sx, sy - side * 0.40) } else { (hud.w * 0.66, hud.h * 1.05) };
                p.x += (tx - p.x) * g;
                p.y += (ty - p.y) * g - hud.px(10.0) * up * (1.0 - go);
                p.turn = g * 1.2;
                p.roll = g * 0.5;
                self.draw_card(&l.card, &p, 1.0, (1.0 - (t / 0.22).min(1.0)).powi(2) * 0.85, 1.0 - (go - 0.8).max(0.0) * 5.0, 0.0);
            } else {
                p.y += hud.h * (t * t * 4.6 - t * 0.35);
                p.x += l.side * hud.px(90.0) * t;
                p.roll += l.side * t * 1.3;
                p.lean += t * 1.6;
                self.draw_card(&l.card, &p, 0.3, 0.0, 1.0, 0.0);
            }
        }
        clicked
    }

    /// The leather, and your weapon in its pocket. `over` is the part you point at.
    fn draw_bench(&self, hud: &Hud, mouse: (f32, f32), y: f32, deep: f32, open: f32) {
        let Some(b) = &self.bench else { return };
        unsafe { ffi::BeginScissorMode(0, 0, (open * hud.w) as i32, hud.h as i32) };
        for (d, c, a) in [(hud.px(12.0), INK, 0.6), (0.0, [255; 3], 1.0)] {
            hud.print.layer("real/roll", false, 0.0, y + d, hud.w, deep, c, a);
        }
        let tall = deep * 0.285;
        let (mx, my) = (hud.w * 0.475, y + deep * 0.802);
        hud.thing(&b.picture, mx, my, tall * WIDE, tall, 1.0);
        unsafe { ffi::EndScissorMode() };
        self.draw_on(hud, b, [mx - tall * WIDE * 0.5, my - tall * 0.5, tall * WIDE, tall], y + deep, mouse, ((open - 0.8) * 5.0).max(0.0));
    }
    /// What is on your weapon: a name under every place, with a line to it. Point at one and it tells what it does.
    fn draw_on(&self, hud: &Hud, b: &Bench, [x, y, w, h]: [f32; 4], edge: f32, mouse: (f32, f32), a: f32) {
        let q = |v: f32| hud.px(v);
        let (big, small) = (q(18.0), q(13.0));
        let wide: Vec<f32> = b.on.iter().map(|o| hud.print.width(o.name.as_deref().unwrap_or(""), big, Face::Title).max(hud.print.width(&o.place, small, Face::Text)).max(q(44.0))).collect();
        // Every name under its place, but never over another one.
        let mut at: Vec<f32> = b.on.iter().map(|o| x + o.at[0] * w).collect();
        spread(&mut at, &wide, q(26.0), (q(12.0), hud.w - q(12.0)));
        let top = edge + q(9.0);
        for (i, o) in b.on.iter().enumerate() {
            let near = mouse.1 > top - q(4.0) && mouse.1 < top + q(36.0) && (mouse.0 - at[i]).abs() < wide[i] * 0.5 + q(8.0);
            let hot = o.lit || near && !o.text.is_empty();
            let c = if hot { [255, 214, 110] } else { [214, 190, 150] };
            let (px, py) = (x + o.at[0] * w, y + o.at[1] * h);
            // Down from the place, and over to its name when that had to move.
            let turn = edge - q(5.0);
            for (d, c, t, k) in [(q(1.2), INK, 2.6, 0.6), (0.0, c, 1.3, if hot { 1.0 } else { 0.6 })] {
                stroke(px + d, py + d, px + d, turn + d, q(t), c, k * a);
                stroke(px + d, turn + d, at[i] + d, top - q(1.0) + d, q(t), c, k * a);
            }
            disc(px, py, q(4.6), INK, 0.85 * a);
            disc(px, py, q(3.2), c, a);
            if o.name.is_none() {
                disc(px, py, q(2.0), INK, a);
            }
            // An empty place only says what it's for.
            let under = if o.new { format!("{}, if you take it", o.place) } else if o.stays { format!("{}, stays on", o.place) } else { o.place.clone() };
            let quiet = if o.name.is_some() || hot { [206, 184, 150] } else { [160, 140, 120] };
            hud.print.write(&under, at[i] - hud.print.width(&under, small, Face::Text) * 0.5, top, small, Face::Text, quiet, a);
            if let Some(name) = &o.name {
                hud.print.write(name, at[i] - hud.print.width(name, big, Face::Title) * 0.5, top + q(14.0), big, Face::Title, if hot { c } else { PAPER }, a);
            }
            if near && !o.text.is_empty() {
                let lines = wrapped(hud.print, &o.text, q(14.0), q(300.0));
                let long = lines.iter().map(|l| hud.print.width(l, q(14.0), Face::Text)).fold(0.0, f32::max) + q(24.0);
                let tall = lines.len() as f32 * q(14.3) + q(13.0);
                let (lx, ly) = ((at[i] - long * 0.5).max(q(8.0)), top - q(5.0) - tall);
                hud.print.surface("block", lx + q(2.0), ly + q(3.0), long, tall, q(7.0), INK, 0.6 * a);
                hud.print.surface("block", lx, ly, long, tall, q(7.0), [236, 222, 188], a);
                for (i, l) in lines.iter().enumerate() {
                    hud.print.write(l, lx + q(12.0), ly + q(5.0) + i as f32 * q(14.3), q(14.0), Face::Text, INK, a);
                }
            }
        }
    }
    /// The planks of a stall. Everything lies on them.
    /// The card that lies in this place, counted from the left. Its key is always the same one.
    pub fn at_place(&self, place: usize) -> Option<usize> {
        self.places.iter().position(|p| *p == place)
    }
    fn draw_table(&self, hud: &Hud, y: f32, deep: f32) {
        for (d, c, a) in [(hud.px(12.0), INK, 0.6), (0.0, [255; 3], 1.0)] {
            hud.print.layer("real/counter", false, 0.0, y + d, hud.w, deep, c, a);
        }
    }
    fn choose(&mut self, hud: &Hud, c: &Controls, mouse: (f32, f32), sim: &Sim, click: bool, dt: f32) -> Option<Choice> {
        let (n, age) = (self.cards.len(), self.age);
        let bench = self.bench.is_some();
        // Things that aren't cards lie on something: parts on your leather, everything else on the planks of a stall.
        let table = !bench && (self.ask == Ask::Stall || self.picks.parts && self.cards.iter().any(|c| matches!(c.what, Thing::Part(_))));
        let lies = bench || table;
        // It goes from one side of the screen to the other.
        let deep = (hud.w * 1.6 / 3.6).min(hud.h * if table { 0.735 } else { 0.77 });
        let floor = hud.h * if table { 0.115 } else { 0.108 };
        let room = hud.px(200.0 * H / W);
        // An item's card lies on its side, so it takes more of the string.
        let selling = self.ask == Ask::Stall;
        let all = if selling { &self.stall } else { &self.cards };
        let slots: Vec<f32> = all.iter().map(|c| if matches!(c.what, Thing::Item(_) | Thing::Hook | Thing::Drink | Thing::Candles) { items::ROOM } else { 1.0 }).collect();
        let many: f32 = slots.iter().sum();
        let k = if bench {
            (deep * 0.655 / room).min(hud.w * 0.92 / (many * hud.px(200.0)))
        } else if table {
            (deep * 0.715 / room).min(hud.w * 0.94 / (many * hud.px(210.0)))
        } else {
            (hud.w / (hud.px(200.0) * many + hud.px(22.0) * slots.len() as f32 + hud.px(24.0))).min(1.0)
        };
        // Something rare is alone, so it can be larger.
        let k = if self.ask == Ask::Found && !lies { k * if n == 1 { 1.24 } else { 1.0 } } else { k };
        let (wide, high) = (hud.px(200.0) * k, room * k);
        let gap = if lies { ((hud.w * 0.92 - many * wide) / slots.len() as f32).clamp(0.0, hud.px(if bench { 64.0 } else { 40.0 })) } else { hud.px(20.0) * k };
        let line = if bench {
            floor + deep * 0.035
        } else if table {
            floor + deep * 0.44 - high * 0.5
        } else {
            hud.h * 0.50 - high * 0.5
        };
        let run = sim.run.as_ref();
        let title = match &self.ask {
            Ask::LevelUp => "Choose one".to_string(),
            Ask::Door(DoorKind::Part) => "Take a part".into(),
            Ask::Door(DoorKind::Mask) => "Something for your belt".into(),
            Ask::Door(_) => "Take one".into(),
            Ask::Swap(new) => {
                let name = run.and_then(|r| sim.data.parts.get(&r.weapon)?.get(new)).map_or(new, |p| &p.name);
                format!("What comes off for the {name}?")
            }
            Ask::Found => "Look what was in here".into(),
            Ask::Stall => "What do you need?".into(),
            Ask::Boss | Ask::Small => "Take what they left behind".into(),
            Ask::Smith => "Put one on or take one off".into(),
        };
        // Pointing at a part says what happens to it.
        let part = self.at.or(self.over).filter(|_| self.ask != Ask::Smith).and_then(|i| if let Thing::Part(id) = &self.cards.get(i)?.what { Some(id) } else { None });
        let told = part.zip(run).and_then(|(id, r)| {
            let name = |id: &str| sim.data.parts.get(&r.weapon).and_then(|a| a.get(id)).map_or(id.to_string(), |p| p.name.clone());
            let g = gifts::goes(&sim.data, r, id)?;
            // The sack shows that itself.
            if g.waits || g.taken.is_some() {
                return None;
            }
            let mut t = match (&g.taken, &g.off) {
                (_, Some(old)) => format!("Goes on your weapon. {} goes into your sack", name(old)),
                _ if g.asks => "Goes on your weapon. You choose what comes off".into(),
                _ => format!("Goes straight on your weapon: {}", g.place),
            };
            if let Some(o) = &g.lost {
                t += &format!(". Your sack is full: {} is lost", name(o));
            }
            Some((t, g.lost.is_some()))
        });
        let size = if title.len() > 24 || lies { 3 } else { 4 };
        let top = if lies { (floor * 0.5 - hud.px(13.0)).max(hud.px(4.0)) } else { (line - hud.px(86.0)).max(hud.px(6.0)) };
        match &told {
            Some((t, bad)) if self.ask != Ask::Stall => hud.say_mid(t, hud.w * 0.5, top + hud.px(5.0), 2, if *bad { RED } else { [255, 214, 110] }),
            _ => hud.say_mid(&title, hud.w * 0.5, top, size, PAPER),
        };
        let teeth = run.map_or(0, |r| r.teeth);
        if self.ask == Ask::Stall {
            hud.teeth(hud.w * 0.5 + hud.width(&title, size) * 0.5 + hud.px(42.0), top + hud.px(20.0), teeth, true);
        }
        let sag = |x: f32| line - hud.px(16.0) + (1.0 - (x / hud.w * 2.0 - 1.0).powi(2)) * hud.px(16.0);
        // How far it is rolled out.
        let open = if bench { 1.0 - (1.0 - (age / 0.42).min(1.0)).powi(3) } else { 1.0 };
        if bench {
            self.draw_bench(hud, mouse, floor, deep, open);
        } else if table {
            self.draw_table(hud, floor, deep);
        } else {
            hud.string(&sag);
        }
        let x0 = hud.w * 0.5 - (wide * many + gap * (slots.len() - 1) as f32) * 0.5;
        let places = self.places.clone();
        // Where the card with this number lies.
        let middle = |i: usize| x0 + { let i = places[i]; i as f32 * gap + (slots[..i].iter().sum::<f32>() + slots[i] * 0.5) * wide };
        // Arrows only point at a card. Taking it is another button.
        let step = c.nudge.0 + unsafe { ffi::IsKeyPressed(262) as i32 - ffi::IsKeyPressed(263) as i32 };
        if step != 0 && age > READY * 0.5 {
            self.at = Some(match self.at.or(self.over) {
                Some(i) => (i as i32 + step).rem_euclid(n as i32) as usize,
                None => if step > 0 { 0 } else { n - 1 },
            });
            self.last = mouse;
        }
        if (mouse.0 - self.last.0).hypot(mouse.1 - self.last.1) > hud.px(3.0) {
            self.at = None;
            self.last = mouse;
        }
        let points = self.at.is_some();
        let over = self.at.or((0..n).filter(|_| !c.on_pad).find(|&i| age > READY && (mouse.0 - middle(i)).abs() < wide * slots[places[i]] * 0.5 && mouse.1 > line - hud.px(16.0) && mouse.1 < line + high));
        if over != self.over {
            if over.is_some() {
                self.sounds.push(("hover", 1.0, NOTES[over.unwrap_or(0).min(4)]));
            }
            self.over = over;
        }
        self.poses = (0..n)
            .map(|i| {
                let on = over == Some(i);
                let top = if lies { line } else { sag(middle(i)) };
                let ease = 1.0 - (-dt * 14.0).exp();
                let want = if on && !points {
                    ((mouse.0 - middle(i)) / wide * 0.62, -(mouse.1 - line - high * 0.5) / high * 0.62)
                } else {
                    let t = self.time + places[i] as f32 * 1.9;
                    ((t * 0.9).sin() * 0.055, (t * 0.7 + 1.0).sin() * 0.035)
                };
                let l = &mut self.lean[i];
                l.0 += (want.0 - l.0) * ease;
                l.1 += (want.1 - l.1) * ease;
                self.lift[i] += (on as u8 as f32 - self.lift[i]) * ease;
                // They fall one after another, swing until they hang still, and turn around.
                let t = (age - i as f32 * 0.05).max(0.0);
                let fall = if lies { 0.0 } else { (1.0 - t * 7.0).max(0.0).powi(2) * hud.h * 0.8 };
                let still = [-1.1, 0.8, -0.5, 1.2, -0.9][places[i] % 5] * (1.0 - self.lift[i]);
                if lies {
                    // It lies there, a little crooked, until you pick it up.
                    let roll = ([-2.4, 1.6, -1.2, 2.2, -1.8][places[i] % 5] * (1.0 - self.lift[i] * 0.8) as f32).to_radians();
                    let size = wide / W * (1.0 + 0.07 * self.lift[i]);
                    return Pose { x: middle(i), y: top + high * 0.5 - self.lift[i] * high * 0.03, size, turn: l.0 + (1.0 - ((age - 0.1) / 0.5).clamp(0.0, 1.0)).powi(3) * 1.1, lean: l.1, roll };
                }
                let swing = ((t * 13.0).sin() * (-t * 5.0).exp() * 7.0 + still).to_radians();
                let f = ((age - turns(i)) / 0.24).clamp(0.0, 1.0);
                let f = f * f * (3.0 - 2.0 * f);
                let size = wide / W * (1.0 + 0.09 * self.lift[i] + 0.05 * (f * std::f32::consts::PI).sin());
                // It hangs from its upper edge.
                let down = high * 0.5 * size * W / wide;
                Pose {
                    x: middle(i) - swing.sin() * down,
                    // Up a little, so it never covers its key.
                    y: top + hud.px(2.0) - fall + swing.cos() * down - if matches!(self.printed.get(i), Some(c) if c.form == Form::Name) { 0.0 } else { self.lift[i] * high * 0.085 },
                    size,
                    turn: l.0 + (1.0 - f) * std::f32::consts::PI,
                    lean: l.1,
                    roll: swing,
                }
            })
            .collect();
        let mut order: Vec<usize> = (0..self.printed.len()).collect();
        order.sort_by(|a, b| self.lift[*a].total_cmp(&self.lift[*b]));
        for i in order {
            let p = self.poses[i];
            let seen = if bench { ((open * hud.w - middle(i)) / hud.px(60.0)).clamp(0.0, 1.0) } else if table { ((age - i as f32 * 0.05) * 9.0).clamp(0.0, 1.0) } else { 1.0 };
            if seen <= 0.0 {
                continue;
            }
            let card = &self.printed[i];
            if card.form == Form::Bare && card.look > 0 && matches!(self.cards[i].what, Thing::Part(_)) {
                // Better things shine on what they lie on.
                let (x, y) = p.at(W * 0.5, 262.0, 0.0);
                let (c, a) = [([0; 3], 0.0), ([66, 176, 160], 0.34), ([255, 190, 70], 0.50)][card.look];
                glow(x, y, wide * (0.62 + 0.08 * self.lift[i]), c, a * seen);
            }
            self.draw_card(card, &p, self.lift[i], 0.0, seen, places[i] as f32 * 1.7);
            if !lies {
                let sideways = card.form == Form::Sideways;
                for x in if sideways { &[-2.0, 642.0][..] } else { &[W * 0.5] } {
                    let (x, y) = p.at(*x, 10.0, -10.0);
                    // Where the string is, not where the card would like to be.
                    hud.pin(x, if sideways { y.min(sag(x) + hud.px(5.0)).max(sag(x) - hud.px(1.0) - self.lift[i] * high * 0.1) } else { y }, k);
                }
            }
            // The key for it. On the stall next to what it costs, on the edge of the cloth.
            let a = ((age - READY) * 6.0).clamp(0.0, 1.0);
            let price = self.cards[i].price;
            let ends = if table { floor + deep * 0.880 } else { line + high + hud.px(27.0) * k };
            if table && price > 0 {
                let w = hud.px(82.0);
                hud.block(middle(i) - w * 0.5, ends - hud.px(16.0), w, hud.px(32.0), INK, 0.9 * a);
            }
            if price > 0 && age > READY {
                hud.teeth(middle(i) + if c.on_pad && self.over != Some(i) { 0.0 } else { hud.px(16.0) }, ends, price, price <= teeth);
            }
            let key = if !c.on_pad { c.name(&format!("card{}", places[i] + 1)) } else if self.over == Some(i) { "A".into() } else { continue };
            let (r, y) = if bench { (hud.px(15.0), p.at(66.0, 590.0, 0.0).1) } else if table { (hud.px(13.5), ends) } else { (hud.px(19.0) * k, ends) };
            let mid = if bench { p.at(66.0, 590.0, 0.0).0 } else { middle(i) } - if price > 0 { hud.px(24.0) } else { 0.0 };
            let paper = if self.over == Some(i) { [255, 214, 110] } else { [206, 190, 156] };
            hud.print.layer("card_medal", true, mid - r, y - r, r * 2.0, r * 2.0, paper, a);
            hud.print.layer("card_medal", false, mid - r, y - r, r * 2.0, r * 2.0, INK, a);
            let mut px = r * 1.05;
            let w = hud.print.width(&key, px, Face::Text);
            if w > r * 1.25 {
                px *= r * 1.25 / w;
            }
            let w = hud.print.width(&key, px, Face::Text);
            hud.print.write(&key, mid - w * 0.5, y - px * 0.52, px, Face::Text, INK, a);
        }
        if lies {
            let side = hud.px(118.0);
            // Next to your weapon. On the stall, in the corner.
            let (x, y) = if bench { (hud.w * 0.85, floor + deep * 0.80) } else { (hud.w - hud.px(74.0), hud.h - hud.px(98.0)) };
            self.sack_at = (x, y, side);
            self.sack.draw(hud, sim, x, y, side);
        }
        if bench {
            // What is still rolled up, on its way to the side.
            let (rw, x) = (deep * 190.0 / 747.0, open * (hud.w - deep * 0.10));
            let turn = if open < 1.0 { 1.0 } else { 0.92 };
            for (d, c, a) in [(0.10, INK, 0.5), (0.0, [255; 3], 1.0)] {
                hud.print.layer("real/rolled", false, x - rw * 0.5 + d * rw, floor + d * rw * 0.6, rw * turn, deep, c, a);
            }
        }
        // What this one costs you, next to the title: under the cards are their keys.
        if let (Ask::Door(DoorKind::Cursed), Some(r)) = (&self.ask, run) && let Some(c) = r.curse {
            let act = format!("until you leave {}", sim.data.run.act[r.place().act].name);
            let at = [hud.w * 0.80, hud.px(18.0)];
            hud.curse_ribbon(c, &act, at, at, ((age - 0.35) * 5.0).clamp(0.0, 1.0), 0.0);
        }
        // Everything but a level-up can stay where it is.
        let mut leaves = false;
        if self.ask != Ask::LevelUp && age > READY {
            let what = match self.ask {
                Ask::Swap(_) => "keep them, the new one goes into your sack",
                Ask::Stall => "that's all",
                _ => "leave it",
            };
            let key = if self.ask == Ask::Stall && !c.on_pad { "Esc".to_string() } else { c.name("leave") };
            let t = format!("{key}   {what}");
            let (w, y) = (hud.width(&t, 1), hud.h - hud.px(20.0));
            let on = !c.on_pad && (mouse.0 - hud.w * 0.5).abs() < w * 0.5 + hud.px(12.0) && (mouse.1 - y - hud.px(7.0)).abs() < hud.px(14.0);
            hud.say_mid(&t, hud.w * 0.5, y, 1, if on { [255, 214, 110] } else { PAPER });
            leaves = c.hit("leave") || on && click;
        }
        // You were shooting a moment ago. A click only counts when you meant this card.
        if age > 0.15 {
            let from = *self.mouse.get_or_insert(mouse);
            self.moved |= (mouse.0 - from.0).hypot(mouse.1 - from.1) > hud.px(6.0);
        }
        let take = points && age > READY && unsafe { ffi::IsKeyPressed(257) || ffi::IsGamepadButtonPressed(0, 7) };
        if leaves {
            return Some(Choice::Leave);
        }
        over.filter(|_| take || click && !points && (self.moved || age > 1.0)).map(Choice::Card)
    }
}

fn landed(i: usize) -> f32 {
    i as f32 * 0.05 + 0.13
}
/// When a card starts to turn around.
fn turns(i: usize) -> f32 {
    0.2 + i as f32 * 0.06
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_left_on_the_stall_keeps_its_place() {
        let card = |rank: usize, price: u32| Card { what: Thing::Drink, rank, price };
        let all = [card(0, 20), card(1, 45), card(0, 20), card(2, 80)];
        let left = |gone: &[usize]| all.iter().enumerate().filter(|c| !gone.contains(&c.0)).map(|c| c.1.clone()).collect::<Vec<_>>();
        assert_eq!(places(&all, &left(&[])), Some(vec![0, 1, 2, 3]));
        assert_eq!(places(&all, &left(&[1])), Some(vec![0, 2, 3]));
        assert_eq!(places(&all, &left(&[1, 3])), Some(vec![0, 2]));
        // Another stall has other things.
        assert_eq!(places(&all, &[card(1, 45), card(1, 46)]), None);
    }
}
