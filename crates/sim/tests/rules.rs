//! Each test is one sentence from DESIGN.md, checked by playing.

use sim::gifts::Thing;
use sim::replay::{Ghost, Replay};
use sim::world::Timed;
use sim::{Command, Data, Event, HZ, Input, Sim, Vec3};
use std::path::Path;
use std::sync::Arc;

fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

/// The real numbers, on a small map made for the test. Mods are left out.
fn game(map: &str) -> Sim {
    let mut raw = Data::load(root()).unwrap().raw;
    let maps = raw.get_mut("maps").unwrap().as_table_mut().unwrap();
    maps.insert("test".into(), toml::Value::Table(map.parse().unwrap()));
    Sim::new(Arc::new(Data::from_table(raw, vec![]).unwrap()), "test", 1).unwrap()
}

const FLAT: &str = r#"
name = "flat"
floor = -50.0
spawn = { at = [0.0, 0.05, 0.0] }
[[box]]
at = [0.0, -1.0, 0.0]
size = [400.0, 1.0, 2000.0]
"#;

fn run(s: &mut Sim, seconds: f32, z: f32, buttons: u8) -> Vec<Event> {
    let mut all = vec![];
    for _ in 0..(seconds * HZ as f32).round() as u32 {
        s.step(&Input { z, buttons, ..Default::default() }, &[]);
        s.check().unwrap();
        all.extend(s.events.clone());
    }
    all
}

/// Falls from `height` at running speed and presses `button` that many ticks before (+) or after (-) landing.
fn land(height: f32, button: u8, before: i32, hold: bool) -> (Sim, Vec<Event>) {
    let drop = |s: &mut Sim| {
        s.player.pos.y = height;
        s.player.peak = height;
        s.player.vel = Vec3::new(0.0, 0.0, -s.data.movement.run.speed);
    };
    let mut probe = game(FLAT);
    drop(&mut probe);
    let mut n = 0;
    while !probe.player.on_ground {
        run(&mut probe, 1.0 / HZ as f32, 1.0, 0);
        n += 1;
    }
    let mut s = game(FLAT);
    drop(&mut s);
    let mut all = vec![];
    for t in 1..n + 40 {
        let on = if hold { t >= n - before } else { t >= n - before && t < n - before + 6 };
        all.extend(run(&mut s, 1.0 / HZ as f32, 1.0, if on { button } else { 0 }));
        if t == n + 24 {
            break;
        }
    }
    (s, all)
}

#[test]
fn running_reaches_its_speed_and_stops() {
    let mut s = game(FLAT);
    run(&mut s, 0.5, 1.0, 0);
    let speed = s.data.movement.run.speed;
    assert!((s.player.speed() - speed).abs() < 0.05, "{}", s.player.speed());
    run(&mut s, 0.4, 0.0, 0);
    assert!(s.player.speed() < 0.01);
}

#[test]
fn a_jump_keeps_speed_and_a_slide_jump_goes_higher() {
    let height = |slide: bool| {
        let mut s = game(FLAT);
        run(&mut s, 0.5, 1.0, 0);
        if slide {
            run(&mut s, 0.1, 1.0, Input::SLIDE);
        }
        let v = s.player.speed();
        let b = if slide { Input::SLIDE } else { 0 };
        let mut top = 0.0f32;
        run(&mut s, 0.02, 1.0, b | Input::JUMP);
        assert!(s.player.speed() > v - 0.3 && s.player.speed() < v + 2.5);
        for _ in 0..HZ {
            run(&mut s, 1.0 / HZ as f32, 1.0, b);
            top = top.max(s.player.pos.y);
            if s.player.on_ground {
                break;
            }
        }
        top
    };
    let (jump, slide) = (height(false), height(true));
    assert!((1.4..1.7).contains(&jump), "{jump}");
    assert!((2.8..3.2).contains(&slide), "{slide}");
}

#[test]
fn the_slide_boost_only_works_below_a_certain_speed() {
    let mut s = game(FLAT);
    run(&mut s, 0.5, 1.0, 0);
    run(&mut s, 0.02, 1.0, Input::SLIDE);
    let m = s.data.movement.clone();
    assert!(s.player.speed() > m.run.speed + m.slide.boost * 0.8);
    let mut top = 0.0f32;
    // Hammering the button doesn't add up.
    for _ in 0..20 {
        run(&mut s, 0.05, 1.0, Input::SLIDE);
        run(&mut s, 0.2, 1.0, 0);
        top = top.max(s.player.speed());
    }
    assert!(top <= m.slide.boost_below + 0.01, "{top}");
}

#[test]
fn holding_slide_turns_part_of_the_fall_into_speed_and_timing_it_turns_more() {
    let plain = land(12.0, 0, 0, false).0.player.speed();
    let held = land(12.0, Input::SLIDE, 60, true).0;
    // Pressed again just before the ground, without a slam from up high.
    let (perfect, events) = land(12.0, Input::SLIDE, 4, true);
    let run = perfect.data.movement.run.speed;
    assert!(plain < run + 0.2, "{plain}");
    assert!(held.player.speed() > run + 1.5, "{}", held.player.speed());
    assert!(perfect.player.speed() > held.player.speed() + 1.0, "{} {}", perfect.player.speed(), held.player.speed());
    assert!(events.iter().any(|e| matches!(e, Event::Timing { what: Timed::Slide, good: true, ms } if *ms <= 0.0)));
}

