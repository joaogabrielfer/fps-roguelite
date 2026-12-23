//! What you carry, while the game waits: you on a small stage on the left, holding out your weapon with a name for
//! every place on it, and on the right everything that hangs: your masks, what you learned, and your sack below.
//! Whatever you point at, the camera looks at it on you. Whatever you take in your hand comes close, can be turned around, and tells everything.

use crate::cards::{Deck, Printed, drop_target, printed, wrapped};
use crate::controls::Controls;
use crate::fine::{Fine, Held, Laid};
use crate::gfx::{Rgb, arc, disc, glow, rect, shade, stroke, triangle};
use crate::hud::{BLOOD, GOLD, Hud, INK, PAPER, RED, rooms, spread};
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
    /// Where every place of the weapon is on the stage, from -1 to 1 across and up.
    pub stage: Vec<(String, (f32, f32))>,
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
    /// Where the names of the places stand, once the stage is there.
    names: Vec<(String, f32)>,
    /// The mouse was here when the camera went to a part. Everything moves then, so it stays picked until the mouse leaves.
    went: Option<(f32, f32)>,
    /// What the camera looks at. With the mouse it only follows once you rest on something.
    look: usize,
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
}

const STATS: [Stat; 12] = [
    Stat::Damage, Stat::Rate, Stat::CritChance, Stat::CritDamage, Stat::Reach, Stat::Shove, Stat::Handling, Stat::Capacity, Stat::Speed, Stat::Health, Stat::Wax, Stat::Luck,
];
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
        self.lift = vec![0.0; self.items.len()];
        (self.open, self.from_menu, self.age, self.turn, self.at) = (true, from_menu, 0.0, 0.0, usize::MAX);
        (self.went, self.zoom, self.away) = (None, 0.0, 0.0);
        (self.look, self.by_mouse, self.rest, self.off) = (usize::MAX, false, 0.0, 0.0);
        self.names.clear();
    }

    pub fn close(&mut self) {
        self.put_back();
        self.items.drain(..).filter_map(|i| i.picture).for_each(drop_target);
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
        (self.at, self.look) = (at, at);
        self.age = 9.0;
        self.zoom = self.near() as u8 as f32;
        self.away = self.at_weapon() as u8 as f32;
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
            Some(What::Place(..)) if self.at_weapon() => 0.18,
            Some(What::Place(..)) => 0.55,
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
                What::Sack(id) => id,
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
        // You have the left half, everything that hangs the right one.
        let half = hud.w * 0.535;
        // It makes room while you look at the weapon.
        let out = self.away * self.away * (3.0 - 2.0 * self.away) * (hud.w - half + q(100.0));
        let (left, right) = (half + out, hud.w - q(18.0) + out);
        let middle = (left + right) * 0.5;

        // The curtain gets darker where there is something to read.
        let n = 24;
        for i in 0..n {
            let x = left - q(80.0) + i as f32 * q(5.0);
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
        let each = if learned > 7 { learned.div_ceil(2) } else { learned.max(1) };
        let (sw, sh) = if learned > 7 { (q(46.0), q(59.0)) } else { (q(53.0), q(68.0)) };
        let line = |row: usize, x: f32| q(233.0) + row as f32 * (sh + q(22.0)) + bow(x);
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
            let edges = (q(16.0), half - q(24.0));
            let gap = ((edges.1 - edges.0 - wide.iter().sum::<f32>()) / all.len().max(2) as f32).clamp(q(4.0), q(20.0));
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
        let mut nth = [0usize; 5];
        let at: Vec<[f32; 4]> = self
            .items
            .iter()
            .map(|it| {
                let row_of = it.row + matches!(it.what, What::Sack(_) | What::Learned(_)) as usize;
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
                        [x, row + q(16.0), long(p) * 0.5 + q(3.0), q(18.0)]
                    }
                    What::Sack(_) => [sack + (i as f32 + 0.5) * q(56.0), low, side * 0.5, side * 0.5],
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
        if d.step != (0, 0) {
            self.at = self.step(d.step, &at).unwrap_or(self.at);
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
            self.at = on.unwrap_or(self.at);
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
        for row in 0..strings {
            let y = |x: f32| if row == 0 { sag(x) } else { line(row - 1, x) };
            for (dy, thick, c, a) in [(q(2.0), 2.4, INK, 0.5), (0.0, 2.2, [96, 74, 48], 1.0), (-q(0.5), 1.0, [196, 164, 112], 1.0)] {
                for i in 0..n {
                    stroke(x(i), y(x(i)) + dy, x(i + 1), y(x(i + 1)) + dy, q(thick), c, a);
                }
            }
        }
        let quiet = [206, 190, 156];
        hud.say("Your belt", left, q(10.0), 1, quiet);
        if learned > 0 {
            hud.say("What you learned", left, q(210.0), 1, quiet);
        } else {
            hud.say_mid("Every few kills you learn something. It will hang here.", middle, q(290.0), 1, quiet);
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
                    hud.say_mid("Room for a mask", x, sag(x) + q(66.0), 1, [160, 146, 130]);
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
                        let (sx, sy, r) = (x + s * 0.41, y - q(20.0) + j as f32 * q(34.0), q(15.0));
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

        // --- The name of the picked one, on a slip of paper next to it ---
        if let (Some(it), Some([x, y, _, h])) = (self.items.get(self.at), at.get(self.at).copied())
            && let Some((name, under)) = label(sim, r, &it.what)
        {
            let lift = self.lift[self.at];
            let (px, small) = (q(19.0), q(13.5));
            let lines = wrapped(hud.print, &under, small, q(230.0));
            let long = lines.iter().map(|l| hud.print.width(l, small, Face::Text)).fold(hud.print.width(&name, px, Face::Title), f32::max) + q(26.0);
            let tall = q(28.0) + lines.len() as f32 * small * 1.02 + q(6.0);
            let place = matches!(it.what, What::Place(..));
            let lx = if place { (x - long * 0.5).clamp(q(12.0), hud.w - q(12.0) - long) } else { (x - long * 0.5).clamp(left - q(20.0), right - long + q(8.0)) };
            // Below it, or above when there's no room left.
            let below = y + h + q(9.0);
            let ly = if place || below + tall > hud.h - q(26.0) { y - h - q(9.0) - tall } else { below } + (1.0 - lift) * q(6.0);
            hud.print.surface("block", lx + q(2.0), ly + q(3.5), long, tall, q(7.0), INK, 0.6 * lift);
            hud.print.surface("block", lx, ly, long, tall, q(7.0), [236, 222, 188], lift);
            hud.print.write(&name, lx + q(13.0), ly + q(6.0), px, Face::Title, INK, lift);
            for (i, l) in lines.iter().enumerate() {
                hud.print.write(l, lx + q(13.0), ly + q(27.0) + i as f32 * small * 1.02, small, Face::Text, [84, 60, 50], lift);
            }
        }
        let near = self.items.get(self.at).is_some_and(|i| !matches!(i.what, What::Hook | What::Place(_, None)));
        let how = if near { format!("{}   take a closer look", if c.on_pad { "A" } else { "Click" }) } else { format!("{} at anything", if c.on_pad { "Move" } else { "Point" }) };
        hud.say_mid(&how, if self.at_weapon() { hud.w * 0.5 } else { middle }, q(520.0), 1, quiet);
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
            What::Weapon => if sx > 0 { mask() } else { place(0) },
            What::Place(p, _) => {
                let n = self.names.iter().position(|n| n.0 == *p)?;
                match (sx, sy) {
                    (1, _) => place(n + 1).or_else(mask),
                    (-1, _) => place(n.wrapping_sub(1)),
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
                next.or_else(|| if sx < 0.0 { place(self.names.len().wrapping_sub(1)) } else { None })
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
        What::Place(_, Some(id)) => part(id).map(|p| (p.name.clone(), p.text.clone()))?,
        What::Sack(id) => part(id).map(|p| (p.name.clone(), format!("{}. For your {}: a weaponsmith can put it on", p.text.trim_end_matches('.'), p.place)))?,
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
