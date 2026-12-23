//! The level-up: cards that fall onto a string face down, turn around, and lean towards the mouse.
//! Every card is printed once, in layers. The layers stand at different depths, so they move against each other.

use crate::controls::Controls;
use crate::gfx::{Program, Rgb, hex, rect, rgba};
use crate::hud::{BLOOD, Hud, INK, PAPER};
use crate::print::{Face, Print};
use raylib::ffi;
use sim::Sim;
use sim::run::{Card, RANKS};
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
    ranks: [Rank; 3],
    back: Rank,
    cards: BTreeMap<String, Behind>,
}

impl Style {
    fn load(raw: &Table) -> Style {
        let deck = raw.get("look").and_then(|l| l.get("deck"));
        let col = |v: Option<&Value>, k: &str| v.and_then(|v| v.get(k)?.as_str()).map_or([200, 180, 150], hex);
        let rank = |v: Option<&Value>| Rank { paper: col(v, "paper"), metal: col(v, "metal"), plate: col(v, "plate") };
        let mut s = Style { back: rank(deck.and_then(|d| d.get("back"))), ..Default::default() };
        for i in 0..3 {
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
struct Printed {
    paper: ffi::RenderTexture2D,
    scene: ffi::RenderTexture2D,
    figure: ffi::RenderTexture2D,
    behind: Behind,
    rank: usize,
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
    back: Option<ffi::RenderTexture2D>,
    printed: Vec<Printed>,
    cards: Vec<Card>,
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
    fn drop(self) {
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

fn stat_name(c: &Card) -> String {
    serde_json::to_value(c.stat).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default()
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

impl Deck {
    pub fn new(raw: &Table) -> Deck {
        Deck {
            program: Program::new(None, include_str!("shaders/card.fs")),
            style: Style::load(raw),
            back: None,
            printed: vec![],
            cards: vec![],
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
    /// Files changed on disk, or the letters did.
    pub fn reload(&mut self, raw: &Table) {
        self.style = Style::load(raw);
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
        if *now != self.cards {
            let taken = sim.run.as_ref().and_then(|r| r.taken.last().copied());
            let chosen = self.cards.iter().position(|c| Some(*c) == taken).filter(|_| sim.run.is_some());
            for (i, card) in self.printed.drain(..).enumerate() {
                match self.poses.get(i) {
                    Some(&from) if chosen.is_some() => {
                        let side = if i < chosen.unwrap_or(0) { -1.0 } else { 1.0 };
                        self.leaving.push(Leaving { card, from, age: 0.0, chosen: chosen == Some(i), side })
                    }
                    _ => card.drop(),
                }
            }
            if chosen.is_some() {
                self.sounds.push(("pick", 0.8, 1.0));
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
        if self.fine != fine {
            self.back.take().map(drop_target);
            self.printed.drain(..).for_each(Printed::drop);
            self.fine = fine;
        }
        if self.back.is_none() && !now.is_empty() {
            let q = fine as f32 / H;
            let s = &self.style.back;
            self.back = Some(printed(W * q, H * q, || {
                print.layer("booklet", false, 6.0 * q, 6.0 * q, (W - 12.0) * q, (H - 12.0) * q, s.paper, 1.0);
                print.layer("card_back", true, 0.0, 0.0, W * q, H * q, s.metal, 1.0);
                print.layer("card_back", false, 0.0, 0.0, W * q, H * q, INK, 1.0);
            }));
        }
        // One a frame. They fall one after another, so each is ready in time.
        if let Some(c) = now.get(self.printed.len()) {
            let c = self.print_card(sim, print, c);
            self.printed.push(c);
        }
    }

    fn print_card(&self, sim: &Sim, print: &Print, card: &Card) -> Printed {
        let q = self.fine as f32 / H;
        let stat = stat_name(card);
        let (def, rank) = (&sim.data.run.cards[&card.stat], &self.style.ranks[card.rank]);
        let behind = self.style.behind(&stat);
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
                print.layer(&stat, true, x + c * 9.0 * q, y + s * 9.0 * q, iw, ih, INK, 1.0);
            }
            let light = [[226, 210, 172], [238, 226, 194], [255, 236, 176]][card.rank];
            print.layer(&stat, true, x, y, iw, ih, light, 1.0);
            print.layer(&stat, false, x, y, iw, ih, INK, 1.0);
        });
        let have = sim.run.as_ref().map_or(0.0, |r| r.get(card.stat));
        let paper = printed(W * q, H * q, || {
            print.layer("booklet", false, 6.0 * q, 6.0 * q, (W - 12.0) * q, (H - 12.0) * q, rank.paper, 1.0);
            unsafe {
                ffi::BeginScissorMode((PANEL[0] * q) as i32, (PANEL[1] * q) as i32, ((PANEL[2] - PANEL[0]) * q) as i32, ((PANEL[3] - PANEL[1]) * q) as i32);
                ffi::ClearBackground(rgba([0; 3], 0.0));
                ffi::EndScissorMode();
            }
            print.layer("card_frame", true, 0.0, 0.0, W * q, H * q, rank.metal, 1.0);
            print.layer("card_frame", false, 0.0, 0.0, W * q, H * q, INK, 1.0);
            let mid = |s: &str, x: f32, y: f32, px: f32, f: Face, c: Rgb| {
                print.write(s, x * q - print.width(s, px * q, f) * 0.5, (y - px * 0.5) * q, px * q, f, c, 1.0)
            };
            // The name, as large as the ribbon allows.
            let mut px = 66.0;
            let w = print.width(&def.name, px * q, Face::Title) / q;
            if w > 500.0 {
                px *= 500.0 / w;
            }
            mid(&def.name, W * 0.5, 567.0, px, Face::Title, PAPER);
            // How much, and of what.
            let show = |v: f32| if def.whole { format!("+{v:.0}") } else { format!("+{:.0}%", v * 100.0) };
            let much = show(def.amounts[card.rank]);
            let big = 92.0;
            let body = 43.0;
            let step = 41.0;
            let nw = print.width(&much, big * q, Face::Digits) / q;
            let lines = wrapped(print, &def.text, body * q, (480.0 - nw) * q);
            let tw = lines.iter().map(|l| print.width(l, body * q, Face::Text) / q).fold(0.0, f32::max);
            let x = W * 0.5 - (nw + 18.0 + tw) * 0.5;
            let royal = card.rank == 2;
            let y = if royal { 662.0 } else { 690.0 };
            print.write(&much, x * q, (y - big * 0.5) * q, big * q, Face::Digits, BLOOD, 1.0);
            for (i, l) in lines.iter().enumerate() {
                let ly = y + (i as f32 - (lines.len() - 1) as f32 * 0.5) * step - body * 0.5;
                print.write(l, (x + nw + 18.0) * q, ly * q, body * q, Face::Text, INK, 1.0);
            }
            if royal {
                // Two lines, in smaller letters if it has to be.
                let mut px = body;
                while px > 26.0 && wrapped(print, &def.royal, px * q, 484.0 * q).len() > 2 {
                    px -= 2.0;
                }
                for (i, l) in wrapped(print, &def.royal, px * q, 484.0 * q).iter().enumerate() {
                    mid(l, W * 0.5, 736.0 + i as f32 * step, px, Face::Text, INK);
                }
            } else if have > 0.0 {
                mid(&format!("You have {}", show(have)), W * 0.5, 776.0, body, Face::Text, INK);
            }
            // The rank, on a plate over the lower edge.
            let name = RANKS[card.rank];
            let w = print.width(name, 50.0 * q, Face::Title) / q + 60.0;
            for (grow, c) in [(6.0, INK), (0.0, rank.metal), (-6.0, rank.plate)] {
                print.surface("block", (W * 0.5 - w * 0.5 - grow) * q, (828.0 - grow) * q, (w + grow * 2.0) * q, (56.0 + grow * 2.0) * q, 12.0 * q, c, 1.0);
            }
            mid(name, W * 0.5, 856.0, 50.0, Face::Title, PAPER);
        });
        Printed { paper, scene, figure, behind, rank: card.rank }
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
        s.set("rank", &[card.rank as f32]);
        s.set("time", &[self.time + seed]);
        s.set("tilt", &[p.turn.sin(), p.lean.sin()]);
        s.set("metal", &self.style.ranks[card.rank].metal.map(|c| c as f32 / 255.0));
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
    pub fn draw(&mut self, hud: &Hud, c: &Controls, mouse: (f32, f32), click: bool, dt: f32) -> Option<usize> {
        let n = self.cards.len();
        let mut clicked = None;
        if n > 0 {
            clicked = self.choose(hud, c, mouse, click, dt);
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

    fn choose(&mut self, hud: &Hud, c: &Controls, mouse: (f32, f32), click: bool, dt: f32) -> Option<usize> {
        let (n, age) = (self.cards.len(), self.age);
        rect(0.0, 0.0, hud.w, hud.h, INK, 0.66 * (age * 8.0).min(1.0));
        let k = (hud.w / (hud.px(222.0) * n as f32 + hud.px(24.0))).min(1.0);
        let (wide, high, gap) = (hud.px(200.0) * k, hud.px(200.0 * H / W) * k, hud.px(20.0) * k);
        let line = hud.h * 0.52 - high * 0.5;
        hud.say_mid("Choose one", hud.w * 0.5, line - hud.px(86.0), 4, PAPER);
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
            let a = ((age - READY) * 6.0).clamp(0.0, 1.0);
            let paper = if self.over == Some(i) { [255, 214, 110] } else { [206, 190, 156] };
            hud.print.layer("card_medal", true, middle(i) - r, y - r, r * 2.0, r * 2.0, paper, a);
            hud.print.layer("card_medal", false, middle(i) - r, y - r, r * 2.0, r * 2.0, INK, a);
            let mut px = r * 1.05;
            let w = hud.print.width(&key, px, Face::Text);
            if w > r * 1.25 {
                px *= r * 1.25 / w;
            }
            let w = hud.print.width(&key, px, Face::Text);
            hud.print.write(&key, middle(i) - w * 0.5, y - px * 0.52, px, Face::Text, INK, a);
        }
        // You were shooting a moment ago. A click only counts when you meant this card.
        if age > 0.15 {
            let from = *self.mouse.get_or_insert(mouse);
            self.moved |= (mouse.0 - from.0).hypot(mouse.1 - from.1) > hud.px(6.0);
        }
        let take = points && age > READY && unsafe { ffi::IsKeyPressed(257) || ffi::IsGamepadButtonPressed(0, 7) };
        over.filter(|_| take || click && !points && (self.moved || age > 1.0))
    }
}

fn landed(i: usize) -> f32 {
    i as f32 * 0.05 + 0.13
}
/// When a card starts to turn around.
fn turns(i: usize) -> f32 {
    0.2 + i as f32 * 0.06
}
