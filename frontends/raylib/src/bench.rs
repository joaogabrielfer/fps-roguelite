//! The benchmark: the same scenes every time, as fast as this machine can draw them, and then the same street again
//! with one effect less each time, to see what each of them costs. From the menu, or with --benchmark.

use crate::cards::Deck;
use crate::controls::Controls;
use crate::feel::{Feel, Settings};
use crate::fine::Fine;
use crate::gfx::{self, Gfx, rect};
use crate::hud::{GOLD, Hud, INK, Meter, PAPER, RED};
use crate::print::Print;
use crate::sound::Sounds;
use crate::view::View;
use raylib::ffi;
use sim::run::Card;
use sim::{Command, DT, Data, Input, Sim};
use std::ffi::{CStr, c_char, c_void};
use std::sync::Arc;
use std::time::Instant;

/// What it should reach everywhere, on a laptop without a graphics card of its own.
pub const GOAL: f32 = 150.0;

struct Scene {
    name: &'static str,
    /// How many people run after you, and whether you fight back.
    people: u32,
    fights: bool,
    /// Cards lie on the table.
    cards: bool,
    /// Options of the picture lab that it needs.
    picks: &'static [(&'static str, &'static str)],
}
const SCENES: [Scene; 6] = [
    Scene { name: "An empty street", people: 0, fights: false, cards: false, picks: &[] },
    Scene { name: "A normal fight, 25 people", people: 25, fights: true, cards: false, picks: &[] },
    Scene { name: "A crowd, 80 people", people: 80, fights: true, cards: false, picks: &[] },
    Scene { name: "Stress test, 250 people", people: 250, fights: true, cards: false, picks: &[] },
    Scene { name: "Under water, in hard rain", people: 25, fights: true, cards: false, picks: &[("water", "under water"), ("mirror", "strong"), ("rain", "hard"), ("glow", "strong")] },
    Scene { name: "Choosing a mask", people: 0, fights: false, cards: true, picks: &[] },
];
/// Effects that are switched off one by one, and which option means off.
const COSTS: [(&str, &str, &str); 6] = [
    ("water", "none", "Water and reflections"),
    ("rain", "none", "Rain"),
    ("glow", "none", "Glow around lights"),
    ("dirt", "none", "Dirt"),
    ("grain", "none", "Grain"),
    ("dust", "none", "Stains and scratches"),
];

/// How one scene went.
pub struct Line {
    pub name: String,
    pub fps: f32,
    pub slow: f32,
    /// The longest a single picture took, and how much of an average one was the game itself and not the graphics card.
    pub worst_ms: f32,
    pub game_ms: f32,
    pub rules_ms: f32,
}
#[derive(Default)]
pub struct Results {
    pub about: Vec<String>,
    pub lines: Vec<Line>,
    /// What each effect costs, in milliseconds a picture.
    pub costs: Vec<(String, f32)>,
}
impl Results {
    pub fn report(&self) -> String {
        let mut t = String::from("BENCHMARK\n\n");
        for l in &self.about {
            t += &format!("- {l}\n");
        }
        t += &format!("\nGoal: {GOAL:.0} fps\n\n");
        for l in &self.lines {
            t += &format!(
                "- {}: {:.0} fps, slowest 1% {:.0}, worst {:.1} ms. A picture takes {:.1} ms, {:.1} of it the game ({:.2} rules){}\n",
                l.name, l.fps, l.slow, l.worst_ms, 1000.0 / l.fps.max(0.1), l.game_ms, l.rules_ms, if l.fps < GOAL { "  BELOW THE GOAL" } else { "" }
            );
        }
        if !self.costs.is_empty() {
            t += "\nWhat each effect costs in the normal fight:\n\n";
            for (name, ms) in &self.costs {
                t += &format!("- {name}: {ms:.2} ms\n");
            }
        }
        t
    }
}

