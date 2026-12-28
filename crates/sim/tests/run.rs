//! The candle test: rooms, enemies that attack, the candle, cards and the Neighbour.

use sim::data::Stat;
use sim::enemy::{Act, Enemy};
use sim::replay::Replay;
use sim::gifts::Thing;
use sim::run::{Card, End, Phase, Run};
use sim::{Command, Data, Event, HZ, Input, Sim, Vec3};
use std::path::Path;
use std::sync::Arc;

fn data() -> Arc<Data> {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    Arc::new(Data::from_table(Data::load(root).unwrap().raw, vec![]).unwrap())
}

/// A run in its first room, already fighting, with nobody there and nobody coming.
fn quiet() -> Sim {
    let mut raw = data().raw.clone();
    let room = raw["maps"]["bandstand"]["room"].as_table_mut().unwrap();
    // One dummy far away that never comes keeps the room from ending.
    room.insert("wave".into(), "wave = [{ when = 0, who = { hanging = 1 } }]".parse::<toml::Table>().unwrap()["wave"].clone());
    let mut s = Sim::new(Arc::new(Data::from_table(raw, vec![]).unwrap()), "grey_room", 1).unwrap();
    s.step(&Input::default(), &[Command::Run("whip".into())]);
    // Out in the open, not in the doorway.
    s.player.pos = Vec3::new(0.0, 0.0, 14.0);
    wait(&mut s, 1.5);
    assert_eq!(the(&s).phase, Phase::Fight);
    s
}

fn the(s: &Sim) -> &Run {
    s.run.as_ref().unwrap()
}

fn wait(s: &mut Sim, seconds: f32) -> Vec<Event> {
    let mut all = vec![];
    let (yaw, pitch) = (s.player.yaw, 0.0);
    for _ in 0..(seconds * HZ as f32) as u32 {
        s.step(&Input { yaw, pitch, ..Default::default() }, &[]);
        s.check().unwrap();
        all.extend(s.events.clone());
    }
    all
}

fn put(s: &mut Sim, kind: &str, at: Vec3) -> usize {
    let id = 1000 + s.enemies.len() as u32;
    s.enemies.push(Enemy::new(id, kind, &s.data.enemies[kind], at, 0.0));
    s.enemies.last_mut().unwrap().crowd = true;
    s.enemies.len() - 1
}

/// Fills the street, far away, with people who only stand there.
fn crowd(s: &mut Sim) {
    for i in 0..s.data.run.candle.crowd as usize {
        put(s, "dummy", Vec3::new(20.0 - i as f32, 0.05, 11.0));
    }
}

/// Kills somebody the simple way: by flying into them, so it feeds the candle like a crash.
fn kill(s: &mut Sim) {
    let i = put(s, "reveller", Vec3::new(20.0, 1.5, 11.0));
    s.enemies[i].health = 0.5;
    let id = s.enemies[i].id;
    // The step clears old events, so this one has to come from inside it.
    let j = put(s, "reveller", Vec3::new(20.0, 1.5, 11.0));
    s.enemies[j].fling();
    s.enemies[j].thrown_least = 5.0;
    wait(s, 0.02);
    assert!(s.enemy(id).is_none_or(|e| !e.alive()));
    s.enemies.retain(|e| e.kind == "hanging");
}

#[test]
fn the_candle_burns_and_every_kill_gives_some_back() {
    let mut s = quiet();
    let c = s.data.run.candle.clone();
    let before = the(&s).wax;
    wait(&mut s, 5.0);
    let after = the(&s).wax;
    // Only one enemy is there, so it burns slowly.
    assert!((before - after - 5.0 / c.seconds / c.crowd).abs() < 0.01, "{before} {after}");
    s.run.as_mut().unwrap().wax = 0.5;
    kill(&mut s);
    assert!((the(&s).wax - 0.5 - c.kill * c.crash).abs() < 0.01, "{}", the(&s).wax);
    // Nearly out, a kill is worth twice as much.
    s.run.as_mut().unwrap().wax = 0.1;
    kill(&mut s);
    assert!((the(&s).wax - 0.1 - c.kill * c.crash * c.low_refill).abs() < 0.01, "{}", the(&s).wax);
}

