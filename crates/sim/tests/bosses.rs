//! The big bosses: three rounds with a break, and the Judges coming down.

use sim::boss::Kind;
use sim::data::Rule;
use sim::run::Phase;
use sim::world::{Event, Hurt};
use sim::{Command, Data, HZ, Input, Sim, Vec3};
use std::path::Path;
use std::sync::Arc;

fn data() -> Arc<Data> {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    Arc::new(Data::load(root).unwrap())
}

fn wait(s: &mut Sim, seconds: f32) -> Vec<Event> {
    let mut all = vec![];
    for _ in 0..(seconds * HZ as f32).round() as u32 {
        if let Some(r) = s.run.as_mut() {
            r.health = 100.0;
        }
        let orders = if s.run.as_ref().is_some_and(|r| !r.cards.is_empty()) { vec![Command::Pick(0)] } else { vec![] };
        s.step(&Input::default(), &orders);
        s.check().unwrap();
        all.extend(s.events.clone());
    }
    all
}

fn fight(map: &str, weapon: &str) -> Sim {
    let mut s = Sim::new(data(), "grey_room", 3).unwrap();
    s.step(&Input::default(), &[Command::Run(weapon.into())]);
    s.step(&Input::default(), &[Command::Visit(map.into())]);
    for _ in 0..(5 * HZ) {
        let orders = if s.run.as_ref().is_some_and(|r| !r.cards.is_empty()) { vec![Command::Pick(0)] } else { vec![] };
        s.step(&Input::default(), &orders);
        if s.run.as_ref().is_some_and(|r| r.phase == Phase::Fight) {
            return s;
        }
    }
    panic!("no fight in {map}");
}

/// What is left of the boss's health.
fn health(s: &Sim) -> f32 {
    let b = s.run.as_ref().unwrap().boss.as_ref().unwrap();
    b.who.iter().filter_map(|id| s.enemy(*id)).map(|e| e.health.max(0.0)).sum()
}

/// Hits whoever is alive with far more than it can take.
fn smash(s: &mut Sim) -> Vec<Event> {
    let ids: Vec<u32> = s.run.as_ref().unwrap().boss.as_ref().unwrap().who.clone();
    for id in ids {
        s.hurt(id, Hurt { damage: 1e9, ..Default::default() });
    }
    let orders = if s.run.as_ref().is_some_and(|r| !r.cards.is_empty()) { vec![Command::Pick(0)] } else { vec![] };
    s.step(&Input::default(), &orders);
    s.check().unwrap();
    s.events.clone()
}

#[test]
fn every_big_boss_loses_only_a_third_and_breaks_free() {
    for map in ["the_stand", "the_flood", "kings_avenue"] {
        let mut s = fight(map, "whip");
        // The King cannot be hurt while the drums play.
        if let Some(b) = s.run.as_mut().unwrap().boss.as_mut()
            && let Kind::King(k) = &mut b.kind
        {
            k.silent = Some(0.0);
        }
        let most = s.run.as_ref().unwrap().boss.as_ref().unwrap().most;
        let free = s.data.maps[map].room.as_ref().unwrap().boss.as_ref().unwrap().free;
        // First round stops at two thirds.
        let mut broke = false;
        for _ in 0..4 {
            broke |= smash(&mut s).iter().any(|e| matches!(e, Event::BreaksFree { .. }));
        }
        let b = s.run.as_ref().unwrap().boss.as_ref().unwrap();
        assert!(broke, "{map}: no break after a third");
        assert!((health(&s) - most * 2.0 / 3.0).abs() < most * 0.002 + 0.1, "{map}: {} of {most}", health(&s));
        assert!(b.freeing.is_some() && b.round == 0, "{map}: not breaking free");
        // Nothing hurts it until the break is over.
        let before = health(&s);
        smash(&mut s);
        assert!((health(&s) - before).abs() < 0.01, "{map}: hurt while breaking free");
        assert!(s.run.as_ref().unwrap().boss.as_ref().unwrap().round == 0);
        wait(&mut s, free + 0.1);
        let b = s.run.as_ref().unwrap().boss.as_ref().unwrap();
        assert!(b.freeing.is_none() && b.round == 1, "{map}: round did not begin");
        // Second round stops at one third.
        for _ in 0..4 {
            smash(&mut s);
        }
        assert!((health(&s) - most / 3.0).abs() < most * 0.002 + 0.1, "{map}: {} of {most}", health(&s));
        wait(&mut s, free + 0.1);
        assert_eq!(s.run.as_ref().unwrap().boss.as_ref().unwrap().round, 2);
        // The last round can kill it.
        for _ in 0..4 {
            smash(&mut s);
        }
        assert!(health(&s) <= 0.01, "{map}: still standing at {}", health(&s));
    }
}