#[test]
fn slightly_late_still_counts_and_too_late_is_reported() {
    let (s, e) = land(12.0, Input::SLIDE, -10, true);
    assert!(e.iter().any(|e| matches!(e, Event::Timing { good: true, ms, .. } if *ms > 0.0)), "{e:?}");
    assert!(s.player.speed() > s.data.movement.run.speed + 2.5);
    let (_, e) = land(12.0, Input::SLIDE, -20, true);
    assert!(e.iter().any(|e| matches!(e, Event::Timing { good: false, ms, .. } if *ms > 120.0)), "{e:?}");
}

#[test]
fn jumping_as_you_land_turns_the_fall_into_height() {
    let (_, e) = land(12.0, Input::JUMP, 5, false);
    assert!(e.iter().any(|e| matches!(e, Event::Jump { perfect: true, .. })), "{e:?}");
    let (_, e) = land(12.0, Input::JUMP, 30, false);
    assert!(!e.iter().any(|e| matches!(e, Event::Jump { .. })), "{e:?}");
}

#[test]
fn a_landing_is_only_spent_once() {
    // A perfect slide and then a jump right away: speed, or height, not both.
    let mut s = game(FLAT);
    s.player.pos.y = 12.0;
    s.player.peak = 12.0;
    s.player.vel.z = -10.0;
    while !s.player.on_ground {
        let near = s.player.pos.y < 1.5;
        run(&mut s, 1.0 / HZ as f32, 1.0, if near { Input::SLIDE } else { 0 });
    }
    let e = run(&mut s, 0.02, 1.0, Input::SLIDE | Input::JUMP);
    assert!(e.iter().any(|e| matches!(e, Event::Jump { perfect: false, from_slide: true })), "{e:?}");
}

#[test]
fn steering_in_the_air_never_adds_speed() {
    let mut s = game(FLAT);
    s.player.pos.y = 60.0;
    s.player.vel = Vec3::new(0.0, 0.0, -25.0);
    let mut yaw = 0.0;
    let mut turned = 0.0f32;
    for t in 0..HZ * 2 {
        yaw += if t % 80 < 40 { 0.03 } else { -0.03 };
        s.step(&Input { x: if t % 80 < 40 { -1.0 } else { 1.0 }, z: 1.0, yaw, ..Default::default() }, &[]);
        assert!(s.player.speed() <= 25.01);
        turned = turned.max(s.player.vel.x.abs());
    }
    assert!(turned > 4.0);
}

#[test]
fn the_soft_cap_makes_each_gain_smaller() {
    let mut s = game(FLAT);
    let m = s.data.movement.clone();
    let mut last = f32::MAX;
    for _ in 0..30 {
        let g = s.player.gain(8.0, &m);
        assert!(g < last && g > 0.0);
        last = g;
    }
    assert!(s.player.speed() < m.run.soft_cap);
}

const HILL: &str = r#"
name = "hill"
floor = -50.0
spawn = { at = [0.0, 0.05, 0.0] }
[[box]]
at = [0.0, -1.0, 0.0]
size = [400.0, 1.0, 2000.0]
[[ramp]]
at = [0.0, 0.0, -20.0]
size = [20.0, 8.0, 20.0]
up = "-z"
[[box]]
at = [0.0, 0.0, -35.0]
size = [20.0, 8.0, 10.0]
[[ramp]]
at = [0.0, 0.0, -60.0]
size = [20.0, 8.0, 40.0]
up = "+z"
"#;

#[test]
fn slopes_speed_you_up_and_launch_you() {
    let mut s = game(HILL);
    s.player.vel.z = -30.0;
    let mut e = vec![];
    while s.player.pos.z > -32.0 {
        e.extend(run(&mut s, 1.0 / HZ as f32, 1.0, Input::SLIDE));
    }
    assert!(e.contains(&Event::LeftGround), "never left the ground, {} {}", s.player.pos, s.player.vel);
    assert!(s.player.pos.y > 8.1, "{}", s.player.pos.y);

    // Walking pace: stays on the ground all the way over the top.
    let mut s = game(HILL);
    let e = run(&mut s, 3.8, 1.0, 0);
    assert!(s.player.pos.z < -31.0 && !s.player.sliding);
    let _ = e;

    let slide = |b: u8| {
        let mut s = game(HILL);
        s.player.pos = Vec3::new(0.0, 7.9, -41.0);
        s.player.vel.z = -10.0;
        run(&mut s, 1.6, 1.0, b);
        s.player.speed()
    };
    assert!(slide(Input::SLIDE) > slide(0) + 3.0, "{} {}", slide(Input::SLIDE), slide(0));
}

/// Found by the headless search: 35 m/s from hopping in place on flat ground.
#[test]
fn a_slam_tapped_at_the_end_of_a_small_hop_is_not_a_long_fall() {
    let mut s = game(FLAT);
    run(&mut s, 0.5, 1.0, 0);
    let mut air = 0;
    let mut hops = 0;
    while hops < 6 {
        let b = if s.player.on_ground {
            air = 0;
            if s.player.held & Input::JUMP == 0 { Input::JUMP } else { 0 }
        } else {
            air += 1;
            if air > 70 { Input::SLIDE } else { 0 }
        };
        for e in run(&mut s, 1.0 / HZ as f32, 1.0, b) {
            if let Event::Land { fall, .. } = e {
                hops += 1;
                assert!(fall < 21.0, "{fall}");
            }
        }
    }
    assert!(s.player.speed() < 24.0, "{}", s.player.speed());
}