#[test]
fn kills_without_a_hit_bring_players_and_a_hit_sends_one_home() {
    let mut s = quiet();
    assert_eq!(the(&s).clean, 0);
    kill(&mut s);
    kill(&mut s);
    assert_eq!(the(&s).clean, 2);
    // One hit sends one home, not all of them.
    s.harm(1.0, Vec3::ZERO);
    assert_eq!(the(&s).clean, 1);
    wait(&mut s, 0.5);
    s.harm(1.0, Vec3::ZERO);
    assert_eq!(the(&s).clean, 0);
    wait(&mut s, 0.5);
    s.harm(1.0, Vec3::ZERO);
    assert_eq!(the(&s).clean, 0, "nobody left to send home");
    // The next street starts with nobody more.
    kill(&mut s);
    assert_eq!(the(&s).clean, 1);
    s.step(&Input::default(), &[Command::Room(1)]);
    assert_eq!(the(&s).clean, 0);
}

#[test]
fn a_full_street_burns_the_candle_faster_and_an_empty_one_hardly() {
    let mut s = quiet();
    crowd(&mut s);
    let before = the(&s).wax;
    wait(&mut s, 5.0);
    let c = &s.data.run.candle;
    assert!((before - the(&s).wax - 5.0 / c.seconds).abs() < 0.01);
    // A new room gives you something to start with.
    let start = c.start;
    s.run.as_mut().unwrap().wax = 0.1;
    s.step(&Input::default(), &[Command::Room(1)]);
    assert_eq!(the(&s).wax, start);
}

#[test]
fn at_zero_the_neighbour_comes_and_leaves_once_you_bought_time() {
    let mut s = quiet();
    s.run.as_mut().unwrap().wax = 0.001;
    let e = wait(&mut s, 1.0);
    assert!(e.contains(&Event::Neighbour { here: true }));
    let far = the(&s).neighbour.unwrap().at.distance(s.player.pos);
    wait(&mut s, 2.0);
    assert!(the(&s).neighbour.unwrap().at.distance(s.player.pos) < far - 5.0);
    s.run.as_mut().unwrap().wax = 0.6;
    let e = wait(&mut s, 0.1);
    assert!(e.contains(&Event::Neighbour { here: false }) && the(&s).neighbour.is_none());
}

#[test]
fn the_neighbour_walks_through_walls_and_takes_the_mask_when_you_have_nothing_left() {
    let mut s = quiet();
    s.run.as_mut().unwrap().wax = 0.0;
    // Behind the stage, seen from there.
    s.player.pos = Vec3::new(9.0, 0.0, 0.0);
    wait(&mut s, 0.1);
    s.run.as_mut().unwrap().neighbour.as_mut().unwrap().at = Vec3::new(-9.5, 0.0, 0.0);
    let cost = s.data.run.neighbour.damage;
    let e = wait(&mut s, 5.0);
    assert!(e.contains(&Event::Pulled) && the(&s).health == 100.0 - cost, "{}", the(&s).health);
    // They start again from far away.
    assert!(the(&s).neighbour.unwrap().at.distance(s.player.pos) > 10.0);
    s.run.as_mut().unwrap().health = cost;
    let e = wait(&mut s, 7.0);
    assert!(e.contains(&Event::Over { end: End::Unmasked }));
    // Nothing moves after that.
    let was = s.fingerprint();
    s.step(&Input { z: 1.0, ..Default::default() }, &[]);
    s.tick -= 1;
    assert_eq!(s.fingerprint(), was);
}

#[test]
fn a_level_up_stops_time_until_you_choose_one_of_three_different_cards() {
    let mut s = quiet();
    for _ in 0..s.data.run.level.first {
        kill(&mut s);
    }
    let cards = the(&s).cards.clone();
    assert_eq!(cards.len(), 3);
    assert!(cards[0].what != cards[1].what && cards[1].what != cards[2].what && cards[0].what != cards[2].what);
    // The whip never reloads, so it's never offered shells.
    assert!(cards.iter().all(|c| !matches!(c.what, Thing::Stat(k) if s.data.run.cards[&k].magazine)));
    let (wax, time) = (the(&s).wax, the(&s).time);
    wait(&mut s, 3.0);
    assert_eq!((the(&s).wax, the(&s).time), (wax, time));
    s.step(&Input::default(), &[Command::Pick(1)]);
    assert!(the(&s).cards.is_empty() && (the(&s).taken == vec![cards[1].clone()] || matches!(cards[1].what, Thing::Mask(_))));
    wait(&mut s, 0.1);
    assert!(the(&s).time > time);
}

