//! The game without a window, for agents and tests. See docs/HEADLESS.md.

mod bot;
mod fuzz;
mod game;
mod host;
mod pilot;
mod rows;
mod search;
mod view;

use host::Host;
use serde_json::{Value, json};
use sim::replay::Replay;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

const USAGE: &str = "\
headless                         talk JSON on stdin and stdout, one object per line
headless serve [--socket FILE]   keep games running for many agents at once
headless call JSON...            send lines to a running `serve` and print the answers
headless fuzz [--games N] [--seconds S] [--seed N] [--map ID]
headless runs [--weapon ID] [--skill perfect|good|new|human] [--games N] [--seed N] [--ram] [--slam] [--ash] [--safe]
              [--long 0|1|2] [--with STEP,STEP]      how long the night is, and handicaps. --ash goes on after the King
              [--give part/needle,mask/eel,damage:2] what they start with
                                 a bot plays whole runs, to check the balance.
                                 --record FILE keeps the first one, to watch in the game. --keep DIR keeps all of them, packed
headless rows FILE|DIR... --out DIR   turns recordings into tables for training: what the player saw and did, 20 times a second
headless recordings DIR...       what is in these folders, and which ones still play back the same
headless replay FILE... [--story]  play recordings and check them. --story lists what happened
headless plan FILE...            play test plans and check what they expect
headless bench                   how many times faster than real time
Every command takes --root DIR (the folder with data/ and mods/).";

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut flag = |name: &str| -> Option<String> {
        let i = args.iter().position(|a| a == name)?;
        args.remove(i);
        (i < args.len()).then(|| args.remove(i))
    };
    let root = flag("--root").map_or_else(find_root, PathBuf::from);
    let socket = flag("--socket").map_or_else(|| root.join("target/headless.sock"), PathBuf::from);
    let games = flag("--games").and_then(|v| v.parse().ok()).unwrap_or(400);
    let seconds = flag("--seconds").and_then(|v| v.parse().ok()).unwrap_or(60.0);
    let seed = flag("--seed").and_then(|v| v.parse().ok()).unwrap_or(1);
    let map = flag("--map").unwrap_or("grey_room".into());
    let weapon = flag("--weapon").unwrap_or("whip".into());
    let night = sim::night::Night {
        long: flag("--long").and_then(|v| v.parse().ok()).unwrap_or(0),
        with: flag("--with").map(|w| w.split(',').map(String::from).collect()).unwrap_or_default(),
        seed: None,
        ..Default::default()
    };
    let record = flag("--record").map(PathBuf::from);
    let keep = flag("--keep").map(PathBuf::from);
    let out = flag("--out").map(PathBuf::from);
    let give: Vec<String> = flag("--give").map(|w| w.split(',').map(String::from).collect()).unwrap_or_default();
    let skill = flag("--skill").unwrap_or("good".into());
    let rams = args.iter().any(|a| a == "--ram");
    args.retain(|a| a != "--ram");
    let stays = args.iter().any(|a| a == "--ash");
    args.retain(|a| a != "--ash");
    let safe = args.iter().any(|a| a == "--safe");
    args.retain(|a| a != "--safe");
    let slams = args.iter().any(|a| a == "--slam");
    args.retain(|a| a != "--slam");
    let story = args.iter().any(|a| a == "--story");
    args.retain(|a| a != "--story");
    let word = args.first().cloned();
    let rest = args.get(1..).unwrap_or_default().to_vec();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if let Some(odd) = args.iter().find(|a| a.starts_with("--")) {
        eprintln!("nothing here is called \"{odd}\". See headless --help");
        return ExitCode::from(2);
    }
    let result = match word.as_deref() {
        None => talk(&root),
        Some("serve") => serve(&root, &socket),
        Some("call") => call(&socket, &rest),
        Some("fuzz") => run_fuzz(&root, &map, games, seconds, seed),
        Some("runs") => sim::Data::load(&root)
            .and_then(|d| {
                let plan = bot::Plan { weapon, skill, games, seed, minutes: 75.0, night, give, rams, slams, stays, safe, record, keep };
                bot::runs(Arc::new(d), &plan, &root.join("reports"))
            })
            .map(|v| {
                println!("{}", serde_json::to_string_pretty(&v).unwrap());
                v["faults"] == 0 && v["stuck"] == 0
            }),
        Some("rows") => rows::make(&root, &rest, out.as_deref()),
        Some("recordings") => rows::list(&root, &rest),
        Some("replay") => replays(&root, &rest, story),
        Some("plan") => plans(&root, &rest),
        Some("bench") => bench(&root, &map),
        _ => {
            println!("{USAGE}");
            Ok(true)
        }
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

/// The nearest folder with data/ in it, going up from here or from the program.
fn find_root() -> PathBuf {
    let starts = [std::env::current_dir().ok(), std::env::current_exe().ok()];
    for s in starts.into_iter().flatten() {
        if let Some(d) = s.ancestors().find(|d| d.join("data/movement.toml").exists()) {
            return d.into();
        }
    }
    ".".into()
}

fn talk(root: &Path) -> Result<bool, String> {
    let host = Host::new(root.into())?;
    let mut out = std::io::stdout().lock();
    let say = |out: &mut dyn Write, v: Value| writeln!(out, "{v}").and_then(|_| out.flush());
    say(&mut out, json!({ "ready": true, "help": "send {\"op\":\"help\"}" })).map_err(|e| e.to_string())?;
    for line in std::io::stdin().lock().lines().map_while(Result::ok).filter(|l| !l.trim().is_empty()) {
        if say(&mut out, host.answer(&line)).is_err() {
            break;
        }
    }
    Ok(true)
}

#[cfg(unix)]
fn serve(root: &Path, socket: &Path) -> Result<bool, String> {
    use std::io::BufReader;
    use std::os::unix::net::{UnixListener, UnixStream};
    if UnixStream::connect(socket).is_ok() {
        return Err(format!("already running at {}", socket.display()));
    }
    let _ = std::fs::remove_file(socket);
    let host = Arc::new(Host::new(root.into())?);
    let listener = UnixListener::bind(socket).map_err(|e| format!("{}: {e}", socket.display()))?;
    println!("{}", json!({ "ready": true, "socket": socket }));
    for c in listener.incoming().flatten() {
        let host = host.clone();
        std::thread::spawn(move || {
            let Ok(read) = c.try_clone() else { return };
            let mut write = c;
            for line in BufReader::new(read).lines().map_while(Result::ok).filter(|l| !l.trim().is_empty()) {
                if writeln!(write, "{}", host.answer(&line)).is_err() {
                    return;
                }
            }
        });
    }
    Ok(true)
}

#[cfg(unix)]
fn call(socket: &Path, lines: &[String]) -> Result<bool, String> {
    let mut c = std::os::unix::net::UnixStream::connect(socket)
        .map_err(|e| format!("nothing is running at {} ({e}). Start `headless serve` first", socket.display()))?;
    let mut read = std::io::BufReader::new(c.try_clone().map_err(|e| e.to_string())?);
    let mut good = true;
    for l in lines {
        writeln!(c, "{}", l.replace('\n', " ")).map_err(|e| e.to_string())?;
        let mut a = String::new();
        read.read_line(&mut a).map_err(|e| e.to_string())?;
        good &= !a.starts_with("{\"error\"");
        print!("{a}");
    }
    Ok(good)
}

#[cfg(not(unix))]
fn serve(_: &Path, _: &Path) -> Result<bool, String> {
    Err("serve needs Linux or macOS for now. Without arguments, headless talks on stdin and stdout anywhere".into())
}
#[cfg(not(unix))]
fn call(_: &Path, _: &[String]) -> Result<bool, String> {
    serve(Path::new(""), Path::new(""))
}

fn run_fuzz(root: &Path, map: &str, games: usize, seconds: f32, seed: u64) -> Result<bool, String> {
    let data = Arc::new(sim::Data::load(root)?);
    let v = fuzz::fuzz(data, map, games, seconds, seed, &root.join("reports"))?;
    println!("{}", serde_json::to_string_pretty(&v).unwrap());
    Ok(v["faults"] == 0)
}

fn replays(root: &Path, files: &[String], story: bool) -> Result<bool, String> {
    let data = Arc::new(sim::Data::load(root)?);
    let mut good = true;
    for f in files {
        let bytes = std::fs::read(f).map_err(|e| format!("{f}: {e}"))?;
        let (_, rec) = Replay::read(&bytes).map_err(|e| format!("{f}: {e}"))?;
        let mut fault = None;
        let end = rec.play(data.clone(), |s| {
            for e in s.events.iter().filter(|_| story) {
                use sim::Event::*;
                if matches!(e, Room { .. } | Wave | Cards | Took { .. } | Door { .. } | Grew { .. } | Left | Teeth { .. } | Neighbour { .. } | Pulled | Cleared | Over { .. } | Lap { .. } | Harmed { .. } | Fell | Ram { .. } | Crash { .. }) {
                    println!("{:7.2}  {}", s.seconds(), serde_json::to_string(e).unwrap_or_default());
                }
            }
            match s.check() {
            Ok(()) => true,
            Err(e) => {
                fault = Some(e);
                false
            }
            }
        })?;
        good &= fault.is_none();
        println!(
            "{}",
            json!({ "file": f, "ticks": end.tick, "fault": fault, "at": game::round3(end.player.pos),
                    "best_lap": end.lap.best.map(|t| t as f32 * sim::DT), "fingerprint": format!("{:016x}", end.fingerprint()) })
        );
    }
    Ok(good)
}

/// A plan is a list of requests, each with an optional `expect` that the answer has to match.
fn plans(root: &Path, files: &[String]) -> Result<bool, String> {
    let results = search::each(files.len(), |i| plan(root, &files[i]));
    let mut good = true;
    for (f, r) in files.iter().zip(results) {
        match r {
            Ok(n) => println!("ok    {f} ({n} checks)"),
            Err(e) => {
                good = false;
                println!("FAIL  {f}: {e}");
            }
        }
    }
    Ok(good)
}

fn plan(root: &Path, file: &str) -> Result<usize, String> {
    let text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
    let list: Vec<Value> = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let host = Host::new(root.into())?;
    let mut checks = 0;
    for (i, mut ask) in list.into_iter().enumerate() {
        let expect = ask.as_object_mut().and_then(|o| o.remove("expect"));
        if let Some(o) = ask.as_object_mut() {
            o.remove("about");
        }
        let got = host.answer(&ask.to_string());
        if let Some(e) = got.get("error") {
            return Err(format!("request {i}: {e}"));
        }
        for (path, want) in expect.iter().filter_map(|e| e.as_object()).flatten() {
            checks += 1;
            let v = got.pointer(path).unwrap_or(&Value::Null);
            // [low, high] is a range, anything else has to be equal.
            let fine = match want.as_array().map(|a| a.as_slice()) {
                Some([a, b]) if a.is_number() => {
                    v.as_f64().is_some_and(|v| v >= a.as_f64().unwrap() && v <= b.as_f64().unwrap_or(f64::MAX))
                }
                _ => v == want,
            };
            if !fine {
                return Err(format!("request {i}: {path} is {v}, expected {want}"));
            }
        }
    }
    Ok(checks)
}

fn bench(root: &Path, map: &str) -> Result<bool, String> {
    let data = Arc::new(sim::Data::load(root)?);
    for crowd in [0u32, 60, 200] {
        let ticks = 120 * 60;
        let from = std::time::Instant::now();
        let n = search::threads();
        let ok = search::each(n, |i| {
            let mut g = game::Game::new(data.clone(), map, i as u64)?;
            g.tick(&[sim::Command::Crowd(crowd)])?;
            for t in 0..ticks {
                g.hands = sim::Input { z: 1.0, yaw: t as f32 * 0.01, buttons: (t / 40 % 4) as u8, ..Default::default() };
                g.tick(&[])?;
            }
            Ok::<_, String>(())
        });
        ok.into_iter().collect::<Result<Vec<_>, _>>()?;
        let took = from.elapsed().as_secs_f32();
        let each = took / ticks as f32 * 1e6;
        println!(
            "{crowd:>3} extra enemies: {n} games at once, each {:.0} times real speed, {:.0} together. One tick takes {each:.1} microseconds",
            60.0 / took,
            60.0 * n as f32 / took
        );
    }
    Ok(true)
}
