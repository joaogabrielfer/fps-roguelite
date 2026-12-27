//! Recordings as tables: what the player could see and what the hands did, 20 times a second. For training a small player.
//! Every number is measured from the player and turned with the view, so the same moment looks the same in every street.

use crate::search::each;
use serde_json::json;
use sim::enemy::Act;
use sim::player::flat;
use sim::replay::{About, Replay};
use sim::run::Phase;
use sim::{Data, Event, HZ, Input, Sim, Vec3, angle_diff, look_dir};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Steps of the rules for one row.
pub const EVERY: u32 = HZ / 20;
const ENEMIES: usize = 12;
const BALLS: usize = 4;
const RAYS: usize = 16;
const EDGES: usize = 8;
/// Nothing is further away than this.
const FAR: f32 = 40.0;
const BUTTONS: [(&str, u8); 8] = [
    ("jump", Input::JUMP),
    ("slide", Input::SLIDE),
    ("attack", Input::ATTACK),
    ("second", Input::SECOND),
    ("reload", Input::RELOAD),
    ("gear", Input::GEAR),
    ("gear2", Input::GEAR2),
    ("burn", Input::BURN),
];

/// The names of all columns. `see` and `table` fill them in this order.
pub fn names() -> Vec<String> {
    let mut n: Vec<String> = [
        "vel_right", "vel_up", "vel_ahead", "pitch", "on_ground", "sliding", "slamming", "low", "above_ground", "health", "candle", "burning",
        "whip", "shotgun", "revolver", "loaded", "most_loaded", "cooldown", "reloading", "holding", "bloom",
        "fight", "clear", "room", "level", "boss", "alive", "exit_right", "exit_up", "exit_ahead", "ghost", "ghost_right", "ghost_ahead",
    ]
    .map(String::from)
    .to_vec();
    n.extend((0..RAYS).map(|i| format!("wall_{}", i * 360 / RAYS)));
    n.extend((0..EDGES).map(|i| format!("floor_{}", i * 360 / EDGES)));
    for i in 0..ENEMIES {
        n.extend(["there", "kind", "right", "up", "ahead", "vel_right", "vel_up", "vel_ahead", "seen", "health", "winding", "rushing", "lying", "wide", "tall"].map(|k| format!("enemy{i}_{k}")));
    }
    for i in 0..BALLS {
        n.extend(["there", "right", "up", "ahead", "vel_right", "vel_up", "vel_ahead"].map(|k| format!("ball{i}_{k}")));
    }
    n.extend(["do_right", "do_ahead", "do_turn", "do_pitch"].map(String::from));
    n.extend(BUTTONS.map(|b| format!("do_{}", b.0)));
    n.extend(["got_damage", "got_kills", "got_hurt", "gauntlets"].map(String::from));
    n
}

/// What the player sees and knows right now.
pub fn see(s: &Sim, kinds: &BTreeMap<String, f32>, out: &mut Vec<f32>) {
    let (p, m) = (&s.player, &s.data.movement);
    let Some(run) = &s.run else { return };
    let ahead = look_dir(p.yaw, 0.0);
    let right = Vec3::new(-ahead.z, 0.0, ahead.x);
    let eye = p.eye(m);
    let turned = |v: Vec3| [v.dot(right), v.y, v.dot(ahead)];
    let yes = |b: bool| b as u8 as f32;
    out.extend(turned(p.vel));
    let below = s.solid.trace(p.middle(m), Vec3::NEG_Y * FAR, p.half(m)).t * FAR;
    out.extend([p.pitch, yes(p.on_ground), yes(p.sliding), yes(p.slamming), yes(p.low), below, run.health / run.most_health, run.wax, yes(run.flame.burning)]);
    let a = &s.arms;
    out.extend(["whip", "shotgun", "revolver"].map(|w| yes(a.weapon == w)));
    out.extend([a.loaded as f32, run.gear.magazine as f32, a.cooldown, a.reloading, yes(a.holding.is_some()), a.six.bloom]);
    let mut near: Vec<_> = s.enemies.iter().filter(|e| e.alive() && !e.calm()).collect();
    near.sort_by(|a, b| a.pos.distance_squared(p.pos).total_cmp(&b.pos.distance_squared(p.pos)).then(a.id.cmp(&b.id)));
    let clear = run.phase == Phase::Clear;
    out.extend([yes(run.phase == Phase::Fight), yes(clear), run.room as f32, run.level as f32, yes(run.boss.is_some()), near.len() as f32]);
    let exit = s.map_def().room.iter().flat_map(|r| &r.exit).map(|x| x.at - p.pos).min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
    out.extend(exit.filter(|_| clear).map_or([0.0; 3], turned));
    out.extend(run.neighbour.map_or([0.0; 3], |n| {
        let v = turned(n.at - p.pos);
        [1.0, v[0], v[2]]
    }));
    // Walls all around from straight ahead to the right, and how far down the floor is 3 m away.
    let round = |i: usize, of: usize| look_dir(p.yaw - i as f32 / of as f32 * std::f32::consts::TAU, 0.0);
    out.extend((0..RAYS).map(|i| s.solid.ray(eye, round(i, RAYS), FAR).0));
    out.extend((0..EDGES).map(|i| s.solid.ray(eye + round(i, EDGES) * 3.0, Vec3::NEG_Y, FAR).0));
    for i in 0..ENEMIES {
        let Some(e) = near.get(i) else {
            out.extend([0.0; 15]);
            continue;
        };
        let d = &s.data.enemies[&e.kind];
        let to = e.middle(d) - eye;
        out.extend([1.0, kinds[&e.kind]]);
        out.extend(turned(to));
        out.extend(turned(e.vel));
        let seen = s.solid.ray(eye, to.normalize_or_zero(), to.length()).1.is_none();
        let wind = if let Act::Wind(t) = e.act { t.max(0.01) } else { 0.0 };
        out.extend([yes(seen), e.health, wind, yes(matches!(e.act, Act::Rush { .. })), yes(e.down > 0.0), d.width, d.height]);
    }
    let mut balls: Vec<_> = s.balls.iter().collect();
    balls.sort_by(|a, b| flat(a.at - p.pos).length().total_cmp(&flat(b.at - p.pos).length()));
    for i in 0..BALLS {
        let Some(b) = balls.get(i) else {
            out.extend([0.0; 7]);
            continue;
        };
        out.push(1.0);
        out.extend(turned(b.at - eye));
        out.extend(turned(b.vel));
    }
}

