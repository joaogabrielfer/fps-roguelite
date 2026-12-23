//! What a run gives you: doors, masks, parts, teeth and the stall. And the way to all of it.

use sim::data::DoorKind;
use sim::enemy::{Act, Enemy};
use sim::gifts::{Ask, Curse, Thing, Tooth, at_stall, fit, grow, words};
use sim::nav::Nav;
use sim::run::{Card, Phase, Run};
use sim::{Command, Data, Event, HZ, Input, Sim, Vec3};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

fn data() -> Arc<Data> {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    Arc::new(Data::from_table(Data::load(root).unwrap().raw, vec![]).unwrap())
}

/// A run in some room, with nobody in it and nobody coming.
fn cleared(weapon: &str, room: u32) -> Sim {
    let mut s = Sim::new(data(), "grey_room", 7).unwrap();
    s.step(&Input::default(), &[Command::Run(weapon.into()), Command::Room(room)]);
    wait(&mut s, 1.2);
    sim::run::empty(&mut s);
    s.enemies.clear();
    wait(&mut s, 0.1);
    assert_eq!(the(&s).phase, Phase::Clear);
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

fn give(s: &mut Sim, what: Thing) {
    s.step(&Input::default(), &[Command::Give(what)]);
}

fn put(s: &mut Sim, at: Vec3) -> usize {
    let id = 1000 + s.enemies.len() as u32;
    s.enemies.push(Enemy::new(id, "dummy", &s.data.enemies["dummy"], at, 0.0));
    s.enemies.len() - 1
}

/// Goes out through a door that has this.
fn out(s: &mut Sim, kind: DoorKind) {
    let at = s.map_def().room.as_ref().unwrap().exit[0].at;
    s.run.as_mut().unwrap().doors[0] = kind;
    s.player.pos = at;
    s.step(&Input::default(), &[]);
}

#[test]
fn every_door_leads_to_every_exit() {
    let d = data();
    for id in d.run.maps() {
        let def = &d.maps[id];
        let room = def.room.as_ref().unwrap();
        let solid = sim::map::build(def).unwrap();
        let nav = Nav::new(&solid);
        for x in &room.exit {
            // From just inside the way out, where the signs hang.
            let inside = |f: f32| x.at - (x.at * Vec3::new((x.size.x < x.size.z) as u8 as f32, 0.0, (x.size.z <= x.size.x) as u8 as f32)).normalize_or_zero() * f;
            let field = nav.field((0..8).find_map(|i| nav.under(inside(i as f32 * 0.5))), 1.3);
            for from in room.door.iter().chain([&def.spawn.at]) {
                assert!(nav.next(&field, *from, 1.3).is_some() || from.distance(x.at) < 3.0, "{id}: no way from {from} to {}", x.at);
            }
        }
        // And nobody comes out of a wall.
        for from in &room.door {
            let half = Vec3::new(0.4, 0.85, 0.4);
            assert!(solid.inside(*from + Vec3::Y * 0.95, half).is_none(), "{id}: the door at {from} is inside something");
        }
    }
}

#[test]
fn every_part_fits_and_every_card_has_words() {
    let d = data();
    let s = cleared("shotgun", 0);
    for (weapon, parts) in &d.parts {
        for id in parts.keys() {
            fit(&d, &BTreeMap::new(), weapon, std::slice::from_ref(id)).unwrap_or_else(|e| panic!("{weapon}, {id}: {e}"));
        }
    }
    for id in d.parts["shotgun"].keys() {
        let w = words(&d, the(&s), &Card { what: Thing::Part(id.clone()), rank: 0, price: 0 });
        assert!(!w.name.is_empty() && !w.text.is_empty() && !w.more.is_empty());
    }
    for (id, m) in &d.masks {
        assert_eq!(m.stitch.len(), 3, "{id}");
        for name in m.stitch.keys() {
            let w = words(&d, the(&s), &Card { what: Thing::Stitch { mask: id.clone(), name: name.clone() }, rank: 1, price: 0 });
            assert!(!w.name.is_empty() && !w.text.is_empty());
        }
    }
}

#[test]
fn doors_show_what_they_give() {
    let mut s = cleared("whip", 0);
    let doors = the(&s).doors.clone();
    assert_eq!(doors.len(), s.map_def().room.as_ref().unwrap().exit.len());
    assert!(doors.iter().all(|d| matches!(d, DoorKind::Part | DoorKind::Mask)) && doors[0] != doors[1], "{doors:?}");
    out(&mut s, DoorKind::Mask);
    assert_eq!((the(&s).room, &the(&s).ask), (1, &Ask::Door(DoorKind::Mask)));
    assert!(the(&s).cards.iter().all(|c| matches!(c.what, Thing::Mask(_))) && the(&s).cards.len() == 3);
    // The game waits.
    let at = s.player.pos;
    wait(&mut s, 0.5);
    assert_eq!(at, s.player.pos);
    s.step(&Input::default(), &[Command::Pick(0)]);
    assert!(the(&s).cards.is_empty() && the(&s).masks.len() == 1);

    let mut s = cleared("whip", 1);
    out(&mut s, DoorKind::Double);
    assert!(the(&s).fuller > 1.0);
    s.step(&Input::default(), &[Command::Leave]);
    assert_eq!(the(&s).ask, Ask::Door(DoorKind::Mask));
    s.step(&Input::default(), &[Command::Leave]);
    assert!(the(&s).cards.is_empty() && the(&s).parts.is_empty());
}

#[test]
fn a_curse_lasts_until_the_act_is_over() {
    let mut s = cleared("whip", 0);
    s.run.as_mut().unwrap().offered_curse = Curse::ThinSkin;
    out(&mut s, DoorKind::Cursed);
    assert!(the(&s).cards.iter().all(|c| c.rank == 2 && matches!(c.what, Thing::Stat(_))));
    s.step(&Input::default(), &[Command::Pick(0)]);
    assert_eq!(the(&s).curse, Some(Curse::ThinSkin));
    let next = the(&s).plan.iter().position(|p| p.act == 1).unwrap() as u32;
    s.step(&Input::default(), &[Command::Room(next - 1)]);
    assert_eq!(the(&s).curse, Some(Curse::ThinSkin));
    s.step(&Input::default(), &[Command::Room(next)]);
    assert_eq!(the(&s).curse, None);
}

#[test]
fn masks_grow_by_what_they_are_about() {
    let mut s = cleared("whip", 0);
    give(&mut s, Thing::Mask("eel".into()));
    let slide = the(&s).legs.slide.clone();
    grow(&mut s, "air_kills", 50.0);
    assert_eq!(the(&s).mask("eel").unwrap().level, 1);
    let first = s.data.masks["eel"].first;
    grow(&mut s, "slide_kills", first);
    assert_eq!(the(&s).mask("eel").unwrap().level, 2);
    assert!(s.events.iter().any(|e| matches!(e, Event::Grew { level: 2, .. })));
    assert_ne!(format!("{slide:?}"), format!("{:?}", the(&s).legs.slide), "longer slides");
    // Only one hook, until you buy another one.
    give(&mut s, Thing::Mask("bride".into()));
    assert_eq!(the(&s).masks.len(), 1);
    give(&mut s, Thing::Hook);
    give(&mut s, Thing::Mask("bride".into()));
    assert_eq!(the(&s).masks.len(), 2);
    for _ in 0..200 {
        grow(&mut s, "slide_kills", 100.0);
    }
    assert_eq!(the(&s).mask("eel").unwrap().level, s.data.run.masks.levels);
}

#[test]
fn parts_change_the_weapon_and_the_old_one_goes_into_the_sack() {
    let mut s = cleared("whip", 0);
    let range = the(&s).gear.attack.range;
    give(&mut s, Thing::Part("drovers_cord".into()));
    assert!((the(&s).gear.attack.range / range - 1.33).abs() < 0.01);
    give(&mut s, Thing::Part("three_tails".into()));
    assert_eq!((the(&s).parts.clone(), the(&s).sack.clone()), (vec!["three_tails".to_string()], vec!["drovers_cord".to_string()]));
    assert_eq!((the(&s).gear.attack.range, the(&s).gear.attack.pellets), (range, 3));
    give(&mut s, Thing::Part("needle".into()));
    give(&mut s, Thing::Part("spinning_top".into()));
    assert_eq!(the(&s).parts.len(), 3);
    // The workbench gives back what is in the sack.
    out(&mut s, DoorKind::Workbench);
    assert_eq!(the(&s).cards.len(), 1);
    s.step(&Input::default(), &[Command::Pick(0)]);
    assert!(the(&s).part("drovers_cord") && the(&s).sack == ["three_tails"]);
}

#[test]
fn a_fourth_part_asks_what_comes_off() {
    let mut s = cleared("shotgun", 0);
    for p in ["kickback", "long_tom", "hair_trigger"] {
        give(&mut s, Thing::Part(p.into()));
    }
    give(&mut s, Thing::Part("spur".into()));
    wait(&mut s, 0.05);
    assert_eq!((&the(&s).ask, the(&s).cards.len()), (&Ask::Swap("spur".into()), 3));
    s.step(&Input::default(), &[Command::Pick(1)]);
    assert!(the(&s).part("spur") && !the(&s).part("long_tom") && the(&s).sack == ["long_tom"]);
    give(&mut s, Thing::Part("widow_maker".into()));
    wait(&mut s, 0.05);
    s.step(&Input::default(), &[Command::Leave]);
    assert!(!the(&s).part("widow_maker") && the(&s).sack.contains(&"widow_maker".to_string()));
}

#[test]
fn teeth_fly_to_you_and_buy_things() {
    let calm = data().run.act[0].length;
    let mut s = cleared("whip", calm);
    assert_eq!((the(&s).place().map.as_str(), the(&s).stock.len()), ("cane_field", 4));
    s.teeth = (0..60).map(|i| Tooth { at: s.player.pos + Vec3::new(i as f32 * 0.1 - 3.0, 1.0, 2.0), vel: Vec3::ZERO, age: 0.0, coming: false }).collect();
    wait(&mut s, 2.0);
    assert_eq!((the(&s).teeth, s.teeth.len()), (60, 0));

    s.step(&Input::default(), &[Command::Talk]);
    assert!(the(&s).cards.is_empty(), "too far away");
    let stall = s.map_def().room.as_ref().unwrap().stall.unwrap();
    s.player.pos = stall.at + Vec3::new(0.0, 0.05, 1.5);
    wait(&mut s, 0.1);
    assert!(at_stall(&s));
    s.step(&Input::default(), &[Command::Talk]);
    assert_eq!(the(&s).ask, Ask::Stall);
    let hook = the(&s).cards.iter().position(|c| c.what == Thing::Hook).unwrap();
    s.step(&Input::default(), &[Command::Pick(hook)]);
    assert_eq!((the(&s).hooks, the(&s).teeth, the(&s).cards.len()), (2, 60 - s.data.run.teeth.hook, 3));
    let part = the(&s).cards.iter().position(|c| matches!(c.what, Thing::Part(_))).unwrap();
    s.step(&Input::default(), &[Command::Pick(part)]);
    assert!(s.events.iter().any(|e| matches!(e, Event::Poor)) && the(&s).parts.is_empty());
    s.step(&Input::default(), &[Command::Leave]);
    assert!(the(&s).cards.is_empty());
    // The way on has nothing behind it but the next room.
    out(&mut s, DoorKind::Onward);
    assert!(the(&s).cards.is_empty() && the(&s).place().act == 1);
}

#[test]
fn a_slam_on_the_bell_stops_everyone() {
    let mut s = Sim::new(data(), "church_roof", 3).unwrap();
    let bell = s.solid.brushes.iter().find(|b| b.bell).unwrap();
    let top = Vec3::new((bell.min.x + bell.max.x) * 0.5, bell.max.y, (bell.min.z + bell.max.z) * 0.5);
    s.player.pos = top + Vec3::Y * 6.0;
    put(&mut s, Vec3::new(20.0, 0.0, 0.0));
    let nothing = Input::default();
    let slide = Input { buttons: Input::SLIDE, ..Default::default() };
    let mut rang = false;
    for i in 0..HZ * 2 {
        s.step(if i > 5 { &slide } else { &nothing }, &[]);
        rang |= s.events.iter().any(|e| matches!(e, Event::Bell { .. }));
        if rang {
            break;
        }
    }
    assert!(rang && matches!(s.enemies[0].act, Act::Rest(_)));
}

#[test]
fn the_same_seed_offers_the_same() {
    let offered = |seed: u64| {
        let mut s = Sim::new(data(), "grey_room", seed).unwrap();
        s.step(&Input::default(), &[Command::Run("whip".into())]);
        wait(&mut s, 1.2);
        sim::run::empty(&mut s);
        s.enemies.clear();
        wait(&mut s, 0.1);
        out(&mut s, DoorKind::Part);
        (the(&s).plan.iter().map(|p| p.map.clone()).collect::<Vec<_>>(), the(&s).cards.clone())
    };
    assert_eq!(offered(5), offered(5));
    assert!((6..12).any(|i| offered(5) != offered(i)));
    assert!(offered(5).0.windows(2).all(|w| w[0] != w[1]), "never the same room twice in a row");
}
