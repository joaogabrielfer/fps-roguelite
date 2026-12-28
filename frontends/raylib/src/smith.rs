//! The weaponsmith's table: your weapon with everything on it above, your sack below, and what the part you point at does.
//! A click moves a part to the other side, and so does dragging it there. On the right hangs a pan of the smith's
//! scales: a part you drop in there is sold, and holding the button has the smith count the teeth into it first.
//! The rules are in gifts.rs, `work`.

use crate::cards::{drop_target, printed, wrapped};
use crate::controls::Controls;
use crate::fine::{Fine, Held, Laid};
use crate::gfx::{Rgb, disc, rect, stroke};
use crate::hud::{BLOOD, Hud, INK, PAPER};
use crate::print::Face;
use raylib::ffi;
use sim::data::PartDef;
use sim::gifts::{self, Ask, Thing};
use sim::run::{Card, Run};
use sim::{Command, Sim};
use std::collections::BTreeMap;

const LIT: Rgb = [255, 214, 110];
const QUIET: Rgb = [206, 184, 150];
const FAINT: Rgb = [150, 128, 108];
const LEAF: Rgb = [44, 104, 62];
/// How much wider than high the picture of the weapon is.
const WIDE: f32 = 4.6;
/// How long you hold the button to sell something, in seconds.
const COUNT: f32 = 0.75;

/// A place on the weapon, or a pocket of the sack.
#[derive(Clone, PartialEq)]
enum Spot {
    Place(String),
    Pocket(usize),
}

#[derive(Default)]
pub struct Smith {
    pub open: bool,
    pub age: f32,
    picture: Option<ffi::RenderTexture2D>,
    /// Where every place is on that picture.
    marks: Vec<(String, [f32; 2])>,
    pockets: BTreeMap<String, ffi::RenderTexture2D>,
    at: Option<Spot>,
    lift: f32,
    /// This one goes on, but first you say which one comes off.
    asking: Option<String>,
    /// Being sold: the teeth are counted into the pan while you hold the button. 1 is all of them.
    count: f32,
    /// The button was let go since the last one was sold.
    fresh: bool,
    pan: Option<ffi::RenderTexture2D>,
    /// The teeth of the last sale, on their way to you: how many, and since when.
    paid: Option<(u32, f32)>,
    /// What the mouse holds, and where it took it.
    held: Option<(Spot, (f32, f32))>,
    last: (f32, f32),
    had: Option<(Vec<String>, u32)>,
    pub sounds: Vec<(&'static str, f32, f32)>,
}

fn part<'a>(sim: &'a Sim, r: &Run, id: &str) -> Option<&'a PartDef> {
    sim.data.parts.get(&r.weapon)?.get(id)
}
/// What is there.
fn id_at(sim: &Sim, r: &Run, s: &Spot) -> Option<String> {
    match s {
        Spot::Place(p) => r.in_place(&sim.data, p).cloned(),
        Spot::Pocket(i) => r.sack.get(*i).cloned(),
    }
}

impl Smith {
    pub fn close(&mut self) {
        if self.open {
            self.picture.take().map(drop_target);
            self.pan.take().map(drop_target);
            std::mem::take(&mut self.pockets).into_values().for_each(drop_target);
            *self = Smith { sounds: std::mem::take(&mut self.sounds), ..Default::default() };
        }
    }
    /// Going back one step. False if there was nothing to go back from.
    pub fn back(&mut self) -> bool {
        self.asking.take().is_some()
    }

