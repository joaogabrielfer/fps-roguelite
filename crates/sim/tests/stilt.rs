//! The Stilt Walker: it stabs from above with a warning, trips the way it is pushed, crushes what it lands on,
//! and every weapon can finish it.

use sim::data::BlowKind;
use sim::enemy::Enemy;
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

/// Until it lies there, or half a second longer than that should take.
fn fallen(s: &mut Sim, id: u32) -> bool {
    for _ in 0..HZ {
        go(s, 1.0 / HZ as f32, 0);
        if s.enemy(id).unwrap().tip.is_some_and(|t| t.landed) {
            return true;
        }
    }
    false
}

#[test]
fn what_the_whip_catches_falls_where_you_pull_it_and_crushes_who_is_there() {
    let mut s = with("whip");
    (s.player.yaw, s.player.pitch) = (0.0, 0.0);
    let id = stilt(&mut s, 4.0);
    s.enemy_mut(id).unwrap().health = 500.0;
    // A crack alone doesn't trip it.
    go(&mut s, 0.6, Input::ATTACK);
    assert!(s.enemy(id).unwrap().health < 500.0 && s.enemy(id).unwrap().tip.is_none(), "it stands");
    go(&mut s, 0.6, 0);
    let mid = s.enemy(id).unwrap().pos + Vec3::Y * 2.0;
    face(&mut s, mid);
    go(&mut s, 0.4, Input::SECOND);
    assert!(s.enemy(id).unwrap().grabbed, "caught");
    // Pulled to the right.
    (s.player.yaw, s.player.pitch) = (s.player.yaw - 0.9, 0.0);
    let way = sim::look_dir(s.player.yaw, 0.0);
    go(&mut s, 0.1, Input::SECOND);
    let from = s.enemy(id).unwrap().pos;
    let ids = [way * 2.5, -way * 2.5].map(|by| {
        let other = put(&mut s, "dummy", 0.0, 0.0);
        let e = s.enemy_mut(other).unwrap();
        (e.pos, e.health) = (Vec3::new(from.x + by.x, 0.05, from.z + by.z), 500.0);
        e.home = e.pos;
        other
    });
    assert!(fallen(&mut s, id), "it came down");
    assert!(s.enemy(id).unwrap().tip.unwrap().dir.dot(way) > 0.8, "the way it was pulled: {:?} and {way:?}", s.enemy(id).unwrap().tip);
    assert!(s.enemy(ids[0]).unwrap().health < 500.0, "who stood there is under it");
    assert_eq!(s.enemy(ids[1]).unwrap().health, 500.0, "and nobody on the other side");
    // It stays there for a while.
    go(&mut s, 2.0, 0);
    assert!(s.enemy(id).unwrap().tip.unwrap().landed && s.enemy(id).unwrap().alive());
}

#[test]
fn a_punch_a_kick_a_slide_and_a_blast_trip_it_and_nothing_makes_it_fly() {
    for weapon in ["gauntlets", "shotgun"] {
        let mut s = with(weapon);
        (s.player.yaw, s.player.pitch) = (0.0, 0.0);
        let id = stilt(&mut s, 2.0);
        s.enemy_mut(id).unwrap().health = 500.0;
        go(&mut s, 0.25, if weapon == "shotgun" { Input::SECOND } else { Input::ATTACK });
        assert!(s.enemy(id).unwrap().tip.is_some(), "{weapon} did not trip it");
        assert!(s.enemy(id).unwrap().tip.unwrap().dir.z < -0.7, "{weapon}: away from you");
    }
    let mut s = with("whip");
    (s.player.yaw, s.player.pitch) = (0.0, 0.0);
    let id = stilt(&mut s, 5.5);
    s.enemy_mut(id).unwrap().health = 500.0;
    for t in 0..HZ + HZ / 2 {
        s.step(&Input { z: 1.0, yaw: 0.0, buttons: if t > HZ / 2 { Input::SLIDE } else { 0 }, ..Default::default() }, &[]);
        assert!(s.enemy(id).unwrap().pos.y < 0.6, "it never flies");
    }
    assert!(s.enemy(id).unwrap().tip.is_some(), "a slide into it tripped it");
    let mut s = with("whip");
    let id = stilt(&mut s, 5.0);
    s.enemy_mut(id).unwrap().health = 500.0;
    let at = s.enemy(id).unwrap().pos;
    sim::run::blast(&mut s, at + Vec3::new(1.0, 1.0, 0.0), 4.0, 5.0);
    assert!(fallen(&mut s, id) && s.enemy(id).unwrap().pos.distance(at) < 1.5, "a blast too, and it stays where it was");
}

