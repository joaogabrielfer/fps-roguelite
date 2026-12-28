//! What you carry, while the game waits: you on a small stage on the left, holding out your weapon with a name for
//! every place on it, then everything that hangs: your masks, what you learned, and your sack below. A sheet of paper
//! sticks out on the right with only what changed. Pull it over and it says what you are in numbers, or what the thing you picked does.
//! Whatever you point at, the camera looks at it on you. Whatever you take in your hand comes close, can be turned around, and tells everything.

use crate::cut::Hung;
use crate::cards::{Deck, Printed, drop_target, printed, wrapped};
use crate::controls::Controls;
use crate::fine::{Fine, Held, Laid};
use crate::gfx::{Rgb, arc, disc, glow, rect, shade, stroke, triangle};
use crate::hud::{BLOOD, GOLD, Hud, INK, PAPER, RED, spread};
use crate::print::{Face, Print, turned};
use crate::view::Focus;
use raylib::ffi;
use sim::data::Stat;
use sim::gifts::{self, Detail, Thing, words};
use sim::run::{Card, Run, Stop};
use sim::Sim;

/// Everything you do here in one frame.
#[derive(Default)]
pub struct Did {
    pub mouse: (f32, f32),
    pub mouse_moved: bool,
    /// The button is down, and how far the mouse went.
    pub drag: Option<(f32, f32)>,
    /// The button went down.
    pub click: bool,
    /// The right stick.
    pub turn: (f32, f32),
    pub step: (i32, i32),
    /// The button that brings your numbers over, and away again.
    pub pull: bool,
    /// Where every place of the weapon is on the stage, from -1 to 1 across and up.
    pub stage: Vec<(String, (f32, f32))>,
    /// The button that moves an arm part to the other arm.
    pub swap: bool,
}

#[derive(Clone, PartialEq)]
enum What {
    Mask(usize),
    /// A hook with nothing on it.
    Hook,
    Weapon,
    /// A place on your weapon, and the part there.
    Place(String, Option<String>),
    Sack(String),
    Learned(Stat),
    /// Something from data/items.toml.
    Carried(String),
}
struct Item {
    what: What,
    row: usize,
    look: Focus,
    picture: Option<ffi::RenderTexture2D>,
}

/// What you hold in front of you.
struct Close {
    at: usize,
    picture: Option<ffi::RenderTexture2D>,
    card: Option<Printed>,
    age: f32,
    /// How it's turned.
    turn: (f32, f32),
}

#[derive(Default)]
pub struct Bag {
    pub open: bool,
    /// It was opened from the menu, so it goes back there.
    pub from_menu: bool,
    items: Vec<Item>,
    /// Where the names of the places stand, once the stage is there.
    names: Vec<(String, f32)>,
    /// How much smaller those names are written, so that all of them fit.
    squeeze: f32,
    /// The mouse was here when the camera went to a part. Everything moves then, so it stays picked until the mouse leaves.
    went: Option<(f32, f32)>,
    /// What the camera looks at. With the mouse it only follows once you rest on something.
    look: usize,
    /// Something the inventory asks to do. The game does it and shows the bag again.
    pub command: Option<sim::Command>,
    /// The mouse was used last, not the arrows.
    by_mouse: bool,
    /// Seconds the mouse has been on this one, and off everything.
    rest: f32,
    off: f32,
    /// How close the camera is to one thing, from 0 to 1.
    zoom: f32,
    /// How far everything that hangs has moved out of the picture, because the camera is at the weapon.
    away: f32,
    at: usize,
    close: Option<Close>,
    lift: Vec<f32>,
    /// How far you turned yourself, in radians.
    pub turn: f32,
    age: f32,
    pub sound: bool,
    /// Your numbers are over here, and seconds since the mouse left them.
    pulled: bool,
    left: f32,
    /// How far the paper is over here, from 0 to 1, and what is on it. Nothing means your numbers.
    paper: f32,
    page: Option<usize>,
    /// The paper moved.
    pub rustle: bool,
}

const STATS: [Stat; 13] = [
    Stat::Damage, Stat::Rate, Stat::CritChance, Stat::CritDamage, Stat::Reach, Stat::Shove, Stat::Handling, Stat::Capacity, Stat::Speed, Stat::Health, Stat::Wax, Stat::Luck, Stat::Difficulty,
];
/// Better and worse, on paper.
const LEAF: Rgb = [44, 104, 62];
const FADED: Rgb = [118, 92, 78];
/// Better and worse, on a dark chip.
const BETTER: Rgb = [255, 214, 110];
const WORSE: Rgb = [244, 112, 92];
const SLIP: Rgb = [236, 222, 188];
const RANKS: [&str; 3] = ["Worn", "Fine", "Royal"];
const TONES: [Rgb; 3] = [[104, 88, 78], [22, 100, 94], [150, 34, 30]];
/// How wide the sheet on the right is.
const SHEET: f32 = 238.0;
/// How much of it sticks out when it's away.
const STRIP: f32 = 58.0;

impl Bag {
    pub fn show(&mut self, sim: &Sim, from_menu: bool) {
        self.close();
        let Some(r) = &sim.run else { return };
        let mut put = |what, row, look| self.items.push(Item { what, row, look, picture: None });
        for i in 0..r.masks.len() {
            put(What::Mask(i), 0, Focus::Mask(i));
        }
        for _ in r.masks.len()..r.hooks {
            put(What::Hook, 0, Focus::Belt);
        }
        put(What::Weapon, 1, Focus::Weapon);
        for p in gifts::places(&sim.data, &r.weapon) {
            let on = r.in_place(&sim.data, &p).cloned();
            put(What::Place(p.clone(), on), 2, Focus::Place(p));
        }
        for id in &r.sack {
            put(What::Sack(id.clone()), 2, Focus::You);
        }
        for s in STATS {
            if r.get(s) > 0.0 {
                put(What::Learned(s), 3, Focus::You);
            }
        }
        for id in &r.items {
            put(What::Carried(id.clone()), 4, Focus::You);
        }
        self.lift = vec![0.0; self.items.len()];
        (self.open, self.from_menu, self.age, self.turn, self.at) = (true, from_menu, 0.0, 0.0, usize::MAX);
        (self.went, self.zoom, self.away) = (None, 0.0, 0.0);
        (self.pulled, self.left, self.paper, self.page) = (false, 0.0, 0.0, None);
        (self.look, self.by_mouse, self.rest, self.off) = (usize::MAX, false, 0.0, 0.0);
        self.names.clear();
    }

    pub fn close(&mut self) {
        self.put_back();
        self.items.drain(..).filter_map(|i| i.picture).for_each(drop_target);
        self.open = false;
    }
    /// One step back: puts down what is in your hand, or else lets go of what is picked. False if there was neither.
    pub fn back(&mut self) -> bool {
        if self.put_back() || std::mem::take(&mut self.pulled) {
            return true;
        }
        let picked = self.at < self.items.len();
        (self.at, self.look, self.went, self.turn) = (usize::MAX, usize::MAX, None, 0.0);
        picked
    }
    /// True if there was something in your hand.
    pub fn put_back(&mut self) -> bool {
        let Some(c) = self.close.take() else { return false };
        c.picture.map(drop_target);
        c.card.map(Printed::drop);
        true
    }

    /// For pictures: points at one and lifts it at once, or holds it.
    pub fn point(&mut self, at: usize, hold: bool) {
        (self.at, self.look) = (at, at);
        self.age = 9.0;
        self.zoom = self.near() as u8 as f32;
        self.away = self.at_weapon() as u8 as f32;
        if let Some(l) = self.lift.get_mut(at) {
            *l = 1.0;
            self.paper = !self.at_weapon() as u8 as f32;
        }
        if hold {
            self.take(at);
            self.close.iter_mut().for_each(|c| c.age = 9.0);
        }
    }
    fn take(&mut self, at: usize) {
        self.put_back();
        if self.items.get(at).is_some_and(|i| !matches!(i.what, What::Hook | What::Place(_, None))) {
            self.close = Some(Close { at, picture: None, card: None, age: 0.0, turn: (0.30, 0.05) });
        }
    }

    /// The camera looks at one small thing, not at you or the whole weapon.
    fn near(&self) -> bool {
        matches!(self.focus(), Focus::Place(_) | Focus::Mask(_) | Focus::Belt)
    }
    fn at_weapon(&self) -> bool {
        matches!(self.focus(), Focus::Place(_))
    }
    /// How long the mouse has to rest on this one before the camera goes there.
    fn wait(&self) -> f32 {
        match self.items.get(self.at).map(|i| &i.what) {
            Some(What::Place(..)) if self.at_weapon() => 0.10,
            Some(What::Place(..)) => 0.30,
            // The whole weapon is right there already, and it would slip away from under the mouse.
            Some(What::Weapon) => f32::MAX,
            _ => 0.22,
        }
    }
    /// What the camera should look at.
    pub fn focus(&self) -> Focus {
        self.items.get(self.look).map_or(Focus::You, |i| i.look.clone())
    }

