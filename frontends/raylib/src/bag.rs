//! What you carry, while the game waits: you on a small stage on the left, and on the right your masks on their
//! string, your weapon with every place on it, your sack and what you learned. Whatever you point at, the camera
//! looks at it on you. Whatever you take in your hand comes close, can be turned around, and tells everything.

use crate::cards::{Deck, Printed, drop_target, printed, wrapped};
use crate::controls::Controls;
use crate::fine::{Fine, Held, Laid};
use crate::gfx::{Rgb, arc, disc, glow, rect, ring, shade, stroke, triangle};
use crate::hud::{BLOOD, GOLD, Hud, INK, PAPER, RED, rooms};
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
    weapon: Option<ffi::RenderTexture2D>,
    /// What the weapon was last drawn with: the place that is lit.
    lit: Option<String>,
    at: usize,
    close: Option<Close>,
    lift: Vec<f32>,
    /// How far you turned yourself, in radians.
    pub turn: f32,
    age: f32,
    pub sound: bool,
}

const STATS: [Stat; 12] = [
    Stat::Damage, Stat::Rate, Stat::CritChance, Stat::CritDamage, Stat::Reach, Stat::Shove, Stat::Handling, Stat::Capacity, Stat::Speed, Stat::Health, Stat::Wax, Stat::Luck,
];
/// How much wider than high the picture of the weapon is.
const LONG: f32 = 4.2;
/// Better and worse, on paper.
const LEAF: Rgb = [44, 104, 62];
const FADED: Rgb = [118, 92, 78];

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
        let all = sim.data.parts.get(&r.weapon);
        let place = |id: &String| all.and_then(|a| a.get(id)).map(|p| p.place.clone());
        let mut places: Vec<String> = all.map(|a| a.values().map(|p| p.place.clone()).collect()).unwrap_or_default();
        places.sort();
        places.dedup();
        for p in places {
            let on = r.parts.iter().find(|id| place(id).as_ref() == Some(&p)).cloned();
            put(What::Place(p, on), 2, Focus::Weapon);
        }
        for id in &r.sack {
            put(What::Sack(id.clone()), 2, Focus::You);
        }
        for s in STATS {
            if r.get(s) > 0.0 {
                put(What::Learned(s), 3, Focus::You);
            }
        }
        self.lift = vec![0.0; self.items.len()];
        (self.open, self.from_menu, self.age, self.turn, self.at) = (true, from_menu, 0.0, 0.0, usize::MAX);
    }

    pub fn close(&mut self) {
        self.put_back();
        self.items.drain(..).filter_map(|i| i.picture).for_each(drop_target);
        self.weapon.take().map(drop_target);
        self.lit = None;
        self.open = false;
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
        self.at = at;
        self.age = 9.0;
        if let Some(l) = self.lift.get_mut(at) {
            *l = 1.0;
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

    /// What the camera should look at.
    pub fn focus(&self) -> Focus {
        self.items.get(self.at).map_or(Focus::You, |i| i.look.clone())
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
                What::Place(_, Some(id)) | What::Sack(id) => id,
                _ => continue,
            };
            let first = it.picture.is_none();
            if first && new == 0 {
                continue;
            }
            let side = high * if it.row == 0 { 0.27 } else { 0.13 };
            let on = it.picture.get_or_insert_with(|| printed(side, side, || {}));
            let lift = self.lift.get(i).copied().unwrap_or(0.0);
            if first {
                new -= 1;
            }
            if first || lift > 0.01 && it.row == 0 {
                let sway = (self.age * 1.3).sin() * 0.35 * lift;
                fine.draw(on, name, Held { turn: 0.22 + sway, lean: 0.05, near: 0.93, ..Default::default() });
            }
        }
        let lit = match self.items.get(self.at).map(|i| &i.what) {
            Some(What::Place(p, _)) => Some(p.clone()),
            _ => None,
        };
        if self.weapon.is_none() || lit != self.lit {
            let on = self.weapon.get_or_insert_with(|| printed(high * 0.24 * LONG, high * 0.24, || {}));
            let part = self.items.get(self.at).and_then(|i| if let What::Place(_, p) = &i.what { p.as_deref() } else { None });
            let spot = lit.as_ref().filter(|_| part.is_none()).and_then(|p| deck.place(p)).map(|b| (b, 0.8, [0.10, 0.05, 0.04, 0.62]));
            if let Some(w) = sim.weapon() {
                fine.laid(on, &w.model, &r.parts, &Laid { new: part, held: Held { lean: 0.10, spot, ..Default::default() }, ..Default::default() });
            }
            self.lit = lit;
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
                        fine.laid(on, &w.model, &r.parts, &Laid { held: Held { near: 0.96, ..h }, ..Default::default() });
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
                What::Hook => {}
            }
        }
    }

    pub fn run(&mut self, hud: &Hud, d: &Did, c: &Controls, sim: &Sim, deck: &Deck, dt: f32) {
        self.age += dt;
        self.sound = false;
        let Some(r) = &sim.run else { return };
        let enter = unsafe { ffi::IsKeyPressed(257) || ffi::IsGamepadButtonPressed(0, 7) };
        if self.close.is_some() {
            self.hold(hud, d, c, sim, r, deck, dt, enter);
            return;
        }
        let q = |v: f32| hud.px(v);
        // As wide as the screen allows, next to you.
        let (left, right) = (hud.w * 0.40, hud.w - q(16.0));
        let k = ((right - left) / q(560.0)).min(1.15);

        // The curtain gets darker where there is something to read.
        let n = 24;
        for i in 0..n {
            let x = left - q(60.0) + i as f32 * q(5.0);
            rect(x, 0.0, if i == n - 1 { hud.w - x } else { q(5.0) }, hud.h, INK, 0.62 * (i + 1) as f32 / n as f32);
        }

        // --- Where everything is: its middle, and half its width and height ---
        let string = q(30.0);
        let sag = |x: f32| string + (1.0 - ((x - left) / (right - left) * 2.0 - 1.0).powi(2)) * q(7.0);
        let count = |row: usize| self.items.iter().filter(|i| i.row == row).count();
        let (wide, tall) = (q(440.0) * k, q(440.0) * k / LONG);
        let spares = sim.data.run.parts.sack.max(r.sack.len());
        let places = self.items.iter().filter(|i| matches!(i.what, What::Place(..))).count();
        let sack = right - q(6.0) - spares as f32 * q(39.0) * k;
        let step = ((sack - q(18.0) * k - left) / places.max(1) as f32).min(q(96.0) * k);
        let mut nth = [0usize; 5];
        let at: Vec<[f32; 4]> = self
            .items
            .iter()
            .map(|it| {
                let row = it.row + matches!(it.what, What::Sack(_) | What::Learned(_)) as usize;
                let i = nth[row] as f32;
                nth[row] += 1;
                match it.what {
                    What::Mask(_) | What::Hook => {
                        let step = ((right - left) / count(0).max(3) as f32).min(q(190.0));
                        let x = left + step * (i + 0.5);
                        [x, sag(x) + q(66.0), q(56.0), q(66.0)]
                    }
                    What::Weapon => [left + wide * 0.5 + (right - left - wide) * 0.5, q(232.0), wide * 0.5, tall * 0.5],
                    What::Place(..) => [left + step * (i + 0.5), q(313.0), q(22.0) * k, q(22.0) * k],
                    What::Sack(_) => [sack + (i + 0.5) * q(39.0) * k, q(313.0), q(17.0) * k, q(17.0) * k],
                    What::Learned(_) => {
                        let step = (q(50.0)).min((right - left) / count(3).max(1) as f32);
                        [left + step * (i + 0.5), q(406.0), step * 0.44, q(32.0)]
                    }
                }
            })
            .collect();

        // --- What you point at ---
        let was = self.at;
        if d.step != (0, 0) && !self.items.is_empty() {
            self.at = if self.at >= self.items.len() {
                0
            } else {
                // The nearest one that way. What is off to the side counts as farther.
                let from = at[self.at];
                let (sx, sy) = (d.step.0 as f32, d.step.1 as f32);
                let far = |p: &[f32; 4]| {
                    let (dx, dy) = (p[0] - from[0], p[1] - from[1]);
                    let ahead = dx * sx + dy * sy;
                    (ahead > q(8.0)).then_some(ahead + 2.5 * (dx * sy).abs().max((dy * sx).abs()))
                };
                (0..at.len()).filter(|i| *i != self.at).filter_map(|i| Some((i, far(&at[i])?))).min_by(|a, b| a.1.total_cmp(&b.1)).map_or(self.at, |b| b.0)
            };
        }
        let on = (0..at.len()).rev().find(|&i| {
            let [x, y, w, h] = at[i];
            (d.mouse.0 - x).abs() < w + q(3.0) && (d.mouse.1 - y).abs() < h + q(3.0)
        });
        if d.mouse_moved && d.drag.is_none() && d.mouse.0 > left {
            if let Some(i) = on {
                self.at = i;
            }
        }
        if self.at != was {
            self.sound = true;
            self.turn = 0.0;
        }
        if d.mouse.0 < left || on.is_none() {
            self.turn += d.drag.map_or(0.0, |d| d.0) * 0.008;
        }
        self.turn += d.turn.0 * dt * 3.0;
        let ease = 1.0 - (-dt * 16.0).exp();
        for (i, l) in self.lift.iter_mut().enumerate() {
            *l += ((i == self.at) as u8 as f32 - *l) * ease;
        }

        // --- The string, and what is written over each part ---
        let n = 24;
        let x = |i: usize| left + (right - left) * i as f32 / n as f32;
        for (dy, thick, c, a) in [(q(2.0), 2.4, INK, 0.5), (0.0, 2.2, [96, 74, 48], 1.0), (-q(0.5), 1.0, [196, 164, 112], 1.0)] {
            for i in 0..n {
                stroke(x(i), sag(x(i)) + dy, x(i + 1), sag(x(i + 1)) + dy, q(thick), c, a);
            }
        }
        let quiet = [206, 190, 156];
        hud.say("Your belt", left, q(8.0), 1, quiet);
        let name = sim.data.weapons.get(&r.weapon).map_or("", |w| &w.name);
        hud.say(name, left, q(181.0), 1, quiet);
        hud.say_mid(&format!("In your sack: {}", r.sack.len()), (sack + right - q(6.0)) * 0.5, q(338.0), 1, quiet);
        hud.say(if count(3) > 0 { "What you learned" } else { "Every few kills you learn something. It's kept here." }, left, q(355.0), 1, quiet);

        // --- Everything itself, the picked one last ---
        for i in 0..spares {
            let (x, s) = (sack + (i as f32 + 0.5) * q(39.0) * k, q(34.0) * k);
            hud.print.surface("block", x - s * 0.5 - q(1.5), q(313.0) - s * 0.5 - q(1.5), s + q(3.0), s + q(3.0), q(6.0), INK, 0.85);
            hud.print.surface("block", x - s * 0.5, q(313.0) - s * 0.5, s, s, q(6.0), if i < r.sack.len() { [128, 98, 62] } else { [54, 36, 32] }, 1.0);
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
                    hud.say_mid("Room for a mask", x, sag(x) + q(66.0), 1, [160, 146, 130]);
                }
                What::Mask(m) => {
                    let m = &r.masks[*m];
                    let s = q(118.0) * (1.0 + 0.10 * lift);
                    // The cord it hangs from.
                    stroke(x, sag(x), x, y - s * 0.30, q(2.2), [60, 42, 30], 1.0);
                    if let Some(p) = &it.picture {
                        hud.thing(p, x, y - q(2.0), s, s, 1.0);
                    }
                    hud.pin(x, sag(x) - q(1.0), 0.7);
                    // What is sewn on it hangs from its side.
                    for (j, s) in m.stitches.iter().enumerate() {
                        let (sx, sy, r) = (x + q(48.0), y - q(20.0) + j as f32 * q(34.0), q(15.0));
                        disc(sx + q(1.5), sy + q(2.0), r + q(2.5), INK, 0.6);
                        disc(sx, sy, r + q(2.5), [158, 106, 58], 1.0);
                        disc(sx, sy, r, [232, 220, 190], 1.0);
                        hud.print.layer(&format!("real/sewn_{s}"), false, sx - r * 0.84, sy - r * 0.84, r * 1.68, r * 1.68, [255; 3], 1.0);
                    }
                    let d = sim.data.masks.get(&m.id);
                    let y = sag(x) + q(125.0);
                    hud.fit_mid(d.map_or("", |d| &d.name), x, y, q(150.0), q(19.0), if i == self.at { GOLD } else { PAPER });
                    pips(hud, x, y + q(23.0), q(6.6), m.level, sim.data.run.masks.levels, (m.got / r.needs(&sim.data, m).max(0.01)).min(1.0));
                }
                What::Weapon => {
                    let k = 1.0 + 0.03 * lift;
                    if let Some(p) = &self.weapon {
                        hud.thing(p, x, y, w * 2.0 * k, h * 2.0 * k, 1.0);
                    }
                }
                What::Place(name, part) => {
                    let on = i == self.at;
                    disc(x, y, w + q(3.5 + 2.0 * lift), INK, 0.85);
                    disc(x, y, w, [38, 20, 18], 1.0);
                    if part.is_some() {
                        ring(x, y, w + q(1.5 + 1.5 * lift), q(3.0 + lift), if on { [255, 214, 110] } else { [206, 150, 52] }, 1.0);
                    } else {
                        for a in 0..10 {
                            arc(x, y, w + q(1.0), q(1.8), a as f32 * 36.0, a as f32 * 36.0 + 20.0, if on { GOLD } else { [140, 112, 90] }, 1.0);
                        }
                    }
                    if let Some(p) = &it.picture {
                        hud.thing(p, x, y, w * 1.74, w * 1.74, 1.0);
                    }
                    hud.say_mid(name, x, q(338.0), 1, if on { [255, 214, 110] } else if part.is_some() { [244, 216, 158] } else { [160, 138, 118] });
                }
                What::Sack(_) => {
                    if let Some(p) = &it.picture {
                        hud.thing(p, x, y, w * 2.0 * (1.0 + 0.2 * lift), w * 2.0 * (1.0 + 0.2 * lift), 1.0);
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
                }
            }
        }

        // --- The name of the picked one, on a slip of paper next to it ---
        if let (Some(it), Some([x, y, _, h])) = (self.items.get(self.at), at.get(self.at).copied())
            && let Some((name, under)) = label(sim, r, &it.what)
        {
            let lift = self.lift[self.at];
            let (px, small) = (q(19.0), q(13.5));
            let lines = wrapped(hud.print, &under, small, q(230.0));
            let long = lines.iter().map(|l| hud.print.width(l, small, Face::Text)).fold(hud.print.width(&name, px, Face::Title), f32::max) + q(26.0);
            let tall = q(28.0) + lines.len() as f32 * small * 1.02 + q(6.0);
            let lx = (x - long * 0.5).clamp(left - q(20.0), right - long + q(8.0));
            // Below it, or above when there's no room left.
            let below = y + h + q(9.0);
            let ly = if below + tall > hud.h - q(26.0) { y - h - q(9.0) - tall } else { below } + (1.0 - lift) * q(6.0);
            hud.print.surface("block", lx + q(2.0), ly + q(3.5), long, tall, q(7.0), INK, 0.6 * lift);
            hud.print.surface("block", lx, ly, long, tall, q(7.0), [236, 222, 188], lift);
            hud.print.write(&name, lx + q(13.0), ly + q(6.0), px, Face::Title, INK, lift);
            for (i, l) in lines.iter().enumerate() {
                hud.print.write(l, lx + q(13.0), ly + q(27.0) + i as f32 * small * 1.02, small, Face::Text, [84, 60, 50], lift);
            }
        }
        let mid = (left + right) * 0.5;
        let near = self.items.get(self.at).is_some_and(|i| !matches!(i.what, What::Hook | What::Place(_, None)));
        let how = if near { format!("{}   take a closer look", if c.on_pad { "A" } else { "Click" }) } else { format!("{} at anything", if c.on_pad { "Move" } else { "Point" }) };
        hud.say_mid(&how, mid, q(518.0), 1, quiet);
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
        let so_far = if place.kind == Stop::Calm { format!("After {act}   {time}") } else { format!("{act}, fight {} of {}   {time}", r.fights + 1, rooms(r)) };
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
        let fit = |s: &str, px: f32, f: Face| px * (wide / print.width(s, px, f)).min(1.0);
        let block = |s: &str, x: f32, mut y: f32, wide: f32, px: f32, c: Rgb| {
            for l in wrapped(print, s, px, wide) {
                write(&l, x, y, px, Face::Text, c);
                y += px * 1.02;
            }
            y
        };
        let rule = |y: f32| {
            for i in 0..26 {
                let a = tx + wide * i as f32 / 26.0;
                stroke(a, y + ((i * 7 % 3) as f32 - 1.0) * q(0.35), a + wide / 40.0, y, q(1.2), INK, 0.55 * k);
            }
        };
        let row = |d: &Detail, y: f32| {
            // What it is on the left, how much on the right.
            let px = q(14.5);
            let c = match d.good {
                Some(true) => LEAF,
                Some(false) => BLOOD,
                None => INK,
            };
            let short = d.text.len() < 18;
            if !short {
                write(&d.head, tx, y, q(13.0), Face::Text, FADED);
                return block(&d.text, tx, y + q(14.0), wide, px, c) + q(5.0);
            }
            write(&d.head, tx, y + q(1.0), px, Face::Text, INK);
            if let Some((a, b)) = d.text.split_once(" to ") {
                let (wa, wb, s) = (print.width(a, px, Face::Text), print.width(b, q(19.0), Face::Digits), q(4.0));
                let bx = tx + wide - wb;
                write(b, bx, y - q(2.0), q(19.0), Face::Digits, c);
                triangle([(bx - q(13.0), y + q(8.0) - s), (bx - q(13.0), y + q(8.0) + s), (bx - q(13.0) + s * 1.7, y + q(8.0))], c, k);
                write(a, bx - q(18.0) - wa, y + q(1.0), px, Face::Text, FADED);
            } else {
                let digits = d.text.chars().next().is_some_and(|c| c.is_ascii_digit() || c == '+');
                let (f, px) = if digits { (Face::Digits, q(19.0)) } else { (Face::Text, px) };
                write(&d.text, tx + wide - print.width(&d.text, px, f), y - if digits { q(2.0) } else { -q(1.0) }, px, f, c);
            }
            y + q(20.0)
        };
        let title = |name: &str, under: &str, c: Rgb| {
            let px = fit(name, q(42.0), Face::Title);
            write(name, tx, y + q(20.0), px, Face::Title, INK);
            write(under, tx, y + q(24.0) + px, q(14.5), Face::Text, c);
            rule(y + q(47.0) + px);
            y + q(56.0) + px
        };
        const RANKS: [&str; 3] = ["Worn", "Fine", "Royal"];
        const TONES: [Rgb; 3] = [[104, 88, 78], [22, 100, 94], [150, 34, 30]];
        match &what {
            What::Mask(i) => {
                let m = &r.masks[*i];
                let Some(def) = sim.data.masks.get(&m.id) else { return };
                let levels = sim.data.run.masks.levels;
                let mut y = title(&def.name, &format!("Mask, level {} of {levels}", m.level), BLOOD);
                let much = |v: f32| if def.whole { format!("+{v:.0}") } else { format!("+{:.0}%", v * 100.0) };
                let px = q(46.0);
                let v = much(r.power(&m.id));
                write(&v, tx, y, px, Face::Digits, BLOOD);
                let nw = print.width(&v, px, Face::Digits) + q(12.0);
                let lines = wrapped(print, &def.text, q(16.0), wide - nw);
                block(&def.text, tx + nw, y + px * 0.5 - lines.len() as f32 * q(8.5), wide - nw, q(16.0), INK);
                y += px + q(6.0);
                pips(hud, tx + wide * 0.5, y + q(4.0), wide / levels as f32 * 0.45, m.level, levels, (m.got / r.needs(&sim.data, m).max(0.01)).min(1.0));
                y += q(17.0);
                let how = if m.level < levels { format!("{}. {:.0} of {:.0} to the next level", def.grows, m.got.floor(), r.needs(&sim.data, m).ceil()) } else { "It can't grow any more".into() };
                y = block(&how, tx, y, wide, q(14.0), FADED) + q(8.0);
                rule(y);
                y += q(8.0);
                for (id, s) in &def.stitch {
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
                for d in numbers(sim) {
                    y = row(&d, y);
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
                let under = format!("{}, {}", RANKS[rank], if on { format!("on your {}", p.place.to_lowercase()) } else { format!("for your {}, in your sack", p.place.to_lowercase()) });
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
                    block("A workbench or the weaponsmith can put it on.", tx, y + q(6.0), wide, q(14.0), FADED);
                }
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
        let how = if c.on_pad { "Right stick turns it     Left and right: the next one     B   back".to_string() } else { "Drag to turn it     Arrows: the next one     Esc   back".to_string() };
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

/// Its name, and in a few words what it does.
fn label(sim: &Sim, r: &Run, what: &What) -> Option<(String, String)> {
    let part = |id: &String| sim.data.parts.get(&r.weapon)?.get(id);
    Some(match what {
        // They have their names under them already.
        What::Mask(i) => {
            let m = &r.masks[*i];
            let d = sim.data.masks.get(&m.id)?;
            let v = r.power(&m.id);
            (if d.whole { format!("+{v:.0}") } else { format!("+{:.0}%", v * 100.0) }, d.text.clone())
        }
        What::Hook | What::Weapon | What::Place(_, None) => return None,
        What::Place(_, Some(id)) | What::Sack(id) => part(id).map(|p| (p.name.clone(), p.text.clone()))?,
        What::Learned(s) => {
            let d = sim.data.run.cards.get(s)?;
            (d.name.clone(), if r.has(*s) { d.royal.clone() } else { d.text.clone() })
        }
    })
}

/// Your weapon in numbers, with everything you have.
fn numbers(sim: &Sim) -> Vec<Detail> {
    let Some(w) = sim.weapon() else { return vec![] };
    let a = &w.attack;
    let n = |v: f32| if v >= 20.0 || v.fract().abs() < 0.01 { format!("{v:.0}") } else if v >= 3.0 { format!("{v:.1}") } else { format!("{v:.2}") };
    let line = |head: &str, text: String| Detail { head: head.into(), text, good: None };
    let mut all = vec![line("Damage", n(a.damage))];
    if a.pellets > 1 {
        all.push(line(if w.magazine > 0 { "Pellets" } else { "Cords" }, a.pellets.to_string()));
    }
    all.push(line("Reach in metres", n(a.range)));
    all.push(line("Attacks a second", n(1.0 / a.cooldown.max(0.01))));
    if w.magazine > 0 {
        all.push(line("Shells", w.magazine.to_string()));
        all.push(line("Seconds to reload", n(w.reload)));
    }
    all
}

/// The arrows, whatever they are pressed on.
pub fn arrows(c: &Controls) -> (i32, i32) {
    let hit = |k: i32| unsafe { ffi::IsKeyPressed(k) || ffi::IsKeyPressedRepeat(k) } as i32;
    ((c.nudge.0 + hit(262) - hit(263)).clamp(-1, 1), (c.nudge.1 + hit(264) - hit(265)).clamp(-1, 1))
}
