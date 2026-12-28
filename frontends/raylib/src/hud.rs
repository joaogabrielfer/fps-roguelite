//! What is on the screen while you play, always as sharp as the window, over the coarse picture.

use crate::controls::{Burns, Controls};
use crate::feel::Feel;
use crate::gfx::{Rgb, arc, disc, rect, ring, stroke, triangle};
use crate::print::{Face, Print, turned};
use crate::view::{Aim, View};
use raylib::ffi;
use sim::gifts::{Curse, Thing, at_smith, at_stall};
use sim::replay::Ghost;
use sim::run::{End, Phase, Stop};
use sim::world::Timed;
use sim::{DT, HZ, Sim};
use std::f32::consts::PI;

pub const PAPER: Rgb = [240, 226, 190];
pub const INK: Rgb = [27, 15, 21];
pub const GOLD: Rgb = [242, 182, 50];
pub const RED: Rgb = [216, 70, 52];
pub const GREEN: Rgb = [150, 205, 120];
pub const DIM: Rgb = [176, 160, 160];
/// Everything that is a price you pay.
pub const CURSED: Rgb = [138, 20, 24];
/// Seconds you have to read what a door did to you, and how long that needs to get into its corner.
const CURSE_READ: f32 = 1.8;
const CURSE_FLIES: f32 = 0.55;
/// The second colour in prints.
pub const BLOOD: Rgb = [168, 40, 34];
/// In range, but not where it hits hardest.
const NEAR: Rgb = [235, 130, 110];

pub struct Hud<'a> {
    pub w: f32,
    pub h: f32,
    /// Thickness of thin lines, in whole pixels.
    pub u: i32,
    pub print: &'a Print,
}

/// Numbers about the program itself.
#[derive(Default)]
pub struct Meter {
    frames: std::collections::VecDeque<f32>,
    pub rules_ms: f32,
}

impl Meter {
    pub fn add(&mut self, dt: f32) {
        self.frames.push_back(dt);
        if self.frames.len() > 600 {
            self.frames.pop_front();
        }
    }
    /// All of these at once, however many.
    pub fn all(&mut self, frames: &[f32]) {
        self.frames = frames.iter().copied().collect();
    }
    pub fn clear(&mut self) {
        self.frames.clear();
    }
    /// Average, and the average of the slowest hundredth.
    pub fn fps(&self) -> (f32, f32) {
        if self.frames.is_empty() {
            return (0.0, 0.0);
        }
        let mut v: Vec<f32> = self.frames.iter().copied().collect();
        v.sort_by(f32::total_cmp);
        let slow = &v[v.len() - (v.len() / 100).max(1)..];
        (v.len() as f32 / v.iter().sum::<f32>().max(1e-6), slow.len() as f32 / slow.iter().sum::<f32>().max(1e-6))
    }
}

pub fn clock(ticks: u32) -> String {
    let s = ticks as f32 * DT;
    if s >= 60.0 { format!("{}:{:05.2}", s as u32 / 60, s % 60.0) } else { format!("{s:.2}") }
}

/// Nothing hangs over your health: no mask, and no item that counts.
fn bare_row(sim: &Sim, r: &sim::run::Run) -> bool {
    r.masks.is_empty() && !r.items.iter().any(|i| sim::items::fill(&sim.data, r, i).is_some())
}

/// Letter sizes on a screen 1080 pixels high. The first is for everything you read, the others are titles.
const SIZES: [f32; 5] = [27.0, 27.0, 44.0, 66.0, 96.0];

/// Moves names that stand in a row apart until none touches another, and keeps them between two edges.
pub fn spread(at: &mut [f32], wide: &[f32], gap: f32, edges: (f32, f32)) {
    for _ in 0..24 {
        for i in 1..at.len() {
            let over = (wide[i] + wide[i - 1]) * 0.5 + gap - (at[i] - at[i - 1]);
            if over > 0.0 {
                at[i - 1] -= over * 0.5;
                at[i] += over * 0.5;
            }
        }
        if let (Some(a), Some(w)) = (at.first_mut(), wide.first()) {
            *a = a.max(edges.0 + w * 0.5);
        }
        if let (Some(a), Some(w)) = (at.last_mut(), wide.last()) {
            *a = a.min(edges.1 - w * 0.5);
        }
    }
}

mod night;