    /// Draws everything that is real. Call it before anything is drawn on the window.
    pub fn update(&mut self, deck: &mut Deck, sim: &Sim, print: &Print, fine: &Fine, window: (i32, i32)) {
        let Some(r) = &sim.run else { return };
        let high = window.1 as f32;
        fine.time.set(self.age);
        // One new one a frame. The one you point at turns a little.
        let mut new = 1;
        for (i, it) in self.items.iter_mut().enumerate() {
            let name = match &it.what {
                What::Mask(m) => &r.masks[*m].id,
                What::Sack(id) | What::Carried(id) => id,
                _ => continue,
            };
            let first = it.picture.is_none();
            if first && new == 0 {
                continue;
            }
            let side = high * match it.row {
                0 => 0.27,
                4 => 0.24,
                _ => 0.13,
            };
            let on = it.picture.get_or_insert_with(|| printed(side, side, || {}));
            let lift = self.lift.get(i).copied().unwrap_or(0.0);
            if first {
                new -= 1;
            }
            if it.row == 4 && (first || lift > 0.01) {
                let t = self.age * 1.3 + i as f32;
                charm(on, fine, name, 0.42 + t.sin() * 0.5 * lift, -0.13, 0.05 * (t * 1.7).sin() * lift);
            } else if first || lift > 0.01 && it.row == 0 {
                let sway = (self.age * 1.3).sin() * 0.35 * lift;
                fine.draw(on, name, Held { turn: 0.22 + sway, lean: 0.05, near: 0.93, ..Default::default() });
            }
        }
        if let Some(c) = &mut self.close {
            let ease = 1.0 - (1.0 - (c.age / 0.45).min(1.0)).powi(3);
            let h = Held { turn: c.turn.0 - (1.0 - ease) * 1.6, lean: c.turn.1, near: 0.90, ..Default::default() };
            match &self.items[c.at].what {
                What::Learned(s) => {
                    if c.card.is_none() {
                        let card = Card { what: Thing::Stat(*s), rank: if r.has(*s) { 2 } else { 0 }, price: 0 };
                        c.card = Some(deck.print_small(sim, print, fine, &card, (high * 0.74) as i32));
                    }
                }
                What::Weapon => {
                    let wide = window.0 as f32 * 0.60;
                    let on = c.picture.get_or_insert_with(|| printed(wide, wide / 2.0, || {}));
                    if let Some(w) = sim.weapon() {
                        fine.laid(on, &w.model, &r.parts, Some(&r.spots), &Laid { held: Held { near: 0.96, ..h }, ..Default::default() });
                    }
                }
                What::Mask(_) | What::Place(..) | What::Sack(_) => {
                    let name = match &self.items[c.at].what {
                        What::Mask(m) => &r.masks[*m].id,
                        What::Place(_, Some(id)) | What::Sack(id) => id,
                        _ => return,
                    };
                    let on = c.picture.get_or_insert_with(|| printed(high * 0.86, high * 0.86, || {}));
                    fine.draw(on, name, h);
                }
                What::Carried(id) => {
                    let on = c.picture.get_or_insert_with(|| printed(high * 0.86, high * 0.86, || {}));
                    charm(on, fine, id, h.turn + 0.2, h.lean - 0.1, (1.0 - ease) * (c.age * 11.0).sin() * 0.4);
                }
                What::Hook => {}
            }
        }
    }

