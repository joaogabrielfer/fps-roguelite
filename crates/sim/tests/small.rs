//! Somebody big in a normal room: behind a double door, behind a small skull, or only walking by.

use sim::data::DoorKind;
use sim::enemy::Act;
use sim::gifts::{Ask, Thing};
use sim::run::{Phase, Run};
use sim::world::Hurt;
use sim::{Command, Data, Event, HZ, Input, Sim, Vec3};
use std::path::Path;
use std::sync::Arc;

fn data() -> Arc<Data> {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    Arc::new(Data::from_table(Data::load(root).unwrap().raw, vec![]).unwrap())
}
fn room(map: &str) -> Sim {
    let mut s = Sim::new(data(), "grey_room", 7).unwrap();
    s.step(&Input::default(), &[Command::Run("whip".into()), Command::Visit(map.into()), Command::Safe(true)]);
    sim::run::empty(&mut s);
    s
}
fn the(s: &Sim) -> &Run {
    s.run.as_ref().unwrap()
}
fn wait(s: &mut Sim, seconds: f32) -> Vec<Event> {
    let mut all = vec![];
    for _ in 0..(seconds * HZ as f32) as u32 {
        s.step(&Input { yaw: s.player.yaw, ..Default::default() }, &[]);
        s.check().unwrap();
        all.extend(s.events.clone());
    }
    all
}
fn add(s: &mut Sim, kind: &str) -> u32 {
    s.step(&Input::default(), &[Command::Add { kind: kind.into(), count: 1 }]);
    // The short intro is tested in intro.rs; here the fight can begin.
    sim::intro::skip(s);
    the(s).small.as_ref().unwrap().id
}
fn hit(s: &mut Sim, id: u32, damage: f32) {
    s.hurt(id, Hurt { damage, push: Vec3::new(9.0, 9.0, 0.0), knock: true, ..Default::default() });
}

#[test]
fn he_walks_by_and_leaves() {
    let d = data();
    let mut seen = 0;
    for map in d.run.act.iter().flat_map(|a| &a.rooms) {
        let mut s = room(map);
        s.step(&Input::default(), &[Command::Add { kind: "gentleman".into(), count: 1 }]);
        // Some rooms have no way without steps. He doesn't come there.
        let Some(small) = the(&s).small.clone() else { continue };
        assert!(small.calm);
        seen += 1;
        wait(&mut s, 0.2);
        // Nobody has to be killed for the doors to open.
        assert_eq!(s.crowd(), 0, "{map}");
        let mut t = 0.0;
        while the(&s).small.is_some() && t < 95.0 {
            wait(&mut s, 1.0);
            t += 1.0;
        }
        assert!(t < 80.0, "{map}: he is still at {:?} after {t} seconds", s.enemies.first().map(|e| e.pos));
        assert_eq!(the(&s).health, the(&s).most_health);
    }
    assert!(seen >= 6, "only {seen} rooms");
}

#[test]
fn he_fights_when_you_hit_him_and_pays() {
    let mut s = room("bandstand");
    let id = add(&mut s, "gentleman");
    wait(&mut s, 1.5);
    hit(&mut s, id, 10.0);
    wait(&mut s, 0.1);
    assert!(!the(&s).small.as_ref().unwrap().calm);
    let e = s.enemy(id).unwrap();
    assert!(e.down <= 0.0 && e.crowd, "he stays on his feet");
    assert_eq!(s.crowd(), 1);
    // Sooner or later he comes after you.
    let warned = wait(&mut s, 12.0).iter().any(|e| matches!(e, Event::Warn { enemy, .. } if *enemy == id));
    assert!(warned);
    hit(&mut s, id, 1e6);
    let all = wait(&mut s, 2.5);
    assert!(all.iter().any(|e| matches!(e, Event::SmallDown { .. })));
    assert_eq!(the(&s).ask, Ask::Door(DoorKind::Cursed));
    assert!(the(&s).cards.iter().all(|c| c.rank == 2));
}

#[test]
fn the_arms_go_over_whoever_slides() {
    let run = |low: bool| {
        let mut s = room("bandstand");
        let id = add(&mut s, "gentleman");
        hit(&mut s, id, 10.0);
        s.step(&Input::default(), &[Command::Safe(false)]);
        let mut twirled = false;
        for _ in 0..HZ * 12 {
            let at = s.enemy(id).unwrap().pos + Vec3::new(1.5, 0.0, 0.0);
            let turns = the(&s).small.as_ref().unwrap().twirl.is_some_and(|t| t > s.data.night.small.twirl[0]);
            // Only what the arms do.
            if turns {
                twirled = true;
                (s.player.pos, s.player.vel) = (at, if low { Vec3::new(9.0, 0.0, 0.0) } else { Vec3::ZERO });
            } else if twirled {
                break;
            } else {
                s.player.pos = at + Vec3::new(7.0, 0.0, 0.0);
            }
            s.step(&Input { buttons: if low { Input::SLIDE } else { 0 }, ..Default::default() }, &[]);
        }
        assert!(twirled);
        the(&s).health < the(&s).most_health
    };
    assert!(run(false));
    assert!(!run(true));
}