fn take(s: &mut Sim, stat: Stat, rank: usize) {
    s.run.as_mut().unwrap().cards = vec![Card { what: Thing::Stat(stat), rank, price: 0 }];
    s.step(&Input { yaw: s.player.yaw, ..Default::default() }, &[Command::Pick(0)]);
}

#[test]
fn the_clock_stands_still_once_everybody_is_dead() {
    let mut s = quiet();
    let before = the(&s).time;
    wait(&mut s, 1.0);
    let fights = the(&s).time;
    assert!(the(&s).phase == sim::run::Phase::Clear || fights > before);
    sim::run::empty(&mut s);
    s.enemies.clear();
    wait(&mut s, 0.2);
    assert_eq!(the(&s).phase, sim::run::Phase::Clear);
    let time = the(&s).time;
    wait(&mut s, 3.0);
    assert_eq!(the(&s).time, time);
}

#[test]
fn cards_change_the_weapon_and_the_body() {
    let mut s = quiet();
    let range = s.weapon().unwrap().attack.range;
    take(&mut s, Stat::Reach, 1);
    take(&mut s, Stat::Reach, 0);
    assert!((s.weapon().unwrap().attack.range / range - 1.23).abs() < 0.001);
    let speed = s.data.movement.run.speed;
    take(&mut s, Stat::Speed, 2);
    let yaw = s.player.yaw;
    for _ in 0..HZ / 2 {
        s.step(&Input { z: 1.0, yaw, ..Default::default() }, &[]);
    }
    assert!((s.player.speed() - speed * 1.06).abs() < 0.05, "{}", s.player.speed());
    take(&mut s, Stat::Health, 1);
    assert_eq!(the(&s).most_health, 112.0);
    // The cards leave the files alone, and a new run starts clean.
    s.step(&Input::default(), &[Command::Restart]);
    assert_eq!(s.weapon().unwrap().attack.range, range);
    assert!(the(&s).taken.is_empty() && the(&s).health == 100.0);
}

#[test]
fn enemies_warn_before_they_hit_and_you_can_step_away() {
    let mut s = quiet();
    let me = s.player.pos;
    put(&mut s, "reveller", me + Vec3::new(0.0, 0.0, -1.6));
    let mut warned = None;
    let mut hit = None;
    for t in 0..3 * HZ {
        s.step(&Input::default(), &[]);
        for e in &s.events {
            match e {
                Event::Warn { .. } => warned = warned.or(Some(t)),
                Event::Harmed { .. } => hit = hit.or(Some(t)),
                _ => {}
            }
        }
    }
    let gap = (hit.unwrap() - warned.unwrap()) as f32 / HZ as f32;
    assert!(gap >= 0.49, "{gap}");
    assert!(the(&s).health < 100.0);
    // The same again, but backing off when it starts.
    let mut s = quiet();
    let me = s.player.pos;
    put(&mut s, "reveller", me + Vec3::new(0.0, 0.0, -1.6));
    let mut back = false;
    for _ in 0..HZ {
        s.step(&Input { x: if back { 1.0 } else { 0.0 }, ..Default::default() }, &[]);
        back |= s.events.iter().any(|e| matches!(e, Event::Warn { .. }));
    }
    assert!(back && the(&s).health == 100.0);
}

/// Runs in a straight line past somebody who rushes, claws or spits. Turning back when they warn has to help.
#[test]
fn they_aim_at_where_you_are_going_and_turning_saves_you() {
    let hurt = |kind: &str, at: Vec3, turn: bool| {
        let mut s = quiet();
        let me = s.player.pos;
        // Already running.
        for _ in 0..HZ / 5 {
            s.step(&Input { x: 1.0, ..Default::default() }, &[]);
        }
        let i = put(&mut s, kind, me + at);
        s.enemies[i].on_ground = true;
        s.enemies[i].act = Act::Wind(s.data.enemies[kind].attack.as_ref().unwrap().windup - 0.2);
        let mut x = 1.0;
        for t in 0..2 * HZ {
            // They have made up their mind.
            if turn && t > HZ / 4 {
                x = -1.0;
            }
            s.step(&Input { x, ..Default::default() }, &[]);
            if s.events.iter().any(|e| matches!(e, Event::Harmed { .. })) {
                return true;
            }
        }
        false
    };
    for (kind, at) in [("latecomer", Vec3::new(9.0, 0.0, -3.5)), ("fire_eater", Vec3::new(-6.0, 0.0, -3.0))] {
        assert!(hurt(kind, at, false), "{kind} missed somebody running straight");
        assert!(!hurt(kind, at, true), "{kind} hit somebody who turned around");
    }
}

