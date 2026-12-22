//! The game with a window. The rules live in the `sim` crate; this only shows them and reads your hands.

// Finished builds don't open a black console behind the game. See windows.rs for where messages go instead.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod controls;
mod feel;
mod gfx;
mod hud;
mod models;
mod sound;
mod view;
#[cfg(windows)]
mod windows;

use controls::Controls;
use feel::{Feel, Settings, Verdict};
use gfx::Gfx;
use hud::{Ask, Did, Hud, Menu, Meter};
use raylib::ffi;
use sim::replay::{Ghost, Replay};
use sim::{Command, DT, Data, Event, Input, Sim};
use sound::Sounds;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Instant, SystemTime};
use view::View;

const USAGE: &str = "\
game                      play
  --place ID              start at yard, course, street or wall
  --weapon ID             start with whip or shotgun
  --replay FILE           watch a recording, for example one from reports/
  --root DIR              the folder with data/ and mods/
For tests, without showing a window:
  --shot SECONDS:FILE     save a picture at that moment (can be repeated)
  --size 1280x720   --feel EFFECT=OPTION   --menu
  --speed-test N          draw N runners as fast as possible and print the frame rate";

#[derive(Default)]
struct Args {
    root: Option<PathBuf>,
    place: Option<String>,
    weapon: Option<String>,
    replay: Option<PathBuf>,
    shots: Vec<(f32, String)>,
    size: Option<(i32, i32)>,
    feel: Vec<(String, String)>,
    menu: bool,
    speed_test: Option<u32>,
}

fn args() -> Result<Args, String> {
    let mut a = Args::default();
    let mut it = std::env::args().skip(1);
    while let Some(k) = it.next() {
        let mut v = || it.next().ok_or(format!("{k} needs a value"));
        match k.as_str() {
            "--root" => a.root = Some(v()?.into()),
            "--place" => a.place = Some(v()?),
            "--weapon" => a.weapon = Some(v()?),
            "--replay" => a.replay = Some(v()?.into()),
            "--shot" => {
                let s = v()?;
                let (t, f) = s.split_once(':').ok_or("--shot wants SECONDS:FILE")?;
                a.shots.push((t.parse().map_err(|_| "--shot wants SECONDS:FILE")?, f.into()));
            }
            "--size" => {
                let s = v()?;
                a.size = s.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)));
            }
            "--feel" => {
                let s = v()?;
                a.feel.extend(s.split_once('=').map(|(k, v)| (k.to_string(), v.to_string())));
            }
            "--menu" => a.menu = true,
            "--speed-test" => a.speed_test = v()?.parse().ok(),
            _ => return Err(USAGE.into()),
        }
    }
    Ok(a)
}

fn find_root() -> PathBuf {
    let starts = [std::env::current_dir().ok(), std::env::current_exe().ok()];
    for s in starts.into_iter().flatten() {
        if let Some(d) = s.ancestors().find(|d| d.join("data/movement.toml").exists()) {
            return d.into();
        }
    }
    ".".into()
}

/// The newest change in the data and mods folders.
fn newest(dir: &Path) -> Option<SystemTime> {
    let mut last = None;
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        let p = e.path();
        let t = if p.is_dir() { newest(&p) } else { e.metadata().ok().and_then(|m| m.modified().ok()) };
        last = last.max(t);
    }
    last
}
fn stamp(root: &Path) -> Option<SystemTime> {
    newest(&root.join("data")).max(newest(&root.join("mods")))
}

/// The numbers the game was built with, to tell which ones you changed.
fn shipped() -> toml::Table {
    let mut t = toml::Table::new();
    for (k, s) in [
        ("movement", include_str!("../../../data/movement.toml")),
        ("look", include_str!("../../../data/look.toml")),
    ] {
        t.insert(k.into(), toml::Value::Table(s.parse().unwrap_or_default()));
    }
    let mut w = toml::Table::new();
    for (k, s) in [
        ("whip", include_str!("../../../data/weapons/whip.toml")),
        ("shotgun", include_str!("../../../data/weapons/shotgun.toml")),
    ] {
        w.insert(k.into(), toml::Value::Table(s.parse().unwrap_or_default()));
    }
    t.insert("weapons".into(), toml::Value::Table(w));
    t
}