    pub fn run(&mut self, hud: &Hud, d: &Did, c: &Controls, sim: &Sim, deck: &Deck, dt: f32) {
        self.age += dt;
        (self.sound, self.rustle) = (false, false);
        let Some(r) = &sim.run else { return };
        let enter = unsafe { ffi::IsKeyPressed(257) || ffi::IsGamepadButtonPressed(0, 7) };
        if d.swap
            && let Some(What::Place(_, Some(id))) = self.items.get(self.at).map(|i| &i.what)
            && let Some(to) = other_arm(sim, r, id)
        {
            self.command = Some(sim::Command::PutOn { part: id.clone(), instead: None, at: Some(to) });
            self.sound = true;
            return;
        }
        if self.close.is_some() {
            self.hold(hud, d, c, sim, r, deck, dt, enter);
            return;
        }
        let q = |v: f32| hud.px(v);
        // You have the left side, then comes everything that hangs, then the sheet.
        let sheet = hud.w - q(SHEET + 14.0);
        let half = (hud.w * 0.41).min(sheet - q(280.0));
        // They make room while you look at the weapon.
        let out = self.away * self.away * (3.0 - 2.0 * self.away) * (hud.w - half + q(100.0));
        let (left, right) = (half + out, sheet - q(18.0) + out);
        let middle = (left + right) * 0.5;

        // The curtain gets darker where there is something to read.
        let n = 24;
        for i in 0..n {
            let x = left - q(40.0) + i as f32 * q(5.0);
            rect(x, 0.0, if i == n - 1 { hud.w - x } else { q(5.0) }, hud.h, INK, 0.62 * (i + 1) as f32 / n as f32);
        }
        // And the floor under the names.
        for i in 0..n {
            rect(0.0, q(384.0) + i as f32 * q(3.0), hud.w, if i == n - 1 { hud.h } else { q(3.0) }, INK, 0.66 * ((i + 1) as f32 / n as f32).powi(2) * 0.9 + 0.02);
        }

        // --- Where everything is: its middle, and half its width and height ---
        let count = |row: usize| self.items.iter().filter(|i| i.row == row).count();
        let bow = |x: f32| (1.0 - ((x - left) / (right - left) * 2.0 - 1.0).powi(2)) * q(7.0);
        let sag = |x: f32| q(34.0) + bow(x);
        // What you learned hangs from one string or two.
        let learned = count(3);
        let each = if learned > 5 { learned.div_ceil(2) } else { learned.max(1) };
        let (sw, sh) = if learned > 5 { (q(45.0), q(58.0)) } else { (q(51.0), q(66.0)) };
        // What you carry hangs from the last one. Then there is less room for the others.
        let carried = count(4);
        let (sw, sh) = if carried > 0 && learned > 5 { (q(35.0), q(44.0)) } else { (sw, sh) };
        let gap = if carried > 0 && learned > 5 { q(15.0) } else if carried > 0 { q(17.0) } else { q(22.0) };
        let charms = if learned > 5 { q(31.0) } else { q(35.0) };
        let up = if carried > 0 { q(7.0) } else { 0.0 };
        let line = |row: usize, x: f32| q(233.0) - up + row as f32 * (sh + gap) + bow(x);
        let below = if learned == 0 { q(262.0) } else { q(226.0) + learned.div_ceil(each) as f32 * (sh + gap) + q(24.0) };
        let chain = |x: f32| below.max(q(336.0)) + bow(x) * 0.6;
        let spares = sim.data.run.parts.sack.max(r.sack.len());
        let (low, side) = (q(466.0), q(46.0));
        let sack = middle - spares as f32 * q(56.0) * 0.5;
        // The names under the weapon stand where its places are at first, and stay there.
        let part = |p: &str| self.items.iter().find_map(|i| if let What::Place(n, on) = &i.what { (n == p).then_some(on.as_ref()?) } else { None }).and_then(|id| sim.data.parts.get(&r.weapon)?.get(id));
        let (big, small, row) = (q(18.0), q(13.0), q(424.0));
        let across = |p: &(f32, f32)| ((p.0 + 1.0) * 0.5 * hud.w, (1.0 - p.1) * 0.5 * hud.h);
        let long = |p: &str| part(p).map_or(0.0, |d| hud.print.width(&d.name, big, Face::Title)).max(hud.print.width(p, small, Face::Text));
        if self.names.is_empty() && !d.stage.is_empty() {
            let mut all: Vec<(String, f32)> = d.stage.iter().map(|(n, p)| (n.clone(), across(p).0)).collect();
            all.sort_by(|a, b| a.1.total_cmp(&b.1));
            let wide: Vec<f32> = all.iter().map(|a| long(&a.0)).collect();
            // Up to the candle you hold, or to where the sack begins.
            let edges = (q(16.0), ((half + sheet - q(18.0)) * 0.5 - spares as f32 * q(28.0) - q(14.0)).min(q(344.0)));
            let room = edges.1 - edges.0;
            let sum: f32 = wide.iter().sum();
            self.squeeze = ((room - q(11.0) * all.len() as f32) / sum.max(1.0)).min(1.0);
            let wide: Vec<f32> = wide.iter().map(|w| w * self.squeeze).collect();
            let gap = ((room - sum * self.squeeze) / all.len().max(2) as f32).clamp(q(9.0), q(20.0));
            let mut at: Vec<f32> = all.iter().map(|a| a.1).collect();
            spread(&mut at, &wide, gap, edges);
            all.iter_mut().zip(at).for_each(|(a, x)| a.1 = x);
            self.names = all;
        }
        // While the camera is at the weapon, all of this stands in the middle too.
        let ends = self.names.first().zip(self.names.last()).map_or(half, |(a, b)| a.1 + b.1);
        let over = (hud.w - ends) * 0.5 * self.away * self.away * (3.0 - 2.0 * self.away);
        // The weapon itself, around everything on it.
        let hold = d.stage.iter().map(|(_, p)| across(p)).fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, p| [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)]);
        let mut nth = [0usize; 6];
        let at: Vec<[f32; 4]> = self
            .items
            .iter()
            .map(|it| {
                let row_of = it.row + matches!(it.what, What::Sack(_) | What::Learned(_) | What::Carried(_)) as usize;
                let i = nth[row_of];
                nth[row_of] += 1;
                match &it.what {
                    What::Mask(_) | What::Hook => {
                        let step = ((right - left) / count(0).max(1) as f32).min(q(160.0));
                        let x = middle + step * (i as f32 + 0.5 - count(0) as f32 * 0.5);
                        [x, sag(x) + q(66.0), step.min(q(120.0)) * 0.5, q(66.0)]
                    }
                    What::Weapon if d.stage.is_empty() => [hud.w * 0.2, hud.h * 0.5, q(100.0), q(50.0)],
                    What::Weapon => [(hold[0] + hold[2]) * 0.5, (hold[1] + hold[3]) * 0.5, (hold[2] - hold[0]) * 0.5 + q(26.0), (hold[3] - hold[1]) * 0.5 + q(26.0)],
                    What::Place(p, _) => {
                        let x = self.names.iter().find(|n| n.0 == *p).map_or(-hud.w, |n| n.1 + over);
                        [x, row + q(16.0), long(p) * self.squeeze * 0.5 + q(3.0), q(18.0)]
                    }
                    What::Sack(_) => [sack + (i as f32 + 0.5) * q(56.0), low, side * 0.5, side * 0.5],
                    What::Carried(_) => {
                        let step = ((right - left) / carried as f32).min(q(54.0));
                        let x = middle + step * (i as f32 + 0.5 - carried as f32 * 0.5);
                        [x, chain(x) + charms, step.min(q(48.0)) * 0.5, charms]
                    }
                    What::Learned(_) => {
                        let (r, c) = (i / each, i % each);
                        let here = if r == 0 { each.min(learned) } else { learned - each };
                        let step = ((right - left) / each as f32).min(sw + q(12.0));
                        let x = middle + step * (c as f32 + 0.5 - here as f32 * 0.5);
                        [x, line(r, x) + sh * 0.5 + q(3.0), sw * 0.5, sh * 0.5]
                    }
                }
            })
            .collect();

        // --- What you point at ---
        let was = self.at;
        let over_paper = d.mouse.0 > hud.w - q(if self.pulled { SHEET + 20.0 } else { STRIP + 4.0 }) && !self.at_weapon();
        if d.pull {
            self.pulled = !self.pulled;
        }
        if d.mouse_moved && d.drag.is_none() && over_paper {
            self.pulled = true;
        }
        self.left = if over_paper || !self.by_mouse { 0.0 } else { self.left + dt };
        if self.pulled && self.left > 0.25 && d.mouse_moved {
            self.pulled = false;
        }
        if d.step != (0, 0) {
            let next = self.step(d.step, &at);
            // Past the last one on the right is the paper.
            let hangs = self.items.get(self.at).is_some_and(|i| !matches!(i.what, What::Weapon | What::Place(..)));
            if self.pulled {
                self.pulled = d.step.0 >= 0;
            } else if d.step.0 > 0 && next.is_none() && hangs {
                self.pulled = true;
            } else {
                self.at = next.unwrap_or(self.at);
            }
            (self.look, self.by_mouse, self.went) = (self.at, false, None);
        }
        let near = |p: (f32, f32), far: f32| (d.mouse.0 - p.0).hypot(d.mouse.1 - p.1) < far;
        // Turning the weapon around with the mouse isn't leaving it.
        self.went = if d.drag.is_some() { self.went.map(|_| d.mouse) } else { self.went.filter(|w| near(*w, q(44.0))) };
        // The closest place on the weapon, or else anything that has a box. The weapon as a whole comes last.
        let far = |p: &(f32, f32)| (d.mouse.0 - across(p).0).hypot(d.mouse.1 - across(p).1);
        let dot = d.stage.iter().filter(|p| self.zoom < 0.05 && far(&p.1) < q(24.0)).min_by(|a, b| far(&a.1).total_cmp(&far(&b.1))).and_then(|p| self.items.iter().position(|i| matches!(&i.what, What::Place(n, _) if *n == p.0)));
        let inside = |i: &usize| {
            let [x, y, w, h] = at[*i];
            (d.mouse.0 - x).abs() < w + q(3.0) && (d.mouse.1 - y).abs() < h + q(3.0)
        };
        let whole = |i: &usize| self.items[*i].what == What::Weapon;
        let on = if self.went.is_some() { Some(self.at) } else { dot.or((0..at.len()).rev().filter(|i| !whole(i)).find(inside)).or((0..at.len()).find(|i| whole(i) && self.zoom < 0.05 && inside(i))) };
        if d.mouse_moved && d.drag.is_none() {
            self.by_mouse = true;
            self.at = if over_paper { self.at } else { on.unwrap_or(self.at) };
        }
        if self.at != was {
            self.rest = 0.0;
        }
        if self.by_mouse && d.drag.is_none() {
            (self.rest, self.off) = if on.is_some() { (self.rest + dt, 0.0) } else { (0.0, self.off + dt) };
            // Next to everything: you as a whole, and what hangs on the right comes back. Not on the way from one name to the next.
            if self.off > if self.at_weapon() { 0.45 } else { 0.22 } {
                (self.at, self.look) = (usize::MAX, usize::MAX);
            }
            if on == Some(self.at) && self.look != self.at && self.rest >= self.wait() {
                self.look = self.at;
                if self.at_weapon() {
                    self.went = Some(d.mouse);
                }
            }
        }
        if self.at != was && self.at != usize::MAX {
            self.sound = true;
        }
        if self.at != was {
            self.turn = 0.0;
        }
        if d.mouse.0 < half || self.at_weapon() {
            self.turn += d.drag.map_or(0.0, |d| d.0) * 0.008;
        }
        self.turn += d.turn.0 * dt * 3.0;
        let ease = 1.0 - (-dt * 16.0).exp();
        for (i, l) in self.lift.iter_mut().enumerate() {
            *l += ((i == self.at) as u8 as f32 - *l) * ease;
        }

        self.zoom += (self.near() as u8 as f32 - self.zoom) * (1.0 - (-dt * 7.0).exp());

        self.away += (self.at_weapon() as u8 as f32 - self.away) * (1.0 - (-dt * 9.0).exp());
        if self.away > 0.02 {
            // Only this says that there is more.
            let (x, y, a) = (hud.w - q(20.0), hud.h * 0.5, self.away);
            let t = "Masks and level-ups";
            triangle([(x, y - q(7.0)), (x, y + q(7.0)), (x + q(9.0), y)], [255, 214, 110], a);
            hud.print.write(t, x - q(9.0) - hud.print.width(t, q(15.0), Face::Text), y - q(8.0), q(15.0), Face::Text, [206, 190, 156], a);
        }

        // --- The strings, and what is written over each part ---
        let n = 24;
        let x = |i: usize| left + (right - left) * i as f32 / n as f32;
        let strings = if learned == 0 { 1 } else { 1 + learned.div_ceil(each) };
        for row in 0..strings + (carried > 0) as usize {
            let y = |x: f32| if row == 0 { sag(x) } else if row == strings { chain(x) } else { line(row - 1, x) };
            for (dy, thick, c, a) in [(q(2.0), 2.4, INK, 0.5), (0.0, 2.2, [96, 74, 48], 1.0), (-q(0.5), 1.0, [196, 164, 112], 1.0)] {
                for i in 0..n {
                    stroke(x(i), y(x(i)) + dy, x(i + 1), y(x(i + 1)) + dy, q(thick), c, a);
                }
            }
        }
        let quiet = [206, 190, 156];
        hud.say("Your belt", left, q(10.0), 1, quiet);
        if learned > 0 {
            hud.say("What you learned", left, q(210.0) - up, 1, quiet);
        } else {
            for (i, l) in wrapped(hud.print, "Every few kills you learn something. It will hang here.", q(14.0), q(210.0)).iter().enumerate() {
                hud.say_mid(l, middle, q(if carried > 0 { 226.0 } else { 280.0 }) + i as f32 * q(17.0), 1, quiet);
            }
        }
        if carried > 0 {
            hud.say("What you carry", left, chain(left) - q(21.0), 1, quiet);
        }
        hud.say_mid(if r.sack.is_empty() { "Your sack is empty" } else { "In your sack" }, middle, low + side * 0.5 + q(6.0), 1, quiet);

        // --- Everything itself, the picked one last ---
        for i in 0..spares {
            let x = sack + (i as f32 + 0.5) * q(56.0) - side * 0.5;
            hud.print.surface("block", x - q(2.0), low - side * 0.5 - q(2.0), side + q(4.0), side + q(4.0), q(6.0), INK, 0.85);
            hud.print.surface("block", x, low - side * 0.5, side, side, q(6.0), if i < r.sack.len() { [128, 98, 62] } else { [54, 36, 32] }, 1.0);
        }
        let mut order: Vec<usize> = (0..self.items.len()).collect();
        order.sort_by_key(|i| *i == self.at);
        for i in order {
            let (it, lift) = (&self.items[i], self.lift[i]);
            let [x, y, w, h] = at[i];
            // They drop in one after the other.
            let t = (self.age - i as f32 * 0.018).max(0.0);
            let y = y - if dt > 0.0 && it.row == 0 { (1.0 - t * 6.0).max(0.0).powi(3) * hud.h * 0.5 } else { 0.0 };
            match &it.what {
                What::Hook => {
                    let s = q(58.0);
                    hud.print.picture("hook", x - s * 0.5, sag(x) + q(3.0), s, s, INK, Some(if i == self.at { GOLD } else { [150, 138, 124] }), 0.9);
                    hud.fit_mid("Room for a mask", x, sag(x) + q(66.0), w * 2.0 + q(6.0), q(13.5), [160, 146, 130]);
                }
                What::Mask(m) => {
                    let m = &r.masks[*m];
                    let s = (w * 2.0).max(q(96.0)).min(q(118.0)) * (1.0 + 0.10 * lift);
                    // The cord it hangs from.
                    stroke(x, sag(x), x, y - s * 0.30, q(2.2), [60, 42, 30], 1.0);
                    if let Some(p) = &it.picture {
                        hud.thing(p, x, y - q(2.0), s, s, 1.0);
                    }
                    hud.pin(x, sag(x) - q(1.0), 0.7);
                    // What is sewn on it hangs from its side.
                    for (j, sewn) in m.stitches.iter().enumerate() {
                        let (sx, sy, r) = (x + s * 0.37, y + q(4.0) + j as f32 * q(27.0), q(11.5));
                        disc(sx + q(1.5), sy + q(2.0), r + q(2.5), INK, 0.6);
                        disc(sx, sy, r + q(2.5), [158, 106, 58], 1.0);
                        disc(sx, sy, r, [232, 220, 190], 1.0);
                        hud.print.layer(&format!("real/sewn_{sewn}"), false, sx - r * 0.84, sy - r * 0.84, r * 1.68, r * 1.68, [255; 3], 1.0);
                    }
                    let d = sim.data.masks.get(&m.id);
                    let y = sag(x) + q(125.0);
                    hud.fit_mid(d.map_or("", |d| &d.name), x, y, w * 2.0 + q(16.0), q(19.0), if i == self.at { GOLD } else { PAPER });
                    pips(hud, x, y + q(23.0), w * 0.078, m.level, sim.data.run.masks.levels, (m.got / r.needs(&sim.data, m).max(0.01)).min(1.0));
                }
                What::Weapon => {}
                What::Place(name, _) => {
                    let hot = i == self.at;
                    let c = if hot { [255, 214, 110] } else { [214, 190, 150] };
                    let have = part(name);
                    // A line to where it is, as long as the camera shows the whole weapon.
                    let seen = (1.0 - self.zoom * 1.6).max(0.0) * (1.0 - self.turn.abs() * 1.6).max(0.0) * ((self.age - 0.15) * 4.0).clamp(0.0, 1.0);
                    if let Some(p) = d.stage.iter().find(|p| p.0 == *name).map(|p| across(&p.1)).filter(|_| seen > 0.01) {
                        let turn = row - q(16.0);
                        for (o, c, t, k) in [(q(1.2), INK, 2.6, 0.6), (0.0, c, 1.3, 0.75)] {
                            stroke(p.0 + o, p.1 + o, p.0 + o, turn + o, q(t), c, k * seen);
                            stroke(p.0 + o, turn + o, x + o, row - q(2.0) + o, q(t), c, k * seen);
                        }
                        disc(p.0, p.1, q(4.6), INK, 0.85 * seen);
                        disc(p.0, p.1, q(3.2), c, seen);
                        if have.is_none() {
                            disc(p.0, p.1, q(2.0), INK, seen);
                        }
                        // It closes, and then the camera goes there.
                        if hot && self.by_mouse && self.look != i {
                            let k = (self.rest / self.wait()).min(1.0);
                            arc(p.0, p.1, q(9.5), q(3.6), -90.0, -90.0 + 360.0 * k, INK, 0.6 * seen);
                            arc(p.0, p.1, q(9.0), q(2.2), -90.0, -90.0 + 360.0 * k, c, seen);
                        }
                    }
                    let write = |t: &str, y: f32, px: f32, f: Face, c: Rgb| {
                        let px = px * self.squeeze;
                        let x = x - hud.print.width(t, px, f) * 0.5;
                        hud.print.write(t, x + q(1.2), y + q(1.4), px, f, INK, 0.9);
                        hud.print.write(t, x, y, px, f, c, 1.0);
                    };
                    write(name, row, small, Face::Text, if hot { c } else if have.is_some() { [206, 184, 150] } else { [166, 146, 126] });
                    if let Some(have) = have {
                        write(&have.name, row + q(14.0), big, Face::Title, if hot { c } else { PAPER });
                    }
                }
                What::Sack(_) => {
                    if let Some(p) = &it.picture {
                        hud.thing(p, x, y, w * 2.0 * (1.0 + 0.2 * lift), w * 2.0 * (1.0 + 0.2 * lift), 1.0);
                    }
                }
                What::Carried(_) => {
                    if let Some(p) = &it.picture {
                        let s = h * 2.12 * (0.55 + w / q(48.0) * 0.90).min(1.0) * (1.0 + 0.16 * lift);
                        hud.thing(p, x, chain(x) + s * 0.5 - q(3.0), s, s, 1.0);
                    }
                }
                What::Learned(s) => {
                    let v = r.get(*s);
                    let royal = r.has(*s);
                    let say = words(&sim.data, r, &Card { what: Thing::Stat(*s), rank: 0, price: 0 });
                    let much = if sim.data.run.cards[s].whole { format!("+{v:.0}") } else { format!("+{:.0}%", v * 100.0) };
                    turned(x, y, [-1.3, 0.9, -0.6, 1.4, -1.0][i % 5] * (1.0 - lift), 1.0 + lift * 0.14, || {
                        hud.print.surface("block", x - w + q(2.0), y - h + q(3.0), w * 2.0, h * 2.0, q(4.0), INK, 0.6);
                        deck.stamp(hud, &say.art, if royal { 2 } else { 1 }, &much, [x - w, y - h, w * 2.0, h * 2.0]);
                    });
                    hud.pin(x, y - h - q(4.0), 0.5);
                }
            }
        }

        // --- On a place of the weapon: its name and what it does, on a slip above it ---
        if let (Some(Item { what: What::Place(_, Some(id)), .. }), Some([x, y, _, h])) = (self.items.get(self.at), at.get(self.at).copied())
            && let Some(p) = sim.data.parts.get(&r.weapon).and_then(|a| a.get(id))
        {
            let lift = self.lift[self.at];
            let (px, small) = (q(19.0), q(13.5));
            let lines = wrapped(hud.print, &p.text, small, q(230.0));
            let long = lines.iter().map(|l| hud.print.width(l, small, Face::Text)).fold(hud.print.width(&p.name, px, Face::Title), f32::max) + q(26.0);
            let tall = q(28.0) + lines.len() as f32 * small * 1.02 + q(6.0);
            let lx = (x - long * 0.5).min((left - q(8.0)).min(hud.w - q(12.0)) - long).max(q(12.0));
            let ly = y - h - q(9.0) - tall + (1.0 - lift) * q(6.0);
            hud.print.surface("block", lx + q(2.0), ly + q(3.5), long, tall, q(7.0), INK, 0.6 * lift);
            hud.print.surface("block", lx, ly, long, tall, q(7.0), SLIP, lift);
            hud.print.write(&p.name, lx + q(13.0), ly + q(6.0), px, Face::Title, INK, lift);
            for (i, l) in lines.iter().enumerate() {
                hud.print.write(l, lx + q(13.0), ly + q(27.0) + i as f32 * small * 1.02, small, Face::Text, [84, 60, 50], lift);
            }
        }

        // --- The sheet: what the picked one does, or else what you are in numbers ---
        let near = self.items.get(self.at).is_some_and(|i| !matches!(i.what, What::Hook | What::Place(_, None)));
        let told = self.items.get(self.at).filter(|i| !self.pulled && !matches!(i.what, What::Weapon | What::Place(..)));
        // The same paper for both. It keeps what's on it until it's away again.
        let open = told.is_some() || self.pulled && !self.at_weapon();
        if open {
            self.page = told.map(|_| self.at);
        }
        self.rustle = dt > 0.0 && (open && self.paper < 0.02 || !open && self.paper > 0.98);
        self.paper = (self.paper + if open { dt } else { -dt } / 0.24).clamp(0.0, 1.0);
        let over = 1.0 - (1.0 - self.paper).powi(3);
        let paper = [(hud.w - q(STRIP)) + (sheet - hud.w + q(STRIP)) * over + out, q(10.0), q(SHEET), q(520.0)];
        nailed(hud, paper);
        let page = self.page.and_then(|i| self.items.get(i));
        stats(hud, sim, r, paper, over, page.is_none());
        match page {
            Some(it) => {
                explain(hud, sim, r, deck, &it.what, paper, (over * 2.0 - 1.0).max(0.0));
                let [x, y, w, h] = paper;
                let (take, back) = match (c.on_pad, self.by_mouse) {
                    (true, _) => ("A: take a closer look", "B: put it away"),
                    (false, true) => ("Click: take a closer look", "Right click: put it away"),
                    (false, false) => ("Enter: take a closer look", "Esc: put it away"),
                };
                for (i, t) in [take, back].into_iter().enumerate().skip(!near as usize).filter(|_| self.paper > 0.9) {
                    let px = fit(hud.print, t, q(13.0), Face::Text, w - q(28.0));
                    hud.print.write(t, x + (w - hud.print.width(t, px, Face::Text)) * 0.5, y + h - q(40.0) + i as f32 * q(15.0), px, Face::Text, FADED, 1.0);
                }
            }
            None => {}
        }
        if told.is_none() {
            let how = if near { format!("{}   take a closer look", if c.on_pad { "A" } else { "Click" }) } else { format!("{} at anything", if c.on_pad { "Move" } else { "Point" }) };
            let other = match self.items.get(self.at).map(|i| &i.what) {
                Some(What::Place(_, Some(id))) => other_arm(sim, r, id),
                _ => None,
            };
            let how = match other {
                Some(to) => format!("{how}      {}   put it on the {}", c.name("reload"), to.to_lowercase()),
                None => how,
            };
            let how = if self.pulled || self.at_weapon() { how } else { format!("{how}      {}   all your numbers", c.name("talk")) };
            hud.say_mid(&how, if self.at_weapon() { hud.w * 0.5 } else { middle }, q(520.0), 1, quiet);
        }
        if near && (enter || d.click && on == Some(self.at)) {
            self.take(self.at);
            self.sound = true;
        }

        // --- You ---
        let place = r.place();
        let edge = q(18.0);
        hud.say(&sim.map_def().name, edge, q(12.0), 3, PAPER);
        let act = &sim.data.run.act[place.act].name;
        let time = format!("{}:{:02}", r.time as u32 / 60, r.time as u32 % 60);
        let so_far = if place.kind == Stop::Calm { format!("After {act}   {time}") } else { format!("{act}, room {}   {time}", r.fights + 1) };
        hud.say(&so_far, edge, q(46.0), 1, quiet);
        if let Some(c) = r.curse {
            hud.say(&format!("{}: {}", c.words().0, c.words().1), edge, q(62.0), 1, RED);
        }
        let by = hud.h - q(50.0);
        hud.bar(edge, by, q(120.0), q(9.0), r.health / r.most_health.max(1.0), PAPER);
        let life = if r.shield > 0.0 { format!("{:.0} of {:.0}, and {:.0} on top", r.health.ceil(), r.most_health, r.shield) } else { format!("{:.0} of {:.0}", r.health.ceil(), r.most_health) };
        hud.say(&life, edge + q(128.0), by - q(3.0), 1, PAPER);
        hud.teeth(edge + q(16.0), by - q(20.0), r.teeth, true);
        hud.say(&format!("{} kills", r.kills), edge + q(56.0), by - q(27.0), 1, quiet);
        hud.say(&format!("{}   back", c.name("bag")), edge, hud.h - q(27.0), 1, quiet);
    }

    /// Where an arrow leads. From nothing: left to the weapon, right to the masks, down to what you learned.
    fn step(&self, (sx, sy): (i32, i32), at: &[[f32; 4]]) -> Option<usize> {
        let first = |ok: &dyn Fn(&What) -> bool| self.items.iter().position(|i| ok(&i.what));
        let mask = || first(&|w| matches!(w, What::Mask(_) | What::Hook));
        let learned = || first(&|w| matches!(w, What::Learned(_)));
        let sack = || first(&|w| matches!(w, What::Sack(_)));
        let place = |n: usize| self.names.get(n).and_then(|n| first(&|w| matches!(w, What::Place(p, _) if *p == n.0)));
        let Some(now) = self.items.get(self.at) else {
            return match (sx, sy) {
                (-1, _) => place(self.names.len().wrapping_sub(1)),
                (1, _) => mask(),
                (_, 1) => learned().or_else(sack),
                _ => mask(),
            };
        };
        match &now.what {
            What::Weapon => match (sx, sy) {
                (1, _) => mask(),
                // Past the top: nothing is picked, and you see all of yourself.
                (_, -1) => Some(usize::MAX),
                _ => place(0),
            },
            What::Place(p, _) => {
                let n = self.names.iter().position(|n| n.0 == *p)?;
                match (sx, sy) {
                    (1, _) => place(n + 1).or_else(mask),
                    (-1, _) => place(n.wrapping_sub(1)).or(Some(usize::MAX)),
                    (_, -1) => first(&|w| *w == What::Weapon),
                    _ => None,
                }
            }
            _ => {
                // The nearest one that way. What is off to the side counts as farther.
                let from = at[self.at];
                let (sx, sy) = (sx as f32, sy as f32);
                let far = |p: &[f32; 4]| {
                    let (dx, dy) = (p[0] - from[0], p[1] - from[1]);
                    let ahead = dx * sx + dy * sy;
                    (ahead > from[2].min(from[3]) * 0.6).then_some(ahead + if sx != 0.0 { 6.0 * dy.abs() } else { 0.4 * dx.abs() })
                };
                let next = (0..at.len()).filter(|i| *i != self.at && !matches!(self.items[*i].what, What::Weapon | What::Place(..)));
                // Left and right stay in their row.
                let next = next.filter(|i| sx == 0.0 || (at[*i][1] - from[1]).abs() < from[3]);
                let next = next.filter_map(|i| Some((i, far(&at[i])?))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|b| b.0);
                next.or_else(|| if sx < 0.0 { place(self.names.len().wrapping_sub(1)) } else { (sy < 0.0).then_some(usize::MAX) })
            }
        }
    }

    /// Something in your hand, large, and a page about it.
    #[allow(clippy::too_many_arguments)]
    fn hold(&mut self, hud: &Hud, d: &Did, c: &Controls, sim: &Sim, r: &Run, deck: &Deck, dt: f32, enter: bool) {
        let q = |v: f32| hud.px(v);
        let print = hud.print;
        // The next one, or back.
        let many: Vec<usize> = (0..self.items.len()).filter(|i| !matches!(self.items[*i].what, What::Hook | What::Place(_, None))).collect();
        let page = [hud.w * 0.605, q(26.0), hud.w * 0.365, hud.h - q(66.0)];
        let outside = d.click && d.mouse.0 > page[0] && !(page[1]..page[1] + page[3]).contains(&d.mouse.1);
        if d.step.0 != 0 && many.len() > 1 {
            let k = many.iter().position(|i| *i == self.at).unwrap_or(0) as i32;
            self.at = many[(k + d.step.0).rem_euclid(many.len() as i32) as usize];
            self.take(self.at);
            self.sound = true;
            return;
        }
        if enter || outside {
            self.put_back();
            self.sound = true;
            return;
        }
        let Some(close) = &mut self.close else { return };
        close.age += dt;
        if let Some((dx, dy)) = d.drag {
            close.turn.0 += dx * 0.010;
            close.turn.1 = (close.turn.1 + dy * 0.008).clamp(-1.3, 1.3);
        }
        close.turn.0 += d.turn.0 * dt * 3.2;
        close.turn.1 = (close.turn.1 + d.turn.1 * dt * 2.4).clamp(-1.3, 1.3);
        let k = 1.0 - (1.0 - (close.age / 0.28).min(1.0)).powi(3);
        rect(0.0, 0.0, hud.w, hud.h, INK, 0.72 * k);
        let what = self.items[close.at].what.clone();
        let (mx, my) = (hud.w * 0.305, hud.h * 0.485);
        glow(mx, my, hud.h * 0.62, [214, 140, 66], 0.20 * k);
        if let Some(p) = &close.picture {
            let (w, h) = (p.texture.width as f32, p.texture.height as f32);
            let s = 0.82 + 0.18 * k;
            hud.thing(p, mx, my + (1.0 - k) * q(60.0), w * s, h * s, k);
        }
        if let Some(card) = &close.card {
            deck.draw_turned(card, mx, my + (1.0 - k) * q(60.0), hud.h * 0.74 / 900.0, close.turn, k);
        }

        // --- The page ---
        let [x, y, w, h] = page;
        let x = x + (1.0 - k) * q(90.0);
        print.surface("sheet", x + q(4.0), y + q(6.0), w, h, q(30.0), INK, 0.55 * k);
        print.surface("sheet", x, y, w, h, q(30.0), [236, 222, 188], k);
        let (tx, wide) = (x + q(24.0), w - q(48.0));
        let write = |s: &str, x: f32, y: f32, px: f32, f: Face, c: Rgb| print.write(s, x, y, px, f, c, k);
        let block = |s: &str, x: f32, y: f32, wide: f32, px: f32, c: Rgb| paragraph(print, s, x, y, wide, px, c, k);
        let rule = |y: f32| scratch(hud, tx, y, wide, k);
        let row = |d: &Detail, y: f32| detail(hud, d, tx, wide, y, k);
        let title = |name: &str, under: &str, c: Rgb| {
            let px = fit(print, name, q(42.0), Face::Title, wide);
            write(name, tx, y + q(20.0), px, Face::Title, INK);
            write(under, tx, y + q(24.0) + px, q(14.5), Face::Text, c);
            rule(y + q(47.0) + px);
            y + q(56.0) + px
        };
        match &what {
            What::Mask(i) => {
                let m = &r.masks[*i];
                let Some(def) = sim.data.masks.get(&m.id) else { return };
                let (text, grows, _) = def.says(r.gear.reloads());
                let levels = sim.data.run.masks.levels;
                let mut y = title(&def.name, &format!("Mask, level {} of {levels}", m.level), BLOOD);
                let much = |v: f32| if def.whole { format!("+{v:.0}") } else { format!("+{:.0}%", v * 100.0) };
                let px = q(46.0);
                let v = much(r.power(&m.id));
                write(&v, tx, y, px, Face::Digits, BLOOD);
                let nw = print.width(&v, px, Face::Digits) + q(12.0);
                let lines = wrapped(print, text, q(16.0), wide - nw);
                block(text, tx + nw, y + px * 0.5 - lines.len() as f32 * q(8.5), wide - nw, q(16.0), INK);
                y += px + q(6.0);
                pips(hud, tx + wide * 0.5, y + q(4.0), wide / levels as f32 * 0.45, m.level, levels, (m.got / r.needs(&sim.data, m).max(0.01)).min(1.0));
                y += q(17.0);
                let how = if m.level < levels { format!("{}. {:.0} of {:.0} to the next level", grows, m.got.floor(), r.needs(&sim.data, m).ceil()) } else { "It can't grow any more".into() };
                y = block(&how, tx, y, wide, q(14.0), FADED) + q(8.0);
                rule(y);
                y += q(8.0);
                for (id, s) in def.stitch.iter().filter(|(_, s)| r.gear.reloads() || !s.magazine) {
                    let on = m.stitches.contains(id);
                    let (cx, cy, r) = (tx + q(22.0), y + q(23.0), q(19.0));
                    let a = if on { 1.0 } else { 0.38 };
                    disc(cx, cy, r + q(3.0), if on { [158, 106, 58] } else { [178, 158, 126] }, k);
                    disc(cx, cy, r, [240, 230, 204], k);
                    print.layer(&format!("real/sewn_{id}"), false, cx - r * 0.84, cy - r * 0.84, r * 1.68, r * 1.68, [255; 3], a * k);
                    let (sx, sw) = (tx + q(52.0), wide - q(52.0));
                    write(&s.name, sx, y, q(20.0), Face::Title, if on { INK } else { FADED });
                    let next = block(&s.text, sx, y + q(21.0), sw, q(13.5), if on { INK } else { FADED });
                    if !on {
                        let t = "not sewn on yet";
                        write(t, tx + wide - print.width(t, q(12.0), Face::Text), y + q(5.0), q(12.0), Face::Text, FADED);
                    }
                    y = next.max(y + q(46.0)) + q(8.0);
                }
            }
            What::Weapon => {
                let mut y = title(sim.data.weapons.get(&r.weapon).map_or("", |w| &w.name), "Your weapon, with everything on it", BLOOD);
                for l in gifts::numbers(sim).into_iter().filter(|l| l.group == "Attack") {
                    y = row(&Detail { head: l.name.into(), text: l.now, good: l.good }, y);
                }
                y += q(4.0);
                rule(y);
                y += q(8.0);
                for it in &self.items {
                    let What::Place(place, part) = &it.what else { continue };
                    let name = part.as_ref().and_then(|id| sim.data.parts.get(&r.weapon)?.get(id)).map(|p| p.name.clone());
                    write(place, tx, y, q(14.5), Face::Text, FADED);
                    let (t, c, f, px) = name.map_or(("nothing yet".to_string(), FADED, Face::Text, q(14.5)), |n| (n, INK, Face::Title, q(18.0)));
                    write(&t, tx + wide - print.width(&t, px, f), y - q(1.0), px, f, c);
                    y += q(20.0);
                }
            }
            What::Place(_, Some(id)) | What::Sack(id) => {
                let Some(p) = sim.data.parts.get(&r.weapon).and_then(|a| a.get(id)) else { return };
                let rank = p.rank.min(2);
                let on = matches!(what, What::Place(..));
                let place = match &what {
                    What::Place(place, _) => place.clone(),
                    _ => r.place_for(&sim.data, id),
                };
                let under = format!("{}, {}", RANKS[rank], if on { format!("on your {}", place.to_lowercase()) } else { format!("for your {}, in your sack", place.to_lowercase()) });
                let mut y = title(&p.name, &under, TONES[rank]);
                y = block(&p.text, tx, y, wide, q(18.0), INK) + q(10.0);
                rule(y);
                y += q(8.0);
                let card = Card { what: Thing::Part(id.clone()), rank, price: 0 };
                let all: Vec<Detail> = gifts::details(&sim.data, r, &sim.seconds, &card);
                if !all.is_empty() {
                    write(if on { "What it changes" } else { "What it would change" }, tx, y, q(13.0), Face::Text, FADED);
                    y += q(18.0);
                }
                for d in &all {
                    y = row(d, y);
                }
                if !on {
                    block("The weaponsmith can put it on.", tx, y + q(6.0), wide, q(14.0), FADED);
                }
            }
            What::Carried(id) => {
                let Some(def) = sim.data.items.get(id) else { return };
                let (sort, color) = sort(def.kind);
                let mut y = title(&def.name, sort, color);
                y = block(&def.text, tx, y, wide, q(18.0), INK) + q(10.0);
                rule(y);
                y += q(8.0);
                if let Some(now) = sim::items::state(&sim.data, r, id) {
                    y = block(&now, tx, y, wide, q(17.0), BLOOD) + q(8.0);
                }
                block("It stays with you until the run is over.", tx, y, wide, q(14.0), FADED);
            }
            What::Learned(s) => {
                let def = &sim.data.run.cards[s];
                let mut y = title(&def.name, "What you learned", BLOOD);
                let v = r.get(*s);
                let px = q(46.0);
                let v = if def.whole { format!("+{v:.0}") } else { format!("+{:.0}%", v * 100.0) };
                write(&v, tx, y, px, Face::Digits, BLOOD);
                block(&def.text, tx + print.width(&v, px, Face::Digits) + q(12.0), y + px * 0.5 - q(8.0), wide * 0.6, q(16.0), INK);
                y += px + q(8.0);
                rule(y);
                y += q(10.0);
                write("The Royal one also gives you", tx, y, q(13.0), Face::Text, FADED);
                y = block(&def.royal, tx, y + q(16.0), wide, q(15.0), if r.has(*s) { INK } else { FADED });
                if !r.has(*s) {
                    write("You don't have it yet", tx, y + q(3.0), q(13.0), Face::Text, FADED);
                }
            }
            What::Hook | What::Place(_, None) => {}
        }
        let mut how = if c.on_pad { "Right stick turns it     Left and right: the next one     B   back".to_string() } else { "Drag to turn it     Arrows: the next one     Esc   back".to_string() };
        if let What::Place(_, Some(id)) = &what
            && let Some(to) = other_arm(sim, r, id)
        {
            how = format!("{}   put it on the {}     {how}", c.name("reload"), to.to_lowercase());
        }
        hud.say_mid(&how, hud.w * 0.5, hud.h - q(25.0), 1, shade([206, 190, 156], k));
    }
}

