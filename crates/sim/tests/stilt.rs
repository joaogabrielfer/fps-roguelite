//! The Stilt Walker: it stabs from above with a warning, trips the way it is pushed, crushes what it lands on,
//! and every weapon can finish it.

use sim::data::BlowKind;
use sim::enemy::Enemy;
use sim::world::Hurt;
use sim::{Command, Data, Event, HZ, Input, Sim, Vec3};
use std::path::Path;
use std::sync::Arc;

fn data() -> Arc<Data> {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    Arc::new(Data::from_table(Data::load(root).unwrap().raw, vec![]).unwrap())
}

fn with(weapon: &str) -> Sim {
    let mut s = Sim::new(data(), "grey_room", 3).unwrap();
    s.enemies.clear();
    s.step(&Input::default(), &[Command::Weapon(weapon.into())]);
    // Out on the free floor.
    s.player.pos = Vec3::new(0.0, 0.05, 14.0);
    s.player.vel = Vec3::ZERO;
    go(&mut s, 0.2, 0);
    s
}

fn go(s: &mut Sim, seconds: f32, buttons: u8) -> Vec<Event> {
    let mut all = vec![];
    for _ in 0..(seconds * HZ as f32).round() as u32 {
        s.step(&Input { yaw: s.player.yaw, pitch: s.player.pitch, buttons, ..Default::default() }, &[]);
        s.check().unwrap();
        all.extend(s.events.clone());
    }
    all
}

fn face(s: &mut Sim, at: Vec3) {
    let eye = s.player.eye(&s.data.movement);
    (s.player.yaw, s.player.pitch) = sim::angles_to(at - eye);
}

/// Puts a Stilt Walker (and maybe something else) in front of you, on the ground.
fn put(s: &mut Sim, kind: &str, ahead: f32, side: f32) -> u32 {
    let id = 1000 + s.enemies.len() as u32;
    let look = sim::look_dir(s.player.yaw, 0.0);
    let at = s.player.pos + look * ahead + Vec3::new(-look.z, 0.0, look.x) * side;
    let mut e = Enemy::new(id, kind, &s.data.enemies[kind], at, 0.0);
    e.on_ground = true;
    s.enemies.push(e);
    id
}

fn stilt(s: &mut Sim, ahead: f32) -> u32 {
    let id = put(s, "stilt_walker", ahead, 0.0);
    s.enemy_mut(id).unwrap().health = 70.0;
    face(s, s.enemy(id).unwrap().pos + Vec3::Y * 2.0);
    id
}

fn hurt(s: &mut Sim, id: u32, h: Hurt) {
    s.hurt(id, h);
}

#[test]
fn a_whip_hit_trips_it_and_it_falls_the_way_pushed_crushing_who_is_there() {
    let mut s = with("whip");
    s.player.yaw = 0.0;
    s.player.pitch = 0.0;
    let id = stilt(&mut s, 2.2);
    s.enemy_mut(id).unwrap().health = 500.0;
    let other = put(&mut s, "dummy", 4.6, 0.0);
    s.enemy_mut(other).unwrap().health = 500.0;
    let beside = put(&mut s, "dummy", 4.6, 3.0);
    s.enemy_mut(beside).unwrap().health = 500.0;
    let e = go(&mut s, 0.2, Input::ATTACK);
    assert!(e.iter().any(|e| matches!(e, Event::Hit { enemy, .. } if *enemy == id)), "{e:?}");
    assert!(s.enemy(id).unwrap().tip.is_some(), "the whip tripped it");
    assert!(s.enemy(id).unwrap().alive());
    go(&mut s, 0.7, 0);
    let a = s.enemy(id).unwrap();
    assert!(a.alive() && a.tip.is_some_and(|t| t.landed), "lying down");
    assert!(s.enemy(other).unwrap().health < 500.0, "it crushed the one in the way");
    assert_eq!(s.enemy(beside).unwrap().health, 500.0, "and not the one beside it");
    // Lying there it can be finished.
    hurt(&mut s, id, Hurt { damage: 1000.0, knock: true, ..Default::default() });
    assert!(!s.enemy(id).unwrap().alive());
}

#[test]
fn a_punch_and_a_kick_and_a_slide_all_trip_it() {
    for weapon in ["gauntlets", "shotgun"] {
        let mut s = with(weapon);
        s.player.yaw = 0.0;
        s.player.pitch = 0.0;
        let id = stilt(&mut s, 2.0);
        s.enemy_mut(id).unwrap().health = 500.0;
        let buttons = if weapon == "shotgun" { Input::SECOND } else { Input::ATTACK };
        let e = go(&mut s, 0.25, buttons);
        assert!(e.iter().any(|e| matches!(e, Event::Hit { enemy, .. } if *enemy == id)), "{weapon}: {e:?}");
        assert!(s.enemy(id).unwrap().tip.is_some(), "{weapon} did not trip it");
    }
    // A slide into the stilts trips it too.
    let mut s = with("whip");
    s.player.yaw = 0.0;
    s.player.pitch = 0.0;
    let id = stilt(&mut s, 5.5);
    s.enemy_mut(id).unwrap().health = 500.0;
    // Build up running speed, then slide into it.
    for _ in 0..HZ / 2 {
        s.step(&Input { z: 1.0, yaw: 0.0, ..Default::default() }, &[]);
    }
    let mut tripped = false;
    for _ in 0..HZ {
        s.step(&Input { z: 1.0, yaw: 0.0, buttons: Input::SLIDE, ..Default::default() }, &[]);
        if s.enemy(id).is_none_or(|e| !e.alive()) {
            break;
        }
        if s.enemy(id).unwrap().tip.is_some() {
            tripped = true;
            break;
        }
    }
    assert!(tripped, "a slide into it tripped it");
}