fn load_ghost(path: &Path, map: &str) -> Option<Ghost> {
    let g: Ghost = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    (g.map == map).then_some(g)
}

/// The lap being driven and the best one so far.
struct Laps {
    run: Ghost,
    best: Option<Ghost>,
}

impl Laps {
    /// Call after every tick. True when the best lap was just beaten.
    fn after_tick(&mut self, sim: &Sim) -> bool {
        if sim.lap.running {
            if sim.lap.ticks == 0 {
                self.run.path.clear();
            }
            self.run.record(sim);
        }
        let best = sim.events.iter().any(|e| matches!(e, Event::Lap { best: true, .. }));
        if best {
            self.run.ticks = sim.lap.last.unwrap_or(0);
            self.best = Some(self.run.clone());
        }
        best
    }
}

fn main() {
    #[cfg(windows)]
    windows::use_terminal();
    if let Err(e) = play() {
        eprintln!("{e}");
        #[cfg(windows)]
        windows::show_error(&e);
        std::process::exit(1);
    }
}

fn play() -> Result<(), String> {
    let args = args()?;
    let root = args.root.clone().unwrap_or_else(find_root);
    let data = Arc::new(Data::load(&root)?);
    let test = !args.shots.is_empty() || args.speed_test.is_some();
    let mut set = Settings::load(&root);
    if test {
        // Pictures must not depend on somebody's settings.
        set = Settings { sensitivity: 1.0, stick: 1.0, overlay: true, ghost: true, lines: -1, ..Default::default() };
    }

    let watch: Option<Replay> = match &args.replay {
        Some(p) => {
            let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
            let mut v: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            Some(serde_json::from_value(v["replay"].take()).map_err(|e| format!("{}: {e}", p.display()))?)
        }
        None => None,
    };
    let (map, seed) = watch.as_ref().map_or(("grey_room".into(), 1), |w| (w.map.clone(), w.seed));
    let mut sim = Sim::new(data.clone(), &map, seed)?;
    let mut feel = Feel::load(&data.raw, &set)?;
    for (k, v) in &args.feel {
        let e = feel.list.iter_mut().find(|e| e.id == *k).ok_or(format!("no effect \"{k}\""))?;
        e.pick = e.options.iter().position(|o| o.0 == *v).ok_or(format!("{k} has no option \"{v}\""))?;
    }
    let mut keys = Controls::load(&data.raw)?;

    let size = args.size.unwrap_or((1280, 720));
    unsafe {
        ffi::SetTraceLogLevel(4);
        // Resizable, and hidden for tests.
        ffi::SetConfigFlags(0x4 | if test { 0x80 } else { 0 } | if set.vsync { 0x40 } else { 0 });
        ffi::InitWindow(size.0, size.1, c"Grey room".as_ptr());
        if !ffi::IsWindowReady() {
            return Err("the window couldn't be opened".into());
        }
        ffi::SetExitKey(0);
        if !test {
            let m = ffi::GetCurrentMonitor();
            let (w, h) = (ffi::GetMonitorWidth(m), ffi::GetMonitorHeight(m));
            if w > 0 && args.size.is_none() {
                ffi::SetWindowSize(w * 4 / 5, h * 4 / 5);
                ffi::SetWindowPosition(w / 10, h / 10);
            }
        }
    }
    let mut g = Gfx::new();
    let mut snd = Sounds::new(!test);
    let mut view = View::new(&sim)?;

    if test {
        let mut todo = vec![];
        if let Some(p) = &args.place {
            todo.push(Command::Place(p.clone()));
        }
        if let Some(w) = &args.weapon {
            todo.push(Command::Weapon(w.clone()));
        }
        if let Some(n) = args.speed_test {
            return speed_test(n, todo, &mut sim, &mut view, &mut g, &feel, &set, &mut snd, size);
        }
        return shots(&args, todo, watch, &mut sim, &mut view, &mut g, &mut feel, &mut set, &keys, &mut snd, size);
    }

    let ghost_file = root.join("save/ghost_grey_room.json");
    let mut laps = Laps { run: Ghost { map: map.clone(), ..Default::default() }, best: load_ghost(&ghost_file, &map) };
    sim.lap.best = laps.best.as_ref().map(|b| b.ticks);
    let mut menu = Menu::new();
    let mut meter = Meter::default();
    let (mut yaw, mut pitch) = (sim.player.yaw, 0.0f32);
    let mut todo: Vec<Command> = vec![];
    if let Some(p) = &args.place {
        todo.push(Command::Place(p.clone()));
    }
    if let Some(w) = &args.weapon {
        todo.push(Command::Weapon(w.clone()));
    }
    let mut place = 0;
    let mut behind = 0.0f32;
    let mut record = Replay::new(&map, seed);
    let mut data_changed = false;
    let mut seen = stamp(&root);
    let mut looked = Instant::now();
    let mut toast: (String, bool, f32) = (String::new(), false, 9.0);
    let (mut effect, mut effect_age) = (0usize, 9.0f32);
    let mut played = 0.0f32;
    let mut crowd_note: Option<String> = None;
    let mut watching = watch.map(|w| w.runs.into_iter().flat_map(|r| {
        (0..r.ticks).map(move |i| (r.input, if i == 0 { r.commands.clone() } else { vec![] }))
    }).collect::<Vec<_>>().into_iter());
    let mut last = Instant::now();
    unsafe { ffi::DisableCursor() };

    loop {
        if unsafe { ffi::WindowShouldClose() } {
            break;
        }
        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f32().min(0.1);
        last = now;
        meter.add(dt);
        let window = unsafe { (ffi::GetScreenWidth().max(1), ffi::GetScreenHeight().max(1)) };
        keys.poll();
        snd.volume = set.volume;
        toast.2 += dt;
        effect_age += dt;

        // Edited files take effect at once.
        if looked.elapsed().as_secs_f32() > 0.25 {
            looked = Instant::now();
            let s = stamp(&root);
            if s != seen {
                seen = s;
                feel.keep(&mut set);
                match reload(&root, &mut sim, &mut view, &set) {
                    Ok((f, k)) => {
                        (feel, keys) = (f, k);
                        effect = effect.min(feel.list.len() - 1);
                        data_changed = true;
                        toast = ("Numbers changed".into(), false, 0.0);
                    }
                    // Halfway through a save, or a typo. The game goes on with the old numbers.
                    Err(e) => toast = (e, true, -4.0),
                }
            }
        }

        if keys.hit("menu") {
            menu.open = !menu.open;
            unsafe { if menu.open { ffi::EnableCursor() } else { ffi::DisableCursor() } }
            keys.forget();
            feel.keep(&mut set);
            set.save(&root);
            meter.clear();
        }
        if !unsafe { ffi::IsWindowFocused() } && !menu.open {
            menu.open = true;
            unsafe { ffi::EnableCursor() };
        }
        if keys.hit("full") {
            unsafe { ffi::ToggleBorderlessWindowed() };
        }

        if !menu.open {
            played += dt;
            // The view turns every frame, long before the rules run.
            let near = keys.on_pad && near_enemy(&sim, keys.stick.slow_angle);
            let (mx, my) = unsafe { let d = ffi::GetMouseDelta(); (d.x, d.y) };
            let up = if set.invert { -1.0 } else { 1.0 };
            let k = (keys.mouse_scale * set.sensitivity).to_radians();
            yaw -= mx * k;
            pitch -= my * k * up;
            let (sx, sy) = keys.look();
            let slow = if near { keys.stick.slow_near } else { 1.0 } * set.stick * dt;
            yaw -= sx * keys.stick.turn.to_radians() * slow;
            pitch -= sy * keys.stick.tilt.to_radians() * slow * up;
            pitch = pitch.clamp(-1.55, 1.55);
            yaw %= std::f32::consts::TAU;

            for (k, w) in [("whip", "whip"), ("shotgun", "shotgun")] {
                if keys.hit(k) {
                    todo.push(Command::Weapon(w.into()));
                }
            }
            if keys.hit("swap") {
                todo.push(Command::Weapon(if sim.arms.weapon == "whip" { "shotgun" } else { "whip" }.into()));
            }
            if keys.hit("restart") {
                todo.push(Command::Restart);
            }
            if keys.hit("crowd") {
                if let Some(n) = crowd_line(&sim, &meter) {
                    crowd_note = Some(n);
                }
                todo.push(Command::Crowd(20));
                meter.clear();
            }
            if keys.hit("clear") {
                if let Some(n) = crowd_line(&sim, &meter) {
                    crowd_note = Some(n);
                }
                todo.push(Command::ClearCrowd);
                view.clean();
                meter.clear();
            }
            if keys.hit("place") {
                let l = &sim.map_def().place;
                if !l.is_empty() {
                    place = (place + 1) % l.len();
                    todo.push(Command::Place(l[place].id.clone()));
                    toast = (l[place].name.clone(), false, 0.5);
                }
            }
            if keys.hit("overlay") {
                set.overlay ^= true;
            }
            let n = feel.list.len();
            let by = keys.hit("effect_down") as usize + keys.hit("effect_up") as usize * (n - 1);
            if by > 0 {
                // The first press only shows which one it is.
                if effect_age < 2.2 {
                    effect = (effect + by) % n;
                }
                effect_age = 0.0;
            }
            let turn = keys.hit("option_right") as i32 - keys.hit("option_left") as i32;
            if turn != 0 {
                feel.change(effect, turn);
                effect_age = 0.0;
                snd.play("tick", 0.6, 1.0);
            }

            if view.freeze > 0.0 {
                view.freeze -= dt;
            } else {
                behind += dt;
            }
            let walk = keys.walk();
            let began = Instant::now();
            let mut ran = 0;
            while behind >= DT {
                behind -= DT;
                let (input, cmds) = match watching.as_mut().map(|w| w.next()) {
                    Some(Some((i, c))) => {
                        (yaw, pitch) = (i.yaw, i.pitch);
                        (i, c)
                    }
                    Some(None) => {
                        watching = None;
                        toast = ("The recording is over. You play from here".into(), false, -2.0);
                        continue;
                    }
                    None => {
                        let i = Input { x: walk.0, z: walk.1, yaw, pitch, buttons: keys.buttons() };
                        (i, std::mem::take(&mut todo))
                    }
                };
                view.before_tick(&sim);
                record.add(&input, &cmds);
                sim.step(&input, &cmds);
                ran += 1;
                if cmds.iter().any(|c| matches!(c, Command::Place(_) | Command::Restart)) || sim.events.contains(&Event::Fell) {
                    yaw = sim.player.yaw;
                    pitch = 0.0;
                }
                view.after_tick(&sim, &feel, &mut snd);
                // Somebody else's recording never becomes your best lap on disk.
                if laps.after_tick(&sim) && watching.is_none() {
                    let _ = std::fs::create_dir_all(root.join("save"));
                    let _ = std::fs::write(&ghost_file, serde_json::to_string(&laps.best).unwrap_or_default());
                    toast = ("New best lap".into(), false, -1.0);
                }
                if let Err(e) = sim.check() {
                    toast = (save_fault(&root, &e, &record, data_changed), true, -8.0);
                    let s = sim.map_def().spawn;
                    todo.push(Command::Place("yard".into()));
                    yaw = s.yaw.to_radians();
                }
                if view.freeze > 0.0 {
                    break;
                }
            }
            if ran > 0 {
                meter.rules_ms = meter.rules_ms * 0.95 + began.elapsed().as_secs_f32() * 1000.0 / ran as f32 * 0.05;
            }
            view.animate(&sim, &feel, yaw, pitch, walk.0, dt);
            let v = sim.player.vel.length();
            let k = ((v - 9.0) / 28.0).clamp(0.0, 1.0);
            snd.hum("wind", k * k.sqrt() * feel.get("wind", "volume"), 0.7 + k * 0.9, dt);
            let s = if sim.player.sliding && sim.player.on_ground { (sim.player.speed() / 24.0).min(1.0) } else { 0.0 };
            snd.hum("scrape", s * 0.4, 0.7 + s * 0.6, dt);
            if view.rumble.1 > 0.0 && keys.on_pad {
                unsafe { ffi::SetGamepadVibration(0, view.rumble.0, view.rumble.0, view.rumble.1) };
                view.rumble.1 = 0.0;
            }
        } else {
            snd.hum("wind", 0.0, 1.0, dt);
            snd.hum("scrape", 0.0, 1.0, dt);
        }

        view.draw(&mut g, &sim, &feel, &set, (yaw, pitch), (behind / DT).min(1.0), laps.best.as_ref(), window);
        unsafe {
            ffi::BeginDrawing();
            ffi::ClearBackground(gfx::rgba([0; 3], 1.0));
        }
        g.show(window, &view.finish(&sim, &feel));
        let hud = Hud::new(window.0, window.1);
        let mut quit = false;
        if menu.open {
            let ask = menu.run(&hud, &did(&keys), &mut feel, &mut set, &keys, view.pic.fov, view.pic.lines);
            match ask {
                Ask::Resume => {
                    menu.open = false;
                    unsafe { ffi::DisableCursor() };
                    keys.forget();
                    feel.keep(&mut set);
                    set.save(&root);
                    meter.clear();
                }
                Ask::Copy => {
                    let mut changed = vec![];
                    let old = shipped();
                    let now: toml::Table = ["movement", "look", "weapons"]
                        .iter()
                        .filter_map(|k| Some((k.to_string(), sim.data.raw.get(*k)?.clone())))
                        .collect();
                    feel::differences(&old, &now, "", &mut changed);
                    let mut extra = vec![hud::minutes((played / DT) as u64)];
                    if let Some(b) = &laps.best {
                        extra.push(format!("best lap {} s", hud::clock(b.ticks)));
                    }
                    extra.extend(crowd_line(&sim, &meter).or(crowd_note.clone()));
                    extra.push(if keys.on_pad { "with a controller" } else { "with mouse and keyboard" }.into());
                    let text = feel.report(&changed, &extra);
                    let _ = std::fs::create_dir_all(root.join("save"));
                    let _ = std::fs::write(root.join("save/feel-report.txt"), &text);
                    unsafe { ffi::SetClipboardText(gfx::text(&text).as_ptr()) };
                    toast = ("Report copied. It's also in save/feel-report.txt".into(), false, -2.0);
                    snd.play("perfect", 0.5, 1.0);
                }
                Ask::Quit => quit = true,
                Ask::Sound => {
                    snd.play("tick", 0.5, 1.0);
                    feel.keep(&mut set);
                    set.save(&root);
                }
                Ask::Nothing => {}
            }
        } else {
            view_hud(&hud, &sim, &feel, &view, laps.best.as_ref(), &meter, &set);
            hud.hints(&keys, if played < 14.0 && watching.is_none() { 1.0 } else { 0.0 });
            hud.effect(&feel, effect, effect_age);
        }
        if toast.2 < 2.0 {
            hud.toast(&toast.0, toast.1);
        }
        if keys.hit("picture") {
            let n = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis());
            let file = root.join(format!("save/picture-{n}.png"));
            let _ = std::fs::create_dir_all(root.join("save"));
            let img = unsafe {
                ffi::rlDrawRenderBatchActive();
                ffi::LoadImageFromScreen()
            };
            toast = match gfx::save_png(img, &file) {
                Ok(()) => (format!("Saved save/picture-{n}.png"), false, 0.0),
                Err(e) => (e, true, 0.0),
            };
        }
        unsafe {
            ffi::EndDrawing();
            if set.vsync != ffi::IsWindowState(0x40) {
                if set.vsync { ffi::SetWindowState(0x40) } else { ffi::ClearWindowState(0x40) }
            }
        }
        if quit {
            break;
        }
    }
    feel.keep(&mut set);
    set.save(&root);
    Ok(())
}