/// How far a mask is: a block for every level, and the next one fills up.
fn pips(hud: &Hud, mid: f32, y: f32, half: f32, level: u32, levels: u32, got: f32) {
    let step = half * 2.2;
    let x0 = mid - step * levels as f32 * 0.5;
    let (w, h) = (half * 1.9, hud.px(6.0));
    for i in 0..levels {
        let x = x0 + i as f32 * step;
        rect(x - hud.px(1.0), y - hud.px(1.0), w + hud.px(2.0), h + hud.px(2.0), INK, 0.95);
        rect(x, y, w, h, if i < level { GOLD } else { [84, 62, 58] }, 1.0);
        if i == level {
            rect(x, y, w * got, h, [214, 176, 120], 1.0);
        }
    }
}

/// Small enough to fit.
fn fit(print: &Print, s: &str, px: f32, f: Face, wide: f32) -> f32 {
    px * (wide / print.width(s, px, f).max(1.0)).min(1.0)
}

/// Lines of text on paper. Gives where the next one goes.
#[allow(clippy::too_many_arguments)]
fn paragraph(print: &Print, s: &str, x: f32, mut y: f32, wide: f32, px: f32, c: Rgb, a: f32) -> f32 {
    for l in wrapped(print, s, px, wide) {
        print.write(&l, x, y, px, Face::Text, c, a);
        y += px * 1.02;
    }
    y
}

