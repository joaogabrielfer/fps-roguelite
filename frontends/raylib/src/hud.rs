//! Text and menus, always as sharp as the window, over the coarse picture.

use crate::controls::Controls;
use crate::feel::{Feel, Settings, Verdict};
use crate::gfx::{Rgb, rect, ring, stroke, text_width, write};
use crate::view::View;
use sim::data::Shape;
use sim::replay::Ghost;
use sim::weapon::{strength, targets_on_line};
use sim::world::Timed;
use sim::{DT, HZ, Sim};

const PAPER: Rgb = [240, 226, 190];
const INK: Rgb = [24, 12, 28];
const GOLD: Rgb = [242, 182, 50];
const RED: Rgb = [216, 80, 60];
const GREEN: Rgb = [150, 205, 120];
const DIM: Rgb = [170, 150, 168];

pub struct Hud {
    pub w: f32,
    pub h: f32,
    /// Size of one letter, in tens of pixels.
    pub u: i32,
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

impl Hud {
    pub fn new(w: i32, h: i32) -> Hud {
        Hud { w: w as f32, h: h as f32, u: (h as f32 / 540.0).round().max(1.0) as i32 }
    }
    fn size(&self, k: i32) -> i32 {
        self.u * 10 * k
    }
    fn px(&self, v: f32) -> f32 {
        v * self.u as f32
    }
    /// Text with a dark edge, readable over anything.
    fn say(&self, s: &str, x: f32, y: f32, k: i32, c: Rgb) {
        let d = self.u as f32 * k as f32;
        write(s, x + d, y + d, self.size(k), INK, 0.85);
        write(s, x, y, self.size(k), c, 1.0);
    }
    fn say_mid(&self, s: &str, x: f32, y: f32, k: i32, c: Rgb) {
        self.say(s, x - text_width(s, self.size(k)) * 0.5, y, k, c);
    }