fn view_hud(hud: &Hud, sim: &Sim, feel: &Feel, view: &View, ghost: Option<&Ghost>, meter: &Meter, set: &Settings) {
    hud.crosshair(sim, feel, view);
    hud.ammo(sim);
    if set.overlay {
        hud.overlay(sim, view, ghost.filter(|_| set.ghost), meter);
    }
}

fn crowd_line(sim: &Sim, meter: &Meter) -> Option<String> {
    let n = sim.enemies.iter().filter(|e| e.crowd).count();
    let (fps, slow) = meter.fps();
    (n > 0).then(|| format!("{n} runners: {fps:.0} fps, slowest {slow:.0}"))
}

fn reload(root: &Path, sim: &mut Sim, view: &mut View, set: &Settings) -> Result<(Feel, Controls), String> {
    let data = Arc::new(Data::load(root)?);
    let feel = Feel::load(&data.raw, set)?;
    let keys = Controls::load(&data.raw)?;
    view::Picture::load(&data.raw)?;
    sim.set_data(data)?;
    view.rebuild(sim)?;
    Ok((feel, keys))
}

fn save_fault(root: &Path, e: &str, record: &Replay, changed: bool) -> String {
    let dir = root.join("reports");
    let _ = std::fs::create_dir_all(&dir);
    let name = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let path = dir.join(format!("played-{name}.json"));
    let v = serde_json::json!({ "problem": e, "tick": record.ticks(), "numbers_changed_while_playing": changed, "replay": record });
    match std::fs::write(&path, v.to_string()) {
        Ok(()) => format!("Something impossible happened: {e}\nA recording is in {}", path.display()),
        Err(w) => format!("Something impossible happened: {e}\nThe recording couldn't be saved: {w}"),
    }
}