unsafe extern "C" {
    /// raylib opens its window with GLFW, which is built into it.
    fn glfwGetProcAddress(name: *const c_char) -> *const c_void;
}
/// What draws all this, in the words of its driver.
fn card() -> String {
    unsafe {
        let f = glfwGetProcAddress(c"glGetString".as_ptr());
        if f.is_null() {
            return "unknown graphics card".into();
        }
        let f: extern "system" fn(u32) -> *const c_char = std::mem::transmute(f);
        let say = |what: u32| {
            let s = f(what);
            if s.is_null() { String::new() } else { CStr::from_ptr(s).to_string_lossy().into_owned() }
        };
        format!("{} ({})", say(0x1F01), say(0x1F02))
    }
}
fn processor() -> String {
    let name = std::fs::read_to_string("/proc/cpuinfo").ok().and_then(|t| Some(t.lines().find(|l| l.starts_with("model name"))?.split(": ").nth(1)?.to_string()));
    let name = name.or(std::env::var("PROCESSOR_IDENTIFIER").ok()).unwrap_or("unknown processor".into());
    format!("{name}, {} threads", std::thread::available_parallelism().map_or(1, |n| n.get()))
}

/// Everything it borrows from the game while it runs.
pub struct Stage<'a> {
    pub data: Arc<Data>,
    pub view: &'a mut View,
    pub g: &'a mut Gfx,
    pub feel: &'a mut Feel,
    pub set: &'a Settings,
    pub keys: &'a Controls,
    pub snd: &'a mut Sounds,
    pub print: &'a mut Print,
    pub deck: &'a mut Deck,
    pub fine: &'a Fine,
}

/// Runs all of it, about 45 seconds. None when somebody pressed Escape or closed the window.
pub fn run(s: &mut Stage, quick: bool) -> Option<Results> {
    let window = unsafe { (ffi::GetScreenWidth(), ffi::GetScreenHeight()) };
    let picks: Vec<(usize, usize)> = s.feel.list.iter().map(|e| e.pick).enumerate().collect();
    let synced = unsafe { ffi::IsWindowState(0x40) };
    unsafe { ffi::ClearWindowState(0x40) };
    let mut out = Results { about: vec![card(), processor(), format!("window {}x{}", window.0, window.1)], ..Default::default() };
    // The first picture decides how large it draws, so there has to be one.
    let _ = play(s, &SCENES[0], window, 0.1, 0.1, 0.0, SCENES[0].name)?;
    if s.g.height != window.1 {
        out.about[2] += &format!(", drawn {} high", s.g.height);
    }
    for id in ["water", "mirror", "rain", "dirt", "grain", "dust", "glow"] {
        if let Some(e) = s.feel.list.iter().find(|e| e.id == id) {
            out.about.push(format!("{}: {}", e.name, e.options[e.pick].0));
        }
    }
    let (warm, long) = if quick { (0.3, 1.0) } else { (1.0, 4.0) };
    let mut whole = true;
    let steps = SCENES.len() + COSTS.len();
    for (i, scene) in SCENES.iter().enumerate() {
        for (id, option) in scene.picks {
            choose(s.feel, id, option);
        }
        let line = play(s, scene, window, warm, long, i as f32 / steps as f32, scene.name);
        restore(s.feel, &picks);
        match line {
            Some(l) => out.lines.push(l),
            None => {
                whole = false;
                break;
            }
        }
    }
    // The same fight with one thing less. First as it is, right before, because machines get warm and slow.
    if whole {
        let fight = &SCENES[1];
        'all: for (i, (id, off, name)) in COSTS.iter().enumerate() {
            let k = (SCENES.len() + i) as f32 / steps as f32;
            if !s.feel.list.iter().find(|e| e.id == *id).is_some_and(|e| e.options[e.pick].0 != *off) {
                continue;
            }
            // With and without, twice each and in turns.
            let mut sums = [0.0; 2];
            for turn in 0..4 {
                if turn % 2 == 1 {
                    choose(s.feel, id, off);
                }
                let line = play(s, fight, window, 0.15, long * 0.22, k, &format!("What {} costs", name.to_lowercase()));
                restore(s.feel, &picks);
                let Some(l) = line else {
                    whole = false;
                    break 'all;
                };
                sums[turn % 2] += 1000.0 / l.fps * 0.5;
            }
            out.costs.push((name.to_string(), (sums[0] - sums[1]).max(0.0)));
        }
    }
    unsafe {
        if synced {
            ffi::SetWindowState(0x40);
        }
    }
    whole.then_some(out)
}
fn choose(feel: &mut Feel, id: &str, option: &str) -> bool {
    let Some(i) = feel.list.iter().position(|e| e.id == id) else { return false };
    let Some(to) = feel.list[i].options.iter().position(|o| o.0 == option) else { return false };
    feel.list[i].pick = to;
    true
}
fn restore(feel: &mut Feel, picks: &[(usize, usize)]) {
    for (i, at) in picks {
        feel.list[*i].pick = *at;
    }
}