/// Rounding against a surface must not eat part of the movement.
#[test]
fn you_really_move_as_fast_as_the_speed_says_on_slopes_and_along_walls() {
    let check = |s: &mut Sim, yaw: f32, buttons: u8| {
        for _ in 0..60 {
            let (from, vel) = (s.player.pos, s.player.vel);
            s.step(&Input { z: 1.0, yaw, buttons, ..Default::default() }, &[]);
            // Coming down uses part of the step for the fall.
            if s.events.iter().any(|e| matches!(e, Event::Land { .. })) {
                continue;
            }
            let moved = (s.player.pos - from).length();
            let said = vel.length().min(s.player.vel.length()) * sim::DT;
            assert!(moved > said * 0.93, "moved {moved}, speed says {said}, at {}", s.player.pos);
        }
    };
    let mut s = game(HILL);
    s.player.pos = Vec3::new(0.0, 0.1, -9.0);
    s.player.vel.z = -20.0;
    run(&mut s, 0.1, 1.0, 0);
    check(&mut s, 0.0, 0);
    s.player.pos = Vec3::new(0.0, 7.0, -46.0);
    run(&mut s, 0.4, 1.0, 0);
    check(&mut s, 0.0, Input::SLIDE);
    let mut s = game(&format!("{FLAT}\n[[box]]\nat = [-3.0, 0.0, -50.0]\nsize = [2.0, 5.0, 100.0]\nyaw = 7.0\n"));
    run(&mut s, 1.5, 1.0, 0);
    check(&mut s, 0.5, 0);
}

#[test]
fn slamming_onto_an_enemy_bounces_you() {
    let mut s = game(&format!("{FLAT}\n[[enemy]]\nkind = \"dummy\"\nat = [0.0, 0.0, -3.0]\n"));
    s.player.pos = Vec3::new(0.0, 8.0, -3.0);
    let e = run(&mut s, 0.6, 0.0, Input::SLIDE);
    assert!(e.iter().any(|e| matches!(e, Event::Bounce { .. })), "{e:?}");
    assert!(s.player.vel.y > 0.0 || s.player.pos.y > 2.0);
    assert!(e.iter().any(|e| matches!(e, Event::Hit { .. })));
}

#[test]
fn low_steps_are_climbed_and_walls_stop_you() {
    let mut s = game(&format!(
        "{FLAT}\n[[box]]\nat = [0.0, 0.0, -6.0]\nsize = [10.0, 0.4, 6.0]\n[[box]]\nat = [0.0, 0.0, -14.0]\nsize = [10.0, 4.0, 4.0]\n"
    ));
    run(&mut s, 0.7, 1.0, 0);
    assert!((s.player.pos.y - 0.4).abs() < 0.05, "{}", s.player.pos);
    run(&mut s, 2.0, 1.0, 0);
    assert!((s.player.pos.z - -11.6).abs() < 0.05, "{}", s.player.pos);
}

#[test]
fn you_slide_under_low_things_and_dont_stand_up_inside_them() {
    let mut s = game(&format!("{FLAT}\n[[box]]\nat = [0.0, 1.2, -12.0]\nsize = [10.0, 3.0, 12.0]\n"));
    run(&mut s, 0.45, 1.0, 0);
    run(&mut s, 0.4, 1.0, Input::SLIDE);
    assert!(s.player.low);
    run(&mut s, 0.3, 1.0, 0);
    assert!(s.player.low && s.player.pos.z < -6.0, "{}", s.player.pos);
    run(&mut s, 4.0, 1.0, 0);
    assert!(!s.player.low && s.player.pos.z < -18.0, "{}", s.player.pos);
}

fn with_dummy(at: f32) -> Sim {
    game(&format!("{FLAT}\n[[enemy]]\nkind = \"dummy\"\nat = [0.0, 0.0, {at:.2}]\n"))
}

fn damage(e: &[Event]) -> f32 {
    e.iter().map(|e| if let Event::Hit { damage, .. } = e { *damage } else { 0.0 }).sum()
}

#[test]
fn the_tip_of_the_whip_hurts_most_and_up_close_it_is_weak() {
    let hit = |d: f32| damage(&run(&mut with_dummy(d), 0.2, 0.0, Input::ATTACK));
    assert_eq!(hit(-8.8), 70.0);
    assert_eq!(hit(-7.0), 70.0);
    assert_eq!(hit(-5.0), 28.0);
    assert!((hit(-1.5) - 16.8).abs() < 0.01);
    assert_eq!(hit(-10.5), 0.0);
}

#[test]
fn needle_doubles_only_the_strong_part_damage() {
    let hit = |parts: &[&str], d: f32| {
        let mut s = game(&format!("{FLAT}\n[[enemy]]\nkind = \"dummy\"\nat = [0.0, 0.0, {d:.2}]\n"));
        for p in parts {
            s.step(&Input::default(), &[Command::Try { what: Thing::Part((*p).into()), rank: 0 }]);
        }
        damage(&run(&mut s, 0.2, 0.0, Input::ATTACK))
    };
    assert_eq!(hit(&[], -8.8), 70.0);
    assert_eq!(hit(&["needle"], -8.8), 140.0);
    assert_eq!(hit(&["needle"], -5.0), 28.0);
    let two = |parts: &[&str]| {
        let mut s = game(&format!(
            "{FLAT}\n[[enemy]]\nkind = \"dummy\"\nat = [0.0, 0.0, -7.5]\n[[enemy]]\nkind = \"dummy\"\nat = [1.6, 0.0, -7.5]\n"
        ));
        for p in parts {
            s.step(&Input::default(), &[Command::Try { what: Thing::Part((*p).into()), rank: 0 }]);
        }
        damage(&run(&mut s, 0.2, 0.0, Input::ATTACK))
    };
    assert_eq!(two(&[]), 84.0);
    assert_eq!(two(&["needle"]), 154.0);
}

