//! The wax layer of the Long Stairs: the first hit only cracks the shell, a hard hit breaks shell and body,
//! and the layers belong to the acts in data.

use sim::enemy::Enemy;
use sim::run::Phase;
use sim::world::Hurt;
use sim::{Command, Data, Event, HZ, Input, Sim, Vec3};
use std::path::Path;
use std::sync::Arc;

fn data() -> Arc<Data> {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    Arc::new(Data::from_table(Data::load(root).unwrap().raw, vec![]).unwrap())
}

/// A real run standing in the Long Stairs, with no waves left and nobody there.
fn in_long_stairs(weapon: &str) -> Sim {
    let mut s = Sim::new(data(), "grey_room", 5).unwrap();
    s.step(&Input::default(), &[Command::Run(weapon.into()), Command::Visit("long_stairs".into())]);
    sim::run::empty(&mut s);
    s.enemies.clear();
    wait(&mut s, 1.0);
    s.enemies.clear();
    s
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

fn put(s: &mut Sim, kind: &str, at: Vec3) -> u32 {
    let id = 1000 + s.enemies.len() as u32;
    let mut e = Enemy::new(id, kind, &s.data.enemies[kind], at, 0.0);
    e.on_ground = true;
    e.shell = true;
    s.enemies.push(e);
    id
}

#[test]
fn layers_belong_to_the_acts_and_only_wax_runs_in_long_stairs() {
    let d = data();
    for name in ["paper", "wax", "gold"] {
        assert!(d.layers.contains_key(name), "{name}");
    }
    assert!(d.layers["wax"].on && d.layers["wax"].shell);
    assert!(!d.layers["paper"].on && !d.layers["gold"].on);
    let acts: Vec<&str> = d.run.act.iter().map(|a| a.layer.as_str()).collect();
    assert_eq!(acts, ["paper", "wax", "gold"]);
    for (id, map) in &d.maps {
        let layered = map.room.as_ref().is_some_and(|r| r.layer);
        assert_eq!(layered, id == "long_stairs", "{id}");
    }
    // In game, only the Long Stairs wears an active layer.
    let mut s = in_long_stairs("whip");
    assert_eq!(s.layer().map(|l| l.name.as_str()), Some("Wax"));
    s.step(&Input::default(), &[Command::Visit("church_roof".into())]);
    assert!(s.layer().is_none());
    s.step(&Input::default(), &[Command::Visit("three_terraces".into())]);
    assert!(s.layer().is_none());
    // Enemies that come out in the Long Stairs wear the shell.
    let mut s = Sim::new(data(), "grey_room", 5).unwrap();
    s.step(&Input::default(), &[Command::Run("whip".into()), Command::Visit("long_stairs".into())]);
    let mut found = false;
    for _ in 0..HZ * 4 {
        s.step(&Input { yaw: s.player.yaw, ..Default::default() }, &[]);
        if let Some(e) = s.enemies.iter().find(|e| e.alive()) {
            assert!(e.shell, "{}", e.kind);
            found = true;
            break;
        }
    }
    assert!(found, "someone came out of a door");
    assert!(s.run.as_ref().is_some_and(|r| r.phase == Phase::Fight || matches!(r.phase, Phase::Arriving(_))));
}

#[test]
fn the_first_hit_only_cracks_the_shell_and_the_next_hits_normally() {
    let mut s = in_long_stairs("whip");
    let at = s.player.pos + Vec3::new(0.0, 0.0, -3.0);
    let id = put(&mut s, "dummy", at);
    s.enemy_mut(id).unwrap().health = 100.0;
    s.hurt(id, Hurt { damage: 10.0, knock: true, ..Default::default() });
    let e = s.enemy(id).unwrap();
    assert!(e.alive() && e.health == 100.0 && !e.shell, "only the shell cracked");
    assert!(s.events.iter().any(|e| matches!(e, Event::Cracked { enemy, .. } if *enemy == id)), "{:?}", s.events);
    assert!(!s.events.iter().any(|e| matches!(e, Event::Hit { enemy, .. } if *enemy == id)), "no body hit yet");
    s.hurt(id, Hurt { damage: 10.0, knock: true, ..Default::default() });
    let e = s.enemy(id).unwrap();
    assert!(e.alive() && e.health == 90.0);
    assert!(s.events.iter().any(|e| matches!(e, Event::Hit { enemy, .. } if *enemy == id)));
}

#[test]
fn a_shell_does_not_hold_them_in_place() {
    let mut s = in_long_stairs("whip");
    let at = s.player.pos + Vec3::new(0.0, 0.0, -3.0);
    let id = put(&mut s, "reveller", at);
    s.hurt(id, Hurt { damage: 5.0, push: Vec3::new(0.0, 0.0, -12.0), knock: true, ..Default::default() });
    let e = s.enemy(id).unwrap();
    assert!(!e.shell && e.vel.z < -3.0, "pushed back, {:?}", e.vel);
}

#[test]
fn a_hard_hit_breaks_shell_and_body_at_once() {
    let mut s = in_long_stairs("whip");
    let at = s.player.pos + Vec3::new(0.0, 0.0, -3.0);
    let id = put(&mut s, "dummy", at);
    s.enemy_mut(id).unwrap().health = 100.0;
    let hard = s.data.layers["wax"].hard;
    s.hurt(id, Hurt { damage: hard - 0.5, knock: true, ..Default::default() });
    assert_eq!(s.enemy(id).unwrap().health, 100.0, "just under is still only a crack");
    s.enemy_mut(id).unwrap().shell = true;
    s.hurt(id, Hurt { damage: hard, knock: true, ..Default::default() });
    let e = s.enemy(id).unwrap();
    assert!(!e.shell && e.health == 100.0 - hard, "shell and body together");
    assert!(s.events.iter().any(|e| matches!(e, Event::Cracked { enemy, .. } if *enemy == id)));
    assert!(s.events.iter().any(|e| matches!(e, Event::Hit { enemy, .. } if *enemy == id)));
}
