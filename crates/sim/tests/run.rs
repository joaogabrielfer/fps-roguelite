//! The candle test: rooms, enemies that attack, the candle, cards and the Neighbour.

use sim::data::Stat;
use sim::enemy::{Act, Enemy};
use sim::replay::Replay;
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

/// Kills somebody the simple way.
fn kill(s: &mut Sim) {
    let i = put(s, "reveller", Vec3::new(20.0, 1.5, 11.0));
    s.enemies[i].health = 0.5;
    let id = s.enemies[i].id;
    // The step clears old events, so this one has to come from inside it.
    s.enemies[i].thrown = 0.0;
    let j = put(s, "reveller", Vec3::new(20.0, 1.5, 11.0));
    s.enemies[j].thrown = 5.0;
    s.enemies[j].thrown_hits.clear();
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
    assert!((the(&s).wax - 0.5 - s.data.run.candle.kill).abs() < 0.01, "{}", the(&s).wax);
    // Nearly out, a kill is worth twice as much.
    s.run.as_mut().unwrap().wax = 0.1;
    kill(&mut s);
    assert!((the(&s).wax - 0.1 - s.data.run.candle.kill * 2.0).abs() < 0.01, "{}", the(&s).wax);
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
    assert!(cards[0].stat != cards[1].stat && cards[1].stat != cards[2].stat && cards[0].stat != cards[2].stat);
    // The whip never reloads, so it's never offered shells.
    assert!(cards.iter().all(|c| !s.data.run.cards[&c.stat].magazine));
    let (wax, time) = (the(&s).wax, the(&s).time);
    wait(&mut s, 3.0);
    assert_eq!((the(&s).wax, the(&s).time), (wax, time));
    s.step(&Input::default(), &[Command::Pick(1)]);
    assert!(the(&s).cards.is_empty() && the(&s).taken == vec![cards[1]]);
    wait(&mut s, 0.1);
    assert!(the(&s).time > time);
}

fn take(s: &mut Sim, stat: Stat, rank: usize) {
    s.run.as_mut().unwrap().cards = vec![Card { stat, rank }];
    s.step(&Input { yaw: s.player.yaw, ..Default::default() }, &[Command::Pick(0)]);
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

#[test]
fn at_most_three_attack_at_once() {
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
        ("the roof of the bandstand", 0, Vec3::new(0.0, 6.45, 0.0)),
        ("the upper floor", 1, Vec3::new(20.0, 6.45, 12.0)),
        ("behind the stage", 0, Vec3::new(9.0, 0.05, 0.0)),
    ] {
        let mut s = Sim::new(data(), "grey_room", 3).unwrap();
        s.step(&Input::default(), &[Command::Run("whip".into())]);
        s.step(&Input::default(), &[Command::Room(room)]);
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
    s.step(&Input::default(), &[Command::Room(1)]);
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
            s.hurt(id, sim::world::Hurt { damage: 5.0, push: Vec3::ZERO, sweet: false, crit: false, knock: false });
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
    assert_eq!((the(&s).room, s.map.as_str()), (1, "clothesline_yard"));
    assert!(s.player.speed() > 14.0 && s.player.vel.z < -14.0, "{}", s.player.vel);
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