/// Whether a living enemy is close to the middle of the view. Only slows the stick, never moves the aim.
fn near_enemy(sim: &Sim, degrees: f32) -> bool {
    let (eye, look) = (sim.player.eye(&sim.data.movement), sim.player.look());
    sim.enemies.iter().filter(|e| e.alive()).any(|e| {
        let d = &sim.data.enemies[&e.kind];
        let to = e.middle(d) - eye;
        let far = to.length();
        let wide = (d.width * 0.5 / far.max(0.5)).atan() + degrees.to_radians();
        far < 45.0 && to.dot(look) / far.max(0.01) > wide.cos() && sim.solid.ray(eye, to / far.max(0.01), far).1.is_none()
    })
}

fn did(keys: &Controls) -> Did {
    unsafe {
        let hit = |k: i32| ffi::IsKeyPressed(k) || ffi::IsKeyPressedRepeat(k);
        let pad = |b: i32| ffi::IsGamepadAvailable(0) && ffi::IsGamepadButtonPressed(0, b);
        let m = ffi::GetMousePosition();
        let d = ffi::GetMouseDelta();
        let _ = keys;
        Did {
            up: hit(265) || pad(1),
            down: hit(264) || pad(3),
            left: hit(263) || pad(4),
            right: hit(262) || pad(2),
            next_tab: hit(258) || pad(11),
            verdict: if hit(49) || pad(8) {
                Some(Verdict::Like)
            } else if hit(50) || pad(5) {
                Some(Verdict::Maybe)
            } else if hit(51) || pad(6) {
                Some(Verdict::No)
            } else {
                None
            },
            mouse: (m.x, m.y),
            click: ffi::IsMouseButtonPressed(0),
            mouse_moved: d.x != 0.0 || d.y != 0.0,
            wheel: ffi::GetMouseWheelMove(),
        }
    }
}

