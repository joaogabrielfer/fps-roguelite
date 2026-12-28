//! The six parts that feel new: Bell Cord, Tailwhip, Fish Hooks, Wrecking Ball, Loose Screw and Glass Eye.

use sim::enemy::Enemy;
use sim::gifts::Thing;
use sim::run::Run;
use sim::{Command, Data, Event, HZ, Input, Sim, Vec3};
use std::path::Path;
use std::sync::Arc;

fn data() -> Arc<Data> {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    Arc::new(Data::from_table(Data::load(root).unwrap().raw, vec![]).unwrap())
}
fn part(id: &str) -> Thing {
    Thing::Part(id.into())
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
/// One crack, then the wait after it.
fn crack(s: &mut Sim) -> Vec<Event> {
    let mut e = go(s, 0.03, Input::ATTACK);
    e.extend(go(s, 0.6, 0));
    e
}
fn keep(s: &mut Sim, id: u32, ahead: f32, side: f32) {
    let look = sim::look_dir(s.player.yaw, 0.0);
    let at = s.player.pos + look * ahead + Vec3::new(-look.z, 0.0, look.x) * side;
    let e = s.enemy_mut(id).unwrap();
    (e.pos, e.vel, e.down, e.health) = (at, Vec3::ZERO, 0.0, 9999.0);
}

#[test]
fn bell_cord_rings_the_tune_and_the_eighth_stops_everyone_near() {
    let mut s = with("whip", &[part("bell_cord")]);
    let id = put(&mut s, "dummy", 4.0, 0.0);
    let far = put(&mut s, "dummy", 11.0, 0.0);
    let mut notes = vec![];
    let mut hurts = vec![];
    for i in 0..8 {
        keep(&mut s, id, 4.0, 0.0);
        keep(&mut s, far, 11.0, 0.0);
        let e = crack(&mut s);
        notes.extend(e.iter().filter_map(|e| if let Event::BellNote { note } = e { Some(*note) } else { None }));
        hurts.push(damage(&e, id));
        if i < 7 {
            assert!(!has(&e, |e| matches!(e, Event::Bell { .. })), "the big bell rang early at hit {i}");
        } else {
            assert!(has(&e, |e| matches!(e, Event::Bell { .. })), "no big bell on the eighth hit");
        }
    }
    assert_eq!(notes, (0..8).collect::<Vec<u32>>());
    assert!(hurts.windows(2).all(|w| w[1] > w[0]), "every hit in a row has to hurt more: {hurts:?}");
    assert!(s.enemy(id).unwrap().still > 0.0 && s.enemy(id).unwrap().act != sim::enemy::Act::None);
    assert_eq!(s.enemy(far).unwrap().still, 0.0, "someone far away wasn't near the bell");
    // After a second they move again, and the tune starts over.
    go(&mut s, 1.1, 0);
    assert_eq!(s.enemy(id).unwrap().still, 0.0);
    keep(&mut s, id, 4.0, 0.0);
    keep(&mut s, far, 11.0, 0.0);
    let e = crack(&mut s);
    assert!(has(&e, |e| *e == Event::BellNote { note: 0 }), "{e:?}");
}

#[test]
fn bell_cord_starts_over_after_a_miss() {
    let mut s = with("whip", &[part("bell_cord")]);
    let id = put(&mut s, "dummy", 4.0, 0.0);
    keep(&mut s, id, 4.0, 0.0);
    crack(&mut s);
    keep(&mut s, id, 4.0, 0.0);
    let e = crack(&mut s);
    assert!(has(&e, |e| *e == Event::BellNote { note: 1 }));
    // Look away and miss.
    keep(&mut s, id, 4.0, 0.0);
    let _ = go(&mut s, 0.6, 0);
    s.player.yaw += std::f32::consts::PI;
    let _ = crack(&mut s);
    s.player.yaw -= std::f32::consts::PI;
    keep(&mut s, id, 4.0, 0.0);
    let e = crack(&mut s);
    assert!(has(&e, |e| *e == Event::BellNote { note: 0 }), "{e:?}");
    assert_eq!(the(&s).row, 1);
}
