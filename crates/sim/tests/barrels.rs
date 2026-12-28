//! Both Barrels: two slugs that meet ahead, and the parts that change them.

use sim::gifts::{Thing, fit};
use sim::{Command, Data, Event, HZ, Input, Sim};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

fn game(map: &str, seed: u64) -> Sim {
    let mut raw = Data::load(root()).unwrap().raw;
    let maps = raw.get_mut("maps").unwrap().as_table_mut().unwrap();
    maps.insert("test".into(), toml::Value::Table(map.parse().unwrap()));
    Sim::new(Arc::new(Data::from_table(raw, vec![]).unwrap()), "test", seed).unwrap()
}

const FLAT: &str = r#"
name = "flat"
floor = -50.0
spawn = { at = [0.0, 0.05, 0.0] }
[[box]]
at = [0.0, -1.0, 0.0]
size = [400.0, 1.0, 2000.0]
"#;

fn armed(parts: &[&str], map: &str, seed: u64) -> Sim {
    let mut s = game(map, seed);
    s.step(&Input::default(), &[Command::Weapon("shotgun".into())]);
    if parts.contains(&"short_goodbye") && parts.contains(&"both_barrels") {
        // Two barrels only fit with a third arm.
        s.step(&Input::default(), &[Command::Try { what: Thing::Item("third_arm".into()), rank: 0 }]);
    }
    for p in parts {
        s.step(&Input { yaw: s.player.yaw, ..Default::default() }, &[Command::Try { what: Thing::Part((*p).into()), rank: 0 }]);
    }
    for _ in 0..(0.4 * HZ as f32) as u32 {
        s.step(&Input::default(), &[]);
    }
    s
}

fn shoot(s: &mut Sim) -> Vec<Event> {
    s.events.clear();
    s.step(&Input { buttons: Input::ATTACK, yaw: s.player.yaw, ..Default::default() }, &[]);
    std::mem::take(&mut s.events)
}

fn hit_damage(e: &[Event]) -> Vec<(f32, bool)> {
    e.iter().filter_map(|e| if let Event::Hit { damage, sweet, .. } = e { Some((*damage, *sweet)) } else { None }).collect()
}

#[test]
fn two_slugs_are_sweet_when_they_meet_ahead() {
    let damage = |z: f32| {
        let map = format!("{FLAT}\n[[enemy]]\nkind = \"dummy\"\nat = [0.0, 0.0, {z:.2}]\n");
        let mut s = armed(&["both_barrels"], &map, 7);
        s.enemies[0].health = 1000.0;
        hit_damage(&shoot(&mut s))
    };
    let near = damage(-3.0);
    assert_eq!(near.len(), 1, "{near:?}");
    assert!((near[0].0 - 162.0).abs() < 0.1 && !near[0].1, "{near:?}");
    let far = damage(-12.0);
    assert_eq!(far.len(), 1, "{far:?}");
    assert!((far[0].0 - 243.0).abs() < 0.1 && far[0].1, "{far:?}");
}

#[test]
fn two_people_side_by_side_get_one_slug_each() {
    let map = format!("{FLAT}\n[[enemy]]\nkind = \"dummy\"\nat = [-0.7, 0.0, -3.0]\n[[enemy]]\nkind = \"dummy\"\nat = [0.7, 0.0, -3.0]\n");
    let mut s = armed(&["both_barrels"], &map, 7);
    for e in &mut s.enemies {
        e.health = 1000.0;
    }
    let hits = hit_damage(&shoot(&mut s));
    assert_eq!(hits.len(), 2, "{hits:?}");
    for (damage, sweet) in hits {
        assert!((damage - 81.0).abs() < 0.1 && !sweet, "{damage} {sweet}");
    }
}

