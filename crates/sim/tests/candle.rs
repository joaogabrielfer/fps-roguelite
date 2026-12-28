//! The candle is speed, burning it on purpose, its items and gear, and the Neighbour.

use sim::candle::{Flare, top};
use sim::data::DoorKind;
use sim::enemy::Enemy;
use sim::run::{Phase, Run};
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
fn run(s: &mut Sim) -> &mut Run {
    s.run.as_mut().unwrap()
}
/// A run in its first room, already fighting, with nobody coming and these on you.
fn quiet(all: &[&str]) -> Sim {
    let mut raw = data().raw.clone();
    let room = raw["maps"]["bandstand"]["room"].as_table_mut().unwrap();
    room.insert("wave".into(), "wave = [{ when = 0, who = { hanging = 1 } }]".parse::<toml::Table>().unwrap()["wave"].clone());
    let mut s = Sim::new(Arc::new(Data::from_table(raw, vec![]).unwrap()), "grey_room", 1).unwrap();
    s.step(&Input::default(), &[Command::Run("whip".into())]);
    s.player.pos = Vec3::new(0.0, 0.0, 14.0);
    go(&mut s, 1.5, 0, 0.0);
    assert_eq!(the(&s).phase, Phase::Fight);
    run(&mut s).items = all.iter().map(|i| i.to_string()).collect();
    run(&mut s).flame.offers.clear();
    s
}
fn go(s: &mut Sim, seconds: f32, buttons: u8, ahead: f32) -> Vec<Event> {
    let mut all = vec![];
    for _ in 0..(seconds * HZ as f32).round() as u32 {
        let i = Input { yaw: s.player.yaw, z: ahead, buttons, ..Default::default() };
        s.step(&i, &[]);
        s.check().unwrap();
        all.extend(s.events.clone());
    }
    all
}
fn put(s: &mut Sim, kind: &str, at: Vec3) -> u32 {
    let id = 1000 + s.enemies.len() as u32;
    s.enemies.push(Enemy::new(id, kind, &s.data.enemies[kind], at, 0.0));
    s.enemies.last_mut().unwrap().crowd = true;
    id
}
fn has(e: &[Event], f: impl Fn(&Event) -> bool) -> bool {
    e.iter().any(f)
}

#[test]
fn the_fuller_the_candle_the_faster_you_can_get() {
    let mut s = quiet(&[]);
    let (full, running) = (s.data.movement.run.soft_cap, s.data.movement.run.speed);
    assert_eq!(full, 36.0);
    let mut last = f32::MAX;
    for wax in [1.0, 0.7, 0.4, 0.1] {
        run(&mut s).wax = wax;
        let t = top(&s.data, the(&s), full, running);
        assert!(t < last && t > running);
        last = t;
    }
    run(&mut s).wax = 0.0;
    assert_eq!(top(&s.data, the(&s), full, running), running);
    // Much too fast for so little of it: it wears off, but doesn't stop you.
    run(&mut s).wax = 0.1;
    s.player.pos = Vec3::new(-12.0, 0.0, 14.0);
    s.player.vel = Vec3::new(30.0, 3.0, 0.0);
    s.player.on_ground = false;
    go(&mut s, 0.3, 0, 0.0);
    assert!((20.0..29.0).contains(&s.player.speed()), "{}", s.player.speed());
    // With the Black Wick the red part is as good as a full one.
    run(&mut s).items.push("black_wick".into());
    assert_eq!(top(&s.data, the(&s), full, running), full);
}

#[test]
fn burning_it_makes_you_run_faster_and_stops_at_the_red_part() {
    let mut s = quiet(&[]);
    s.player.pos = Vec3::new(0.0, 0.0, 16.0);
    run(&mut s).wax = 0.6;
    go(&mut s, 0.3, 0, 1.0);
    let normal = s.player.speed();
    let e = go(&mut s, 0.4, Input::BURN, 1.0);
    assert!(has(&e, |e| matches!(e, Event::Burn { on: true, .. })) && the(&s).flame.burning);
    assert!(s.player.speed() > normal * 1.4, "{} {normal}", s.player.speed());
    let used = 0.6 - the(&s).wax;
    let slow = 0.4 / s.data.run.candle.seconds;
    assert!((used / slow - s.data.run.burn.times).abs() < 0.4, "{}", used / slow);
    // It can't put your candle out, and holding on doesn't start it again.
    let e = go(&mut s, 5.0, Input::BURN, 0.0);
    assert!(e.iter().filter(|e| matches!(e, Event::Burn { on: false, .. })).count() == 1 && !the(&s).flame.burning);
    assert!(the(&s).wax > s.data.run.candle.low - 0.05);
    go(&mut s, 0.1, 0, 0.0);
    run(&mut s).wax = 0.2;
    let e = go(&mut s, 0.1, Input::BURN, 0.0);
    assert!(e.contains(&Event::Fizzle));
}

