//! What a run gives you: doors, masks, parts, teeth and the stall. And the way to all of it.

use sim::data::{DoorKind, Stat};
use sim::enemy::{Act, Enemy};
use sim::gifts::{Ask, Curse, Thing, Tooth, at_smith, at_stall, bench, everything, fit, goes, grow, words};
use sim::nav::Nav;
use sim::run::{Card, Phase, Run, Stop};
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
            let field = nav.field((0..8).map(|i| inside(i as f32 * 0.5)).find(|p| nav.centre(*p).is_some_and(|c| (c.y - x.at.y).abs() < 1.0)).and_then(|p| nav.under(p)), 1.3);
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

    // Behind a double door somebody has them, see small.rs. A small skull is always a small boss, and a question mark never
    // is: it pays at once, or the one who walks by comes later.
    let mut some = [0, 0];
    for i in 0..40 {
        let mut s = cleared("whip", 1);
        s.rng = sim::Rng::new(i);
        out(&mut s, DoorKind::Small);
        assert!(the(&s).small.as_ref().is_some_and(|b| !b.calm) && the(&s).cards.is_empty());
        let mut s = cleared("whip", 1);
        s.rng = sim::Rng::new(i);
        out(&mut s, DoorKind::Question);
        assert!(the(&s).small.is_none());
        some[(the(&s).ask == Ask::Door(DoorKind::Cursed)) as usize] += 1;
    }
    assert!(some[0] > 10 && some[1] > 10, "{some:?}");
}

#[test]
fn difficulty_brings_more_people_and_the_boss_shows_on_the_doors() {
    let d = data();
    let s = cleared("whip", 1);
    let plain = the(&s).people(&d);
    let mut s2 = s.clone();
    s2.run.as_mut().unwrap().cards = vec![sim::gifts::Card { what: Thing::Stat(sim::data::Stat::Difficulty), rank: 0, price: 0 }];
    s2.step(&Input { yaw: s2.player.yaw, ..Default::default() }, &[Command::Pick(0)]);
    assert!(the(&s2).people(&d) > plain * 1.05, "{} and {plain}", the(&s2).people(&d));
    // Nothing behind these doors, until the plan says so.
    assert_eq!(the(&s).boss_next(), None);
    let mut s = s;
    let r = s.run.as_mut().unwrap();
    r.plan.truncate(r.room as usize + 1);
    r.plan.push(sim::run::Place { map: "the_stand".into(), act: 0, kind: sim::run::Stop::Boss, ash: false });
    assert_eq!(the(&s).boss_next(), Some("the_stand"));
}