impl<'a> Hud<'a> {
    pub fn new(w: i32, h: i32, print: &'a Print) -> Hud<'a> {
        Hud { w: w as f32, h: h as f32, u: (h as f32 / 540.0).round().max(1.0) as i32, print }
    }
    /// Everything is laid out for a screen 540 high.
    pub fn px(&self, v: f32) -> f32 {
        v * self.h / 540.0
    }
    fn face(k: i32, s: &str) -> Face {
        match s.trim_start_matches('+').as_bytes().first() {
            _ if k < 2 => Face::Text,
            Some(b'0'..=b'9') => Face::Digits,
            _ => Face::Title,
        }
    }
    pub fn size(&self, k: i32) -> f32 {
        SIZES[k as usize] * self.h / 1080.0
    }
    pub fn width(&self, s: &str, k: i32) -> f32 {
        self.print.width(s, self.size(k), Self::face(k, s))
    }
    /// Text without a shadow, for paper.
    pub fn write(&self, s: &str, x: f32, y: f32, k: i32, c: Rgb) {
        self.print.write(s, x, y, self.size(k), Self::face(k, s), c, 1.0);
    }
    /// Text with a dark edge, readable over anything.
    pub fn say(&self, s: &str, x: f32, y: f32, k: i32, c: Rgb) {
        let d = self.u as f32 * if k > 2 { 2.0 } else { 1.0 };
        for (dx, dy, a) in [(d, d, 0.9), (-d, 0.0, 0.5), (0.0, -d, 0.5), (d, 0.0, 0.5), (0.0, d * 2.0, 0.5)] {
            self.print.write(s, x + dx, y + dy, self.size(k), Self::face(k, s), INK, a);
        }
        self.write(s, x, y, k, c);
    }
    pub fn say_mid(&self, s: &str, x: f32, y: f32, k: i32, c: Rgb) {
        self.say(s, x - self.width(s, k) * 0.5, y, k, c);
    }
    /// A strip of ink with rough edges.
    pub fn block(&self, x: f32, y: f32, w: f32, h: f32, c: Rgb, a: f32) {
        self.print.surface("block", x, y, w, h, self.px(7.0).min(h * 0.30), c, a);
    }
    /// A printed bar, full up to `part`.
    pub fn bar(&self, x: f32, y: f32, w: f32, h: f32, part: f32, c: Rgb) {
        let b = self.px(2.5);
        self.block(x - b, y - b, w + b * 2.0, h + b * 2.0, INK, 0.92);
        if part > 0.0 {
            self.block(x, y, (w * part.min(1.0)).max(b * 2.0), h, c, 1.0);
        }
    }

    /// Something real from its own picture, around a point, with its shadow.
    pub fn thing(&self, t: &ffi::RenderTexture2D, x: f32, y: f32, w: f32, h: f32, alpha: f32) {
        let t = t.texture;
        let part = |v: f32| (v * alpha) as u8;
        for (d, c) in [(h * 0.045, ffi::Color { r: 0, g: 0, b: 0, a: part(140.0) }), (0.0, ffi::Color { r: part(255.0), g: part(255.0), b: part(255.0), a: part(255.0) })] {
            let to = ffi::Rectangle { x: x - w * 0.5 + d * 0.7, y: y - h * 0.5 + d, width: w, height: h };
            unsafe {
                // Its colours are already multiplied by how solid they are.
                ffi::BeginBlendMode(5);
                ffi::DrawTexturePro(t, ffi::Rectangle { x: 0.0, y: 0.0, width: t.width as f32, height: -t.height as f32 }, to, ffi::Vector2 { x: 0.0, y: 0.0 }, 0.0, c);
                ffi::EndBlendMode();
            }
        }
    }
    /// A gold tooth and how many, around the middle.
    pub fn teeth(&self, x: f32, y: f32, n: u32, enough: bool) {
        let t = n.to_string();
        let (s, w) = (self.px(17.0), self.width(&t, 2));
        let x = x - (s + self.px(4.0) + w) * 0.5;
        self.print.picture("tooth", x, y - s * 0.5, s, s, INK, Some(GOLD), 1.0);
        self.say(&t, x + s + self.px(4.0), y - self.px(11.0), 2, if enough { GOLD } else { RED });
    }

    /// The masks on your belt, how far each one is, and your teeth.
    fn belt(&self, sim: &Sim, view: &View, x: f32, y: f32) {
        let Some(r) = &sim.run else { return };
        let side = self.px(34.0);
        for (i, m) in r.masks.iter().enumerate() {
            let new = view.grew.as_ref().filter(|g| g.0 == m.id).map_or(0.0, |g| (1.0 - g.1 / 0.7).max(0.0).powi(2));
            let s = side * (1.0 + 0.6 * new);
            let (mx, my) = (x + side * 0.5 + i as f32 * (side + self.px(9.0)), y - side * 0.5);
            let paper = if new > 0.0 { [255, 224, 140] } else { [222, 206, 172] };
            for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0f32)] {
                let d = self.u as f32;
                self.print.layer(&m.id, true, mx - s * 0.5 + dx * d, my - s * 0.5 + dy * d, s, s, INK, 1.0);
            }
            self.print.layer(&m.id, true, mx - s * 0.5, my - s * 0.5, s, s, paper, 1.0);
            self.print.layer(&m.id, false, mx - s * 0.5, my - s * 0.5, s, s, INK, 1.0);
            let t = m.level.to_string();
            self.say(&t, mx + side * 0.5 - self.width(&t, 1) * 0.7, y - self.px(13.0), 1, GOLD);
            if m.level < sim.data.run.masks.levels {
                self.bar(mx - side * 0.5, y + self.px(2.0), side, self.px(2.5), m.got / r.needs(&sim.data, m).max(0.01), PAPER);
            }
        }
    }

    /// Items that count something, next to the masks, and how far each one is. The others have nothing to say.
    fn counting(&self, sim: &Sim, x: f32, y: f32) {
        let Some(r) = &sim.run else { return };
        let side = self.px(26.0);
        let mut x = x;
        for id in &r.items {
            let Some(full) = sim::items::fill(&sim.data, r, id) else { continue };
            let name = format!("item_{id}");
            let ready = full >= 0.999;
            let (mx, my) = (x, y - side);
            for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0f32)] {
                let d = self.u as f32;
                self.print.layer(&name, true, mx + dx * d, my + dy * d, side, side, INK, 1.0);
            }
            self.print.layer(&name, true, mx, my, side, side, if ready { GOLD } else { [222, 206, 172] }, 1.0);
            self.print.layer(&name, false, mx, my, side, side, INK, 1.0);
            self.bar(mx, y + self.px(2.0), side, self.px(2.5), full, if ready { GOLD } else { PAPER });
            x += side + self.px(9.0);
        }
    }

    /// Damage, thrown up from every hit. They land big, shrink to their size and fall away.
    pub fn numbers(&self, feel: &Feel, view: &View) {
        let (size, pop) = (feel.get("numbers", "size"), feel.get("numbers", "pop"));
        if size <= 0.0 {
            return;
        }
        for n in &view.numbers {
            let life = if n.kill { 1.0 } else { 0.8 };
            let t = n.age;
            let Some((x, y, far)) = view.on_screen(n.at + sim::Vec3::Y * 0.55) else { continue };
            // Far ones stay readable, near ones don't cover everything.
            let near = (9.0 / far.max(1.0)).clamp(0.72, 1.25);
            let (c, k): (Rgb, f32) = if n.crit { ([255, 132, 44], 1.35) } else if n.sweet { (GOLD, 1.2) } else { (PAPER, 0.85) };
            let k = k * if n.kill { 1.2 } else { 1.0 };
            let tall = (self.px(31.0) * size * near * k).min(self.h * 0.11);
            let grown = 1.0 + pop * 1.1 * (1.0 - t * 9.0).max(0.0).powi(2);
            let px = self.w * 0.5 * (1.0 + x) + n.side * self.px(60.0) * t * pop.max(0.3);
            let py = self.h * 0.5 * (1.0 - y) - self.px(95.0) * t + self.px(120.0) * t * t * pop;
            let a = ((life - t) * 5.0).clamp(0.0, 1.0);
            let s = format!("{:.0}{}", n.damage.max(1.0), if n.crit { "!" } else { "" });
            let tall = tall * feel.get("number_type", "size");
            turned(px, py, n.side * 7.0 * pop, grown, || {
                // They leave by getting smaller, so the shadow never shows through.
                self.print.number(feel.word("number_type", "font"), &s, px, py, tall * a.sqrt(), if t < 0.05 { [255, 250, 232] } else { c }, INK, 1.0);
            });
        }
    }

    pub fn crosshair(&self, sim: &Sim, feel: &Feel, view: &View) {
        let (x, y) = (self.w * 0.5, self.h * 0.5);
        let u = self.u as f32;
        let reach = feel.get("crosshair", "reach") > 0.0;
        let aim = view.aim.filter(|_| reach);
        let c = match aim {
            Some(a) if a.strong => GOLD,
            Some(a) if a.reached => NEAR,
            _ => PAPER,
        };
        if feel.get("crosshair", "dot") > 0.0 {
            rect(x - 2.0 * u, y - 2.0 * u, 4.0 * u, 4.0 * u, INK, 0.7);
            rect(x - u, y - u, 2.0 * u, 2.0 * u, c, 1.0);
        }
        if feel.get("crosshair", "cross") > 0.0 {
            for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0f32)] {
                stroke(x + dx * 4.0 * u, y + dy * 4.0 * u, x + dx * 10.0 * u, y + dy * 10.0 * u, 2.0 * u, c, 1.0);
            }
        }
        if let Some(w) = sim.weapon() {
            if w.attack.head > 0.0 {
                self.six(sim, view, w, c);
            } else if w.attack.apart > 0.0 {
                self.twins(sim, feel, view, &w.attack, w.magazine, w.reload, c);
            } else if w.attack.pellets > 1 {
                self.cloud(sim, view, &w.attack, w.magazine, w.reload, c);
            } else if let (Some(from), Some(a)) = (w.attack.sweet_from, aim) {
                self.distance(&w.attack, from, &a);
            }
        }
        if sim.run.as_ref().is_some_and(|r| r.part("piston") && r.cards.is_empty() && !r.waits()) {
            self.piston(sim);
        }
        let size = feel.get("hit_marker", "size");
        for m in &view.markers {
            let life = if m.kill { 0.35 } else { 0.18 };
            if size > 0.0 && m.age < life {
                let k = 1.0 - m.age / life;
                let (a, b) = ((7.0 + 5.0 * (1.0 - k)) * u * size, (14.0 + 9.0 * (1.0 - k)) * u * size);
                let c = if m.kill { RED } else if m.sweet { GOLD } else { PAPER };
                for (dx, dy) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0f32)] {
                    stroke(x + dx * a * 0.7, y + dy * a * 0.7, x + dx * b * 0.7, y + dy * b * 0.7, 2.0 * u * size.max(1.0), c, k);
                }
            }
            if feel.get("hit_marker", "number") > 0.0 {
                let c = if m.sweet { GOLD } else { PAPER };
                self.say(&format!("{:.0}", m.damage), x + 22.0 * u, y - (10.0 + m.age * 60.0) * u, if m.sweet { 2 } else { 1 }, c);
            }
        }
    }

    /// For weapons that shoot many pellets: a ring exactly as large as the cloud. The bottom shows what is loaded.
    fn cloud(&self, sim: &Sim, view: &View, w: &sim::data::Attack, magazine: u32, reload: f32, c: Rgb) {
        let (x, y, u) = (self.w * 0.5, self.h * 0.5, self.u as f32);
        let real = (w.spread * 0.5).to_radians().tan() / view.half_view.max(0.1) * self.h * 0.5;
        let arms = &sim.arms;
        // Jumps outwards with a shot and settles.
        let r = real.max(8.0 * u) * (1.0 + 0.45 * (-arms.since_attack * 9.0).exp());
        let strong = c == GOLD;
        let empty = arms.reloading > 0.0 || (magazine > 0 && arms.loaded == 0);
        let (c, a) = if empty { (DIM, 0.55) } else { (c, 0.95) };
        let thick = if strong && !empty { 3.0 } else { 2.0 } * u;
        for (from, to) in [(-42.0, 42.0), (138.0, 222.0)] {
            arc(x, y, r, thick + 2.0 * u, from - 1.5, to + 1.5, INK, 0.55);
            arc(x, y, r, thick, from, to, c, a);
        }
        if magazine == 0 {
            return;
        }
        // One piece for each shell. While you reload they fill up again.
        let full = if arms.reloading > 0.0 { ((1.0 - arms.reloading / reload.max(0.01)) * magazine as f32) as u32 } else { arms.loaded };
        let step = 72.0 / magazine as f32;
        for i in 0..magazine {
            let from = 126.0 - i as f32 * step;
            let on = i < full;
            arc(x, y, r, 4.0 * u, from - step + 1.5, from - 1.5, INK, 0.55);
            arc(x, y, r, 2.0 * u, from - step + 2.5, from - 2.5, if on { RED } else { DIM }, if on { 1.0 } else { 0.25 });
        }
    }

    /// For two barrels that meet ahead: a circle around where each slug goes at what you look at, open towards the
    /// other one. Where they overlap nothing is drawn, so together they are one shape.
    #[allow(clippy::too_many_arguments)]
    fn twins(&self, sim: &Sim, feel: &Feel, view: &View, w: &sim::data::Attack, magazine: u32, reload: f32, c: Rgb) {
        let (x, y, u) = (self.w * 0.5, self.h * 0.5, self.u as f32);
        let arms = &sim.arms;
        let d = view.sight.max(0.1);
        let out = sim::weapon::aside(w, d) / d / view.half_view.max(0.1) * self.h * 0.5;
        let jump = 1.0 + 0.45 * (-arms.since_attack * 9.0).exp();
        let off = (out * jump).clamp(-90.0 * u, 90.0 * u);
        let (gap, r) = (off.abs(), 14.0 * u);
        let empty = arms.reloading > 0.0 || (magazine > 0 && arms.loaded == 0);
        let gold = c == GOLD && !empty;
        let (c, a) = if empty { (DIM, 0.6) } else if gold { (GOLD, 1.0) } else { (PAPER, 0.95) };
        let full = if arms.reloading > 0.0 { ((1.0 - arms.reloading / reload.max(0.01)) * magazine as f32) as u32 } else { arms.loaded };
        let style = Twin::from(feel.get("two_barrels", "style"));
        for (side, s) in [(0, -1.0f32), (1, 1.0)] {
            let cx = x + s * gap;
            let line = twin(style, gap / r, gold);
            let line: Vec<_> = line.iter().map(|p| (cx + s * p.0 * r, y + p.1 * r, p.2 * u)).collect();
            brush(&line, 2.0 * u, INK, 0.6);
            brush(&line, 0.0, c, a);
            // Past the point where they meet, the left barrel shoots to the right.
            let barrel = if off < 0.0 { 1 - side } else { side };
            let count = if barrel == 0 { magazine.div_ceil(2) } else { magazine / 2 };
            let outer = if s > 0.0 { 0.0 } else { 180.0 };
            let step = 72.0 / count.max(1) as f32;
            for j in 0..count {
                let from = outer - 36.0 + j as f32 * step;
                let on = j * 2 + (barrel as u32) < full;
                arc(cx, y, r + 6.0 * u, 4.0 * u, from + 1.5, from + step - 1.5, INK, 0.55);
                arc(cx, y, r + 6.0 * u, 2.0 * u, from + 2.5, from + step - 2.5, if on { RED } else { DIM }, if on { 1.0 } else { 0.25 });
            }
        }
    }

    /// For the revolver: the cylinder itself, one piece for every chamber, and exactly as wide as the next shot can go.
    /// Outside of it is whatever you are holding: a breath, a shot that looks for somebody, or one that gets harder.
    fn six(&self, sim: &Sim, view: &View, w: &sim::data::Weapon, c: Rgb) {
        let (x, y, u) = (self.w * 0.5, self.h * 0.5, self.u as f32);
        let (a, six) = (&sim.arms, &sim.arms.six);
        // While the whole cylinder goes it's about those shots. A slide doesn't help them, the Merry-Go-Round does.
        let fan = if six.fan.is_some() { w.second.as_ref() } else { None };
        let exact = sim.run.as_ref().is_some_and(|r| r.part("merry_go_round"));
        let steady = if fan.is_some() { exact } else { w.attack.steady && sim.player.sliding || six.aiming };
        let wide = if steady { 0.0 } else { fan.unwrap_or(&w.attack).spread + six.bloom };
        let r = ((wide * 0.5).to_radians().tan() / view.half_view.max(0.1) * self.h * 0.5).max(11.0 * u);
        let busy = a.reloading > 0.0 || a.loaded == 0;
        let n = w.magazine.max(1);
        let step = 360.0 / n as f32;
        let gap = if n > 8 { 4.0 } else { 7.0 };
        for i in 0..n {
            let mid = -90.0 + i as f32 * step;
            let (from, to) = (mid - step * 0.5 + gap, mid + step * 0.5 - gap);
            let on = i < a.loaded;
            let thick = if on && c == GOLD { 3.0 } else { 2.0 } * u;
            arc(x, y, r, thick + 2.0 * u, from - 2.0, to + 2.0, INK, if on { 0.6 } else { 0.35 });
            arc(x, y, r, thick, from, to, if on { c } else { DIM }, if on { if busy { 0.6 } else { 0.95 } } else { 0.35 });
        }
        let out = r + 6.0 * u;
        let part = |from: f32, to: f32, k: f32, c: Rgb| {
            arc(x, y, out, 4.0 * u, from.min(to) - 2.0, from.max(to) + 2.0, INK, 0.55);
            arc(x, y, out, 2.0 * u, from.min(to), from.max(to), DIM, 0.35);
            let end = from + (to - from) * k.clamp(0.0, 1.0);
            arc(x, y, out, 2.0 * u, from.min(end), from.max(end), c, 1.0);
        };
        if let Some(d) = w.second.as_ref() {
            // What is left of your breath, and then how it comes back.
            if d.aims > 0.0 && (six.aiming || six.rest > 0.0) {
                let (k, c) = if six.aiming { (six.breath / d.aims, NEAR) } else { (1.0 - six.rest / d.rest.max(0.1), DIM) };
                part(140.0, 40.0, k, c);
            }
            if d.finds > 0.0 && let Some(t) = six.pick {
                let due = d.windup + d.every * six.marks.len() as f32;
                let before = if six.marks.is_empty() { 0.0 } else { due - d.every };
                part(-90.0, 269.0, if six.next.is_some() || t < due { (t - before) / (due - before).max(0.05) } else { 1.0 }, if six.marks.is_empty() { PAPER } else { GOLD });
            }
        }
        if let Some(k) = six.thumb {
            part(-90.0, 269.0, k, if k >= 1.0 { GOLD } else { PAPER });
        }
        if sim.run.as_ref().is_some_and(|r| r.part("dead_mans_hand")) {
            // Five cards, and the ones you have.
            for i in 0..sim::revolver::HAND {
                let (cx, cy) = (x + (i as f32 - 2.0) * 7.0 * u - 2.0 * u, y + out + 9.0 * u);
                let on = i < six.hand;
                rect(cx - u, cy - u, 6.0 * u, 8.0 * u, INK, 0.6);
                rect(cx, cy, 4.0 * u, 6.0 * u, if six.hand >= sim::revolver::HAND { GOLD } else if on { PAPER } else { DIM }, if on { 1.0 } else { 0.3 });
            }
        }
        self.found(sim, view);
    }

    /// Whom a shot has found: a ring that closes on the next one, and a cross on everyone it already has.
    fn found(&self, sim: &Sim, view: &View) {
        let u = self.u as f32;
        let six = &sim.arms.six;
        let Some(t) = six.pick else { return };
        let at = |id: u32| {
            let e = sim.enemy(id)?;
            let d = &sim.data.enemies[&e.kind];
            let (x, y, far) = view.on_screen(e.middle(d))?;
            let tall = d.height / (far * view.half_view.max(0.05)) * self.h * 0.5;
            Some((self.w * 0.5 * (1.0 + x), self.h * 0.5 * (1.0 - y), (tall * 0.34).clamp(9.0 * u, 60.0 * u)))
        };
        if let Some((x, y, r)) = six.next.and_then(at) {
            let (long, every) = sim.weapon().and_then(|w| w.second.as_ref()).map_or((0.5, 0.0), |d| (d.windup, d.every));
            let before = if six.marks.is_empty() { 0.0 } else { long + every * (six.marks.len() as f32 - 1.0) };
            let k = ((t - before) / (long + every * six.marks.len() as f32 - before).max(0.05)).clamp(0.0, 1.0);
            let r = r * (1.7 - 0.7 * k);
            for i in 0..4 {
                let mid = i as f32 * 90.0 + 45.0 + 45.0 * (1.0 - k);
                arc(x, y, r, 4.0 * u, mid - 24.0, mid + 24.0, INK, 0.6);
                arc(x, y, r, 2.0 * u, mid - 22.0, mid + 22.0, PAPER, 0.5 + 0.5 * k);
            }
        }
        for (x, y, r) in six.marks.iter().filter_map(|id| at(*id)) {
            ring(x, y, r + u, 4.0 * u, INK, 0.6);
            ring(x, y, r, 2.0 * u, RED, 1.0);
            for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0f32)] {
                stroke(x + dx * r * 0.7, y + dy * r * 0.7, x + dx * r * 1.35, y + dy * r * 1.35, 2.0 * u, RED, 1.0);
            }
        }
    }

    /// Piston pressure: a small dial whose needle runs from empty to full, with steam venting as it fills.
    fn piston(&self, sim: &Sim) {
        let Some(r) = sim.run.as_ref().filter(|r| r.part("piston")) else { return };
        let u = self.u as f32;
        let (x, y, rad) = (self.w - self.px(46.0), self.h - self.px(112.0), self.px(23.0));
        let s = r.steam.clamp(0.0, 1.0);
        let full = s >= 0.999;
        disc(x, y, rad + 3.5 * u, INK, 0.72);
        disc(x, y, rad + u, [42, 30, 24], 0.94);
        ring(x, y, rad, 1.5 * u, DIM, 0.55);
        arc(x, y, rad - 3.0 * u, 2.2 * u, 150.0, 390.0, DIM, 0.42);
        if s > 0.002 {
            arc(x, y, rad - 3.0 * u, 2.4 * u, 150.0, 150.0 + 240.0 * s, if full { GOLD } else { PAPER }, 1.0);
        }
        for k in 0..=4 {
            let a = (150.0 + 60.0 * k as f32).to_radians();
            let (sn, cs) = a.sin_cos();
            let on = full && k == 4;
            stroke(x + cs * (rad - 6.5 * u), y + sn * (rad - 6.5 * u), x + cs * (rad - 2.0 * u), y + sn * (rad - 2.0 * u), 1.6 * u, if on { GOLD } else { DIM }, 0.85);
        }
        let a = (150.0 + 240.0 * s).to_radians();
        let (nx, ny) = (x + a.cos() * (rad - 7.5 * u), y + a.sin() * (rad - 7.5 * u));
        stroke(x, y, nx, ny, 3.2 * u, INK, 0.85);
        stroke(x, y, nx, ny, 1.7 * u, if full { GOLD } else { PAPER }, 1.0);
        disc(x, y, 3.4 * u, INK, 1.0);
        disc(x, y, 2.0 * u, if full { GOLD } else { PAPER }, 1.0);
        // Wisps over the dial as the steam builds.
        for i in 0..3 {
            let k = ((s * 3.0) - i as f32).clamp(0.0, 1.0);
            if k <= 0.0 {
                continue;
            }
            let wx = x + (i as f32 - 1.0) * 5.0 * u + (i as f32 * 1.7).sin() * 2.0 * u;
            let wy = y - rad - (4.0 + i as f32 * 4.0 + k * 3.0) * u;
            disc(wx, wy, (2.6 + k * 2.2) * u, if full { [255, 238, 190] } else { [232, 226, 216] }, 0.34 * k);
        }
        self.say_mid(if full { "full" } else { "steam" }, x, y + rad + 4.0 * u, 1, if full { GOLD } else { DIM });
    }

    /// For weapons that hit hardest at one distance: a small scale under the crosshair, from you to the end of the range.
    fn distance(&self, w: &sim::data::Attack, strong_from: f32, a: &Aim) {
        let (x, y, u) = (self.w * 0.5, self.h * 0.5 + 24.0 * self.u as f32, self.u as f32);
        let half = 30.0 * u;
        let to = |m: f32| x - half + (m / w.range).clamp(0.0, 1.12) * half * 2.0;
        rect(x - half - u, y - u, half * 2.0 + 2.0 * u, 5.0 * u, INK, 0.65);
        rect(to(0.0), y, to(w.close_until) - to(0.0), 3.0 * u, DIM, 0.35);
        rect(to(w.close_until), y, to(strong_from) - to(w.close_until) - u, 3.0 * u, PAPER, 0.7);
        rect(to(strong_from), y, to(w.range) - to(strong_from), 3.0 * u, GOLD, 1.0);
        let m = to(a.far);
        rect(m - 2.0 * u, y - 4.0 * u, 4.0 * u, 11.0 * u, INK, 0.8);
        rect(m - u, y - 3.0 * u, 2.0 * u, 9.0 * u, if a.strong { GOLD } else if a.reached { PAPER } else { RED }, 1.0);
        if a.strong {
            ring(self.w * 0.5, self.h * 0.5, 12.0 * u, 4.0 * u, INK, 0.5);
            ring(self.w * 0.5, self.h * 0.5, 11.0 * u, 2.0 * u, GOLD, 1.0);
        }
    }

    /// Speed, height, timing and frame rate.
    pub fn overlay(&self, sim: &Sim, view: &View, ghost: Option<&Ghost>, meter: &Meter) {
        let u = self.u as f32;
        // Above your health, if things you tried on gave you some.
        let up = sim.run.as_ref().map_or(0.0, |r| if bare_row(sim, r) { 52.0 } else { 92.0 } + if r.curse.is_some() { 42.0 } else { 0.0 });
        let (x, y) = (self.px(16.0), self.h - self.px(74.0 + up));
        let v = sim.player.speed();
        let run = sim.data.movement.run.speed;
        let c = if v > run * 2.0 { GOLD } else if v > run + 0.3 { [250, 214, 150] } else { PAPER };
        self.say(&format!("{v:.0}"), x, y, 4, c);
        let tw = self.width(&format!("{v:.0}"), 4);
        self.say("m/s", x + tw + self.px(5.0), y + self.px(25.0), 1, DIM);
        // The bar goes up to the soft cap, with a mark at running speed.
        let wide = self.px(150.0);
        let by = self.h - self.px(28.0 + up);
        let cap = sim.data.movement.run.soft_cap;
        self.bar(x, by, wide, self.px(5.0), v / cap, c);
        rect(x + wide * run / cap, by - 2.0 * u, 2.0 * u, 9.0 * u, PAPER, 0.8);
        let below = {
            let m = &sim.data.movement;
            sim.solid.trace(sim.player.middle(m), -sim::Vec3::Y * 100.0, sim.player.half(m)).t * 100.0
        };
        self.say(&format!("height {below:.1}"), x + wide + 14.0 * u, by - self.px(5.0), 1, DIM);

        self.timing(sim, view);
        let mx = self.w * 0.5;
        let (fps, slow) = meter.fps();
        let mut t = format!("{fps:.0} fps, slowest {slow:.0}");
        let n = sim.enemies.iter().filter(|e| e.crowd).count();
        if n > 0 {
            t = format!("{n} runners   rules {:.2} ms   {t}", meter.rules_ms);
        }
        let tw = self.width(&t, 1);
        self.say(&t, self.w - tw - self.px(12.0), self.px(10.0), 1, if fps > 59.0 { DIM } else { RED });

        // The lap.
        let lap = &sim.lap;
        if lap.running && lap.ticks > 0 {
            self.say_mid(&clock(lap.ticks), mx, self.px(14.0), 2, PAPER);
        } else if let Some(l) = lap.last.filter(|_| !lap.running) {
            self.say_mid(&format!("Lap {}", clock(l)), mx, self.px(14.0), 2, if lap.best == Some(l) { GOLD } else { PAPER });
        }
        if let Some(g) = ghost {
            self.say_mid(&format!("best {}", clock(g.ticks)), mx, self.px(38.0), 1, DIM);
        }
    }

    pub fn timing(&self, sim: &Sim, view: &View) {
        let u = self.u as f32;
        // Early or late: a strip around the moment of landing, and the last few presses.
        let (mx, my) = (self.w * 0.5, self.h - self.px(46.0));
        let half = self.px(120.0);
        let win = sim.data.movement.landing.window * 1000.0;
        let to_x = |ms: f32| mx + (ms / 300.0).clamp(-1.0, 1.0) * half;
        if !view.presses.is_empty() {
            rect(mx - half, my, half * 2.0, 4.0 * u, INK, 0.6);
            rect(to_x(-win), my, to_x(win) - to_x(-win), 4.0 * u, GREEN, 0.45);
            rect(mx - u, my - 4.0 * u, 2.0 * u, 12.0 * u, PAPER, 0.8);
            for (i, p) in view.presses.iter().enumerate().rev() {
                let a = if i == 0 { 1.0 } else { 0.45 - i as f32 * 0.05 };
                rect(to_x(p.ms) - 2.0 * u, my - 7.0 * u, 4.0 * u, 18.0 * u, if p.good { GREEN } else { RED }, a);
            }
            let p = &view.presses[0];
            if p.age < 2.5 {
                let what = if p.what == Timed::Slide { "slide" } else { "jump" };
                let when = if p.ms.abs() < 9.0 { "right on it".into() } else {
                    format!("{:.0} ms {}", p.ms.abs(), if p.ms < 0.0 { "early" } else { "late" })
                };
                let t = if p.good { format!("Perfect {what}, {when}") } else { format!("{what}: {when}") };
                self.say_mid(&t, mx, my - self.px(22.0), 1, if p.good { GREEN } else { RED });
            }
        }

    }

    /// A warm glow at both sides while you burn the candle. The flames in it are in `view/blaze.rs`.
    fn burning(&self, view: &View) {
        let (k, since, pulse) = view.burning();
        if k < 0.02 {
            return;
        }
        let burst = (-since * 5.0).exp().max(pulse * 0.8);
        let warm = [255, 120, 30];
        let wide = self.w * (0.10 + 0.16 * burst);
        crate::gfx::fade(0.0, 0.0, wide, self.h, warm, (0.20 + 0.35 * burst) * k, 0.0);
        crate::gfx::fade(self.w - wide, 0.0, wide, self.h, warm, 0.0, (0.20 + 0.35 * burst) * k);
    }

    /// Everything on screen in a run. The candle isn't here on purpose: it's on your weapon.
    pub fn run(&self, sim: &Sim, view: &View, c: Option<&Controls>, overlay: bool) {
        let Some(r) = &sim.run else { return };
        if matches!(r.phase, Phase::Over(_)) {
            return;
        }
        if r.waits() {
            // Nothing else to look at while you choose.
            return;
        }
        let keys = c;
        let u = self.u as f32;
        self.burning(view);
        let (x, y) = (self.px(18.0), self.h - self.px(40.0));
        let long = self.px(170.0);
        let part = r.health / r.most_health;
        let c = if part < 0.35 { RED } else { PAPER };
        // It swells with your heart when there's little left.
        let beat = self.px(7.0) * view.throb();
        self.bar(x, y - beat * 0.5, long, self.px(12.0) + beat, part, c);
        if r.shield > 0.0 {
            self.block(x, y, long * (r.shield / r.most_health).min(1.0), self.px(4.0), [120, 190, 225], 1.0);
        }
        self.say(&format!("{:.0}", r.health.ceil()), x + long + self.px(9.0), y - self.px(6.0), 2, c);
        if r.teeth > 0 {
            let t = format!("{:.0}", r.health.ceil());
            self.teeth(x + long + self.px(44.0) + self.width(&t, 2), y + self.px(5.0), r.teeth, true);
        }
        self.belt(sim, view, x, y - self.px(12.0));
        // A gap after the masks, so the two kinds are easy to tell apart.
        self.counting(sim, x + if r.masks.is_empty() { 0.0 } else { r.masks.len() as f32 * self.px(43.0) + self.px(8.0) }, y - self.px(12.0));
        if let Some(curse) = r.curse {
            // A row of its own over the masks, just as large as they are.
            let up = if bare_row(sim, r) { 48.0 } else { 89.0 };
            // First large, in the middle. Then it flies into its corner and stays there until the act is over.
            let flies = if r.fresh_curse() { ((view.arrived - CURSE_READ) / CURSE_FLIES).clamp(0.0, 1.0) } else { 1.0 };
            if flies < 1.0 {
                let under = format!("until you leave {}", sim.data.run.act[r.place().act].name);
                let side = self.px(34.0);
                self.curse_ribbon(curse, &under, [self.w * 0.5, self.h * 0.40], [x + side * 0.5, y - self.px(up) + side * 0.5], (view.arrived * 6.0).min(1.0), flies);
            } else {
                // It lands a bit too large, and settles.
                let lands = ((view.arrived - CURSE_READ - CURSE_FLIES) / 0.22).clamp(0.0, 1.0);
                self.curse_tag(curse, x, y - self.px(up), 1.0 + if r.fresh_curse() { 0.45 * (1.0 - lands) * (1.0 - lands) } else { 0.0 });
            }
        }
        // Kills to the next level-up.
        self.bar(x, y + self.px(18.0), long, self.px(4.0), r.got as f32 / r.need.max(1) as f32, GOLD);
        self.say(&format!("Level {}", r.level + 1), x + long + self.px(9.0), y + self.px(13.0), 1, GOLD);

        let mid = self.w * 0.5;
        let left = sim.enemies.iter().filter(|e| e.alive()).count() + r.coming();
        let place = r.place();
        let act = &sim.data.run.act[place.act].name;
        let under = self.night(sim, view, left) + self.boss(sim, view);
        if view.arrived < 2.4 && !r.waits() {
            self.say_mid(&sim.map_def().name, mid, self.h * 0.22, 4, PAPER);
            if r.plan.get((r.room as usize).wrapping_sub(1)).is_none_or(|p| p.act != place.act) {
                self.say_mid(act, mid, self.h * 0.22 - self.px(25.0), 2, GOLD);
            }
        }
        if let Some(c) = keys.filter(|_| at_stall(sim)) {
            self.say_mid(&format!("{}   see what's for sale", c.name("talk")), mid, self.h * 0.66, 2, GOLD);
        }
        if let Some(c) = keys.filter(|_| at_smith(sim)) {
            self.say_mid(&format!("{}   work on your weapon", c.name("talk")), mid, self.h * 0.66, 2, GOLD);
        }
        if r.phase == Phase::Clear && place.kind != Stop::Calm && view.arrived > 1.0 && !view.doors.read() {
            self.say_mid("The way out is open", mid, self.px(20.0) + under, 2, GOLD);
            if let Some(b) = r.plan.get(r.room as usize + 1).filter(|p| p.kind == Stop::Boss).and_then(|p| sim.data.maps[&p.map].room.as_ref()?.boss.as_ref()) {
                self.say_mid(&format!("Behind it: {}", b.name), mid, self.px(47.0) + under, 1, PAPER);
            }
        } else if r.neighbour.is_some() {
            if view.pulled < 3.0 {
                self.say_mid("They pulled at your mask", mid, self.h * 0.24, 2, RED);
            } else if view.opened < 4.0 {
                self.say_mid("Somebody knows who you are", mid, self.h * 0.24, 2, RED);
            }
            let way = if r.goes_at(&sim.data).is_some() { "Feed your candle up to the bright ring and they go" } else { "They know the way now. Only leaving this room helps" };
            self.say_mid(way, mid, self.h * 0.24 + self.px(27.0), 1, PAPER);
        }
        // Where the last ones are, unless you're looking at them.
        if r.phase == Phase::Fight && left <= sim.data.run.room.last && r.coming() == 0 && r.wave_is_last(sim) {
            for e in sim.enemies.iter().filter(|e| e.alive()) {
                let seen = view.on_screen(e.pos + sim::Vec3::Y).is_some_and(|(x, y, far)| x.abs() < 0.8 && y.abs() < 0.9 && far < 13.0);
                if !seen {
                    let turn = sim::angle_diff(sim::angles_to(e.pos - sim.player.pos).0, sim.player.yaw).to_degrees();
                    arc(mid, self.h * 0.5, 92.0 * u, 4.0 * u, -90.0 - turn - 5.0, -90.0 - turn + 5.0, INK, 0.7);
                    arc(mid, self.h * 0.5, 93.0 * u, 2.0 * u, -90.0 - turn - 4.0, -90.0 - turn + 4.0, PAPER, 0.9);
                }
            }
        }
        // Where you were hurt from, as an arc around the crosshair.
        for (from, age) in &view.hurts {
            let turn = sim::angle_diff(sim::angles_to(*from - sim.player.pos).0, sim.player.yaw).to_degrees();
            arc(mid, self.h * 0.5, 46.0 * u, 5.0 * u, -90.0 - turn - 24.0, -90.0 - turn + 24.0, [255, 60, 90], (1.0 - age).max(0.0));
        }
        if overlay {
            self.timing(sim, view);
        }
    }

    /// The string everything hangs on. `at` gives its height.
    pub fn string(&self, at: &dyn Fn(f32) -> f32) {
        let n = 28;
        let p = |i: usize| (i as f32 / n as f32) * (self.w + 40.0) - 20.0;
        for (dy, thick, c, a) in [(self.px(2.0), 2.4, INK, 0.5), (0.0, 2.2, [96, 74, 48], 1.0), (-self.px(0.5), 1.0, [196, 164, 112], 1.0)] {
            for i in 0..n {
                stroke(p(i), at(p(i)) + dy, p(i + 1), at(p(i + 1)) + dy, self.px(thick), c, a);
            }
        }
    }
    /// A clothespin.
    pub fn pin(&self, x: f32, y: f32, k: f32) {
        let (w, h) = (self.px(12.0) * k, self.px(35.0) * k);
        self.print.picture("pin", x - w * 0.5, y - h * 0.62, w, h, INK, Some([206, 160, 98]), 1.0);
    }
    /// A title as large as fits, up to `tall`.
    pub fn fit(&self, s: &str, x: f32, y: f32, across: f32, tall: f32, c: Rgb) -> f32 {
        let w = self.print.width(s, tall, Face::Title);
        let px = if w > across { tall * across / w } else { tall };
        self.print.write(s, x, y + (tall - px) * 0.5, px, Face::Title, c, 1.0);
        self.print.width(s, px, Face::Title)
    }

    /// Digits around a point, as large as fits.
    pub fn fit_mid(&self, s: &str, x: f32, y: f32, across: f32, tall: f32, c: Rgb) {
        let w = self.print.width(s, tall, Face::Digits);
        let px = if w > across { tall * across / w } else { tall };
        self.print.write(s, x - self.print.width(s, px, Face::Digits) * 0.5, y + (tall - px) * 0.5, px, Face::Digits, c, 1.0);
    }

    /// The lines a text needs to stay this narrow.
    pub fn broken(&self, text: &str, wide: f32) -> Vec<String> {
        let mut all = vec![String::new()];
        for w in text.split(' ') {
            let longer = format!("{} {w}", all[all.len() - 1]).trim().to_string();
            if !all[all.len() - 1].is_empty() && self.width(&longer, 1) > wide {
                all.push(w.into());
            } else {
                *all.last_mut().unwrap() = longer;
            }
        }
        all
    }
    /// Text on as many lines as it needs. Gives the height after it.
    pub fn lines(&self, text: &str, x: f32, mut y: f32, wide: f32, c: Rgb) -> f32 {
        for l in self.broken(text, wide) {
            self.write(&l, x, y, 1, c);
            y += self.px(12.5);
        }
        y
    }

    /// How the run went, printed on one sheet.
    pub fn over(&self, sim: &Sim, c: &Controls, best: u32, opened: &[String], age: f32) {
        let Some(r) = &sim.run else { return };
        let Phase::Over(end) = r.phase else { return };
        rect(0.0, 0.0, self.w, self.h, INK, 0.66 * (age * 3.0).min(1.0));
        let (title, why, cut, paper): (_, _, _, Rgb) = match end {
            End::Won => ("The King is dead", "You rang the bell and went home. The drums stopped behind you.", "won", [240, 200, 96]),
            End::Left => ("You went home", "With everything you carried. The King is still out there.", "won", [206, 196, 164]),
            End::Killed => ("You're dead", "It's Tuesday morning again.", "killed", [214, 128, 122]),
            End::Unmasked => ("They took your mask off", "Your neighbour knew it was you all along.", "unmasked", [150, 170, 184]),
        };
        let (wide, high) = (self.px(620.0).min(self.w * 0.94), self.px(400.0));
        let (x, y) = ((self.w - wide) * 0.5, (self.h - high) * 0.46 + (1.0 - age * 4.0).max(0.0).powi(2) * self.h);
        turned(self.w * 0.5, self.h * 0.5, -1.1, 1.0, || {
            self.print.surface("block", x + self.px(7.0), y + self.px(8.0), wide, high, self.px(8.0), INK, 0.6);
            self.print.surface("sheet", x, y, wide, high, self.px(45.0), paper, 1.0);
            let pad = self.px(26.0);
            self.fit(title, x + pad, y + self.px(18.0), wide - pad * 2.0, self.px(60.0), INK);
            let side = self.px(232.0);
            let top = y + self.px(88.0);
            self.print.picture(cut, x + pad, top, side, side, INK, None, 1.0);
            let left = x + pad + side + self.px(24.0);
            let across = x + wide - pad - left;
            let mut ty = self.lines(why, left, top, across, INK) + self.px(8.0);
            let time = format!("{}:{:02}", r.time as u32 / 60, r.time as u32 % 60);
            for (big, small) in [((r.fights + 1).to_string(), if r.fights == 0 { "room" } else { "rooms" }), (time, "minutes"), (r.kills.to_string(), "kills")] {
                self.write(&big, left, ty, 2, INK);
                self.write(small, left + self.width(&big, 2) + self.px(7.0), ty + self.px(8.0), 1, INK);
                ty += self.px(23.0);
            }
            ty += self.px(8.0);
            // What you had on, and then what you had learned.
            let mut seen: Vec<String> = r.masks.iter().filter_map(|m| Some(format!("{}, level {}", sim.data.masks.get(&m.id)?.name, m.level))).collect();
            seen.extend(r.parts.iter().filter_map(|p| Some(sim.data.parts.get(&r.weapon)?.get(p)?.name.clone())));
            let mut had = vec![];
            for card in &r.taken {
                if let Thing::Stat(s) = card.what
                    && !had.contains(&s)
                {
                    had.push(s);
                    let d = &sim.data.run.cards[&s];
                    let v = r.get(s);
                    seen.push(if d.whole { format!("{} +{v:.0}", d.name) } else { format!("{} +{:.0}%", d.name, v * 100.0) });
                }
            }
            // Two columns, as many as fit.
            for (i, s) in seen.iter().enumerate().take(12) {
                let (a, b) = (i % 2, i / 2);
                self.write(s, left + a as f32 * across * 0.52, ty + b as f32 * self.px(14.0), 1, INK);
            }
            if best > 0 {
                self.write(&format!("Your furthest so far is room {best}"), left, top + side - self.px(12.0), 1, INK);
            }
            let by = y + high - self.px(54.0);
            let go = format!("{}   one more go", c.name("jump"));
            let gw = self.width(&go, 2) + self.px(24.0);
            self.block(x + pad, by, gw, self.px(30.0), INK, 1.0);
            self.write(&go, x + pad + self.px(12.0), by + self.px(4.0), 2, paper);
            self.write(&format!("{}   everything else", c.name("menu")), x + pad + gw + self.px(18.0), by + self.px(9.0), 1, INK);
            if !opened.is_empty() {
                // Pasted over the lower edge, a moment later.
                let k = ((age - 0.7) * 7.0).clamp(0.0, 1.0);
                let t = format!("New: {}", opened.join(", "));
                let tall = self.px(27.0);
                let tw = self.print.width(&t, tall, Face::Title).min(wide - pad * 2.0);
                let (bx, by) = (x + wide - tw - self.px(34.0), y + high - self.px(12.0));
                turned(bx + tw * 0.5, by + tall * 0.5, 2.2, 1.0 + (1.0 - k) * 0.6, || {
                    self.print.surface("block", bx - self.px(14.0), by - self.px(4.0), tw + self.px(28.0), tall + self.px(10.0), self.px(6.0), BLOOD, k);
                    if k >= 1.0 {
                        self.fit(&t, bx, by, wide - pad * 2.0, tall, [246, 226, 180]);
                    }
                });
            }
        });
    }

    /// Explains something once, the first time it matters. The game waits.
    pub fn tip(&self, c: &Controls, what: &str, age: f32) {
        let (title, lines) = match what {
            "burn" => (
                "You can burn it",
                [
                    format!("{} {}: you pick up speed at once, and run half again as fast.", if c.burns == Burns::Hold { "Hold" } else { "Press" }, c.name("burn")),
                    match c.burns {
                        Burns::Burst => "Each press lasts a moment. Press it again and again, and it burns on. Your candle goes four times as fast.",
                        Burns::Toggle => "Press it again to stop. Your candle goes four times as fast, and it stops by itself in the red part.",
                        Burns::Once => "It lasts four seconds. Your candle goes four times as fast, and it stops by itself in the red part.",
                        Burns::Hold => "Your candle goes four times as fast while you do. It stops by itself in the red part.",
                    }
                    .into(),
                    "The fuller your candle, the faster you can get.".into(),
                ],
            ),
            _ => (
                "Your candle is going out",
                [
                    "Every kill feeds it. When it's this low, a kill feeds it twice as much.".into(),
                    "The more of them are around, the faster it burns.".into(),
                    "If it goes out, your neighbour comes for your mask.".into(),
                ],
            ),
        };
        rect(0.0, 0.0, self.w, self.h, INK, 0.6 * (age * 6.0).min(1.0));
        let paper: Rgb = [226, 176, 92];
        let (wide, high) = (self.px(560.0).min(self.w * 0.94), self.px(250.0));
        let (x, y) = ((self.w - wide) * 0.5, (self.h - high) * 0.48 - (1.0 - age * 5.0).max(0.0).powi(2) * self.h);
        turned(self.w * 0.5, self.h * 0.5, 0.9, 1.0, || {
            self.print.surface("block", x + self.px(7.0), y + self.px(8.0), wide, high, self.px(8.0), INK, 0.6);
            self.print.surface("sheet", x, y, wide, high, self.px(45.0), paper, 1.0);
            let (pad, side) = (self.px(26.0), self.px(190.0));
            self.print.picture("go", x + pad, y + (high - side) * 0.5, side, side, INK, None, 1.0);
            let left = x + pad + side + self.px(22.0);
            let across = x + wide - pad - left;
            self.fit(title, left, y + self.px(26.0), across, self.px(38.0), INK);
            let mut ty = y + self.px(74.0);
            for s in &lines {
                ty = self.lines(s, left, ty, across, INK) + self.px(6.0);
            }
            let go = format!("{}   go on", c.name("jump"));
            let gw = self.width(&go, 2) + self.px(24.0);
            let by = y + high - self.px(54.0);
            self.block(left, by, gw, self.px(30.0), INK, 1.0);
            self.write(&go, left + self.px(12.0), by + self.px(4.0), 2, paper);
        });
    }

    /// The bad thing you carry, small: a patch of red cloth with only its picture, sewn on. What it does is in the inventory.
    pub fn curse_tag(&self, c: Curse, x: f32, y: f32, size: f32) {
        let (side, a) = (self.px(34.0), 1.0);
        turned(x + side * 0.5, y + side * 0.5, -2.5, size, || {
            self.print.surface("block", x + self.px(1.5), y + self.px(2.5), side, side, self.px(5.0), INK, 0.6 * a);
            self.print.surface("block", x, y, side, side, self.px(5.0), CURSED, a);
            let (n, e, long) = (5, self.px(2.4), side - self.px(6.0));
            for i in 0..n {
                let (p, q) = (self.px(3.0) + long * (i as f32 + 0.2) / n as f32, self.px(3.0) + long * (i as f32 + 0.75) / n as f32);
                for (x0, y0, x1, y1) in [(p, e, q, e), (p, side - e, q, side - e), (e, p, e, q), (side - e, p, side - e, q)] {
                    stroke(x + x0, y + y0, x + x1, y + y1, self.px(1.1), [236, 150, 110], 0.8 * a);
                }
            }
            self.curse_picture(c, x + self.px(5.0), y + self.px(5.0), side - self.px(10.0), a);
        });
    }
    /// And large, with what it does. `k` is how much of it is there. With `flies` it goes from its place in the middle to
    /// the middle of its patch, from 0 to 1: the words are rolled up, and only the picture arrives.
    pub fn curse_ribbon(&self, c: Curse, under: &str, from: [f32; 2], to: [f32; 2], k: f32, flies: f32) {
        let (name, what) = c.words();
        let (big, small) = (self.px(30.0), self.px(15.5));
        let side = self.px(64.0);
        let text = self.print.width(name, big, Face::Title).max(self.print.width(what, small, Face::Text)).max(self.print.width(under, small, Face::Text));
        let (full, h) = (side + text + self.px(44.0), self.px(82.0));
        let soft = |q: f32| { let q = q.clamp(0.0, 1.0); q * q * (3.0 - 2.0 * q) };
        let (rolls, goes) = (soft(flies / 0.45), soft((flies - 0.12) / 0.88));
        let (w, words) = (full + (h - full) * rolls, k * (1.0 - flies * 4.5).max(0.0));
        // It is slapped on: too large first, then it sits.
        let size = (1.0 + (1.0 - k) * 0.5) * (1.0 + (self.px(34.0) / h - 1.0) * goes);
        // Up a little first, then down into the corner.
        let at = [from[0] + (to[0] - from[0]) * goes, from[1] + h * 0.5 + (to[1] - from[1] - h * 0.5) * goes * goes - self.px(26.0) * (goes * std::f32::consts::PI).sin()];
        turned(at[0], at[1], -1.6 - 0.9 * goes - 10.0 * (flies * std::f32::consts::PI).sin(), size, || {
            let (x, y) = (at[0] - w * 0.5, at[1] - h * 0.5);
            self.print.surface("block", x + self.px(3.0), y + self.px(5.0), w, h, self.px(9.0), INK, 0.6 * k);
            self.print.surface("block", x, y, w, h, self.px(9.0), CURSED, k);
            // A seam along both edges.
            for sy in [y + self.px(5.0), y + h - self.px(5.0)] {
                for i in 0..34 {
                    let at = |i: f32| x + self.px(9.0) + (w - self.px(18.0)) * i / 34.0;
                    crate::gfx::stroke(at(i as f32), sy, at(i as f32 + 0.5), sy, self.px(1.2), [236, 150, 110], 0.7 * k);
                }
            }
            self.curse_picture(c, x + self.px(12.0) - self.px(3.0) * rolls, y + (h - side) * 0.5, side, k);
            if words <= 0.0 {
                return;
            }
            let tx = x + side + self.px(26.0);
            self.print.write(name, tx, y + self.px(8.0), big, Face::Title, PAPER, words);
            self.print.write(what, tx, y + self.px(40.0), small, Face::Text, [255, 214, 170], words);
            self.print.write(under, tx, y + self.px(56.0), small, Face::Text, [226, 160, 134], words);
        });
    }
    /// What it takes from you, crossed out.
    fn curse_picture(&self, c: Curse, x: f32, y: f32, side: f32, a: f32) {
        let name = match c {
            Curse::ThinSkin => "health",
            Curse::DryMouth => "drink",
            Curse::Draught => "wax",
        };
        self.print.surface("block", x, y, side, side, side * 0.16, [236, 214, 176], a);
        self.print.picture(name, x + side * 0.02, y + side * 0.02, side * 0.96, side * 0.96, INK, None, a);
        let t = side * 0.09;
        for (x0, y0, x1, y1) in [(0.16, 0.84, 0.50, 0.52), (0.50, 0.52, 0.86, 0.14)] {
            crate::gfx::stroke(x + side * x0, y + side * y0, x + side * x1, y + side * y1, t, CURSED, 0.92 * a);
        }
    }

    /// Which second attack your weapon has now, in the corner, above the shells.
    fn second(&self, sim: &Sim, c: Option<&Controls>, y: f32) {
        let Some(name) = sim.second_title() else { return };
        let name = crate::tryout::title(&name);
        let px = self.px(15.0);
        let w = self.print.width(&name, px, Face::Title);
        let right = self.w - self.px(18.0);
        for (dx, dy, a) in [(1.0, 1.4, 0.85), (-1.0, 0.0, 0.5), (0.0, -1.0, 0.5)] {
            self.print.write(&name, right - w + self.px(dx), y + self.px(dy), px, Face::Title, INK, a);
        }
        self.print.write(&name, right - w, y, px, Face::Title, PAPER, 0.92);
        let x = right - w - self.px(8.0);
        if let Some(c) = c.filter(|c| c.on_pad) {
            let t = c.name("second");
            self.say(&t, x - self.width(&t, 1), y + self.px(1.0), 1, GOLD);
            return;
        }
        // A small mouse, with the button for it lit.
        let (mw, mh) = (self.px(11.0), self.px(15.0));
        let (mx, my) = (x - mw, y + self.px(1.0));
        let e = self.px(1.5);
        self.print.surface("block", mx - e, my - e, mw + e * 2.0, mh + e * 2.0, self.px(5.0), INK, 0.9);
        self.print.surface("block", mx, my, mw, mh, self.px(4.0), DIM, 1.0);
        self.print.surface("block", mx + mw * 0.54, my, mw * 0.46, mh * 0.45, self.px(2.0), GOLD, 1.0);
        rect(mx, my + mh * 0.45, mw, self.px(1.0), INK, 0.8);
    }

    pub fn ammo(&self, sim: &Sim, c: Option<&Controls>) {
        if !sim.run.as_ref().is_some_and(|r| r.waits() || matches!(r.phase, Phase::Over(_))) {
            let shells = sim.weapon().is_some_and(|w| w.magazine > 0);
            let y = self.h - self.px(if shells { 66.0 } else { 36.0 });
            self.second(sim, c, y);
            if let Some(w) = sim.on_your_back() {
                // What hangs on your back, and the key for it.
                let name = &sim.data.weapons[w].name;
                let (right, up) = (self.w - self.px(18.0) - self.width(name, 1), y - self.px(17.0));
                self.say(name, right, up, 1, DIM);
                if let Some(c) = c {
                    let key = c.name("swap");
                    self.say(&key, right - self.width(&key, 1) - self.px(7.0), up, 1, GOLD);
                }
            }
        }
        let Some(w) = sim.weapon().filter(|w| w.magazine > 0 && !sim.run.as_ref().is_some_and(|r| r.waits())) else { return };
        let (wide, high) = (self.px(9.0), self.px(24.0));
        for i in 0..w.magazine {
            let x = self.w - self.px(28.0) - i as f32 * self.px(13.0);
            let y = self.h - self.px(42.0);
            let full = i < sim.arms.loaded;
            let b = self.px(2.0);
            self.block(x - b, y - b, wide + b * 2.0, high + b * 2.0, INK, if full { 0.95 } else { 0.5 });
            if full {
                if w.attack.head > 0.0 {
                    // Lead in brass.
                    self.block(x + self.px(1.0), y, wide - self.px(2.0), high * 0.40, [196, 194, 206], 1.0);
                    self.block(x, y + high * 0.36, wide, high * 0.64, [222, 170, 80], 1.0);
                } else {
                    self.block(x, y, wide, high * 0.72, RED, 1.0);
                    self.block(x, y + high * 0.70, wide, high * 0.30, [222, 170, 80], 1.0);
                }
            }
        }
    }

    pub fn hints(&self, c: &Controls, alpha: f32) {
        if alpha <= 0.0 {
            return;
        }
        let lines = [
            format!("{} jump   {} slide, and slam in the air", c.name("jump"), c.name("slide")),
            "Press slide right as you land: the fall becomes speed. Press jump: it becomes height.".into(),
            format!("{} attack   {} second attack   {} burn your candle", c.name("attack"), c.name("second"), c.name("burn")),
            format!("{} table: put anything on you, take it off, change the second attack", c.name("bag")),
            if c.on_pad {
                format!("{} other weapon   {} time trial   {} adds 20 runners", c.name("swap"), c.name("restart"), c.name("crowd"))
            } else {
                "1 whip   2 shotgun   3 revolver   T time trial   G next place   B adds 20 runners   X removes them".into()
            },
            if c.on_pad { format!("{} menu", c.name("menu")) } else { "Esc menu   the key left of 1 is the console   Arrows switch effects while you play".into() },
        ];
        let y = self.h * 0.16;
        for (i, l) in lines.iter().enumerate() {
            self.say(l, self.px(16.0), y + i as f32 * self.px(16.0), 1, if i == 1 || i == 3 { GOLD } else { PAPER });
        }
    }

    /// The effect that the arrow keys change, on a slip of paper for a moment.
    pub fn effect(&self, feel: &Feel, i: usize, age: f32) {
        if age > 2.2 {
            return;
        }
        let e = &feel.list[i];
        let t = &e.options[e.pick].0;
        let w = self.width(&e.name, 1).max(self.width(t, 2)).max(self.px(12.0) * e.options.len() as f32) + self.px(44.0);
        let (x, y, h) = (self.w * 0.5 - w * 0.5, self.h * 0.27, self.px(66.0));
        turned(self.w * 0.5, y, -1.2, 1.0, || {
            self.print.surface("sheet", x, y, w, h, self.px(22.0), PAPER, 1.0);
            let mid = |s: &str, k: i32| self.w * 0.5 - self.width(s, k) * 0.5;
            self.write(&e.name, mid(&e.name, 1), y + self.px(8.0), 1, INK);
            self.write(t, mid(t, 2), y + self.px(23.0), 2, BLOOD);
            let n = e.options.len();
            for k in 0..n {
                let x = self.w * 0.5 + (k as f32 - (n - 1) as f32 * 0.5) * self.px(12.0);
                self.block(x - self.px(4.0), y + self.px(50.0), self.px(8.0), self.px(5.0), if k == e.pick { BLOOD } else { INK }, if k == e.pick { 1.0 } else { 0.35 });
            }
        });
    }

    /// A short message, `at` this height.
    pub fn toast(&self, s: &str, bad: bool, at: f32) {
        for (i, l) in s.lines().take(6).enumerate() {
            let y = self.h * at + i as f32 * self.px(21.0);
            let w = self.width(l, 1) + self.px(28.0);
            self.block((self.w - w) * 0.5, y - self.px(4.0), w, self.px(22.0), INK, 0.96);
            self.write(l, self.w * 0.5 - self.width(l, 1) * 0.5, y, 1, if bad { [255, 130, 105] } else { GOLD });
        }
    }
}