#[test]
fn the_neighbour_asks_for_more_each_time_and_then_stays() {
    let mut s = quiet(&[]);
    s.safe = true;
    for need in [0.15, 0.25, 0.35, 0.45] {
        run(&mut s).wax = 0.0;
        let e = go(&mut s, 0.05, 0, 0.0);
        assert!(has(&e, |e| matches!(e, Event::Neighbour { here: true })), "{need}");
        // Out of a door, not out of thin air.
        let at = the(&s).neighbour.unwrap().at;
        let door = s.map_def().room.as_ref().unwrap().door.iter().map(|d| d.distance(at)).fold(f32::MAX, f32::min);
        assert!(door < 1.0, "{door}");
        assert!(!the(&s).can_burn(&s.data));
        run(&mut s).wax = need - 0.02;
        go(&mut s, 0.05, 0, 0.0);
        assert!(the(&s).neighbour.is_some(), "{need}");
        run(&mut s).wax = need + 0.02;
        go(&mut s, 0.05, 0, 0.0);
        assert!(the(&s).neighbour.is_none(), "{need}");
    }
    run(&mut s).wax = 0.0;
    go(&mut s, 0.05, 0, 0.0);
    run(&mut s).wax = 1.0;
    go(&mut s, 0.05, 0, 0.0);
    assert!(the(&s).neighbour.is_some() && the(&s).goes_at(&s.data).is_none());
}

#[test]
fn a_door_with_wax_makes_the_candle_taller() {
    let mut s = quiet(&[]);
    for tall in [1.25, 1.5, 1.75, 1.75] {
        sim::gifts::through(&mut s, DoorKind::Wax);
        assert!((the(&s).most_wax - tall).abs() < 0.001 && the(&s).wax == the(&s).most_wax);
    }
    // It lasts longer, but isn't faster.
    let m = &s.data.movement.run;
    assert_eq!(top(&s.data, the(&s), m.soft_cap, m.speed), m.soft_cap);
}

#[test]
fn a_tap_with_the_snuffer_hides_you_and_lighting_it_again_hurts() {
    let mut s = quiet(&["snuffer"]);
    let me = s.player.pos;
    let id = put(&mut s, "reveller", me + Vec3::new(0.0, 0.0, -3.0));
    let before = s.enemy(id).unwrap().health;
    let mut e = go(&mut s, 0.05, Input::BURN, 0.0);
    e.extend(go(&mut s, 0.05, 0, 0.0));
    assert!(e.contains(&Event::Snuffed) && !has(&e, |e| matches!(e, Event::Burn { .. })));
    // They stay where they are, and the Neighbour doesn't come either.
    run(&mut s).wax = 0.0;
    let e = go(&mut s, 2.5, 0, 0.0);
    assert!(!has(&e, |e| matches!(e, Event::Harmed { .. } | Event::Neighbour { here: true } | Event::Warn { .. })));
    run(&mut s).wax = 0.5;
    let e = go(&mut s, 0.8, 0, 0.0);
    assert!(has(&e, |e| matches!(e, Event::Flare { what: Flare::Relit, .. })));
    assert!(s.enemy(id).is_none_or(|e| e.health < before));
    // Holding it still burns.
    let e = go(&mut s, 0.4, Input::BURN, 0.0);
    assert!(has(&e, |e| matches!(e, Event::Burn { on: true, .. })));
}

#[test]
fn the_second_wick_is_stronger_but_blocks_the_button() {
    let mut s = quiet(&["second_wick"]);
    let e = go(&mut s, 0.3, Input::BURN, 0.0);
    assert!(e.contains(&Event::Fizzle) && !the(&s).flame.burning);
    let hurt = |items: &[&str]| {
        let mut s = quiet(items);
        run(&mut s).items.retain(|i| i != "church_key");
        let me = s.player.pos;
        let id = put(&mut s, "dummy", me);
        sim::run::worth(&mut s, id, 10.0).0
    };
    assert!((hurt(&["second_wick"]) / hurt(&[]) - 1.33).abs() < 0.01);
}

