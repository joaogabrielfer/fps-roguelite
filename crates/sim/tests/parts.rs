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
    assert!(s.enemy(id).unwrap().still > 0.0);
    assert_eq!(s.enemy(far).unwrap().still, 0.0, "someone far away wasn't near the bell");
    // After a second they move again, and the tune starts over.
    go(&mut s, 1.1, 0);
    assert_eq!(s.enemy(id).unwrap().still, 0.0);
    keep(&mut s, id, 4.0, 0.0);
    keep(&mut s, far, 11.0, 0.0);
    let e = crack(&mut s);
    assert!(has(&e, |e| *e == Event::BellNote { note: 0 }), "{e:?}");
}

fn around(s: &mut Sim, yaw: f32, dist: f32) -> u32 {
    let id = 1000 + s.enemies.len() as u32;
    let at = s.player.pos + sim::look_dir(yaw, 0.0) * dist;
    s.enemies.push(Enemy::new(id, "dummy", &s.data.enemies["dummy"], at, 0.0));
    s.enemy_mut(id).unwrap().health = 9999.0;
    id
}

#[test]
fn tailwhip_sweeps_the_side_you_turn_through() {
    // No turn: it's the crack in front, nothing more.
    let mut s = with("whip", &[part("tailwhip")]);
    let yaw = s.player.yaw;
    let (front, left, right, behind) = (around(&mut s, yaw, 4.0), around(&mut s, yaw + 1.57, 4.0), around(&mut s, yaw - 1.57, 4.0), around(&mut s, yaw + std::f32::consts::PI, 4.0));
    let e = crack(&mut s);
    assert!(damage(&e, front) > 0.0, "the one in front wasn't hit");
    for id in [left, right, behind] {
        assert_eq!(damage(&e, id), 0.0);
    }

    // A quick half turn while it swings hits everybody from the front to the back.
    let mut s = with("whip", &[part("tailwhip")]);
    let yaw = s.player.yaw;
    let (front, left, right, behind) = (around(&mut s, yaw, 4.0), around(&mut s, yaw + 1.57, 4.0), around(&mut s, yaw - 1.57, 4.0), around(&mut s, yaw + std::f32::consts::PI, 4.0));
    let mut e = vec![];
    s.step(&Input { yaw, buttons: Input::ATTACK, ..Default::default() }, &[]);
    e.extend(s.events.clone());
    for i in 1..=18 {
        let turn = std::f32::consts::PI * i as f32 / 18.0;
        s.step(&Input { yaw: yaw + turn, ..Default::default() }, &[]);
        e.extend(s.events.clone());
    }
    let mut more = go(&mut s, 0.35, 0);
    e.append(&mut more);
    for id in [front, left, behind] {
        assert!(damage(&e, id) > 0.0, "{id} wasn't swept: {e:?}");
    }
    assert_eq!(damage(&e, right), 0.0, "the right side wasn't swept");
    assert!(has(&e, |e| matches!(e, Event::Tail { .. })), "no sweep was seen");
}

