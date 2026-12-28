//! The three new pieces: Flayed Kite, Bone Stilts and Pallbearers.

use sim::enemy::Enemy;
use sim::gifts::Thing;
use sim::run::Run;
use sim::{Command, Data, Event, HZ, Input, Sim, Vec3};
use std::path::Path;
use std::sync::Arc;

fn data() -> Arc<Data> {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    Arc::new(Data::from_table(Data::load(root).unwrap().raw, vec![]).unwrap())
}
fn the(s: &Sim) -> &Run {
    s.run.as_ref().unwrap()
}
/// The open stretch of the grey room, on these, up in the air.
fn open(items: &[&str]) -> Sim {
    let mut s = Sim::new(data(), "grey_room", 3).unwrap();
    s.enemies.clear();
    let mut todo: Vec<Command> = items.iter().map(|i| Command::Try { what: Thing::Item(i.to_string()), rank: 0 }).collect();
    todo.push(Command::Safe(true));
    s.step(&Input::default(), &todo);
    (s.player.pos, s.player.vel, s.player.yaw) = (Vec3::new(-80.0, 0.0, 45.0), Vec3::ZERO, 0.0);
    go(&mut s, 0.1, 0, 0.0);
    s
}
fn go(s: &mut Sim, seconds: f32, buttons: u8, pitch: f32) -> Vec<Event> {
    let mut all = vec![];
    for _ in 0..(seconds * HZ as f32).round() as u32 {
        s.step(&Input { yaw: s.player.yaw, pitch, buttons, ..Default::default() }, &[]);
        s.check().unwrap();
        all.extend(s.events.clone());
    }
    all
}
fn put(s: &mut Sim, kind: &str, at: Vec3) -> u32 {
    let id = 1000 + s.enemies.len() as u32;
    s.enemies.push(Enemy::new(id, kind, &s.data.enemies[kind], at, 0.0));
    s.enemies.last_mut().unwrap().health = 9999.0;
    id
}
fn has(e: &[Event], f: impl Fn(&Event) -> bool) -> bool {
    e.iter().any(f)
}

#[test]
fn flayed_kite_glides_only_while_falling_and_diving_is_fast_and_pulling_up_costs_it() {
    let mut s = open(&["flayed_kite"]);
    // Going up with jump held doesn't open it.
    (s.player.pos.y, s.player.peak, s.player.on_ground, s.player.since_ground) = (20.0, 20.0, false, 9.0);
    s.player.vel = Vec3::new(0.0, 8.0, 0.0);
    go(&mut s, 0.1, Input::JUMP, 0.0);
    assert!(!the(&s).glide.gliding);
    // Once falling it opens and slows the fall.
    let e = go(&mut s, 0.4, Input::JUMP, 0.0);
    assert!(e.is_empty() || e.iter().all(|e| !matches!(e, Event::Slam)), "{e:?}");
    assert!(the(&s).glide.gliding);
    let cold = open(&["flayed_kite"]);
    let mut plain = open(&[]);
    for (sim, kite) in [(&mut plain, false), (&mut s, true)] {
        (sim.player.pos, sim.player.vel, sim.player.peak, sim.player.on_ground, sim.player.yaw, sim.player.since_ground) = (Vec3::new(-80.0, 25.0, 45.0), Vec3::new(0.0, -2.0, -10.0), 25.0, false, 0.0, 9.0);
        go(sim, 0.7, Input::JUMP, 0.0);
        if kite {
            assert!(sim.player.vel.y > -10.0, "the kite slows the fall: {}", sim.player.vel.y);
        }
    }
    assert!(s.player.pos.y > plain.player.pos.y + 1.0, "kite {} m, without {} m", s.player.pos.y, plain.player.pos.y);

    // Look down: faster. Look up: it costs speed and rises.
    let run = |pitch: f32| {
        let mut s = cold.clone();
        (s.player.pos, s.player.vel, s.player.peak, s.player.on_ground, s.player.since_ground) = (Vec3::new(-80.0, 30.0, 45.0), Vec3::new(0.0, -2.0, -10.0), 30.0, false, 9.0);
        go(&mut s, 0.6, Input::JUMP, pitch);
        (s.player.vel.length(), s.player.pos.y)
    };
    let (down_speed, down_y) = run(-1.1);
    let (level_speed, level_y) = run(0.0);
    let (up_speed, up_y) = run(1.1);
    assert!(down_speed > level_speed && level_speed > up_speed, "{down_speed} {level_speed} {up_speed}");
    assert!(up_speed < 9.0 && down_speed > 12.0, "{down_speed} {up_speed}");
    assert!(up_y > level_y && level_y > down_y, "{up_y} {level_y} {down_y}");
    assert!(up_y <= 30.0 + 1e-3, "height from nothing: {up_y}");

    // It never goes up by itself, and always comes down.
    let mut s = open(&["flayed_kite"]);
    (s.player.pos, s.player.vel, s.player.peak, s.player.on_ground, s.player.since_ground) = (Vec3::new(-80.0, 12.0, 45.0), Vec3::new(0.0, 0.0, -4.0), 12.0, false, 9.0);
    let mut highest = s.player.pos.y;
    let mut landed = false;
    for _ in 0..(20.0 * HZ as f32) as u32 {
        s.step(&Input { yaw: s.player.yaw, pitch: 1.4, buttons: Input::JUMP, ..Default::default() }, &[]);
        s.check().unwrap();
        highest = highest.max(s.player.pos.y);
        if s.player.on_ground {
            landed = true;
            break;
        }
    }
    assert!(landed, "still in the air at {:?}", s.player.pos);
    assert!(highest <= 12.0 + 1e-3, "climbed to {highest}");

    // Holding Ctrl closes the kite and becomes a slam.
    let mut s = open(&["flayed_kite"]);
    (s.player.pos, s.player.vel, s.player.peak, s.player.on_ground, s.player.since_ground) = (Vec3::new(-80.0, 20.0, 45.0), Vec3::new(0.0, -3.0, -5.0), 20.0, false, 9.0);
    go(&mut s, 0.25, Input::JUMP, 0.0);
    assert!(the(&s).glide.gliding && !s.player.slamming);
    let e = go(&mut s, 0.05, Input::JUMP | Input::SLIDE, 0.0);
    assert!(has(&e, |e| matches!(e, Event::Slam)), "{e:?}");
    assert!(s.player.slamming && !the(&s).glide.gliding);
}