#[test]
fn bellows_burn_everyone_close_when_you_run_somebody_over() {
    let mut s = quiet(&["bellows"]);
    let me = s.player.pos;
    let hit = put(&mut s, "dummy", me + Vec3::new(0.0, 0.0, -1.6));
    let near = put(&mut s, "dummy", me + Vec3::new(1.9, 0.0, -1.0));
    let before = s.enemy(near).unwrap().health;
    s.player.yaw = 0.0;
    s.player.vel = Vec3::new(0.0, 0.0, -16.0);
    let e = go(&mut s, 0.1, Input::SLIDE, 1.0);
    assert!(has(&e, |e| matches!(e, Event::Ram { enemy, .. } if *enemy == hit)));
    assert!(has(&e, |e| matches!(e, Event::Flare { what: Flare::Bellows, .. })));
    assert!(s.enemy(near).unwrap().health < before);
}

#[test]
fn greased_soles_keep_your_speed_and_leave_fire() {
    let slid = |items: &[&str]| {
        let mut s = quiet(items);
        s.player.pos = Vec3::new(-12.0, 0.0, 14.0);
        s.player.yaw = -std::f32::consts::FRAC_PI_2;
        s.player.vel = Vec3::new(20.0, 0.0, 0.0);
        go(&mut s, 0.4, Input::SLIDE, 0.0);
        s.player.speed()
    };
    assert!(slid(&["greased_soles"]) > slid(&[]) + 1.0);
    // Without a button it hardly stops, and with one the other way it takes a while.
    for (z, least) in [(0.0, 5.5), (-1.0, 3.0)] {
        let mut s = quiet(&["greased_soles"]);
        s.player.vel = s.player.look() * 8.0;
        for _ in 0..HZ / 2 {
            s.step(&Input { z, yaw: s.player.yaw, ..Default::default() }, &[]);
        }
        assert!(s.player.speed() > least, "with {z}: only {} m/s left", s.player.speed());
    }
    // On the ground you hardly turn. In the air you do.
    let turned = |up: f32| {
        let mut s = quiet(&["greased_soles"]);
        s.player.pos.y += up;
        s.player.vel = s.player.look() * 16.0;
        let was = s.player.yaw;
        for _ in 0..HZ / 4 {
            s.step(&Input { z: 1.0, yaw: was + 1.2, ..Default::default() }, &[]);
        }
        let v = s.player.vel;
        (-v.x).atan2(-v.z).sin().atan2((-v.x).atan2(-v.z).cos()) - was
    };
    assert!(turned(0.0).abs() < 0.4 && turned(3.0).abs() > 0.8, "{} on the ground, {} in the air", turned(0.0), turned(3.0));
    let mut s = quiet(&["greased_soles"]);
    let me = s.player.pos;
    let id = put(&mut s, "dummy", me + Vec3::new(0.7, 0.0, -2.0));
    let before = s.enemy(id).unwrap().health;
    go(&mut s, 0.7, Input::BURN, 1.0);
    assert!(s.fires.len() > 2);
    go(&mut s, 0.5, 0, 0.0);
    assert!(s.enemy(id).unwrap().health < before);
    go(&mut s, 3.0, 0, 0.0);
    assert!(s.fires.is_empty());
}

#[test]
fn everyone_runs_at_the_copy_you_leave_behind() {
    let mut s = quiet(&["false_step"]);
    let from = s.player.pos;
    let id = put(&mut s, "reveller", from + Vec3::new(-6.0, 0.0, 0.0));
    let e = go(&mut s, 0.1, Input::GEAR, 0.0);
    assert!(has(&e, |e| matches!(e, Event::Dash { copy: false, .. })) && s.player.speed() > 20.0);
    go(&mut s, 1.2, 0, 0.0);
    // Now while it burns.
    s.player.pos = from;
    s.player.vel = Vec3::ZERO;
    s.enemy_mut(id).unwrap().act = sim::enemy::Act::None;
    s.enemy_mut(id).unwrap().pos = from + Vec3::new(-6.0, 0.0, 0.0);
    go(&mut s, 0.05, Input::BURN, 0.0);
    let e = go(&mut s, 0.1, Input::BURN | Input::GEAR, 0.0);
    assert!(has(&e, |e| matches!(e, Event::Dash { copy: true, .. })));
    // You're far to one side, and they still go for the copy, which burns them.
    s.player.pos = from + Vec3::new(14.0, 0.0, 0.0);
    s.player.vel = Vec3::ZERO;
    let e = go(&mut s, 1.4, 0, 0.0);
    assert!(!has(&e, |e| matches!(e, Event::Harmed { .. })));
    let e = s.enemy(id);
    assert!(e.is_none_or(|e| e.pos.distance(from) < 3.0), "{:?} {from:?}", e);
}

