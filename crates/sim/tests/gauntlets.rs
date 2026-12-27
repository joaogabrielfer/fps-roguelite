//! The gauntlets: two fists that send people flying, lift them up, and have no parts yet.

use sim::data::DoorKind;
use sim::enemy::Enemy;
use sim::gifts::{Gift, Thing};
use sim::run::Phase;
use sim::{Command, Data, Event, HZ, Input, Sim, Vec3};
use std::path::Path;
use std::sync::Arc;

fn data() -> Arc<Data> {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    Arc::new(Data::from_table(Data::load(root).unwrap().raw, vec![]).unwrap())
}
/// The grey room on the free floor, with the gauntlets.
fn with() -> Sim {
    let mut s = Sim::new(data(), "grey_room", 3).unwrap();
    s.enemies.clear();
    s.step(&Input::default(), &[Command::Weapon("gauntlets".into())]);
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
fn put(s: &mut Sim, ahead: f32, side: f32) -> u32 {
    let id = 1000 + s.enemies.len() as u32;
    let look = sim::look_dir(s.player.yaw, 0.0);
    let at = s.player.pos + look * ahead + Vec3::new(-look.z, 0.0, look.x) * side;
    let mut e = Enemy::new(id, "dummy", &s.data.enemies["dummy"], at, 0.0);
    e.on_ground = true;
    s.enemies.push(e);
    id
}
fn at(s: &Sim, id: u32, high: f32) -> Vec3 {
    s.enemy(id).unwrap().pos + Vec3::Y * high
}
fn hits(e: &[Event]) -> Vec<(u32, f32, bool, bool)> {
    e.iter().filter_map(|e| if let Event::Hit { enemy, damage, sweet, crit, .. } = e { Some((*enemy, *damage, *sweet, *crit)) } else { None }).collect()
}
fn punch(s: &mut Sim) -> Vec<Event> {
    let mut e = go(s, 0.02, Input::ATTACK);
    e.extend(go(s, 0.15, 0));
    e
}
fn lift(s: &mut Sim) -> Vec<Event> {
    let mut e = go(s, 0.02, Input::SECOND);
    e.extend(go(s, 0.15, 0));
    e
}

#[test]
fn the_closest_two_are_hit_and_not_a_third() {
    let mut s = with();
    s.player.yaw = 0.0;
    s.player.pitch = 0.0;
    let (center, near, far) = (put(&mut s, 2.0, 0.0), put(&mut s, 2.4, 0.6), put(&mut s, 2.4, -0.9));
    let there = at(&s, center, 0.9);
    face(&mut s, there);
    let e = punch(&mut s);
    let got: Vec<u32> = e.iter().take_while(|e| !matches!(e, Event::Crash { .. })).filter_map(|e| if let Event::Hit { enemy, .. } = e { Some(*enemy) } else { None }).collect();
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(got.contains(&center) && got.contains(&near) && !got.contains(&far), "{got:?}");
}

#[test]
fn a_punched_person_hurts_the_one_they_fly_into() {
    let mut s = with();
    s.player.yaw = 0.0;
    s.player.pitch = 0.0;
    let (one, two) = (put(&mut s, 1.8, 0.0), put(&mut s, 4.55, 0.0));
    let there = at(&s, one, 0.9);
    face(&mut s, there);
    s.enemy_mut(one).unwrap().health = 500.0;
    s.enemy_mut(two).unwrap().health = 500.0;
    let e = [punch(&mut s), go(&mut s, 0.5, 0)].concat();
    assert!(e.iter().any(|e| matches!(e, Event::Crash { enemy, into: Some(other), .. } if *enemy == one && *other == two)), "{e:?}");
    let hurt = hits(&e).into_iter().filter(|h| h.0 == two).map(|h| h.1).sum::<f32>();
    assert!(hurt > 0.0, "{e:?}");
}

#[test]
fn lift_takes_exactly_one_person_up_to_at_least_two_and_a_half_metres() {
    let mut s = with();
    s.player.yaw = 0.0;
    s.player.pitch = 0.0;
    let (one, two) = (put(&mut s, 1.4, 0.0), put(&mut s, 2.9, 0.9));
    let there = at(&s, one, 0.9);
    face(&mut s, there);
    s.enemy_mut(one).unwrap().health = 500.0;
    s.enemy_mut(two).unwrap().health = 500.0;
    let (y1, y2) = (s.enemy(one).unwrap().pos.y, s.enemy(two).unwrap().pos.y);
    let e = lift(&mut s);
    let direct = e.iter().take_while(|e| !matches!(e, Event::Crash { .. })).filter_map(|e| if let Event::Hit { enemy, .. } = e { Some(*enemy) } else { None }).collect::<Vec<_>>();
    assert_eq!(direct, vec![one]);
    let (mut top, mut other_top) = (0.0f32, 0.0f32);
    for _ in 0..HZ {
        go(&mut s, 1.0 / HZ as f32, 0);
        top = top.max(s.enemy(one).unwrap().pos.y - y1);
        other_top = other_top.max(s.enemy(two).unwrap().pos.y - y2);
    }
    assert!(top >= 2.5, "{top}");
    assert!(other_top < 0.5, "{other_top}");
}

#[test]
fn lift_always_sends_them_above_you() {
    // You stand, jump up, or come down from high, and they are on the ground, light and heavy.
    for (high, rises) in [(0.0, 0.0), (0.4, 9.5), (2.0, 7.0), (2.2, -4.0)] {
        for kind in ["dummy", "fire_eater"] {
            let mut s = with();
            (s.player.yaw, s.player.pitch) = (0.0, 0.0);
            let id = put(&mut s, 1.5, 0.0);
            let e = s.enemy_mut(id).unwrap();
            (e.kind, e.health) = (kind.into(), 5000.0);
            s.player.pos.y += high;
            (s.player.vel.y, s.player.on_ground) = (rises, false);
            let there = at(&s, id, 0.9);
            face(&mut s, there);
            assert_eq!(hits(&lift(&mut s)).len(), 1, "{kind} from {high}");
            let (mut top, mut mine) = (0.0f32, 0.0f32);
            for _ in 0..HZ {
                go(&mut s, 1.0 / HZ as f32, 0);
                (top, mine) = (top.max(s.enemy(id).unwrap().pos.y), mine.max(s.player.pos.y));
            }
            assert!(top > mine + 1.9, "{kind} from {high}: {top} and you {mine}");
        }
    }
}

#[test]
fn heavy_ones_go_up_less_but_still_over_you() {
    for high in [0.0, 1.5] {
        let up = |kind: &str| {
            let mut s = with();
            (s.player.yaw, s.player.pitch) = (0.0, 0.0);
            let id = put(&mut s, 2.6, 0.0);
            let e = s.enemy_mut(id).unwrap();
            // It has just stumbled as often as it can.
            (e.kind, e.health, e.shaken, e.since_hurt) = (kind.into(), 5000.0, 9.0, 0.1);
            s.player.pos.y += high;
            s.player.on_ground = high <= 0.0;
            let there = at(&s, id, 1.0);
            face(&mut s, there);
            assert_eq!(hits(&lift(&mut s)).len(), 1, "{kind} from {high}");
            let (mut top, mut mine) = (0.0f32, 0.0f32);
            for _ in 0..HZ {
                go(&mut s, 1.0 / HZ as f32, 0);
                (top, mine) = (top.max(s.enemy(id).unwrap().pos.y), mine.max(s.player.pos.y));
            }
            (top - mine, high)
        };
        let (light, huddle, head) = (up("dummy"), up("huddle"), up("big_head"));
        assert!(light.0 > huddle.0 + 1.0 && huddle.0 > head.0 && head.0 > 0.3, "{light:?} {huddle:?} {head:?}");
    }
}

#[test]
fn whoever_you_lift_can_be_punched_the_whole_time_they_are_up() {
    // You stay on the ground or jump after them, and punch early, at the top, or when they come down.
    for jumps in [false, true] {
        for wait in [0.35, 0.5, 0.65, 0.8] {
            let mut s = with();
            (s.player.yaw, s.player.pitch) = (0.0, 0.0);
            let id = put(&mut s, 1.6, 0.0);
            s.enemy_mut(id).unwrap().health = 5000.0;
            let there = at(&s, id, 0.9);
            face(&mut s, there);
            assert_eq!(hits(&lift(&mut s)).len(), 1);
            go(&mut s, wait, if jumps { Input::JUMP } else { 0 });
            assert!(!s.enemy(id).unwrap().on_ground, "down already after {wait}");
            let there = at(&s, id, 0.9);
            face(&mut s, there);
            let (from, far) = (s.player.pos.y, there.distance(s.player.eye(&s.data.movement)));
            let e = punch(&mut s);
            assert!(hits(&e).iter().any(|h| h.0 == id), "jumps {jumps}, {wait} s: {far} m away");
            // And you don't end up on the roofs.
            let mut top = from;
            for _ in 0..HZ {
                go(&mut s, 1.0 / HZ as f32, 0);
                top = top.max(s.player.pos.y);
            }
            assert!(top - from < 4.0, "{}", top - from);
        }
    }
}

#[test]
fn a_punch_on_somebody_in_the_air_pushes_them_clearly_further() {
    let run = |aloft: bool| {
        let mut s = with();
        s.player.yaw = 0.0;
        s.player.pitch = 0.0;
        let id = put(&mut s, 2.0, 0.0);
        s.enemy_mut(id).unwrap().health = 500.0;
        if aloft {
            let e = s.enemy_mut(id).unwrap();
            e.thrown = true;
            e.on_ground = false;
            e.pos.y += 0.5;
        }
        let there = at(&s, id, 0.9);
        face(&mut s, there);
        let before = s.enemy(id).unwrap().pos;
        let e = [punch(&mut s), go(&mut s, 0.15, 0)].concat();
        assert!(hits(&e).iter().any(|h| h.0 == id), "{e:?}");
        s.enemy(id).unwrap().pos.distance(before)
    };
    let (ground, air) = (run(false), run(true));
    assert!(air > ground * 1.35, "ground {ground}, air {air}");
}

#[test]
fn fist_alternates_and_does_not_change_with_the_second_attack() {
    let mut s = with();
    assert_eq!(s.arms.fist, 0);
    punch(&mut s);
    assert_eq!(s.arms.fist, 1);
    go(&mut s, 0.35, 0);
    punch(&mut s);
    assert_eq!(s.arms.fist, 2);
    go(&mut s, 0.35, 0);
    lift(&mut s);
    assert_eq!(s.arms.fist, 2);
    let fresh = s.arms.clone().put_away(&s.data);
    assert_eq!(fresh.fist, 0);
}

#[test]
fn a_boss_does_not_fly() {
    let mut s = with();
    s.player.yaw = 0.0;
    s.player.pitch = 0.0;
    let boss = put(&mut s, 1.8, 0.0);
    s.enemies.last_mut().unwrap().kind = "barrel".into();
    s.enemies.last_mut().unwrap().health = 4000.0;
    let before = s.enemy(boss).unwrap().pos;
    let there = at(&s, boss, 1.5);
    face(&mut s, there);
    let e = punch(&mut s);
    assert!(hits(&e).iter().any(|h| h.0 == boss), "{e:?}");
    go(&mut s, 0.2, 0);
    let e2 = s.enemy(boss).unwrap();
    assert!(!e2.thrown && e2.down <= 0.0 && e2.pos.distance(before) < 0.05, "{}", e2.pos.distance(before));

    // A small boss stays on their feet too.
    let mut s = with();
    let small = put(&mut s, 1.8, 0.0);
    {
        let e = s.enemies.last_mut().unwrap();
        e.kind = "big_mouth".into();
        e.health = 2200.0;
        e.pos = s.player.pos + sim::look_dir(s.player.yaw, 0.0) * 1.8;
    }
    let there = at(&s, small, 1.6);
    face(&mut s, there);
    let e = punch(&mut s);
    assert!(hits(&e).iter().any(|h| h.0 == small), "{e:?}");
    go(&mut s, 0.2, 0);
    let e = s.enemy(small).unwrap();
    assert!(!e.thrown && e.down <= 0.0, "small boss flew");
}

#[test]
fn a_run_with_gauntlets_offers_doors_and_level_ups_for_twelve_rooms() {
    let mut s = Sim::new(data(), "grey_room", 7).unwrap();
    s.step(&Input::default(), &[Command::Run("gauntlets".into())]);
    for room in 0..12u32 {
        // Whatever somebody big in the last room left. Time waits until you've chosen.
        go(&mut s, 0.05, 0);
        for _ in 0..10 {
            if !s.run.as_ref().unwrap().cards.is_empty() {
                s.step(&Input::default(), &[Command::Pick(0)]);
            }
        }
        go(&mut s, 0.9, 0);
        sim::run::empty(&mut s);
        s.enemies.clear();
        go(&mut s, 0.1, 0);
        assert_eq!(s.run.as_ref().unwrap().phase, Phase::Clear, "room {room}");
        let doors = s.run.as_ref().unwrap().doors.clone();
        assert!(!doors.is_empty() && !doors.contains(&DoorKind::Part), "room {room}: {doors:?}");
        s.step(&Input::default(), &[Command::LevelUp]);
        let cards = s.run.as_ref().unwrap().cards.clone();
        assert!(!cards.is_empty(), "no level-up cards in room {room}");
        assert!(cards.iter().all(|c| !matches!(c.what, Thing::Part(_))), "{cards:?}");
        assert!(
            cards.iter().all(|c| !matches!(&c.what, Thing::Stat(st) if s.data.run.cards[st].magazine)),
            "a magazine card came for the gauntlets: {cards:?}"
        );
        s.step(&Input::default(), &[Command::Pick(0)]);
        s.step(&Input::default(), &[Command::Offer(DoorKind::Part)]);
        assert!(!s.run.as_ref().unwrap().cards.is_empty(), "a part door was empty in room {room}");
        for _ in 0..10 {
            if s.run.as_ref().unwrap().cards.is_empty() {
                break;
            }
            s.step(&Input::default(), &[Command::Pick(0)]);
        }
        s.run.as_mut().unwrap().gifts.push_back(Gift::Part);
        go(&mut s, 0.05, 0);
        assert!(!s.run.as_ref().unwrap().cards.is_empty(), "a part gift was empty in room {room}");
        for _ in 0..10 {
            if s.run.as_ref().unwrap().cards.is_empty() {
                break;
            }
            s.step(&Input::default(), &[Command::Pick(0)]);
        }
        assert!(s.run.as_ref().unwrap().cards.is_empty(), "cards left in room {room}");
        if room < 11 {
            let at = s.map_def().room.as_ref().unwrap().exit[0].at;
            s.run.as_mut().unwrap().doors[0] = DoorKind::Vault;
            s.player.pos = at;
            go(&mut s, 0.05, 0);
            assert_eq!(s.run.as_ref().unwrap().room, room + 1, "still in room {room}");
        }
    }
    // The smith has nothing to fit and does not leave an empty table.
    s.step(&Input::default(), &[Command::Smith]);
    assert!(!s.run.as_ref().unwrap().cards.is_empty(), "the smith showed nothing");
}

#[test]
fn the_same_seed_gives_the_same_result_twice() {
    let play = || {
        let mut s = Sim::new(data(), "grey_room", 42).unwrap();
        s.step(&Input::default(), &[Command::Run("gauntlets".into())]);
        go(&mut s, 0.9, 0);
        s.step(&Input::default(), &[Command::Add { kind: "reveller".into(), count: 4 }]);
        for t in 0..900 {
            let buttons = match t % 90 {
                0 | 1 => Input::ATTACK,
                20 | 21 => Input::SECOND,
                _ => 0,
            };
            let input = Input {
                x: if t % 120 < 60 { 0.4 } else { -0.4 },
                z: if t % 80 < 40 { 1.0 } else { 0.3 },
                yaw: s.player.yaw + if t % 200 < 100 { 0.004 } else { -0.004 },
                pitch: 0.0,
                buttons,
            };
            s.step(&input, &[]);
            s.check().unwrap();
        }
        s.fingerprint()
    };
    assert_eq!(play(), play());
}

fn volley(weapon: &str) -> Vec<(u32, f32, bool, bool)> {
    let mut s = Sim::new(data(), "grey_room", 9).unwrap();
    s.enemies.clear();
    s.step(&Input::default(), &[Command::Weapon(weapon.into())]);
    go(&mut s, 0.6, 0);
    let near = put(&mut s, 2.2, 0.0);
    let far = put(&mut s, 6.5, 0.0);
    s.enemy_mut(near).unwrap().health = 500.0;
    s.enemy_mut(far).unwrap().health = 500.0;
    let there = at(&s, if weapon == "whip" { far } else { near }, 0.9);
    face(&mut s, there);
    let e = go(&mut s, 0.02, Input::ATTACK);
    let mut all = e;
    all.extend(go(&mut s, 0.3, 0));
    hits(&all)
}

#[test]
fn the_other_weapons_are_unchanged() {
    let d = data();
    for id in ["whip", "shotgun", "revolver"] {
        assert_eq!(d.weapons[id].attack.run_up, 0.0, "{id}");
    }
    let whip = volley("whip");
    let shotgun = volley("shotgun");
    let revolver = volley("revolver");
    assert_eq!(whip, vec![(1000, 16.800001, false, false), (1001, 28.0, false, false)], "{whip:?}");
    assert_eq!(shotgun, vec![(1000, 90.0, false, false)], "{shotgun:?}");
    assert_eq!(revolver, vec![(1000, 36.0, false, false)], "{revolver:?}");
}

/// One press, and long enough for its blow to land and the wait after it to be over.
fn blow(s: &mut Sim) -> Vec<Event> {
    let mut e = go(s, 0.02, Input::ATTACK);
    while s.arms.cooldown > 0.0 {
        e.extend(go(s, 1.0 / HZ as f32, 0));
    }
    e
}
fn big(s: &mut Sim, kind: &str) -> u32 {
    let id = put(s, 2.0, 0.0);
    let e = s.enemies.last_mut().unwrap();
    (e.kind, e.health) = (kind.into(), 5000.0);
    // They don't walk away in the grey room, but a blow moves them.
    let there = at(s, id, 1.2);
    face(s, there);
    id
}
/// Back to where they stood, so that only what a blow does to them counts.
fn stand(s: &mut Sim, id: u32) {
    let look = sim::look_dir(s.player.yaw, 0.0);
    let to = s.player.pos + look * 2.0;
    let e = s.enemy_mut(id).unwrap();
    (e.pos, e.vel) = (to, Vec3::ZERO);
}

#[test]
fn the_blows_come_in_a_row_and_the_last_is_the_hardest() {
    let mut s = with();
    let id = big(&mut s, "dummy");
    let mut hard = vec![];
    for i in 0..5 {
        assert_eq!(s.arms.next, i % 4);
        s.enemies.retain(|e| e.id != id);
        let mut e = Enemy::new(id, "dummy", &s.data.enemies["dummy"], s.player.pos + sim::look_dir(s.player.yaw, 0.0) * 2.0, 0.0);
        (e.on_ground, e.health) = (true, 5000.0);
        s.enemies.push(e);
        let e = blow(&mut s);
        hard.push(hits(&e).iter().find(|h| h.0 == id).unwrap_or_else(|| panic!("blow {i} missed: {e:?}")).1);
    }
    assert_eq!(hard[0], hard[1]);
    assert!(hard[2] > hard[1] * 1.2 && hard[3] > hard[2] * 1.7, "{hard:?}");
    assert_eq!(hard[4], hard[0], "after the last one it starts again");
}

#[test]
fn the_row_starts_again_after_a_pause_and_lift_does_not_break_it() {
    let mut s = with();
    blow(&mut s);
    blow(&mut s);
    assert_eq!(s.arms.next, 2);
    go(&mut s, 0.02, Input::SECOND);
    go(&mut s, 0.6, 0);
    blow(&mut s);
    assert_eq!(s.arms.blow, 2, "a lift in between keeps your place");
    go(&mut s, 1.0, 0);
    blow(&mut s);
    assert_eq!(s.arms.blow, 0, "after a pause it is the first one again");
}

#[test]
fn the_last_blow_throws_somebody_in_the_air_to_the_ground() {
    let mut s = with();
    let id = big(&mut s, "dummy");
    (s.arms.next, s.arms.idle) = (3, 0.0);
    let e = s.enemy_mut(id).unwrap();
    (e.pos.y, e.on_ground, e.thrown) = (e.pos.y + 1.4, false, true);
    go(&mut s, 0.02, Input::ATTACK);
    let mut fastest = 0.0f32;
    for _ in 0..HZ / 3 {
        go(&mut s, 1.0 / HZ as f32, 0);
        fastest = fastest.min(s.enemy(id).unwrap().vel.y);
    }
    assert!(fastest < -12.0, "{fastest}");
    assert!(s.enemy(id).unwrap().down > 0.0);
}

#[test]
fn somebody_big_stands_through_a_few_blows_and_falls_from_the_heavy_one() {
    let mut s = with();
    let id = big(&mut s, "big_head");
    for i in 0..3 {
        stand(&mut s, id);
        let from = s.enemy(id).unwrap().pos;
        let e = go(&mut s, 0.02, Input::ATTACK).into_iter().chain(go(&mut s, 0.15, 0)).collect::<Vec<_>>();
        assert!(hits(&e).iter().any(|h| h.0 == id), "blow {i} missed");
        let b = s.enemy(id).unwrap();
        assert!(b.down <= 0.0 && !b.thrown && b.on_ground, "it fell from blow {i}");
        assert!(b.pos.distance(from) < 1.2, "it only stumbles, and moved {}", b.pos.distance(from));
        while s.arms.cooldown > 0.0 {
            go(&mut s, 1.0 / HZ as f32, 0);
        }
    }
    stand(&mut s, id);
    blow(&mut s);
    assert!(s.enemy(id).unwrap().down > 0.0, "the heavy one brings it down");
}

#[test]
fn somebody_big_who_is_left_alone_stands_firm_again() {
    let mut s = with();
    let id = big(&mut s, "big_head");
    blow(&mut s);
    assert!(s.enemy(id).unwrap().shaken > 0.0);
    go(&mut s, 2.5, 0);
    assert_eq!(s.enemy(id).unwrap().shaken, 0.0);
    // And everybody else falls from the first one, as always.
    let mut s = with();
    let id = big(&mut s, "reveller");
    punch(&mut s);
    assert!(s.enemy(id).unwrap().down > 0.0);
}

#[test]
fn you_step_in_when_somebody_is_just_out_of_reach() {
    let go_at = |far: f32| {
        let mut s = with();
        s.player.pitch = 0.0;
        let id = put(&mut s, far, 0.0);
        let there = at(&s, id, 0.9);
        face(&mut s, there);
        let e = punch(&mut s);
        (s.player.speed(), hits(&e).iter().any(|h| h.0 == id))
    };
    assert!(go_at(4.3).1, "a step in reaches them");
    assert!(!go_at(8.0).1 && go_at(8.0).0 < 0.5, "nobody close, no step");
}