#[test]
fn a_crack_with_the_tip_also_hurts_those_next_to_it() {
    let two = |d: f32, side: f32| {
        let mut s = game(&format!(
            "{FLAT}\n[[enemy]]\nkind = \"dummy\"\nat = [0.0, 0.0, {d:.2}]\n[[enemy]]\nkind = \"dummy\"\nat = [{side:.2}, 0.0, {d:.2}]\n"
        ));
        damage(&run(&mut s, 0.2, 0.0, Input::ATTACK))
    };
    assert_eq!(two(-7.5, 1.6), 84.0);
    assert_eq!(two(-7.5, 3.5), 70.0);
    // Only the tip does it.
    assert_eq!(two(-4.5, 1.6), 28.0);
}

/// Turns by this many degrees over half a second while holding somebody, then lets go.
fn swing(degrees: f32, speed: f32, extra: &str) -> (Sim, Vec<Event>) {
    let mut s = game(&format!("{FLAT}\n[[enemy]]\nkind = \"dummy\"\nat = [0.0, 0.0, -6.0]\n{extra}"));
    choose(&mut s, "whip", "throw");
    let e = run(&mut s, 0.3, 0.0, Input::SECOND);
    assert!(e.iter().any(|e| matches!(e, Event::Caught { .. })), "{e:?}");
    for t in 1..=60 {
        let yaw = degrees.to_radians() * (t as f32 / 40.0).min(1.0);
        s.step(&Input { yaw, buttons: Input::SECOND, ..Default::default() }, &[]);
    }
    let yaw = degrees.to_radians();
    s.player.vel = sim::look_dir(yaw, 0.0) * speed;
    let mut all = vec![];
    for _ in 0..HZ {
        s.step(&Input { yaw, ..Default::default() }, &[]);
        all.extend(s.events.clone());
    }
    (s, all)
}

#[test]
fn the_whip_pulls_somebody_in_and_throws_them_where_you_look() {
    let mut s = with_dummy(-7.5);
    choose(&mut s, "whip", "throw");
    run(&mut s, 0.7, 0.0, Input::SECOND);
    assert!((s.enemies[0].pos.z + 3.6).abs() < 0.5, "{}", s.enemies[0].pos);
    // They come along when you turn, and fly that way: here to the left.
    let (s, _) = swing(90.0, 0.0, "");
    let at = s.enemies[0].pos;
    assert!(at.x < -6.5 && at.z.abs() < 2.0, "{at}");
}

fn choose(s: &mut Sim, weapon: &str, name: &str) {
    s.step(&Input::default(), &[Command::Second { weapon: weapon.into(), name: name.into() }]);
}

fn people(at: &[[f32; 2]]) -> String {
    let one = |p: &[f32; 2]| format!("[[enemy]]\nkind = \"dummy\"\nat = [{:.2}, 0.0, {:.2}]\n", p[0], p[1]);
    format!("{FLAT}\n{}", at.iter().map(one).collect::<String>())
}

#[test]
fn whoever_hangs_on_the_whip_knocks_over_those_you_swing_them_into() {
    // One ahead, and people on the left. A slow turn is a push, a fast one hurts.
    let turn = |seconds: f32| {
        let mut s = game(&people(&[[0.0, -6.0], [-4.4, -1.0], [-4.4, 1.0]]));
        choose(&mut s, "whip", "swing");
        run(&mut s, 0.4, 0.0, Input::SECOND);
        let mut all = vec![];
        let n = (seconds * HZ as f32) as u32;
        for t in 1..=n {
            let yaw = 3.0 * t as f32 / n as f32;
            s.step(&Input { yaw, buttons: Input::SECOND, ..Default::default() }, &[]);
            s.check().unwrap();
            all.extend(s.events.clone());
        }
        assert!(s.arms.holding.is_some());
        all
    };
    let of = |e: &[Event], who: u32| hits(e).iter().filter(|h| h.0 == who).map(|h| h.1).sum::<f32>();
    let (slow, fast) = (turn(2.5), turn(0.45));
    assert!(of(&fast, 2) > 12.0 && of(&fast, 3) > 12.0, "{:?}", hits(&fast));
    assert!(of(&slow, 2) < of(&fast, 2) * 0.6, "{:?}", hits(&slow));
    // It costs the one on the line much less.
    assert!(of(&fast, 1) < of(&fast, 2) + of(&fast, 3));
}

#[test]
fn a_yank_makes_you_both_meet_in_the_middle_and_they_fly_on() {
    let mut s = game(&people(&[[0.0, -11.0]]));
    choose(&mut s, "whip", "yank");
    let e = run(&mut s, 1.0, 0.0, Input::SECOND);
    let met = e.iter().find_map(|e| if let Event::Met { at, .. } = e { Some(at.z) } else { None }).expect("they never met");
    assert!((-8.5..-3.0).contains(&met), "{met}");
    assert!(s.enemies[0].pos.z < -13.0, "{}", s.enemies[0].pos);
}

#[test]
fn a_kick_sends_them_into_others_and_each_one_loads_a_shell() {
    let mut s = game(&people(&[[0.0, -2.2], [0.0, -6.0], [0.2, -7.4]]));
    s.step(&Input::default(), &[Command::Weapon("shotgun".into())]);
    run(&mut s, 0.5, 0.0, 0);
    s.arms.loaded = 2;
    let e = run(&mut s, 0.9, 0.0, Input::SECOND);
    let loads = e.iter().filter(|e| **e == Event::Loaded).count() as u32;
    assert!(loads >= 2 && s.arms.loaded == 2 + loads, "{loads}");
}