/// A line across the paper, drawn by hand.
fn scratch(hud: &Hud, x: f32, y: f32, wide: f32, a: f32) {
    for i in 0..26 {
        let from = x + wide * i as f32 / 26.0;
        stroke(from, y + ((i * 7 % 3) as f32 - 1.0) * hud.px(0.35), from + wide / 40.0, y, hud.px(1.2), INK, 0.55 * a);
    }
}

/// One line about a part: what it is on the left, how much on the right.
fn detail(hud: &Hud, d: &Detail, x: f32, wide: f32, y: f32, k: f32) -> f32 {
    let (q, print) = (|v: f32| hud.px(v), hud.print);
    let write = |s: &str, x: f32, y: f32, px: f32, f: Face, c: Rgb| print.write(s, x, y, px, f, c, k);
    let px = q(14.5);
    let c = match d.good {
        Some(true) => LEAF,
        Some(false) => BLOOD,
        None => INK,
    };
    let change = d.text.split_once(" to ").filter(|_| d.text.len() < 18);
    let across = print.width(&d.head, px, Face::Text) + print.width(&d.text, q(19.0), Face::Text) + q(10.0);
    let mut y = y;
    if d.text.len() >= 18 || change.is_none() && across > wide {
        write(&d.head, x, y, q(13.0), Face::Text, FADED);
        return paragraph(print, &d.text, x, y + q(14.0), wide, px, c, k) + q(5.0);
    }
    if across > wide {
        // Too long to stand next to its numbers.
        write(&d.head, x, y, q(13.0), Face::Text, FADED);
        y += q(15.0);
    } else {
        write(&d.head, x, y + q(1.0), px, Face::Text, INK);
    }
    if let Some((a, b)) = change {
        let (wa, wb, s) = (print.width(a, px, Face::Text), print.width(b, q(19.0), Face::Digits), q(4.0));
        let bx = x + wide - wb;
        write(b, bx, y - q(2.0), q(19.0), Face::Digits, c);
        triangle([(bx - q(13.0), y + q(8.0) - s), (bx - q(13.0), y + q(8.0) + s), (bx - q(13.0) + s * 1.7, y + q(8.0))], c, k);
        write(a, bx - q(18.0) - wa, y + q(1.0), px, Face::Text, FADED);
    } else {
        let digits = d.text.chars().next().is_some_and(|c| c.is_ascii_digit() || c == '+');
        let (f, px) = if digits { (Face::Digits, q(19.0)) } else { (Face::Text, px) };
        write(&d.text, x + wide - print.width(&d.text, px, f), y - if digits { q(2.0) } else { -q(1.0) }, px, f, c);
    }
    y + q(20.0)
}

