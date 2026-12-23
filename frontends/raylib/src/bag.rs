//! What you carry, while the game waits: you on a small stage on the left, and your masks, parts and level-ups
//! hanging on strings on the right. Whatever you point at, the camera looks at it on you.

use crate::cards::{Deck, Printed};
use crate::controls::Controls;
use crate::gfx::{Rgb, rect, stroke};
use crate::hud::{BLOOD, GOLD, Hud, INK, PAPER, RED, rooms};
use crate::print::{Print, turned};
use crate::view::Focus;
use raylib::ffi;
use sim::Sim;
use sim::data::Stat;
use sim::gifts::{Thing, words};
use sim::run::{Card, Stop};

/// Everything you do here in one frame.
#[derive(Default)]
pub struct Did {
    pub mouse: (f32, f32),
    pub mouse_moved: bool,
    /// The button is down, and how far the mouse went.
    pub drag: Option<f32>,
    /// The right stick.
    pub turn: f32,
    pub step: (i32, i32),
}

struct Item {
    row: usize,
    /// A card, or an empty hook.
    card: Option<Card>,
    look: Focus,
    /// Only in the sack.
    spare: bool,
}

#[derive(Default)]
pub struct Bag {
    pub open: bool,
    /// It was opened from the menu, so it goes back there.
    pub from_menu: bool,
    items: Vec<Item>,
    printed: Vec<Printed>,
    /// Which are printed: the cards that aren't level-ups, in order.
    at: usize,
    lift: Vec<f32>,
    /// How far you turned yourself, in radians.
    pub turn: f32,
    age: f32,
    pub sound: bool,
}

const STATS: [Stat; 12] = [
    Stat::Damage, Stat::Rate, Stat::CritChance, Stat::CritDamage, Stat::Reach, Stat::Shove, Stat::Handling, Stat::Capacity, Stat::Speed, Stat::Health, Stat::Wax, Stat::Luck,
];

impl Bag {
    pub fn show(&mut self, sim: &Sim, from_menu: bool) {
        self.close();
        let Some(r) = &sim.run else { return };
        let card = |what, rank| Some(Card { what, rank, price: 0 });
        let mut put = |row, card, look, spare| self.items.push(Item { row, card, look, spare });
        for (i, m) in r.masks.iter().enumerate() {
            put(0, card(Thing::Mask(m.id.clone()), 0), Focus::Mask(i), false);
            for name in &m.stitches {
                put(0, card(Thing::Stitch { mask: m.id.clone(), name: name.clone() }, 0), Focus::Mask(i), false);
            }
        }
        for _ in r.masks.len()..r.hooks {
            put(0, None, Focus::Belt, false);
        }
        let rank = |id: &str| sim.data.parts.get(&r.weapon).and_then(|p| p.get(id)).map_or(0, |p| p.rank);
        for (list, spare) in [(&r.parts, false), (&r.sack, true)] {
            for id in list {
                put(1, card(Thing::Part(id.clone()), rank(id)), if spare { Focus::You } else { Focus::Weapon }, spare);
            }
        }
        for s in STATS {
            if r.get(s) > 0.0 {
                put(2, card(Thing::Stat(s), if r.has(s) { 2 } else { 0 }), Focus::You, false);
            }
        }
        self.lift = vec![0.0; self.items.len()];
        (self.open, self.from_menu, self.age, self.turn, self.at) = (true, from_menu, 0.0, 0.0, usize::MAX);
    }

    pub fn close(&mut self) {
        self.printed.drain(..).for_each(Printed::drop);
        self.items.clear();
        self.open = false;
    }

    /// For pictures: points at one, and lifts it at once.
    pub fn point(&mut self, at: usize) {
        self.at = at;
        self.age = 9.0;
        if let Some(l) = self.lift.get_mut(at) {
            *l = 1.0;
        }
    }

    /// What the camera should look at.
    pub fn focus(&self) -> Focus {
        self.items.get(self.at).map_or(Focus::You, |i| i.look)
    }