pub fn kinds(data: &Data) -> BTreeMap<String, f32> {
    data.enemies.keys().enumerate().map(|(i, k)| (k.clone(), i as f32 + 1.0)).collect()
}

/// Plays one back and writes down a row for every moment in which the hands had something to do.
fn table(data: Arc<Data>, about: Option<&About>, rec: &Replay) -> Result<(Vec<f32>, usize), String> {
    let wide = names().len();
    let kinds = kinds(&data);
    let mut s = Sim::new(data, &rec.map, rec.seed)?;
    let (mut out, mut rows) = (vec![], 0);
    // The row being filled: where it starts, the view it started with, steps so far, the stick, buttons, and what came of it.
    let (mut open, mut from, mut n) = (None::<usize>, (0.0f32, 0.0f32), 0u32);
    let (mut stick, mut held, mut got) = ((0.0f32, 0.0f32), [0.0f32; 8], [0.0f32; 3]);
    let mut gauntlets = 0.0f32;
    for r in &rec.runs {
        for i in 0..r.ticks {
            let playing = s.run.as_ref().is_some_and(|r| matches!(r.phase, Phase::Fight | Phase::Clear) && !r.waits());
            if open.is_none() && playing {
                open = Some(out.len());
                see(&s, &kinds, &mut out);
                (from, n, stick, held, got) = ((s.player.yaw, s.player.pitch), 0, (0.0, 0.0), [0.0; 8], [0.0; 3]);
                gauntlets = (s.arms.weapon == "gauntlets") as u8 as f32;
            }
            s.step(&r.input, if i == 0 { &r.commands } else { &[] });
            let Some(start) = open else { continue };
            n += 1;
            (stick.0, stick.1) = (stick.0 + r.input.x, stick.1 + r.input.z);
            for (h, b) in held.iter_mut().zip(BUTTONS) {
                *h += (r.input.buttons & b.1 != 0) as u8 as f32;
            }
            let mut moved = false;
            for e in &s.events {
                match e {
                    Event::Hit { damage, .. } => got[0] += damage,
                    Event::Kill { .. } => got[1] += 1.0,
                    Event::Harmed { damage, .. } => got[2] += damage,
                    Event::Room { .. } => moved = true,
                    _ => {}
                }
            }
            if moved {
                // Another street, and a view that nobody turned.
                out.truncate(start);
                open = None;
            } else if n == EVERY {
                let k = EVERY as f32;
                out.extend([stick.0 / k, stick.1 / k, angle_diff(r.input.yaw, from.0), r.input.pitch - from.1]);
                out.extend(held.map(|h| h / k));
                out.extend(got);
                out.push(gauntlets);
                debug_assert_eq!(out.len(), start + wide);
                (open, rows) = (None, rows + 1);
            }
        }
    }
    out.truncate(rows * wide);
    if let Some(a) = about.filter(|a| !a.fingerprint.is_empty()) {
        let now = format!("{:016x}", s.fingerprint());
        if now != a.fingerprint {
            return Err(format!("it ends in another game now ({now} instead of {}), so it was left out", a.fingerprint));
        }
    }
    Ok((out, rows))
}

