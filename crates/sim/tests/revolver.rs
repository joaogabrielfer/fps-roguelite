//! The revolver: heads, shells one by one, emptying it, looking closer, shots that find somebody, and its parts.

use sim::enemy::Enemy;
use sim::gifts::Thing;
use sim::revolver::{self, HAND};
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
fn item(id: &str) -> Thing {
    Thing::Item(id.into())
}
/// The grey room on the free floor, with a revolver and these on it.
fn with(all: &[Thing]) -> Sim {
    let mut s = Sim::new(data(), "grey_room", 3).unwrap();
    s.enemies.clear();
    let mut todo = vec![Command::Weapon("revolver".into())];
    todo.extend(all.iter().map(|t| Command::Try { what: t.clone(), rank: 0 }));
    s.step(&Input::default(), &todo);
    go(&mut s, 0.6, 0);
    s.enemies.clear();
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
/// Looks at a height on somebody, or on the floor.
fn face(s: &mut Sim, at: Vec3) {
    let eye = s.player.eye(&s.data.movement);
    (s.player.yaw, s.player.pitch) = sim::angles_to(at - eye);
}
fn put(s: &mut Sim, ahead: f32, side: f32) -> u32 {
    let id = 1000 + s.enemies.len() as u32;
    let look = sim::look_dir(s.player.yaw, 0.0);
    let at = s.player.pos + look * ahead + Vec3::new(-look.z, 0.0, look.x) * side;
    s.enemies.push(Enemy::new(id, "dummy", &s.data.enemies["dummy"], at, 0.0));
    id
}
fn at(s: &Sim, id: u32, high: f32) -> Vec3 {
    s.enemy(id).unwrap().pos + Vec3::Y * high
}
fn shoot(s: &mut Sim) -> Vec<Event> {
    let mut e = go(s, 0.02, Input::ATTACK);
    e.extend(go(s, 0.4, 0));
    e
}
fn hits(e: &[Event]) -> Vec<(u32, f32, bool, bool)> {
    e.iter().filter_map(|e| if let Event::Hit { enemy, damage, sweet, crit, .. } = e { Some((*enemy, *damage, *sweet, *crit)) } else { None }).collect()
}
fn count(e: &[Event], f: impl Fn(&Event) -> bool) -> usize {
    e.iter().filter(|e| f(e)).count()
}
/// Up in the air, without anything in the way of falling again.
fn up(s: &mut Sim, high: f32) {
    s.player.pos.y += high;
    s.player.vel = Vec3::ZERO;
    s.player.on_ground = false;
}

#[test]
fn a_head_counts_twice() {
    let mut s = with(&[]);
    let id = put(&mut s, 10.0, 0.0);
    let (chest, head) = (at(&s, id, 0.9), at(&s, id, 1.55));
    face(&mut s, chest);
    let body = hits(&shoot(&mut s));
    go(&mut s, 1.0, 0);
    s.enemies.clear();
    let id = put(&mut s, 10.0, 0.0);
    let _ = id;
    face(&mut s, head);
    let top = hits(&shoot(&mut s));
    let plain = |h: &(u32, f32, bool, bool)| if h.3 { h.1 / 2.0 } else { h.1 };
    assert!(!body[0].2 && top[0].2, "{body:?} {top:?}");
    assert!(plain(&top[0]) > plain(&body[0]) * 1.7, "{body:?} {top:?}");
}

#[test]
fn shells_go_in_one_by_one_and_a_shot_stops_it() {
    let mut s = with(&[]);
    face(&mut s, Vec3::new(0.0, 30.0, -40.0));
    for _ in 0..6 {
        shoot(&mut s);
    }
    assert_eq!(s.arms.loaded, 2);
    let (open, each) = s.weapon().map(|w| (w.reload, w.by_one)).unwrap();
    go(&mut s, 0.02, Input::RELOAD);
    let e = go(&mut s, open + each * 1.4, 0);
    assert_eq!((s.arms.loaded, count(&e, |e| *e == Event::Loaded)), (3, 1));
    let e = go(&mut s, 0.02, Input::ATTACK);
    assert!(e.contains(&Event::Closed) && s.arms.loaded == 2, "{}", s.arms.loaded);
    go(&mut s, 0.5, 0);
    assert_eq!((s.arms.loaded, s.arms.reloading), (2, 0.0));
    go(&mut s, 0.02, Input::RELOAD);
    let e = go(&mut s, 1.6, 0);
    assert!(e.contains(&Event::Reloaded) && s.arms.loaded == 8);
}

#[test]
fn quick_shots_get_wilder_but_not_in_a_slide() {
    let mut s = with(&[]);
    // Three shots.
    let between = s.weapon().unwrap().attack.cooldown;
    for _ in 0..2 {
        go(&mut s, 0.02, Input::ATTACK);
        go(&mut s, between, 0);
    }
    go(&mut s, 0.02, Input::ATTACK);
    assert!(s.arms.six.bloom > 2.0);
    go(&mut s, 1.5, 0);
    assert_eq!(s.arms.six.bloom, 0.0);
    s.player.vel = Vec3::new(14.0, 0.0, 0.0);
    go(&mut s, 0.1, Input::SLIDE);
    assert!(s.player.sliding);
    let before = s.arms.loaded;
    go(&mut s, 0.3, Input::SLIDE | Input::ATTACK);
    assert!(s.player.sliding && s.arms.six.bloom == 0.0 && s.arms.loaded < before);
}

#[test]
fn fan_the_hammer_empties_it_in_a_second() {
    let mut s = with(&[]);
    assert_eq!(s.second_name().unwrap(), "fan_the_hammer");
    let e = go(&mut s, 1.1, Input::SECOND);
    assert_eq!(count(&e, |e| matches!(e, Event::Line { .. })), 8);
    assert_eq!(count(&e, |e| matches!(e, Event::Attack { second: true })), 8);
    // Only while you hold it.
    let mut s = with(&[]);
    let e = [go(&mut s, 0.2, Input::SECOND), go(&mut s, 0.6, 0)].concat();
    let shots = count(&e, |e| matches!(e, Event::Line { .. }));
    assert!((1..=3).contains(&shots) && s.arms.loaded == 8 - shots as u32, "{shots} shots");
    assert!(s.arms.six.fan.is_none());
}

/// How many of a whole cylinder hit somebody this far away.
fn emptied_at(parts: &[Thing], ahead: f32) -> f32 {
    let mut got = 0;
    for turn in 0..30 {
        let mut s = with(parts);
        // Other luck every time.
        (0..turn).for_each(|_| _ = s.rng.unit());
        let id = put(&mut s, ahead, 0.0);
        let e = s.enemy_mut(id).unwrap();
        (e.health, e.thrown_least) = (9000.0, 0.0);
        // Nobody moves, so only how exact it is counts.
        let mut n = 0;
        s.arms.loaded = 8;
        while s.arms.loaded > 0 && n < 200 {
            let there = s.player.pos + sim::look_dir(s.player.yaw, 0.0) * ahead;
            let e = s.enemy_mut(id).unwrap();
            (e.pos, e.vel, e.down) = (there, Vec3::ZERO, 0.0);
            let chest = at(&s, id, 0.9);
            face(&mut s, chest);
            got += hits(&go(&mut s, 0.0084, Input::SECOND)).len();
            n += 1;
        }
    }
    got as f32 / 240.0
}
#[test]
fn emptying_it_gets_wilder_and_the_merry_go_round_keeps_it_exact() {
    let far: Vec<f32> = [4.0, 10.0, 20.0].iter().map(|d| emptied_at(&[], *d)).collect();
    println!("fan the hammer at 4, 10 and 20 m: {far:?}");
    assert!(far[0] > 0.75 && far[1] < 0.7 && far[2] < 0.35, "{far:?}");
    assert!(emptied_at(&[part("merry_go_round")], 20.0) > 0.99);
}

#[test]
fn with_the_merry_go_round_you_just_keep_holding() {
    let mut s = with(&[part("merry_go_round")]);
    s.arms.loaded = 2;
    // Two at once, and then one every time it gets one by itself.
    let e = go(&mut s, 4.2, Input::SECOND);
    let shots = count(&e, |e| matches!(e, Event::Line { .. }));
    assert!((6..=9).contains(&shots), "{shots}");
}

#[test]
fn a_head_pays_for_its_shot_with_the_merry_go_round() {
    let shot = |high: f32| {
        let mut s = with(&[part("merry_go_round")]);
        let id = put(&mut s, 8.0, 0.0);
        s.enemy_mut(id).unwrap().health = 900.0;
        s.arms.loaded = 6;
        let there = at(&s, id, high);
        face(&mut s, there);
        shoot(&mut s);
        s.arms.loaded
    };
    assert_eq!((shot(1.55), shot(0.9)), (6, 5));
}

#[test]
fn no_card_ever_gives_it_more_bullets() {
    use sim::data::Stat;
    let mut s = Sim::new(data(), "grey_room", 3).unwrap();
    s.step(&Input::default(), &[Command::Run("revolver".into())]);
    assert!(sim::gifts::everything(&s).iter().all(|e| e.card.what != Thing::Stat(Stat::Capacity)));
    for i in 0..150 {
        let by = if i % 2 == 0 { Command::LevelUp } else { Command::Offer(sim::data::DoorKind::Cursed) };
        s.step(&Input::default(), &[by]);
        let r = s.run.as_ref().unwrap();
        assert!(r.cards.iter().all(|c| c.what != Thing::Stat(Stat::Capacity)), "{:?}", r.cards);
        s.step(&Input::default(), &[if r.cards.is_empty() { Command::Leave } else { Command::Pick(0) }]);
    }
}

#[test]
fn held_breath_slows_time_for_your_own_second_and_a_half() {
    let mut s = with(&[item("held_breath")]);
    assert_eq!(revolver::pace(&s), 1.0);
    go(&mut s, 0.1, Input::SECOND);
    assert!(s.arms.six.aiming && (revolver::pace(&s) - 0.667).abs() < 1e-3);
    // A shot in the middle of it.
    let e = go(&mut s, 0.3, Input::SECOND | Input::ATTACK);
    assert!(count(&e, |e| matches!(e, Event::Line { .. })) >= 1 && s.arms.six.aiming);
    go(&mut s, 0.4, Input::SECOND);
    assert!(s.arms.six.aiming);
    go(&mut s, 0.3, Input::SECOND);
    assert!(!s.arms.six.aiming && s.arms.six.rest > 1.5 && revolver::pace(&s) == 1.0);
    go(&mut s, 0.1, 0);
    go(&mut s, 0.1, Input::SECOND);
    assert!(!s.arms.six.aiming, "it needs a while");
}

#[test]
fn dead_eye_only_slows_time_in_a_slide() {
    let mut s = with(&[part("dead_eye")]);
    go(&mut s, 0.1, Input::SECOND);
    assert!(s.arms.six.aiming && revolver::pace(&s) == 1.0);
    s.player.vel = Vec3::new(14.0, 0.0, 0.0);
    go(&mut s, 0.1, Input::SECOND | Input::SLIDE);
    assert!(s.player.sliding && revolver::pace(&s) == 0.5);
}

#[test]
fn a_sure_shot_finds_whoever_is_closest_to_where_you_look() {
    let mut s = with(&[item("sure_shot")]);
    let (far, near) = (put(&mut s, 12.0, 4.0), put(&mut s, 12.0, -1.5));
    let e = go(&mut s, 0.22, Input::SECOND);
    assert!(hits(&e).is_empty() && s.arms.six.next == Some(near));
    let e = go(&mut s, 0.1, Input::SECOND);
    assert_eq!(hits(&e).iter().map(|h| h.0).collect::<Vec<_>>(), [near]);
    assert!(far != near && s.arms.loaded == 7);
    // No wait afterwards: the next one takes as long as the first.
    go(&mut s, 0.02, 0);
    let e = go(&mut s, 0.28, Input::SECOND);
    assert!(hits(&e).len() == 1 && s.arms.loaded == 6);
    // Letting go early costs nothing.
    go(&mut s, 1.0, 0);
    let e = [go(&mut s, 0.15, Input::SECOND), go(&mut s, 0.3, 0)].concat();
    assert!(hits(&e).is_empty() && s.arms.loaded == 6);
    // What makes the wait shorter makes finding somebody shorter.
    let mut s = with(&[item("sure_shot"), item("spare_spring")]);
    put(&mut s, 12.0, 0.0);
    go(&mut s, 1.5, 0);
    let e = go(&mut s, 0.13, Input::SECOND);
    assert_eq!(hits(&e).len(), 1);
}

#[test]
fn high_noon_picks_more_in_the_air_and_hits_them_all_at_once() {
    let mut s = with(&[part("high_noon")]);
    let all: Vec<u32> = (0..4).map(|i| put(&mut s, 14.0, i as f32 * 2.0 - 3.0)).collect();
    up(&mut s, 1.0);
    s.player.vel.y = 16.0;
    let e = go(&mut s, 0.25 + 0.333 * 2.0 + 0.1, Input::SECOND);
    assert_eq!((count(&e, |e| matches!(e, Event::Marked { .. })), hits(&e).len()), (3, 0));
    let e = go(&mut s, 0.02, 0);
    let mut who: Vec<u32> = hits(&e).iter().map(|h| h.0).collect();
    who.dedup();
    assert!(who.len() == 3 && who.iter().all(|w| all.contains(w)), "{who:?}");
    assert_eq!(s.arms.loaded, 5);
}

#[test]
fn what_the_cylinder_does() {
    let mut s = with(&[part("seventh_chamber")]);
    assert_eq!(s.weapon().unwrap().magazine, 9);
    s.arms.loaded = 1;
    let id = put(&mut s, 8.0, 0.0);
    let chest = at(&s, id, 0.9);
    face(&mut s, chest);
    assert!(hits(&shoot(&mut s))[0].3, "the last one is critical");

    let mut s = with(&[part("lazy_susan")]);
    s.arms.loaded = 2;
    up(&mut s, 30.0);
    go(&mut s, 1.1, 0);
    assert_eq!(s.arms.loaded, 4);

    let mut s = with(&[part("merry_go_round")]);
    assert_eq!(s.weapon().unwrap().magazine, 12);
    s.arms.loaded = 3;
    go(&mut s, 0.02, Input::RELOAD);
    go(&mut s, 2.0, 0);
    assert_eq!((s.arms.loaded, s.arms.reloading), (3, 0.0), "it can't be reloaded");
    let id = put(&mut s, 8.0, 0.0);
    s.enemy_mut(id).unwrap().health = 5.0;
    let chest = at(&s, id, 0.9);
    face(&mut s, chest);
    shoot(&mut s);
    assert_eq!(s.arms.loaded, 4, "one out and two in");
    s.arms.loaded = 0;
    go(&mut s, 1.3, 0);
    assert_eq!(s.arms.loaded, 1, "never stuck without any");
}

#[test]
fn only_the_last_shell_is_the_ninth_chamber_shot() {
    let tap = |s: &mut Sim| {
        s.step(&Input { yaw: s.player.yaw, pitch: s.player.pitch, buttons: Input::ATTACK, ..Default::default() }, &[]);
        revolver::last_shot(s)
    };
    let mut s = with(&[]);
    let eight: Vec<bool> = (0..8).map(|_| { go(&mut s, 0.4, 0); tap(&mut s) }).collect();
    assert!(eight.iter().all(|b| !b) && s.arms.loaded == 0, "{eight:?}");
    let mut s = with(&[part("seventh_chamber")]);
    assert_eq!(s.arms.loaded, 9);
    let nine: Vec<bool> = (0..9).map(|_| { go(&mut s, 0.4, 0); tap(&mut s) }).collect();
    assert_eq!(nine, [false, false, false, false, false, false, false, false, true]);
    let mut s = with(&[part("seventh_chamber")]);
    let mut fan = vec![];
    for _ in 0..150 {
        s.step(&Input { yaw: s.player.yaw, pitch: s.player.pitch, buttons: Input::SECOND, ..Default::default() }, &[]);
        if s.events.iter().any(|e| matches!(e, Event::Line { .. })) {
            fan.push(revolver::last_shot(&s));
        }
    }
    assert_eq!(fan, [false, false, false, false, false, false, false, false, true]);
}

#[test]
fn what_the_barrel_does() {
    let hurt = |parts: &[Thing], ahead: f32| {
        let mut s = with(parts);
        let id = put(&mut s, ahead, 0.0);
        let chest = at(&s, id, 0.9);
        face(&mut s, chest);
        let h = hits(&shoot(&mut s))[0];
        if h.3 { h.1 / 2.0 } else { h.1 }
    };
    assert!(hurt(&[part("long_nose")], 18.0) > hurt(&[], 18.0) * 1.4);

    let mut s = with(&[part("needles_eye")]);
    let row = [put(&mut s, 6.0, 0.0), put(&mut s, 8.0, 0.0), put(&mut s, 10.0, 0.0)];
    let h = hits(&shoot_at(&mut s, row[1]));
    assert_eq!(h.len(), 3, "{h:?}");

    let mut s = with(&[part("trick_shot")]);
    let id = put(&mut s, 6.0, 2.5);
    let floor = s.player.pos + sim::look_dir(s.player.yaw, 0.0) * 7.0;
    face(&mut s, floor);
    let e = shoot(&mut s);
    assert!(count(&e, |e| matches!(e, Event::Ricochet { .. })) == 1 && hits(&e)[0].0 == id);
}
fn shoot_at(s: &mut Sim, id: u32) -> Vec<Event> {
    let chest = at(s, id, 1.0);
    face(s, chest);
    shoot(s)
}

#[test]
fn what_the_hammer_does() {
    let mut s = with(&[part("cold_thumb")]);
    let id = put(&mut s, 8.0, 0.0);
    s.enemy_mut(id).unwrap().health = 500.0;
    let chest = at(&s, id, 0.9);
    face(&mut s, chest);
    let e = go(&mut s, 1.0, Input::ATTACK);
    assert!(hits(&e).is_empty() && e.contains(&Event::Cocked));
    let h = hits(&go(&mut s, 0.05, 0));
    assert!(h[0].1 > 80.0, "{h:?}");

    let mut s = with(&[part("echo")]);
    let id = put(&mut s, 8.0, 0.0);
    s.enemy_mut(id).unwrap().health = 500.0;
    let chest = at(&s, id, 0.9);
    face(&mut s, chest);
    let first = [go(&mut s, 0.02, Input::ATTACK), go(&mut s, 0.4, 0)].concat();
    let again = go(&mut s, 0.3, 0);
    assert!(hits(&first).len() == 1 && hits(&again).len() == 1 && s.arms.loaded == 7);
    assert_eq!(hits(&go(&mut s, 1.0, 0)).len(), 0, "an echo has no echo");
}

/// João: "make sure, on the revolver that you can hold m1, it is stronger than just spamming m1".
#[test]
fn holding_a_shot_beats_clicking_fast() {
    // Damage in five seconds, holding each shot until it is loaded this far, and then letting go for a moment. 0 is clicking.
    let deals = |hold: f32, rate: u32| {
        let mut s = with(&[part("cold_thumb")]);
        for _ in 0..rate {
            s.step(&Input::default(), &[Command::Try { what: Thing::Stat(sim::data::Stat::Rate), rank: 2 }]);
        }
        let id = put(&mut s, 4.0, 0.0);
        let chest = at(&s, id, 0.9);
        face(&mut s, chest);
        // Without any part a click goes off at once, so clicking is measured with a bare revolver.
        if hold == 0.0 {
            s.step(&Input::default(), &[Command::TakeOff("cold_thumb".into())]);
        }
        let mut sum = 0.0;
        for t in 0..HZ * 5 {
            let e = s.enemy_mut(id).unwrap();
            (e.health, e.vel, e.down) = (5000.0, Vec3::ZERO, 0.0);
            // Shells and aim don't count here, so clicking looks better than it is.
            (s.arms.loaded, s.arms.six.bloom) = (8, 0.0);
            face(&mut s, chest);
            let on = if hold == 0.0 { t % 4 < 2 } else { s.arms.six.thumb.unwrap_or(0.0) < hold };
            let e = go(&mut s, 1.01 / HZ as f32, if on { Input::ATTACK } else { 0 });
            sum += hits(&e).iter().map(|h| h.1).sum::<f32>();
        }
        sum
    };
    for rate in [0, 4] {
        let click = deals(0.0, rate);
        // Longer is better, and even a short hold beats clicking.
        for (hold, least) in [(0.35, 1.1), (0.7, 1.2), (1.0, 1.3)] {
            let k = deals(hold, rate) / click;
            println!("rate {rate}, held {hold}: {k:.2} times clicking ({click:.0})");
            assert!(k > least, "rate {rate}, held {hold}: {k:.2} times clicking");
        }
    }
}

#[test]
fn what_the_grip_does() {
    let mut s = with(&[part("twirl")]);
    s.arms.loaded = 1;
    up(&mut s, 2.0);
    let e = go(&mut s, 1.6, Input::RELOAD);
    assert!(s.player.on_ground && s.arms.loaded == 8 && e.contains(&Event::Reloaded), "{}", s.arms.loaded);

    let mut s = with(&[part("hot_foot")]);
    let floor = s.player.pos + sim::look_dir(s.player.yaw, 0.0) * 1.0;
    face(&mut s, floor);
    go(&mut s, 0.02, Input::ATTACK);
    assert!(s.player.vel.y > 5.0);

    let mut s = with(&[part("dead_mans_hand")]);
    s.arms.six.hand = HAND;
    let id = put(&mut s, 8.0, 0.0);
    s.enemy_mut(id).unwrap().health = 900.0;
    let chest = at(&s, id, 0.9);
    face(&mut s, chest);
    shoot(&mut s);
    assert!(s.enemy(id).is_none_or(|e| !e.alive()) && s.arms.six.hand == 0);
    s.arms.six.hand = 3;
    face(&mut s, Vec3::new(0.0, 60.0, -40.0));
    shoot(&mut s);
    assert_eq!(s.arms.six.hand, 0, "a miss starts again");
}

#[test]
fn one_press_is_one_shot_with_the_merry_go_round_too() {
    for on in [vec![], vec![part("merry_go_round")]] {
        let mut s = with(&on);
        let shots = |e: &[Event]| count(e, |e| matches!(e, Event::Line { .. }));
        // Holding it does nothing more.
        assert_eq!(shots(&go(&mut s, 2.0, Input::ATTACK)), 1, "{on:?}");
        go(&mut s, 0.4, 0);
        // Somebody who clicks loses none, also a bit too early.
        let clicks = [0.29, 0.31, 0.29, 0.30, 0.29].iter().flat_map(|t| [go(&mut s, 0.05, Input::ATTACK), go(&mut s, t - 0.05, 0)].concat()).collect::<Vec<_>>();
        assert_eq!(shots(&[clicks, go(&mut s, 0.3, 0)].concat()), 5, "{on:?}");
    }
}