/// Plays without a window at a steady 60 pictures a second and saves some of them.
#[allow(clippy::too_many_arguments)]
fn shots(
    args: &Args,
    mut todo: Vec<Command>,
    watch: Option<Replay>,
    sim: &mut Sim,
    view: &mut View,
    g: &mut Gfx,
    feel: &mut Feel,
    set: &mut Settings,
    keys: &Controls,
    snd: &mut Sounds,
    size: (i32, i32),
) -> Result<(), String> {
    let mut inputs: Vec<(Input, Vec<Command>)> = vec![];
    for r in watch.into_iter().flat_map(|w| w.runs) {
        for i in 0..r.ticks {
            inputs.push((r.input, if i == 0 { r.commands.clone() } else { vec![] }));
        }
    }
    let target = unsafe { ffi::LoadRenderTexture(size.0, size.1) };
    let mut list = args.shots.clone();
    list.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut meter = Meter::default();
    let mut menu = Menu::new();
    let mut laps = Laps { run: Ghost::default(), best: None };
    let mut tick = 0;
    let mut hands = Input { yaw: sim.player.yaw, ..Default::default() };
    for (when, file) in list {
        while (tick as f32) * DT < when {
            for _ in 0..2 {
                let mut cmds = std::mem::take(&mut todo);
                if let Some((i, c)) = inputs.get(tick) {
                    hands = *i;
                    cmds.extend(c.clone());
                }
                view.before_tick(sim);
                sim.step(&hands, &cmds);
                if inputs.is_empty() {
                    hands.yaw = sim.player.yaw;
                }
                view.after_tick(sim, feel, snd);
                laps.after_tick(sim);
                tick += 1;
            }
            meter.add(1.0 / 60.0);
            view.animate(sim, feel, hands.yaw, hands.pitch, hands.x, 1.0 / 60.0);
        }
        view.draw(g, sim, feel, set, (hands.yaw, hands.pitch), 1.0, laps.best.as_ref(), size);
        let hud = Hud::new(size.0, size.1);
        unsafe {
            ffi::BeginTextureMode(target);
            ffi::ClearBackground(gfx::rgba([0; 3], 1.0));
        }
        g.show(size, &view.finish(sim, feel));
        if args.menu {
            menu.run(&hud, &Did::default(), feel, set, keys, view.pic.fov, view.pic.lines);
        } else {
            view_hud(&hud, sim, feel, view, laps.best.as_ref(), &meter, set);
            if tick < 240 {
                hud.hints(keys, 1.0);
            }
        }
        unsafe {
            ffi::EndTextureMode();
            let mut img = ffi::LoadImageFromTexture(target.texture);
            ffi::ImageFlipVertical(&mut img);
            gfx::save_png(img, Path::new(&file))?;
        }
        println!("{file}: {:.2} s, player at {:.1}, {:.1} m/s", sim.seconds(), sim.player.pos, sim.player.speed());
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn speed_test(
    n: u32,
    mut todo: Vec<Command>,
    sim: &mut Sim,
    view: &mut View,
    g: &mut Gfx,
    feel: &Feel,
    set: &Settings,
    snd: &mut Sounds,
    size: (i32, i32),
) -> Result<(), String> {
    todo.push(Command::Crowd(n));
    let mut meter = Meter::default();
    let mut rules = 0.0;
    let mut ticks = 0;
    let begin = Instant::now();
    let mut last = begin;
    let mut behind = 0.0;
    while begin.elapsed().as_secs_f32() < 6.0 {
        let dt = last.elapsed().as_secs_f32();
        last = Instant::now();
        // The first second warms things up.
        if begin.elapsed().as_secs_f32() > 1.0 {
            meter.add(dt);
        }
        behind += dt;
        let yaw = begin.elapsed().as_secs_f32() * 0.8;
        while behind > DT {
            behind -= DT;
            let t = Instant::now();
            view.before_tick(sim);
            sim.step(&Input { yaw, ..Default::default() }, &std::mem::take(&mut todo));
            view.after_tick(sim, feel, snd);
            rules += t.elapsed().as_secs_f32();
            ticks += 1;
        }
        view.animate(sim, feel, yaw, 0.0, 0.0, dt);
        view.draw(g, sim, feel, set, (yaw, 0.0), behind / DT, None, size);
        unsafe { ffi::BeginDrawing() };
        g.show(size, &view.finish(sim, feel));
        view_hud(&Hud::new(size.0, size.1), sim, feel, view, None, &meter, set);
        unsafe { ffi::EndDrawing() };
    }
    let (fps, slow) = meter.fps();
    println!("{n} runners at {}x{}: {fps:.0} fps, slowest {slow:.0}, rules {:.3} ms per tick", size.0, size.1, rules * 1000.0 / ticks as f32);
    Ok(())
}