#[test]
fn a_curse_lasts_until_the_act_is_over() {
    let mut s = cleared("whip", 0);
    s.run.as_mut().unwrap().offered_curse = Curse::ThinSkin;
    out(&mut s, DoorKind::Cursed);
    assert!(the(&s).cards.iter().all(|c| c.rank == 2 && matches!(c.what, Thing::Stat(_))));
    s.step(&Input::default(), &[Command::Pick(0)]);
    assert_eq!(the(&s).curse, Some(Curse::ThinSkin));
    s.step(&Input::default(), &[Command::Visit("cane_field".into())]);
    assert_eq!(the(&s).curse, Some(Curse::ThinSkin));
    s.step(&Input::default(), &[Command::Visit("long_stairs".into())]);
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
fn a_part_for_a_taken_place_waits_in_the_sack_for_a_smith() {
    let mut s = cleared("whip", 0);
    let range = the(&s).gear.attack.range;
    give(&mut s, Thing::Part("drovers_cord".into()));
    assert!((the(&s).gear.attack.range / range - 1.33).abs() < 0.01);
    give(&mut s, Thing::Part("three_tails".into()));
    assert_eq!((the(&s).parts.clone(), the(&s).sack.clone()), (vec!["drovers_cord".to_string()], vec!["three_tails".to_string()]));
    give(&mut s, Thing::Part("needle".into()));
    give(&mut s, Thing::Part("spinning_top".into()));
    assert_eq!(the(&s).parts.len(), 3);
    // A smith puts on what is in the sack.
    s = at_the_smiths(s);
    // Those on the weapon first, then the sack.
    assert_eq!((&the(&s).ask, the(&s).cards.len()), (&Ask::Smith, 4));
    s.step(&Input::default(), &[Command::Pick(3)]);
    assert!(the(&s).part("three_tails") && the(&s).sack == ["drovers_cord"]);
    assert_eq!((the(&s).gear.attack.range, the(&s).gear.attack.pellets), (range, 3));
}

#[test]
fn one_part_too_many_asks_what_comes_off() {
    let mut s = cleared("shotgun", 0);
    for p in ["kickback", "long_tom", "hair_trigger", "coat_hook"] {
        give(&mut s, Thing::Part(p.into()));
    }
    give(&mut s, Thing::Part("spur".into()));
    assert_eq!((the(&s).parts.len(), the(&s).sack.clone()), (4, vec!["spur".to_string()]));
    s = at_the_smiths(s);
    s.step(&Input::default(), &[Command::Pick(4)]);
    wait(&mut s, 0.05);
    assert_eq!((&the(&s).ask, the(&s).cards.len()), (&Ask::Swap("spur".into()), 4));
    s.step(&Input::default(), &[Command::Pick(1)]);
    assert!(the(&s).part("spur") && !the(&s).part("long_tom") && the(&s).sack == ["long_tom"]);
    // And the smith still has time for you, until you go.
    assert_eq!(the(&s).ask, Ask::Smith);
    s.step(&Input::default(), &[Command::Leave]);
    assert!(the(&s).cards.is_empty());
    give(&mut s, Thing::Part("short_goodbye".into()));
    wait(&mut s, 0.05);
    assert!(!the(&s).part("short_goodbye") && the(&s).sack.contains(&"short_goodbye".to_string()));
}

#[test]
fn teeth_fly_to_you_and_buy_things() {
    let mut s = shop("whip");
    let d = s.data.clone();
    assert_eq!((the(&s).stock.len(), the(&s).buys), (d.run.shop.things, d.run.shop.buys));
    // What is for sale is luck, but there is always something to drink. Here it's known.
    let card = |what: Thing, price: u32| Card { what, rank: 0, price };
    s.run.as_mut().unwrap().stock = vec![card(Thing::Hook, 40), card(Thing::Part("needle".into()), 45), card(Thing::Drink, 15)];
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
    assert_eq!((the(&s).hooks, the(&s).teeth, the(&s).cards.len()), (2, 20, 2));
    let part = the(&s).cards.iter().position(|c| matches!(c.what, Thing::Part(_))).unwrap();
    s.step(&Input::default(), &[Command::Pick(part)]);
    assert!(s.events.iter().any(|e| matches!(e, Event::Poor)) && the(&s).parts.is_empty());
    s.step(&Input::default(), &[Command::Leave]);
    assert!(the(&s).cards.is_empty() && at_stall(&s));
    // Two things, and the stall is closed.
    s.step(&Input::default(), &[Command::Talk]);
    s.step(&Input::default(), &[Command::Pick(1)]);
    assert!(the(&s).cards.is_empty() && !at_stall(&s) && the(&s).teeth == 5);
    // The way on has nothing behind it but the next room.
    out(&mut s, DoorKind::Onward);
    assert!(the(&s).cards.is_empty() && the(&s).place().kind == Stop::Room);
}

/// In the quiet room, behind a door you chose after the second room.
/// The same run, standing at the smith's table.
fn at_the_smiths(mut s: Sim) -> Sim {
    out(&mut s, DoorKind::Shop);
    s.player.pos = s.map_def().room.as_ref().unwrap().smith.unwrap().at + Vec3::new(0.0, 0.05, 1.5);
    wait(&mut s, 0.1);
    s.step(&Input::default(), &[Command::Talk]);
    s
}

fn shop(weapon: &str) -> Sim {
    let mut s = cleared(weapon, 1);
    out(&mut s, DoorKind::Shop);
    assert_eq!((the(&s).place().map.as_str(), the(&s).phase), (s.data.run.shop.map.as_str(), Phase::Clear));
    s
}

#[test]
fn a_shop_is_one_more_room_you_choose() {
    let mut s = cleared("whip", 1);
    let before = the(&s).plan.clone();
    out(&mut s, DoorKind::Shop);
    let r = the(&s);
    assert_eq!((r.plan.len(), r.place().kind, r.place().act), (before.len() + 1, Stop::Calm, 0));
    assert!(r.cards.is_empty() && r.gifts.is_empty() && r.doors.iter().all(|d| *d == DoorKind::Onward), "it is instead of a reward");
    // Afterwards everything is as it would have been.
    let fights = r.fights;
    out(&mut s, DoorKind::Onward);
    assert_eq!((the(&s).place(), the(&s).fights), (&before[2], fights + 0));
    assert_eq!(the(&s).plan.iter().filter(|p| p.kind == Stop::Calm).count(), 1);
}

#[test]
fn a_shop_comes_now_and_then_and_never_twice() {
    let d = data();
    let (mut seen, mut rooms) = (0, 0);
    for seed in 0..60 {
        let mut s = Sim::new(d.clone(), "grey_room", seed).unwrap();
        s.step(&Input::default(), &[Command::Run("whip".into())]);
        let mut last = false;
        for room in 0..5 {
            s.step(&Input::default(), &[Command::Room(room)]);
            sim::gifts::doors(&mut s);
            let n = the(&s).doors.iter().filter(|d| **d == DoorKind::Shop).count();
            assert!(n <= 1 && n < the(&s).doors.len(), "there is always another door");
            assert!(room > 0 || n == 0, "not in the first room");
            assert!(!(last && n == 1), "not twice in a row");
            last = n == 1;
            (seen, rooms) = (seen + n, rooms + 1);
        }
    }
    let share = seen as f32 / rooms as f32;
    assert!((0.1..0.45).contains(&share), "a shop behind a door in {share} of the rooms");
}

#[test]
fn no_door_leads_to_a_shop_next_to_a_street_that_has_one() {
    let d = data();
    let (mut near, mut far) = (0, 0);
    for seed in 0..60 {
        for after_boss in [true, false] {
            let mut s = Sim::new(d.clone(), "grey_room", seed).unwrap();
            s.step(&Input::default(), &[Command::Run("whip".into()), Command::Room(2)]);
            let r = s.run.as_mut().unwrap();
            // What the plan looks like when a boss is down: the next street has a stall already.
            r.plan.truncate(r.room as usize + 1);
            let next = sim::run::Place { map: if after_boss { "cane_field" } else { "bandstand" }.into(), act: 0, kind: if after_boss { Stop::Calm } else { Stop::Room }, ash: false };
            r.plan.push(next);
            sim::gifts::doors(&mut s);
            let n = the(&s).doors.iter().filter(|d| **d == DoorKind::Shop).count();
            *(if after_boss { &mut near } else { &mut far }) += n;
        }
    }
    assert_eq!(near, 0);
    assert!(far > 0);
}

#[test]
fn everything_costs_more_later_and_you_never_get_all_of_it() {
    let d = data();
    assert!((d.run.shop.buys as usize) < d.run.shop.things);
    let drink = |room: u32| {
        let mut s = cleared("whip", room);
        out(&mut s, DoorKind::Shop);
        let r = the(&s);
        assert!(r.stock.len() <= d.run.shop.things);
        r.stock.iter().find(|c| c.what == Thing::Drink).unwrap().price
    };
    let (early, late) = (drink(1), drink(6));
    assert!(early > d.run.teeth.drink && late > early, "{early} {late}");
}

#[test]
fn a_quiet_room_can_still_come_after_an_act() {
    let mut raw = data().raw.clone();
    raw["run"]["act"][0].as_table_mut().unwrap().insert("after".into(), "cane_field".into());
    let d = Arc::new(Data::from_table(raw, vec![]).unwrap());
    let mut s = Sim::new(d.clone(), "grey_room", 7).unwrap();
    s.step(&Input::default(), &[Command::Run("whip".into()), Command::Visit("the_stand".into())]);
    s.step(&Input::default(), &[Command::Room(2)]);
    assert_eq!((the(&s).place().map.as_str(), the(&s).phase, the(&s).stock.is_empty()), ("cane_field", Phase::Clear, false));
}

fn at_the_smith(weapon: &str, parts: &[&str]) -> Sim {
    let mut s = shop(weapon);
    let smith = s.map_def().room.as_ref().unwrap().smith.unwrap();
    s.player.pos = smith.at + Vec3::new(-1.2, 0.05, 1.4);
    wait(&mut s, 0.1);
    assert!(!at_smith(&s), "nothing to work on yet");
    for p in parts {
        give(&mut s, Thing::Part(p.to_string()));
    }
    assert!(at_smith(&s) && !at_stall(&s));
    s.step(&Input::default(), &[Command::Talk]);
    assert_eq!((&the(&s).ask, the(&s).cards.len()), (&Ask::Smith, parts.len()));
    s
}

fn put_on(s: &mut Sim, part: &str, instead: Option<&str>) {
    s.step(&Input::default(), &[Command::PutOn { part: part.into(), instead: instead.map(String::from), at: None }]);
}

#[test]
fn you_walk_past_the_smith_on_your_way() {
    let d = data();
    let def = &d.maps[&d.run.shop.map];
    let room = def.room.as_ref().unwrap();
    let (stall, smith) = (room.stall.unwrap().at, room.smith.unwrap().at);
    assert!(stall.distance(smith) < 9.0);
    // From where you come in to both ways out, somebody can always walk by close enough.
    let solid = sim::map::build(def).unwrap();
    let nav = Nav::new(&solid);
    for to in [stall, smith] {
        let front = to + sim::look_dir(180f32.to_radians(), 0.0) * 1.6;
        let field = nav.field(nav.under(front), 1.3);
        assert!(nav.next(&field, def.spawn.at, 1.3).is_some(), "no way to {to}");
    }
}

#[test]
fn the_smith_moves_your_parts_until_you_leave() {
    // The cord comes second, so it waits in the sack.
    let mut s = at_the_smith("whip", &["three_tails", "drovers_cord"]);
    let b = bench(&s.data, the(&s));
    let place = s.data.parts["whip"]["three_tails"].place.clone();
    let slot = b.slots.iter().find(|x| x.place == place).unwrap();
    assert_eq!((slot.part.as_ref().unwrap().id.as_str(), b.sack[0].id.as_str()), ("three_tails", "drovers_cord"));
    assert!(b.slots.iter().any(|x| x.part.is_none()), "empty places are there too");

    let range = the(&s).gear.attack.range;
    put_on(&mut s, "drovers_cord", None);
    assert_eq!((the(&s).parts.clone(), the(&s).sack.clone()), (vec!["drovers_cord".to_string()], vec!["three_tails".to_string()]));
    assert!(the(&s).gear.attack.range > range, "and it works at once");
    s.step(&Input::default(), &[Command::TakeOff("drovers_cord".into())]);
    assert!(the(&s).parts.is_empty() && the(&s).sack.len() == 2 && the(&s).gear.attack.range == range);
    // Without a screen of its own, choosing a card does the same.
    s.step(&Input::default(), &[Command::Pick(0)]);
    assert_eq!((the(&s).parts.len(), the(&s).sack.len(), &the(&s).ask), (1, 1, &Ask::Smith));
    let teeth = the(&s).teeth;
    let sold = the(&s).sack[0].clone();
    s.step(&Input::default(), &[Command::Sell(sold.clone())]);
    let got = s.data.run.parts.sell[s.data.parts["whip"][&sold].rank];
    assert_eq!((the(&s).teeth, the(&s).sack.len()), (teeth + got, 0));
    assert!(s.events.contains(&Event::Sold { part: sold, got }));
    s.step(&Input::default(), &[Command::Leave]);
    assert!(the(&s).cards.is_empty() && !the(&s).waits() && at_smith(&s));
    // Not from anywhere else.
    let on = the(&s).parts[0].clone();
    s.step(&Input::default(), &[Command::Sell(on.clone())]);
    s.step(&Input::default(), &[Command::TakeOff(on)]);
    assert_eq!(the(&s).parts.len(), 1);
    s.step(&Input::default(), &[Command::Talk]);
    s.step(&Input::default(), &[Command::Sell(the(&s).parts[0].clone())]);
    assert!(the(&s).cards.is_empty() && !the(&s).waits(), "with nothing left you are done here");
}

#[test]
fn a_full_weapon_and_a_full_sack_say_so() {
    let all = ["kickback", "long_tom", "hair_trigger", "coat_hook"];
    let mut s = at_the_smith("shotgun", &all);
    s.step(&Input::default(), &[Command::Leave]);
    // One that has a place of its own, so nothing is in its way.
    let run = s.run.as_mut().unwrap();
    run.sack = vec!["spur".into()];
    s.step(&Input::default(), &[Command::Talk]);
    put_on(&mut s, "spur", None);
    assert!(s.events.contains(&Event::NoRoom { sack: false }) && !the(&s).part("spur"));
    put_on(&mut s, "spur", Some("long_tom"));
    assert!(the(&s).part("spur") && the(&s).sack == ["long_tom"] && the(&s).parts.len() == 4);
    // Choosing its card asks what comes off, and then the table is back.
    s.step(&Input::default(), &[Command::Pick(4)]);
    assert_eq!(the(&s).ask, Ask::Swap("long_tom".into()));
    s.step(&Input::default(), &[Command::Leave]);
    assert_eq!((&the(&s).ask, the(&s).sack.as_slice()), (&Ask::Smith, &["long_tom".to_string()][..]));
    s.step(&Input::default(), &[Command::Pick(4)]);
    s.step(&Input::default(), &[Command::Pick(0)]);
    assert!(the(&s).part("long_tom") && the(&s).ask == Ask::Smith && the(&s).cards.len() == 5);

    let room = s.data.run.parts.sack;
    let more: Vec<String> = s.data.parts["shotgun"].keys().filter(|p| !the(&s).part(p) && !the(&s).sack.contains(p)).take(room - 1).cloned().collect();
    s.run.as_mut().unwrap().sack.extend(more);
    let on = the(&s).parts[0].clone();
    s.step(&Input::default(), &[Command::TakeOff(on.clone())]);
    assert!(s.events.contains(&Event::NoRoom { sack: true }) && the(&s).part(&on) && the(&s).sack.len() == room);
}

#[test]
fn it_says_where_a_part_goes() {
    let mut s = cleared("whip", 0);
    let place = |id: &str| s.data.parts["whip"][id].place.clone();
    let cord = place("drovers_cord");
    let before = goes(&s.data, the(&s), "drovers_cord").unwrap();
    assert_eq!((before.place, before.off, before.waits, before.asks, before.lost), (cord.clone(), None, false, false, None));
    give(&mut s, Thing::Part("drovers_cord".into()));
    assert!(s.events.contains(&Event::Fitted { part: "drovers_cord".into(), place: cord }));

    let next = goes(&s.data, the(&s), "three_tails").unwrap();
    assert_eq!((next.waits, next.taken.as_deref(), next.off), (true, Some("drovers_cord"), None));
    give(&mut s, Thing::Part("three_tails".into()));
    let room = s.data.run.parts.sack;
    assert!(s.events.contains(&Event::Stowed { part: "three_tails".into(), have: 1, room }));
    assert_eq!(goes(&s.data, the(&s), "three_tails").unwrap().off.as_deref(), Some("drovers_cord"));
    // A full sack loses its oldest one, and that is known before.
    let r = s.run.as_mut().unwrap();
    r.sack = s.data.parts["whip"].keys().filter(|p| *p != "three_tails" && !r.parts.contains(p)).take(room).cloned().collect();
    let oldest = the(&s).sack[0].clone();
    assert_eq!(goes(&s.data, the(&s), "three_tails").unwrap().lost.as_ref(), Some(&oldest));
    give(&mut s, Thing::Part("three_tails".into()));
    assert!(s.events.contains(&Event::Lost { part: oldest }));
}

// --- The grey room ---

fn grey(weapon: &str) -> Sim {
    let mut s = Sim::new(data(), "grey_room", 7).unwrap();
    s.step(&Input::default(), &[Command::Weapon(weapon.into())]);
    s
}
fn tried(s: &mut Sim, what: Thing, rank: usize) {
    s.step(&Input { yaw: s.player.yaw, ..Default::default() }, &[Command::Try { what, rank }]);
    s.check().unwrap();
}

#[test]
fn everything_can_be_tried_out_in_the_grey_room() {
    for weapon in ["whip", "shotgun"] {
        let mut s = grey(weapon);
        let all = everything(&s);
        assert_eq!(all.iter().filter(|e| matches!(e.card.what, Thing::Part(_))).count(), s.data.parts[weapon].len());
        assert!(s.run.is_none(), "only looking changes nothing");
        for e in &all {
            assert!(!e.words.name.is_empty() && !e.words.text.is_empty(), "{:?}", e.card);
            tried(&mut s, e.card.what.clone(), e.card.rank);
            let now = everything(&s).into_iter().find(|n| n.card == e.card).unwrap();
            assert!(now.have > 0 || e.card.what == Thing::Drink, "{:?}", e.card);
            assert!(!s.in_run() && the(&s).phase == Phase::Practice && the(&s).cards.is_empty());
        }
        wait(&mut s, 1.0);
        for e in &all {
            s.step(&Input::default(), &[Command::TakeBack(e.card.what.clone())]);
        }
        let clean = sim::weapon::chosen(&s.data, &s.seconds, weapon).unwrap();
        assert_eq!(format!("{:?}", the(&s).gear), format!("{:?}", std::sync::Arc::new(clean)), "all of it came off again");
        assert_eq!(format!("{:?}", the(&s).legs), format!("{:?}", std::sync::Arc::new(s.data.movement.clone())));
        assert_eq!(the(&s).most_health, s.data.run.body.health);
        s.step(&Input::default(), &[Command::Bare]);
        assert!(s.run.is_none());
    }
}

#[test]
fn the_beggar_works_for_the_whip_and_gauntlets_too() {
    // It comes up for both, and its text is about the weapon in your hand.
    for weapon in ["whip", "gauntlets"] {
        let mut s = cleared(weapon, 0);
        let mut seen = false;
        for _ in 0..300 {
            if let Some(c) = sim::gifts::any_mask(&mut s)
                && c.what == Thing::Mask("beggar".into())
            {
                seen = true;
            }
        }
        assert!(seen, "{weapon}: the Beggar did not come up");
        let m = &s.data.masks["beggar"];
        let close = m.close.as_ref().unwrap();
        let card = Card { what: Thing::Mask("beggar".into()), rank: 0, price: 0 };
        let say = words(&s.data, the(&s), &card);
        assert_eq!(say.text, close.text);
        assert_eq!(say.more, close.grows);
        assert_eq!(close.row, 4);
        // No reload stitches for them.
        let all = everything(&s);
        assert!(!all.iter().any(|e| matches!(&e.card.what, Thing::Stitch { mask, .. } if mask == "beggar")), "{weapon}");
    }
    let s = cleared("shotgun", 0);
    let card = Card { what: Thing::Mask("beggar".into()), rank: 0, price: 0 };
    let say = words(&s.data, the(&s), &card);
    assert_eq!(say.text, "faster reload");
    assert!(say.more.contains("reload"));
    let all = everything(&s);
    assert_eq!(all.iter().filter(|e| matches!(&e.card.what, Thing::Stitch { mask, .. } if mask == "beggar")).count(), 3);

    // Finishing rows of four hits without being hit grows it, and a hit starts the row again.
    let mut s = cleared("whip", 0);
    give(&mut s, Thing::Mask("beggar".into()));
    let at = s.player.pos + sim::look_dir(s.player.yaw, 0.0) * 4.0;
    put(&mut s, at);
    let id = s.enemies.last().unwrap().id;
    s.enemy_mut(id).unwrap().health = 999.0;
    let one = {
        let m = the(&s);
        s.data.masks["beggar"].first + s.data.masks["beggar"].more * (m.mask("beggar").unwrap().level - 1) as f32
    };
    s.run.as_mut().unwrap().masks[0].got = one - 1.0;
    let hit = |s: &mut Sim| {
        s.step(&Input { yaw: s.player.yaw, buttons: Input::ATTACK, ..Default::default() }, &[]);
        wait(s, 0.45);
    };
    for _ in 0..4 {
        hit(&mut s);
    }
    assert_eq!(the(&s).mask("beggar").unwrap().level, 2);
    s.run.as_mut().unwrap().masks[0].got = 0.0;
    for _ in 0..3 {
        hit(&mut s);
    }
    assert_eq!(the(&s).mask("beggar").unwrap().got, 0.0);
    s.harm(1.0, Vec3::ZERO);
    wait(&mut s, 0.5);
    for _ in 0..3 {
        hit(&mut s);
    }
    assert_eq!(the(&s).mask("beggar").unwrap().got, 0.0);
    hit(&mut s);
    assert!((the(&s).mask("beggar").unwrap().got - 1.0).abs() < 0.001);

    // The second attack comes back sooner.
    let cd = |has: bool, weapon: &str| {
        let mut s = cleared(weapon, 0);
        if has {
            give(&mut s, Thing::Mask("beggar".into()));
        }
        s.step(&Input { yaw: s.player.yaw, buttons: Input::SECOND, ..Default::default() }, &[]);
        s.arms.cooldown
    };
    for weapon in ["whip", "gauntlets"] {
        let (a, b) = (cd(false, weapon), cd(true, weapon));
        assert!((a / b - 1.1).abs() < 0.02, "{weapon}: {a} and {b}");
    }
}

#[test]
fn things_work_in_the_grey_room_as_on_a_run() {
    let mut s = grey("whip");
    tried(&mut s, Thing::Part("drovers_cord".into()), 0);
    tried(&mut s, Thing::Stat(sim::data::Stat::Damage), 2);
    assert!(the(&s).gear.attack.range > s.data.weapons["whip"].attack.range && the(&s).get(sim::data::Stat::Damage) > 0.0);
    // A stitch brings its mask along, and masks grow.
    let (mask, name) = ("butcher".to_string(), s.data.masks["butcher"].stitch.keys().next().unwrap().clone());
    tried(&mut s, Thing::Stitch { mask: mask.clone(), name }, 0);
    let m = s.data.masks["butcher"].clone();
    grow(&mut s, &m.by, m.first);
    assert_eq!(the(&s).mask("butcher").unwrap().level, 2);
    s.step(&Input::default(), &[Command::MaskLevel { mask, level: 99 }]);
    assert_eq!(the(&s).mask("butcher").unwrap().level, s.data.run.masks.levels);
    // Nothing burns, nobody dies and no cards come.
    s.step(&Input::default(), &[Command::Health(0.1)]);
    assert!(the(&s).health < 0.11 * the(&s).most_health);
    s.harm(500.0, Vec3::ZERO);
    s.enemies.clear();
    for _ in 0..12 {
        // One flies into the other.
        let at = s.player.pos + Vec3::new(0.0, 1.5, 9.0);
        let i = put(&mut s, at);
        s.enemies[i].health = 0.5;
        let i = put(&mut s, at);
        s.enemies[i].fling();
        s.enemies[i].thrown_least = 5.0;
        wait(&mut s, 0.02);
        s.enemies.clear();
    }
    let r = the(&s);
    assert!(r.kills >= 12 && r.wax == 1.0 && r.health > 10.0 && r.cards.is_empty() && r.phase == Phase::Practice, "{} {} {} {}", r.kills, r.wax, r.health, r.cards.len());
    // Each weapon keeps its own parts.
    s.step(&Input::default(), &[Command::Weapon("shotgun".into())]);
    assert!(the(&s).weapon == "shotgun" && the(&s).parts.is_empty());
    s.step(&Input::default(), &[Command::Weapon("whip".into())]);
    assert!(the(&s).part("drovers_cord"));
    // A run starts with nothing.
    s.step(&Input::default(), &[Command::Run("whip".into())]);
    assert!(s.in_run() && the(&s).parts.is_empty() && the(&s).masks.is_empty());
    // The console does the same in the middle of one, and it stays a run.
    tried(&mut s, Thing::Mask("eel".into()), 0);
    s.step(&Input::default(), &[Command::Bare]);
    assert!(s.in_run() && the(&s).mask("eel").is_some());
}

#[test]
fn what_the_console_does_to_a_run() {
    let mut s = Sim::new(data(), "grey_room", 7).unwrap();
    let now = |s: &mut Sim, c: Command| s.step(&Input { yaw: s.player.yaw, ..Default::default() }, &[c]);
    now(&mut s, Command::Run("shotgun".into()));
    wait(&mut s, 1.5);
    now(&mut s, Command::Add { kind: "reveller".into(), count: 6 });
    assert!(s.enemies.iter().filter(|e| e.alive()).count() >= 5);
    now(&mut s, Command::Add { kind: "nobody".into(), count: 6 });
    // Safe: nothing hurts and nothing burns.
    now(&mut s, Command::Safe(true));
    now(&mut s, Command::Candle(0.5));
    s.harm(500.0, Vec3::ZERO);
    let (health, wax) = (the(&s).health, the(&s).wax);
    wait(&mut s, 1.0);
    assert_eq!((the(&s).health, the(&s).wax), (health, wax));
    now(&mut s, Command::Teeth(77));
    assert_eq!(the(&s).teeth, 77);
    // Everyone gone ends the room, and then the doors can be changed.
    now(&mut s, Command::Kill);
    while s.run.as_ref().is_some_and(|r| r.waits()) {
        now(&mut s, Command::Pick(0));
    }
    wait(&mut s, 0.5);
    assert_eq!(the(&s).phase, Phase::Clear);
    now(&mut s, Command::Doors(vec![DoorKind::Shop]));
    assert!(!the(&s).doors.is_empty() && the(&s).doors.iter().all(|d| *d == DoorKind::Shop));
    now(&mut s, Command::LevelUp);
    assert_eq!(the(&s).cards.len(), 3);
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

#[test]
fn more_masks_grow_a_little_slower() {
    let mut s = cleared("whip", 0);
    s.step(&Input::default(), &[Command::Try { what: Thing::Mask("eel".into()), rank: 0 }]);
    let alone = the(&s).needs(&s.data, &the(&s).masks[0]);
    s.step(&Input::default(), &[Command::Try { what: Thing::Mask("butcher".into()), rank: 0 }]);
    let two = the(&s).needs(&s.data, &the(&s).masks[0]);
    assert!(two > alone * 1.05 && two < alone * 1.25, "{alone} {two}");
}

/// One number on your sheet: what it says, and whether that is better.
fn number(s: &Sim, group: &str, name: &str) -> (String, String, Option<bool>) {
    let l = sim::gifts::numbers(s).into_iter().find(|l| l.group.starts_with(group) && l.name == name).unwrap_or_else(|| panic!("no {group}, {name}"));
    (l.now, l.change, l.good)
}

#[test]
fn your_numbers_are_the_ones_the_rules_use() {
    for weapon in ["whip", "shotgun"] {
        let mut s = cleared(weapon, 0);
        assert!(sim::gifts::numbers(&s).iter().all(|l| l.change.is_empty() && l.good.is_none()), "{weapon}: nothing changed yet");
        sim::gifts::try_out(&mut s, &Thing::Stat(Stat::Damage), 2);
        sim::gifts::try_out(&mut s, &Thing::Stat(Stat::Rate), 2);
        sim::gifts::try_out(&mut s, &Thing::Mask("cheat".into()), 0);
        let (now, change, good) = number(&s, "Attack", "Damage");
        assert_eq!(good, Some(true));
        assert!(change.starts_with('+'));
        // The least a hit is worth is one that isn't critical.
        let damage = s.weapon().unwrap().attack.damage;
        let hit = (0..200).map(|_| sim::run::worth(&mut s, u32::MAX, damage).0).fold(f32::MAX, f32::min);
        assert!((now.parse::<f32>().unwrap() - hit).abs() < 0.51, "{weapon}: {now} on the sheet, {hit} in a fight");
        let a = s.weapon().unwrap().attack.cooldown;
        let every: f32 = number(&s, "Attack", "Attacks a second").0.parse().unwrap();
        assert!((every - the(&s).rate(&s.data) / a).abs() < 0.02);
        assert_eq!(number(&s, "Attack", "Critical chance").2, Some(true));
        assert_eq!(number(&s, "Second attack", "Damage").2, Some(true));
    }
}

#[test]
fn a_worse_number_says_so() {
    let mut s = cleared("shotgun", 0);
    sim::gifts::try_out(&mut s, &Thing::Stitch { mask: "bride".into(), name: "till_death".into() }, 1);
    let (now, change, good) = number(&s, "Body", "Health");
    assert!(now.ends_with(" of 50"), "{now}");
    assert_eq!((change.as_str(), good), ("-50", Some(false)));
}

/// Short Goodbye: one shell, no reloading, and a kick that hits puts it in.
#[test]
fn coat_hook_kicks_whoever_is_too_heavy() {
    let mut s = shop("shotgun");
    give(&mut s, Thing::Part("short_goodbye".into()));
    give(&mut s, Thing::Part("coat_hook".into()));
    wait(&mut s, 0.1);
    assert!(the(&s).part("short_goodbye") && the(&s).part("coat_hook"));
    sim::run::empty(&mut s);
    s.enemies.clear();
    s.arms.loaded = 0;
    let look = sim::look_dir(s.player.yaw, 0.0);
    let e = sim::enemy::Enemy::new(9001, "big_mouth", &s.data.enemies["big_mouth"], s.player.pos + look * 2.0, 0.0);
    s.enemies.push(e);
    let before = s.enemies[0].health;
    let press = Input { buttons: Input::SECOND, yaw: s.player.yaw, ..Default::default() };
    s.step(&press, &[]);
    let still = Input { yaw: s.player.yaw, ..Default::default() };
    (0..36).for_each(|_| s.step(&still, &[]));
    assert!(s.arms.holding.is_none() && s.arms.loaded == 1 && s.enemies[0].health < before, "loaded {} health {}", s.arms.loaded, s.enemies[0].health);
}

#[test]
fn short_goodbye_is_loaded_by_a_kick() {
    let mut s = shop("shotgun");
    give(&mut s, Thing::Part("short_goodbye".into()));
    wait(&mut s, 0.1);
    assert!(the(&s).part("short_goodbye"));
    assert_eq!((the(&s).gear.magazine, s.arms.loaded), (1, 1));
    sim::run::empty(&mut s);
    s.enemies.clear();
    let press = |s: &mut Sim, buttons: u8, seconds: f32| {
        s.step(&Input { buttons, yaw: s.player.yaw, ..Default::default() }, &[]);
        let still = Input { yaw: s.player.yaw, ..Default::default() };
        (0..(seconds * sim::HZ as f32) as u32).for_each(|_| s.step(&still, &[]));
    };
    let from = s.player.pos;
    let look = sim::look_dir(s.player.yaw, 0.0);
    press(&mut s, Input::ATTACK, 0.3);
    assert_eq!(s.arms.loaded, 0);
    assert!((s.player.pos - from).dot(look) < -1.0, "it throws you back, also from the ground");
    // Waiting, the reload button and a kick into the air do nothing.
    press(&mut s, Input::RELOAD, 1.5);
    press(&mut s, Input::SECOND, 1.0);
    assert_eq!((s.arms.loaded, s.arms.reloading), (0, 0.0));
    // Somebody in front of the boot does.
    let put = |s: &mut Sim, id: u32, kind: &str, far: f32| {
        let e = sim::enemy::Enemy::new(id, kind, &s.data.enemies[kind], s.player.pos + look * far, 0.0);
        s.enemies.push(e);
    };
    put(&mut s, 9001, "big_head", 1.6);
    press(&mut s, Input::SECOND, 0.3);
    assert_eq!(s.arms.loaded, 1);
    // Two in a row, and the shot goes through both.
    s.enemies.clear();
    put(&mut s, 9002, "reveller", 2.5);
    put(&mut s, 9003, "reveller", 4.5);
    press(&mut s, Input::ATTACK, 0.2);
    assert!(s.enemies.iter().filter(|e| e.id > 9000).all(|e| !e.alive()));
}

/// A shot can't cost more shells than fit into the gun.
#[test]
fn both_barrels_still_shoots_with_one_shell() {
    let mut s = shop("shotgun");
    // Both are barrels, so that takes a third arm.
    give(&mut s, Thing::Item("third_arm".into()));
    give(&mut s, Thing::Part("both_barrels".into()));
    wait(&mut s, 0.1);
    give(&mut s, Thing::Part("short_goodbye".into()));
    wait(&mut s, 0.1);
    assert!(the(&s).part("short_goodbye") && the(&s).part("both_barrels"));
    s.step(&Input { buttons: Input::ATTACK, yaw: s.player.yaw, ..Default::default() }, &[]);
    assert_eq!(s.arms.loaded, 0);
}