#[test]
fn flayed_kite_hits_harder_from_the_air() {
    let mut s = open(&["flayed_kite"]);
    let id = put(&mut s, "dummy", Vec3::new(-80.0, 0.0, 40.0));
    let mut hit = |air: bool| {
        s.player.on_ground = !air;
        s.rng = sim::Rng::new(11);
        sim::run::worth(&mut s, id, 100.0).0
    };
    let ground = hit(false);
    let air = hit(true);
    assert!((air / ground - 1.1).abs() < 0.01, "ground {ground}, air {air}");
}

#[test]
fn bone_stilts_make_you_taller_step_over_low_walls_end_sliding_and_double_slams() {
    let mut s = open(&["bone_stilts"]);
    let plain = open(&[]);
    assert!(s.player.eye(&s.data.movement).y > plain.player.eye(&plain.data.movement).y + 0.5);
    assert!(s.player.half(&s.data.movement).y > plain.player.half(&plain.data.movement).y + 0.25);
    assert!(s.movement().body.step >= 0.9);
    let plain_safe = plain.run.as_ref().is_some_and(|r| r.ankles_safe());
    assert!(the(&s).ankles_safe() && !plain_safe);

    // No sliding on the ground.
    s.player.pos = Vec3::new(-80.0, 0.0, 45.0);
    s.player.vel = Vec3::ZERO;
    let e = go(&mut s, 0.5, Input::SLIDE, 0.0);
    assert!(!s.player.sliding && !s.player.low, "{:?}", e);

    // A low wall stops you without them, and they step over it.
    let over = |stilt: bool| {
        let mut raw = data().raw.clone();
        let low: toml::Table = toml::from_str("id = \"low_wall\"\nat = [-80.0, 0.0, 20.0]\nsize = [4.0, 0.9, 2.0]\nlook = \"block\"").unwrap();
        raw.get_mut("maps").unwrap().get_mut("grey_room").unwrap().as_table_mut().unwrap().get_mut("box").unwrap().as_array_mut().unwrap().push(toml::Value::Table(low));
        let mut s = Sim::new(Arc::new(Data::from_table(raw, vec![]).unwrap()), "grey_room", 3).unwrap();
        s.enemies.clear();
        if stilt {
            s.step(&Input::default(), &[Command::Try { what: Thing::Item("bone_stilts".into()), rank: 0 }]);
        }
        s.step(&Input::default(), &[Command::Safe(true)]);
        (s.player.pos, s.player.vel, s.player.yaw) = (Vec3::new(-80.0, 0.0, 26.0), Vec3::ZERO, 0.0);
        for _ in 0..HZ {
            s.step(&Input { yaw: 0.0, z: 1.0, ..Default::default() }, &[]);
            s.check().unwrap();
        }
        s.player.pos.z
    };
    let (walked, stepped) = (over(false), over(true));
    assert!(walked > 21.0, "walked through a low wall without them: {walked}");
    assert!(stepped < 19.5, "didn't step over the low wall: {stepped}");

    // Slams are twice as hard.
    let slam_hit = |stilt: bool| {
        let mut s = open(if stilt { &["bone_stilts"] } else { &[] });
        let id = put(&mut s, "dummy", Vec3::new(-80.0, 0.0, 45.0));
        s.enemy_mut(id).unwrap().act = sim::enemy::Act::Rest(9.0);
        (s.player.pos, s.player.vel, s.player.on_ground, s.player.since_ground) = (Vec3::new(-80.0, 4.0, 45.0), Vec3::new(0.0, -8.0, 0.0), false, 9.0);
        let before = s.enemy(id).unwrap().health;
        for _ in 0..HZ {
            s.step(&Input { yaw: 0.0, buttons: Input::SLIDE, ..Default::default() }, &[]);
            s.check().unwrap();
        }
        before - s.enemy(id).unwrap().health
    };
    let (normal, hard) = (slam_hit(false), slam_hit(true));
    assert!(normal > 0.0 && (hard / normal - 2.0).abs() < 0.05, "{normal} vs {hard}");
}