#[test]
fn false_step_always_adds_speed_and_goes_further_the_faster_you_are() {
    let dash = |speed: f32| {
        let mut s = quiet(&["false_step"]);
        s.player.pos = Vec3::new(-12.0, 0.0, 14.0);
        s.player.yaw = -std::f32::consts::FRAC_PI_2;
        s.player.vel = Vec3::new(speed, 0.0, 0.0);
        let from = s.player.pos.x;
        let mut min = f32::MAX;
        let mut most = 0.0f32;
        for i in 0..(0.20 * HZ as f32) as u32 {
            let button = if i < 2 { Input::GEAR } else { 0 };
            s.step(&Input { yaw: s.player.yaw, z: 1.0, buttons: button, ..Default::default() }, &[]);
            let v = s.player.speed();
            if i > 2 {
                min = min.min(v);
                most = most.max(v);
            }
        }
        (s.player.pos.x - from, min, most)
    };
    let (still, _, _) = dash(0.0);
    let (slow, slow_min, slow_top) = dash(10.0);
    let (fast, fast_min, fast_top) = dash(25.0);
    assert!(still > 5.0, "a dash from rest only went {still}");
    assert!(slow > still * 0.95, "the same aim: {still} vs {slow}");
    assert!(fast > still * 1.12, "at 25 m/s it has to go further: {still} vs {fast}");
    // At 25 m/s it adds speed, and never takes any away while it lasts.
    assert!(fast_min >= 25.0 - 0.01, "it slowed you to {fast_min}");
    assert!(fast_top > 30.0, "at 25 m/s it only reached {fast_top}");
    assert!(slow_top >= slow_min && slow_min > 25.0, "{slow_min} {slow_top}");
}

/// The open stretch of the grey room, with these on you.
fn open(items: &[&str]) -> Sim {
    let mut s = Sim::new(data(), "grey_room", 3).unwrap();
    s.enemies.clear();
    let mut todo: Vec<Command> = items.iter().map(|i| Command::Try { what: sim::gifts::Thing::Item(i.to_string()), rank: 0 }).collect();
    todo.push(Command::Safe(true));
    s.step(&Input::default(), &todo);
    (s.player.pos, s.player.vel, s.player.yaw) = (Vec3::new(-80.0, 0.0, 45.0), Vec3::ZERO, 0.0);
    go(&mut s, 0.1, 0, 0.0);
    s
}

/// Falls from `height` and presses jump just before touching the ground. Gives the events and the highest point after.
fn timed_bounce(items: &[&str], height: f32, slam: bool, burn: bool) -> (Vec<Event>, f32, Sim) {
    let mut s = open(items);
    s.safe = true;
    if burn {
        go(&mut s, 0.05, Input::BURN, 0.0);
    }
    s.player.pos.y = height;
    s.player.on_ground = false;
    s.player.vel = Vec3::ZERO;
    let mut all = vec![];
    let mut bounced = false;
    let mut top = 0.0f32;
    for _ in 0..(2.0 * HZ as f32) as u32 {
        let mut buttons = if burn { Input::BURN } else { 0 };
        if slam && !s.player.on_ground && s.player.vel.y > -20.0 && !bounced {
            buttons |= Input::SLIDE;
        }
        // Press jump once, when the ground is a few steps away.
        if !bounced && !s.player.on_ground && s.player.vel.y < 0.0 && s.player.pos.y < 0.9 {
            buttons |= Input::JUMP;
        }
        s.step(&Input { yaw: s.player.yaw, buttons, ..Default::default() }, &[]);
        s.check().unwrap();
        all.extend(s.events.clone());
        if s.events.iter().any(|e| matches!(e, Event::Boing { .. })) {
            bounced = true;
        }
        if bounced {
            top = top.max(s.player.pos.y);
        }
    }
    (all, top, s)
}

#[test]
fn coffin_springs_bounce_twice_as_high_while_you_burn() {
    let (a, a_top, _) = timed_bounce(&["coffin_springs"], 4.0, false, false);
    let (b, b_top, _) = timed_bounce(&["coffin_springs"], 4.0, false, true);
    assert!(has(&a, |e| matches!(e, Event::Boing { .. })), "{a:?}");
    assert!(has(&b, |e| matches!(e, Event::Boing { .. })));
    assert!(!has(&a, |e| matches!(e, Event::Flare { what: Flare::Springs, .. })));
    assert!(has(&b, |e| matches!(e, Event::Flare { what: Flare::Springs, .. })));
    assert!((1.7..2.3).contains(&(b_top / a_top)), "{a_top} {b_top}");
}

