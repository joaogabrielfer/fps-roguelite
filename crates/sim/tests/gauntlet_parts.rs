//! The five gauntlet parts: Clap, One-Two, Too Many Hands, Handstand and Piston.

use sim::enemy::Enemy;
use sim::gifts::{self, Thing};
use sim::{Command, Data, Event, HZ, Input, Sim, Vec3};
use std::path::Path;
use std::sync::Arc;

fn data() -> Arc<Data> {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    Arc::new(Data::from_table(Data::load(root).unwrap().raw, vec![]).unwrap())
}

fn with(parts: &[&str]) -> Sim {
    let mut s = Sim::new(data(), "grey_room", 3).unwrap();
    s.enemies.clear();
    let mut cmd = vec![Command::Weapon("gauntlets".into())];
    for p in parts {
        cmd.push(Command::Try { what: Thing::Part((*p).into()), rank: 0 });
    }
    s.step(&Input::default(), &cmd);
    go(&mut s, 0.6, 0);
    s
}

fn go(s: &mut Sim, seconds: f32, buttons: u8) -> Vec<Event> {
    let mut all = vec![];
    for _ in 0..(seconds * HZ as f32) as u32 {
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
fn put(s: &mut Sim, ahead: f32, side: f32, health: f32) -> u32 {
    let id = 1000 + s.enemies.len() as u32;
    let look = sim::look_dir(s.player.yaw, 0.0);
    let at = s.player.pos + look * ahead + Vec3::new(-look.z, 0.0, look.x) * side;
    let mut e = Enemy::new(id, "dummy", &s.data.enemies["dummy"], at, 0.0);
    e.on_ground = true;
    e.health = health;
    s.enemies.push(e);
    id
}
fn at(s: &Sim, id: u32) -> Vec3 {
    s.enemy(id).unwrap().pos + Vec3::Y * 0.9
}
fn hits(e: &[Event]) -> Vec<(u32, f32)> {
    e.iter().filter_map(|e| if let Event::Hit { enemy, damage, .. } = e { Some((*enemy, *damage)) } else { None }).collect()
}
fn blow(s: &mut Sim) -> Vec<Event> {
    let mut e = go(s, 0.02, Input::ATTACK);
    while s.arms.cooldown > 0.0 {
        e.extend(go(s, 1.0 / HZ as f32, 0));
    }
    e
}

#[test]
fn the_five_parts_are_where_sprint_html_says_and_fit_on_the_gauntlets() {
    let mut s = Sim::new(data(), "grey_room", 3).unwrap();
    s.enemies.clear();
    s.step(&Input::default(), &[Command::Weapon("gauntlets".into()), Command::Run("gauntlets".into())]);
    go(&mut s, 0.6, 0);
    let r = s.run.as_ref().unwrap();
    assert_eq!(gifts::places(&s.data, "gauntlets"), ["Fists", "Right arm", "Left arm", "Masks"]);
    for (id, place, rank) in [("clap", "Fists", 1), ("one_two", "Fists", 0), ("too_many_hands", "Arm", 2), ("handstand", "Arm", 1), ("piston", "Arm", 0)] {
        let p = &s.data.parts["gauntlets"][id];
        assert_eq!((p.place.as_str(), p.rank), (place, rank), "{id}");
        assert!(!p.text.is_empty());
    }
    let _ = r;
    // An arm part goes to the right arm first because Piston prefers it.
    s.step(&Input::default(), &[Command::Give(Thing::Part("piston".into()))]);
    let r = s.run.as_ref().unwrap();
    assert_eq!(r.in_place(&s.data, "Right arm").map(String::as_str), Some("piston"));
    // Two different arm parts can be worn at once, one on each arm.
    s.step(&Input::default(), &[Command::Give(Thing::Part("handstand".into()))]);
    let r = s.run.as_ref().unwrap();
    assert_eq!((r.in_place(&s.data, "Right arm").map(String::as_str), r.in_place(&s.data, "Left arm").map(String::as_str)), (Some("piston"), Some("handstand")));
    // A third arm part waits in the sack.
    s.step(&Input::default(), &[Command::Give(Thing::Part("too_many_hands".into()))]);
    assert_eq!(s.run.as_ref().unwrap().sack, ["too_many_hands"]);
    // The smith puts it on the other arm in place of handstand.
    s.run.as_mut().unwrap().practice = true;
    sim::gifts::work(&mut s, gifts::Work::PutOn { part: "too_many_hands", instead: None, at: Some("Right arm") });
    let r = s.run.as_ref().unwrap();
    assert_eq!((r.in_place(&s.data, "Right arm").map(String::as_str), r.in_place(&s.data, "Left arm").map(String::as_str)), (Some("too_many_hands"), Some("handstand")));
    assert!(r.sack.contains(&"piston".to_string()));
}

#[test]
fn clap_turns_the_hook_into_a_wave_that_knocks_a_whole_group_down() {
    let mut s = with(&["clap"]);
    s.player.yaw = 0.0;
    s.player.pitch = 0.0;
    let look = sim::look_dir(s.player.yaw, 0.0);
    let side = Vec3::new(-look.z, 0.0, look.x);
    let ids: Vec<u32> = (0..4)
        .map(|i| {
            let id = put(&mut s, 2.0 + 0.7 * (i % 2) as f32, (i as f32 - 1.5) * 0.75, 500.0);
            s.enemy_mut(id).unwrap().pos = s.player.pos + look * (2.0 + 0.7 * (i % 2) as f32) + side * ((i as f32 - 1.5) * 0.75);
            id
        })
        .collect();
    let there = at(&s, ids[0]);
    face(&mut s, there);
    (s.arms.next, s.arms.idle) = (2, 0.0);
    let e = blow(&mut s);
    let got: Vec<u32> = hits(&e).into_iter().map(|h| h.0).collect();
    assert!(ids.iter().all(|id| got.contains(id)), "{got:?}");
    for id in &ids {
        assert!(s.enemy(*id).unwrap().down > 0.0, "{id} is still standing");
    }
    // The next blow is still the smash.
    assert_eq!(s.arms.next, 3);
}

#[test]
fn one_two_only_goes_right_and_left_and_speeds_up_until_a_miss_or_a_wait() {
    let mut s = with(&["one_two"]);
    s.player.yaw = 0.0;
    s.player.pitch = 0.0;
    let id = put(&mut s, 2.0, 0.0, 5000.0);
    let there = at(&s, id);
    face(&mut s, there);
    assert_eq!(s.arms.next, 0);
    let mut pauses = vec![];
    for i in 0..4 {
        s.enemy_mut(id).unwrap().pos = s.player.pos + sim::look_dir(s.player.yaw, 0.0) * 2.0;
        s.enemy_mut(id).unwrap().vel = Vec3::ZERO;
        s.enemy_mut(id).unwrap().on_ground = true;
        let mut e = go(&mut s, 0.02, Input::ATTACK);
        let cooldown = s.arms.cooldown;
        while s.arms.cooldown > 0.0 {
            e.extend(go(&mut s, 1.0 / HZ as f32, 0));
        }
        assert!(hits(&e).iter().any(|h| h.0 == id), "blow {i} missed: {e:?}");
        assert_eq!(s.arms.blow, i % 2, "blow {i}");
        assert!(s.arms.two >= 1);
        pauses.push((s.arms.two, cooldown));
    }
    assert!(pauses[0].1 > pauses[3].1 + 0.04, "not faster: {pauses:?}");
    assert_eq!(s.arms.two, 4);
    // A miss starts it over.
    go(&mut s, 1.0, 0);
    assert_eq!(s.arms.two, 0);
    // And waiting does too.
    let id = put(&mut s, 2.0, 0.0, 5000.0);
    s.enemy_mut(id).unwrap().kind = "barrel".into();
    let there = at(&s, id);
    face(&mut s, there);
    for _ in 0..3 {
        let e = blow(&mut s);
        assert!(hits(&e).iter().any(|h| h.0 == id));
    }
    assert!(s.arms.two > 0);
    go(&mut s, 1.0, 0);
    assert_eq!((s.arms.two, s.arms.next), (0, 0));
}

#[test]
fn too_many_hands_hits_again_a_moment_later_and_picks_somebody_else() {
    let mut s = with(&["too_many_hands"]);
    s.player.yaw = 0.0;
    s.player.pitch = 0.0;
    let a = put(&mut s, 2.0, 0.0, 5000.0);
    let b = put(&mut s, 2.2, 0.5, 5000.0);
    let c = put(&mut s, 1.9, -0.6, 5000.0);
    for id in [a, b, c] {
        s.enemy_mut(id).unwrap().kind = "barrel".into();
    }
    let there = at(&s, a);
    face(&mut s, there);
    let e = [blow(&mut s), go(&mut s, 0.6, 0)].concat();
    let got = hits(&e);
    assert_eq!(got.iter().filter(|h| h.0 == a).count(), 1, "{got:?}");
    assert_eq!(got.iter().filter(|h| h.0 == b).count(), 1, "{got:?}");
    assert_eq!(got.iter().filter(|h| h.0 == c).count(), 1, "{got:?}");
    assert!(e.iter().any(|e| matches!(e, Event::CopyHands { .. })), "{e:?}");
    // With only one person there, the copy falls on them again.
    let mut s = with(&["too_many_hands"]);
    s.player.yaw = 0.0;
    s.player.pitch = 0.0;
    let one = put(&mut s, 2.0, 0.0, 5000.0);
    s.enemy_mut(one).unwrap().kind = "barrel".into();
    let there = at(&s, one);
    face(&mut s, there);
    let e = [blow(&mut s), go(&mut s, 0.6, 0)].concat();
    assert_eq!(hits(&e).iter().filter(|h| h.0 == one).count(), 2);
}

#[test]
fn handstand_lands_a_slam_on_your_hands_and_lets_you_jump_at_once_higher() {
    let mut s = with(&["handstand"]);
    let floor = s.player.pos.y;
    s.player.pos.y = floor + 6.0;
    (s.player.peak, s.player.vel, s.player.on_ground) = (floor + 6.0, Vec3::new(0.0, -10.0, 0.0), false);
    s.player.slamming = true;
    let mut landed = false;
    for _ in 0..HZ {
        let e = go(&mut s, 1.0 / HZ as f32, 0);
        if e.iter().any(|e| matches!(e, Event::Handstand { .. })) {
            landed = true;
            break;
        }
    }
    assert!(landed && s.player.since_hands < 0.1, "{}", s.player.since_hands);
    let start = s.player.pos.y;
    let mut top = start;
    go(&mut s, 0.02, Input::JUMP);
    for _ in 0..HZ {
        go(&mut s, 1.0 / HZ as f32, 0);
        top = top.max(s.player.pos.y);
        if s.player.on_ground { break; }
    }
    assert!(top - start > 3.5, "jumped only {:.2}", top - start);
}

#[test]
fn piston_builds_pressure_on_any_hit_and_launches_you_on_a_full_lift() {
    let mut s = with(&["piston"]);
    s.player.yaw = 0.0;
    s.player.pitch = 0.0;
    let ids: Vec<u32> = [(1.8, 0.0), (2.4, 0.4), (2.5, -0.4)].into_iter().map(|(ahead, side)| put(&mut s, ahead, side, 5000.0)).collect();
    // The same row of hits that Lift does not touch builds it too.
    for round in 0..6 {
        let there = at(&s, ids[round % 3]);
        face(&mut s, there);
        let e = blow(&mut s);
        if s.run.as_ref().unwrap().steam >= 1.0 {
            assert!(e.iter().any(|e| matches!(e, Event::Whistle { .. })), "{e:?}");
            break;
        }
    }
    let r = s.run.as_ref().unwrap();
    assert!(r.steam >= 1.0, "steam {:.2}", r.steam);
    // Lift now drags you through everybody in front.
    for id in &ids {
        let look = sim::look_dir(s.player.yaw, 0.0);
        let side = Vec3::new(-look.z, 0.0, look.x);
        let i = ids.iter().position(|x| x == id).unwrap() as f32;
        s.enemy_mut(*id).unwrap().pos = s.player.pos + look * (2.0 + i * 1.4) + side * (i - 1.0) * 0.25;
        s.enemy_mut(*id).unwrap().on_ground = true;
    }
    let there = at(&s, ids[1]);
    face(&mut s, there);
    let start = s.player.pos;
    let e = [go(&mut s, 0.02, Input::SECOND), go(&mut s, 0.5, 0)].concat();
    assert!(e.iter().any(|e| matches!(e, Event::Launch { .. })), "{e:?}");
    assert!(s.run.as_ref().unwrap().steam < 0.5, "steam {}", s.run.as_ref().unwrap().steam);
    let got: Vec<u32> = hits(&e).into_iter().map(|h| h.0).collect();
    assert!(ids.iter().all(|id| got.contains(id)), "{got:?}");
    assert!(sim::player::flat(s.player.pos - start).length() > 3.0, "moved only {}", sim::player::flat(s.player.pos - start).length());
}

#[test]
fn the_bench_and_card_words_name_the_arm_each_part_sits_on() {
    let mut s = Sim::new(data(), "grey_room", 3).unwrap();
    s.enemies.clear();
    s.step(&Input::default(), &[Command::Run("gauntlets".into())]);
    go(&mut s, 0.6, 0);
    s.step(&Input::default(), &[Command::Give(Thing::Part("piston".into()))]);
    s.step(&Input::default(), &[Command::Give(Thing::Part("handstand".into()))]);
    let r = s.run.as_ref().unwrap();
    assert_eq!((r.in_place(&s.data, "Right arm").map(String::as_str), r.in_place(&s.data, "Left arm").map(String::as_str)), (Some("piston"), Some("handstand")));
    let b = gifts::bench(&s.data, r);
    assert_eq!(b.slots.iter().map(|x| x.place.as_str()).collect::<Vec<_>>(), ["Fists", "Right arm", "Left arm", "Masks"]);
    let part = |place: &str| b.slots.iter().find(|x| x.place == place).and_then(|x| x.part.as_ref()).map(|x| (x.id.as_str(), x.place.as_str()));
    assert_eq!(part("Right arm"), Some(("piston", "Right arm")));
    assert_eq!(part("Left arm"), Some(("handstand", "Left arm")));
    assert_eq!(part("Masks"), None);
    // A card says which arm it is going for, and what it would replace there.
    let card = |id: &str| sim::run::Card { what: Thing::Part(id.into()), rank: 0, price: 0 };
    assert_eq!(gifts::words(&s.data, r, &card("too_many_hands")).more, "Right arm, into your sack");
    // Moving Piston to the open arm through the smith changes both labels.
    s.run.as_mut().unwrap().practice = true;
    gifts::work(&mut s, gifts::Work::TakeOff("handstand"));
    gifts::work(&mut s, gifts::Work::PutOn { part: "piston", instead: None, at: Some("Left arm") });
    let r = s.run.as_ref().unwrap();
    assert_eq!((r.in_place(&s.data, "Right arm").map(String::as_str), r.in_place(&s.data, "Left arm").map(String::as_str)), (None, Some("piston")));
    let b = gifts::bench(&s.data, r);
    assert_eq!(b.slots.iter().find(|x| x.place == "Left arm").and_then(|x| x.part.as_ref()).map(|x| x.place.as_str()), Some("Left arm"));
    assert_eq!(gifts::words(&s.data, r, &card("piston")).more, "Left arm");
}