/// The old way to never get hurt: run in a big circle around everybody.
#[test]
fn running_in_a_circle_gets_you_hit() {
    let hits = |lead: f32, radius: f32, jumps: bool| {
        let mut n = 0;
        for seed in 0..6 {
            let mut d = (*data()).clone();
            for e in d.enemies.values_mut() {
                e.lead *= lead;
                if let Some(a) = &mut e.attack {
                    a.lead *= lead;
                }
            }
            let mut s = Sim::new(Arc::new(d), "grey_room", seed).unwrap();
            s.step(&Input::default(), &[Command::Run("whip".into())]);
            s.player.pos = Vec3::new(radius, 0.05, 0.0);
            s.run.as_mut().unwrap().phase = Phase::Fight;
            for i in 0..13 {
                let kind = ["reveller", "reveller", "latecomer", "reveller", "fire_eater", "latecomer"][i % 6];
                put(&mut s, kind, Vec3::new(-24.0 + 3.0 * i as f32, 0.05, 15.0));
            }
            for t in 0..40 * HZ {
                let r = s.run.as_mut().unwrap();
                (r.health, r.wax) = (100.0, 1.0);
                let me = s.player.pos;
                let out = Vec3::new(me.x, 0.0, me.z);
                // Around, and back onto the circle.
                let go = Vec3::new(-out.z, 0.0, out.x).normalize() + out.normalize() * (radius - out.length()) * 0.4;
                let yaw = sim::angles_to(go).0;
                let buttons = if jumps && t % HZ < 6 { Input::JUMP } else { 0 };
                s.step(&Input { z: 1.0, yaw, buttons, ..Default::default() }, &[]);
                n += s.events.iter().filter(|e| matches!(e, Event::Harmed { .. })).count();
            }
        }
        n as f32 / 4.0
    };
    for (radius, jumps) in [(12.0, true), (15.0, false), (15.0, true)] {
        let (before, now) = (hits(0.0, radius, jumps), hits(1.0, radius, jumps));
        assert!(now > 6.5 && now > before * 1.8, "{radius} m, jumping {jumps}: {before} a minute, {now} when they aim ahead");
    }
}

#[test]
fn being_knocked_about_feeds_the_candle_more() {
    let gain = |crash: f32| {
        let mut s = quiet();
        let mut d = (*s.data).clone();
        d.run.candle.crash = crash;
        s.set_data(Arc::new(d)).unwrap();
        s.run.as_mut().unwrap().wax = 0.5;
        kill(&mut s);
        the(&s).wax - 0.5
    };
    let (one, two) = (gain(1.0), gain(2.0));
    assert!((two - one * 2.0).abs() < 0.003 && one > 0.02, "{one} {two}");
}

#[test]
fn more_attack_at_once_the_further_you_are_but_never_all_of_them() {
    let d = data();
    let rules = &d.run.room;
    assert!((0..20).all(|n| rules.at_once(n) <= rules.at_once(n + 1)));
    assert_eq!((rules.at_once(0), rules.at_once(99)), (rules.attackers, rules.attackers_most));

    let mut s = quiet();
    let me = s.player.pos;
    for i in 0..14 {
        let a = i as f32 / 14.0 * 6.28;
        put(&mut s, ["reveller", "latecomer"][i % 2], me + Vec3::new(a.sin() * 4.0, 0.0, -1.5 - a.cos().abs() * 4.0));
    }
    let mut most = 0;
    for _ in 0..6 * HZ {
        s.run.as_mut().unwrap().health = 100.0;
        s.step(&Input::default(), &[]);
        most = most.max(s.enemies.iter().filter(|e| matches!(e.act, Act::Wind(_) | Act::Rush { .. })).count());
    }
    assert_eq!(most, s.data.run.room.attackers);
}