#[test]
fn bone_stilts_never_go_together_with_greased_soles() {
    let mut s = open(&["greased_soles"]);
    s.step(&Input::default(), &[Command::Try { what: Thing::Item("bone_stilts".into()), rank: 0 }]);
    assert!(the(&s).item("bone_stilts") && !the(&s).item("greased_soles"));
    s.step(&Input::default(), &[Command::Try { what: Thing::Item("greased_soles".into()), rank: 0 }]);
    assert!(the(&s).item("greased_soles") && !the(&s).item("bone_stilts"));
}

#[test]
fn pallbearers_do_nothing_in_an_empty_street() {
    let mut s = open(&["pallbearers"]);
    (s.player.pos, s.player.vel, s.player.on_ground, s.player.since_ground) = (Vec3::new(-80.0, 3.0, 45.0), Vec3::new(0.0, -4.0, 0.0), false, 9.0);
    let e = go(&mut s, 1.0, Input::SLIDE, 0.0);
    assert!(!has(&e, |e| matches!(e, Event::Carried { .. })));
    assert!(the(&s).glide.carry.is_none());
}

#[test]
fn pallbearers_carry_you_over_people_and_more_people_go_further() {
    let ride = |people: usize| {
        let mut s = open(&["pallbearers"]);
        s.player.pos = Vec3::new(-80.0, 5.0, 45.0);
        let id = put(&mut s, "dummy", Vec3::new(-80.0, 0.0, 45.0));
        s.enemy_mut(id).unwrap().act = sim::enemy::Act::Rest(9.0);
        for i in 1..people {
            let at = Vec3::new(-80.0 + (i as f32) * 1.2, 0.0, 45.0 - (i as f32) * 0.3);
            let e = put(&mut s, "dummy", at);
            s.enemy_mut(e).unwrap().act = sim::enemy::Act::Rest(9.0);
        }
        s.player.vel = Vec3::new(0.0, -8.0, 0.0);
        (s.player.on_ground, s.player.since_ground) = (false, 9.0);
        let mut carried = false;
        let mut high = 0.0f32;
        let mut start = 0.0f32;
        let mut went = 0.0f32;
        for _ in 0..(3.0 * HZ as f32) as u32 {
            s.step(&Input { yaw: 0.0, buttons: Input::SLIDE, ..Default::default() }, &[]);
            s.check().unwrap();
            if s.events.iter().any(|e| matches!(e, Event::Carried { .. })) && !carried {
                carried = true;
                start = s.player.pos.z;
                high = s.player.pos.y;
            }
            if carried {
                high = high.max(s.player.pos.y);
                went = went.max((start - s.player.pos.z).abs());
            }
            if carried && the(&s).glide.carry.is_none() {
                break;
            }
        }
        assert!(carried, "{people}: never carried");
        assert!(high > 1.8, "{people}: carried only at {high} m");
        (went, s)
    };
    let (one, _) = ride(1);
    let (four, _) = ride(4);
    assert!(one > 1.0, "one person carried you {one} m");
    assert!(four > one * 2.5, "one carried {one} m, four carried {four} m");

    // Jump gets you off the crowd.
    let mut s = open(&["pallbearers"]);
    s.player.pos = Vec3::new(-80.0, 5.0, 45.0);
    let id = put(&mut s, "dummy", Vec3::new(-80.0, 0.0, 45.0));
    s.enemy_mut(id).unwrap().act = sim::enemy::Act::Rest(9.0);
    s.player.vel = Vec3::new(0.0, -8.0, 0.0);
    (s.player.on_ground, s.player.since_ground) = (false, 9.0);
    for _ in 0..(1.0 * HZ as f32) as u32 {
        s.step(&Input { yaw: 0.0, buttons: Input::SLIDE, ..Default::default() }, &[]);
        if the(&s).glide.carry.is_some() {
            break;
        }
    }
    assert!(the(&s).glide.carry.is_some());
    let e = go(&mut s, 0.05, Input::SLIDE | Input::JUMP, 0.0);
    assert!(has(&e, |e| matches!(e, Event::Jump { .. })), "{e:?}");
    assert!(the(&s).glide.carry.is_none() && s.player.vel.y > 0.0);

    // Without Ctrl held, landing on people doesn't carry you.
    let mut s = open(&["pallbearers"]);
    s.player.pos = Vec3::new(-80.0, 5.0, 45.0);
    let id = put(&mut s, "dummy", Vec3::new(-80.0, 0.0, 45.0));
    s.enemy_mut(id).unwrap().act = sim::enemy::Act::Rest(9.0);
    s.player.vel = Vec3::new(0.0, -8.0, 0.0);
    (s.player.on_ground, s.player.since_ground) = (false, 9.0);
    let e = go(&mut s, 0.8, 0, 0.0);
    assert!(!has(&e, |e| matches!(e, Event::Carried { .. })));
}
