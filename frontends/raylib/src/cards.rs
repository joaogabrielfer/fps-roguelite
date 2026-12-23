//! The level-up: cards that fall onto a string face down, turn around, and lean towards the mouse.
//! Every card is printed once, in layers. The layers stand at different depths, so they move against each other.

use crate::controls::Controls;
use crate::gfx::{Program, Rgb, hex, rect, rgba, shade};
use crate::hud::{BLOOD, Hud, INK, PAPER};
use crate::print::{Face, Print};
use raylib::ffi;
use sim::Sim;
use sim::data::DoorKind;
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
/// When the cards can be chosen, in seconds.
pub const READY: f32 = 0.45;

/// What you did with the cards.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Choice {
    Card(usize),
    Leave,
}

#[derive(Clone, Default)]
struct Rank {
    paper: Rgb,
    metal: Rgb,
    plate: Rgb,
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
        let rank = |v: Option<&Value>| Rank { paper: col(v, "paper"), metal: col(v, "metal"), plate: col(v, "plate") };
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
    /// The name of the inks for level-ups.
    inks: String,
    back: Option<ffi::RenderTexture2D>,
    printed: Vec<Printed>,
    cards: Vec<Card>,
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
    /// Name, volume and pitch of what should be heard now.
    pub sounds: Vec<(&'static str, f32, f32)>,
}

fn drop_target(t: ffi::RenderTexture2D) {
    unsafe { ffi::UnloadRenderTexture(t) }
}
impl Printed {
    pub fn drop(self) {
        drop_target(self.paper);
        drop_target(self.scene);
        drop_target(self.figure);
    }
}

/// Draws on a new, empty picture. What comes out has its colours already multiplied by how solid they are.
fn printed(w: f32, h: f32, draw: impl FnOnce()) -> ffi::RenderTexture2D {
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
fn wrapped(print: &Print, text: &str, px: f32, wide: f32) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for w in text.split(' ') {
        match out.last_mut() {
            Some(l) if print.width(&format!("{l} {w}"), px, Face::Text) <= wide => *l = format!("{l} {w}"),
            _ => out.push(w.into()),
        }
    }
    out
}

/// Writes something in the middle of a card.
fn middle(print: &Print, s: &str, y: f32, px: f32, f: Face, c: Rgb, q: f32) {
    print.write(s, W * 0.5 * q - print.width(s, px * q, f) * 0.5, (y - px * 0.5) * q, px * q, f, c, 1.0)
}
/// The words of a card: its name at this height and this large, what it does, and what else there is to say.
fn words(print: &Print, say: &gifts::Words, q: f32, name: [f32; 2], [title, ink, number]: [Rgb; 3], quiet: Option<Rgb>) {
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
    let body = 43.0;
    let (y, big) = (if say.more.is_empty() { 712.0 } else { 677.0 }, 90.0);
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
        let y = 768.0 + (i as f32 - (lines.len() - 1) as f32 * 0.5) * px * 0.96;
        middle(print, l, y, px, Face::Text, quiet.unwrap_or(ink), q);
    }
}

impl Deck {
    pub fn new(raw: &Table) -> Deck {
        Deck {
            program: Program::new(None, include_str!("shaders/card.fs")),
            style: Style::load(raw, ""),
            inks: String::new(),
            back: None,
            printed: vec![],
            cards: vec![],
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
            sounds: vec![],
        }
    }
    /// The inks picked in the picture lab. True when they changed, and then it has to be loaded again.
    pub fn inks(&mut self, name: &str) -> bool {
        let new = self.inks != name;
        self.inks = name.into();
        new
    }
    /// Files changed on disk, or the letters did.
    pub fn reload(&mut self, raw: &Table) {
        self.style = Style::load(raw, &self.inks);
        self.forget();
    }
    fn forget(&mut self) {
        self.printed.drain(..).for_each(Printed::drop);
        self.leaving.drain(..).for_each(|l| l.card.drop());
        self.back.take().map(drop_target);
        self.fine = 0;
    }

