//! Nobody may wait for you where only a big jump gets you.

use sim::enemy::Enemy;
use sim::nav::Nav;
use sim::run::Phase;
use sim::{Command, Data, HZ, Input, Sim, Vec3};
use std::path::Path;
use std::sync::Arc;

fn data() -> Arc<Data> {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    Arc::new(Data::from_table(Data::load(root).unwrap().raw, vec![]).unwrap())
}

/// Every map with a fight.
fn fights(d: &Arc<Data>) -> Vec<String> {
    d.run.act.iter().flat_map(|a| &a.rooms).cloned().collect()
}

fn known(d: &Data, map: &str) -> Nav {
    let def = &d.maps[map];
    let mut nav = Nav::new(&sim::map::build(def).unwrap());
    nav.learn(def.spawn.at);
    nav
}

#[test]
fn they_come_out_where_a_normal_jump_or_stairs_get_you() {
    let d = data();
    for map in fights(&d) {
        let nav = known(&d, &map);
        for at in &d.maps[&map].room.as_ref().unwrap().door {
            assert!(nav.easy(*at), "{map}: the door at {at}");
        }
    }
}

/// Two test nights never ended because a Reveller was a hair inside a wall in the Stands, rose up over the roofs and came down
/// behind the houses.
#[test]
fn whoever_is_a_bit_inside_a_wall_comes_out_at_the_side() {
    let mut s = Sim::new(data(), "the_stands", 3).unwrap();
    s.step(&Input::default(), &[Command::Run("gauntlets".into())]);
    s.step(&Input::default(), &[Command::Visit("the_stands".into())]);
    // The corner of the two rows of houses, on top of the stands.
    for deep in [0.0, 0.05, 0.2, 0.35] {
        s.enemies.clear();
        s.enemies.push(Enemy::new(9000, "reveller", &s.data.enemies["reveller"], Vec3::new(-27.65 - deep, 6.41, 33.65 + deep), 0.0));
        let mut top = 0.0f32;
        for _ in 0..HZ * 2 {
            s.step(&Input::default(), &[]);
            top = top.max(s.enemy(9000).unwrap().pos.y);
        }
        let at = s.enemy(9000).unwrap().pos;
        assert!(top < 7.5, "{deep}: went up to {top}");
        assert!(at.x > -28.0 && at.z < 34.0, "{deep}: behind the houses at {at}");
    }
}

/// Nobody falls into a place they can't walk out of again, not you and not them. In the Stands the corners behind the houses
/// were like that, and a fight never ended there.
#[test]
fn there_is_a_way_out_of_every_hole() {
    let d = data();
    let mut bad = vec![];
    for (name, map) in d.maps.iter().filter(|(_, m)| m.room.is_some()) {
        let nav = known(&d, name);
        let home = nav.field(nav.under(map.spawn.at), 1.45);
        let holes: Vec<Vec3> = nav.everywhere().filter(|p| nav.easy(*p) && nav.far(&home, *p).is_none()).collect();
        if !holes.is_empty() {
            bad.push(format!("{name}: {} places, like {:?}", holes.len(), &holes[..holes.len().min(6)]));
        }
    }
    assert!(bad.is_empty(), "no way out:\n{}", bad.join("\n"));
}

/// Puts one of each kind everywhere that is hard to get to, with you standing still in several places.
#[test]
fn nobody_stays_out_of_reach() {
    let d = data();
    for map in fights(&d) {
        let nav = known(&d, &map);
        let def = &d.maps[&map];
        // Not those behind the walls around the map: no way leads there, and nothing can be seen of them.
        let solid = sim::map::build(def).unwrap();
        let up = |p: Vec3| p + Vec3::Y * 9.0;
        let seen = |p: Vec3| solid.ray(up(p), (up(def.spawn.at) - up(p)).normalize(), up(p).distance(up(def.spawn.at))).1.is_none();
        let way = nav.field(nav.under(def.spawn.at), 3.7);
        let hard: Vec<Vec3> = nav.everywhere().filter(|p| !nav.easy(*p) && (nav.far(&way, *p).is_some() || seen(*p))).step_by(9).collect();
        let r = def.room.as_ref().unwrap();
        let mut stands = vec![def.spawn.at, r.door[0], r.door[r.door.len() / 2]];
        stands.extend(r.exit.iter().map(|x| x.at.lerp(Vec3::ZERO.with_y(x.at.y), 0.3)));
        for you in stands {
            let mut s = Sim::new(d.clone(), "grey_room", 5).unwrap();
            s.step(&Input::default(), &[Command::Run("whip".into()), Command::Visit(map.clone())]);
            sim::run::empty(&mut s);
            s.run.as_mut().unwrap().phase = Phase::Fight;
            for (i, at) in hard.iter().enumerate() {
                let kind = ["reveller", "latecomer", "fire_eater"][i % 3];
                s.enemies.push(Enemy::new(1000 + i as u32, kind, &d.enemies[kind], *at + Vec3::Y * 0.05, 0.0));
            }
            let mut up = vec![0u32; hard.len()];
            for _ in 0..25 * HZ {
                s.player.pos = you + Vec3::Y * 0.02;
                s.player.vel = Vec3::ZERO;
                let run = s.run.as_mut().unwrap();
                (run.health, run.wax) = (100.0, 1.0);
                // Some of them kill each other, and a level-up stops time.
                s.step(&Input::default(), &[Command::Pick(0)]);
                for e in &s.enemies {
                    let n = &mut up[e.id as usize - 1000];
                    *n = if e.alive() && nav.out_of_reach(e.pos, s.player.pos) { *n + 1 } else { 0 };
                    assert!(*n < 12 * HZ, "{map}: a {} has been at {} for 12 seconds, with you at {you}", e.kind, e.pos);
                }
            }
        }
    }
}

