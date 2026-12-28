//! Slow builds: the ball on the chain, the gear that makes you heavy, and the mask that slows everybody around you.

use sim::gifts::Thing;
use sim::run::Run;
use sim::{Command, Data, Event, HZ, Input, Sim, Vec3};
use std::path::Path;
use std::sync::Arc;

fn data() -> Arc<Data> {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    Arc::new(Data::from_table(Data::load(root).unwrap().raw, vec![]).unwrap())
}
fn room(map: &str, at: Vec3, all: &[Thing]) -> Sim {
    let mut s = Sim::new(data(), "grey_room", 7).unwrap();
    s.step(&Input::default(), &[Command::Run("whip".into()), Command::Visit(map.into())]);
    sim::run::empty(&mut s);
    let todo: Vec<Command> = all.iter().map(|t| Command::Try { what: t.clone(), rank: 0 }).collect();
    s.step(&Input::default(), &todo);
    (s.player.pos, s.player.vel, s.player.yaw) = (at, Vec3::ZERO, 0.0);
    go(&mut s, 0.6, |_, _| {});
    s
}
fn the(s: &Sim) -> &Run {
    s.run.as_ref().unwrap()
}
fn go(s: &mut Sim, seconds: f32, how: impl Fn(u32, &mut Input)) -> Vec<Event> {
    let mut all = vec![];
    for i in 0..(seconds * HZ as f32) as u32 {
        let mut input = Input { yaw: s.player.yaw, pitch: s.player.pitch, ..Default::default() };
        how(i, &mut input);
        s.step(&input, &[]);
        s.check().unwrap();
        all.extend(s.events.clone());
    }
    all
}
fn put(s: &mut Sim, kind: &str, at: Vec3) -> u32 {
    s.step(&Input::default(), &[Command::Add { kind: kind.into(), count: 1 }]);
    let e = s.enemies.last_mut().unwrap();
    (e.pos, e.vel, e.act) = (at, Vec3::ZERO, sim::enemy::Act::Rest(9.0));
    e.id
}
const FLOOR: Vec3 = Vec3::new(0.0, 0.05, 20.0);

#[test]
fn the_ball_sweeps_everybody_in_front_of_you() {
    let part = [Thing::Part("ball_and_chain".into())];
    let mut s = room("float_shed", FLOOR, &part);
    let normal = room("float_shed", FLOOR, &[]).movement().run.speed;
    assert!((s.movement().run.speed / normal - 0.667).abs() < 0.01);
    s.step(&Input::default(), &[Command::Safe(true)]);
    let me = s.player.pos;
    let near = [Vec3::new(-2.6, 0.0, -2.6), Vec3::new(0.0, 0.0, -4.4), Vec3::new(2.6, 0.0, -2.6)].map(|p| put(&mut s, "latecomer", me + p));
    let far = put(&mut s, "latecomer", me + Vec3::new(0.0, 0.0, -9.0));
    let behind = put(&mut s, "latecomer", me + Vec3::new(0.0, 0.0, 4.0));
    let all = go(&mut s, 0.7, |i, n| n.buttons = if i < 3 { Input::ATTACK } else { 0 });
    assert_eq!(all.iter().filter(|e| matches!(e, Event::Heave { .. })).count(), 1);
    for id in near {
        assert!(all.iter().any(|e| matches!(e, Event::Hit { enemy, .. } if *enemy == id)), "{id} wasn't hit");
    }
    for id in [far, behind] {
        assert!(!all.iter().any(|e| matches!(e, Event::Hit { enemy, .. } if *enemy == id)), "{id} was hit");
    }
}

#[test]
fn it_comes_along_wherever_you_go() {
    let mut s = room("the_club", Vec3::new(0.0, 0.05, 0.0), &[Thing::Part("ball_and_chain".into())]);
    for k in 0..12 {
        s.player.yaw = k as f32 * 1.3;
        go(&mut s, 0.8, |i, n| (n.z, n.buttons) = (1.0, if i % 50 == 0 { Input::JUMP } else { 0 }));
        let far = s.iron.as_ref().unwrap().at.distance(s.player.pos);
        assert!(far < 6.5, "it's {far} m away");
    }
    s.step(&Input::default(), &[Command::TakeBack(Thing::Part("ball_and_chain".into()))]);
    go(&mut s, 0.1, |_, _| {});
    assert!(s.iron.is_none());
}