    /// Draws everything that is real. Call it before anything is drawn on the window.
    pub fn update(&mut self, sim: &Sim, fine: &Fine, high: i32, dt: f32) {
        let Some(r) = sim.run.as_ref().filter(|r| r.ask == Ask::Smith && !r.cards.is_empty()) else { return self.close() };
        let Some(w) = sim.weapon() else { return };
        self.open = true;
        self.age += dt;
        let now = (r.parts.clone(), r.teeth);
        if let Some((parts, teeth)) = self.had.replace(now.clone()).filter(|h| *h != now) {
            if now.1 > teeth {
                self.paid = Some((now.1 - teeth, self.age));
            }
            self.sounds.push(if teeth < now.1 { ("paid", 0.9, 1.0) } else if parts.len() > now.0.len() { ("leave", 1.0, 1.0) } else { ("take_part", 1.0, 1.0) });
            (self.asking, self.count, self.fresh) = (None, 0.0, false);
        }
        if self.pan.is_none() {
            let mut t = printed(high as f32 * 0.30, high as f32 * 0.30, || {});
            fine.draw(&mut t, "pan", Held { turn: 0.3, lean: 0.36, near: 0.98, ..Default::default() });
            self.pan = Some(t);
        }
        let tall = high as f32 * 0.30;
        let on = self.picture.get_or_insert_with(|| printed(tall * WIDE, tall, || {}));
        // Pointing at something in the sack already shows it on the weapon.
        let new = match (&self.asking, &self.at) {
            (Some(id), _) => Some(id.clone()),
            (_, Some(s @ Spot::Pocket(_))) => id_at(sim, r, s),
            _ => None,
        };
        let preview = new.as_ref().map(|n| gifts::preview(&sim.data, r, n));
        let parts = preview.as_ref().map_or(r.parts.as_slice(), |p| p.0.as_slice());
        let spots = preview.as_ref().map_or(&r.spots, |p| &p.1);
        self.lift += (new.is_some() as u8 as f32 - self.lift) * (1.0 - (-dt * 12.0).exp());
        let frame = fine.frame(&w.model, &r.parts, Some(&r.spots), WIDE).lerp(fine.frame(&w.model, parts, Some(spots), WIDE), self.lift);
        let o = Laid { new: new.as_deref(), frame: Some(frame), held: Held { lean: 0.10, ..Default::default() } };
        fine.time.set(self.age);
        fine.laid(on, &w.model, parts, Some(spots), &o);
        self.marks = fine.places(&w.model, parts, Some(spots), WIDE, &o);
        self.marks.sort_by(|a, b| a.1[0].total_cmp(&b.1[0]));
        // Every part once, also those on the weapon: you can drag them.
        for id in r.parts.iter().chain(&r.sack) {
            if !self.pockets.contains_key(id) {
                let mut t = printed(high as f32 * 0.19, high as f32 * 0.19, || {});
                fine.draw(&mut t, id, Held { turn: 0.25, lean: 0.06, near: 0.93, ..Default::default() });
                self.pockets.insert(id.clone(), t);
                break;
            }
        }
    }