#[test]
fn coffin_springs_need_a_timed_jump_and_a_slam_bounces_twice_as_high() {
    // Holding jump all the way down doesn't bounce.
    let mut s = open(&["coffin_springs"]);
    go(&mut s, 0.1, Input::JUMP, 0.0);
    s.player.pos.y = 4.0;
    s.player.vel = Vec3::ZERO;
    s.player.on_ground = false;
    let e = go(&mut s, 1.0, Input::JUMP, 0.0);
    assert!(!has(&e, |e| matches!(e, Event::Boing { .. })), "{e:?}");
    assert!(s.player.on_ground, "still in the air at {:?}, {:?}", s.player.pos, s.player.vel);
    // A press right before landing bounces, and a slam bounces twice as high.
    let (_, plain, _) = timed_bounce(&["coffin_springs"], 4.0, false, false);
    let (e, hard, _) = timed_bounce(&["coffin_springs"], 4.0, true, false);
    assert!(has(&e, |e| matches!(e, Event::Boing { .. })));
    assert!(hard > plain * 1.8, "slam went {hard} m, plain {plain} m");
    // The row shows its limit, and a missed landing clears it.
    let mut s = open(&["coffin_springs"]);
    let mut row = 0;
    for height in [2.0, 2.0] {
        s.player.pos = Vec3::new(-80.0, height, 45.0);
        s.player.on_ground = false;
        s.player.vel = Vec3::ZERO;
        let mut bounced = false;
        for _ in 0..(1.0 * HZ as f32) as u32 {
            let mut buttons = 0;
            if !s.player.on_ground && s.player.vel.y < 0.0 && s.player.pos.y < 0.9 {
                buttons |= Input::JUMP;
            }
            s.step(&Input { yaw: s.player.yaw, buttons, ..Default::default() }, &[]);
            if s.events.iter().any(|e| matches!(e, Event::Boing { .. })) {
                bounced = true;
                break;
            }
        }
        assert!(bounced);
        row += 1;
        assert_eq!(the(&s).flame.springs, row);
        assert!(sim::items::fill(&s.data, the(&s), "coffin_springs").unwrap() > 0.0);
    }
    s.player.vel = Vec3::ZERO;
    s.player.pos.y = 0.5;
    s.player.on_ground = false;
    go(&mut s, 0.6, 0, 0.0);
    assert_eq!(the(&s).flame.springs, 0);
}

#[test]
fn coffin_springs_add_speed_in_a_row_up_to_the_limit() {
    let mut s = open(&["coffin_springs"]);
    let mut speeds = vec![];
    let mut row = 0;
    // Start with a jump, then bounce on every landing for a while.
    let mut jumped = false;
    for _ in 0..(8.0 * HZ as f32) as u32 {
        let mut buttons = 0;
        if !jumped && s.player.on_ground {
            buttons = Input::JUMP;
            jumped = true;
        } else if !s.player.on_ground && s.player.vel.y < 0.0 && s.player.pos.y < 0.9 && s.player.since_jump > 0.3 {
            buttons = Input::JUMP;
        }
        s.step(&Input { yaw: s.player.yaw, z: 1.0, buttons, ..Default::default() }, &[]);
        s.check().unwrap();
        if s.events.iter().any(|e| matches!(e, Event::Boing { .. })) {
            row += 1;
            speeds.push(s.player.speed());
            if row == 1 {
                assert!(sim::items::fill(&s.data, the(&s), "coffin_springs").unwrap() > 0.0);
            }
        }
    }
    let most = s.data.items["coffin_springs"].much[6] as usize;
    assert!(row > most, "only {row} bounces: {speeds:?}");
    assert!(speeds[0] > 8.0, "a bounce kept your speed: {}", speeds[0]);
    assert!(speeds[most - 1] > speeds[0] + 4.0, "it added speed in a row: {speeds:?}");
    assert!(speeds[most] <= speeds[most - 1] + 0.05, "past the limit it adds no more: {speeds:?}");
    assert!(speeds.windows(most).all(|w| w.windows(2).all(|q| q[1] >= q[0] - 0.05)), "{speeds:?}");
}