#[test]
fn a_wall_beside_you_pulls_the_slug_start_in() {
    let map = format!("{FLAT}\n[[box]]\nat = [-0.46, 0.0, 0.0]\nsize = [0.10, 4.0, 10.0]\n");
    let mut s = armed(&["both_barrels"], &map, 7);
    let e = shoot(&mut s);
    let lines: Vec<(sim::Vec3, sim::Vec3)> = e
        .iter()
        .filter_map(|e| if let Event::Line { from, to, .. } = e { Some((*from, *to)) } else { None })
        .collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    for (from, _) in &lines {
        assert!(from.x > -0.41, "{from}");
    }
    assert!(lines.iter().any(|(from, _)| (from.x + 0.39).abs() < 0.03), "{lines:?}");
}

#[test]
fn the_plain_shotgun_is_unchanged() {
    let map = format!("{FLAT}\n[[enemy]]\nkind = \"dummy\"\nat = [0.0, 0.0, -5.0]\n");
    let mut s = game(&map, 42);
    s.step(&Input::default(), &[Command::Weapon("shotgun".into())]);
    for _ in 0..(0.5 * HZ as f32) as u32 {
        s.step(&Input::default(), &[]);
    }
    s.enemies[0].health = 100000.0;
    let mut got = vec![];
    for _ in 0..2 {
        let e = shoot(&mut s);
        got.extend(e.iter().filter_map(|e| if let Event::Hit { damage, sweet, crit, .. } = e { Some((*damage, *sweet, *crit)) } else { None }));
        for _ in 0..(0.8 * HZ as f32) as u32 {
            s.step(&Input::default(), &[]);
        }
    }
    assert_eq!(got, vec![(81.0, false, false), (81.0, false, false)]);
}

#[test]
fn short_goodbye_and_both_barrels_still_fire_each_side() {
    let data = Data::load(root()).unwrap();
    let none = BTreeMap::new();
    for order in [["both_barrels", "short_goodbye"], ["short_goodbye", "both_barrels"]] {
        let parts: Vec<String> = order.iter().map(|s| s.to_string()).collect();
        let w = fit(&data, &none, "shotgun", &parts).unwrap();
        assert!(w.attack.pellets >= 2, "{order:?}: {}", w.attack.pellets);
        assert!(w.attack.apart > 0.0 && w.attack.pellets % 2 == 0, "{order:?}: {:.2} {:.2}", w.attack.apart, w.attack.spread);
        let mut s = armed(&order, FLAT, 7);
        let e = shoot(&mut s);
        let froms: Vec<f32> = e.iter().filter_map(|e| if let Event::Line { from, .. } = e { Some(from.x) } else { None }).collect();
        assert!(froms.len() >= 2, "{order:?}: {froms:?}");
        assert!(froms.iter().any(|x| *x < -0.1) && froms.iter().any(|x| *x > 0.1), "{order:?}: {froms:?}");
    }
}

#[test]
fn one_shell_left_reloads_like_none() {
    let mut s = armed(&["both_barrels"], FLAT, 7);
    s.arms.loaded = 1;
    s.step(&Input::default(), &[]);
    assert!(s.arms.reloading > 0.0, "it loads by itself");
    // Shooting closes it, but only once a whole shot is in there.
    let full = s.weapon().unwrap().magazine;
    for _ in 0..HZ * 6 {
        let button = if s.tick % 8 == 0 { Input::ATTACK } else { 0 };
        s.step(&Input { buttons: button, yaw: s.player.yaw, ..Default::default() }, &[]);
        assert!(s.arms.reloading > 0.0 || s.arms.loaded != 1 || s.events.iter().any(|e| matches!(e, Event::Attack { .. })), "stuck with one shell of {full}");
    }
    // Any other shotgun still shoots its last one.
    let mut s = armed(&[], FLAT, 7);
    s.arms.loaded = 1;
    s.step(&Input::default(), &[]);
    assert_eq!(s.arms.reloading, 0.0);
    assert!(shoot(&mut s).iter().any(|e| matches!(e, Event::Attack { second: false })));
}