#[test]
fn a_run_up_makes_the_second_attack_hurt_more() {
    let kick = |speed: f32| {
        let mut s = game(&people(&[[0.0, -3.0]]));
        s.step(&Input::default(), &[Command::Weapon("shotgun".into())]);
        run(&mut s, 0.5, 0.0, 0);
        s.enemies[0].health = 999.0;
        s.player.vel = Vec3::new(0.0, 0.0, -speed);
        s.player.pos.z += speed * 0.05;
        let e = run(&mut s, 0.12, 0.0, Input::SECOND);
        e.iter().find_map(|e| if let Event::Hit { damage, .. } = e { Some(*damage) } else { None }).unwrap()
    };
    let (still, fast, silly) = (kick(0.0), kick(18.0), kick(40.0));
    assert!(fast > still * 1.7, "{still} {fast}");
    assert!(silly <= still * 3.3, "{silly}");
}

#[test]
fn a_firework_sticks_and_goes_off_later_or_when_they_die() {
    // No weapon has one now, but a mod can.
    let shoot = |health: f32| {
        let mut s = game(&people(&[[0.0, -9.0], [2.0, -9.0]]));
        let mut raw = s.data.raw.clone();
        let fire: toml::Table = "pellets = 1\nrange = 40.0\nthickness = 0.4\ndamage = 5.0\ncost = 1\nwindup = 0.05\ncooldown = 0.5\nfuse = 1.0\nblast = 3.8\nblast_damage = 34.0".parse().unwrap();
        raw["weapons"]["shotgun"]["others"].as_table_mut().unwrap().insert("firework".into(), fire.into());
        s.set_data(Arc::new(Data::from_table(raw, vec![]).unwrap())).unwrap();
        choose(&mut s, "shotgun", "firework");
        s.step(&Input::default(), &[Command::Weapon("shotgun".into())]);
        run(&mut s, 0.5, 0.0, 0);
        s.enemies[0].health = health;
        let mut at = None;
        for t in 0..2 * HZ {
            s.step(&Input { buttons: if t < 9 { Input::SECOND } else { 0 }, ..Default::default() }, &[]);
            if at.is_none() && s.events.iter().any(|e| matches!(e, Event::Burst { yours: true, .. })) {
                at = Some(t as f32 / HZ as f32);
                assert_eq!(hits(&s.events).iter().filter(|h| h.0 == 2 && h.1 > 30.0).count(), 1);
            }
        }
        at.expect("it never went off")
    };
    assert!((0.95..1.2).contains(&shoot(50.0)), "{}", shoot(50.0));
}

#[test]
fn hitting_many_at_once_never_makes_anyone_faster_than_the_limit() {
    let mut all = vec![];
    for i in 0..30 {
        all.push([(i % 6) as f32 * 0.7 - 1.7, -4.0 - (i / 6) as f32 * 0.8]);
    }
    let mut s = game(&people(&all));
    s.player.vel = Vec3::new(0.0, 0.0, -30.0);
    let most = s.data.movement.crash.most * 1.3;
    for _ in 0..2 * HZ {
        s.step(&Input { buttons: Input::SLIDE, ..Default::default() }, &[]);
        assert!(s.enemies.iter().all(|e| e.vel.length() < most), "{:?}", s.enemies.iter().map(|e| e.vel.length()).fold(0.0, f32::max));
    }
}

#[test]
fn grabbing_somebody_who_flies_ends_the_flight() {
    let wall = "[[box]]\nat = [0.0, 2.0, -9.0]\nsize = [10.0, 4.0, 1.0]\n";
    let mut s = game(&format!("{}{wall}", people(&[[0.0, -6.0]])));
    choose(&mut s, "whip", "swing");
    s.enemies[0].fling();
    s.enemies[0].vel = Vec3::new(0.0, 2.0, 0.0);
    run(&mut s, 0.2, 0.0, Input::SECOND);
    assert!(s.arms.holding.is_some());
    let e = run(&mut s, 2.0, 1.0, Input::SECOND);
    assert!(!e.iter().any(|e| matches!(e, Event::Crash { into: None, .. })), "{e:?}");
}

fn hits(e: &[Event]) -> Vec<(u32, f32)> {
    e.iter().filter_map(|e| if let Event::Hit { damage, enemy, .. } = e { Some((*enemy, *damage)) } else { None }).collect()
}

#[test]
fn a_throw_hurts_by_how_fast_they_fly_and_so_does_whoever_they_hit() {
    let two = "[[enemy]]\nkind = \"dummy\"\nat = [0.0, 0.0, -8.0]\n[[enemy]]\nkind = \"dummy\"\nat = [0.0, 0.0, -9.4]\n";
    let to = |speed: f32, id: u32| hits(&swing(0.0, speed, two).1).iter().filter(|h| h.0 == id).map(|h| h.1).sum::<f32>();
    // Standing still doesn't kill a Reveller, and hurts the one behind.
    assert!((10.0..24.0).contains(&to(0.0, 1)) && (8.0..24.0).contains(&to(0.0, 2)), "{} {}", to(0.0, 1), to(0.0, 2));
    // At speed it kills all three.
    for id in 1..=3 {
        assert!(to(20.0, id) > 26.0 && to(20.0, id) > to(0.0, id) * 1.6, "{id}: {} {}", to(20.0, id), to(0.0, id));
    }
}

#[test]
fn a_wall_hurts_the_one_you_throw_against_it() {
    let wall = "[[box]]\nat = [0.0, 2.0, -9.0]\nsize = [10.0, 4.0, 1.0]\n";
    let to = |speed: f32, extra: &str| hits(&swing(0.0, speed, extra).1).iter().map(|h| h.1).sum::<f32>();
    assert_eq!(to(0.0, ""), 7.0);
    assert!(to(0.0, wall) > 14.0 && to(18.0, wall) > to(0.0, wall) * 1.8, "{} {}", to(0.0, wall), to(18.0, wall));
}