#[test]
fn coffin_springs_beat_plain_jumping_over_a_hundred_metres() {
    let start = |items: &[&str]| {
        let mut s = Sim::new(data(), "grey_room", 3).unwrap();
        let mut todo: Vec<Command> = items.iter().map(|i| Command::Try { what: sim::gifts::Thing::Item(i.to_string()), rank: 0 }).collect();
        todo.push(Command::Safe(true));
        s.step(&Input::default(), &todo);
        (s.player.pos, s.player.vel, s.player.yaw) = (Vec3::new(-80.0, 0.0, 45.0), Vec3::ZERO, 0.0);
        go(&mut s, 0.1, 0, 0.0);
        s
    };
    let run = |mut s: Sim, springs: bool| {
        let from = s.player.pos.z;
        let mut started = false;
        for tick in 0..(40.0 * HZ as f32) as u32 {
            let mut buttons = 0;
            if springs {
                if !started && s.player.on_ground {
                    buttons = Input::JUMP;
                    started = true;
                } else if !s.player.on_ground && s.player.vel.y < 0.0 && s.player.pos.y < 0.9 && s.player.since_jump > 0.3 {
                    buttons = Input::JUMP;
                }
            } else if s.player.on_ground && s.player.since_jump > 0.2 {
                buttons = Input::JUMP;
            }
            s.step(&Input { yaw: s.player.yaw, z: 1.0, buttons, ..Default::default() }, &[]);
            s.check().unwrap();
            if from - s.player.pos.z >= 100.0 {
                return tick as f32 / HZ as f32;
            }
        }
        panic!("didn't get 100 metres in 40 seconds");
    };
    let plain = run(start(&[]), false);
    let springs = run(start(&["coffin_springs"]), true);
    assert!(springs < plain * 0.75, "plain jumping {plain:.2} s, springs {springs:.2} s");
}

#[test]
fn comet_tail_throws_on_every_press_and_harder_in_a_row() {
    let comets = |e: &[Event]| -> Vec<f32> { e.iter().filter_map(|e| if let Event::Comet { hard } = e { Some(*hard) } else { None }).collect() };
    let mut s = quiet(&["comet_tail"]);
    run(&mut s).wax = 1.0;
    // Holding it down is only one press.
    let e = go(&mut s, 0.3, Input::BURN, 0.0);
    let one = comets(&e);
    assert_eq!(one.len(), 1);
    // Another press while it still burns throws harder.
    let mut hard = one.clone();
    for _ in 0..4 {
        go(&mut s, 0.01, 0, 0.0);
        let e = go(&mut s, 0.05, Input::BURN, 0.0);
        hard.extend(comets(&e));
    }
    assert!(hard.len() == 5 && hard[0] < hard[1] && hard[1] < hard[2] && hard[2] < hard[3] && hard[3] <= hard[4], "{hard:?}");
    // The most is the most.
    assert!(hard[4] <= s.data.items["comet_tail"].much[2] + 0.001, "{hard:?}");
    // After a while it is a new row.
    go(&mut s, 0.9, 0, 0.0);
    let e = go(&mut s, 0.05, Input::BURN, 0.0);
    assert_eq!(comets(&e), vec![s.data.items["comet_tail"].much[0]]);
}

#[test]
fn hammering_the_button_with_comet_tail_is_no_flying() {
    let mut s = quiet(&["comet_tail"]);
    let from = s.player.pos.y;
    let (mut fast, mut high): (f32, f32) = (0.0, 0.0);
    for i in 0..60 {
        run(&mut s).wax = 1.0;
        go(&mut s, 0.05, if i % 2 == 0 { Input::BURN } else { 0 }, 1.0);
        fast = fast.max(s.player.speed());
        high = high.max(s.player.pos.y - from);
    }
    assert!(fast > 25.0 && fast < 64.0 && high < 6.0, "{fast} m/s, {high} m up");
}

#[test]
fn comet_tail_steers_a_little_better_in_the_air_and_not_a_lot() {
    let turned = |items: &[&str]| {
        let mut s = quiet(items);
        s.player.pos = Vec3::new(0.0, 4.0, 10.0);
        (s.player.vel, s.player.on_ground) = (Vec3::new(0.0, 4.0, -14.0), false);
        s.player.yaw = std::f32::consts::FRAC_PI_2;
        go(&mut s, 0.15, 0, 1.0);
        assert!(!s.player.on_ground);
        s.player.vel.x.atan2(-s.player.vel.z).abs()
    };
    let (without, with) = (turned(&[]), turned(&["comet_tail"]));
    assert!(without > 0.1 && (1.02..1.3).contains(&(with / without)), "{without} {with}");
}