/// The same with the waves as they come, while you run around on the ground.
#[test]
fn nobody_stays_out_of_reach_in_a_real_fight() {
    let d = data();
    for map in fights(&d) {
        let nav = known(&d, &map);
        let mut s = Sim::new(d.clone(), "grey_room", 8).unwrap();
        s.step(&Input::default(), &[Command::Run("whip".into()), Command::Visit(map.clone())]);
        let doors = d.maps[&map].room.as_ref().unwrap().door.clone();
        let mut up = std::collections::BTreeMap::new();
        for t in 0..60 * HZ {
            // To another door every few seconds.
            if t % (5 * HZ) == 0 {
                s.player.pos = doors[(t / (5 * HZ)) as usize % doors.len()] + Vec3::Y * 0.05;
            }
            let run = s.run.as_mut().unwrap();
            (run.health, run.wax) = (100.0, 1.0);
            if run.phase == Phase::Clear {
                break;
            }
            s.step(&Input::default(), &[Command::Pick(0)]);
            // Somebody you can get to dies, so that more come.
            let one = s.enemies.iter().find(|e| t % 40 == 0 && e.alive() && nav.easy(e.pos)).map(|e| e.id);
            if let Some(id) = one {
                s.hurt(id, sim::world::Hurt { damage: 500.0, push: Vec3::ZERO, sweet: false, crit: false, knock: false, crash: false, burn: false });
            }
            for e in &s.enemies {
                let n: &mut u32 = up.entry(e.id).or_default();
                *n = if e.alive() && nav.out_of_reach(e.pos, s.player.pos) { *n + 1 } else { 0 };
                assert!(*n < 10 * HZ, "{map}: a {} has been at {} for 10 seconds", e.kind, e.pos);
            }
        }
        assert!(up.len() > 20, "{map}: only {} came", up.len());
    }
}

