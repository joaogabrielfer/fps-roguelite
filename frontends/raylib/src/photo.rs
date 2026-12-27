//! Photo mode. The game waits, and you fly a camera through the last minute of it: back, forward, slowly,
//! with the camera on a path if you like. The rules always do the same with the same buttons, so the past is
//! played again and never stored.

use crate::controls::Controls;
use crate::feel::Feel;
use crate::film::Film;
use crate::gfx::{Rgb, rect};
use crate::hud::{Hud, INK, PAPER};
use crate::sound::Sounds;
use crate::view::{Lens, View};
use sim::{Command, DT, Input, Sim, angle_diff, look_dir};
use glam::Vec3;
use std::collections::VecDeque;
use std::f32::consts::TAU;

/// How far back you can go, and how often everything is saved, in ticks.
const LONG: u64 = 60 * 120;
const EVERY: u64 = 60;

struct Save {
    at: u64,
    sim: Sim,
    spilled: u64,
    /// The clock that the poses of people follow.
    time: f32,
}

/// What you did in the last minute, and how everything was every half second.
#[derive(Default)]
pub struct Past {
    saves: VecDeque<Save>,
    inputs: VecDeque<(Input, Vec<Command>)>,
    /// The tick of the first input.
    first: u64,
}

impl Past {
    /// Call before every tick.
    pub fn note(&mut self, sim: &Sim, view: &View, input: &Input, cmds: &[Command]) {
        let now = self.now();
        if self.saves.is_empty() || now % EVERY == 0 {
            self.saves.push_back(Save { at: now, sim: sim.clone(), spilled: view.spilled, time: view.time });
        }
        self.inputs.push_back((*input, cmds.to_vec()));
        while self.saves.len() > 1 && self.saves[1].at + LONG <= now {
            self.saves.pop_front();
            while self.first < self.saves[0].at {
                self.inputs.pop_front();
                self.first += 1;
            }
        }
    }
    pub fn forget(&mut self) {
        *self = Past::default();
    }
    fn now(&self) -> u64 {
        self.first + self.inputs.len() as u64
    }
    fn input(&self, tick: u64) -> Option<&(Input, Vec<Command>)> {
        self.inputs.get(tick.checked_sub(self.first)? as usize)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum From {
    Free,
    With,
    Eyes,
}

/// One point on the camera's path: where it is, and which moment you see from there.
#[derive(Clone, Copy)]
struct Point {
    when: f64,
    at: Vec3,
    /// Where you were, so the path can also go with you.
    me: Vec3,
    yaw: f32,
    pitch: f32,
    tilt: f32,
    fov: f32,
}

const SPEEDS: [(f32, &str); 5] = [(1.0, "full speed"), (0.5, "half speed"), (0.25, "a quarter"), (0.1, "a tenth"), (0.04, "nearly still")];
const FOG: [(f32, &str); 4] = [(0.6, "closer"), (1.0, "as it is"), (2.0, "further"), (12.0, "none")];
const SCREEN: [&str; 3] = ["nothing", "damage numbers", "everything"];
const ROWS: usize = 10;

pub struct Photo {
    pub on: bool,
    pub sim: Option<Sim>,
    /// How many ticks `sim` has done, and the moment you see, which is between two of them.
    done: u64,
    when: f64,
    from: From,
    /// Where the camera is. When it goes with you, how far from you.
    at: Vec3,
    vel: Vec3,
    yaw: f32,
    pitch: f32,
    tilt: f32,
    fov: f32,
    speed: usize,
    light: f32,
    fog: usize,
    you: bool,
    pub screen: usize,
    points: Vec<Point>,
    pub playing: bool,
    /// Filming what is played.
    pub film: Option<Film>,
    pub filming: bool,
    /// Seconds along the path.
    along: f32,
    row: usize,
    held: f32,
    /// Nothing written on the screen until you touch something.
    bare: bool,
    /// You asked for nothing on the screen.
    hidden: bool,
    /// Seconds since the last picture.
    flash: f32,
    /// The clock and the blood of the real game, for when you go back to it.
    kept: (f32, u64),
}

/// What the frame has to do with the picture.
pub struct Shown {
    pub lens: Option<Lens>,
    pub look: (f32, f32),
    pub k: f32,
    pub save: bool,
}

impl Photo {
    pub fn new() -> Photo {
        Photo {
            on: false,
            sim: None,
            done: 0,
            when: 0.0,
            from: From::Free,
            at: Vec3::ZERO,
            vel: Vec3::ZERO,
            yaw: 0.0,
            pitch: 0.0,
            tilt: 0.0,
            fov: 90.0,
            speed: 0,
            light: 1.0,
            fog: 1,
            you: true,
            screen: 0,
            points: vec![],
            playing: false,
            film: None,
            filming: false,
            along: 0.0,
            row: 0,
            held: 0.0,
            bare: false,
            hidden: false,
            flash: 9.0,
            kept: (0.0, 0),
        }
    }

    pub fn enter(&mut self, sim: &Sim, past: &Past, view: &mut View, look: (f32, f32), fov: f32) {
        let (light, fog, screen) = (self.light, self.fog, self.screen);
        *self = Photo { on: true, light, fog, screen, fov, kept: (view.time, view.spilled), ..Photo::new() };
        view.stop_outside();
        self.sim = Some(sim.clone());
        self.done = past.now();
        self.when = self.done as f64;
        // Behind your shoulder, but not inside a wall.
        (self.yaw, self.pitch) = (look.0, look.1.clamp(-0.7, 0.4) - 0.12);
        let eye = sim.player.pos + Vec3::Y * 1.75;
        let side = Vec3::new(look.0.cos(), 0.0, -look.0.sin());
        let back = side * 0.9 - look_dir(self.yaw, self.pitch) * 3.6;
        let free = sim.solid.ray(eye, back.normalize(), back.length()).0;
        self.at = eye + back.normalize() * (free - 0.3).max(0.2);
    }

    /// One line about what goes wrong or right with the film, if anything did.
    pub fn roll(&mut self, folder: &std::path::Path, snd: &mut Sounds) -> Option<(String, bool)> {
        if self.filming {
            let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
            match Film::start(folder, stamp) {
                Ok(f) => (self.film, snd.film, snd.at) = (Some(f), Some(vec![]), 0.0),
                Err(e) => {
                    (self.playing, self.bare) = (false, false);
                    return Some((e, true));
                }
            }
        }
        let film = self.film.as_mut()?;
        let bad = film.frame().err();
        snd.at = film.frames as f32 / crate::film::RATE;
        if bad.is_none() && self.playing {
            return None;
        }
        self.playing = false;
        self.bare = false;
        let sound = snd.end_film();
        let done = self.film.take()?.end(&sound, crate::sound::RATE);
        Some(match (bad, done) {
            (None, Ok(name)) => (format!("Saved save/{name}"), false),
            (Some(e), _) | (_, Err(e)) => (e, true),
        })
    }

    /// Puts everything back as it was.
    pub fn leave(&mut self, sim: &Sim, view: &mut View, feel: &Feel, look: (f32, f32)) {
        self.on = false;
        self.sim = None;
        view.before_tick(sim);
        view.jump(sim, feel, look, self.kept.1, self.kept.0);
    }

    /// Shows the world at this moment. Near ones are played, with their sounds. Far ones are jumped to.
    fn go(&mut self, when: f64, past: &Past, view: &mut View, feel: &Feel, snd: &mut Sounds, dt: f32) {
        let Some(first) = past.saves.front().map(|s| s.at) else { return };
        let when = when.clamp(first as f64 + 1.0, past.now().max(first + 1) as f64);
        let want = when.ceil() as u64;
        let look = |t: u64| past.input(t.saturating_sub(1)).map_or((0.0, 0.0), |(i, _)| (i.yaw, i.pitch));
        if want < self.done || want > self.done + 30 {
            let Some(s) = past.saves.iter().rev().find(|s| s.at < want) else { return };
            let mut sim = s.sim.clone();
            for t in s.at..want {
                let Some((i, c)) = past.input(t) else { return };
                if t + 1 == want {
                    view.before_tick(&sim);
                }
                sim.step(i, c);
            }
            let time = s.time + (want - s.at) as f32 * DT;
            view.jump(&sim, feel, look(want), s.spilled, time);
            self.sim = Some(sim);
        } else if let Some(sim) = &mut self.sim {
            for t in self.done..want {
                let Some((i, c)) = past.input(t) else { break };
                view.before_tick(sim);
                sim.step(i, c);
                view.after_tick(sim, feel, snd);
            }
            view.freeze = 0.0;
            let l = look(want);
            view.animate(sim, feel, l.0, l.1, 0.0, dt);
            view.steps(feel, snd);
        }
        (self.done, self.when) = (want, when);
    }

    /// The camera and the moment, this many seconds along the path. None after its end.
    fn path(&self, t: f32) -> Option<Point> {
        let p = &self.points;
        let mut left = t;
        for i in 0..p.len().saturating_sub(1) {
            let long = self.long(i);
            if left <= long {
                let u = left / long;
                let get = |n: isize| p[(i as isize + n).clamp(0, p.len() as isize - 1) as usize];
                let (a, b, c, d) = (get(-1), get(0), get(1), get(2));
                // Through every point, without corners.
                let curve = |a: f32, b: f32, c: f32, d: f32| {
                    0.5 * (2.0 * b + (c - a) * u + (2.0 * a - 5.0 * b + 4.0 * c - d) * u * u + (3.0 * b - a - 3.0 * c + d) * u * u * u)
                };
                let turn = |f: fn(&Point) -> f32| {
                    let b1 = f(&b);
                    let near = |x: f32, y: f32| y + angle_diff(x, y);
                    let c1 = near(f(&c), b1);
                    curve(near(f(&a), b1), b1, c1, near(f(&d), c1))
                };
                let of = |p: &Point| if self.from == From::With { p.at - p.me } else { p.at };
                let (pa, pb, pc, pd) = (of(&a), of(&b), of(&c), of(&d));
                return Some(Point {
                    when: b.when + (c.when - b.when) * u as f64,
                    at: Vec3::new(curve(pa.x, pb.x, pc.x, pd.x), curve(pa.y, pb.y, pc.y, pd.y), curve(pa.z, pb.z, pc.z, pd.z)),
                    me: Vec3::ZERO,
                    yaw: turn(|p| p.yaw),
                    pitch: curve(a.pitch, b.pitch, c.pitch, d.pitch).clamp(-1.5, 1.5),
                    tilt: curve(a.tilt, b.tilt, c.tilt, d.tilt),
                    fov: curve(a.fov, b.fov, c.fov, d.fov).clamp(8.0, 140.0),
                });
            }
            left -= long;
        }
        None
    }
    /// How long the path takes from this point to the next. In one moment that stands still it takes its time.
    fn long(&self, i: usize) -> f32 {
        let world = ((self.points[i + 1].when - self.points[i].when).abs() as f32) * DT;
        if world < 0.05 { 2.5 } else { world / SPEEDS[self.speed].0 }
    }

    /// One frame: what you pressed, and where that puts everything.
    #[allow(clippy::too_many_arguments)]
    pub fn frame(&mut self, c: &Controls, mouse: (f32, f32), wheel: f32, scale: (f32, f32, f32), past: &Past, view: &mut View, feel: &Feel, snd: &mut Sounds, dt: f32) -> Shown {
        self.flash += dt;
        let walk = c.walk();
        let look = c.look();
        let rows = c.hit("effect_down") as usize + c.hit("effect_up") as usize * (ROWS - 1);
        let by = c.held("option_right") as i32 - c.held("option_left") as i32;
        let press = c.hit("option_right") as i32 - c.hit("option_left") as i32;
        // Filming always plays from the start.
        self.filming = c.hit("photo_film") && self.film.is_none();
        let play = c.hit("second") || self.filming;
        let point = c.hit("reload");
        let clear = c.hit("restart");
        let save = c.hit("attack") || c.hit("picture");
        if walk != (0.0, 0.0) || rows > 0 || by != 0 || point || clear || mouse.0.abs() + mouse.1.abs() > 2.0 || look != (0.0, 0.0) || wheel != 0.0 {
            self.bare = false;
        }
        self.row = (self.row + rows) % ROWS;
        self.hidden ^= c.hit("overlay");

        // Looking around.
        let fine = (self.fov / 90.0).min(1.0);
        self.yaw = (self.yaw - (mouse.0 * scale.0 + look.0 * scale.1 * dt) * fine) % TAU;
        self.pitch = (self.pitch - (mouse.1 * scale.0 + look.1 * scale.1 * dt) * fine * scale.2).clamp(-1.5, 1.5);
        self.fov = (self.fov * (1.0 - wheel * 0.06)).clamp(8.0, 140.0);
        self.tilt += (c.held("photo_left") as i32 - c.held("photo_right") as i32) as f32 * dt * 0.6;

        // Flying. It starts and stops softly, so it can be filmed.
        let fwd = look_dir(self.yaw, self.pitch);
        let side = Vec3::new(self.yaw.cos(), 0.0, -self.yaw.sin());
        let up = c.held("jump") as i32 as f32 - c.held("slide") as i32 as f32;
        let fast = if c.held("burn") { 22.0 } else { 6.5 };
        let to = (side * walk.0 + fwd * walk.1 + Vec3::Y * up).clamp_length_max(1.0) * fast;
        self.vel += (to - self.vel) * (1.0 - (-dt * 7.0).exp());
        self.at += self.vel * dt;

        // The row that is picked.
        self.held = if by == 0 { 0.0 } else { self.held + dt };
        let hold = by as f32 * dt;
        let step = |i: usize, n: usize| (i + (press + n as i32) as usize) % n;
        let mut when = self.when;
        if press != 0 {
            snd.play("tick", 1.0, 1.0);
        }
        match self.row {
            0 if by != 0 => {
                self.playing = false;
                // A tap is a small step. Held, it goes faster and faster.
                when += by as f64 * (dt / DT) as f64 * (0.5 + self.held * 2.0).min(8.0) as f64;
            }
            1 => self.speed = step(self.speed, SPEEDS.len()),
            2 if press != 0 => self.change(press),
            3 => self.fov = (self.fov * (1.0 - hold * 0.8)).clamp(8.0, 140.0),
            4 => self.tilt = (self.tilt - hold * 0.6) % TAU,
            5 => self.light = (self.light * (1.0 + hold * 1.2)).clamp(0.25, 6.0),
            6 => self.fog = (self.fog as i32 + press).clamp(0, FOG.len() as i32 - 1) as usize,
            7 => self.you ^= press != 0,
            8 => self.screen = step(self.screen, SCREEN.len()),
            _ => {}
        }
        if (point || self.row == 9 && press > 0) && self.from != From::Eyes {
            let me = self.sim.as_ref().map_or(Vec3::ZERO, |s| s.player.pos);
            let at = if self.from == From::With { me + self.at } else { self.at };
            self.points.push(Point { when: self.when, at, me, yaw: self.yaw, pitch: self.pitch, tilt: self.tilt, fov: self.fov });
            snd.play("perfect", 0.7, 1.0);
        }
        if self.row == 9 && press < 0 {
            self.points.pop();
        }
        if clear {
            self.points.clear();
            snd.play("late", 1.0, 1.0);
        }

        if play {
            self.playing = !self.playing || self.filming;
            self.along = 0.0;
            self.bare = self.playing;
            if self.playing && !self.follows() && self.when >= past.now() as f64 - 1.0 {
                // At the end there is nothing to play, so it shows how you got there.
                when = self.when - 5.0 / DT as f64;
            }
        }
        let speed = SPEEDS[self.speed].0;
        snd.slow = if self.playing { speed } else { 1.0 };
        let mut passed = 0.0;
        if self.playing && !play {
            passed = dt * speed;
            if self.follows() {
                self.along += dt;
                match self.path(self.along) {
                    Some(p) => {
                        passed = ((p.when - self.when) as f32 * DT).max(0.0);
                        when = p.when;
                        (self.at, self.yaw, self.pitch, self.tilt, self.fov) = (p.at, p.yaw, p.pitch, p.tilt, p.fov);
                    }
                    None => self.playing = false,
                }
            } else {
                when += (passed / DT) as f64;
                self.playing = when < past.now() as f64;
            }
        }
        if when != self.when {
            // Going back a hair is a jump too, and jumps are quiet.
            self.go(when, past, view, feel, snd, passed);
        }

        let t = self.done.saturating_sub(1);
        let k = (1.0 - (self.done as f64 - self.when)).clamp(0.0, 1.0) as f32;
        let get = |t: u64| past.input(t).map(|(i, _)| (i.yaw, i.pitch));
        let to = get(t).unwrap_or((self.yaw, self.pitch));
        let from = t.checked_sub(1).and_then(get).unwrap_or(to);
        let mine = (from.0 + angle_diff(to.0, from.0) * k, from.1 + (to.1 - from.1) * k);
        let moved = view.last_pos.lerp(self.sim.as_ref().map_or(view.last_pos, |s| s.player.pos), k);
        let at = if self.from == From::With { moved + self.at } else { self.at };
        let lens = (self.from != From::Eyes).then(|| Lens {
            at,
            yaw: self.yaw,
            pitch: self.pitch,
            tilt: self.tilt,
            fov: self.fov,
            light: self.light,
            fog: FOG[self.fog].0,
            you: self.you && at.distance(moved + Vec3::Y) > 0.7,
        });
        if save {
            self.flash = 0.0;
        }
        Shown { lens, look: mine, k, save }
    }

    /// Whether playing moves the camera along the path.
    fn follows(&self) -> bool {
        self.from != From::Eyes && self.points.len() > 1
    }

    fn change(&mut self, by: i32) {
        let me = self.sim.as_ref().map_or(Vec3::ZERO, |s| s.player.pos);
        let was = self.from;
        let all = [From::Free, From::With, From::Eyes];
        self.from = all[(all.iter().position(|f| *f == was).unwrap() as i32 + by).rem_euclid(3) as usize];
        // It stays where it is, only what it's tied to changes.
        match (was, self.from) {
            (From::Free | From::Eyes, From::With) => self.at -= me,
            (From::With, _) => self.at += me,
            _ => {}
        }
    }

    pub fn brightness(&self) -> f32 {
        if self.from == From::Eyes { 1.0 } else { self.light.powf(0.35) }
    }

    /// The list of what you can change, and the last minute as a line.
    pub fn draw(&self, hud: &Hud, c: &Controls, past: &Past) {
        if self.flash < 0.2 {
            rect(0.0, 0.0, hud.w, hud.h, [255, 248, 230], (1.0 - self.flash / 0.2).powi(2) * 0.8);
        }
        if self.bare || self.hidden {
            return;
        }
        let k = hud.h / 1080.0;
        let q = |v: f32| v * k;
        let (first, now) = (past.saves.front().map_or(0, |s| s.at) as f64, past.now() as f64);
        let ago = (now - self.when) as f32 * DT;
        let rows: [(&str, String); ROWS] = [
            ("Moment", if ago < 0.02 { "now".into() } else { format!("{ago:.1} s ago") }),
            ("Plays at", SPEEDS[self.speed].1.into()),
            ("Camera", ["flies", "goes with you", "your eyes"][self.from as usize].into()),
            ("Sees", format!("{:.0} degrees", self.fov)),
            ("Tilt", format!("{:.0} degrees", self.tilt.to_degrees())),
            ("Light", format!("{:.0}%", self.light * 100.0)),
            ("Fog", FOG[self.fog].1.into()),
            ("You", if self.you { "in the picture" } else { "hidden" }.into()),
            ("On the screen", SCREEN[self.screen].into()),
            ("Path", match self.points.len() { 0 => "none".into(), 1 => "1 point".into(), n => format!("{n} points") }),
        ];
        const PAPER_COL: Rgb = [214, 200, 166];
        let (x, line, wide) = (q(34.0), q(38.0), q(470.0));
        let high = line * ROWS as f32 + q(96.0);
        let y = hud.h - high - q(112.0);
        hud.block(x + q(7.0), y + q(9.0), wide, high, INK, 0.6);
        hud.print.surface("sheet", x, y, wide, high, q(60.0), PAPER_COL, 1.0);
        hud.fit("Photo mode", x + q(28.0), y + q(8.0), wide - q(56.0), q(62.0), INK);
        for (i, (name, value)) in rows.iter().enumerate() {
            let y = y + q(74.0) + i as f32 * line;
            let on = i == self.row;
            if on {
                hud.block(x + q(14.0), y, wide - q(28.0), line, INK, 1.0);
            }
            hud.write(name, x + q(28.0), y + q(5.0), 1, if on { PAPER } else { INK });
            hud.write(value, x + wide - q(28.0) - hud.width(value, 1), y + q(5.0), 1, if on { [250, 214, 110] } else { crate::hud::BLOOD });
        }

        // The last minute, with the points of the path on it.
        let (left, across, y) = (q(34.0), hud.w - q(68.0), hud.h - q(92.0));
        let spot = |t: f64| left + across * ((t - first) / (now - first).max(1.0)) as f32;
        hud.block(left, y, across, q(12.0), INK, 0.85);
        hud.block(left, y + q(3.0), spot(self.when) - left, q(6.0), [230, 196, 92], 1.0);
        for p in &self.points {
            hud.block(spot(p.when) - q(4.0), y - q(8.0), q(8.0), q(28.0), PAPER, 1.0);
        }
        hud.block(spot(self.when) - q(5.0), y - q(5.0), q(10.0), q(22.0), [230, 196, 92], 1.0);

        let keys: [(&str, &str); 7] = [
            (if self.playing { "stop" } else { "play" }, "second"),
            ("take a picture", "attack"),
            ("film it", "photo_film"),
            ("add a point to the path", "reload"),
            ("remove the path", "restart"),
            ("hide this", "overlay"),
            ("leave", if c.on_pad { "menu" } else { "photo" }),
        ];
        let mut x = left;
        let y = hud.h - q(64.0);
        for (what, key) in keys {
            let name = c.name(key);
            let w = hud.width(&name, 1) + q(22.0);
            hud.block(x, y, w, q(36.0), PAPER, 1.0);
            hud.write(&name, x + q(11.0), y + q(4.0), 1, INK);
            let t = hud.width(what, 1) + q(26.0);
            hud.block(x + w, y, t, q(36.0), INK, 0.9);
            hud.write(what, x + w + q(12.0), y + q(4.0), 1, PAPER);
            x += w + t + q(14.0);
        }
    }
}
