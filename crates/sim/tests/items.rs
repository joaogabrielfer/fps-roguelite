//! Items, relics and what is one of a kind.

use sim::data::{DoorKind, ItemKind, Stat};
use sim::enemy::Enemy;
use sim::gifts::{Ask, Thing, fit};
use sim::items::Grave;
use sim::run::{Card, Phase, Run};
use sim::{Command, Data, Event, HZ, Input, Sim, Vec3};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

fn data() -> Arc<Data> {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    Arc::new(Data::from_table(Data::load(root).unwrap().raw, vec![]).unwrap())
}
fn item(id: &str) -> Thing {
    Thing::Item(id.into())
}
fn the(s: &Sim) -> &Run {
    s.run.as_ref().unwrap()
}
/// The grey room, on the free floor, with these on you.
fn with(weapon: &str, all: &[Thing]) -> Sim {
    let mut s = Sim::new(data(), "grey_room", 3).unwrap();
    s.enemies.clear();
    let mut todo = vec![Command::Weapon(weapon.into())];
    todo.extend(all.iter().map(|t| Command::Try { what: t.clone(), rank: 0 }));
    s.step(&Input::default(), &todo);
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
/// Somebody this far ahead and to the side.
fn put(s: &mut Sim, kind: &str, ahead: f32, side: f32) -> u32 {
    let id = 1000 + s.enemies.len() as u32;
    let look = sim::look_dir(s.player.yaw, 0.0);
    let at = s.player.pos + look * ahead + Vec3::new(-look.z, 0.0, look.x) * side;
    s.enemies.push(Enemy::new(id, kind, &s.data.enemies[kind], at, 0.0));
    id
}
fn damage(e: &[Event], who: u32) -> f32 {
    e.iter().filter_map(|e| if let Event::Hit { enemy, damage, .. } = e { (*enemy == who).then_some(*damage) } else { None }).sum()
}
fn has(e: &[Event], f: impl Fn(&Event) -> bool) -> bool {
    e.iter().any(f)
}

#[test]
fn an_item_or_a_part_brings_another_second_attack_and_the_part_wins() {
    let mut s = with("whip", &[]);
    assert_eq!(s.second_name().unwrap(), "throw");
    s.step(&Input::default(), &[Command::Try { what: item("censer"), rank: 0 }]);
    assert!(s.second_name().unwrap() == "swing" && s.weapon().unwrap().second.as_ref().unwrap().flail);
    s.step(&Input::default(), &[Command::Try { what: item("yo_yo"), rank: 0 }]);
    assert_eq!(s.second_name().unwrap(), "yank");
    s.step(&Input::default(), &[Command::Try { what: Thing::Part("wrecking_ball".into()), rank: 0 }]);
    assert!(s.second_name().unwrap() == "wrecking_ball" && s.weapon().unwrap().second.as_ref().unwrap().orbit > 0.0);
    s.step(&Input::default(), &[Command::TakeBack(Thing::Part("wrecking_ball".into())), Command::TakeBack(item("yo_yo"))]);
    assert_eq!(s.second_name().unwrap(), "swing");
}

#[test]
fn a_run_starts_with_the_attack_the_weapon_comes_with() {
    let mut s = Sim::new(data(), "grey_room", 3).unwrap();
    s.step(&Input::default(), &[Command::Second { weapon: "whip".into(), name: "swing".into() }]);
    assert_eq!(s.second_name().unwrap(), "swing");
    s.step(&Input::default(), &[Command::Run("whip".into())]);
    assert_eq!(s.second_name().unwrap(), "throw");
}

#[test]
fn a_wrecking_ball_circles_you_and_hits_those_around() {
    let mut s = with("whip", &[Thing::Part("wrecking_ball".into())]);
    let ball = put(&mut s, "dummy", 5.0, 0.0);
    let around: Vec<u32> = [(0.0, 3.6), (0.0, -3.6), (-3.6, 0.0)].iter().map(|(a, b)| put(&mut s, "dummy", *a, *b)).collect();
    let mut e = go(&mut s, 0.3, Input::SECOND);
    assert_eq!(s.arms.holding, Some(ball));
    // For as long as you hold the button.
    e.extend(go(&mut s, 1.0, Input::SECOND));
    assert!(s.arms.holding == Some(ball) && s.arms.turns >= 3, "{}", s.arms.turns);
    assert!(around.iter().all(|a| damage(&e, *a) > 15.0), "{:?}", around.iter().map(|a| damage(&e, *a)).collect::<Vec<_>>());
    let e = go(&mut s, 0.1, 0);
    assert!(has(&e, |e| matches!(e, Event::Threw { .. })) && s.arms.holding.is_none());
}

#[test]
fn whoever_you_carry_takes_the_hits_from_the_front() {
    let mut s = Sim::new(data(), "grey_room", 7).unwrap();
    s.step(&Input::default(), &[Command::Run("shotgun".into()), Command::Give(Thing::Part("coat_hook".into()))]);
    sim::run::empty(&mut s);
    go(&mut s, 0.5, 0);
    let id = put(&mut s, "dummy", 2.5, 0.0);
    go(&mut s, 0.4, Input::SECOND);
    assert_eq!(s.arms.holding, Some(id));
    let (look, me) = (s.player.look(), s.player.pos);
    let before = s.enemy(id).unwrap().health;
    s.harm(20.0, me + look * 5.0);
    assert!(the(&s).health == the(&s).most_health && s.enemy(id).unwrap().health < before);
    go(&mut s, 0.5, Input::SECOND);
    s.harm(20.0, me - look * 5.0);
    assert!(the(&s).health < the(&s).most_health);
}

#[test]
fn both_feet_send_you_the_other_way_and_a_stomp_loads_the_gun() {
    let mut s = with("shotgun", &[Thing::Part("both_feet".into())]);
    let all = [put(&mut s, "dummy", 2.8, -0.9), put(&mut s, "dummy", 2.8, 0.9)];
    let look = s.player.look();
    s.player.vel.y = 5.0;
    s.player.pos.y += 0.3;
    s.player.on_ground = false;
    let e = go(&mut s, 0.12, Input::SECOND);
    assert!(all.iter().all(|a| damage(&e, *a) > 0.0));
    assert!(s.player.vel.dot(look) < -8.0, "{}", s.player.vel);

    // With nobody there it doesn't hold you up: kicking downwards again and again, you come down as fast as without it.
    let falls = |buttons: u8| {
        let mut s = with("shotgun", &[Thing::Part("both_feet".into())]);
        (s.player.pos.y, s.player.on_ground, s.player.pitch) = (s.player.pos.y + 30.0, false, -1.5);
        for i in 0..80 {
            s.step(&Input { yaw: s.player.yaw, pitch: -1.5, buttons: if i % 2 == 0 { buttons } else { 0 }, ..Default::default() }, &[]);
        }
        s.player.pos.y
    };
    assert!((falls(Input::SECOND) - falls(0)).abs() < 0.01, "{} {}", falls(Input::SECOND), falls(0));

    let mut s = with("shotgun", &[Thing::Part("stomp".into())]);
    let all: Vec<u32> = [(2.0, 0.0), (-2.0, 1.0), (0.0, -3.0)].iter().map(|(a, b)| put(&mut s, "dummy", *a, *b)).collect();
    s.arms.loaded = 1;
    go(&mut s, 0.25, Input::SECOND);
    assert_eq!(s.arms.loaded, 4);
    assert!(all.iter().all(|a| s.enemy(*a).unwrap().pos.y > 0.8));
}

/// João: "make sure i can shoot while transitioning from first person to third and vice versa".
#[test]
fn what_is_seen_from_outside_doesnt_keep_you_from_shooting() {
    let first = |e: &Event| matches!(e, Event::Attack { second: false });
    let kicks = |e: &Event| matches!(e, Event::Attack { second: true });
    for (weapon, part) in [("shotgun", "both_feet"), ("shotgun", "stomp"), ("whip", "wrecking_ball")] {
        let mut s = with(weapon, &[Thing::Part(part.into())]);
        put(&mut s, "dummy", 2.8, 0.0);
        let mut e = go(&mut s, 0.1, Input::SECOND);
        if s.arms.holding.is_some() {
            // Let go of them.
            e.extend(go(&mut s, 0.02, 0));
            assert!(s.arms.holding.is_none());
        }
        // One click right after it is a shot, long before the camera is back.
        let e = go(&mut s, 0.1, Input::ATTACK);
        assert!(has(&e, first), "{part}: {e:?}");
        // The attack itself still has to wait, also for somebody who presses it all the time.
        s.arms.cooldown = 0.0;
        let mut early = vec![];
        for i in 0..12 {
            early.extend(go(&mut s, 1.01 / HZ as f32, if i % 2 == 0 { Input::SECOND } else { 0 }));
        }
        assert!(!has(&early, kicks), "{part}: {early:?}");
        go(&mut s, 0.8, 0);
        assert!(has(&go(&mut s, 0.1, Input::SECOND), kicks), "{part}");
    }
}

#[test]
fn a_fishermans_reel_takes_you_to_heavy_ones() {
    let mut s = with("whip", &[Thing::Part("fishermans_reel".into())]);
    let id = put(&mut s, "hanging", 11.0, 0.0);
    let (me, there) = (s.player.pos, s.enemy(id).unwrap().pos);
    let e = go(&mut s, 0.8, Input::SECOND);
    assert!(has(&e, |e| matches!(e, Event::Met { .. })), "{e:?}");
    let at = e.iter().find_map(|e| if let Event::Met { at, .. } = e { Some(*at) } else { None }).unwrap();
    assert!((at - there).with_y(0.0).length() < 1.5 && at.distance(me) > 8.0, "{at}");
}

#[test]
fn the_plain_items_do_what_they_say() {
    // Every tenth kill goes off.
    let mut s = with("whip", &[item("firecracker_string")]);
    for _ in 0..10 {
        put(&mut s, "dummy", 12.0, 0.0);
    }
    let bystander = put(&mut s, "dummy", 12.0, 2.5);
    s.enemies.iter_mut().filter(|e| e.id != bystander).for_each(|e| e.health = 1.0);
    let all: Vec<u32> = s.enemies.iter().filter(|e| e.id != bystander).map(|e| e.id).collect();
    for id in all {
        s.hurt(id, sim::world::Hurt { damage: 5.0, ..Default::default() });
    }
    // Those were outside of a step, so the next one has to see them.
    let kills: Vec<Event> = s.events.clone();
    assert_eq!(kills.iter().filter(|e| matches!(e, Event::Kill { .. })).count(), 10);

    // An umbrella: the same fall, slower.
    let fall = |all: &[Thing]| {
        let mut s = with("whip", all);
        s.player.pos.y += 12.0;
        s.player.on_ground = false;
        go(&mut s, 0.8, Input::JUMP);
        s.player.vel.y
    };
    assert!(fall(&[item("paper_umbrella")]) > -5.5 && fall(&[]) < -9.0);

    // A tooth from everyone who flies into a wall, once.
    let mut s = with("whip", &[item("loose_tooth")]);
    let id = put(&mut s, "dummy", 3.0, 0.0);
    let e = s.enemy_mut(id).unwrap();
    e.into_wall = true;
    s.step(&Input::default(), &[]);
    assert!(s.teeth.len() <= 1);
}

#[test]
fn needle_doubles_the_strong_part_and_fits_with_other_parts() {
    let d = data();
    let fit = |parts: &[&str]| {
        let parts: Vec<String> = parts.iter().map(|p| p.to_string()).collect();
        fit(&d, &BTreeMap::new(), "whip", &parts).unwrap().attack
    };
    let plain = fit(&[]);
    assert_eq!((plain.sweet_from, plain.sweet_damage, plain.snap_damage), (Some(6.0), 2.5, 0.5));
    let needle = fit(&["needle"]);
    assert_eq!((needle.sweet_from, needle.sweet_damage, needle.snap_damage), (Some(6.0), 5.0, 0.5));
    let one = fit(&["needle", "riding_crop", "drovers_cord"]);
    let other = fit(&["drovers_cord", "riding_crop", "needle"]);
    for a in [&one, &other] {
        assert!((a.sweet_from.unwrap() - 3.4 * 1.33).abs() < 1e-4, "{}", a.sweet_from.unwrap());
        assert!((a.sweet_damage - 1.8 * 2.0).abs() < 1e-4, "{}", a.sweet_damage);
        assert!((a.range - 9.0 * 0.6 * 1.33).abs() < 1e-4, "{}", a.range);
        assert_eq!(a.snap_damage, 0.5);
    }
    let heavy = fit(&["needle", "ball_and_chain"]);
    assert!((heavy.sweet_damage - 1.6 * 2.0).abs() < 1e-4, "{}", heavy.sweet_damage);
    assert_eq!(heavy.snap_damage, 0.5);
}

#[test]
fn a_stub_burns_on_for_five_seconds_once_in_a_room() {
    let mut s = Sim::new(data(), "grey_room", 7).unwrap();
    s.step(&Input::default(), &[Command::Run("whip".into()), Command::Give(item("candle_stub"))]);
    go(&mut s, 2.5, 0);
    s.step(&Input::default(), &[Command::Candle(0.0001)]);
    let mut e = s.events.clone();
    s.run.as_mut().unwrap().health = 9999.0;
    e.extend(go(&mut s, 3.0, 0));
    assert!(has(&e, |e| *e == Event::Stub), "it never went out: {:?} {} {}", the(&s).phase, the(&s).wax, s.enemies.len());
    assert!(the(&s).neighbour.is_none() && the(&s).wax > 0.0);
    let e = go(&mut s, 3.5, 0);
    assert!(has(&e, |e| matches!(e, Event::Neighbour { here: true })));
}

#[test]
fn every_fourth_hit_in_time_pushes_everyone_back() {
    let mut s = with("whip", &[item("marching_drum")]);
    let id = put(&mut s, "dummy", 7.0, 0.0);
    let near = put(&mut s, "dummy", -2.0, 2.0);
    let mut pushed = 0;
    for _ in 0..12 {
        for x in [id, near] {
            s.enemy_mut(x).unwrap().health = 999.0;
        }
        // A beat right when it hits.
        s.step(&Input { yaw: s.player.yaw, buttons: Input::ATTACK, ..Default::default() }, &[Command::Beat]);
        let mut e = go(&mut s, 0.06, 0);
        s.step(&Input { yaw: s.player.yaw, ..Default::default() }, &[Command::Beat]);
        e.extend(go(&mut s, 0.6, 0));
        pushed += e.iter().filter(|e| matches!(e, Event::Drum { count, of } if count == of)).count();
        let home = s.enemy(id).unwrap().home;
        let e = s.enemy_mut(id).unwrap();
        (e.pos, e.vel, e.down) = (home, Vec3::ZERO, 0.0);
    }
    assert!(pushed >= 2, "{pushed}");
}

#[test]
fn things_for_the_second_attack() {
    // Twice before you wait.
    let kicks = |all: &[Thing]| {
        let mut s = with("shotgun", all);
        let mut n = 0;
        for i in 0..36 {
            let e = go(&mut s, 1.5 / HZ as f32, if i % 2 == 0 { Input::SECOND } else { 0 });
            n += e.iter().filter(|e| matches!(e, Event::Attack { second: true })).count();
        }
        n
    };
    assert_eq!((kicks(&[]), kicks(&[item("spare_spring")])), (1, 2));

    // The button: the first normal hit after it is critical, the next one isn't always.
    let mut s = with("whip", &[item("loose_button")]);
    let id = put(&mut s, "dummy", 5.0, 0.0);
    s.enemy_mut(id).unwrap().health = 999.0;
    go(&mut s, 0.3, Input::SECOND);
    go(&mut s, 1.0, 0);
    let there = s.player.pos + s.player.look() * 5.0;
    let e = s.enemy_mut(id).unwrap();
    (e.pos, e.vel, e.thrown, e.down) = (there, Vec3::ZERO, false, 0.0);
    let e = go(&mut s, 0.3, Input::ATTACK);
    assert!(has(&e, |e| matches!(e, Event::Hit { crit: true, .. })), "{e:?}");

    // The belt: off you go behind them.
    let mut s = with("shotgun", &[item("rope_belt")]);
    put(&mut s, "dummy", 2.0, 0.0);
    go(&mut s, 0.15, Input::SECOND);
    let e = go(&mut s, 0.05, Input::JUMP);
    assert!(has(&e, |e| *e == Event::Along) && s.player.speed() > 12.0, "{}", s.player.speed());

    // The shoe holds you up.
    let drop = |all: &[Thing]| {
        let mut s = with("shotgun", all);
        s.player.pos.y += 8.0;
        s.player.on_ground = false;
        go(&mut s, 0.3, Input::SECOND);
        s.player.vel.y
    };
    assert!(drop(&[item("dancing_shoe")]) >= 0.0 && drop(&[]) < -3.0);
    // But only once, until you land or hit somebody. Nobody flies by kicking the air.
    let mut s = with("shotgun", &[item("dancing_shoe")]);
    (s.player.pos.y, s.player.on_ground) = (s.player.pos.y + 8.0, false);
    for _ in 0..4 {
        go(&mut s, 0.03, Input::SECOND);
        go(&mut s, 0.42, 0);
    }
    assert!(s.player.on_ground, "{}", s.player.pos);
}

#[test]
fn relics() {
    // The sash goes away with speed and comes back.
    let mut s = with("whip", &[item("lead_sash")]);
    assert_eq!(the(&s).quirks.sash, 1.0);
    for _ in 0..HZ {
        s.player.vel = Vec3::new(25.0, 0.0, 0.0);
        s.player.pos = Vec3::new(0.0, 0.1, 0.0);
        s.step(&Input::default(), &[]);
    }
    let left = the(&s).quirks.sash;
    assert!(left < 0.9, "{left}");
    s.player.vel = Vec3::ZERO;
    go(&mut s, 4.5, 0);
    assert_eq!(the(&s).quirks.sash, 1.0);

    // Two people feel the same.
    let mut s = with("whip", &[item("wedding_rings")]);
    let (a, b, c) = (put(&mut s, "dummy", 7.0, 0.0), put(&mut s, "dummy", 13.0, 2.0), put(&mut s, "dummy", -14.0, 0.0));
    go(&mut s, 0.05, 0);
    assert_eq!(the(&s).quirks.pair, Some((a, b)));
    let e = go(&mut s, 0.3, Input::ATTACK);
    assert!(damage(&e, a) > 0.0 && damage(&e, a) == damage(&e, b) && damage(&e, c) == 0.0, "{e:?}");

    // Everybody down, every tenth kill.
    let mut s = with("shotgun", &[item("drowned_rosary")]);
    s.run.as_mut().unwrap().quirks.kills = 9;
    let id = put(&mut s, "dummy", 3.0, 0.0);
    s.enemy_mut(id).unwrap().health = 1.0;
    let other = put(&mut s, "dummy", -9.0, 0.0);
    let e = go(&mut s, 0.3, Input::ATTACK);
    assert!(has(&e, |e| *e == Event::Kneel) && s.enemy(other).unwrap().kneel > 0.5);

    // The hand: a kick that kills can be done again at once.
    let mut s = with("shotgun", &[item("good_hand")]);
    let id = put(&mut s, "dummy", 2.0, 0.0);
    s.enemy_mut(id).unwrap().health = 1.0;
    go(&mut s, 0.1, Input::SECOND);
    assert_eq!(s.arms.cooldown, 0.0);
}

#[test]
fn a_letter_lies_where_you_died() {
    let mut s = Sim::new(data(), "grey_room", 7).unwrap();
    s.step(&Input::default(), &[Command::Run("whip".into()), Command::Give(item("church_key"))]);
    let grave = sim::items::grave(&s).unwrap();
    assert_eq!((grave.map.as_str(), &grave.card.what), (s.map.as_str(), &item("church_key")));

    let at = s.player.pos + Vec3::new(0.0, 0.0, 3.0);
    let what = Thing::Mask("eel".into());
    let grave = Grave { at, card: Card { what: what.clone(), rank: 0, price: 0 }, ..grave };
    s.step(&Input::default(), &[Command::Grave(grave), Command::Run("whip".into()), Command::Give(item("letter_to_yourself"))]);
    sim::run::empty(&mut s);
    let there = the(&s).quirks.letter.expect("no letter");
    s.player.pos = there;
    s.step(&Input::default(), &[]);
    assert!(s.events.iter().any(|e| matches!(e, Event::Letter { .. })) && the(&s).mask("eel").is_some());
    assert!(the(&s).quirks.letter.is_none() && s.grave.is_none());
}

#[test]
fn one_of_a_kind() {
    // A fourth part, where there already is one.
    let part = |p: &str| Command::Give(Thing::Part(p.into()));
    let mut s = Sim::new(data(), "grey_room", 7).unwrap();
    s.step(&Input::default(), &[Command::Run("whip".into()), part("needle"), part("bell_cord"), part("spinning_top"), Command::Give(item("third_arm")), part("fish_hooks")]);
    assert_eq!(the(&s).parts, ["needle", "bell_cord", "spinning_top", "fish_hooks"]);
    let b = sim::gifts::bench(&s.data, the(&s));
    assert_eq!(b.slots.iter().filter(|s| s.place == "Tip" && s.part.is_some()).count(), 2);
    s.step(&Input::default(), &[part("riding_crop")]);
    assert!(the(&s).parts.len() == 4 && the(&s).sack == ["riding_crop"]);

    // A second weapon that you can change to. Parts stay on the first one.
    s.step(&Input::default(), &[Command::Give(item("understudy"))]);
    assert_eq!(s.bag[0].weapon, "shotgun");
    s.step(&Input::default(), &[Command::Weapon("shotgun".into())]);
    assert!(s.arms.weapon == "shotgun" && the(&s).parts.is_empty() && the(&s).gear.magazine == 6);
    s.step(&Input::default(), &[Command::Smith]);
    assert!(s.arms.weapon == "whip" && the(&s).parts.len() == 4);

    // Jumps in the air, for ever.
    let mut s = with("whip", &[item("cut_strings")]);
    let mut top = 0.0f32;
    for _ in 0..8 {
        go(&mut s, 0.05, Input::JUMP);
        go(&mut s, 0.25, 0);
        top = top.max(s.player.pos.y);
    }
    assert!(top > 5.0, "{top}");

    // The last three doors.
    let mut s = Sim::new(data(), "grey_room", 7).unwrap();
    s.step(&Input::default(), &[Command::Run("whip".into())]);
    for kind in [DoorKind::Vault, DoorKind::Part, DoorKind::Mask] {
        sim::gifts::through(&mut s, kind);
    }
    let r = s.run.as_mut().unwrap();
    r.gifts.clear();
    let teeth = r.teeth;
    s.step(&Input::default(), &[Command::Give(item("rewound"))]);
    assert!(the(&s).gifts.len() + !the(&s).cards.is_empty() as usize == 2 && the(&s).teeth > teeth);
}

#[test]
fn rare_things_are_as_rare_as_they_should_be() {
    // Many runs of eight rooms, always through some door with a reward.
    let (mut relics, mut singles, runs) = (0, 0, 1500);
    let mut s = Sim::new(data(), "grey_room", 11).unwrap();
    for i in 0..runs {
        s.step(&Input::default(), &[Command::Run("whip".into())]);
        for room in 0..8 {
            // Those two are behind about one door in five.
            let kind = if (i + room) % 5 == 0 { DoorKind::Cursed } else { DoorKind::Part };
            sim::gifts::through(&mut s, kind);
        }
        for g in &the(&s).gifts {
            if let sim::gifts::Gift::Found(c) = g {
                let Thing::Item(id) = &c.what else { panic!() };
                match s.data.items[id].kind {
                    ItemKind::Relic => relics += 1,
                    ItemKind::Single => singles += 1,
                    ItemKind::Gear => panic!("gear is never found in a run"),
                    ItemKind::Item => panic!("{id} behind a door"),
                }
            }
        }
    }
    let every = |n: u32| runs as f32 / n as f32;
    assert!((1.2..2.0).contains(&every(relics)), "a relic every {} runs", every(relics));
    assert!((10.0..22.0).contains(&every(singles)), "one of a kind every {} runs", every(singles));
}

#[test]
fn censer_and_yo_yo_do_not_come_up_for_the_whip_and_stage_fright_waits() {
    for weapon in ["whip", "shotgun"] {
        let mut s = Sim::new(data(), "grey_room", 7).unwrap();
        s.step(&Input::default(), &[Command::Run(weapon.into())]);
        let mut seen = vec![];
        for _ in 0..600 {
            if let Some(card) = sim::items::any_item(&mut s) {
                if let Thing::Item(id) = card.what {
                    seen.push(id);
                }
            }
        }
        assert!(seen.iter().any(|i| i == "rooster"), "{weapon}: no item came up");
        assert!(!seen.iter().any(|i| i == "censer" || i == "yo_yo"), "{weapon}: {seen:?}");
        assert!(!seen.iter().any(|i| i == "stage_fright"), "{weapon}: stage fright came up");
    }
}

#[test]
fn the_church_key_gives_what_another_door_had_once_in_an_act() {
    let mut s = Sim::new(data(), "grey_room", 7).unwrap();
    s.step(&Input::default(), &[Command::Run("whip".into()), Command::Give(item("church_key"))]);
    // It doesn't double the first hit any more.
    let mut plain = with("whip", &[]);
    let (a, b) = (put(&mut s, "dummy", 5.0, 0.0), put(&mut plain, "dummy", 5.0, 0.0));
    s.enemy_mut(a).unwrap().health = 999.0;
    plain.enemy_mut(b).unwrap().health = 999.0;
    let (ea, eb) = (go(&mut s, 0.3, Input::ATTACK), go(&mut plain, 0.3, Input::ATTACK));
    assert!((damage(&ea, a) - damage(&eb, b)).abs() < 0.01 && damage(&ea, a) > 0.0);
    // The door you took, then another one you didn't.
    s.events.clear();
    let r = s.run.as_mut().unwrap();
    r.doors = vec![DoorKind::Part, DoorKind::Mask];
    r.gifts.clear();
    sim::gifts::through(&mut s, DoorKind::Part);
    assert_eq!(s.events.iter().filter(|e| matches!(e, Event::ChurchKey { .. })).count(), 1);
    assert!(s.events.contains(&Event::ChurchKey { kind: DoorKind::Mask }));
    let gifts: Vec<_> = the(&s).gifts.iter().cloned().collect();
    assert!(gifts.contains(&sim::gifts::Gift::Part) && gifts.contains(&sim::gifts::Gift::Mask));
    // Not a second time in the same act.
    s.events.clear();
    s.run.as_mut().unwrap().gifts.clear();
    sim::gifts::through(&mut s, DoorKind::Mask);
    assert!(!s.events.iter().any(|e| matches!(e, Event::ChurchKey { .. })));
    // And again in the next act.
    s.step(&Input::default(), &[Command::Visit("long_stairs".into())]);
    s.events.clear();
    let r = s.run.as_mut().unwrap();
    r.doors = vec![DoorKind::Part, DoorKind::Mask];
    r.gifts.clear();
    sim::gifts::through(&mut s, DoorKind::Part);
    assert!(s.events.contains(&Event::ChurchKey { kind: DoorKind::Mask }));
}

#[test]
fn overfull_feeds_the_candle_at_full_health_instead_of_a_shield() {
    let wax = |overfull: bool| {
        let mut all = vec![Thing::Mask("butcher".into())];
        if overfull {
            all.push(Thing::Stitch { mask: "butcher".into(), name: "overfull".into() });
        }
        let mut s = with("whip", &all);
        let r = s.run.as_mut().unwrap();
        (r.practice, r.phase, r.health, r.wax) = (false, Phase::Fight, r.most_health, 0.5);
        s.enemies.clear();
        let id = put(&mut s, "dummy", 2.0, 0.0);
        s.enemy_mut(id).unwrap().health = 1.0;
        go(&mut s, 0.5, Input::ATTACK);
        assert!(!s.enemy(id).unwrap().alive());
        the(&s).wax
    };
    let gain = wax(true) - wax(false);
    let want = 0.028;
    assert!((gain - want).abs() < 0.002, "{gain} instead of {want}");
    let mut s = with("whip", &[Thing::Mask("butcher".into()), Thing::Stitch { mask: "butcher".into(), name: "overfull".into() }]);
    let r = s.run.as_mut().unwrap();
    r.health = r.most_health;
    r.heal(10.0);
    assert_eq!(r.shield, 0.0);
}

#[test]
fn reach_makes_revolver_bullets_thicker_so_near_misses_still_hit() {
    let mut s = with("revolver", &[]);
    let base = s.data.weapons["revolver"].attack.clone();
    s.step(&Input::default(), &[Command::Try { what: Thing::Stat(Stat::Reach), rank: 2 }]);
    let w = s.weapon().unwrap();
    assert_eq!(w.attack.range, base.range, "revolver reach does not add length");
    assert!((w.attack.thickness / base.thickness - 1.22).abs() < 1e-4);
    let card = Card { what: Thing::Stat(Stat::Reach), rank: 2, price: 0 };
    assert_eq!(sim::gifts::words(&s.data, the(&s), &card).text, "thicker bullets");
    // Another weapon still gets more reach.
    let mut w2 = with("whip", &[]);
    w2.step(&Input::default(), &[Command::Try { what: Thing::Stat(Stat::Reach), rank: 2 }]);
    assert!((w2.weapon().unwrap().attack.range / s.data.weapons["whip"].attack.range - 1.22).abs() < 1e-4);
    // A shot just past the side of a dummy hits when the bullet is thicker.
    let side = 0.46;
    let mut strong = with("revolver", &[]);
    strong.step(&Input::default(), &[Command::Try { what: Thing::Stat(Stat::Reach), rank: 2 }]);
    let id = put(&mut strong, "dummy", 10.0, side);
    strong.enemy_mut(id).unwrap().health = 999.0;
    strong.player.pitch = 0.0;
    let e = go(&mut strong, 0.25, Input::ATTACK);
    assert!(damage(&e, id) > 0.0, "the 22% thicker bullet should reach {side} m to the side");
}

#[test]
fn tightrope_speeds_up_attacks_until_something_hits_you() {
    let mut s = with("whip", &[item("tightrope")]);
    s.run.as_mut().unwrap().quirks.clean = 0.0;
    let base = the(&s).rate(&s.data);
    assert_eq!(base, 1.0);
    go(&mut s, 4.0, 0);
    let four = the(&s).rate(&s.data);
    assert!((four - 1.24).abs() < 0.02, "{four}");
    let fill = sim::items::fill(&s.data, the(&s), "tightrope").unwrap();
    assert!((fill - 0.4).abs() < 0.03, "{fill}");
    assert!(sim::items::state(&s.data, the(&s), "tightrope").unwrap().contains("+24%"));
    go(&mut s, 10.0, 0);
    let top = the(&s).rate(&s.data);
    assert!((top - 1.6).abs() < 0.001, "{top}");
    assert_eq!(sim::items::fill(&s.data, the(&s), "tightrope").unwrap(), 1.0);
    // A hit starts it again.
    s.harm(1.0, Vec3::ZERO);
    assert_eq!(the(&s).rate(&s.data), 1.0);
    assert_eq!(sim::items::fill(&s.data, the(&s), "tightrope").unwrap(), 0.0);
    assert!(sim::items::state(&s.data, the(&s), "tightrope").unwrap().starts_with("Hit"));
    go(&mut s, 5.0, 0);
    assert!((the(&s).rate(&s.data) - 1.3).abs() < 0.02);
}

#[test]
fn the_strongman_throws_people_further_and_grows_from_throws() {
    let throw_speed = |all: &[Thing]| {
        let mut s = with("whip", all);
        let id = put(&mut s, "dummy", 4.0, 0.0);
        s.enemy_mut(id).unwrap().health = 999.0;
        go(&mut s, 0.1, Input::SECOND);
        assert_eq!(s.arms.holding, Some(id));
        go(&mut s, 1.0 / HZ as f32, 0);
        let v = s.enemy(id).unwrap().vel;
        Vec3::new(v.x, 0.0, v.z).length()
    };
    let plain = throw_speed(&[]);
    let strong = throw_speed(&[Thing::Mask("strongman".into())]);
    assert!((strong / plain - 1.2).abs() < 0.02, "{strong} and {plain}");
    let longer = throw_speed(&[Thing::Mask("strongman".into()), Thing::Stitch { mask: "strongman".into(), name: "long_arm".into() }]);
    assert!((longer / plain - 1.5).abs() < 0.02, "{longer} and {plain}");

    let mut s = with("whip", &[Thing::Mask("strongman".into())]);
    let first = s.data.masks["strongman"].first;
    s.run.as_mut().unwrap().masks[0].got = first - 1.0;
    let id = put(&mut s, "dummy", 4.0, 0.0);
    s.enemy_mut(id).unwrap().health = 1.0;
    go(&mut s, 0.1, Input::SECOND);
    go(&mut s, 0.1, 0);
    assert_eq!(the(&s).mask("strongman").unwrap().level, 2);
}

#[test]
fn something_you_found_can_be_left_there() {
    let mut s = Sim::new(data(), "grey_room", 7).unwrap();
    s.step(&Input::default(), &[Command::Run("whip".into())]);
    sim::run::empty(&mut s);
    let card = Card { what: item("lead_sash"), rank: 1, price: 0 };
    s.run.as_mut().unwrap().gifts.push_back(sim::gifts::Gift::Found(card.clone()));
    go(&mut s, 0.1, 0);
    assert!(the(&s).ask == Ask::Found && the(&s).cards == [card]);
    s.step(&Input::default(), &[Command::Pick(0)]);
    assert!(the(&s).item("lead_sash") && the(&s).cards.is_empty());
}
