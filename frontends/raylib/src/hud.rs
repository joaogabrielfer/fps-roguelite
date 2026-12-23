//! What is on the screen while you play, always as sharp as the window, over the coarse picture.

use crate::controls::Controls;
use crate::feel::Feel;
use crate::gfx::{Rgb, arc, rect, ring, stroke, triangle};
use crate::print::{Face, Print, turned};
use crate::view::{Aim, View};
use sim::data::DoorKind;
use sim::gifts::{Detail, Thing, at_stall};
use sim::replay::Ghost;
use sim::run::{End, Phase, Stop};
use sim::world::Timed;
use sim::{DT, HZ, Sim};

pub const PAPER: Rgb = [240, 226, 190];
pub const INK: Rgb = [27, 15, 21];
pub const GOLD: Rgb = [242, 182, 50];
pub const RED: Rgb = [216, 70, 52];
pub const GREEN: Rgb = [150, 205, 120];
pub const DIM: Rgb = [176, 160, 160];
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

/// What hangs in a way out, and where on the screen.
struct Sign {
    x: f32,
    y: f32,
    wide: f32,
    high: f32,
    side: f32,
    k: i32,
    line: f32,
    cut: &'static str,
    name: String,
    more: Vec<String>,
    bad: bool,
    i: usize,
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

/// Letter sizes on a screen 1080 pixels high. The first is for everything you read, the others are titles.
const SIZES: [f32; 5] = [27.0, 27.0, 44.0, 66.0, 96.0];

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
    fn size(&self, k: i32) -> f32 {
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

    /// A slate this high around the middle, with everything there is to know in columns: what it is above, how much
    /// below, and an arrow when it changes. Gold is better, red is worse.
    pub fn slate(&self, all: &[Detail], mid: f32, y: f32, high: f32, most: f32) {
        struct Column {
            head: String,
            lines: Vec<String>,
            /// From what to what.
            change: Option<(String, String)>,
            color: Rgb,
            wide: f32,
        }
        let k = high / self.px(78.0);
        let (small, words, large) = (self.px(12.0) * k, self.px(14.5) * k, self.px(21.0) * k);
        let gap = self.px(17.0) * k;
        let arrow = self.px(20.0) * k;
        let mut columns: Vec<Column> = vec![];
        for d in all {
            let color = match d.good {
                Some(true) => GOLD,
                Some(false) => [240, 108, 84],
                None => [244, 238, 220],
            };
            let head = d.head.trim_end_matches([':', ',']).to_string();
            let change = d.text.split_once(" to ").filter(|(a, b)| [a, b].iter().all(|t| t.chars().next().is_some_and(|c| c.is_ascii_digit()))).map(|(a, b)| (a.to_string(), b.to_string()));
            let (mut lines, mut wide): (Vec<String>, f32) = (vec![], self.print.width(&head, small, Face::Text));
            if let Some((a, b)) = &change {
                wide = wide.max(self.print.width(a, words, Face::Text) + arrow + self.print.width(b, large, Face::Digits));
            } else {
                // Two lines, about as wide as each other.
                if d.text.starts_with('+') && !d.text.contains(' ') {
                    wide = wide.max(self.print.width(&d.text, large, Face::Digits));
                    columns.push(Column { head, lines: vec![d.text.clone()], change: None, color, wide });
                    continue;
                }
                let whole = self.print.width(&d.text, words, Face::Text);
                let fit = if whole < self.px(150.0) * k { whole + 1.0 } else { (whole * 0.56).max(self.px(150.0) * k) };
                for w in d.text.split(' ') {
                    match lines.last_mut() {
                        Some(l) if lines_fit(self, l, w, words, fit) => *l = format!("{l} {w}"),
                        _ => lines.push(w.to_string()),
                    }
                }
                wide = lines.iter().map(|l| self.print.width(l, words, Face::Text)).fold(wide, f32::max);
            }
            columns.push(Column { head, lines, change, color, wide });
        }
        // Everything there is room for.
        let edge = self.px(26.0) * k;
        let long = |c: &[Column]| c.iter().map(|c| c.wide + gap * 2.0).sum::<f32>() + edge * 2.0;
        while columns.len() > 1 && long(&columns) > most {
            columns.pop();
        }
        let long = long(&columns);
        let (sw, x0) = (long.max(self.px(250.0) * k), mid - long * 0.5);
        self.board("real/slate", mid - sw * 0.5, y, sw, high);
        let mut x = x0 + edge;
        let n = columns.len();
        for (i, c) in columns.iter().enumerate() {
            let m = x + gap + c.wide * 0.5;
            let at = |s: &str, px: f32, f: Face| m - self.print.width(s, px, f) * 0.5;
            self.print.write(&c.head, at(&c.head, small, Face::Text), y + high * 0.205, small, Face::Text, [168, 176, 170], 1.0);
            let row = y + high * 0.585;
            if let Some((a, b)) = &c.change {
                let (wa, wb) = (self.print.width(a, words, Face::Text), self.print.width(b, large, Face::Digits));
                let from = m - (wa + arrow + wb) * 0.5;
                self.print.write(a, from, row - words * 0.5, words, Face::Text, [168, 176, 170], 1.0);
                let (ax, s) = (from + wa + arrow * 0.5, high * 0.065);
                triangle([(ax - s, row - s * 1.1), (ax - s, row + s * 1.1), (ax + s, row)], c.color, 1.0);
                self.print.write(b, from + wa + arrow, row - large * 0.52, large, Face::Digits, c.color, 1.0);
            } else if c.lines.len() == 1 && c.lines[0].starts_with('+') {
                self.print.write(&c.lines[0], at(&c.lines[0], large, Face::Digits), row - large * 0.52, large, Face::Digits, c.color, 1.0);
            } else {
                for (j, l) in c.lines.iter().take(2).enumerate() {
                    let y = row + (j as f32 - (c.lines.len().min(2) - 1) as f32 * 0.5) * words * 0.98;
                    self.print.write(l, at(l, words, Face::Text), y - words * 0.52, words, Face::Text, c.color, 1.0);
                }
            }
            x += c.wide + gap * 2.0;
            if i + 1 < n {
                // Drawn with the side of the chalk.
                for j in 0..5 {
                    let h = high * 0.115;
                    stroke(x + (j % 2) as f32 * self.px(0.4), y + high * 0.22 + j as f32 * h, x, y + high * 0.22 + (j as f32 + 0.8) * h, self.px(1.1), [196, 202, 196], 0.30);
                }
            }
        }
    }
    /// A framed board of any width: its ends stay as they are, only the middle gets longer.
    fn board(&self, name: &str, x: f32, y: f32, w: f32, h: f32) {
        for (d, c, a) in [(self.px(4.0), INK, 0.6), (0.0, [255; 3], 1.0)] {
            self.print.strip(name, x + d * 0.6, y + d, w, h, 0.075, c, a);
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

    /// What is behind each way out, on a sign that hangs in it.
    fn signs(&self, sim: &Sim, view: &View) {
        let Some(r) = sim.run.as_ref().filter(|r| r.phase == Phase::Clear && !r.waits()) else { return };
        let mut out: Vec<Sign> = vec![];
        for (at, i) in view.ways_out(sim) {
            let kind = r.doors.get(i).copied().unwrap_or(DoorKind::Onward);
            let d = &sim.data.run;
            let (cut, name, more, bad) = match kind {
                DoorKind::Onward => continue,
                DoorKind::Part => ("door_part", "A weapon part".to_string(), String::new(), false),
                DoorKind::Mask => ("door_mask", "A mask".into(), String::new(), false),
                DoorKind::Vault => ("door_vault", format!("{} teeth", d.teeth.vault), String::new(), false),
                DoorKind::Workbench => ("door_workbench", "Workbench".into(), "swap a part from your sack".into(), false),
                DoorKind::Double => ("door_double", "A part and a mask".into(), "the next room is fuller".into(), true),
                DoorKind::Cursed => ("door_cursed", "A Royal card".into(), format!("{} for the rest of {}", r.offered_curse.words().1, d.act[r.place().act].name), true),
            };
            let Some((sx, sy, far)) = view.on_screen(at + sim::Vec3::Y * 2.9) else { continue };
            if sx.abs() > 1.15 || sy.abs() > 1.3 {
                continue;
            }
            // As large as a real one, but never too small to read from the other end of the street.
            let side = (self.h * 0.5 / view.half_view.max(0.1) / far * 1.5).clamp(self.px(44.0), self.px(104.0));
            let pad = self.px(7.0);
            let k = if side > self.px(70.0) { 2 } else { 1 };
            let line = self.px(if k == 2 { 21.0 } else { 14.0 });
            let more = self.split(&more, self.px(150.0));
            let wide = more.iter().map(|l| self.width(l, 1)).fold(self.width(&name, k).max(side), f32::max) + pad * 2.0;
            let high = side + line + more.len() as f32 * self.px(12.5) + pad * 2.0;
            let (x, y) = (self.w * 0.5 * (1.0 + sx) - wide * 0.5, (self.h * 0.5 * (1.0 - sy) - high * 0.5).max(self.px(28.0)));
            out.push(Sign { x, y, wide, high, side, k, line, cut, name, more, bad, i });
        }
        // Two ways out next to each other: the signs move apart, so you can read both.
        out.sort_by(|a, b| a.x.total_cmp(&b.x));
        for i in 1..out.len() {
            let over = out[i - 1].x + out[i - 1].wide + self.px(6.0) - out[i].x;
            if over > 0.0 && (out[i].y - out[i - 1].y).abs() < out[i].high {
                out[i - 1].x -= over * 0.5;
                out[i].x += over * 0.5;
            }
        }
        for Sign { x, y, wide, high, side, k, line, cut, name, more, bad, i } in out {
            let pad = self.px(7.0);
            let paper: Rgb = if bad { [214, 128, 112] } else { [236, 214, 160] };
            turned(x + wide * 0.5, y, [-1.3, 1.1, -0.7][i % 3], 1.0, || {
                self.print.surface("block", x + self.px(3.0), y + self.px(4.0), wide, high, self.px(5.0), INK, 0.6);
                self.print.surface("sheet", x, y, wide, high, self.px(20.0), paper, 1.0);
                self.print.picture(cut, x + (wide - side) * 0.5, y + pad * 0.6, side, side, INK, None, 1.0);
                let mid = |s: &str, k: i32| x + (wide - self.width(s, k)) * 0.5;
                let mut ty = y + side + pad * 0.6;
                self.write(&name, mid(&name, k), ty, k, INK);
                ty += line;
                for l in &more {
                    self.write(l, mid(l, 1), ty, 1, if bad { [92, 16, 20] } else { INK });
                    ty += self.px(12.5);
                }
            });
        }
    }

    fn split(&self, text: &str, wide: f32) -> Vec<String> {
        let mut out: Vec<String> = vec![];
        for w in text.split(' ').filter(|w| !w.is_empty()) {
            match out.last_mut() {
                Some(l) if self.width(&format!("{l} {w}"), 1) <= wide => *l = format!("{l} {w}"),
                _ => out.push(w.into()),
            }
        }
        out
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
            if w.attack.pellets > 1 {
                self.cloud(sim, view, &w.attack, w.magazine, w.reload, c);
            } else if let (Some(from), Some(a)) = (w.attack.sweet_from, aim) {
                self.distance(&w.attack, from, &a);
            }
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
        let (x, y) = (self.px(16.0), self.h - self.px(74.0));
        let v = sim.player.speed();
        let run = sim.data.movement.run.speed;
        let c = if v > run * 2.0 { GOLD } else if v > run + 0.3 { [250, 214, 150] } else { PAPER };
        self.say(&format!("{v:.0}"), x, y, 4, c);
        let tw = self.width(&format!("{v:.0}"), 4);
        self.say("m/s", x + tw + self.px(5.0), y + self.px(25.0), 1, DIM);
        // The bar goes up to the soft cap, with a mark at running speed.
        let wide = self.px(150.0);
        let by = self.h - self.px(28.0);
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
        self.signs(sim, view);
        let keys = c;
        let u = self.u as f32;
        let (x, y) = (self.px(18.0), self.h - self.px(40.0));
        let long = self.px(170.0);
        let part = r.health / r.most_health;
        let c = if part < 0.35 { RED } else { PAPER };
        self.bar(x, y, long, self.px(12.0), part, c);
        if r.shield > 0.0 {
            self.block(x, y, long * (r.shield / r.most_health).min(1.0), self.px(4.0), [120, 190, 225], 1.0);
        }
        self.say(&format!("{:.0}", r.health.ceil()), x + long + self.px(9.0), y - self.px(6.0), 2, c);
        if r.teeth > 0 {
            let t = format!("{:.0}", r.health.ceil());
            self.teeth(x + long + self.px(44.0) + self.width(&t, 2), y + self.px(5.0), r.teeth, true);
        }
        self.belt(sim, view, x, y - self.px(12.0));
        if let Some(curse) = r.curse {
            let up = if r.masks.is_empty() { 26.0 } else { 66.0 };
            self.say(&format!("{}: {}", curse.words().0, curse.words().1), x, y - self.px(up), 1, RED);
        }
        // Kills to the next level-up.
        self.bar(x, y + self.px(18.0), long, self.px(4.0), r.got as f32 / r.need.max(1) as f32, GOLD);

        let mid = self.w * 0.5;
        let left = sim.enemies.iter().filter(|e| e.alive()).count() + r.coming();
        let place = r.place();
        let act = &sim.data.run.act[place.act].name;
        let mut t = if place.kind == Stop::Calm { String::new() } else { format!("{act}   room {} of {}", r.fights + 1, rooms(r)) };
        if r.phase == Phase::Fight && left <= 5 && left > 0 && r.wave_is_last(sim) {
            t += &format!("   {left} left");
        }
        if !r.waits() {
            self.say_mid(&t, mid, self.px(12.0), 1, DIM);
        }
        if view.arrived < 2.4 && !r.waits() {
            self.say_mid(&sim.map_def().name, mid, self.h * 0.22, 4, PAPER);
            if r.plan.get((r.room as usize).wrapping_sub(1)).is_none_or(|p| p.act != place.act) {
                self.say_mid(act, mid, self.h * 0.22 - self.px(25.0), 2, GOLD);
            }
        }
        if let Some(c) = keys.filter(|_| at_stall(sim)) {
            self.say_mid(&format!("{}   see what's for sale", c.name("talk")), mid, self.h * 0.66, 2, GOLD);
        }
        if r.phase == Phase::Clear && place.kind != Stop::Calm && view.arrived > 1.0 {
            self.say_mid("The way out is open", mid, self.h * 0.11, 2, GOLD);
        } else if r.neighbour.is_some() {
            if view.pulled < 3.0 {
                self.say_mid("They pulled at your mask", mid, self.h * 0.24, 2, RED);
            } else if view.opened < 4.0 {
                self.say_mid("Somebody knows who you are", mid, self.h * 0.24, 2, RED);
            }
            self.say_mid("Kill to feed the candle, or finish the room", mid, self.h * 0.24 + self.px(27.0), 1, PAPER);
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

    /// Text on as many lines as it needs. Gives the height after it.
    pub fn lines(&self, text: &str, x: f32, mut y: f32, wide: f32, c: Rgb) -> f32 {
        let mut l = String::new();
        for w in text.split(' ') {
            if !l.is_empty() && self.width(&format!("{l} {w}"), 1) > wide {
                self.write(&l, x, y, 1, c);
                y += self.px(12.5);
                l.clear();
            }
            l = format!("{l} {w}").trim().to_string();
        }
        self.write(&l, x, y, 1, c);
        y + self.px(12.5)
    }

    /// How the run went, printed on one sheet.
    pub fn over(&self, sim: &Sim, c: &Controls, best: u32, age: f32) {
        let Some(r) = &sim.run else { return };
        let Phase::Over(end) = r.phase else { return };
        rect(0.0, 0.0, self.w, self.h, INK, 0.66 * (age * 3.0).min(1.0));
        let (title, why, cut, paper): (_, _, _, Rgb) = match end {
            End::Won => ("Every room is quiet", "That was all of them. The rest of the town isn't built yet.", "won", [240, 200, 96]),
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
            for (big, small) in [(format!("{} of {}", (r.fights + 1).min(rooms(r)), rooms(r)), "rooms"), (time, "minutes"), (r.kills.to_string(), "kills")] {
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
        });
    }

    /// Explains something once, the first time it matters. The game waits.
    pub fn tip(&self, c: &Controls, age: f32) {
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
            self.fit("Your candle is going out", left, y + self.px(26.0), across, self.px(38.0), INK);
            let mut ty = y + self.px(74.0);
            for s in [
                "Every kill feeds it. When it's this low, a kill feeds it twice as much.",
                "The more of them are around, the faster it burns.",
                "If it goes out, your neighbour comes for your mask.",
            ] {
                ty = self.lines(s, left, ty, across, INK) + self.px(6.0);
            }
            let go = format!("{}   go on", c.name("jump"));
            let gw = self.width(&go, 2) + self.px(24.0);
            let by = y + high - self.px(54.0);
            self.block(left, by, gw, self.px(30.0), INK, 1.0);
            self.write(&go, left + self.px(12.0), by + self.px(4.0), 2, paper);
        });
    }

    /// Shells, standing in a row.
    pub fn ammo(&self, sim: &Sim) {
        let Some(w) = sim.weapon().filter(|w| w.magazine > 0 && !sim.run.as_ref().is_some_and(|r| r.waits())) else { return };
        let (wide, high) = (self.px(9.0), self.px(24.0));
        for i in 0..w.magazine {
            let x = self.w - self.px(28.0) - i as f32 * self.px(13.0);
            let y = self.h - self.px(42.0);
            let full = i < sim.arms.loaded;
            let b = self.px(2.0);
            self.block(x - b, y - b, wide + b * 2.0, high + b * 2.0, INK, if full { 0.95 } else { 0.5 });
            if full {
                self.block(x, y, wide, high * 0.72, RED, 1.0);
                self.block(x, y + high * 0.70, wide, high * 0.30, [222, 170, 80], 1.0);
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
            format!("{} attack   {} second attack (whip: hold to catch, swing them, let go)   {} other second attacks", c.name("attack"), c.name("second"), c.name("try")),
            if c.on_pad {
                format!("{} other weapon   {} time trial   {} adds 20 runners", c.name("swap"), c.name("restart"), c.name("crowd"))
            } else {
                "1 whip   2 shotgun   T time trial   G next place   C adds 20 runners   X removes them".into()
            },
            format!("{} menu. Arrows switch effects while you play", c.name("menu")),
        ];
        let y = self.h * 0.16;
        for (i, l) in lines.iter().enumerate() {
            self.say(l, self.px(16.0), y + i as f32 * self.px(16.0), 1, if i == 1 { GOLD } else { PAPER });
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

/// How many rooms with a fight a run has.
pub fn rooms(r: &sim::run::Run) -> u32 {
    r.plan.iter().filter(|p| p.kind != Stop::Calm).count() as u32
}

/// Seconds of play, as text for the report.
pub fn minutes(ticks: u64) -> String {
    format!("{:.0} minutes", ticks as f32 / HZ as f32 / 60.0)
}

fn lines_fit(hud: &Hud, line: &str, word: &str, px: f32, wide: f32) -> bool {
    hud.print.width(&format!("{line} {word}"), px, Face::Text) <= wide
}