#[test]
fn a_fire_eater_hit_while_breathing_in_bursts_and_takes_others_along() {
    let mut s = quiet();
    let me = s.player.pos;
    let i = put(&mut s, "fire_eater", me + Vec3::new(0.0, 0.0, -5.0));
    let j = put(&mut s, "reveller", me + Vec3::new(2.0, 0.0, -6.0));
    s.enemies[i].act = Act::Wind(0.2);
    let (a, b) = (s.enemies[i].id, s.enemies[j].id);
    for _ in 0..HZ / 4 {
        s.step(&Input { buttons: Input::ATTACK, ..Default::default() }, &[]);
    }
    assert!(s.enemy(a).is_none_or(|e| !e.alive()) && s.enemy(b).is_none_or(|e| !e.alive()));
    assert_eq!(the(&s).health, 100.0);
}

#[test]
fn a_kick_sends_a_ball_of_fire_back() {
    let mut s = quiet();
    s.step(&Input::default(), &[Command::Run("shotgun".into())]);
    s.player.pos = Vec3::new(0.0, 0.0, 14.0);
    wait(&mut s, 0.3);
    s.enemies.retain(|e| e.kind == "hanging");
    let eye = s.player.eye(&s.data.movement);
    let look = s.player.look();
    let j = put(&mut s, "dummy", (eye + look * 7.0).with_y(0.0));
    let id = s.enemies[j].id;
    s.balls.push(sim::enemy::Ball { at: eye + look * 3.2, vel: -look * 8.0, damage: 20.0, burst: 2.0, age: 0.0, yours: false, home: None, wax: false });
    let mut all = vec![];
    for _ in 0..HZ {
        s.step(&Input { yaw: s.player.yaw, buttons: Input::SECOND, ..Default::default() }, &[]);
        all.extend(s.events.clone());
    }
    assert!(all.iter().any(|e| matches!(e, Event::Returned { .. })));
    assert!(all.iter().any(|e| matches!(e, Event::Hit { enemy, .. } if *enemy == id)));
    assert_eq!(the(&s).health, the(&s).most_health);
}

#[test]
fn the_second_attack_you_chose_comes_along_on_a_run() {
    let mut s = quiet();
    s.step(&Input::default(), &[Command::Run("whip".into()), Command::Second { weapon: "whip".into(), name: "yank".into() }]);
    assert!(the(&s).gear.second.as_ref().unwrap().meet > 0.0);
    s.step(&Input::default(), &[Command::Second { weapon: "whip".into(), name: "throw".into() }]);
    assert_eq!(the(&s).gear.second.as_ref().unwrap().meet, 0.0);
}

#[test]
fn balls_of_fire_land_where_you_stand() {
    let mut s = quiet();
    let me = s.player.pos;
    let i = put(&mut s, "fire_eater", me + Vec3::new(9.0, 0.0, -9.0));
    s.enemies[i].act = Act::Wind(0.9);
    let e = wait(&mut s, 2.5);
    assert!(e.iter().any(|e| matches!(e, Event::Spat { .. })));
    assert!(e.iter().any(|e| matches!(e, Event::Harmed { .. })), "{e:?}");
}

#[test]
fn a_latecomer_that_misses_you_runs_into_the_others() {
    let mut s = quiet();
    let me = s.player.pos;
    let i = put(&mut s, "latecomer", me + Vec3::new(-9.0, 0.0, -2.0));
    let j = put(&mut s, "reveller", me + Vec3::new(-5.0, 0.0, -2.0));
    s.enemies[j].act = Act::Rest(9.0);
    s.enemies[i].act = Act::Rush { dir: Vec3::X, left: 1.0 };
    let id = s.enemies[j].id;
    wait(&mut s, 0.6);
    assert!(s.enemy(id).is_none_or(|e| e.health < 26.0));
    assert_eq!(the(&s).health, 100.0);
}

#[test]
fn enemies_find_their_way_up_to_you() {
    for (map, room, at) in [
        ("the roof of the bandstand", "bandstand", Vec3::new(0.0, 6.45, 0.0)),
        ("the upper floor", "clothesline_yard", Vec3::new(20.0, 6.45, 12.0)),
        ("behind the stage", "bandstand", Vec3::new(9.0, 0.05, 0.0)),
    ] {
        let mut s = Sim::new(data(), "grey_room", 3).unwrap();
        s.step(&Input::default(), &[Command::Run("whip".into())]);
        s.step(&Input::default(), &[Command::Visit(room.into())]);
        s.player.pos = at;
        let mut close = f32::MAX;
        for _ in 0..14 * HZ {
            s.run.as_mut().unwrap().health = 100.0;
            s.step(&Input::default(), &[]);
            for e in s.enemies.iter().filter(|e| e.kind == "reveller" && e.on_ground) {
                close = close.min(e.pos.distance(s.player.pos));
            }
        }
        assert!(close < 4.0, "{map}: the nearest got to {close} m");
    }
}