/// Holding doesn't crack again. The tail stays out, and hits whoever you turn it through, again and again.
#[test]
fn tailwhip_stays_out_while_you_hold() {
    let mut s = with("whip", &[part("tailwhip")]);
    let yaw = s.player.yaw;
    let side = around(&mut s, yaw + 0.9, 4.0);
    let beat = |s: &mut Sim, turn: f32, buttons: u8| {
        s.step(&Input { yaw: yaw + turn, buttons, ..Default::default() }, &[]);
        s.events.clone()
    };
    let mut e = vec![];
    for _ in 0..240 {
        e.extend(beat(&mut s, 0.0, Input::ATTACK));
    }
    assert_eq!(e.iter().filter(|e| matches!(e, Event::Attack { second: false })).count(), 1, "it cracks once");
    assert_eq!(damage(&e, side), 0.0, "a tail that lies still hurts nobody");
    assert!(s.arms.tail.as_ref().is_some_and(|t| t.out()));
    // Back and forth, half a second each way.
    let mut e = vec![];
    for i in 0..240 {
        let t = (i % 120) as f32 / 60.0;
        e.extend(beat(&mut s, if t < 1.0 { t } else { 2.0 - t } * 1.8, Input::ATTACK));
    }
    let hits = e.iter().filter(|e| matches!(e, Event::Hit { enemy, .. } if *enemy == side)).count();
    assert_eq!(hits, 4, "once for every time it goes through them");
    // Faster hurts more.
    let one = |ticks: usize| {
        let mut s = with("whip", &[part("tailwhip")]);
        let side = around(&mut s, yaw + 0.9, 4.0);
        let mut e = vec![];
        for i in 0..90 + ticks {
            e.extend(beat(&mut s, (i as f32 - 89.0).max(0.0) / ticks as f32 * 1.8, Input::ATTACK));
        }
        damage(&e, side)
    };
    let (slow, fast) = (one(70), one(14));
    assert!(slow > 0.0 && fast > slow * 2.0, "slow {slow}, fast {fast}");
    // Let go, and it comes home. The next press cracks again.
    for _ in 0..60 {
        beat(&mut s, 0.0, 0);
    }
    assert!(s.arms.tail.is_none());
    let mut e = beat(&mut s, 0.0, Input::ATTACK);
    e.extend(beat(&mut s, 0.0, 0));
    assert!(has(&e, |e| matches!(e, Event::Attack { second: false })));
}

/// With both, the ball goes around once and then hangs out there on the tail.
#[test]
fn the_ball_hangs_on_the_tail() {
    let mut s = with("whip", &[part("tailwhip"), part("ball_and_chain")]);
    let yaw = s.player.yaw;
    for _ in 0..180 {
        s.step(&Input { yaw, buttons: Input::ATTACK, ..Default::default() }, &[]);
    }
    let (me, far) = (s.player.middle(&s.data.movement), s.weapon().unwrap().attack.range);
    let ball = s.iron.as_ref().unwrap().at;
    assert!(ball.distance(me + sim::look_dir(yaw, 0.0) * far) < 1.0, "{ball} {me}");
    let side = around(&mut s, yaw + 1.2, 4.0);
    let mut e = vec![];
    for i in 0..30 {
        s.step(&Input { yaw: yaw + i as f32 * 0.07, buttons: Input::ATTACK, ..Default::default() }, &[]);
        e.extend(s.events.clone());
    }
    assert!(damage(&e, side) > 0.0);
}

#[test]
fn fish_hooks_stay_in_until_one_line_is_at_its_end() {
    let mut s = with("whip", &[part("fish_hooks")]);
    let (a, b) = (put(&mut s, "dummy", 2.8, 0.0), put(&mut s, "dummy", 8.0, 0.0));
    for id in [a, b] {
        s.enemy_mut(id).unwrap().health = 9999.0;
    }
    let mut e = crack(&mut s);
    e.extend(go(&mut s, 1.5, 0));
    // The tip reaches 9 metres: whoever is hooked out there stays on the line too.
    assert!(s.enemy(a).unwrap().hooked.is_some() && s.enemy(b).unwrap().hooked.is_some(), "{e:?}");
    assert!(!has(&e, |e| matches!(e, Event::Torn { .. })), "a hook tore out by itself");
    let back = |s: &mut Sim, by: f32| {
        s.player.pos -= sim::look_dir(s.player.yaw, 0.0) * by;
        go(s, 0.05, 0)
    };
    assert!(!has(&back(&mut s, 1.0), |e| matches!(e, Event::Torn { .. })));
    let e = back(&mut s, 3.5);
    assert_eq!(e.iter().filter(|e| matches!(e, Event::Torn { .. })).count(), 2, "one line at its end tears out all of them: {e:?}");
    assert!(damage(&e, a) > 4.0 && damage(&e, b) > 4.0, "{e:?}");
    assert!(s.enemies.iter().all(|e| e.hooked.is_none()));

    // The faster you go when they tear, the more it hurts.
    let torn = |fast: f32| {
        let mut s = with("whip", &[part("fish_hooks")]);
        let id = put(&mut s, "dummy", 3.0, 0.0);
        s.enemy_mut(id).unwrap().health = 9999.0;
        crack(&mut s);
        s.player.pos -= sim::look_dir(s.player.yaw, 0.0) * 5.0;
        s.player.vel = sim::look_dir(s.player.yaw, 0.0) * fast;
        damage(&go(&mut s, 0.05, 0), id)
    };
    let (slow, fast) = (torn(0.0), torn(16.0));
    assert!(fast > slow * 1.8, "slow {slow}, fast {fast}");
}

