//! The try-out table of the grey room: shelves with everything there is. A click puts a thing on you, another one takes it off.
//! On the right you always see what you have on. The console does the same by typing, see console.rs.

use crate::cards::{drop_target, printed, wrapped};
use crate::console::{Act, id_of};
use crate::controls::Controls;
use crate::fine::{Fine, Held, Laid};
use crate::gfx::{Rgb, disc, rect};
use crate::hud::{Hud, INK, PAPER};
use crate::print::Face;
use raylib::ffi;
use sim::gifts::{self, Entry, Thing};
use sim::{Command, Sim};
use std::collections::BTreeMap;

const LIT: Rgb = [255, 214, 110];
const QUIET: Rgb = [206, 184, 150];
const FAINT: Rgb = [150, 128, 108];
const PANEL: Rgb = [58, 34, 44];
const CELL: Rgb = [82, 50, 56];
const ON: Rgb = [46, 74, 72];

#[derive(Clone, Copy, PartialEq, Default)]
enum Shelf {
    #[default]
    Weapon,
    Parts,
    Masks,
    Items,
    Levels,
    People,
    Body,
}
const SHELVES: [(Shelf, &str); 7] = [
    (Shelf::Weapon, "Weapons"),
    (Shelf::Parts, "Parts"),
    (Shelf::Masks, "Masks"),
    (Shelf::Items, "Items"),
    (Shelf::Levels, "Level-ups"),
    (Shelf::People, "Enemies"),
    (Shelf::Body, "You"),
];

#[derive(Default)]
pub struct Table {
    pub open: bool,
    shelf: Shelf,
    /// The mask whose level and stitches are shown.
    mask: String,
    /// Everything that can be pressed, where it was in the last picture, and which one is picked.
    spots: Vec<[f32; 4]>,
    at: Option<usize>,
    age: f32,
    pictures: BTreeMap<String, ffi::RenderTexture2D>,
    /// Each weapon with its parts, which parts those were, and where they sat.
    weapons: BTreeMap<String, (Vec<String>, BTreeMap<String, String>, ffi::RenderTexture2D)>,
    pub sounds: Vec<(&'static str, f32, f32)>,
}

/// What happened to the mouse and the buttons in this picture.
#[derive(Clone, Copy, Default)]
pub struct Did {
    pub mouse: (f32, f32),
    pub moved: bool,
    pub click: bool,
    pub enter: bool,
    pub step: (i32, i32),
}

impl Table {
    pub fn show(&mut self) {
        (self.open, self.age, self.at) = (true, 0.0, None);
        self.spots.clear();
    }
    pub fn close(&mut self) {
        self.open = false;
        std::mem::take(&mut self.pictures).into_values().for_each(drop_target);
        std::mem::take(&mut self.weapons).into_values().for_each(|w| drop_target(w.2));
    }
    /// For pictures: this shelf, with the mouse nowhere.
    pub fn named(&mut self, s: &str) -> bool {
        let Some(x) = SHELVES.iter().find(|x| x.1.to_lowercase() == s) else { return false };
        self.shelf = x.0;
        true
    }

    /// Draws everything that is real. Call it before anything is drawn on the window.
    pub fn update(&mut self, sim: &Sim, fine: &Fine, high: i32, dt: f32) {
        self.age += dt;
        fine.time.set(self.age);
        let q = |v: f32| v * high as f32 / 540.0;
        for (id, w) in &sim.data.weapons {
            let (parts, spots) = sim.run.as_ref().filter(|r| r.weapon == *id).map_or((vec![], BTreeMap::new()), |r| (r.parts.clone(), r.spots.clone()));
            if self.weapons.get(id).is_none_or(|p| p.0 != parts || p.1 != spots) {
                let mut on = match self.weapons.remove(id) {
                    Some(p) => p.2,
                    None => printed(q(560.0), q(560.0 / 3.4), || {}),
                };
                fine.laid(&mut on, &w.model, &parts, Some(&spots), &Laid { held: Held { lean: 0.10, near: 0.94, ..Default::default() }, ..Default::default() });
                self.weapons.insert(id.clone(), (parts, spots, on));
            }
        }
        let parts = sim.data.parts.get(&sim.arms.weapon).into_iter().flat_map(|p| p.keys());
        // Three a picture: they're there before you see that they weren't.
        for id in sim.data.masks.keys().chain(parts).filter(|id| !self.pictures.contains_key(*id)).cloned().collect::<Vec<_>>().into_iter().take(3) {
            let mut t = printed(q(150.0), q(150.0), || {});
            fine.draw(&mut t, &id, Held { turn: 0.22, lean: 0.05, near: 0.93, ..Default::default() });
            self.pictures.insert(id, t);
        }
        for id in sim.data.items.keys().filter(|id| !self.pictures.contains_key(&format!("cut_{id}"))).cloned().collect::<Vec<_>>().into_iter().take(4) {
            let mut t = printed(q(150.0), q(150.0), || {});
            crate::bag::charm(&mut t, fine, &id, 0.45, -0.10, 0.0);
            self.pictures.insert(format!("cut_{id}"), t);
        }
    }