fn play(s: &mut Stage, scene: &Scene, window: (i32, i32), warm: f32, long: f32, done: f32, title: &str) -> Option<Line> {
    // Always the same luck, so always the same scene.
    // The street with the most lights and water in it, without a run, so nobody dies and nothing is won.
    let mut sim = Sim::new(s.data.clone(), "fish_quay", 7).ok()?;
    s.view.before_tick(&sim);
    if scene.cards {
        sim.step(&Input::default(), &[Command::Run("shotgun".into())]);
        sim::run::empty(&mut sim);
        let r = sim.run.as_mut()?;
        r.cards = ["buzzard", "eel", "fallen"].map(|m| Card { what: sim::gifts::Thing::Mask(m.into()), rank: 0, price: 0 }).into();
    } else {
        sim.step(&Input::default(), &[Command::Weapon("shotgun".into()), Command::Crowd(scene.people)]);
    }
    s.view.after_tick(&sim, s.feel, s.snd);
    s.view.follow(&sim, s.g);
    let (mut frames, mut game, mut rules, mut ticks) = (vec![], 0.0f32, 0.0f32, 0u32);
    let begin = Instant::now();
    let mut last = begin;
    let mut behind = 0.0;
    loop {
        let t = begin.elapsed().as_secs_f32();
        if t > warm + long {
            break;
        }
        unsafe {
            if ffi::WindowShouldClose() || ffi::IsKeyPressed(256) {
                return None;
            }
        }
        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f32();
        last = now;
        let counts = t > warm;
        if counts {
            frames.push(dt);
        }
        behind = (behind + dt).min(0.1);
        // You turn around in the middle of it, and shoot when there is somebody.
        let yaw = sim.player.yaw + if frames.is_empty() { 0.0 } else { dt * 0.9 };
        sim.player.yaw = yaw;
        while behind > DT {
            behind -= DT;
            let t = Instant::now();
            s.view.before_tick(&sim);
            let fire = scene.fights && ticks % 90 < 6;
            sim.step(&Input { yaw, buttons: if fire { Input::ATTACK } else { 0 }, ..Default::default() }, &[]);
            s.view.after_tick(&sim, s.feel, s.snd);
            if counts {
                rules += t.elapsed().as_secs_f32();
            }
            ticks += 1;
        }
        s.view.freeze = 0.0;
        s.view.follow(&sim, s.g);
        s.view.animate(&sim, s.feel, yaw, 0.0, 0.0, dt);
        s.view.draw(s.g, &sim, s.feel, s.set, (yaw, 0.0), behind / DT, None, window, None);
        let mut finish = s.view.finish(&sim, s.feel);
        finish.hush = s.deck.hush(s.feel);
        s.g.finish(&finish);
        s.print.letters(s.feel);
        s.deck.update(&sim, s.print, s.fine, window.1, dt);
        s.deck.sounds.clear();
        unsafe {
            ffi::BeginDrawing();
            ffi::ClearBackground(gfx::rgba([0; 3], 1.0));
        }
        s.g.show(window, &finish);
        let hud = Hud::new(window.0, window.1, s.print);
        hud.numbers(s.feel, s.view);
        hud.crosshair(&sim, s.feel, s.view);
        hud.run(&sim, s.view, None, false);
        s.deck.draw(&hud, s.keys, (window.0 as f32 * 0.5, window.1 as f32 * 0.5), &sim, false, dt);
        // What it is doing and how far it is.
        let (w, x) = (hud.w * 0.4, hud.w * 0.3);
        hud.say_mid(title, hud.w * 0.5, hud.h - hud.px(64.0), 2, PAPER);
        rect(x, hud.h - hud.px(30.0), w, hud.px(4.0), INK, 0.8);
        rect(x, hud.h - hud.px(30.0), w * (done + (t / (warm + long)) * 0.07).min(1.0), hud.px(4.0), GOLD, 1.0);
        hud.say_mid("Escape stops it", hud.w * 0.5, hud.h - hud.px(22.0), 1, PAPER);
        if counts {
            game += now.elapsed().as_secs_f32();
        }
        unsafe { ffi::EndDrawing() };
    }
    let n = frames.len().max(1) as f32;
    let mut meter = Meter::default();
    meter.all(&frames);
    let (fps, slow) = meter.fps();
    Some(Line {
        name: scene.name.into(),
        fps,
        slow,
        worst_ms: frames.iter().copied().fold(0.0, f32::max) * 1000.0,
        game_ms: game / n * 1000.0,
        rules_ms: rules / n * 1000.0,
    })
}