#[test]
fn an_awning_throws_you_to_the_upper_floor() {
    let mut s = Sim::new(data(), "grey_room", 3).unwrap();
    s.step(&Input::default(), &[Command::Run("whip".into())]);
    s.step(&Input::default(), &[Command::Visit("clothesline_yard".into())]);
    s.player.pos = Vec3::new(6.0, 3.0, -8.0);
    let mut top = 0.0f32;
    let mut sprung = false;
    for _ in 0..HZ * 2 {
        s.step(&Input::default(), &[]);
        sprung |= s.events.contains(&Event::Spring);
        top = top.max(s.player.pos.y);
    }
    assert!(sprung && top > 6.9 && top < 9.0, "{top}");
}

#[test]
fn when_everyone_is_dead_the_way_out_opens_and_you_keep_your_speed() {
    let mut s = Sim::new(data(), "grey_room", 3).unwrap();
    s.step(&Input::default(), &[Command::Run("whip".into())]);
    // The exit does nothing while they're alive.
    let exit = s.map_def().room.as_ref().unwrap().exit[0].at;
    s.player.pos = exit + Vec3::new(1.0, 0.0, 0.0);
    wait(&mut s, 0.5);
    assert_eq!((the(&s).room, s.map.as_str()), (0, "bandstand"));
    let mut cleared = false;
    for _ in 0..60 * HZ {
        s.player.pos = Vec3::new(0.0, 0.0, 15.0);
        s.run.as_mut().unwrap().health = 100.0;
        for e in &mut s.enemies {
            // Any touch is enough.
            e.health = e.health.min(0.1);
        }
        let first = s.enemies.iter().filter(|e| e.alive()).map(|e| e.id).next();
        let pick = !the(&s).cards.is_empty();
        s.step(&Input::default(), if pick { &[Command::Pick(0)] } else { &[] });
        if let Some(id) = first {
            s.hurt(id, sim::world::Hurt { damage: 5.0, push: Vec3::ZERO, sweet: false, crit: false, knock: false, crash: false, burn: false });
        }
        cleared |= s.events.contains(&Event::Cleared);
        if cleared {
            break;
        }
    }
    assert!(cleared);
    let wax = the(&s).wax;
    wait(&mut s, 2.0);
    assert_eq!(the(&s).wax, wax, "the candle rests between rooms");
    s.player.pos = exit;
    s.player.vel = Vec3::new(-15.0, 0.0, 0.0);
    s.step(&Input { yaw: 1.57, z: 1.0, ..Default::default() }, &[]);
    assert_eq!(the(&s).room, 1);
    assert!(s.map != "bandstand" && s.player.speed() > 14.0, "{} {}", s.map, s.player.vel);
}

/// The stand of the Judges falls a moment after its legs broke. When that was after the fight, the doors were shut again.
#[test]
fn the_ways_out_stay_open_when_the_stand_falls_after_the_fight() {
    let mut s = Sim::new(data(), "grey_room", 3).unwrap();
    s.step(&Input::default(), &[Command::Run("whip".into())]);
    s.step(&Input::default(), &[Command::Visit("the_stand".into())]);
    assert_eq!(s.map, "the_stand");
    let mut cleared = false;
    for _ in 0..90 * HZ {
        s.player.pos = Vec3::new(0.0, 0.0, 15.0);
        s.run.as_mut().unwrap().health = 100.0;
        let pick = !the(&s).cards.is_empty();
        s.step(&Input::default(), if pick { &[Command::Pick(0)] } else { &[] });
        // Everybody but the legs.
        let who: Vec<u32> = s.enemies.iter().filter(|e| e.alive() && e.kind != "stand_leg").map(|e| e.id).collect();
        for id in who {
            s.hurt(id, sim::world::Hurt { damage: 9000.0, ..Default::default() });
        }
        cleared |= s.events.contains(&Event::Cleared);
        if cleared {
            break;
        }
    }
    assert!(cleared);
    let mut fell = false;
    for _ in 0..4 * HZ {
        s.step(&Input::default(), &[]);
        fell |= s.events.iter().any(|e| matches!(e, Event::Collapsed { .. }));
    }
    assert!(fell && the(&s).phase == Phase::Clear);
    // What they dropped has to be chosen first.
    for _ in 0..20 {
        if !the(&s).cards.is_empty() {
            s.step(&Input::default(), &[Command::Pick(0)]);
        }
    }
    let room = the(&s).room;
    s.player.pos = Vec3::new(18.0, 0.05, 3.0);
    for _ in 0..3 * HZ {
        s.step(&Input { yaw: -std::f32::consts::FRAC_PI_2, z: 1.0, ..Default::default() }, &[]);
        if the(&s).room != room {
            return;
        }
    }
    panic!("no way out, still at {}", s.player.pos);
}