/// A tall bill, nailed to the wall.
fn nailed(hud: &Hud, [x, y, w, h]: [f32; 4]) {
    hud.print.surface("sheet", x + hud.px(4.0), y + hud.px(5.0), w, h, hud.px(22.0), INK, 0.6);
    hud.print.surface("sheet", x, y, w, h, hud.px(22.0), SLIP, 1.0);
    for nail in [x + hud.px(14.0), x + w - hud.px(14.0)] {
        disc(nail + hud.px(1.0), y + hud.px(11.0), hud.px(4.2), INK, 0.45);
        disc(nail, y + hud.px(9.5), hud.px(3.6), [74, 56, 50], 1.0);
        disc(nail - hud.px(1.0), y + hud.px(8.5), hud.px(1.4), [190, 170, 140], 1.0);
    }
}

/// The print that stands for one of your numbers.
fn sign(name: &str) -> &'static str {
    match name {
        "Damage" | "Damage at the tip" => "damage",
        "Pellets" | "Shells" => "capacity",
        "Cords" => "three_tails",
        "Attacks a second" => "rate",
        "Reach" => "reach",
        "Shove" => "shove",
        "Critical chance" => "crit_chance",
        "Critical damage" => "crit_damage",
        "Reload time" => "handling",
        "Running speed" => "speed",
        "Wax left" | "Full candle lasts" | "Wax per kill" => "wax",
        "Luck" | "Royal card chance" => "luck",
        "Mask hooks" => "hook",
        "Enemies" => "difficulty",
        _ => "health",
    }
}