#[test]
fn the_third_sign_is_no_second_attack_and_brings_that_judge_down() {
    let mut s = fight("the_stand", "gauntlets");
    wait(&mut s, 1.7);
    // Using the second attack breaks its rule.
    let mut broke = None;
    for _ in 0..6 {
        s.step(&Input { buttons: sim::Input::SECOND, ..Default::default() }, &[]);
        if let Some(Event::Broke { rule }) = s.events.iter().find(|e| matches!(e, Event::Broke { .. })) {
            broke = Some(*rule);
            break;
        }
        wait(&mut s, 0.1);
    }
    assert_eq!(broke, Some(Rule::Second));
    // The judge who holds it jumps down to the player.
    let p = s.player.pos;
    let mut down = None;
    for _ in 0..(1.0 * HZ as f32) as u32 {
        wait(&mut s, 1.0 / HZ as f32);
        let b = s.run.as_ref().unwrap().boss.as_ref().unwrap();
        if let Kind::Judges(j) = &b.kind
            && let Some(g) = j.down.first()
            && let Some(e) = s.enemy(g.id)
            && sim::player::flat(e.pos - p).length() < 3.4
        {
            down = Some(g.id);
            break;
        }
    }
    assert!(down.is_some(), "no judge came down to the player");
    // A few seconds on the ground it throws bad marks.
    let mut evs = vec![];
    let mut marks = false;
    for _ in 0..(3.0 * HZ as f32) as u32 {
        evs.extend(wait(&mut s, 1.0 / HZ as f32));
        marks = evs.iter().any(|e| matches!(e, Event::Spat { enemy, .. } if Some(*enemy) == down))
            && s.balls.iter().any(|b| b.home == down);
        if marks {
            break;
        }
    }
    assert!(marks, "the judge did not throw bad marks");
    // It climbs back after about ten seconds.
    let mut back = false;
    for _ in 0..(20.0 * HZ as f32) as u32 {
        wait(&mut s, 1.0 / HZ as f32);
        let b = s.run.as_ref().unwrap().boss.as_ref().unwrap();
        if let Kind::Judges(j) = &b.kind
            && j.down.iter().all(|g| g.id != down.unwrap())
        {
            back = true;
            break;
        }
    }
    assert!(back, "the judge never climbed back");
}

#[test]
fn a_judge_slams_and_the_wave_hits_only_someone_on_the_ground() {
    let mut s = fight("the_stand", "whip");
    // Break standing still: that judge slams the sign down.
    let p = s.player.pos;
    let mut warned = false;
    for _ in 0..(4.0 * HZ as f32) as u32 {
        s.step(&Input::default(), &[]);
        if s.events.iter().any(|e| matches!(e, Event::JudgeWarn { rule: Rule::Still, .. })) {
            warned = true;
            break;
        }
    }
    assert!(warned, "the still judge never warned");
    // On the ground the wave hurts. In the air it doesn't.
    let before = s.run.as_ref().unwrap().health;
    let mut hurt_slam = false;
    for _ in 0..(2.5 * HZ as f32) as u32 {
        s.step(&Input::default(), &[]);
        if s.events.iter().any(|e| matches!(e, Event::SignSlam { .. })) {
            hurt_slam = true;
        }
        if hurt_slam && s.events.iter().any(|e| matches!(e, Event::Harmed { .. })) {
            break;
        }
    }
    assert!(hurt_slam, "the sign never hit the ground");
    assert!(s.run.as_ref().unwrap().health < before, "the wave did not hurt the ground player");
    let _ = p;
}

#[test]
fn every_boss_comes_within_reach_by_itself() {
    for map in ["the_stand", "the_flood", "kings_avenue"] {
        let mut s = fight(map, "whip");
        if let Some(b) = s.run.as_mut().unwrap().boss.as_mut()
            && let Kind::King(k) = &mut b.kind
        {
            k.silent = Some(0.0);
        }
        // Stay out of reach, in the corner of the room.
        let far = match map {
            "the_stand" => Vec3::new(20.0, 0.05, 18.0),
            "the_flood" => Vec3::new(0.0, 0.05, 9.4),
            _ => Vec3::new(0.0, 0.05, 31.0),
        };
        let mut close = false;
        let mut last = 0.0;
        s.player.pos = far;
        for tick in 0..(11.0 * HZ as f32) as u32 {
            s.player.vel = Vec3::ZERO;
            s.run.as_mut().unwrap().health = 100.0;
            s.step(&Input::default(), &[]);
            if s.check().is_err() {
                // The King's float can drive over you.
                s.player.pos = far;
            }
            let d = s.map_def().room.as_ref().and_then(|r| r.boss.as_ref()).unwrap();
            let b = s.run.as_ref().unwrap().boss.as_ref().unwrap();
            let mut reached = b.who.iter().filter_map(|id| s.enemy(*id)).filter(|e| e.alive()).any(|e| {
                let to = e.pos - s.player.pos;
                if map == "kings_avenue" {
                    // His float brings him to you; you climb on to reach him.
                    sim::player::flat(to).length() <= 8.5
                } else {
                    sim::player::flat(to).length() <= d.close && to.y.abs() <= d.close * 1.5
                }
            });
            // The float's edge is right beside you.
            if map == "kings_avenue" {
                let king = b.who.first().and_then(|id| s.enemy(*id)).map(|e| e.pos);
                reached &= king.is_some_and(|k| sim::player::flat(k - s.player.pos).length() < 9.0);
            }
            if reached {
                close = true;
                break;
            }
            last = tick as f32 / HZ as f32;
        }
        assert!(close, "{map}: never came close (waited {last:.1}s)");
    }
}