/// A table of 32-bit numbers that `numpy.load` reads.
fn npy(rows: usize, wide: usize, all: &[f32]) -> Vec<u8> {
    let mut head = format!("{{'descr': '<f4', 'fortran_order': False, 'shape': ({rows}, {wide}), }}");
    while (10 + head.len() + 1) % 64 != 0 {
        head.push(' ');
    }
    head.push('\n');
    let mut out = b"\x93NUMPY\x01\x00".to_vec();
    out.extend((head.len() as u16).to_le_bytes());
    out.extend(head.bytes());
    out.extend(all.iter().flat_map(|f| f.to_le_bytes()));
    out
}

/// All recordings in these files and folders.
fn find(from: &[String]) -> Result<Vec<PathBuf>, String> {
    let mut all = vec![];
    for f in from {
        let p = Path::new(f);
        if p.is_dir() {
            let dir = std::fs::read_dir(p).map_err(|e| format!("{f}: {e}"))?;
            all.extend(dir.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "run" || x == "json")));
        } else {
            all.push(p.into());
        }
    }
    all.sort();
    if all.is_empty() { Err("no recordings there".into()) } else { Ok(all) }
}

fn read(p: &Path) -> Result<(Option<About>, Replay), String> {
    std::fs::read(p).map_err(|e| e.to_string()).and_then(|b| Replay::read(&b))
}

pub fn make(root: &Path, from: &[String], out: Option<&Path>) -> Result<bool, String> {
    let out = out.ok_or("rows wants --out DIR")?;
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let data = Arc::new(Data::load(root)?);
    let all = find(from)?;
    let wide = names().len();
    let done = each(all.len(), |i| {
        let p = &all[i];
        let one = || {
            let (about, rec) = read(p)?;
            if let Some(a) = about.as_ref().filter(|a| !a.fits(&data)) {
                return Err(format!("made with other rules or numbers (after commit {})", a.commit));
            }
            let (t, rows) = table(data.clone(), about.as_ref(), &rec)?;
            let name = p.file_stem().unwrap_or_default().to_string_lossy();
            std::fs::write(out.join(format!("{name}.npy")), npy(rows, wide, &t)).map_err(|e| e.to_string())?;
            Ok(rows)
        };
        one().map_err(|e: String| format!("{}: {e}", p.display()))
    });
    let about = json!({ "columns": names(), "rows_a_second": HZ / EVERY, "enemy_kinds": kinds(&data), "rules": sim::replay::RULES,
        "note": "Up to the first do_ it is what the player saw, do_ is what the hands did in the time after it, got_ is what came of that." });
    std::fs::write(out.join("columns.json"), serde_json::to_string_pretty(&about).unwrap()).map_err(|e| e.to_string())?;
    let bad: Vec<&String> = done.iter().filter_map(|d| d.as_ref().err()).collect();
    let rows: usize = done.iter().filter_map(|d| d.as_ref().ok()).sum();
    println!("{}", serde_json::to_string_pretty(&json!({ "tables": done.len() - bad.len(), "rows": rows, "hours": crate::game::r2(rows as f32 / 20.0 / 3600.0), "columns": wide, "left_out": bad.len(), "why": bad.iter().take(8).collect::<Vec<_>>() })).unwrap());
    Ok(bad.is_empty())
}

/// What there is: who played, with what, for how long, and whether it still plays back the same.
pub fn list(root: &Path, from: &[String]) -> Result<bool, String> {
    let data = Data::load(root)?;
    let all = find(from)?;
    let mut by: BTreeMap<(String, String), (u32, u32, f32, u64)> = BTreeMap::new();
    let mut bad = vec![];
    for p in &all {
        match read(p) {
            Ok((Some(a), _)) => {
                let e = by.entry((a.by.clone(), a.weapon.clone())).or_default();
                (e.0, e.1, e.2, e.3) = (e.0 + 1, e.1 + a.fits(&data) as u32, e.2 + a.seconds / 3600.0, e.3 + p.metadata().map_or(0, |m| m.len()));
            }
            Ok((None, _)) => {}
            Err(e) => bad.push(format!("{}: {e}", p.display())),
        }
    }
    let list: Vec<_> = by.iter().map(|((who, w), e)| json!({ "by": who, "weapon": w, "runs": e.0, "still_play_the_same": e.1, "hours": crate::game::r2(e.2), "megabytes": crate::game::r1(e.3 as f32 / 1e6) })).collect();
    println!("{}", serde_json::to_string_pretty(&json!({ "recordings": list, "broken": bad })).unwrap());
    Ok(bad.is_empty())
}