#[test]
fn coffin_nail_holds_somebody_against_the_wall_for_two_seconds() {
    let mut s = quiet(&["coffin_nail"]);
    s.player.pos = Vec3::new(0.0, 0.0, 12.0);
    s.player.yaw = 0.0;
    go(&mut s, 0.1, 0, 0.0);
    let id = put(&mut s, "dummy", Vec3::new(0.0, 0.0, 9.5));
    s.enemy_mut(id).unwrap().health = 999.0;
    go(&mut s, 0.15, Input::SECOND, 0.0);
    assert_eq!(s.arms.holding, Some(id));
    let e = go(&mut s, 0.6, 0, 0.0);
    assert!(has(&e, |e| matches!(e, Event::Crash { enemy, into: None, .. } if *enemy == id)), "{e:?}");
    let held = s.enemy(id).unwrap();
    assert!(held.stuck > 1.0, "{}", held.stuck);
    let at = held.pos;
    go(&mut s, 1.0, 0, 0.0);
    let still = s.enemy(id).unwrap();
    assert!(still.stuck > 0.0 && still.pos.distance(at) < 0.05, "{:?} at {:?} stuck {}", still.pos, at, still.stuck);
    go(&mut s, 1.3, 0, 0.0);
    let free = s.enemy(id).unwrap();
    assert_eq!(free.stuck, 0.0);
    assert!(free.pos.y < at.y - 0.1, "it falls again: {:?} from {:?}", free.pos, at);
}

#[test]
fn lamp_oil_makes_the_ring_from_c_wider_with_every_press() {
    let widths = |items: &[&str]| {
        let mut s = quiet(items);
        run(&mut s).wax = 1.0;
        let mut out = vec![];
        for _ in 0..5 {
            let e = go(&mut s, 0.05, Input::BURN, 0.0);
            out.extend(e.iter().filter_map(|e| if let Event::Flare { wide, what: Flare::Burn, .. } = e { Some(*wide) } else { None }));
            go(&mut s, 0.01, 0, 0.0);
        }
        out
    };
    // Without it the ring is only a picture.
    assert!(widths(&[]).is_empty());
    let oil = widths(&["lamp_oil"]);
    assert!(oil.len() == 5 && oil[0] < oil[1] && oil[1] < oil[2] && oil[2] < oil[3] && oil[3] == oil[4], "{oil:?}");
    let hit = |items: &[&str]| {
        let mut s = quiet(items);
        run(&mut s).wax = 1.0;
        let me = s.player.pos;
        let id = put(&mut s, "dummy", me + Vec3::new(0.0, 0.0, -2.8));
        let before = s.enemy(id).unwrap().health;
        go(&mut s, 0.1, Input::BURN, 0.0);
        before - s.enemy(id).unwrap().health
    };
    assert_eq!(hit(&[]), 0.0);
    assert!(hit(&["lamp_oil"]) > 0.0);
}
fn s_burn_ring() -> f32 {
    let d = data();
    d.run.burn.ring
}

#[test]
fn the_lantern_widens_the_fire_while_you_burn_and_grows_with_burning_kills() {
    let ring_width = |lantern: bool| {
        let mut s = quiet(&[]);
        if lantern {
            sim::gifts::give(&mut s, &sim::gifts::Thing::Mask("lantern".into()));
        }
        run(&mut s).wax = 1.0;
        let e = go(&mut s, 0.05, Input::BURN, 0.0);
        e.iter().find_map(|e| if let Event::Flare { wide, what: Flare::Burn, .. } = e { Some(*wide) } else { None })
    };
    assert_eq!(ring_width(false), None);
    let (base, wider) = (s_burn_ring(), ring_width(true).unwrap());
    assert!((wider / base - 1.2).abs() < 0.01, "{wider} and {base}");

    let mut s = quiet(&[]);
    sim::gifts::give(&mut s, &sim::gifts::Thing::Mask("lantern".into()));
    run(&mut s).wax = 1.0;
    let me = s.player.pos;
    let id = put(&mut s, "dummy", me + Vec3::new(0.0, 0.0, -2.0));
    s.enemy_mut(id).unwrap().health = 1.0;
    go(&mut s, 0.2, Input::BURN | Input::ATTACK, 0.0);
    assert!(s.enemy(id).is_none_or(|e| !e.alive()));
    let m = the(&s).mask("lantern").unwrap();
    assert!(m.got > 0.9, "{}", m.got);
}