    pub fn draw(&mut self, hud: &Hud, c: &Controls, mouse: (f32, f32), sim: &Sim) -> Option<Command> {
        let r = sim.run.as_ref()?;
        let q = |v: f32| hud.px(v);
        let width = |t: &str, px: f32, f: Face| hud.print.width(t, px, f);
        let write = |t: &str, x: f32, y: f32, px: f32, f: Face, c: Rgb| hud.print.write(t, x, y, px, f, c, 1.0);
        let mid = |t: &str, x: f32, y: f32, px: f32, f: Face, c: Rgb, most: f32| {
            let px = px * (most / width(t, px, f).max(1.0)).min(1.0);
            hud.print.write(t, x - width(t, px, f) * 0.5, y, px, f, c, 1.0)
        };
        let panel = |[x, y, w, h]: [f32; 4], edge: Rgb, c: Rgb| {
            hud.print.surface("block", x + q(3.0), y + q(5.0), w, h, q(9.0), INK, 0.6);
            hud.print.surface("block", x, y, w, h, q(9.0), edge, 1.0);
            hud.print.surface("block", x + q(3.0), y + q(3.0), w - q(6.0), h - q(6.0), q(8.0), c, 1.0);
        };
        let d = &sim.data.run.parts;
        rect(0.0, 0.0, hud.w, hud.h, INK, 0.5 * (self.age * 6.0).min(1.0));

        // --- Where everything is ---
        let all = q(880.0).min(hud.w - q(32.0));
        let x0 = (hud.w - all) * 0.5;
        let table = [x0, q(50.0), all, q(262.0)];
        let sack = [x0, q(326.0), all * 0.485, q(170.0)];
        let slip = [x0 + all * 0.485 + q(12.0), q(326.0), all * 0.375 - q(12.0), q(170.0)];
        let pan = [x0 + all * 0.86 + q(4.0), q(318.0), all * 0.14 - q(4.0), q(178.0)];
        let n = self.marks.len().max(1) as f32;
        let step = ((all - q(28.0)) / n).min(q(200.0));
        let mut spots: Vec<(Spot, [f32; 4])> = self.marks.iter().enumerate().map(|(i, m)| {
            let x = hud.w * 0.5 + step * (i as f32 - n * 0.5) + q(4.0);
            (Spot::Place(m.0.clone()), [x, q(238.0), step - q(8.0), q(62.0)])
        }).collect();
        let room = d.sack.max(r.sack.len());
        let each = (sack[2] - q(20.0)) / room.max(1) as f32;
        spots.extend((0..room).map(|i| (Spot::Pocket(i), [sack[0] + q(14.0) + each * i as f32, sack[1] + q(32.0), each - q(8.0), sack[3] - q(44.0)])));
        let inside = |p: (f32, f32), b: [f32; 4]| p.0 > b[0] && p.0 < b[0] + b[2] && p.1 > b[1] && p.1 < b[1] + b[3];
        let tall = q(150.0);
        let shown = [hud.w * 0.5 - tall * WIDE * 0.5, q(74.0), tall * WIDE, tall];
        let mark = |m: &[f32; 2]| (shown[0] + m[0] * shown[2], shown[1] + m[1] * shown[3]);

        // --- What you point at ---
        let (press, down, right) = unsafe { (ffi::IsMouseButtonPressed(0), ffi::IsMouseButtonDown(0), ffi::IsMouseButtonPressed(1)) };
        let far = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1);
        let under = spots.iter().find(|s| inside(mouse, s.1)).map(|s| s.0.clone()).or_else(|| {
            // Or straight at the weapon.
            self.marks.iter().filter(|m| far(mark(&m.1), mouse) < q(20.0)).min_by(|a, b| far(mark(&a.1), mouse).total_cmp(&far(mark(&b.1), mouse))).map(|m| Spot::Place(m.0.clone()))
        });
        let was = self.at.clone();
        if far(mouse, self.last) > 0.5 {
            self.last = mouse;
            if self.held.is_none() {
                self.at = under.clone();
            }
        }
        let steps = crate::bag::arrows(c);
        if steps != (0, 0) {
            let of = |s: &Spot| spots.iter().find(|x| x.0 == *s).map(|x| x.1);
            let from = self.at.as_ref().and_then(of);
            let center = |b: [f32; 4]| (b[0] + b[2] * 0.5, b[1] + b[3] * 0.5);
            self.at = match from.map(center) {
                None => spots.first().map(|s| s.0.clone()),
                Some(f) => {
                    let next = spots.iter().filter(|s| {
                        let p = center(s.1);
                        if steps.0 != 0 { (p.0 - f.0) * steps.0 as f32 > 1.0 && (p.1 - f.1).abs() < q(20.0) } else { (p.1 - f.1) * steps.1 as f32 > q(20.0) }
                    });
                    next.min_by(|a, b| far(center(a.1), f).total_cmp(&far(center(b.1), f))).map(|s| s.0.clone()).or(self.at.take())
                }
            };
        }
        if self.at != was {
            self.count = 0.0;
            if self.at.is_some() {
                self.sounds.push(("tick", 0.5, 1.0));
            }
        }
        let now = self.at.as_ref().and_then(|s| id_at(sim, r, s));