    /// Call every frame before anything is drawn on the window: new cards are printed here.
    pub fn update(&mut self, sim: &Sim, print: &Print, high: i32, dt: f32) {
        self.time += dt;
        self.leaving.iter_mut().for_each(|l| l.age += dt);
        let gone: Vec<usize> = (0..self.leaving.len()).rev().filter(|&i| self.leaving[i].age > 0.6).collect();
        for i in gone {
            self.leaving.remove(i).card.drop();
        }
        let none = vec![];
        let now = sim.run.as_ref().map_or(&none, |r| &r.cards);
        let fine = ((high as f32 * 0.52 * 2.0) as i32).clamp(600, 1800);
        if now.is_empty() && self.cards.is_empty() {
            return;
        }
        // One of these was sold, and the others stay where they are.
        let sold = (now.len() + 1 == self.cards.len()).then(|| (0..self.cards.len()).find(|i| self.cards.iter().enumerate().filter(|c| c.0 != *i).map(|c| c.1).eq(now))).flatten();
        if let Some(i) = sold.filter(|i| *i < self.printed.len() && *i < self.poses.len() && !now.is_empty()) {
            let card = self.printed.remove(i);
            self.leaving.push(Leaving { card, from: self.poses.remove(i), age: 0.0, chosen: true, side: 1.0 });
            (self.lean.remove(i), self.lift.remove(i), self.cards.remove(i));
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
            if chosen.is_some() {
                self.sounds.push((if self.ask == Ask::Stall { "paid" } else { "pick" }, 0.8, 1.0));
            } else if !self.cards.is_empty() && sim.run.is_some() {
                self.sounds.push(("deal", 0.6, 0.8));
            }
            self.cards = now.clone();
            self.age = 0.0;
            self.lean = vec![(0.0, 0.0); now.len()];
            self.lift = vec![0.0; now.len()];
            self.poses.clear();
            (self.over, self.at) = (None, None);
            (self.mouse, self.moved) = (None, false);
        } else {
            // A sound for each one that lands and each one that turns.
            for i in 0..now.len() {
                for (at, name) in [(landed(i), "deal"), (turns(i) + 0.07, "flip")] {
                    if self.age <= at && self.age + dt > at {
                        self.sounds.push((name, 0.55, 0.94 + i as f32 * 0.05));
                    }
                }
            }
            self.age += dt;
        }
        if let Some(r) = &sim.run {
            (self.ask, self.taken) = (r.ask.clone(), r.taken.len());
        }
        if self.fine != fine {
            self.back.take().map(drop_target);
            self.printed.drain(..).for_each(Printed::drop);
            self.fine = fine;
        }
        if self.back.is_none() && !now.is_empty() {
            self.print_back(print);
        }
        // One a frame. They fall one after another, so each is ready in time.
        if let Some(c) = now.get(self.printed.len()) {
            let c = self.print_card(sim, print, c, self.fine);
            self.printed.push(c);
        }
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
    pub fn print_small(&mut self, sim: &Sim, print: &Print, card: &Card, fine: i32) -> Printed {
        if self.back.is_none() {
            // It's also the shape of the shadow.
            self.fine = fine;
            self.print_back(print);
        }
        self.print_card(sim, print, card, fine)
    }
    /// Draws it around a point, hanging a little crooked.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_small(&self, card: &Printed, x: f32, y: f32, size: f32, roll: f32, lift: f32, alpha: f32, seed: f32) {
        let t = self.time + seed * 1.9;
        let sway = lift * 0.10;
        self.draw_card(card, &Pose { x, y, size, turn: (t * 0.9).sin() * sway, lean: (t * 0.7).sin() * sway, roll }, lift * 0.5, 0.0, alpha, seed);
    }