    /// Prints one card a frame. Call it before anything is drawn on the window.
    pub fn update(&mut self, deck: &mut Deck, sim: &Sim, print: &Print, high: i32) {
        let fine = (high as f32 * 0.34) as i32;
        let next = self.items.iter().filter(|i| i.row < 2).filter_map(|i| i.card.as_ref()).nth(self.printed.len());
        if let Some(c) = next {
            self.printed.push(deck.print_small(sim, print, c, fine.max(300)));
        }
    }

    pub fn run(&mut self, hud: &Hud, d: &Did, c: &Controls, sim: &Sim, deck: &Deck, dt: f32) {
        self.age += dt;
        self.sound = false;
        let Some(r) = &sim.run else { return };
        let q = |v: f32| hud.px(v);
        // As wide as the screen allows, next to you.
        let (left, right) = (hud.w * 0.40, hud.w - q(18.0));

        // The curtain gets darker where there is something to read.
        let n = 24;
        for i in 0..n {
            let x = left - q(60.0) + i as f32 * q(5.0);
            rect(x, 0.0, if i == n - 1 { hud.w - x } else { q(5.0) }, hud.h, INK, 0.5 * (i + 1) as f32 / n as f32);
        }

        // --- Where everything hangs ---
        let ends = [(q(26.0), q(134.0)), (q(186.0), q(134.0)), (q(346.0), q(64.0))];
        let sag = |row: usize, x: f32| ends[row].0 + (1.0 - ((x - left) / (right - left) * 2.0 - 1.0).powi(2)) * q(7.0);
        let mut places = vec![];
        for (row, (_, high)) in ends.iter().enumerate() {
            let n = self.items.iter().filter(|i| i.row == row).count();
            let wide = if row == 2 { q(44.0) } else { high * 640.0 / 900.0 };
            let gap = q(9.0);
            // Nine cards on one string stand closer together.
            let step = (wide + gap).min((right - left - q(20.0) - wide) / (n.max(2) - 1) as f32);
            places.extend((0..n).map(|i| (left + q(10.0) + wide * 0.5 + i as f32 * step, wide, *high)));
        }

        // --- What you point at ---
        let was = self.at;
        if d.step != (0, 0) && !self.items.is_empty() {
            if self.at >= self.items.len() {
                self.at = 0;
            } else if d.step.0 != 0 {
                let row = self.items[self.at].row;
                let all: Vec<usize> = (0..self.items.len()).filter(|i| self.items[*i].row == row).collect();
                let k = all.iter().position(|i| *i == self.at).unwrap_or(0) as i32;
                self.at = all[(k + d.step.0).rem_euclid(all.len() as i32) as usize];
            } else {
                // The nearest one on the next string that has something.
                let row = self.items[self.at].row as i32;
                let to = (1..3).map(|k| (row + d.step.1 * k).rem_euclid(3) as usize).find(|t| self.items.iter().any(|i| i.row == *t));
                if let Some(t) = to {
                    let x = places[self.at].0;
                    let all = (0..self.items.len()).filter(|i| self.items[*i].row == t);
                    self.at = all.min_by(|a, b| (places[*a].0 - x).abs().total_cmp(&(places[*b].0 - x).abs())).unwrap_or(self.at);
                }
            }
        }
        if d.mouse_moved && d.drag.is_none() && d.mouse.0 > left {
            let on = |i: &usize| {
                let (x, wide, high) = places[*i];
                let top = ends[self.items[*i].row].0;
                (d.mouse.0 - x).abs() < wide * 0.5 && d.mouse.1 > top - q(8.0) && d.mouse.1 < top + high + q(8.0)
            };
            if let Some(i) = (0..self.items.len()).rev().find(on) {
                self.at = i;
            }
        }
        if self.at != was {
            self.sound = true;
            self.turn = 0.0;
        }
        self.turn += d.drag.unwrap_or(0.0) * 0.008 + d.turn * dt * 3.0;

        // --- The strings ---
        for (row, name) in ["Your belt", "Your weapon", "What you learned"].iter().enumerate() {
            let n = 20;
            let x = |i: usize| left + (right - left) * i as f32 / n as f32;
            for (dy, thick, c, a) in [(q(2.0), 2.4, INK, 0.5), (0.0, 2.2, [96, 74, 48], 1.0), (-q(0.5), 1.0, [196, 164, 112], 1.0)] {
                for i in 0..n {
                    stroke(x(i), sag(row, x(i)) + dy, x(i + 1), sag(row, x(i + 1)) + dy, q(thick), c, a);
                }
            }
            hud.say(name, left + q(4.0), ends[row].0 - q(19.0), 1, [206, 190, 156]);
            if self.items.iter().all(|i| i.row != row) {
                let t = ["", "No parts yet. Doors and the stall have them.", "Nothing yet. Every few kills you get to choose."][row];
                hud.say(t, left + q(16.0), sag(row, left) + q(18.0), 1, [150, 134, 128]);
            }
        }

        // --- What hangs on them. The picked one last, so it's in front ---
        let mut order: Vec<usize> = (0..self.items.len()).collect();
        order.sort_by_key(|i| *i == self.at);
        for i in order {
            let on = i == self.at;
            let ease = 1.0 - (-dt * 16.0).exp();
            self.lift[i] += (on as u8 as f32 - self.lift[i]) * ease;
            let lift = self.lift[i];
            let it = &self.items[i];
            let (x, wide, high) = places[i];
            let top = sag(it.row, x);
            let rest = [-1.3, 0.9, -0.6, 1.4, -1.0][i % 5] * (1.0 - lift);
            // They drop in one after the other.
            let t = (self.age - i as f32 * 0.018).max(0.0);
            let fall = if dt > 0.0 { (1.0 - t * 6.0).max(0.0).powi(3) * hud.h * 0.5 } else { 0.0 };
            let top = top - fall;
            match &it.card {
                None => {
                    // A hook with nothing on it.
                    let s = q(46.0);
                    hud.print.picture("hook", x - s * 0.5, top + q(4.0), s, s, INK, Some([150, 138, 124]), 0.9);
                }
                Some(card) if it.row == 2 => {
                    let Thing::Stat(s) = card.what else { continue };
                    let d = &sim.data.run.cards[&s];
                    let w = words(&sim.data, r, card);
                    let v = r.get(s);
                    let much = if d.whole { format!("+{v:.0}") } else { format!("+{:.0}%", v * 100.0) };
                    turned(x, top, rest, 1.0 + lift * 0.12, || {
                        let (x0, y0) = (x - wide * 0.5, top + q(3.0));
                        let paper: Rgb = if card.rank == 2 { [246, 208, 104] } else { [222, 204, 164] };
                        hud.print.surface("block", x0 + q(2.0), y0 + q(3.0), wide, high, q(4.0), INK, 0.6);
                        hud.print.surface("sheet", x0, y0, wide, high, q(14.0), paper, 1.0);
                        let side = wide * 0.92;
                        hud.print.picture(&w.art, x - side * 0.5, y0 + q(1.0), side, side, INK, None, 1.0);
                        hud.fit_mid(&much, x, y0 + high - q(22.0), wide - q(8.0), q(17.0), BLOOD);
                    });
                    hud.pin(x, top, 0.55);
                }
                Some(_) => {
                    let k = self.items[..i].iter().filter(|j| j.row < 2 && j.card.is_some()).count();
                    let Some(p) = self.printed.get(k) else { continue };
                    let size = high / 900.0 * (1.0 + lift * 0.10);
                    deck.draw_small(p, x, top + high * 0.5 * (1.0 + lift * 0.10) - q(2.0), size, rest.to_radians(), lift, if it.spare { 0.55 } else { 1.0 }, i as f32);
                    hud.pin(x, top, 0.7);
                    if it.spare {
                        hud.say_mid("sack", x, top + high - q(2.0), 1, [190, 172, 150]);
                    }
                }
            }
        }

        // --- What the picked one does ---
        let (x, y, wide, high) = (left, hud.h - q(110.0), right - left, q(92.0));
        hud.block(x, y, wide, high, INK, 0.94);
        let inside = wide - q(28.0);
        let (title, lines): (String, Vec<(String, Rgb)>) = match self.items.get(self.at) {
            None => {
                let how = if c.on_pad { "Move to anything to see what it does. The right stick turns you around." } else { "Point at anything to see what it does. Drag to turn around." };
                (sim.data.weapons.get(&r.weapon).map_or(String::new(), |w| w.name.clone()), vec![(how.into(), PAPER)])
            }
            Some(Item { card: None, .. }) => ("An empty hook".into(), vec![("Room for a mask. They come from doors, the stall and, now and then, a level-up.".into(), PAPER)]),
            Some(Item { card: Some(card), spare, .. }) => {
                let w = words(&sim.data, r, card);
                let mut l = vec![];
                match &card.what {
                    Thing::Stat(s) => {
                        let v = r.get(*s);
                        l.push((if sim.data.run.cards[s].whole { format!("+{v:.0} {}", w.text) } else { format!("+{:.0}% {}", v * 100.0, w.text) }, PAPER));
                        if card.rank == 2 {
                            l.push((w.more, GOLD));
                        }
                    }
                    Thing::Mask(id) => {
                        let m = r.mask(id);
                        l.push((format!("{} {}", w.much, w.text), PAPER));
                        if let Some(m) = m {
                            let most = m.level >= sim.data.run.masks.levels;
                            let how = if most { format!("Level {}, as far as it goes", m.level) } else { format!("Level {}. {}: {:.0} of {:.0}", m.level, w.more, m.got.floor(), r.needs(&sim.data, m).ceil()) };
                            l.push((how, GOLD));
                        }
                    }
                    _ => {
                        l.push((w.text, PAPER));
                        l.push((if *spare { format!("{}. It's in your sack. A workbench can put it on", w.more) } else { w.more }, [190, 172, 150]));
                    }
                }
                (w.name, l)
            }
        };
        hud.fit(&title, x + q(14.0), y + q(8.0), inside, q(27.0), PAPER);
        let mut ty = y + q(41.0);
        for (t, c) in lines {
            ty = hud.lines(&t, x + q(14.0), ty, inside, c) + q(3.0);
        }

        // --- You ---
        let place = r.place();
        let edge = q(18.0);
        hud.say(&sim.map_def().name, edge, q(12.0), 3, PAPER);
        let act = &sim.data.run.act[place.act].name;
        let time = format!("{}:{:02}", r.time as u32 / 60, r.time as u32 % 60);
        let so_far = if place.kind == Stop::Calm { format!("After {act}   {time}") } else { format!("{act}, fight {} of {}   {time}", r.fights + 1, rooms(r)) };
        hud.say(&so_far, edge, q(46.0), 1, [206, 190, 156]);
        if let Some(c) = r.curse {
            hud.say(&format!("{}: {}", c.words().0, c.words().1), edge, q(62.0), 1, RED);
        }
        let by = hud.h - q(50.0);
        hud.bar(edge, by, q(120.0), q(9.0), r.health / r.most_health.max(1.0), PAPER);
        let life = if r.shield > 0.0 { format!("{:.0} of {:.0}, and {:.0} on top", r.health.ceil(), r.most_health, r.shield) } else { format!("{:.0} of {:.0}", r.health.ceil(), r.most_health) };
        hud.say(&life, edge + q(128.0), by - q(3.0), 1, PAPER);
        hud.teeth(edge + q(16.0), by - q(20.0), r.teeth, true);
        let kills = format!("{} kills", r.kills);
        hud.say(&kills, edge + q(56.0), by - q(27.0), 1, [206, 190, 156]);
        hud.say(&format!("{}   back", c.name("bag")), edge, hud.h - q(27.0), 1, [206, 190, 156]);
    }
}

/// The arrows, whatever they are pressed on.
pub fn arrows(c: &Controls) -> (i32, i32) {
    let hit = |k: i32| unsafe { ffi::IsKeyPressed(k) || ffi::IsKeyPressedRepeat(k) } as i32;
    ((c.nudge.0 + hit(262) - hit(263)).clamp(-1, 1), (c.nudge.1 + hit(264) - hit(265)).clamp(-1, 1))
}