        // --- What you do with it ---
        let ready = self.age > 0.2;
        if press && ready {
            self.held = under.clone().filter(|s| id_at(sim, r, s).is_some()).map(|s| (s, mouse));
        }
        let mut go: Option<(Spot, Option<Spot>)> = None;
        let mut dragged = None;
        let mut sold = None;
        if let Some((from, start)) = self.held.clone() {
            let moved = far(start, mouse) > q(9.0);
            if down {
                dragged = Some(from).filter(|_| moved);
            } else {
                self.held = None;
                let there = match &from {
                    Spot::Place(_) => inside(mouse, sack) || matches!(under, Some(Spot::Place(_))),
                    Spot::Pocket(_) => inside(mouse, table),
                };
                if moved && inside(mouse, pan) {
                    sold = id_at(sim, r, &from);
                } else if !moved {
                    go = Some((from, None));
                } else if there {
                    go = Some((from, under.clone()));
                }
            }
        }
        let enter = unsafe { ffi::IsKeyPressed(257) || ffi::IsGamepadButtonPressed(0, 7) };
        if enter && ready {
            go = self.at.clone().map(|s| (s, None));
        }
        let mut out = None;
        if let Some((from, onto)) = go {
            let id = id_at(sim, r, &from);
            match (&self.asking, &from, id) {
                (Some(new), Spot::Place(_), Some(old)) => out = Some(Command::PutOn { part: new.clone(), instead: Some(old), at: None }),
                (_, Spot::Place(_), Some(id)) => match &onto {
                    Some(Spot::Place(place)) => out = Some(Command::PutOn { part: id, instead: None, at: Some(place.clone()) }),
                    _ if r.sack.len() < d.sack => out = Some(Command::TakeOff(id)),
                    _ => self.sounds.push(("tick", 0.8, 0.6)),
                },
                (_, Spot::Pocket(_), Some(id)) => {
                    let asks = gifts::goes(&sim.data, r, &id).is_some_and(|g| g.asks);
                    let old = onto.as_ref().and_then(|s| id_at(sim, r, s));
                    if asks && old.is_none() && onto.is_none() {
                        self.asking = Some(id);
                    } else {
                        let at = match &onto {
                            Some(Spot::Place(place)) => Some(place.clone()),
                            _ => None,
                        };
                        out = Some(Command::PutOn { part: id, instead: old, at });
                    }
                }
                _ => self.sounds.push(("tick", 0.8, 0.6)),
            }
        }
        let price = |id: &str| part(sim, r, id).map_or(0, |p| d.sell[p.rank.min(2)]);
        if right && self.asking.take().is_some() {
            self.fresh = false;
        }
        let holds = unsafe { ffi::IsMouseButtonDown(1) || ffi::IsKeyDown(261) || ffi::IsKeyDown(259) || ffi::IsGamepadButtonDown(0, 8) };
        self.fresh |= !holds;
        let before = self.count;
        self.count = match &now {
            Some(_) if holds && self.fresh && ready && self.asking.is_none() && dragged.is_none() => self.count + unsafe { ffi::GetFrameTime() } / COUNT,
            _ => (self.count - unsafe { ffi::GetFrameTime() } * 5.0).max(0.0),
        };
        if let Some(id) = now.as_ref().filter(|_| self.count > before) {
            // Each tooth can be heard, a little higher than the last.
            let n = price(id) as f32;
            if (self.count * n) as u32 > (before * n) as u32 {
                self.sounds.push(("tooth", 0.5, 0.9 + self.count * 0.4));
            }
            if self.count >= 1.0 {
                sold = Some(id.clone());
            }
        }
        if let Some(id) = sold {
            (self.count, self.fresh) = (0.0, false);
            out = Some(Command::Sell(id));
        }