/// Slides forward at this speed into somebody, with somebody else behind them and a bit to the side.
fn slide_into(speed: f32) -> (Sim, Vec<Event>) {
    let mut s = game(&format!("{FLAT}\n[[enemy]]\nkind = \"dummy\"\nat = [0.2, 0.0, -4.0]\n[[enemy]]\nkind = \"dummy\"\nat = [1.2, 0.0, -8.0]\n"));
    run(&mut s, 0.1, 0.0, 0);
    s.player.vel = Vec3::new(0.0, 0.0, -speed);
    let e = run(&mut s, 0.8, 0.0, Input::SLIDE);
    (s, e)
}

#[test]
fn sliding_into_people_knocks_them_into_each_other() {
    let rams = |e: &[Event]| e.iter().filter(|e| matches!(e, Event::Ram { .. })).count();
    let into = |e: &[Event]| e.iter().any(|e| matches!(e, Event::Crash { into: Some(2), .. }));
    let (s, e) = slide_into(20.0);
    assert!(rams(&e) >= 1 && into(&e), "{e:?}");
    assert!(s.player.speed() > 10.0);
    // Faster hurts more.
    let sum = |v: f32| damage(&slide_into(v).1);
    assert!(sum(26.0) > sum(16.0) + 10.0, "{} {}", sum(26.0), sum(16.0));
    // Only running isn't enough.
    let mut s = with_dummy(-3.0);
    assert_eq!(rams(&run(&mut s, 1.0, 1.0, 0)), 0);
}

#[test]
fn slamming_next_to_people_throws_them_outwards() {
    let from = |height: f32| {
        let mut s = game(&format!("{FLAT}\n[[enemy]]\nkind = \"dummy\"\nat = [2.4, 0.0, 0.0]\n"));
        s.player.pos.y = height;
        s.player.on_ground = false;
        let e = run(&mut s, 1.2, 0.0, Input::SLIDE);
        (s.enemies[0].pos.x, e.iter().any(|e| matches!(e, Event::Ram { .. })))
    };
    let (x, hit) = from(7.0);
    assert!(hit && x > 5.0, "{x}");
    assert!(!from(1.0).1);
}

/// Slam, jump, slam, jump used to climb to 8 metres and stay there.
#[test]
fn hopping_on_the_spot_wears_off_and_a_real_drop_does_not() {
    let mut s = game(FLAT);
    run(&mut s, 0.4, 1.0, 0);
    let mut tops = vec![];
    for _ in 0..6 {
        run(&mut s, 0.03, 1.0, Input::JUMP);
        while s.player.vel.y > 0.0 {
            run(&mut s, 1.0 / HZ as f32, 1.0, 0);
        }
        tops.push(s.player.pos.y);
        while !s.player.on_ground {
            run(&mut s, 1.0 / HZ as f32, 1.0, Input::SLIDE);
        }
    }
    assert!(tops[1..].iter().all(|t| *t < 5.0) && *tops.last().unwrap() < 2.6, "{tops:?}");
    assert!(s.player.speed() < s.data.movement.run.speed + 7.5, "{}", s.player.speed());
    // A slide in between makes it worth it again.
    run(&mut s, 0.6, 1.0, Input::SLIDE);
    assert_eq!(s.player.fresh, 1.0);
    // Falling off something always pays, however often.
    for _ in 0..3 {
        let (s, _) = land(6.0, Input::SLIDE, 4, true);
        assert_eq!(s.player.pays, 1.0);
    }
}

#[test]
fn cracking_the_floor_while_falling_gives_a_small_hop() {
    let mut s = game(FLAT);
    s.player.pos.y = 4.0;
    for _ in 0..40 {
        s.step(&Input { pitch: -1.4, ..Default::default() }, &[]);
    }
    for _ in 0..12 {
        s.step(&Input { pitch: -1.4, buttons: Input::ATTACK, ..Default::default() }, &[]);
        if s.events.contains(&Event::FloorHop) {
            assert!(s.player.vel.y > 0.0);
            return;
        }
    }
    panic!("no hop");
}

#[test]
fn the_shotgun_runs_out_and_reloads() {
    let mut s = game(FLAT);
    s.step(&Input::default(), &[Command::Weapon("shotgun".into())]);
    let e = run(&mut s, 6.0, 0.0, Input::ATTACK);
    let shots = e.iter().filter(|e| matches!(e, Event::Attack { .. })).count();
    assert!((7..=9).contains(&shots), "{shots}");
    assert!(e.contains(&Event::Reloaded));
}

// ---------- Found by the five testing agents on 2026-12-22 ----------

/// Jump and slide hammered together were faster than any well timed landing: 30 m/s for ever.
#[test]
fn hammering_jump_and_slide_is_no_faster_than_playing_well() {
    let mut s = game(FLAT);
    run(&mut s, 0.5, 1.0, 0);
    for _ in 0..60 {
        run(&mut s, 0.06, 1.0, Input::JUMP | Input::SLIDE);
        run(&mut s, 0.06, 1.0, 0);
    }
    assert!(s.player.speed() < 14.0, "{}", s.player.speed());
}