/// Seconds of play, as text for the report.
pub fn minutes(ticks: u64) -> String {
    format!("{:.0} minutes", ticks as f32 / HZ as f32 / 60.0)
}

/// How the two circles of Both Barrels look.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Twin {
    Open,
    Joined,
    Blades,
    Iron,
}

impl From<f32> for Twin {
    fn from(n: f32) -> Twin {
        [Twin::Open, Twin::Joined, Twin::Blades, Twin::Iron][(n.max(0.0) as usize).min(3)]
    }
}

/// The right one of the two circles as points and widths, in its own size and open towards the left. `gap` is how far
/// its middle is from the middle of both. It never reaches over that middle.
fn twin(style: Twin, gap: f32, gold: bool) -> Vec<(f32, f32, f32)> {
    // Half of the angle that is drawn, from the outside. Where the circles overlap it ends where they cross.
    let cut = if gap < 1.0 { (-gap).acos() } else { PI };
    let want = match style {
        Twin::Open => 2.27,
        Twin::Joined => PI,
        Twin::Blades => 2.55,
        Twin::Iron => 1.95,
    };
    let half = want.min(cut - if style == Twin::Joined { 0.0 } else { 0.10 });
    let bold = if gold { 1.4 } else { 1.0 };
    let n = 28;
    let mut line: Vec<(f32, f32, f32)> = (0..=n)
        .map(|i| {
            let k = i as f32 / n as f32 * 2.0 - 1.0;
            let q = k * half;
            let wide = match style {
                Twin::Open => 2.4,
                Twin::Joined => 2.2,
                Twin::Blades => 0.5 + 4.4 * (1.0 - k * k).powf(1.1),
                Twin::Iron => 1.6 + 1.8 * (1.0 - k * k),
            };
            (q.cos(), q.sin(), wide * bold)
        })
        .collect();
    if style == Twin::Iron && gap > 0.08 {
        // Both ends roll up, like the balconies.
        let curl = |up: f32| {
            // They get smaller as the circles close, and are gone when they are one.
            let small = (gap * 0.5).min(0.24);
            let (px, py) = (half.cos(), half.sin());
            let (mx, my) = (px * (1.0 - small), py * (1.0 - small));
            (1..=12).map(move |i| {
                let k = i as f32 / 12.0;
                let (q, r) = (half + k * 4.4, small * (1.0 - 0.45 * k));
                (mx + q.cos() * r, (my + q.sin() * r) * up, (1.6 + 1.3 * (k - 0.6).max(0.0)) * bold)
            })
        };
        let mut all: Vec<_> = curl(-1.0).collect();
        all.reverse();
        all.append(&mut line);
        all.extend(curl(1.0));
        return all;
    }
    line
}

/// A line that gets thicker and thinner, with round ends. `more` makes it wider all along, for what is under it.
fn brush(line: &[(f32, f32, f32)], more: f32, c: Rgb, a: f32) {
    let side = |i: usize| {
        let (p, q) = (line[i.saturating_sub(1)], line[(i + 1).min(line.len() - 1)]);
        let (dx, dy) = (q.0 - p.0, q.1 - p.1);
        let l = (dx * dx + dy * dy).sqrt().max(0.001);
        let h = (line[i].2 + more) * 0.5;
        ((line[i].0 - dy / l * h, line[i].1 + dx / l * h), (line[i].0 + dy / l * h, line[i].1 - dx / l * h))
    };
    for i in 1..line.len() {
        let ((p0, q0), (p1, q1)) = (side(i - 1), side(i));
        triangle([p0, q0, q1], c, a);
        triangle([p0, q1, p1], c, a);
    }
}