    fn print_card(&self, sim: &Sim, print: &Print, card: &Card, fine: i32) -> Printed {
        let q = fine as f32 / H;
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
        let (w, h) = size(FIGURE);
        let figure = printed(w, h, || {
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
            let plain = matches!(card.what, Thing::Part(_) | Thing::Stitch { .. });
            // The name, on its ribbon.
            words(print, &say, q, [567.0, 66.0], [PAPER, INK, BLOOD], plain.then_some(rank.plate));
            // The rank, on a plate over the lower edge.
            let name = say.rank;
            let w = print.width(name, 50.0 * q, Face::Title) / q + 60.0;
            for (grow, c) in [(6.0, INK), (0.0, rank.metal), (-6.0, rank.plate)] {
                print.surface("block", (W * 0.5 - w * 0.5 - grow) * q, (828.0 - grow) * q, (w + grow * 2.0) * q, (56.0 + grow * 2.0) * q, 12.0 * q, c, 1.0);
            }
            middle(print, name, 856.0, 50.0, Face::Title, PAPER, q);
        });
        Printed { paper, scene, figure, behind, look, shine: [card.rank.min(2), 1][(look > 2) as usize], level: false }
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
        let paper = inks.papers[rank];
        let blocks = |name: &str, x: f32, y: f32, w: f32, h: f32| self.blocks(print, name, rank, colors, [x, y, w, h]);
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
            print.layer("booklet", false, 6.0 * q, 6.0 * q, (W - 12.0) * q, (H - 12.0) * q, paper, 1.0);
            // A Royal one has a second frame inside the first.
            let m = if rank == 2 { 9.0 } else { 0.0 };
            unsafe {
                ffi::BeginScissorMode(((PANEL[0] + m) * q) as i32, ((PANEL[1] + m) * q) as i32, ((PANEL[2] - PANEL[0] - m * 2.0) * q) as i32, ((PANEL[3] - PANEL[1] - m) * q) as i32);
                ffi::ClearBackground(rgba([0; 3], 0.0));
                ffi::EndScissorMode();
            }
            blocks(&format!("level_frame{rank}"), 0.0, 0.0, W * q, H * q);
            words(print, say, q, [599.0, 72.0], [inks.words, inks.words, inks.number], None);
            let w = print.width(say.rank, 46.0 * q, Face::Title) / q + 54.0;
            for (grow, c) in [(6.0, inks.line), (1.0, [paper, paper, colors[2]][rank]), (-4.0, shade(colors[0], 0.8))] {
                print.surface("block", (W * 0.5 - w * 0.5 - grow) * q, (832.0 - grow) * q, (w + grow * 2.0) * q, (50.0 + grow * 2.0) * q, 12.0 * q, c, 1.0);
            }
            middle(print, say.rank, 857.0, 46.0, Face::Title, PAPER, q);
        });
        let still = Behind { scene: String::new(), colors: [paper; 2], turn: 0.0, wave: 0.0 };
        Printed { paper: front, scene, figure, behind: still, look: rank, shine: rank, level: true }
    }
    fn blank(&self) -> Printed {
        let none = || printed(4.0, 4.0, || {});
        Printed { paper: none(), scene: none(), figure: none(), behind: self.style.behind(""), look: 0, shine: 0, level: false }
    }

    /// One layer, as a grid so that it can lean.
    fn sheet(&self, t: &ffi::RenderTexture2D, area: [f32; 4], z: f32, p: &Pose, mirrored: bool, c: ffi::Color) {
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
                        ffi::rlTexCoord2f(if mirrored { 1.0 - u } else { u }, 1.0 - v);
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
        s.set("metal", &if card.level { self.style.inks.gold } else { self.style.ranks[card.look].metal }.map(|c| c as f32 / 255.0));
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
        let under = Pose { x: p.x + far * 0.7, y: p.y + far, ..*p };
        self.pass(3.0, card, p, 0.0, seed, || self.sheet(back, whole, 0.0, &under, false, rgba(INK, (0.55 - lift * 0.15) * alpha)));
        if p.turn.cos() < 0.0 {
            self.pass(2.0, card, p, flash, seed, || self.sheet(back, whole, 0.0, p, true, white));
        } else {
            self.pass(1.0, card, p, flash, seed, || self.sheet(&card.scene, SCENE, 34.0, p, false, white));
            let shade = Pose { x: p.x + 11.0 * p.size, y: p.y + 14.0 * p.size, ..*p };
            self.pass(3.0, card, p, 0.0, seed, || self.sheet(&card.figure, FIGURE, 10.0, &shade, false, rgba(INK, 0.5 * alpha)));
            self.pass(0.0, card, p, flash, seed, || self.sheet(&card.paper, whole, 0.0, p, false, white));
            self.pass(2.0, card, p, flash, seed, || self.sheet(&card.figure, FIGURE, -26.0 - lift * 26.0, p, false, white));
        }
        unsafe {
            ffi::EndBlendMode();
            ffi::rlDrawRenderBatchActive();
            ffi::rlEnableBackfaceCulling();
        }
    }

    /// Draws them all. Gives the one that was clicked.
    pub fn draw(&mut self, hud: &Hud, c: &Controls, mouse: (f32, f32), sim: &Sim, click: bool, dt: f32) -> Option<Choice> {
        let n = self.cards.len();
        let mut clicked = None;
        if n > 0 {
            clicked = self.choose(hud, c, mouse, sim, click, dt);
        }
        // The one you took goes to your hands, the others fall off the string.
        for l in &self.leaving {
            let t = l.age;
            let mut p = l.from;
            if l.chosen {
                let up = (t / 0.16).min(1.0);
                let go = ((t - 0.16) / 0.34).clamp(0.0, 1.0);
                let g = go * go * (3.0 - 2.0 * go);
                p.size *= (1.0 + 0.12 * (up * std::f32::consts::PI * 0.5).sin()) * (1.0 - g * 0.85);
                p.x += (hud.w * 0.66 - p.x) * g;
                p.y += (hud.h * 1.05 - p.y) * g - hud.px(10.0) * up * (1.0 - go);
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

    fn choose(&mut self, hud: &Hud, c: &Controls, mouse: (f32, f32), sim: &Sim, click: bool, dt: f32) -> Option<Choice> {
        let (n, age) = (self.cards.len(), self.age);
        rect(0.0, 0.0, hud.w, hud.h, INK, 0.66 * (age * 8.0).min(1.0));
        let k = (hud.w / (hud.px(222.0) * n as f32 + hud.px(24.0))).min(1.0);
        let (wide, high, gap) = (hud.px(200.0) * k, hud.px(200.0 * H / W) * k, hud.px(20.0) * k);
        let line = hud.h * 0.52 - high * 0.5;
        let run = sim.run.as_ref();
        let title = match &self.ask {
            Ask::LevelUp => "Choose one".to_string(),
            Ask::Door(DoorKind::Part) => "Take a part".into(),
            Ask::Door(DoorKind::Mask) => "Something for your belt".into(),
            Ask::Door(DoorKind::Workbench) => "Put one of these on".into(),
            Ask::Door(_) => "Take one".into(),
            Ask::Swap(new) => {
                let name = run.and_then(|r| sim.data.parts.get(&r.weapon)?.get(new)).map_or(new, |p| &p.name);
                format!("What comes off for the {name}?")
            }
            Ask::Stall => "What do you need?".into(),
        };
        hud.say_mid(&title, hud.w * 0.5, line - hud.px(if self.ask == Ask::Stall { 114.0 } else { 86.0 }), if title.len() > 24 { 3 } else { 4 }, PAPER);
        let teeth = run.map_or(0, |r| r.teeth);
        if self.ask == Ask::Stall {
            hud.teeth(hud.w * 0.5, line - hud.px(46.0), teeth, true);
        }
        let sag = |x: f32| line - hud.px(16.0) + (1.0 - (x / hud.w * 2.0 - 1.0).powi(2)) * hud.px(16.0);
        hud.string(&sag);
        let x0 = hud.w * 0.5 - (wide * n as f32 + gap * (n - 1) as f32) * 0.5;
        let middle = |i: usize| x0 + i as f32 * (wide + gap) + wide * 0.5;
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
        let over = self.at.or((0..n).filter(|_| !c.on_pad).find(|&i| age > READY && (mouse.0 - middle(i)).abs() < wide * 0.5 && mouse.1 > line - hud.px(16.0) && mouse.1 < line + high));
        if over != self.over {
            if over.is_some() {
                self.sounds.push(("hover", 0.35, 1.0));
            }
            self.over = over;
        }
        self.poses = (0..n)
            .map(|i| {
                let on = over == Some(i);
                let top = sag(middle(i));
                let ease = 1.0 - (-dt * 14.0).exp();
                let want = if on && !points {
                    ((mouse.0 - middle(i)) / wide * 0.62, -(mouse.1 - line - high * 0.5) / high * 0.62)
                } else {
                    let t = self.time + i as f32 * 1.9;
                    ((t * 0.9).sin() * 0.055, (t * 0.7 + 1.0).sin() * 0.035)
                };
                let l = &mut self.lean[i];
                l.0 += (want.0 - l.0) * ease;
                l.1 += (want.1 - l.1) * ease;
                self.lift[i] += (on as u8 as f32 - self.lift[i]) * ease;
                // They fall one after another, swing until they hang still, and turn around.
                let t = (age - i as f32 * 0.05).max(0.0);
                let fall = (1.0 - t * 7.0).max(0.0).powi(2) * hud.h * 0.8;
                let still = [-1.1, 0.8, -0.5, 1.2, -0.9][i % 5] * (1.0 - self.lift[i]);
                let swing = ((t * 13.0).sin() * (-t * 5.0).exp() * 7.0 + still).to_radians();
                let f = ((age - turns(i)) / 0.24).clamp(0.0, 1.0);
                let f = f * f * (3.0 - 2.0 * f);
                let size = wide / W * (1.0 + 0.09 * self.lift[i] + 0.05 * (f * std::f32::consts::PI).sin());
                // It hangs from its upper edge.
                let down = high * 0.5 * size * W / wide;
                Pose {
                    x: middle(i) - swing.sin() * down,
                    // Up a little, so it never covers its key.
                    y: top + hud.px(2.0) - fall + swing.cos() * down - self.lift[i] * high * 0.085,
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
            self.draw_card(&self.printed[i], &p, self.lift[i], 0.0, 1.0, i as f32 * 1.7);
            let (x, y) = p.at(W * 0.5, 10.0, -10.0);
            hud.pin(x, y, k);
            // The key for it.
            let key = if !c.on_pad { c.name(&format!("card{}", i + 1)) } else if self.over == Some(i) { "A".into() } else { continue };
            let (r, y) = (hud.px(19.0) * k, line + high + hud.px(27.0) * k);
            let mid = middle(i) - if self.cards[i].price > 0 { hud.px(30.0) * k } else { 0.0 };
            let a = ((age - READY) * 6.0).clamp(0.0, 1.0);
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
        for i in 0..self.printed.len() {
            let price = self.cards[i].price;
            if price > 0 && age > READY {
                let x = middle(i) + if c.on_pad && self.over != Some(i) { 0.0 } else { hud.px(18.0) * k };
                hud.teeth(x, line + high + hud.px(27.0) * k, price, price <= teeth);
            }
        }
        // Everything but a level-up can stay where it is.
        let mut leaves = false;
        if self.ask != Ask::LevelUp && age > READY {
            let what = match self.ask {
                Ask::Swap(_) => "keep them, the new one goes into your sack",
                Ask::Stall => "that's all",
                _ => "leave it",
            };
            let t = format!("{}   {what}", c.name("leave"));
            let (w, y) = (hud.width(&t, 1), hud.h - hud.px(34.0));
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