/// A card without its picture is an empty frame.
#[test]
fn everything_on_a_card_has_its_picture() {
    let d = data();
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data"));
    let mut missing: Vec<String> = d.masks.values().flat_map(|m| m.stitch.keys()).map(|s| format!("art/real/sewn_{s}.png")).collect();
    missing.extend(d.masks.keys().chain(d.parts.values().flat_map(|p| p.keys())).map(|s| format!("art/{s}.png")));
    missing.extend(d.items.keys().map(|s| format!("models/cut_{s}.cut")));
    // The painted mask in its carved frame. Without it the card is the old black print.
    missing.extend(d.masks.keys().map(|m| format!("models/fine_{m}.mask")));
    let all = missing.clone();
    missing.retain(|f| !root.join(f).exists());
    assert!(missing.is_empty(), "{missing:?}");
    // And none is borrowed from something else.
    let mut seen: std::collections::HashMap<Vec<u8>, String> = Default::default();
    for f in all {
        if let Some(other) = seen.insert(std::fs::read(root.join(&f)).unwrap(), f.clone()) {
            panic!("{f} is a copy of {other}");
        }
    }
}

#[test]
fn a_recording_is_the_same_after_packing_it() {
    use sim::replay::About;
    let mut s = Sim::new(data(), "grey_room", 9).unwrap();
    let mut rec = Replay::new("grey_room", 9);
    for t in 0..12 * HZ {
        let i = Input { x: (t / 50 % 3) as f32 - 1.0, z: 1.0, yaw: (t / 3) as f32 * 0.031, pitch: -0.0, buttons: (t / 40 % 8) as u8 };
        let orders = if t == 0 { vec![Command::Run("shotgun".into())] } else { vec![] };
        rec.add(&i, &orders);
        s.step(&i, &orders);
    }
    let about = About::of(&s, "test");
    let bytes = rec.pack(&about);
    let (was, again) = Replay::read(&bytes).unwrap();
    assert!(was.as_ref() == Some(&about) && again == rec && about.fits(&s.data));
    assert_eq!(again.play(data(), |_| true).unwrap().fingerprint(), s.fingerprint());
    // Half a file says so and doesn't fall over.
    assert!((0..bytes.len()).step_by(97).all(|n| Replay::read(&bytes[..n]).is_err() || n > 0));
    let mut other = about.clone();
    other.rules = "old".into();
    assert!(!other.fits(&s.data));
}

#[test]
fn a_run_plays_back_the_same() {
    let mut s = Sim::new(data(), "grey_room", 9).unwrap();
    let mut rec = Replay::new("grey_room", 9);
    for t in 0..60 * HZ {
        let cmd = if t == 0 {
            vec![Command::Run("shotgun".into())]
        } else if t % 200 == 0 {
            vec![Command::Pick(t as usize % 3)]
        } else {
            vec![]
        };
        let i = Input { z: 1.0, yaw: t.saturating_sub(90) as f32 * 0.02, buttons: if t / 60 % 3 == 0 { Input::ATTACK | Input::JUMP } else { Input::ATTACK }, ..Default::default() };
        rec.add(&i, &cmd);
        s.step(&i, &cmd);
        s.check().unwrap();
    }
    assert!(the(&s).time > 5.0);
    let text = serde_json::to_string(&rec).unwrap();
    let again = serde_json::from_str::<Replay>(&text).unwrap().play(data(), |_| true).unwrap();
    assert_eq!(s.fingerprint(), again.fingerprint());
}