    pub fn draw(&mut self, hud: &Hud, c: &Controls, d: Did, sim: &Sim, pace: f32) -> Vec<Act> {
        let q = |v: f32| hud.px(v);
        // Which one is picked comes from where everything was in the last picture.
        let inside = |b: &[f32; 4]| d.mouse.0 > b[0] && d.mouse.0 < b[0] + b[2] && d.mouse.1 > b[1] && d.mouse.1 < b[1] + b[3];
        let was = self.at;
        if d.moved || d.click {
            self.at = self.spots.iter().rposition(inside);
        }
        if d.step != (0, 0) {
            self.at = self.next(d.step).or(self.at);
        }
        if self.at != was && self.at.is_some() {
            self.sounds.push(("tick", 0.5, 1.0));
        }
        let ready = self.age > 0.12;
        let press = ready && (d.enter || d.click && self.at.is_some_and(|i| inside(&self.spots[i])));
        let at = self.at;
        let mut spots: Vec<[f32; 4]> = vec![];
        // Whether this one is picked, and whether it was pressed.
        let mut spot = |b: [f32; 4]| {
            spots.push(b);
            let hot = at == Some(spots.len() - 1);
            (hot, hot && press)
        };

        let width = |t: &str, px: f32, f: Face| hud.print.width(t, px, f);
        let write = |t: &str, x: f32, y: f32, px: f32, f: Face, c: Rgb| hud.print.write(t, x, y, px, f, c, 1.0);
        // Smaller if it doesn't fit.
        let fit = |t: &str, x: f32, y: f32, px: f32, f: Face, c: Rgb, most: f32| {
            let small = px * (most / width(t, px, f).max(1.0)).min(1.0);
            hud.print.write(t, x, y + (px - small) * 0.5, small, f, c, 1.0);
        };
        let mid = |t: &str, x: f32, y: f32, px: f32, f: Face, c: Rgb, most: f32| {
            let px = px * (most / width(t, px, f).max(1.0)).min(1.0);
            hud.print.write(t, x - width(t, px, f) * 0.5, y, px, f, c, 1.0);
        };
        let block = |[x, y, w, h]: [f32; 4], c: Rgb| hud.print.surface("block", x, y, w, h, q(7.0), c, 1.0);
        let framed = |b: [f32; 4], hot: bool, c: Rgb| {
            let e = q(if hot { 2.0 } else { 1.2 });
            block([b[0] - e, b[1] - e, b[2] + e * 2.0, b[3] + e * 2.0], if hot { LIT } else { INK });
            block(b, c);
        };

        rect(0.0, 0.0, hud.w, hud.h, INK, 0.55 * (self.age * 7.0).min(1.0));
        let all = q(924.0).min(hud.w - q(24.0));
        let x0 = (hud.w - all) * 0.5;
        write("Try anything", x0, q(12.0), q(27.0), Face::Title, PAPER);
        let run = sim.run.as_ref();
        let have: Vec<Entry> = gifts::everything(sim);
        let mut out: Vec<Act> = vec![];
        // What the slip of paper tells: a name, what kind of thing, what it does, and what a click does.
        let mut told: Option<[String; 4]> = None;
        let mut tell = |name: &str, kind: &str, text: &str, click: &str| told = Some([name, kind, text, click].map(String::from));

        // --- The shelves ---
        let on_now = |s: Shelf| match (s, run) {
            (Shelf::Parts, Some(r)) => r.parts.len(),
            (Shelf::Masks, Some(r)) => r.masks.len(),
            (Shelf::Items, Some(r)) => r.items.len(),
            (Shelf::Levels, Some(r)) => r.taken.iter().filter(|c| matches!(c.what, Thing::Stat(_))).count(),
            (Shelf::People, _) => sim.enemies.iter().filter(|e| e.crowd && e.alive()).count(),
            _ => 0,
        };
        for (i, (s, name)) in SHELVES.iter().enumerate() {
            let b = [x0, q(52.0) + i as f32 * q(40.0), q(116.0), q(34.0)];
            let (hot, hit) = spot(b);
            let open = self.shelf == *s;
            framed(b, hot, if open { [196, 132, 60] } else { PANEL });
            write(name, b[0] + q(12.0), b[1] + q(8.0), q(19.0), Face::Title, if open { INK } else { PAPER });
            let n = on_now(*s);
            if n > 0 {
                let t = n.to_string();
                write(&t, b[0] + b[2] - q(11.0) - width(&t, q(15.0), Face::Digits), b[1] + q(10.0), q(15.0), Face::Digits, if open { INK } else { LIT });
            }
            if hit {
                self.shelf = *s;
                self.sounds.push(("tick", 0.8, 1.2));
            }
        }
        let shelf = [x0 + q(128.0), q(52.0), all - q(128.0) - q(276.0), q(450.0)];
        block([shelf[0] - q(1.5), shelf[1] - q(1.5), shelf[2] + q(3.0), shelf[3] + q(3.0)], INK);
        block(shelf, PANEL);
        let (sx, sy, sw) = (shelf[0] + q(14.0), shelf[1] + q(12.0), shelf[2] - q(28.0));
        let toggle = |e: &Entry, on: bool| if on { Act::Do(Command::TakeBack(e.card.what.clone())) } else { Act::Do(Command::Try { what: e.card.what.clone(), rank: e.card.rank }) };
        match self.shelf {
            Shelf::Weapon => {
                let n = sim.data.weapons.len().max(1) as f32;
                let w = (sw - q(12.0) * (n - 1.0)) / n;
                for (i, (id, def)) in sim.data.weapons.iter().enumerate() {
                    let b = [sx + i as f32 * (w + q(12.0)), sy, w, q(130.0)];
                    let (hot, hit) = spot(b);
                    let on = sim.arms.weapon == *id;
                    framed(b, hot, if on { ON } else { CELL });
                    if let Some(p) = self.weapons.get(id) {
                        let wide = w - q(16.0);
                        hud.thing(&p.2, b[0] + w * 0.5, b[1] + q(54.0), wide, wide / 3.4, 1.0);
                    }
                    mid(&def.name, b[0] + w * 0.5, b[1] + q(98.0), q(22.0), Face::Title, if on { LIT } else { PAPER }, w);
                    if hot {
                        tell(&def.name, "Weapon", "", if on { "You hold it" } else { "Take it in your hand" });
                    }
                    if hit && !on {
                        out.push(Act::Do(Command::Weapon(id.clone())));
                    }
                }
                let y = sy + q(148.0);
                write("Second attack", sx, y, q(20.0), Face::Title, PAPER);
                let button = if c.on_pad { c.name("second") } else { "right click".into() };
                write(&button, sx + q(12.0) + width("Second attack", q(20.0), Face::Title), y + q(4.0), q(14.0), Face::Text, QUIET);
                let now = sim.second_name().unwrap_or_default();
                if let Some(def) = sim.data.weapons.get(&sim.arms.weapon) {
                    let first = def.second.iter().map(|a| (&def.second_name, &a.text));
                    // What a part brings is on the shelf with the parts.
                    let part = |n: &String| sim.data.parts.get(&sim.arms.weapon).is_some_and(|p| p.values().any(|p| p.second == *n));
                    for (i, (name, text)) in first.chain(def.others.iter().filter(|o| !part(o.0)).map(|(n, a)| (n, &a.text))).enumerate() {
                        let b = [sx, y + q(30.0) + i as f32 * q(58.0), sw, q(50.0)];
                        let (hot, hit) = spot(b);
                        let on = now == *name;
                        framed(b, hot, if on { ON } else { CELL });
                        write(&title(name), b[0] + q(14.0), b[1] + q(5.0), q(21.0), Face::Title, if on { LIT } else { PAPER });
                        fit(text, b[0] + q(14.0), b[1] + q(28.0), q(14.0), Face::Text, QUIET, sw - q(28.0));
                        if on {
                            let t = "on";
                            write(t, b[0] + b[2] - q(14.0) - width(t, q(15.0), Face::Title), b[1] + q(8.0), q(15.0), Face::Title, LIT);
                        }
                        if hot {
                            tell(&title(name), "Second attack", text, if on { "It's on" } else { "Use this one" });
                        }
                        if hit && !on {
                            out.push(Act::Second(sim.arms.weapon.clone(), name.clone()));
                        }
                    }
                    write("Some parts and items bring another one. It counts as long as you have them on", sx, shelf[1] + shelf[3] - q(26.0), q(14.0), Face::Text, FAINT);
                }
            }
            Shelf::Parts => {
                // One column for each place, because only one fits in each.
                let places = gifts::places(&sim.data, &sim.arms.weapon);
                let w = sw / places.len().max(1) as f32;
                let cell = (w - q(8.0)).min(q(112.0));
                let most = places.iter().map(|p| have.iter().filter(|e| part_place(sim, e).as_deref() == Some(p.as_str())).count()).max().unwrap_or(1).max(1);
                let tall = ((shelf[3] - q(48.0)) / most as f32 - q(6.0)).min(q(98.0));
                for (i, place) in places.iter().enumerate() {
                    let x = sx + (i as f32 + 0.5) * w;
                    mid(place, x, sy - q(2.0), q(17.0), Face::Title, QUIET, w - q(6.0));
                    for (k, e) in have.iter().filter(|e| part_place(sim, e).as_deref() == Some(place.as_str())).enumerate() {
                        let b = [x - cell * 0.5, sy + q(24.0) + k as f32 * (tall + q(6.0)), cell, tall];
                        let (hot, hit) = spot(b);
                        let Thing::Part(id) = &e.card.what else { continue };
                        let on = run.is_some_and(|r| r.part(id));
                        framed(b, hot, if on { ON } else { CELL });
                        if let Some(p) = self.pictures.get(id) {
                            let s = (tall - q(20.0)).min(cell) * if hot { 1.08 } else { 1.0 };
                            hud.thing(p, x, b[1] + (tall - q(18.0)) * 0.5, s, s, 1.0);
                        }
                        mid(&e.words.name, x, b[1] + tall - q(20.0), q(15.0), Face::Title, if on { LIT } else { PAPER }, cell - q(8.0));
                        if hot {
                            tell(&e.words.name, &format!("{} part, for the {}", e.words.rank, place.to_lowercase()), &e.words.text, if on { "Take it off" } else { "Put it on" });
                        }
                        if hit {
                            out.push(toggle(e, on));
                        }
                    }
                }
            }
            Shelf::Masks => {
                let masks: Vec<&Entry> = have.iter().filter(|e| matches!(e.card.what, Thing::Mask(_))).collect();
                if self.mask.is_empty() {
                    self.mask = run.and_then(|r| r.masks.first()).map(|m| m.id.clone()).or(masks.first().map(|e| id_of(&e.card.what))).unwrap_or_default();
                }
                let across = 5;
                let w = sw / across as f32;
                let tall = q(104.0);
                for (i, e) in masks.iter().enumerate() {
                    let b = [sx + (i % across) as f32 * w + q(3.0), sy + (i / across) as f32 * (tall + q(8.0)), w - q(6.0), tall];
                    let (hot, hit) = spot(b);
                    let id = id_of(&e.card.what);
                    let worn = run.and_then(|r| r.mask(&id));
                    framed(b, hot, if worn.is_some() { ON } else { CELL });
                    if let Some(p) = self.pictures.get(&id) {
                        let s = (tall - q(18.0)) * if hot { 1.06 } else { 1.0 };
                        hud.thing(p, b[0] + b[2] * 0.5, b[1] + (tall - q(18.0)) * 0.5, s, s, 1.0);
                    }
                    if let Some(m) = worn {
                        write(&m.level.to_string(), b[0] + q(7.0), b[1] + q(5.0), q(17.0), Face::Digits, LIT);
                    }
                    mid(&e.words.name, b[0] + b[2] * 0.5, b[1] + tall - q(20.0), q(15.0), Face::Title, if worn.is_some() { LIT } else { PAPER }, b[2] - q(8.0));
                    if hot {
                        tell(&e.words.name, "Mask", &format!("{} {}. {}", e.words.much, e.words.text, e.words.more), if worn.is_some() { "Take it off" } else { "Put it on" });
                    }
                    if hit {
                        out.push(toggle(e, worn.is_some()));
                        self.mask = id;
                    }
                }
                // The one you pressed last: its level and what can be sewn on.
                let y = sy + 2.0 * (tall + q(8.0)) + q(8.0);
                if let Some(def) = sim.data.masks.get(&self.mask) {
                    let worn = run.and_then(|r| r.mask(&self.mask));
                    write(&def.name, sx, y, q(20.0), Face::Title, PAPER);
                    let levels = sim.data.run.masks.levels;
                    let step = q(24.0);
                    let left = shelf[0] + shelf[2] - q(14.0) - step * levels as f32;
                    write("Level", left - q(10.0) - width("Level", q(14.0), Face::Text), y + q(5.0), q(14.0), Face::Text, QUIET);
                    for l in 1..=levels {
                        let b = [left + (l - 1) as f32 * step, y, step - q(3.0), q(23.0)];
                        let (hot, hit) = spot(b);
                        let full = worn.is_some_and(|m| m.level >= l);
                        framed(b, hot, if full { [206, 158, 62] } else { CELL });
                        mid(&l.to_string(), b[0] + b[2] * 0.5, b[1] + q(4.0), q(14.0), Face::Digits, if full { INK } else { QUIET }, b[2]);
                        if hot {
                            let v = |l: u32| def.amounts[0] + (def.amounts[1] - def.amounts[0]) * (l - 1) as f32 / (levels.max(2) - 1) as f32;
                            let much = if def.whole { format!("+{:.0}", v(l)) } else { format!("+{:.0}%", v(l) * 100.0) };
                            tell(&format!("{}, level {l}", def.name), "Mask", &format!("{much} {}", def.text), "Make it this old");
                        }
                        if hit {
                            if worn.is_none() {
                                out.push(Act::Do(Command::Try { what: Thing::Mask(self.mask.clone()), rank: 0 }));
                            }
                            out.push(Act::Do(Command::MaskLevel { mask: self.mask.clone(), level: l }));
                        }
                    }
                    let sewn = have.iter().filter(|e| matches!(&e.card.what, Thing::Stitch { mask, .. } if *mask == self.mask));
                    for (i, e) in sewn.enumerate() {
                        let b = [sx, y + q(34.0) + i as f32 * q(50.0), sw, q(44.0)];
                        let (hot, hit) = spot(b);
                        let Thing::Stitch { name, .. } = &e.card.what else { continue };
                        let on = e.have > 0;
                        framed(b, hot, if on { ON } else { CELL });
                        let (cx, cy, r) = (b[0] + q(24.0), b[1] + b[3] * 0.5, q(18.0));
                        disc(cx, cy, r, [240, 230, 204], 1.0);
                        hud.print.layer(&format!("real/sewn_{name}"), false, cx - r * 0.84, cy - r * 0.84, r * 1.68, r * 1.68, [255; 3], 1.0);
                        write(&e.words.name, b[0] + q(52.0), b[1] + q(4.0), q(18.0), Face::Title, if on { LIT } else { PAPER });
                        fit(&e.words.text, b[0] + q(52.0), b[1] + q(24.0), q(13.5), Face::Text, QUIET, sw - q(64.0));
                        if hot {
                            tell(&e.words.name, &format!("Stitch, for {}", def.name), &e.words.text, if on { "Take it off" } else { "Sew it on. At most two, the older one makes room" });
                        }
                        if hit {
                            out.push(toggle(e, on));
                        }
                    }
                }
            }
            Shelf::Items => {
                use sim::data::ItemKind::*;
                let across = 8;
                let groups = [(Item, "Items", "An item"), (Relic, "Relics", "A relic"), (Single, "One of a kind", "One of a kind"), (Gear, "Gear", "Gear")].map(|(kind, name, what)| {
                    let all: Vec<&Entry> = have.iter().filter(|e| matches!(&e.card.what, Thing::Item(id) if sim.data.items.get(id).is_some_and(|d| d.kind == kind))).collect();
                    (name, what, all)
                });
                let rows: usize = groups.iter().map(|g| g.2.len().div_ceil(across)).sum();
                // As large as fits.
                let room = shelf[1] + shelf[3] - sy - q(4.0) - q(20.0) * groups.len() as f32;
                let (w, tall) = (sw / across as f32, (room / rows.max(1) as f32 - q(4.0)).min(q(67.0)));
                let mut y = sy - q(4.0);
                for (name, what, all) in &groups {
                    write(name, sx + q(2.0), y, q(16.0), Face::Title, QUIET);
                    y += q(20.0);
                    for (i, e) in all.iter().enumerate() {
                        let b = [sx + (i % across) as f32 * w + q(2.0), y + (i / across) as f32 * (tall + q(4.0)), w - q(4.0), tall];
                        let (hot, hit) = spot(b);
                        let id = id_of(&e.card.what);
                        let on = run.is_some_and(|r| r.item(&id));
                        framed(b, hot, if on { ON } else { CELL });
                        if let Some(p) = self.pictures.get(&format!("cut_{id}")) {
                            let s = (tall - q(16.0)) * if hot { 1.06 } else { 1.0 };
                            hud.thing(p, b[0] + b[2] * 0.5, b[1] + (tall - q(15.0)) * 0.5, s, s, 1.0);
                        }
                        mid(&e.words.name, b[0] + b[2] * 0.5, b[1] + tall - q(16.0), q(13.0), Face::Title, if on { LIT } else { PAPER }, b[2] - q(6.0));
                        if hot {
                            tell(&e.words.name, what, &e.words.text, if on { "Take it off" } else { "Put it on" });
                        }
                        if hit {
                            out.push(toggle(e, on));
                        }
                    }
                    y += all.len().div_ceil(across) as f32 * (tall + q(4.0));
                }
            }
            Shelf::Levels => {
                let stats: Vec<&Entry> = have.iter().filter(|e| matches!(e.card.what, Thing::Stat(_)) && e.card.rank == 0).collect();
                let high = ((shelf[3] - q(46.0)) / stats.len().max(1) as f32).min(q(36.0));
                for (r, name) in ["Worn", "Fine", "Royal"].iter().enumerate() {
                    mid(name, sx + sw - q(222.0) + r as f32 * q(74.0) + q(35.0), sy - q(2.0), q(15.0), Face::Title, QUIET, q(70.0));
                }
                for (i, e) in stats.iter().enumerate() {
                    let Thing::Stat(stat) = &e.card.what else { continue };
                    let card = &sim.data.run.cards[stat];
                    let y = sy + q(20.0) + i as f32 * high;
                    let v = run.map_or(0.0, |r| r.get(*stat));
                    let say = |v: f32| if card.whole { format!("+{v:.0}") } else { format!("+{:.0}%", v * 100.0) };
                    // The name takes all of them off again.
                    let b = [sx, y, sw - q(230.0), high - q(5.0)];
                    let (hot, hit) = spot(b);
                    framed(b, hot, if v > 0.0 { ON } else { CELL });
                    let ty = y + (high - q(5.0) - q(17.0)) * 0.5;
                    write(&card.name, b[0] + q(10.0), ty, q(17.0), Face::Title, if v > 0.0 { LIT } else { PAPER });
                    if v > 0.0 {
                        let t = say(v);
                        write(&t, b[0] + b[2] - q(10.0) - width(&t, q(17.0), Face::Digits), ty, q(17.0), Face::Digits, LIT);
                    }
                    if hot {
                        tell(&card.name, "Level-up", &format!("{}. Royal: {}", up_first(&card.text), card.royal), if v > 0.0 { "Take all of it off" } else { "Choose how much on the right" });
                    }
                    if hit && v > 0.0 {
                        out.push(Act::Do(Command::TakeBack(e.card.what.clone())));
                    }
                    for r in 0..3 {
                        let b = [sx + sw - q(222.0) + r as f32 * q(74.0), y, q(70.0), high - q(5.0)];
                        let (hot, hit) = spot(b);
                        let n = run.map_or(0, |x| x.taken.iter().filter(|c| c.what == e.card.what && c.rank == r).count());
                        framed(b, hot, if n > 0 { ON } else { CELL });
                        let t = if n > 1 { format!("{} x{n}", say(card.amounts[r])) } else { say(card.amounts[r]) };
                        mid(&t, b[0] + b[2] * 0.5, ty + q(1.0), q(15.0), Face::Digits, if n > 0 { LIT } else { PAPER }, b[2] - q(8.0));
                        if hot {
                            let more = if r == 2 { format!(". {}", card.royal) } else { String::new() };
                            tell(&format!("{} {}", ["Worn", "Fine", "Royal"][r], card.name.to_lowercase()), "Level-up", &format!("{} {}{more}", say(card.amounts[r]), card.text), "Take one. Press again for one more");
                        }
                        if hit {
                            out.push(Act::Do(Command::Try { what: e.card.what.clone(), rank: r }));
                        }
                    }
                }
            }
            Shelf::People => {
                for (i, (id, def)) in sim.data.enemies.iter().enumerate() {
                    let y = sy + i as f32 * q(46.0);
                    let n = sim.enemies.iter().filter(|e| e.kind == *id && e.crowd && e.alive()).count();
                    block([sx, y, sw - q(190.0), q(38.0)], if n > 0 { ON } else { CELL });
                    write(&def.name, sx + q(12.0), y + q(3.0), q(18.0), Face::Title, if n > 0 { LIT } else { PAPER });
                    write(&format!("{:.0} health", def.health), sx + q(12.0), y + q(21.0), q(13.0), Face::Text, QUIET);
                    if n > 0 {
                        let t = format!("{n} here");
                        write(&t, sx + sw - q(202.0) - width(&t, q(15.0), Face::Text), y + q(11.0), q(15.0), Face::Text, LIT);
                    }
                    for (k, more) in [1u32, 5, 20].iter().enumerate() {
                        let b = [sx + sw - q(180.0) + k as f32 * q(61.0), y, q(57.0), q(38.0)];
                        let (hot, hit) = spot(b);
                        framed(b, hot, CELL);
                        mid(&format!("+{more}"), b[0] + b[2] * 0.5, y + q(10.0), q(18.0), Face::Digits, PAPER, b[2]);
                        if hot {
                            tell(&def.name, "Enemy", "In the grey room they follow you, but they don't attack. To see them fight, start a run and use the console: add", &format!("Put {more} around you"));
                        }
                        if hit {
                            out.push(Act::Do(Command::Add { kind: id.clone(), count: *more }));
                        }
                    }
                }
                let b = [sx, sy + sim.data.enemies.len() as f32 * q(46.0) + q(10.0), q(190.0), q(36.0)];
                let (hot, hit) = spot(b);
                framed(b, hot, CELL);
                mid("Everyone away", b[0] + b[2] * 0.5, b[1] + q(8.0), q(18.0), Face::Title, PAPER, b[2]);
                if hot {
                    tell("Everyone away", "", "Also cleans the floor. The puppets that belong here stay.", "Clear");
                }
                if hit {
                    out.extend([Act::Do(Command::ClearCrowd), Act::Clean]);
                }
            }
            Shelf::Body => {
                let part = run.map_or(1.0, |r| r.health / r.most_health.max(1.0));
                let wax = run.map_or(1.0, |r| r.wax);
                let start = || if run.is_none() { vec![Act::Do(Command::Try { what: Thing::Hook, rank: 0 }), Act::Do(Command::TakeBack(Thing::Hook))] } else { vec![] };
                let near = |a: f32, b: f32| (a - b).abs() < 0.02;
                let hooks = run.map_or(sim.data.run.masks.hooks, |r| r.hooks);
                let rows: [(&str, String, &str, Vec<(&str, bool, Act)>); 5] = [
                    ("Health", format!("{:.0}%", part * 100.0), "Some things only work when you're hurt.", [("20%", 0.2), ("50%", 0.5), ("full", 1.0)].map(|(t, v)| (t, near(part, v), Act::Do(Command::Health(v)))).into()),
                    ("Candle", format!("{:.0}%", wax * 100.0), "How it looks when it's nearly out. It doesn't burn down here.", [("10%", 0.1), ("40%", 0.4), ("full", 1.0)].map(|(t, v)| (t, near(wax, v), Act::Do(Command::Candle(v)))).into()),
                    ("Hooks", hooks.to_string(), "Room for masks on your belt. Putting a mask on makes room by itself.", vec![("one less", false, Act::Do(Command::TakeBack(Thing::Hook))), ("one more", false, Act::Do(Command::Try { what: Thing::Hook, rank: 0 }))]),
                    ("Time", if pace == 1.0 { "normal".into() } else { format!("{pace}x") }, "Slow it down to see what an attack does.", [("0.1x", 0.1), ("0.3x", 0.3), ("normal", 1.0)].map(|(t, v)| (t, near(pace, v), Act::Slow(v))).into()),
                    ("Safe", if sim.safe { "on" } else { "off" }.into(), "Nothing hurts you. Also on a run, until you turn it off.", [("on", true), ("off", false)].map(|(t, v)| (t, sim.safe == v, Act::Do(Command::Safe(v)))).into()),
                ];
                for (i, (name, now, about, picks)) in rows.into_iter().enumerate() {
                    let y = sy + i as f32 * q(56.0);
                    write(name, sx, y + q(9.0), q(21.0), Face::Title, PAPER);
                    write(&now, sx + q(92.0), y + q(13.0), q(15.0), Face::Text, LIT);
                    let n = picks.len();
                    for (k, (t, on, act)) in picks.into_iter().enumerate() {
                        let w = q(92.0);
                        let b = [sx + sw - (n - k) as f32 * (w + q(6.0)) + q(6.0), y, w, q(40.0)];
                        let (hot, hit) = spot(b);
                        framed(b, hot, if on { ON } else { CELL });
                        mid(t, b[0] + w * 0.5, y + q(11.0), q(17.0), Face::Title, if on { LIT } else { PAPER }, w - q(8.0));
                        if hot {
                            tell(name, "", about, t);
                        }
                        if hit {
                            out.extend(start());
                            out.push(act);
                        }
                    }
                }
            }
        }

        // --- What you have on ---
        let rx = x0 + all - q(264.0);
        let you = [rx, q(52.0), q(264.0), q(250.0)];
        block([you[0] - q(1.5), you[1] - q(1.5), you[2] + q(3.0), you[3] + q(3.0)], INK);
        block(you, [40, 26, 34]);
        write("On you now", rx + q(14.0), you[1] + q(9.0), q(20.0), Face::Title, PAPER);
        if let Some(p) = self.weapons.get(&sim.arms.weapon) {
            let wide = q(236.0);
            hud.thing(&p.2, rx + q(132.0), you[1] + q(68.0), wide, wide / 3.4, 1.0);
        }
        let mut lines: Vec<(String, String)> = vec![];
        let name = sim.data.weapons.get(&sim.arms.weapon).map_or("", |w| &w.name);
        lines.push((name.into(), sim.second_title().map_or(String::new(), |s| format!("second attack: {}", s.to_lowercase().replace('_', " ")))));
        if let Some(r) = run {
            for id in &r.parts {
                if let Some(p) = sim.data.parts.get(&r.weapon).and_then(|a| a.get(id)) {
                    let place = r.slot_of(&sim.data, id).unwrap_or_else(|| p.place.clone());
                    lines.push((p.name.clone(), place.to_lowercase()));
                }
            }
            for m in &r.masks {
                if let Some(d) = sim.data.masks.get(&m.id) {
                    let sewn: Vec<&str> = m.stitches.iter().filter_map(|s| Some(d.stitch.get(s)?.name.as_str())).collect();
                    lines.push((d.name.clone(), if sewn.is_empty() { format!("level {}", m.level) } else { format!("{}, {}", m.level, sewn.join(", ")) }));
                }
            }
            lines.extend(r.items.iter().filter_map(|id| Some((sim.data.items.get(id)?.name.clone(), sim::items::state(&sim.data, r, id).unwrap_or_default()))));
            let up: Vec<String> = sim.data.run.cards.iter().filter(|c| r.get(*c.0) > 0.0).map(|(_, c)| c.name.to_lowercase()).collect();
            if !up.is_empty() {
                lines.push(("Level-ups".into(), up.join(", ")));
            }
        }
        let room = 7;
        let step = q(18.0);
        for (i, (a, b)) in lines.iter().take(room).enumerate() {
            let y = you[1] + q(112.0) + i as f32 * step;
            let last = i + 1 == room && lines.len() > room;
            let (a, b) = if last { (format!("and {} more", lines.len() - room + 1), String::new()) } else { (a.clone(), b.clone()) };
            write(&a, rx + q(14.0), y, q(15.5), Face::Title, if i == 0 { LIT } else { PAPER });
            let from = width(&a, q(15.5), Face::Title) + q(24.0);
            let most = you[2] - from - q(14.0);
            let px = q(13.0) * (most / width(&b, q(13.0), Face::Text).max(1.0)).min(1.0);
            write(&b, rx + you[2] - q(14.0) - width(&b, px, Face::Text), y + q(2.0) + (q(13.0) - px) * 0.5, px, Face::Text, QUIET);
        }

        // --- What the picked one does, on paper ---
        let slip = [rx, q(314.0), q(264.0), q(146.0)];
        hud.print.surface("block", slip[0] + q(2.0), slip[1] + q(4.0), slip[2], slip[3], q(9.0), INK, 0.6);
        hud.print.surface("sheet", slip[0], slip[1], slip[2], slip[3], q(20.0), [236, 214, 160], 1.0);
        let (tx, most) = (rx + q(16.0), slip[2] - q(32.0));
        match &told {
            Some([name, kind, text, click]) => {
                fit(name, tx, slip[1] + q(10.0), q(24.0), Face::Title, INK, most);
                write(kind, tx, slip[1] + q(37.0), q(13.0), Face::Text, [130, 60, 50]);
                let mut y = slip[1] + q(if kind.is_empty() { 40.0 } else { 55.0 });
                for l in wrapped(hud.print, text, q(14.5), most).iter().take(4) {
                    write(l, tx, y, q(14.5), Face::Text, [74, 50, 44]);
                    y += q(15.5);
                }
                fit(&format!("{}   {click}", if c.on_pad { "A" } else { "Click" }), tx, slip[1] + slip[3] - q(23.0), q(14.0), Face::Text, INK, most);
            }
            None => {
                for (i, l) in wrapped(hud.print, "Point at anything to read what it does. A click puts it on you, another one takes it off.", q(15.0), most).iter().enumerate() {
                    write(l, tx, slip[1] + q(16.0) + i as f32 * q(17.0), q(15.0), Face::Text, [74, 50, 44]);
                }
                if !c.on_pad {
                    write("The console does the same: the key left of 1", tx, slip[1] + slip[3] - q(24.0), q(13.0), Face::Text, [130, 60, 50]);
                }
            }
        }
        let b = [rx, q(470.0), q(150.0), q(32.0)];
        let (hot, hit) = spot(b);
        framed(b, hot, CELL);
        mid("Take everything off", b[0] + b[2] * 0.5, b[1] + q(8.0), q(16.0), Face::Title, if hot { LIT } else { PAPER }, b[2] - q(10.0));
        if hit {
            out.push(Act::Do(Command::Bare));
            self.sounds.push(("take_part", 1.0, 1.0));
        }
        let b = [rx + q(158.0), q(470.0), q(106.0), q(32.0)];
        let (hot, hit) = spot(b);
        framed(b, hot, [196, 132, 60]);
        mid(&format!("Done   {}", c.name("bag")), b[0] + b[2] * 0.5, b[1] + q(8.0), q(16.0), Face::Title, INK, b[2] - q(10.0));
        if hit {
            out.push(Act::Close);
        }
        if out.iter().any(|a| matches!(a, Act::Do(Command::Try { .. } | Command::TakeBack(_) | Command::MaskLevel { .. } | Command::Weapon(_)) | Act::Second(..))) {
            self.sounds.push(("take_part", 0.8, 1.0));
        }
        self.spots = spots;
        out
    }