        // --- Your weapon ---
        let title = q(20.0);
        write("The weaponsmith", x0, q(14.0), q(27.0), Face::Title, PAPER);
        hud.teeth(x0 + all - q(28.0), q(28.0), r.teeth, true);
        panel(table, [40, 24, 20], [86, 54, 38]);
        // Planks.
        for i in 1..5 {
            let y = table[1] + table[3] * i as f32 / 5.0;
            stroke(table[0] + q(5.0), y, table[0] + table[2] - q(5.0), y, q(1.6), [54, 32, 26], 0.8);
        }
        write("On your weapon", x0 + q(16.0), q(60.0), title, Face::Title, PAPER);
        let t = format!("{} of {}", r.parts.len(), d.most);
        write(&t, x0 + q(24.0) + width("On your weapon", title, Face::Title), q(65.0), q(14.0), Face::Text, if r.parts.len() >= d.most { LIT } else { QUIET });
        // Light from above, so the weapon is the brightest thing on it.
        for i in 0..7 {
            let k = 1.0 - i as f32 / 7.0;
            hud.print.surface("block", hud.w * 0.5 - shown[2] * 0.52 * k, shown[1] + shown[3] * (0.5 - 0.46 * k), shown[2] * 1.04 * k, shown[3] * 0.92 * k, q(30.0) * k, [214, 150, 84], 0.055);
        }
        if let Some(p) = &self.picture {
            hud.thing(p, hud.w * 0.5, shown[1] + shown[3] * 0.5, shown[2], shown[3], 1.0);
        }
        // What would go on, and what would come off for it.
        let coming = self.asking.clone().or(now.clone().filter(|_| matches!(self.at, Some(Spot::Pocket(_)))));
        let goes = coming.as_ref().and_then(|id| gifts::goes(&sim.data, r, id));
        for (s, b) in &spots {
            let [x, y, w, h] = *b;
            let cx = x + w * 0.5;
            let hot = self.at.as_ref() == Some(s);
            let id = id_at(sim, r, s).filter(|_| dragged.as_ref() != Some(s));
            let have = id.as_ref().and_then(|id| part(sim, r, id));
            match s {
                Spot::Place(name) => {
                    let new = goes.as_ref().filter(|g| g.place == *name).and(coming.as_ref()).and_then(|id| part(sim, r, id));
                    // Any of them can come off for it.
                    let asked = self.asking.is_some() && have.is_some();
                    let c = if hot || new.is_some() || asked { LIT } else { QUIET };
                    if let Some(m) = self.marks.iter().find(|m| m.0 == *name) {
                        let (px, py) = mark(&m.1);
                        for (o, c, t, k) in [(q(1.2), INK, 2.8, 0.6), (0.0, c, 1.4, 0.9)] {
                            stroke(px + o, py + o, px + o, y - q(9.0) + o, q(t), c, k);
                            stroke(px + o, y - q(9.0) + o, cx + o, y + o, q(t), c, k);
                        }
                        disc(px, py, q(4.8), INK, 0.9);
                        disc(px, py, q(3.3), c, 1.0);
                        if have.is_none() && new.is_none() {
                            disc(px, py, q(2.0), INK, 1.0);
                        }
                    }
                    let filled = have.is_some() || new.is_some();
                    hud.print.surface("block", x - q(1.5), y - q(1.5), w + q(3.0), h + q(3.0), q(7.0), if hot || new.is_some() || asked { LIT } else { INK }, 1.0);
                    hud.print.surface("block", x, y, w, h, q(6.0), if filled { [46, 58, 66] } else { [62, 40, 32] }, 1.0);
                    mid(name, cx, y + q(5.0), q(13.0), Face::Text, if filled { QUIET } else { FAINT }, w - q(10.0));
                    match (new, have) {
                        (Some(new), old) => {
                            mid(&new.name, cx, y + q(20.0), q(19.0), Face::Title, LIT, w - q(12.0));
                            let t = old.map_or("nothing comes off".to_string(), |o| format!("{} comes off", o.name));
                            mid(&t, cx, y + q(43.0), q(12.5), Face::Text, if old.is_some() { [255, 142, 122] } else { QUIET }, w - q(10.0));
                        }
                        (None, Some(p)) => mid(&p.name, cx, y + q(25.0), q(21.0), Face::Title, if hot || asked { LIT } else { PAPER }, w - q(12.0)),
                        _ => mid("empty", cx, y + q(29.0), q(14.0), Face::Text, FAINT, w),
                    }
                }
                Spot::Pocket(0) => {
                    panel(sack, [52, 30, 20], [122, 78, 46]);
                    // Its seam.
                    let (a, b, y, y2) = (sack[0] + q(9.0), sack[0] + sack[2] - q(9.0), sack[1] + q(8.0), sack[1] + sack[3] - q(8.0));
                    let n = 40;
                    for i in 0..n {
                        let (s, e) = (a + (b - a) * i as f32 / n as f32, a + (b - a) * (i as f32 + 0.55) / n as f32);
                        stroke(s, y, e, y, q(1.4), [214, 170, 104], 0.8);
                        stroke(s, y2, e, y2, q(1.4), [214, 170, 104], 0.8);
                    }
                    write("In your sack", sack[0] + q(16.0), sack[1] + q(11.0), title * 0.9, Face::Title, PAPER);
                    let t = format!("{} of {}", r.sack.len(), d.sack);
                    write(&t, sack[0] + q(24.0) + width("In your sack", title * 0.9, Face::Title), sack[1] + q(14.0), q(14.0), Face::Text, if r.sack.len() >= d.sack { LIT } else { QUIET });
                }
                _ => {}
            }
            if let Spot::Pocket(_) = s {
                hud.print.surface("block", x - q(1.5), y - q(1.5), w + q(3.0), h + q(3.0), q(8.0), if hot && have.is_some() { LIT } else { INK }, 1.0);
                hud.print.surface("block", x, y, w, h, q(7.0), if have.is_some() { [80, 50, 34] } else { [66, 42, 30] }, 1.0);
                if let (Some(id), Some(p)) = (&id, have) {
                    if let Some(t) = self.pockets.get(id) {
                        let s = q(76.0) * if hot { 1.08 } else { 1.0 };
                        hud.thing(t, cx, y + q(41.0), s, s, 1.0);
                    }
                    mid(&p.name, cx, y + h - q(43.0), q(18.0), Face::Title, if hot { LIT } else { PAPER }, w - q(10.0));
                    mid(&format!("for the {}", r.place_for(&sim.data, id).to_lowercase()), cx, y + h - q(21.0), q(12.5), Face::Text, QUIET, w - q(10.0));
                } else {
                    mid("empty", cx, y + h * 0.5 - q(8.0), q(14.0), Face::Text, FAINT, w);
                }
            }
        }