#[test]
fn a_heavy_slam_goes_through_a_wooden_floor() {
    let up = Vec3::new(15.5, 7.0, 10.5);
    let falls = |heavy: bool| {
        let mut s = room("float_shed", Vec3::new(15.5, 3.0, 10.5), &heavy.then(|| Thing::Item("ballast".into())).into_iter().collect::<Vec<_>>());
        s.step(&Input::default(), &[Command::Safe(true)]);
        let id = put(&mut s, "reveller", Vec3::new(15.0, 2.85, 13.6));
        let weak = |s: &Sim| s.solid.brushes.iter().filter(|b| b.weak).count();
        let before = weak(&s);
        s.player.pos = up;
        s.player.on_ground = false;
        let all = go(&mut s, 1.2, |i, n| n.buttons = if i > 2 { Input::SLIDE } else { 0 });
        let through = all.iter().filter(|e| matches!(e, Event::Through { .. })).count();
        assert_eq!(before - weak(&s), through);
        assert!(before > 5);
        (through, s.player.pos.y, s.enemy(id).is_none_or(|e| e.pos.y < 2.0 || !e.alive()))
    };
    let (n, y, along) = falls(true);
    assert!(n == 1 && y < 1.0 && along, "{n} floors, now at {y}, {along}");
    let (n, y, _) = falls(false);
    assert!(n == 0 && y > 2.0, "{n} floors, now at {y}");
}

#[test]
fn the_floor_is_back_in_the_next_room_and_holds_under_doors() {
    for map in ["float_shed", "the_club", "three_terraces"] {
        let spawn = data().maps[map].spawn.at;
        let s = room(map, spawn, &[]);
        let weak: Vec<_> = s.solid.brushes.iter().filter(|b| b.weak).collect();
        assert!(!weak.is_empty(), "{map}");
        for d in &s.map_def().room.as_ref().unwrap().door {
            assert!(!weak.iter().any(|b| (b.max.y - d.y).abs() < 0.5 && d.x > b.min.x && d.x < b.max.x && d.z > b.min.z && d.z < b.max.z), "{map}: a door on {d}");
        }
    }
}

#[test]
fn nothing_pushes_you_with_ballast() {
    let mut s = room("float_shed", FLOOR, &[Thing::Item("ballast".into())]);
    let plain = room("float_shed", FLOOR, &[]);
    assert!((the(&s).most_health / the(&plain).most_health - 1.2).abs() < 0.01);
    assert!((s.movement().run.speed / plain.movement().run.speed - 0.9).abs() < 0.01);
    s.step(&Input::default(), &[Command::TakeBack(Thing::Item("ballast".into()))]);
    assert_eq!(the(&s).most_health, the(&plain).most_health);
}

#[test]
fn a_ballast_slam_sends_a_wave_that_grows_with_the_fall() {
    let slam = |height: f32| -> (f32, f32, f32) {
        let mut s = room("float_shed", FLOOR, &[Thing::Item("ballast".into())]);
        s.step(&Input::default(), &[Command::Safe(true)]);
        let me = s.player.pos;
        let near = put(&mut s, "reveller", me + Vec3::new(0.0, 0.0, -2.2));
        let far = put(&mut s, "reveller", me + Vec3::new(0.0, 0.0, -5.2));
        let before = (s.enemy(near).unwrap().health, s.enemy(far).unwrap().health);
        s.player.pos.y += height;
        s.player.on_ground = false;
        let mut wave = None;
        for i in 0..(1.5 * HZ as f32) as u32 {
            let mut input = Input { yaw: s.player.yaw, pitch: s.player.pitch, ..Default::default() };
            if i > 2 {
                input.buttons = Input::SLIDE;
            }
            s.step(&input, &[]);
            if let Some(Event::Shock { wide, hard, .. }) = s.events.iter().find(|e| matches!(e, Event::Shock { .. })) {
                let near_now = s.enemy(near).unwrap();
                assert!(near_now.down > 0.0 || !near_now.on_ground, "not thrown off their feet");
                wave = Some((*wide, *hard));
            }
        }
        let (wide, hard) = wave.expect("no wave from the slam");
        assert!(s.enemy(near).unwrap().health < before.0, "the one beside you wasn't hurt");
        assert!(s.enemy(far).unwrap().health <= before.1);
        (wide, hard, before.1 - s.enemy(far).unwrap().health)
    };
    let (low_w, low_h, low_far) = slam(2.0);
    let (high_w, high_h, high_far) = slam(14.0);
    assert!(high_w > low_w && high_h > low_h, "{low_w}/{high_w} wide, {low_h}/{high_h} hard");
    assert!(low_far == 0.0 && high_far > 0.0, "the far one only feels a high fall: {low_far} {high_far}");
}

#[test]
fn people_near_the_penitent_are_slow() {
    let far = |mask: bool| {
        let mut s = room("float_shed", FLOOR, &mask.then(|| Thing::Mask("penitent".into())).into_iter().collect::<Vec<_>>());
        s.step(&Input::default(), &[Command::Safe(true)]);
        let id = put(&mut s, "reveller", FLOOR - Vec3::Z * 7.0);
        s.enemy_mut(id).unwrap().act = sim::enemy::Act::None;
        let from = s.enemy(id).unwrap().pos;
        go(&mut s, 0.8, |_, _| {});
        s.enemy(id).unwrap().pos.distance(from)
    };
    let (slow, normal) = (far(true), far(false));
    assert!(normal > 1.0 && slow < normal * 0.93, "{slow} m with the mask, {normal} m without");
}