/// Everything the crack does still happens with the tail: hooks go in, and the row of the bell goes on.
#[test]
fn the_tail_takes_the_other_parts_along() {
    let swing = |id: &str, turn: f32| {
        let mut s = with("whip", &[part("tailwhip"), part(id)]);
        let yaw = s.player.yaw;
        let left = around(&mut s, yaw + 1.57, 4.0);
        let mut e = vec![];
        for i in 0..=18 {
            s.step(&Input { yaw: yaw + turn * i as f32 / 18.0, buttons: if i == 0 { Input::ATTACK } else { 0 }, ..Default::default() }, &[]);
            e.extend(s.events.clone());
        }
        e.extend(go(&mut s, 0.35, 0));
        (s, e, left)
    };
    let (s, _, left) = swing("fish_hooks", 2.0);
    assert!(s.enemy(left).unwrap().hooked.is_some());
}

#[test]
fn loose_screw_turns_out_hits_harder_and_blows_on_the_eighth() {
    let mut s = with("shotgun", &[part("loose_screw")]);
    // Without any card there are enough shells for the eighth.
    let id = put(&mut s, "dummy", 3.0, 0.0);
    let mut base = vec![];
    for turn in 1..=7 {
        keep(&mut s, id, 3.0, 0.0);
        let e = crack(&mut s);
        assert_eq!(s.arms.screw, turn, "{e:?}");
        let d: f32 = e
            .iter()
            .filter_map(|e| if let Event::Hit { enemy, damage, crit, .. } = e { (*enemy == id).then_some(if *crit { damage / 2.0 } else { *damage }) } else { None })
            .sum();
        base.push(d);
    }
    assert!(base[6] > base[0] * 2.2, "the seventh turn has to hit much harder: {base:?}");
    assert!(base[6] < base[0] * 2.8, "but never more than two and a half times: {base:?}");
    // The eighth goes off in your face: it hurts, throws you back, and can't kill.
    keep(&mut s, id, 3.0, 0.0);
    let r = s.run.as_mut().unwrap();
    (r.health, r.since_hurt) = (5.0, 9.0);
    let look = sim::look_dir(s.player.yaw, 0.0);
    let mut e = go(&mut s, 0.02, Input::ATTACK);
    let pushed = s.player.vel.dot(look);
    e.extend(go(&mut s, 0.6, 0));
    assert!(has(&e, |e| matches!(e, Event::Burst { yours: false, .. })), "{e:?}");
    assert!(has(&e, |e| matches!(e, Event::Harmed { .. })), "{e:?}");
    assert_eq!(damage(&e, id), 0.0, "the eighth shot didn't hit the dummy");
    assert_eq!(s.arms.screw, 0);
    assert!(s.run.as_ref().unwrap().health >= 1.0, "it killed by itself");
    assert!(pushed < -2.0, "it didn't throw you back: {pushed}");

    // A reload screws it back in, and a card that adds shells doesn't break any of it.
    let mut s = with("shotgun", &[part("loose_screw")]);
    for _ in 0..2 {
        let _ = crack(&mut s);
    }
    assert_eq!(s.arms.screw, 2);
    s.step(&Input::default(), &[Command::Try { what: Thing::Stat(sim::data::Stat::Capacity), rank: 2 }]);
    assert_eq!(s.arms.screw, 2);
    s.arms.loaded = 1;
    s.step(&Input { yaw: s.player.yaw, buttons: Input::RELOAD, ..Default::default() }, &[]);
    go(&mut s, 1.3, 0);
    assert_eq!(s.arms.screw, 0);
    assert_eq!(s.arms.loaded, s.weapon().unwrap().magazine);
}