    pub fn crosshair(&self, sim: &Sim, feel: &Feel, view: &View) {
        let (x, y) = (self.w * 0.5, self.h * 0.5);
        let u = self.u as f32;
        let mut c = PAPER;
        let mut wide = 0.0;
        if feel.get("crosshair", "reach") > 0.0
            && let Some(w) = sim.data.weapons.get(&sim.arms.weapon)
            && w.attack.shape == Shape::Line
        {
            let (eye, look) = (sim.player.eye(&sim.data.movement), sim.player.look());
            let reach = sim.solid.ray(eye, look, w.attack.range).0;
            if let Some(t) = targets_on_line(&sim.enemies, &sim.data, eye, look, reach, w.attack.thickness).last() {
                let sweet = strength(&w.attack, t.1).1;
                c = if sweet { GOLD } else { [235, 130, 110] };
                wide = if sweet { 1.0 } else { 0.0 };
            }
        }
        if feel.get("crosshair", "dot") > 0.0 {
            rect(x - 2.0 * u, y - 2.0 * u, 4.0 * u, 4.0 * u, INK, 0.7);
            rect(x - u, y - u, 2.0 * u, 2.0 * u, c, 1.0);
        }
        if wide > 0.0 {
            ring(x, y, 11.0 * u, 2.0 * u, GOLD, 0.95);
        }
        if feel.get("crosshair", "cross") > 0.0 {
            for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0f32)] {
                stroke(x + dx * 4.0 * u, y + dy * 4.0 * u, x + dx * 10.0 * u, y + dy * 10.0 * u, 2.0 * u, c, 1.0);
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

    /// Speed, height, timing and frame rate.
    pub fn overlay(&self, sim: &Sim, view: &View, ghost: Option<&Ghost>, meter: &Meter) {
        let u = self.u as f32;
        let (x, y) = (self.px(16.0), self.h - self.px(74.0));
        let v = sim.player.speed();
        let run = sim.data.movement.run.speed;
        let c = if v > run * 2.0 { GOLD } else if v > run + 0.3 { [250, 214, 150] } else { PAPER };
        self.say(&format!("{v:.0}"), x, y, 4, c);
        let tw = text_width(&format!("{v:.0}"), self.size(4));
        self.say("m/s", x + tw + 6.0 * u, y + 23.0 * u, 1, DIM);
        // The bar goes up to the soft cap, with a mark at running speed.
        let wide = self.px(150.0);
        let by = self.h - self.px(28.0);
        let cap = sim.data.movement.run.soft_cap;
        rect(x - u, by - u, wide + 2.0 * u, 7.0 * u, INK, 0.7);
        rect(x, by, wide * (v / cap).min(1.0), 5.0 * u, c, 1.0);
        rect(x + wide * run / cap, by - 2.0 * u, 2.0 * u, 9.0 * u, PAPER, 0.8);
        let below = {
            let m = &sim.data.movement;
            sim.solid.trace(sim.player.middle(m), -sim::Vec3::Y * 100.0, sim.player.half(m)).t * 100.0
        };
        self.say(&format!("height {below:.1}"), x + wide + 14.0 * u, by - 3.0 * u, 1, DIM);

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

        let (fps, slow) = meter.fps();
        let mut t = format!("{fps:.0} fps, slowest {slow:.0}");
        let n = sim.enemies.iter().filter(|e| e.crowd).count();
        if n > 0 {
            t = format!("{n} runners   rules {:.2} ms   {t}", meter.rules_ms);
        }
        let tw = text_width(&t, self.size(1));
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

    pub fn ammo(&self, sim: &Sim) {
        let Some(w) = sim.data.weapons.get(&sim.arms.weapon).filter(|w| w.magazine > 0) else { return };
        let u = self.u as f32;
        for i in 0..w.magazine {
            let x = self.w - self.px(20.0) - i as f32 * 9.0 * u;
            let full = i < sim.arms.loaded;
            rect(x - u, self.h - 35.0 * u, 7.0 * u, 18.0 * u, INK, 0.7);
            rect(x, self.h - 34.0 * u, 5.0 * u, 16.0 * u, if full { RED } else { INK }, if full { 1.0 } else { 0.4 });
        }
    }

    pub fn hints(&self, c: &Controls, alpha: f32) {
        if alpha <= 0.0 {
            return;
        }
        let lines = [
            format!("{} jump   {} slide, and slam in the air", c.name("jump"), c.name("slide")),
            "Press slide right as you land: the fall becomes speed. Press jump: it becomes height.".into(),
            format!("{} attack   {} second attack (whip: hold to catch, let go to throw)", c.name("attack"), c.name("second")),
            if c.on_pad {
                format!("{} other weapon   {} time trial   {} adds 20 runners", c.name("swap"), c.name("restart"), c.name("crowd"))
            } else {
                "1 whip   2 shotgun   T time trial   G next place   C adds 20 runners   X removes them".into()
            },
            format!("{} feel lab and settings. Arrows switch effects while you play", c.name("menu")),
        ];
        let y = self.h * 0.16;
        for (i, l) in lines.iter().enumerate() {
            self.say(l, self.px(16.0), y + i as f32 * self.px(16.0), 1, if i == 1 { GOLD } else { PAPER });
        }
    }

    /// The effect that the arrow keys change, shown for a moment.
    pub fn effect(&self, feel: &Feel, i: usize, age: f32) {
        if age > 2.2 {
            return;
        }
        let e = &feel.list[i];
        let y = self.h * 0.3;
        let t = &e.options[e.pick].0;
        let w = text_width(&e.name, self.size(1)).max(text_width(t, self.size(2))) + self.px(28.0);
        rect(self.w * 0.5 - w * 0.5, y - self.px(8.0), w, self.px(56.0), INK, 0.72);
        self.say_mid(&e.name, self.w * 0.5, y, 1, DIM);
        self.say_mid(t, self.w * 0.5, y + self.px(13.0), 2, GOLD);
        let n = e.options.len();
        for k in 0..n {
            let x = self.w * 0.5 + (k as f32 - (n - 1) as f32 * 0.5) * self.px(10.0);
            rect(x - self.px(3.0), y + self.px(38.0), self.px(6.0), self.px(3.0), if k == e.pick { GOLD } else { DIM }, 1.0);
        }
    }

    pub fn toast(&self, s: &str, bad: bool) {
        for (i, l) in s.lines().take(6).enumerate() {
            let y = self.h * 0.62 + i as f32 * self.px(15.0);
            let w = text_width(l, self.size(1)) + self.px(16.0);
            rect((self.w - w) * 0.5, y - self.px(3.0), w, self.px(15.0), INK, 0.88);
            self.say_mid(l, self.w * 0.5, y, 1, if bad { [255, 130, 105] } else { GOLD });
        }
    }
}

// ---------- the menu ----------

#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Feel,
    Settings,
    Controls,
}

pub struct Menu {
    pub open: bool,
    pub tab: Tab,
    pub row: usize,
    scroll: usize,
}

/// What the player did in the menu this frame.
#[derive(Default)]
pub struct Did {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub next_tab: bool,
    pub verdict: Option<Verdict>,
    pub mouse: (f32, f32),
    pub click: bool,
    pub mouse_moved: bool,
    pub wheel: f32,
}

#[derive(PartialEq)]
pub enum Ask {
    Nothing,
    Copy,
    Resume,
    Quit,
    Sound,
}

const SETTINGS: usize = 9;

impl Menu {
    pub fn new() -> Menu {
        Menu { open: false, tab: Tab::Feel, row: 0, scroll: 0 }
    }