#[test]
fn every_weapon_can_kill_it() {
    for weapon in ["whip", "shotgun", "revolver", "gauntlets"] {
        let mut s = with(weapon);
        s.player.yaw = 0.0;
        s.player.pitch = 0.0;
        let id = stilt(&mut s, 2.2);
        let mut killed = false;
        for i in 0..HZ * 12 {
            let buttons = if weapon == "revolver" {
                if i % 24 < 2 { Input::RELOAD } else if i % 24 == 8 { Input::ATTACK } else { 0 }
            } else if i % 30 < 2 {
                Input::ATTACK
            } else {
                0
            };
            // Keep aiming at the middle, even once it is lying.
            if let Some(e) = s.enemy(id) {
                let mid = e.pos + Vec3::Y * 1.2;
                face(&mut s, mid);
            }
            go(&mut s, 1.0 / HZ as f32, buttons);
            if s.enemy(id).is_none_or(|e| !e.alive()) {
                killed = true;
                break;
            }
        }
        assert!(killed, "{weapon} could not kill a Stilt Walker");
    }
}

#[test]
fn it_stabs_from_above_with_a_warning_at_least_half_a_second_before() {
    let mut s = Sim::new(data(), "grey_room", 3).unwrap();
    s.step(&Input::default(), &[Command::Run("whip".into()), Command::Visit("long_stairs".into())]);
    sim::run::empty(&mut s);
    s.enemies.clear();
    // Settle in the room.
    for _ in 0..HZ {
        s.step(&Input { yaw: s.player.yaw, ..Default::default() }, &[]);
    }
    s.enemies.clear();
    let look = sim::look_dir(s.player.yaw, 0.0);
    let at = s.player.pos + look * 2.6;
    let id = 2000;
    let mut e = Enemy::new(id, "stilt_walker", &s.data.enemies["stilt_walker"], at, 0.0);
    e.on_ground = true;
    s.enemies.push(e);
    let mut warned = None;
    let mut swung = None;
    let mut harm = false;
    for tick in 0..HZ * 3 {
        s.step(&Input { yaw: s.player.yaw, ..Default::default() }, &[]);
        for event in &s.events {
            match event {
                Event::Warn { enemy, what: BlowKind::Stab, .. } if *enemy == id && warned.is_none() => warned = Some(tick),
                Event::Swing { enemy, .. } if *enemy == id && warned.is_some() && swung.is_none() => swung = Some(tick),
                Event::Harmed { .. } => harm = true,
                _ => {}
            }
        }
    }
    let warned = warned.expect("the stab had a warning");
    let swung = swung.expect("the stab came down");
    assert!(swung - warned >= HZ / 2, "the warning came only {} ticks before", swung - warned);
    assert!(harm, "the stab hurt when it came down");
}

#[test]
fn long_stairs_has_stilt_walkers_and_no_latecomers() {
    let d = data();
    let waves = &d.maps["long_stairs"].room.as_ref().unwrap().wave;
    assert!(waves.iter().any(|w| w.who.get("stilt_walker").copied().unwrap_or(0) > 0));
    assert!(waves.iter().all(|w| !w.who.contains_key("latecomer")));
}

#[test]
fn it_steps_over_a_low_wall_to_get_to_you() {
    // A small wall between us, on a map made for the test.
    let mut raw = data().raw.clone();
    let maps = raw.get_mut("maps").unwrap().as_table_mut().unwrap();
    let map: toml::Table = r#"
name = "wall"
floor = -50.0
spawn = { at = [0.0, 0.05, 0.0] }
[[box]]
at = [0.0, -1.0, 0.0]
size = [30.0, 1.0, 60.0]
[[box]]
at = [0.0, 0.0, -3.0]
size = [8.0, 1.4, 0.4]
[room]
"#.parse().unwrap();
    maps.insert("wall".into(), toml::Value::Table(map));
    let d = Arc::new(Data::from_table(raw, vec![]).unwrap());
    let mut s = Sim::new(d, "grey_room", 3).unwrap();
    s.step(&Input::default(), &[Command::Run("whip".into()), Command::Visit("wall".into()), Command::Safe(true)]);
    s.enemies.clear();
    // On the far side of the wall, out of reach.
    let id = 3000;
    let mut e = Enemy::new(id, "stilt_walker", &s.data.enemies["stilt_walker"], Vec3::new(0.0, 0.05, -6.0), 0.0);
    e.on_ground = true;
    s.enemies.push(e);
    let mut warned = false;
    for _ in 0..HZ * 8 {
        s.step(&Input { yaw: s.player.yaw, ..Default::default() }, &[]);
        if s.events.iter().any(|e| matches!(e, Event::Warn { enemy, .. } if *enemy == id)) {
            warned = true;
            break;
        }
    }
    assert!(warned, "it came over the wall to you");
}