/// The same "perfect" gave 4.5 m or 2.7 m, depending on when you let go of slide.
#[test]
fn a_perfect_jump_after_a_slam_is_always_as_high() {
    let top = |late: u32| {
        let mut s = game(FLAT);
        run(&mut s, 0.4, 1.0, 0);
        run(&mut s, 0.3, 1.0, Input::SLIDE);
        run(&mut s, 0.03, 0.0, Input::SLIDE | Input::JUMP);
        while s.player.vel.y > 0.0 {
            run(&mut s, 1.0 / HZ as f32, 0.0, 0);
        }
        run(&mut s, 0.025, 0.0, Input::SLIDE);
        while !s.player.on_ground {
            run(&mut s, 1.0 / HZ as f32, 0.0, 0);
        }
        for _ in 0..late {
            run(&mut s, 1.0 / HZ as f32, 0.0, 0);
        }
        let e = run(&mut s, 0.03, 0.0, Input::JUMP);
        assert!(e.iter().any(|e| matches!(e, Event::Jump { perfect: true, .. })), "{late}: {e:?}");
        let mut top = 0.0f32;
        for _ in 0..HZ {
            run(&mut s, 1.0 / HZ as f32, 0.0, 0);
            top = top.max(s.player.pos.y);
        }
        top
    };
    let (early, late) = (top(0), top(11));
    assert!(early > 4.0 && (early - late).abs() < 0.2, "{early} {late}");
}

const WALLS: &str = r#"
[[box]]
at = [0.0, 0.0, -10.0]
size = [40.0, 12.0, 2.0]
[[box]]
at = [0.0, 0.0, 8.0]
size = [40.0, 12.0, 2.0]
"#;

#[test]
fn jumping_against_a_wall_kicks_you_off_it_once() {
    let mut s = game(&format!("{FLAT}{WALLS}"));
    run(&mut s, 0.4, 1.0, 0);
    s.player.vel.z = -16.0;
    run(&mut s, 0.03, 1.0, Input::JUMP);
    // Straight into it, and a moment too late.
    while s.player.vel.z < -5.0 {
        run(&mut s, 1.0 / HZ as f32, 1.0, 0);
        assert!(!s.player.on_ground, "{}", s.player.pos);
    }
    run(&mut s, 0.05, 1.0, 0);
    let e = run(&mut s, 0.02, 1.0, Input::JUMP);
    assert!(e.iter().any(|e| matches!(e, Event::WallKick { n, .. } if n.z > 0.9)), "{e:?}");
    assert!(s.player.vel.z > 12.0 && s.player.vel.y > 8.0, "{}", s.player.vel);
    // The same wall doesn't do it twice.
    s.player.pos.z = -8.55;
    s.player.pos.y = 3.0;
    s.player.vel = Vec3::ZERO;
    run(&mut s, 0.1, 0.0, 0);
    let e = run(&mut s, 0.02, 0.0, Input::JUMP);
    assert!(!e.iter().any(|e| matches!(e, Event::WallKick { .. })) && !s.player.on_ground);
}

/// Slides stopped and stuck halfway up a hill.
#[test]
fn a_slide_that_runs_out_on_a_hill_goes_back_down() {
    let mut s = game(HILL);
    s.player.pos = Vec3::new(0.0, 3.0, -17.0);
    run(&mut s, 0.3, 0.0, 0);
    let from = s.player.pos.y;
    run(&mut s, 2.2, 0.0, Input::SLIDE);
    assert!(s.player.pos.y < from - 0.5 && s.player.vel.z > 2.0, "{} {}", s.player.pos, s.player.vel);
}

#[test]
fn landing_just_below_an_edge_puts_you_on_top() {
    let mut s = game(&format!("{FLAT}\n[[box]]\nat = [0.0, 0.0, -10.0]\nsize = [10.0, 2.0, 10.0]\n"));
    s.player.pos = Vec3::new(0.0, 2.3, -4.0);
    s.player.vel = Vec3::new(0.0, -2.0, -8.0);
    run(&mut s, 0.15, 1.0, 0);
    assert!((s.player.pos.y - 2.0).abs() < 0.02 && s.player.speed() > 7.5, "{} {}", s.player.pos, s.player.vel);
}

/// Pressing the weapon's own key filled it up at once.
#[test]
fn changing_weapons_never_loads_them() {
    let mut s = game(FLAT);
    let to = |s: &mut Sim, w: &str| s.step(&Input::default(), &[Command::Weapon(w.into())]);
    to(&mut s, "shotgun");
    run(&mut s, 0.35, 0.0, Input::ATTACK);
    assert_eq!(s.arms.loaded, 5);
    to(&mut s, "shotgun");
    assert!(s.arms.loaded == 5 && s.arms.cooldown > 0.0);
    to(&mut s, "whip");
    run(&mut s, 0.3, 0.0, 0);
    to(&mut s, "shotgun");
    assert!(s.arms.loaded == 5 && s.arms.cooldown > 0.0);
}

/// 33 m/s in 8 seconds from hopping backwards and shooting.
#[test]
fn shooting_backwards_is_not_an_engine() {
    let mut s = game(FLAT);
    s.step(&Input::default(), &[Command::Weapon("shotgun".into())]);
    for _ in 0..12 * HZ {
        let jump = if s.player.on_ground { Input::JUMP } else { 0 };
        run(&mut s, 1.0 / HZ as f32, -1.0, Input::ATTACK | jump);
    }
    assert!(s.player.speed() < 18.0, "{}", s.player.speed());
}

/// Holding attack and looking down kept you in the air for as long as you liked.
#[test]
fn the_whip_hops_off_the_floor_once_until_you_land() {
    let mut s = game(FLAT);
    s.player.pos.y = 4.0;
    let mut hops = 0;
    for _ in 0..4 * HZ {
        s.step(&Input { pitch: -1.5, buttons: Input::ATTACK, ..Default::default() }, &[]);
        hops += s.events.contains(&Event::FloorHop) as u32;
        if s.player.on_ground {
            break;
        }
    }
    assert!(s.player.on_ground && hops == 1, "{hops}");
}