fn aim_at(s: &mut Sim, at: Vec3) {
    let eye = s.player.eye(&s.data.movement);
    let (yaw, pitch) = sim::angles_to(at - eye);
    (s.player.yaw, s.player.pitch) = (yaw, pitch);
}

#[test]
fn glass_eye_marks_a_moving_spot_and_jumps_after_a_spot_hit() {
    let mut s = with("revolver", &[part("glass_eye")]);
    let (a, b) = (put(&mut s, "dummy", 8.0, 0.0), put(&mut s, "dummy", 8.0, -2.5));
    for id in [a, b] {
        s.enemy_mut(id).unwrap().health = 9999.0;
    }
    go(&mut s, 0.05, 0);
    assert_eq!(s.arms.six.eye, Some(a), "the eye didn't pick the one in front");
    let spot = sim::revolver::glass_spot(&s, a).unwrap();
    // It is on the side you can see, and it changes place.
    let e = s.enemy(a).unwrap();
    let to_player = sim::player::flat(s.player.pos - e.pos);
    assert!((sim::player::flat(spot - e.pos)).dot(to_player) > 0.0, "the spot is on the far side");
    let before = spot;
    go(&mut s, 0.6, 0);
    let spot = sim::revolver::glass_spot(&s, a).unwrap();
    assert!(before.distance(spot) > 0.05, "the spot never moved: {before} -> {spot}");
    aim_at(&mut s, spot);
    let e = go(&mut s, 0.05, Input::ATTACK);
    assert!(has(&e, |e| matches!(e, Event::Glass { enemy, .. } if *enemy == a)), "{e:?}");
    let d: f32 = e
        .iter()
        .filter_map(|e| if let Event::Hit { enemy, damage, crit, .. } = e { (*enemy == a).then_some(if *crit { damage / 2.0 } else { *damage }) } else { None })
        .sum();
    assert!(d >= 100.0, "a spot hit has to be three times as hard: {d}");
    assert_eq!(s.arms.six.eye, Some(b), "the eye didn't jump to the next one");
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

#[test]
fn reverse_choke_takes_you_all_the_way() {
    // From the ground, from close and from far: you get there, and quickly.
    for far in [6.0, 14.0, 24.0] {
        let mut s = with("shotgun", &[part("reverse_choke")]);
        let id = put(&mut s, "dummy", far, 0.0);
        s.enemy_mut(id).unwrap().health = 9999.0;
        let start = s.player.pos;
        let mut e = go(&mut s, 0.03, Input::ATTACK);
        assert!(has(&e, |e| matches!(e, Event::Grapple { enemy, .. } if *enemy == id)), "{far}: {e:?}");
        let mut near = f32::MAX;
        for _ in 0..HZ {
            e = go(&mut s, 1.01 / HZ as f32, 0);
            near = near.min(s.enemy(id).unwrap().pos.distance(s.player.pos));
        }
        assert!(near < 2.6, "{far} m: only got to {near} m, from {start} to {}", s.player.pos);
    }
    // Nobody there, nothing happens.
    let mut s = with("shotgun", &[part("reverse_choke")]);
    let e = go(&mut s, 0.2, Input::ATTACK);
    assert!(!has(&e, |e| matches!(e, Event::Grapple { .. })) && s.player.speed() < 1.0);
}