#[test]
fn the_lantern_stitches_do_their_things() {
    // Wildfire: the ring leaves burning ground.
    let mut s = quiet(&[]);
    for t in [sim::gifts::Thing::Mask("lantern".into()), sim::gifts::Thing::Stitch { mask: "lantern".into(), name: "wildfire".into() }] {
        sim::gifts::give(&mut s, &t);
    }
    run(&mut s).wax = 1.0;
    go(&mut s, 0.05, Input::BURN, 0.0);
    assert!(!s.fires.is_empty());
    // Kindling: a kill while burning feeds the candle twice as much.
    let gain = |kindling: bool| {
        let mut s = quiet(&[]);
        sim::gifts::give(&mut s, &sim::gifts::Thing::Mask("lantern".into()));
        if kindling {
            sim::gifts::give(&mut s, &sim::gifts::Thing::Stitch { mask: "lantern".into(), name: "kindling".into() });
        }
        run(&mut s).wax = 0.5;
        let me = s.player.pos;
        let id = put(&mut s, "dummy", me + Vec3::new(0.0, 0.0, -2.0));
        s.enemy_mut(id).unwrap().health = 1.0;
        go(&mut s, 0.2, Input::BURN | Input::ATTACK, 0.0);
        the(&s).wax
    };
    assert!(gain(true) > gain(false) + 0.02);
    // Hot Hand: hits hurt a quarter more while burning.
    let hit = |hot: bool| {
        let mut s = quiet(&[]);
        sim::gifts::give(&mut s, &sim::gifts::Thing::Mask("lantern".into()));
        if hot {
            sim::gifts::give(&mut s, &sim::gifts::Thing::Stitch { mask: "lantern".into(), name: "hot_hand".into() });
        }
        let me = s.player.pos;
        run(&mut s).wax = 1.0;
        // The ring comes first, so only the hit counts.
        go(&mut s, 0.05, Input::BURN, 0.0);
        let id = put(&mut s, "dummy", me + Vec3::new(0.0, 0.0, -3.5));
        s.enemy_mut(id).unwrap().health = 999.0;
        s.rng = sim::Rng::new(4);
        let e = go(&mut s, 0.2, Input::BURN | Input::ATTACK, 0.0);
        e.iter().filter_map(|e| if let Event::Hit { damage, .. } = e { Some(*damage) } else { None }).sum::<f32>()
    };
    assert!((hit(true) / hit(false) - 1.25).abs() < 0.02);
}

#[test]
fn running_into_somebody_is_no_throw() {
    let mut s = quiet(&[]);
    sim::gifts::give(&mut s, &sim::gifts::Thing::Mask("strongman".into()));
    let id = put(&mut s, "dummy", Vec3::new(0.0, 0.0, 9.0));
    s.enemy_mut(id).unwrap().health = 1.0;
    s.player.vel = Vec3::new(0.0, 0.0, -20.0);
    let e = go(&mut s, 0.5, Input::SLIDE, 1.0);
    assert!(has(&e, |e| matches!(e, Event::Kill { enemy, crash: true, thrown: false, .. } if *enemy == id)), "{e:?}");
    assert_eq!(the(&s).mask("strongman").unwrap().got, 0.0);
}

#[test]
fn iron_grip_makes_thrown_people_hit_harder() {
    let lost = |stitch: bool| {
        let mut s = quiet(&[]);
        sim::gifts::give(&mut s, &sim::gifts::Thing::Mask("strongman".into()));
        if stitch {
            sim::gifts::give(&mut s, &sim::gifts::Thing::Stitch { mask: "strongman".into(), name: "iron_grip".into() });
        }
        s.player.pos = Vec3::new(0.0, 0.0, 12.0);
        s.player.yaw = 0.0;
        go(&mut s, 0.1, 0, 0.0);
        let id = put(&mut s, "dummy", Vec3::new(0.0, 0.0, 9.5));
        s.enemy_mut(id).unwrap().health = 999.0;
        go(&mut s, 0.1, Input::SECOND, 0.0);
        go(&mut s, 0.6, 0, 0.0);
        999.0 - s.enemy(id).unwrap().health
    };
    assert!(lost(true) > lost(false) + 0.1);
}

#[test]
fn some_things_only_show_in_good_light() {
    let mut s = quiet(&[]);
    let me = s.player.pos;
    run(&mut s).flame.offers = vec![me];
    run(&mut s).wax = 0.5;
    go(&mut s, 0.1, 0, 0.0);
    assert!(the(&s).teeth == 0 && the(&s).flame.offers.len() == 1);
    run(&mut s).wax = 0.95;
    let e = go(&mut s, 0.1, 0, 0.0);
    assert!(has(&e, |e| matches!(e, Event::Offering { .. })) && the(&s).teeth > 0 && the(&s).flame.offers.is_empty());
}

#[test]
fn the_grey_room_has_a_candle_to_burn() {
    let mut s = Sim::new(data(), "grey_room", 1).unwrap();
    assert!(s.run.is_none());
    let e = go(&mut s, 0.5, Input::BURN, 1.0);
    assert!(has(&e, |e| matches!(e, Event::Burn { on: true, .. })) && !s.in_run());
}