    fn setting(&self, i: usize, set: &mut Settings, base_fov: f32, base_lines: i32, by: i32) -> (&'static str, String) {
        let step = |v: &mut f32, d: f32, lo: f32, hi: f32| {
            if by != 0 {
                *v = ((*v + d * by as f32) / d).round() * d;
                *v = v.clamp(lo, hi);
            }
        };
        let yes = |b: bool| if b { "on" } else { "off" }.to_string();
        let flip = |b: &mut bool| *b ^= by != 0;
        match i {
            0 => {
                step(&mut set.sensitivity, 0.05, 0.05, 8.0);
                ("Mouse speed", format!("{:.2}", set.sensitivity))
            }
            1 => {
                step(&mut set.stick, 0.05, 0.1, 4.0);
                ("Stick speed", format!("{:.2}", set.stick))
            }
            2 => {
                flip(&mut set.invert);
                ("Up looks down", yes(set.invert))
            }
            3 => {
                let mut f = if set.fov > 0.0 { set.fov } else { base_fov };
                let was = f;
                step(&mut f, 5.0, 70.0, 120.0);
                if f != was {
                    set.fov = f;
                }
                ("How wide you see", format!("{f:.0} degrees"))
            }
            4 => {
                let l = [180, 270, 360, 540, 720, 0];
                let now = if set.lines >= 0 { set.lines } else { base_lines };
                let at = l.iter().position(|x| *x == now).unwrap_or(3) as i32;
                if by != 0 {
                    set.lines = l[(at + by).rem_euclid(l.len() as i32) as usize];
                }
                let now = if set.lines >= 0 { set.lines } else { base_lines };
                ("Lines in the picture", if now == 0 { "as many as the window".into() } else { now.to_string() })
            }
            5 => {
                step(&mut set.volume, 0.05, 0.0, 1.0);
                ("Volume", format!("{:.0}%", set.volume * 100.0))
            }
            6 => {
                flip(&mut set.overlay);
                ("Speed, timing and frame rate", yes(set.overlay))
            }
            7 => {
                flip(&mut set.ghost);
                ("Show my best lap", yes(set.ghost))
            }
            _ => {
                flip(&mut set.vsync);
                ("Match the monitor", if set.vsync { "on" } else { "off, no frame limit" }.into())
            }
        }
    }