#[test]
fn bodies_thrown_up_a_hill_slow_down() {
    let mut s = game(&format!("{HILL}\n[[enemy]]\nkind = \"dummy\"\nat = [0.0, 1.5, -13.0]\n"));
    run(&mut s, 0.3, 0.0, 0);
    let e = &mut s.enemies[0];
    (e.vel, e.down) = (Vec3::new(0.0, 5.0, -17.0), 1.4);
    run(&mut s, 1.2, 0.0, 0);
    assert!(s.enemies[0].vel.length() < 4.0, "{}", s.enemies[0].vel);
}

#[test]
fn the_same_inputs_give_the_same_game() {
    let data = Arc::new(Data::load(root()).unwrap());
    let mut rng = sim::Rng::new(5);
    let mut a = Sim::new(data.clone(), "grey_room", 9).unwrap();
    let mut rec = Replay::new("grey_room", 9);
    for t in 0..HZ * 20 {
        let input = Input {
            x: rng.range(-1.0, 1.0).round(),
            z: 1.0,
            yaw: rng.range(-3.0, 3.0),
            pitch: rng.range(-1.0, 0.5),
            buttons: rng.next_u32() as u8 & 0x1f,
        };
        let cmd = if t == 60 { vec![Command::Crowd(20)] } else { vec![] };
        rec.add(&input, &cmd);
        a.step(&input, &cmd);
        a.check().unwrap_or_else(|e| panic!("tick {t}: {e}"));
    }
    // Through text and back, as it would be from a file.
    let text = serde_json::to_string(&rec).unwrap();
    let rec: Replay = serde_json::from_str(&text).unwrap();
    let b = rec.play(data, |_| true).unwrap();
    assert_eq!(a.fingerprint(), b.fingerprint());
}

#[test]
fn a_mod_only_writes_what_it_changes() {
    let dir = std::env::temp_dir().join(format!("fps-mod-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let copy = |from: &str| {
        for e in std::fs::read_dir(root().join(from)).unwrap().flatten() {
            if e.path().is_file() {
                std::fs::create_dir_all(dir.join(from)).unwrap();
                std::fs::copy(e.path(), dir.join(from).join(e.file_name())).unwrap();
            }
        }
    };
    for d in ["data", "data/weapons", "data/enemies", "data/maps"] {
        copy(d);
    }
    let put = |p: &str, t: &str| {
        let p = dir.join(p);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, t).unwrap();
    };
    put("mods/long_whip/weapons/whip.toml", "attack = { range = 12.0 }");
    put("mods/new_gun/weapons/pea.toml", "name = \"Pea\"\n[attack]\ndamage = 1.0\nrange = 9.0\ncooldown = 0.1");
    put("mods/new_gun/maps/grey_room.toml", "[[box]]\nid = \"tunnel_roof\"\nat = [13.0, 3.0, 12.0]");
    put("mods/_off/weapons/whip.toml", "name = \"Never\"");
    let d = Data::load(&dir).unwrap();
    assert_eq!(d.mods, ["long_whip", "new_gun"]);
    assert_eq!(d.weapons["whip"].attack.range, 12.0);
    assert_eq!(d.weapons["whip"].attack.damage, 28.0);
    assert_eq!(d.weapons["whip"].name, "Whip");
    assert!(d.weapons.contains_key("pea"));
    let roof = d.maps["grey_room"].boxes.iter().find(|b| b.id == "tunnel_roof").unwrap();
    assert_eq!((roof.at.y, roof.size.x), (3.0, 6.0));
    // A typo is an error that says where it is.
    put("mods/new_gun/weapons/pea.toml", "name = \"Pea\"\n[attack]\ndamge = 1.0");
    let e = Data::load(&dir).unwrap_err();
    assert!(e.contains("weapons/pea") && e.contains("damge"), "{e}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_ghost_plays_back_between_its_points() {
    let g = Ghost { map: "x".into(), ticks: 8, path: vec![[0.0; 5], [4.0, 0.0, 0.0, 0.2, 0.0], [8.0, 0.0, 0.0, 0.4, 0.0]] };
    assert_eq!(g.at(6.0).unwrap()[0], 6.0);
    assert!(g.at(60.0).is_none());
}

#[test]
fn restarting_faces_the_course_whichever_way_you_looked() {
    let mut s = Sim::new(Arc::new(Data::load(root()).unwrap()), "grey_room", 1).unwrap();
    let back = Input { yaw: 3.0, pitch: 1.0, ..Default::default() };
    s.step(&back, &[]);
    s.step(&back, &[Command::Restart]);
    assert_eq!((s.player.yaw, s.player.pitch), (0.0, 0.0));
}

#[test]
fn slides_are_longer_on_wet_ground() {
    let far = |wet: f32| {
        let mut s = game(FLAT);
        s.step(&Input::default(), &[Command::Wet(wet)]);
        run(&mut s, 1.0, 1.0, 0);
        let from = s.player.pos;
        run(&mut s, 3.0, 1.0, Input::SLIDE);
        s.player.pos.distance(from)
    };
    let (dry, wet) = (far(0.0), far(1.0));
    println!("{dry} m on dry ground, {wet} m in the rain");
    assert!(wet > dry * 1.08 && wet < dry * 1.4);
}

#[test]
fn many_pushes_in_the_air_have_a_top_speed() {
    let mut s = Sim::new(Arc::new(Data::load(root()).unwrap()), "grey_room", 1).unwrap();
    s.step(&Input::default(), &[Command::Add { kind: "dummy".into(), count: 1 }]);
    let id = s.enemies[0].id;
    for _ in 0..20 {
        let e = s.enemy_mut(id).unwrap();
        (e.vel, e.on_ground) = (e.vel + Vec3::new(0.0, 20.0, 0.0), false);
        s.step(&Input::default(), &[]);
        s.check().unwrap();
    }
}