#[test]
fn it_is_hit_where_it_lies() {
    let mut s = with("revolver");
    let id = stilt(&mut s, 5.0);
    let e = s.enemy_mut(id).unwrap();
    (e.health, e.down) = (500.0, 1.0);
    e.vel = Vec3::X * 3.0;
    assert!(fallen(&mut s, id));
    let d = s.data.enemies["stilt_walker"].clone();
    let e = s.enemy(id).unwrap().clone();
    let along = |at: Vec3| sim::weapon::targets_on_line(std::slice::from_ref(&e), &s.data, at + Vec3::Y * 5.0, Vec3::NEG_Y, 20.0, 0.05).len();
    assert_eq!(along(e.pos + Vec3::X * 3.4), 1, "its head is far to the side now");
    assert_eq!(along(e.pos - Vec3::X * 1.2), 0);
    let through = |y: f32| sim::weapon::targets_on_line(std::slice::from_ref(&e), &s.data, e.pos + Vec3::new(0.0, y, 5.0), Vec3::NEG_Z, 20.0, 0.05).len();
    assert_eq!((through(3.0), through(0.3)), (0, 1), "and nobody stands there any more");
    assert!(e.middle(&d).y < 1.0);
}

#[test]
fn under_it_you_are_hurt_as_much_as_from_the_stab() {
    let mut s = Sim::new(data(), "grey_room", 3).unwrap();
    s.step(&Input::default(), &[Command::Run("whip".into()), Command::Visit("long_stairs".into())]);
    sim::run::empty(&mut s);
    go(&mut s, 1.0, 0);
    s.enemies.clear();
    let mut e = Enemy::new(2000, "stilt_walker", &s.data.enemies["stilt_walker"], s.player.pos + Vec3::X * 2.0, 0.0);
    (e.on_ground, e.down, e.vel) = (true, 1.0, Vec3::NEG_X * 3.0);
    s.enemies.push(e);
    let harm: f32 = go(&mut s, 1.0, 0).iter().filter_map(|e| if let Event::Harmed { damage, .. } = e { Some(*damage) } else { None }).sum();
    assert!(harm > 5.0 && harm < 35.0, "{harm}");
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
                let mid = e.middle(&s.data.enemies["stilt_walker"]);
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

#[test]
fn on_a_ledge_right_above_it_you_are_not_safe() {
    // Two places where a night once stood still, because it waited down there and never did anything.
    for (me, it) in [((1.92, 5.36, 2.49), (1.63, 2.8, 1.12)), ((-12.96, 9.33, -21.56), (-13.72, 5.61, -21.72))] {
        let mut s = Sim::new(data(), "grey_room", 3).unwrap();
        s.step(&Input::default(), &[Command::Run("whip".into()), Command::Visit("long_stairs".into()), Command::Safe(true)]);
        sim::run::empty(&mut s);
        s.enemies.clear();
        s.player.pos = Vec3::new(me.0, me.1 + 0.02, me.2);
        s.player.vel = Vec3::ZERO;
        let mut e = Enemy::new(2000, "stilt_walker", &s.data.enemies["stilt_walker"], Vec3::new(it.0, it.1 + 0.02, it.2), 0.0);
        e.on_ground = true;
        s.enemies.push(e);
        let warned = (0..HZ * 8).any(|_| {
            s.step(&Input { yaw: s.player.yaw, ..Default::default() }, &[]);
            s.events.iter().any(|e| matches!(e, Event::Warn { enemy: 2000, .. }))
        });
        assert!(warned, "it never did anything, you at {me:?}");
    }
}

#[test]
fn the_last_one_still_attacks_somebody_at_its_feet() {
    let mut s = Sim::new(data(), "grey_room", 3).unwrap();
    s.step(&Input::default(), &[Command::Run("whip".into()), Command::Visit("grey_room".into()), Command::Safe(true)]);
    sim::run::empty(&mut s);
    s.enemies.clear();
    let mut e = Enemy::new(2000, "stilt_walker", &s.data.enemies["stilt_walker"], s.player.pos + Vec3::new(0.0, 0.02, -1.3), 0.0);
    e.on_ground = true;
    s.enemies.push(e);
    let warned = (0..HZ * 5).any(|_| {
        s.step(&Input { yaw: s.player.yaw, ..Default::default() }, &[]);
        s.events.iter().any(|e| matches!(e, Event::Warn { enemy: 2000, .. }))
    });
    assert!(warned, "it only stood there");
}

#[test]
fn it_gets_up_again_and_comes_for_you() {
    // In a run, or nobody attacks.
    let mut s = Sim::new(data(), "grey_room", 3).unwrap();
    s.step(&Input::default(), &[Command::Run("whip".into()), Command::Visit("grey_room".into()), Command::Safe(true)]);
    sim::run::empty(&mut s);
    s.enemies.clear();
    let id = stilt(&mut s, 5.0);
    let at = s.enemy(id).unwrap().pos;
    sim::run::blast(&mut s, at + Vec3::new(1.0, 1.0, 0.0), 4.0, 5.0);
    assert!(fallen(&mut s, id));
    let mut up = 0;
    while s.enemy(id).unwrap().tip.is_some() && up < HZ * 8 {
        go(&mut s, sim::DT, 0);
        up += 1;
    }
    let up = up as f32 / HZ as f32;
    assert!((2.5..5.0).contains(&up), "on its feet after {up} s");
    let events = go(&mut s, 5.0, 0);
    assert!(events.iter().any(|e| matches!(e, Event::Warn { enemy, .. } if *enemy == id)), "and it attacks again");
}

#[test]
fn on_a_hill_it_lies_along_the_hill() {
    // Up the ramp of the Long Stairs, where a whole night once ended with six of them lying inside of the steps.
    let mut s = Sim::new(data(), "grey_room", 3).unwrap();
    s.step(&Input::default(), &[Command::Run("whip".into()), Command::Visit("long_stairs".into()), Command::Safe(true)]);
    sim::run::empty(&mut s);
    s.enemies.clear();
    let def = s.data.enemies["stilt_walker"].clone();
    for way in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
        let (_, from) = s.solid.ray(Vec3::new(5.7, 6.5, 3.8), Vec3::NEG_Y, 6.0);
        assert!(from.is_some());
        let at = Vec3::new(5.7, 6.5 - s.solid.ray(Vec3::new(5.7, 6.5, 3.8), Vec3::NEG_Y, 6.0).0 + 0.02, 3.8);
        s.enemies.clear();
        let mut e = Enemy::new(2000, "stilt_walker", &def, at, 0.0);
        (e.on_ground, e.thrown, e.vel) = (true, true, way * 5.0);
        s.enemies.push(e);
        assert!(fallen(&mut s, 2000));
        let e = s.enemy(2000).unwrap();
        for k in [0.5, 0.75, 1.0] {
            let p = e.pos + e.up(&def) * def.height * k;
            let over = s.solid.ray(p + Vec3::Y * 2.0, Vec3::NEG_Y, 8.0).0 - 2.0;
            assert!(over > -0.25, "{way}: {k} of the way up it is {over} m over the ground");
        }
    }
}