    /// The nearest one in that direction. What is off to the side counts as farther.
    fn next(&self, (sx, sy): (i32, i32)) -> Option<usize> {
        let center = |b: &[f32; 4]| (b[0] + b[2] * 0.5, b[1] + b[3] * 0.5);
        let Some(from) = self.at.and_then(|i| self.spots.get(i)).map(center) else { return (!self.spots.is_empty()).then_some(0) };
        let (sx, sy) = (sx as f32, sy as f32);
        let far = |b: &[f32; 4]| {
            let (dx, dy) = (center(b).0 - from.0, center(b).1 - from.1);
            let ahead = dx * sx + dy * sy;
            (ahead > 1.0).then_some(ahead + 3.0 * (dx * sy).abs().max((dy * sx).abs()))
        };
        let all = self.spots.iter().enumerate().filter(|s| Some(s.0) != self.at).filter_map(|(i, b)| Some((i, far(b)?)));
        all.min_by(|a, b| a.1.total_cmp(&b.1)).map(|s| s.0)
    }
}

fn part_place(sim: &Sim, e: &Entry) -> Option<String> {
    let Thing::Part(id) = &e.card.what else { return None };
    let p = sim.data.parts.get(&sim.arms.weapon)?.get(id)?;
    let w = sim.data.weapons.get(&sim.arms.weapon)?;
    if w.places.iter().any(|s| s == &p.place) {
        return Some(p.place.clone());
    }
    let ok: Vec<&String> = w.places.iter().filter(|s| w.fits.get(*s) == Some(&p.place)).collect();
    let pref = ok.iter().find(|s| !p.prefers.is_empty() && ***s == p.prefers);
    Some(pref.or_else(|| ok.first()).map_or_else(|| p.place.clone(), |s| (*s).clone()))
}
/// "throw" as a title.
pub fn title(s: &str) -> String {
    up_first(&s.replace('_', " "))
}
fn up_first(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}