/// The results on one page.
pub fn show(hud: &Hud, r: &Results, wait: bool) {
    rect(0.0, 0.0, hud.w, hud.h, INK, 1.0);
    let q = |v: f32| hud.px(v);
    let (left, mut y) = (hud.w * 0.5 - q(400.0).min(hud.w * 0.48), q(22.0));
    hud.say("How fast it runs here", left, y, 3, PAPER);
    y += q(44.0);
    for l in r.about.iter().take(3) {
        hud.write(l, left, y, 1, [170, 156, 140]);
        y += q(14.0);
    }
    y += q(12.0);
    let col = |i: usize| left + [0.0, 250.0, 330.0, 440.0, 545.0, 660.0][i] * q(1.0);
    for (i, t) in ["", "fps", "slowest 1%", "worst picture", "the game itself", "of that, rules"].iter().enumerate() {
        hud.write(t, col(i), y, 1, [170, 156, 140]);
    }
    y += q(17.0);
    for l in &r.lines {
        let c = if l.fps >= GOAL { GOLD } else { RED };
        hud.write(&l.name, col(0), y, 1, PAPER);
        hud.write(&format!("{:.0}", l.fps), col(1), y, 1, c);
        hud.write(&format!("{:.0}", l.slow), col(2), y, 1, PAPER);
        for (i, v) in [l.worst_ms, l.game_ms, l.rules_ms].into_iter().enumerate() {
            hud.write(&format!("{v:.2} ms"), col(3 + i), y, 1, PAPER);
        }
        rect(col(0), y + q(14.5), q(800.0).min(hud.w * 0.96) * (l.fps / GOAL).min(1.0), q(1.5), c, 0.8);
        y += q(22.0);
    }
    if !r.costs.is_empty() {
        y += q(10.0);
        hud.write("What each effect costs in the normal fight. You can switch them off under Picture.", left, y, 1, [170, 156, 140]);
        y += q(18.0);
        for (name, ms) in &r.costs {
            hud.write(name, col(0), y, 1, PAPER);
            hud.write(&format!("{ms:.2} ms"), col(1), y, 1, if *ms > 0.8 { RED } else { PAPER });
            y += q(15.0);
        }
    }
    hud.say_mid(&format!("The goal is {GOAL:.0} fps. All of this is copied, ready to paste, and in save/benchmark.txt"), hud.w * 0.5, hud.h - q(44.0), 1, PAPER);
    if wait {
        hud.say_mid("Any key goes back", hud.w * 0.5, hud.h - q(26.0), 1, GOLD);
    }
}