        // --- What it does, on paper ---
        let [x, y, w, h] = slip;
        hud.print.surface("block", x + q(3.0), y + q(5.0), w, h, q(9.0), INK, 0.6);
        hud.print.surface("sheet", x, y, w, h, q(20.0), [236, 214, 160], 1.0);
        let (tx, most) = (x + q(16.0), w - q(32.0));
        let id = self.asking.clone().or(now);
        if let Some((id, p)) = id.as_ref().and_then(|id| Some((id, part(sim, r, id)?))) {
            write(&p.name, tx, y + q(10.0), q(24.0), Face::Title, INK);
            let mut ty = y + q(38.0);
            for l in wrapped(hud.print, &p.text, q(14.5), most) {
                write(&l, tx, ty, q(14.5), Face::Text, [74, 50, 44]);
                ty += q(15.5);
            }
            ty += q(3.0);
            // The numbers it changes. What comes off is on the plate already.
            let card = Card { what: Thing::Part(id.clone()), rank: p.rank, price: 0 };
            for l in gifts::details(&sim.data, r, &sim.seconds, &card).iter().filter(|l| l.good.is_some() && l.text.contains(" to ") && l.head != "Comes off") {
                if ty > y + h - q(56.0) {
                    break;
                }
                write(&l.head, tx, ty, q(13.5), Face::Text, [104, 78, 64]);
                write(&l.text, tx + most - width(&l.text, q(13.5), Face::Text), ty, q(13.5), Face::Text, if l.good == Some(true) { LEAF } else { BLOOD });
                ty += q(14.5);
            }
            // And what you can do.
            let on = r.part(id);
            let full = on && r.sack.len() >= d.sack;
            let (a, b) = if c.on_pad { ("A", "X") } else { ("Click", "Hold right click") };
            let sells = d.sell[p.rank.min(2)];
            let lines = if self.asking.is_some() {
                [("Your weapon is full. Click the one that comes off".to_string(), BLOOD), (format!("{}   never mind", if c.on_pad { "X" } else { "Right click" }), [104, 78, 64])]
            } else {
                [
                    if full { ("Your sack is full, so it can't come off".into(), BLOOD) } else { (format!("{a}   {}", if on { "take it off, into your sack" } else { "put it on" }), INK) },
                    (format!("{b}   sell it for {sells} teeth"), INK),
                ]
            };
            stroke(tx, y + h - q(43.0), tx + most, y + h - q(43.0), q(1.2), [150, 116, 84], 0.8);
            for (i, (t, c)) in lines.iter().enumerate() {
                let px = q(14.0) * (most / width(t, q(14.0), Face::Text)).min(1.0);
                write(t, tx, y + h - q(38.0) + i as f32 * q(15.5), px, Face::Text, *c);
            }
        } else {
            for (i, l) in wrapped(hud.print, "Parts on your weapon work. Parts in your sack don't, until you put them on here.", q(15.0), most).iter().enumerate() {
                write(l, tx, y + q(18.0) + i as f32 * q(16.5), q(15.0), Face::Text, [74, 50, 44]);
            }
            write(if c.on_pad { "Choose a part" } else { "Point at a part, or drag it" }, tx, y + h - q(30.0), q(14.0), Face::Text, [104, 78, 64]);
        }
        // --- The pan ---
        let holding = dragged.as_ref().and_then(|s| id_at(sim, r, s));
        let over = holding.is_some() && inside(mouse, pan);
        let for_it = holding.as_ref().or(id.as_ref().filter(|_| self.asking.is_none())).map(|id| price(id));
        let px = pan[0] + pan[2] * 0.5;
        let py = pan[1] + q(66.0) + if over { q(4.0) } else { q(5.0) * self.count.min(1.0) };
        let side = q(150.0);
        if over || self.count > 0.0 {
            for i in 0..6 {
                let k = 1.0 - i as f32 / 6.0;
                disc(px, py + side * 0.17, q(74.0) * k, LIT, 0.05);
            }
        }
        if let Some(p) = &self.pan {
            hud.thing(p, px, py, side, side, 1.0);
        }
        // The teeth in it: as many as you get. Where each one lies is always the same.
        let lies = |i: u32| {
            let (a, far) = (i as f32 * 2.4, ((i as f32 + 0.5) / 18.0).sqrt());
            (px + a.cos() * far * q(29.0), py + side * 0.215 + a.sin() * far * q(9.0) - (1.0 - far) * q(5.0))
        };
        let tooth = |x: f32, y: f32, a: f32| {
            let s = q(14.0);
            hud.print.picture("tooth", x - s * 0.5, y - s * 0.5, s, s, INK, Some([244, 226, 180]), a);
        };
        if let Some(n) = for_it {
            let there = if over { n as f32 } else { self.count.min(1.0) * n as f32 };
            for i in 0..(there.ceil() as u32) {
                let k = (there - i as f32).clamp(0.0, 1.0);
                let (x, y) = lies(i);
                tooth(x, y - (1.0 - k * k) * q(70.0), (k * 4.0).min(1.0));
            }
        }
        // Sold: they fly to the ones you have.
        if let Some((n, since)) = self.paid {
            let t = self.age - since;
            for i in 0..n {
                let k = ((t - i as f32 * 0.018) / 0.42).clamp(0.0, 1.0);
                if k < 1.0 {
                    let ((x, y), e) = (lies(i), k * k * (3.0 - 2.0 * k));
                    tooth(x + (x0 + all - q(40.0) - x) * e, y + (q(28.0) - y) * e, 1.0);
                }
            }
            if t > 1.0 {
                self.paid = None;
            }
        }
        let low = pan[1] + pan[3] - q(37.0);
        match for_it {
            Some(n) => {
                let big = if over || self.count > 0.0 { q(38.0) } else { q(30.0) };
                let t = format!("+{n}");
                let w = width(&t, big, Face::Title);
                hud.print.write(&t, px - w * 0.5 + q(1.2), low + q(1.2), big, Face::Title, INK, 1.0);
                hud.print.write(&t, px - w * 0.5, low, big, Face::Title, if over || self.count > 0.0 { LIT } else { PAPER }, 1.0);
            }
            None => mid("drop a part here", px, low + q(4.0), q(12.5), Face::Text, QUIET, pan[2]),
        }
        if for_it.is_none() {
            mid("to sell it", px, low + q(17.0), q(12.5), Face::Text, QUIET, pan[2]);
        }
        // What the mouse holds.
        if let Some(t) = dragged.and_then(|s| id_at(sim, r, &s)).and_then(|id| self.pockets.get(&id)) {
            hud.thing(t, mouse.0, mouse.1 - if over { q(16.0) } else { 0.0 }, q(if over { 70.0 } else { 92.0 }), q(if over { 70.0 } else { 92.0 }), 1.0);
        }
        // The way out.
        let t = format!("{}   done", if c.on_pad { c.name("leave") } else { "Esc".into() });
        let (tw, ty) = (hud.width(&t, 1), hud.h - q(27.0));
        let on = !c.on_pad && (mouse.0 - hud.w * 0.5).abs() < tw * 0.5 + q(12.0) && (mouse.1 - ty - q(7.0)).abs() < q(13.0);
        hud.say_mid(&t, hud.w * 0.5, ty, 1, if on { LIT } else { PAPER });
        if ready && (c.hit("leave") || on && press) && !self.back() {
            return Some(Command::Leave);
        }
        out
    }
}