/// Whoever comes out of a door gets to you, whatever they are.
#[test]
fn everybody_gets_to_you_from_every_door() {
    let d = data();
    let mut bad = vec![];
    for map in d.run.maps() {
        let def = &d.maps[map];
        let r = def.room.as_ref().unwrap();
        if r.wave.is_empty() {
            continue;
        }
        let mut stands = vec![def.spawn.at, r.door[0], r.door[r.door.len() / 2], *r.door.last().unwrap()];
        stands.extend(r.exit.iter().map(|x| x.at.lerp(Vec3::ZERO.with_y(x.at.y), 0.3)));
        let solid = sim::map::build(def).unwrap();
        stands.retain(|p| solid.inside(*p + Vec3::Y * 0.95, Vec3::new(0.4, 0.9, 0.4)).is_none());
        for kind in ["reveller", "latecomer", "fire_eater", "big_head", "huddle"] {
            for you in &stands {
                let mut s = Sim::new(d.clone(), "grey_room", 5).unwrap();
                s.step(&Input::default(), &[Command::Run("whip".into()), Command::Visit(map.into())]);
                sim::run::empty(&mut s);
                let run = s.run.as_mut().unwrap();
                run.phase = Phase::Fight;
                run.boss = None;
                for (i, at) in r.door.iter().enumerate() {
                    s.enemies.push(Enemy::new(1000 + i as u32, kind, &d.enemies[kind], *at + Vec3::Y * 0.05, 0.0));
                }
                let mut came = vec![false; r.door.len()];
                for _ in 0..40 * HZ {
                    s.player.pos = *you + Vec3::Y * 0.02;
                    s.player.vel = Vec3::ZERO;
                    let run = s.run.as_mut().unwrap();
                    (run.health, run.wax) = (100.0, 1.0);
                    s.step(&Input::default(), &[Command::Pick(0)]);
                    for e in &s.enemies {
                        let shoots = kind == "fire_eater" && e.act != sim::enemy::Act::None;
                        if let Some(c) = came.get_mut((e.id as usize).wrapping_sub(1000)) {
                            *c |= e.pos.distance(s.player.pos) < if kind == "fire_eater" { 14.0 } else { 7.5 } || shoots || !e.alive();
                        }
                    }
                }
                for e in s.enemies.iter().filter(|e| came.get((e.id as usize).wrapping_sub(1000)) == Some(&false)) {
                    bad.push(format!("{map}: a {kind} from {} is at {:.2}, with you at {you}", r.door[e.id as usize - 1000], e.pos));
                }
            }
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

/// You stand still, also right behind a post or in a corner. Whoever wants to claw you gets to where they can, and
/// nobody stops on the way.
#[test]
fn nobody_stops_at_a_post() {
    let d = data();
    let mut bad = vec![];
    for map in d.run.maps() {
        let def = &d.maps[map];
        let r = def.room.as_ref().unwrap();
        if r.wave.is_empty() {
            continue;
        }
        let nav = known(&d, map);
        let solid = sim::map::build(def).unwrap();
        // Close to something that stands on the ground, but not in it.
        let half = Vec3::new(0.4, 0.85, 0.4);
        let free = |p: Vec3| solid.inside(p + Vec3::Y * 0.95, half).is_none();
        let ways = [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z];
        let by = |p: Vec3| ways.iter().any(|w| solid.trace(p + Vec3::Y * 0.95, *w * 1.2, half).t < 1.0);
        let all: Vec<Vec3> = nav.everywhere().filter(|p| nav.easy(*p) && r.exit.iter().all(|x| x.at.distance(*p) > 5.5) && free(*p) && by(*p)).collect();
        let mut stands: Vec<Vec3> = all.iter().step_by((all.len() / 30).max(1)).copied().collect();
        if map == "the_club" {
            stands.extend([Vec3::new(-13.5, 0.0, 4.24), Vec3::new(-13.12, 0.0, 3.37), Vec3::new(13.5, 0.0, 4.24)]);
        }
        for kind in ["reveller", "big_head"] {
            for you in &stands {
                let mut s = Sim::new(d.clone(), "grey_room", 5).unwrap();
                s.step(&Input::default(), &[Command::Run("whip".into()), Command::Visit(map.into())]);
                sim::run::empty(&mut s);
                let run = s.run.as_mut().unwrap();
                run.phase = Phase::Fight;
                run.boss = None;
                let from: Vec<Vec3> = r.door.iter().copied().step_by(3).collect();
                // One at a time, or they stand in each other's way.
                for from in from {
                    s.enemies.clear();
                    s.enemies.push(Enemy::new(1000, kind, &d.enemies[kind], from + Vec3::Y * 0.05, 0.0));
                    let mut hit = false;
                    for _ in 0..45 * HZ {
                        s.player.pos = *you + Vec3::Y * 0.02;
                        s.player.vel = Vec3::ZERO;
                        let run = s.run.as_mut().unwrap();
                        (run.health, run.wax) = (100.0, 1.0);
                        s.step(&Input::default(), &[Command::Pick(0)]);
                        hit |= s.enemies.iter().all(|e| e.id != 1000 || !e.alive() || matches!(e.act, sim::enemy::Act::Wind(_) | sim::enemy::Act::Rush { .. }));
                        if hit {
                            break;
                        }
                    }
                    if !hit && let Some(e) = s.enemies.iter().find(|e| e.id == 1000) {
                        bad.push(format!("{map}: a {kind} from {from} is at {:.2}, with you at {you:.2}", e.pos));
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} of them\n{}", bad.len(), bad.join("\n"));
}

/// Whoever falls into the water comes back where they came from. If that isn't ground, they fall forever and the room never ends.
#[test]
fn everybody_comes_out_on_solid_ground() {
    let d = data();
    for map in fights(&d) {
        // The row stands across the way to you, so it depends on where you are.
        let spots = d.maps[&map].room.as_ref().unwrap().door.clone();
        for (i, you) in spots.iter().flat_map(|a| spots.iter().map(move |b| a.lerp(*b, 0.35))).step_by(3).enumerate() {
            let mut s = Sim::new(d.clone(), "grey_room", i as u64).unwrap();
            s.step(&Input::default(), &[Command::Run("whip".into()), Command::Visit(map.clone())]);
            for t in 0..7 * HZ {
                // So that all waves come.
                if t % HZ == 0 {
                    s.enemies.clear();
                }
                s.player.pos = you + Vec3::Y * 0.02;
                s.player.vel = Vec3::ZERO;
                let run = s.run.as_mut().unwrap();
                (run.health, run.wax) = (100.0, 1.0);
                s.step(&Input::default(), &[Command::Pick(0)]);
                for e in s.enemies.iter().filter(|e| e.crowd) {
                    assert!(s.solid.ray(e.home + Vec3::Y * 0.5, Vec3::NEG_Y, 1.2).1.is_some(), "{map}: a {} comes out in the air at {}", e.kind, e.home);
                }
            }
        }
    }
}