/// Your level, and every number that describes you right now. While the paper is away, only its edge is there, with a
/// picture and a number for whatever changed. Those walk to their own lines when it comes over (`over` from 0 to 1).
/// With something else on the paper, only the edge is drawn, and it fades.
fn stats(hud: &Hud, sim: &Sim, r: &Run, [x, y, w, h]: [f32; 4], over: f32, mine: bool) {
    let (q, print) = (|v: f32| hud.px(v), hud.print);
    let edge = if mine { 1.0 } else { (1.0 - over * 3.0).max(0.0) };
    // What's only on the whole sheet.
    let k = if mine { (over * 2.0 - 1.0).max(0.0) } else { 0.0 };
    if edge <= 0.0 {
        return;
    }
    let mix = |a: f32, b: f32| if mine { a + (b - a) * over } else { a };
    let write = |s: &str, x: f32, y: f32, px: f32, f: Face, c: Rgb| if k > 0.0 { print.write(s, x, y, px, f, c, k) };
    let strip = q(STRIP);
    let (tx, end) = (x + q(29.0), x + w - q(12.0));
    let wide = end - tx;

    // Your level is on both. The number in the face for numbers: in the other one a 1 looks like an I.
    let number = r.level.to_string();
    let word = "Level ";
    let px = fit(print, word, q(32.0), Face::Title, wide - q(60.0));
    let long = print.width(word, px, Face::Title);
    let from = x + (w - long - print.width(&number, q(34.0), Face::Digits)) * 0.5;
    write(word, from, y + q(14.0), px, Face::Title, INK);
    let small = q(27.0);
    let away = x + (strip - print.width(&number, small, Face::Digits)) * 0.5;
    print.write(&number, mix(away, from + long), y + mix(q(17.0), q(12.0)), mix(small, q(34.0)), Face::Digits, BLOOD, edge);
    let by = y + q(52.0);
    let part = r.got as f32 / r.need.max(1) as f32;
    let (bx, bw) = (mix(x + q(9.0), tx), mix(strip - q(18.0), wide));
    print.surface("block", bx - q(2.0), by - q(2.0), bw + q(4.0), q(12.0), q(3.0), INK, 0.95 * edge);
    rect(bx, by, bw, q(8.0), [84, 62, 58], edge);
    rect(bx, by, bw * part.min(1.0), q(8.0), GOLD, edge);
    if k > 0.0 {
        // A nick for every kill.
        for i in 1..r.need.min(40) {
            rect(tx + wide * i as f32 / r.need.min(40) as f32, by, q(1.0), q(8.0), INK, 0.45 * k);
        }
        let next = format!("{} of {} kills to level {}", r.got, r.need, r.level + 1);
        let px = fit(print, &next, q(13.0), Face::Text, wide);
        write(&next, x + (w - print.width(&next, px, Face::Text)) * 0.5, by + q(12.0), px, Face::Text, FADED);
        scratch(hud, tx, y + q(82.0), wide, k);
    }

    let lines = gifts::numbers(sim);
    let groups = 1 + lines.windows(2).filter(|l| l[0].group != l[1].group).count();
    let head = q(20.0);
    let top = y + q(86.0);
    // Everything fits, whatever you have.
    let row = ((y + h - q(13.0) - top - groups as f32 * head) / lines.len().max(1) as f32).min(q(16.0));
    let px = row * 0.95;
    // On the edge, every picture is there once.
    let first = |i: usize| lines[i].good.is_some() && !lines[..i].iter().any(|l| l.good.is_some() && sign(l.name) == sign(lines[i].name));
    let marks = (0..lines.len()).filter(|i| first(*i)).count();
    let step = ((h - q(84.0)) / marks.max(1) as f32).min(q(56.0));
    let mut mark = 0;
    let mut at = top;
    let mut group = "";
    for (i, l) in lines.iter().enumerate() {
        if l.group != group {
            group = &l.group;
            let px = fit(print, group, q(16.0), Face::Title, wide);
            write(group, tx, at + q(2.0), px, Face::Title, BLOOD);
            let from = tx + print.width(group, px, Face::Title) + q(6.0);
            if end > from {
                rect(from, at + q(11.0), end - from, q(1.0), INK, 0.3 * k);
            }
            at += head;
        } else if i % 2 == 1 {
            rect(tx - q(4.0), at - q(0.5), wide + q(8.0), row, [150, 116, 80], 0.13 * k);
        }
        // How much it changed has a column of its own.
        let chips = q(44.0);
        if let Some(good) = l.good {
            let small = fit(print, &l.change, px * 0.95, Face::Text, chips - q(8.0));
            let cw = print.width(&l.change, small, Face::Text) + q(7.0);
            let (cx, cy) = (end - cw, at);
            let (ix, iy, side) = (tx - q(20.0), at + row * 0.5 - q(8.0), q(16.0));
            if first(i) {
                // From the edge to its line: the picture to the front of it, the number to the end.
                let (big, tall) = ((step * 0.52).min(q(29.0)), (step * 0.40).min(q(17.0)));
                let sy = y + q(78.0) + mark as f32 * step;
                mark += 1;
                let side = mix(big, side);
                print.picture(sign(l.name), mix(x + (strip - big) * 0.5, ix), mix(sy, iy), side, side, INK, None, edge);
                let short = if l.share.is_empty() { &l.change } else { &l.share };
                let sw = print.width(short, tall, Face::Digits);
                let (sx, sy) = (x + (strip - sw) * 0.5, sy + big - q(1.0));
                let gone = if mine { (1.0 - over * 2.0).max(0.0) } else { edge };
                if gone > 0.0 {
                    print.write(short, mix(sx, cx), mix(sy, cy), mix(tall, small), Face::Digits, if good { LEAF } else { BLOOD }, gone);
                }
            } else if k > 0.0 {
                print.picture(sign(l.name), ix, iy, side, side, INK, None, k);
            }
            if k > 0.0 {
                print.surface("block", cx, cy, cw, row - q(1.0), q(3.0), [46, 27, 34], k);
                write(&l.change, cx + q(3.5), cy + (row - small) * 0.5 - q(0.5), small, Face::Text, if good { BETTER } else { WORSE });
            }
        }
        if k > 0.0 {
            let vx = end - chips - q(4.0) - print.width(&l.now, px, Face::Text);
            write(&l.now, vx, at, px, Face::Text, INK);
            let name = fit(print, l.name, px, Face::Text, vx - tx - q(6.0));
            write(l.name, tx, at + (px - name) * 0.5, name, Face::Text, [84, 60, 50]);
        }
        at += row;
    }
}