#[test]
fn behind_a_double_door_somebody_guards_both() {
    let mut s = room("bandstand");
    wait(&mut s, 1.5);
    assert_eq!(the(&s).phase, Phase::Clear);
    let at = s.map_def().room.as_ref().unwrap().exit[0].at;
    s.run.as_mut().unwrap().doors[0] = DoorKind::Double;
    s.player.pos = at;
    s.step(&Input::default(), &[]);
    sim::intro::skip(&mut s);
    let small = the(&s).small.clone().expect("somebody guards it");
    assert_eq!(small.kind, "big_mouth");
    assert!(the(&s).gifts.is_empty() && the(&s).cards.is_empty(), "nothing before that");
    sim::run::empty(&mut s);
    hit(&mut s, small.id, 1e6);
    wait(&mut s, 2.0);
    assert_eq!(the(&s).ask, Ask::Door(DoorKind::Part));
    s.step(&Input::default(), &[Command::Pick(0)]);
    assert_eq!(the(&s).ask, Ask::Door(DoorKind::Mask));
    s.step(&Input::default(), &[Command::Pick(0)]);
    // And that was the only one in this act.
    for _ in 0..30 {
        sim::gifts::doors(&mut s);
        assert!(!the(&s).doors.iter().any(|d| matches!(d, DoorKind::Double | DoorKind::Small | DoorKind::Question)));
    }
}

#[test]
fn the_breath_goes_down_the_wrong_way() {
    let mut s = room("bandstand");
    let id = add(&mut s, "big_mouth");
    wait(&mut s, 1.0);
    let most = the(&s).small.as_ref().unwrap().most;
    s.enemy_mut(id).unwrap().act = Act::Wind(0.5);
    hit(&mut s, id, 1.0);
    let e = s.enemy(id).unwrap();
    assert!(e.alive() && e.health < most * 0.92, "{} of {most}", e.health);
    assert!(matches!(e.act, Act::Rest(_)));
}

#[test]
fn the_chair_brings_somebody_and_only_royal() {
    let mut s = room("bandstand");
    s.step(&Input::default(), &[Command::Give(Thing::Item("thirteenth_chair".into())), Command::Visit("fish_quay".into())]);
    sim::intro::skip(&mut s);
    let id = the(&s).small.as_ref().expect("in every act").id;
    sim::run::empty(&mut s);
    hit(&mut s, id, 1e6);
    wait(&mut s, 2.0);
    assert_eq!(the(&s).ask, Ask::Small);
    assert_eq!(the(&s).cards.len(), 3);
    assert!(the(&s).cards.iter().all(|c| c.rank == 2));
}

#[test]
fn teeth_make_you_stronger_with_the_crown() {
    let mut s = room("bandstand");
    let id = add(&mut s, "godmother");
    s.step(&Input::default(), &[Command::Give(Thing::Item("crown_of_teeth".into())), Command::Teeth(0)]);
    let plain = |s: &mut Sim| (0..40).map(|_| sim::run::worth(s, id, 10.0).0).fold(f32::MAX, f32::min);
    let before = plain(&mut s);
    s.step(&Input::default(), &[Command::Teeth(100)]);
    assert!((plain(&mut s) / before - 1.4).abs() < 0.01);
}

#[test]
fn he_comes_in_the_middle_of_a_fight_and_not_at_its_start() {
    // Always, so it doesn't take a hundred nights to see him.
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let mut raw = Data::load(root).unwrap().raw;
    raw["night"]["small"]["walks"] = toml::Value::Float(1.0);
    let d = Arc::new(Data::from_table(raw, vec![]).unwrap());
    let [soon, late] = d.night.small.comes;
    let mut seen = 0;
    for seed in 1..=6 {
        let mut s = Sim::new(d.clone(), "grey_room", seed).unwrap();
        s.step(&Input::default(), &[Command::Run("whip".into()), Command::Room(1), Command::Safe(true)]);
        assert!(the(&s).small.is_none());
        let mut fought = 0.0;
        for _ in 0..HZ * 20 {
            s.step(&Input::default(), &[]);
            fought += if the(&s).phase == Phase::Fight { 1.0 / HZ as f32 } else { 0.0 };
            if s.events.iter().any(|e| matches!(e, Event::Small { calm: true, .. })) {
                assert!(fought >= soon - 0.1 && fought <= late + 0.1, "after {fought}");
                seen += 1;
                // The picture lets him walk on alone.
                let was: Vec<_> = s.enemies.iter().map(|e| e.pos).collect();
                sim::small::stroll(&mut s, 0.5, false).unwrap();
                let moved = s.enemies.iter().zip(was).filter(|(e, p)| e.pos != *p).count();
                assert_eq!(moved, 1);
                break;
            }
        }
    }
    assert!(seen >= 4, "only {seen} times");
}

#[test]
fn he_comes_only_once_in_a_night() {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let mut raw = Data::load(root).unwrap().raw;
    raw["night"]["small"]["walks"] = toml::Value::Float(1.0);
    let d = Arc::new(Data::from_table(raw, vec![]).unwrap());
    let mut most = 0;
    for seed in 1..=3 {
        let mut s = Sim::new(d.clone(), "grey_room", seed).unwrap();
        s.step(&Input::default(), &[Command::Run("whip".into()), Command::Safe(true)]);
        let mut seen = 0;
        // Through all three acts, one after the other.
        for room in 1..=13 {
            s.step(&Input::default(), &[Command::Room(room)]);
            for _ in 0..HZ * 13 {
                s.step(&Input::default(), &[]);
                seen += s.events.iter().filter(|e| matches!(e, Event::Small { calm: true, .. })).count();
            }
        }
        assert!(seen <= 1, "{seen} times with seed {seed}");
        most = most.max(seen);
    }
    assert_eq!(most, 1);
}