    /// Reads what was done and draws the result.
    #[allow(clippy::too_many_arguments)]
    pub fn run(&mut self, hud: &Hud, d: &Did, feel: &mut Feel, set: &mut Settings, c: &Controls, base_fov: f32, base_lines: i32) -> Ask {
        let px = |v: f32| hud.px(v);
        let mut ask = Ask::Nothing;
        let wide = px(450.0).min(hud.w);
        rect(0.0, 0.0, wide, hud.h, INK, 0.9);
        rect(wide, 0.0, px(2.0), hud.h, GOLD, 1.0);
        let inside = |x: f32, y: f32, w: f32, h: f32| {
            d.mouse.0 >= x && d.mouse.0 < x + w && d.mouse.1 >= y && d.mouse.1 < y + h
        };

        let mut x = px(16.0);
        for (t, name) in [(Tab::Feel, "Feel lab"), (Tab::Settings, "Settings"), (Tab::Controls, "Controls")] {
            let w = text_width(name, hud.size(2));
            if d.click && inside(x - px(4.0), px(8.0), w + px(8.0), px(28.0)) {
                (self.tab, self.row, self.scroll) = (t, 0, 0);
            }
            hud.say(name, x, px(12.0), 2, if self.tab == t { GOLD } else { DIM });
            x += w + px(22.0);
        }
        if d.next_tab {
            self.tab = match self.tab {
                Tab::Feel => Tab::Settings,
                Tab::Settings => Tab::Controls,
                Tab::Controls => Tab::Feel,
            };
            (self.row, self.scroll) = (0, 0);
        }

        let top = px(44.0);
        let line = px(15.0);
        let foot = hud.h - px(92.0);
        let rows = match self.tab {
            Tab::Feel => feel.list.len(),
            Tab::Settings => SETTINGS,
            Tab::Controls => 0,
        };
        let fit = (((foot - top) / line) as usize).max(3);
        if rows > 0 {
            if d.down {
                self.row = (self.row + 1) % rows
            }
            if d.up {
                self.row = (self.row + rows - 1) % rows
            }
            self.scroll = (self.scroll as f32 - d.wheel * 2.0).clamp(0.0, rows.saturating_sub(fit) as f32) as usize;
            if d.up || d.down {
                self.scroll = self.scroll.clamp((self.row + 1).saturating_sub(fit), self.row);
            }
            let (value_x, right) = (px(240.0), wide - px(14.0));
            for i in self.scroll..rows.min(self.scroll + fit) {
                let y = top + (i - self.scroll) as f32 * line;
                let over = inside(0.0, y, wide, line);
                if over && (d.mouse_moved || d.click) {
                    self.row = i;
                }
                let on = i == self.row;
                let mut by = if on { d.right as i32 - d.left as i32 } else { 0 };
                if d.click && over && d.mouse.0 > value_x - px(10.0) {
                    by = if d.mouse.0 < value_x + px(4.0) { -1 } else { 1 };
                }
                if by != 0 || (on && d.verdict.is_some()) {
                    ask = Ask::Sound;
                }
                if on {
                    rect(0.0, y - px(2.0), wide, line, GOLD, 0.16);
                }
                let (name, value, mark) = match self.tab {
                    Tab::Feel => {
                        if by != 0 {
                            feel.change(i, by);
                        }
                        let e = &mut feel.list[i];
                        if let Some(v) = d.verdict.filter(|_| on) {
                            e.verdict = if e.verdict == v { Verdict::None } else { v };
                        }
                        (e.name.clone(), e.options[e.pick].0.clone(), e.verdict)
                    }
                    _ => {
                        let (n, v) = self.setting(i, set, base_fov, base_lines, by);
                        (n.to_string(), v, Verdict::None)
                    }
                };
                hud.say(&name, px(16.0), y, 1, if on { PAPER } else { DIM });
                hud.say("<", value_x - px(8.0), y, 1, if on { GOLD } else { DIM });
                hud.say(&value, value_x + px(4.0), y, 1, if on { GOLD } else { PAPER });
                hud.say(">", value_x + px(10.0) + text_width(&value, hud.size(1)), y, 1, if on { GOLD } else { DIM });
                let (t, col) = match mark {
                    Verdict::Like => ("like", GREEN),
                    Verdict::Maybe => ("maybe", GOLD),
                    Verdict::No => ("no", RED),
                    Verdict::None => ("", DIM),
                };
                hud.say(t, right - text_width(t, hud.size(1)), y, 1, col);
            }
            if rows > fit {
                let h = foot - top;
                rect(wide - px(5.0), top, px(2.0), h, DIM, 0.3);
                rect(wide - px(5.0), top + h * self.scroll as f32 / rows as f32, px(2.0), h * fit as f32 / rows as f32, GOLD, 1.0);
            }
        } else {
            let rows = [
                ("jump", "Jump. Press it as you land to turn a fall into height"),
                ("slide", "Slide. In the air: slam"),
                ("attack", "Attack"),
                ("second", "Second attack"),
                ("reload", "Reload"),
                ("restart", "Time trial from the start"),
                ("place", "Go to the next place"),
                ("crowd", "Add 20 runners"),
                ("clear", "Remove them, and clean the floor"),
                ("overlay", "Speed and timing on or off"),
                ("full", "Full screen"),
                ("picture", "Save a picture"),
            ];
            for (i, (a, t)) in rows.iter().enumerate() {
                let y = top + i as f32 * line;
                hud.say(&c.name(a), px(16.0), y, 1, GOLD);
                hud.say(t, px(90.0), y, 1, PAPER);
            }
            let y = top + (rows.len() + 1) as f32 * line;
            for (i, t) in [
                "Buttons are in data/controls.toml.",
                "Movement is in data/movement.toml. Save it while",
                "the game runs and it changes at once.",
            ]
            .iter()
            .enumerate()
            {
                hud.say(t, px(16.0), y + i as f32 * line, 1, DIM);
            }
        }

        if self.tab == Tab::Feel {
            let e = &feel.list[self.row.min(feel.list.len() - 1)];
            // Long sentences go on two lines.
            let mut y = foot + px(6.0);
            let mut l = String::new();
            for w in e.about.split(' ') {
                if text_width(&format!("{l} {w}"), hud.size(1)) > wide - px(32.0) {
                    hud.say(&l, px(16.0), y, 1, PAPER);
                    y += px(13.0);
                    l.clear();
                }
                l = format!("{l} {w}").trim().to_string();
            }
            hud.say(&l, px(16.0), y, 1, PAPER);
            let k = if c.on_pad { "Mark it:  X like   Y maybe   B no" } else { "Mark it:  1 like   2 maybe   3 no" };
            hud.say(k, px(16.0), foot + px(36.0), 1, DIM);
        }

        let mut x = px(16.0);
        for (name, a) in [("Play", Ask::Resume), ("Copy report", Ask::Copy), ("Quit", Ask::Quit)] {
            let w = text_width(name, hud.size(2)) + px(16.0);
            let y = hud.h - px(36.0);
            let over = inside(x, y, w, px(26.0));
            rect(x, y, w, px(26.0), if over { GOLD } else { PAPER }, if over { 0.95 } else { 0.14 });
            let c = if over { INK } else { PAPER };
            write(name, x + px(8.0), y + px(4.0), hud.size(2), c, 1.0);
            if over && d.click {
                ask = a;
            }
            x += w + px(10.0);
        }
        ask
    }
}

/// Seconds of play, as text for the report.
pub fn minutes(ticks: u64) -> String {
    format!("{:.0} minutes", ticks as f32 / HZ as f32 / 60.0)
}