/// What the picked thing is and does, where your numbers were.
fn explain(hud: &Hud, sim: &Sim, r: &Run, deck: &Deck, what: &What, [x, y, w, h]: [f32; 4], lift: f32) {
    let (q, print) = (|v: f32| hud.px(v), hud.print);
    let k = lift.clamp(0.0, 1.0);
    let y = y + (1.0 - k) * q(6.0);
    let (tx, wide) = (x + q(18.0), w - q(34.0));
    let write = |s: &str, x: f32, y: f32, px: f32, f: Face, c: Rgb| print.write(s, x, y, px, f, c, k);
    let block = |s: &str, y: f32, px: f32, c: Rgb| paragraph(print, s, tx, y, wide, px, c, k);
    let title = |name: &str, under: &str, c: Rgb| {
        let px = fit(print, name, q(30.0), Face::Title, wide);
        write(name, tx, y + q(20.0), px, Face::Title, INK);
        let end = paragraph(print, under, tx, y + q(23.0) + px, wide, q(14.0), c, k);
        scratch(hud, tx, end + q(6.0), wide, k);
        end + q(16.0)
    };
    let amount = |v: f32, whole: bool| if whole { format!("+{v:.0}") } else { format!("+{:.0}%", v * 100.0) };
    let big = |v: &str, y: f32| {
        write(v, tx, y, q(42.0), Face::Digits, BLOOD);
        y + q(46.0)
    };
    match what {
        What::Mask(i) => {
            let m = &r.masks[*i];
            let Some(def) = sim.data.masks.get(&m.id) else { return };
            let (text, grows, _) = def.says(r.gear.reloads());
            let levels = sim.data.run.masks.levels;
            let mut at = title(&def.name, &format!("Mask, level {} of {levels}", m.level), BLOOD);
            at = big(&amount(r.power(&m.id), def.whole), at);
            at = block(text, at, q(16.0), INK) + q(12.0);
            pips(hud, tx + wide * 0.5, at, wide / levels as f32 * 0.45, m.level, levels, (m.got / r.needs(&sim.data, m).max(0.01)).min(1.0));
            at += q(14.0);
            let how = if m.level < levels { format!("{}. {:.0} of {:.0} to the next level", grows, m.got.floor(), r.needs(&sim.data, m).ceil()) } else { "It can't grow any more".into() };
            at = block(&how, at, q(13.5), FADED) + q(10.0);
            for (id, s) in def.stitch.iter().filter(|(_, s)| r.gear.reloads() || !s.magazine).filter(|(id, _)| m.stitches.contains(*id)) {
                let (cx, cy, rad) = (tx + q(13.0), at + q(15.0), q(12.0));
                disc(cx, cy, rad + q(2.0), [158, 106, 58], k);
                disc(cx, cy, rad, [240, 230, 204], k);
                print.layer(&format!("real/sewn_{id}"), false, cx - rad * 0.84, cy - rad * 0.84, rad * 1.68, rad * 1.68, [255; 3], k);
                write(&s.name, tx + q(32.0), at, fit(print, &s.name, q(17.0), Face::Title, wide - q(32.0)), Face::Title, INK);
                at = paragraph(print, &s.text, tx + q(32.0), at + q(18.0), wide - q(32.0), q(12.5), INK, k).max(at + q(32.0)) + q(6.0);
            }
        }
        What::Sack(id) => {
            let Some(p) = sim.data.parts.get(&r.weapon).and_then(|a| a.get(id)) else { return };
            let rank = p.rank.min(2);
            let place = r.place_for(&sim.data, id);
            let mut at = title(&p.name, &format!("{}, for your {}, in your sack", RANKS[rank], place.to_lowercase()), TONES[rank]);
            at = block(&p.text, at, q(16.0), INK) + q(10.0);
            write("What it would change", tx, at, q(13.0), Face::Text, FADED);
            at += q(18.0);
            let card = Card { what: Thing::Part(id.clone()), rank, price: 0 };
            for d in gifts::details(&sim.data, r, &sim.seconds, &card) {
                if at > y + h - q(100.0) {
                    break;
                }
                at = detail(hud, &d, tx, wide, at, k);
            }
            if at < y + h - q(80.0) {
                block("The weaponsmith can put it on.", at + q(6.0), q(13.0), FADED);
            }
        }
        What::Carried(id) => {
            let Some(def) = sim.data.items.get(id) else { return };
            let (sort, color) = sort(def.kind);
            let mut at = title(&def.name, sort, color);
            at = block(&def.text, at, q(17.0), INK) + q(10.0);
            if let Some(now) = sim::items::state(&sim.data, r, id) {
                scratch(hud, tx, at, wide, k);
                block(&now, at + q(9.0), q(16.0), BLOOD);
            }
        }
        What::Learned(s) => {
            let def = &sim.data.run.cards[s];
            let mut at = title(&def.name, "What you learned", BLOOD);
            // The card itself, and how much of it you have.
            let say = words(&sim.data, r, &Card { what: Thing::Stat(*s), rank: 0, price: 0 });
            let v = amount(r.get(*s), def.whole);
            deck.stamp(hud, &say.art, if r.has(*s) { 2 } else { 1 }, &v, [tx + (wide - q(78.0)) * 0.5, at, q(78.0), q(100.0)]);
            at += q(112.0);
            at = block(&format!("{v} {}", gifts::stat_text(&sim.data, r, *s)), at, q(18.0), INK) + q(10.0);
            scratch(hud, tx, at, wide, k);
            write("The Royal one also gives you", tx, at + q(10.0), q(13.0), Face::Text, FADED);
            at = block(&def.royal, at + q(27.0), q(15.0), if r.has(*s) { INK } else { FADED });
            if !r.has(*s) {
                write("You don't have it yet", tx, at + q(4.0), q(12.5), Face::Text, FADED);
            }
        }
        What::Hook => {
            let at = title("Room for a mask", "An empty hook on your belt", BLOOD);
            let s = q(90.0);
            print.picture("hook", tx + (wide - s) * 0.5, at, s, s, INK, Some([150, 138, 124]), k);
            block("The next mask you get hangs here.", at + s + q(10.0), q(16.0), INK);
        }
        What::Weapon | What::Place(..) => {}
    }
}

/// What a kind of item is called, and in which colour.
fn sort(k: sim::data::ItemKind) -> (&'static str, Rgb) {
    match k {
        sim::data::ItemKind::Item => ("An item", TONES[1]),
        sim::data::ItemKind::Relic => ("A relic", [86, 74, 82]),
        sim::data::ItemKind::Single => ("One of a kind", BLOOD),
        sim::data::ItemKind::Gear => ("Gear", [92, 70, 50]),
    }
}
/// An item from its hook down, as large as fits.
pub fn charm(on: &mut ffi::RenderTexture2D, fine: &Fine, name: &str, turn: f32, nod: f32, swing: f32) {
    let Some((long, wide)) = fine.cuts.shape(name) else { return };
    let size = (1.84 / long).min(0.96 / wide);
    fine.cuts.draw(on, &[Hung { name, at: (0.0, 0.94), size, turn, nod, swing, light: 1.0 }]);
}

/// The other place an arm part can go, when it is free.
fn other_arm(sim: &Sim, r: &Run, id: &str) -> Option<String> {
    let slots = gifts::places_for(&sim.data, &r.weapon, id);
    if slots.len() < 2 {
        return None;
    }
    let now = r.slot_of(&sim.data, id)?;
    slots.into_iter().find(|s| *s != now && r.in_place(&sim.data, s).is_none())
}

/// The arrows, whatever they are pressed on.
pub fn arrows(c: &Controls) -> (i32, i32) {
    let hit = |k: i32| unsafe { ffi::IsKeyPressed(k) || ffi::IsKeyPressedRepeat(k) } as i32;
    ((c.nudge.0 + hit(262) - hit(263)).clamp(-1, 1), (c.nudge.1 + hit(264) - hit(265)).clamp(-1, 1))
}
