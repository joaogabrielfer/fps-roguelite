//! What an agent sees instead of a screen.

use crate::game::{Game, r1, r2, round3};
use serde_json::{Value, json};
use sim::{Event, Vec3, angle_diff, angles_to, look_dir};

/// Everything a player would know from looking around, in numbers.
pub fn observe(g: &Game) -> Value {
    let s = &g.sim;
    let m = &s.data.movement;
    let p = &s.player;
    let eye = p.eye(m);
    let bearing = |at: Vec3| {
        let (yaw, pitch) = angles_to(at - eye);
        (r1(angle_diff(yaw, p.yaw).to_degrees()), r1((pitch - p.pitch).to_degrees()))
    };
    let mut near: Vec<_> = s.enemies.iter().filter(|e| e.alive()).collect();
    near.sort_by(|a, b| a.pos.distance_squared(p.pos).total_cmp(&b.pos.distance_squared(p.pos)));
    let enemies: Vec<Value> = near
        .iter()
        .take(10)
        .map(|e| {
            let d = &s.data.enemies[&e.kind];
            let mid = e.middle(d);
            let to = mid - eye;
            let (turn, tilt) = bearing(mid);
            json!({
                "id": e.id, "kind": e.kind, "at": round3(e.pos), "distance": r1(to.length()), "turn": turn, "tilt": tilt,
                "in_sight": s.solid.ray(eye, to.normalize_or_zero(), to.length()).1.is_none(),
                "health": r1(e.health), "lying": e.down > 0.0, "held": e.grabbed,
                "attack": e.act,
            })
        })
        .collect();
    let clear = |a: f32| r1(s.solid.ray(eye, look_dir(p.yaw + a.to_radians(), 0.0), 100.0).0);
    let below = s.solid.trace(p.middle(m), Vec3::NEG_Y * 100.0, p.half(m)).t * 100.0;
    let w = s.data.weapons.get(&s.arms.weapon);
    let gate = s.map_def().course.as_ref().filter(|_| s.lap.running).and_then(|c| c.gate.get(s.lap.next)).map(|c| {
        json!({ "id": c.id, "at": round3(c.at), "turn": bearing(c.at.with_y(eye.y)).0,
                "distance": r1(sim::player::flat(c.at - p.pos).length()) })
    });
    let run = s.run.as_ref().map(|r| {
        let exits: Vec<Value> = s.map_def().room.iter().flat_map(|m| &m.exit).enumerate().map(|(i, x)| {
            json!({ "at": round3(x.at), "turn": bearing(x.at.with_y(eye.y)).0, "behind": r.doors.get(i) })
        }).collect();
        let balls: Vec<Value> = s.balls.iter().map(|b| json!({ "at": round3(b.at), "going": round3(b.vel) })).collect();
        let named = |c: &sim::run::Card| {
            let w = sim::gifts::words(&s.data, r, c);
            let mut v = json!({ "name": w.name, "rank": w.rank, "text": format!("{} {}", w.much, w.text).trim(), "more": w.more });
            if c.price > 0 {
                v["price"] = json!(c.price);
            }
            // Which place it goes to, and what comes off for it.
            if let sim::gifts::Thing::Part(id) = &c.what && r.ask != sim::gifts::Ask::Smith {
                v["goes"] = json!(sim::gifts::goes(&s.data, r, id));
            }
            v
        };
        let masks: Vec<Value> = r.masks.iter().filter_map(|m| {
            let d = s.data.masks.get(&m.id)?;
            Some(json!({ "name": d.name, "level": m.level, "grown": format!("{:.0} of {:.0}", m.got, r.needs(&s.data, m)), "grows": d.grows,
                         "does": d.text, "amount": r2(r.power(&m.id)), "stitches": m.stitches.iter().filter_map(|n| d.stitch.get(n)).map(|n| format!("{}: {}", n.name, n.text)).collect::<Vec<_>>() }))
        }).collect();
        let parts = |l: &[String]| {
            l.iter()
                .filter_map(|id| {
                    let p = s.data.parts.get(&r.weapon)?.get(id)?;
                    let place = r.slot_of(&s.data, id).unwrap_or_else(|| r.place_for(&s.data, id));
                    Some(format!("{} ({}): {}", p.name, place, p.text))
                })
                .collect::<Vec<_>>()
        };
        let room = s.map_def().room.as_ref();
        // Your weapon by its places, where you can change it.
        let bench = (r.practice || r.ask == sim::gifts::Ask::Smith || sim::gifts::at_smith(s)).then(|| sim::gifts::bench(&s.data, r));
        json!({
            "practice": r.practice, "room": r.room + 1, "rooms": r.plan.len(), "act": s.data.run.act[r.place().act].name, "place": r.place().kind, "map": s.map_def().name, "phase": r.phase,
            "health": r1(r.health), "most_health": r1(r.most_health), "candle": (r.wax as f64 * 100.0).round() / 100.0,
            "kills": r.kills, "level": r.level, "kills_to_level": r.need - r.got.min(r.need), "still_to_come": r.coming(),
            "choose": r.cards.iter().map(named).collect::<Vec<_>>(), "taken": r.taken.iter().map(named).collect::<Vec<_>>(),
            "why": (!r.cards.is_empty()).then_some(&r.ask), "masks": masks, "hooks": r.hooks, "parts": parts(&r.parts), "sack": parts(&r.sack),
            "teeth": r.teeth, "teeth_lying": s.teeth.len(), "curse": r.curse.map(|c| c.words().1), "curse_behind_cursed_doors": r.offered_curse.words().1,
            "at_stall": sim::gifts::at_stall(s), "stall": room.and_then(|m| m.stall).map(|p| round3(p.at)), "can_still_buy": r.buys,
            "at_smith": sim::gifts::at_smith(s), "smith": room.and_then(|m| m.smith).map(|p| round3(p.at)), "bench": bench,
            "neighbour": r.neighbour.map(|n| json!({ "at": round3(n.at), "turn": bearing(n.at.with_y(eye.y)).0, "distance": r1(sim::player::flat(n.at - p.pos).length()) })),
            "balls": balls, "exits": exits,
        })
    });
    json!({
        "run": run,
        "time": (s.seconds() as f64 * 100.0).round() / 100.0,
        "player": {
            "at": round3(p.pos), "speed": r1(p.speed()), "climb": r1(p.vel.y),
            "heading": if p.speed() > 0.1 { json!(r1(angle_diff(angles_to(p.vel.with_y(0.0)).0, 0.0).to_degrees())) } else { Value::Null },
            "yaw": r1(angle_diff(p.yaw, 0.0).to_degrees()), "pitch": r1(p.pitch.to_degrees()),
            "on_ground": p.on_ground, "sliding": p.sliding, "slamming": p.slamming, "low": p.low,
            "above_ground": r1(below),
        },
        "weapon": {
            "id": s.arms.weapon, "loaded": w.filter(|w| w.magazine > 0).map(|_| s.arms.loaded),
            "ready": s.arms.cooldown <= 0.0 && s.arms.reloading <= 0.0, "holding": s.arms.holding,
        },
        "clear": { "ahead": clear(0.0), "left": clear(90.0), "behind": clear(180.0), "right": clear(-90.0) },
        "enemies": enemies, "enemies_alive": near.len(),
        "gate": gate,
        "lap": { "running": s.lap.running, "seconds": r1(s.lap.ticks as f32 * sim::DT),
                 "last": s.lap.last.map(|t| t as f32 * sim::DT), "best": s.lap.best.map(|t| t as f32 * sim::DT) },
    })
}

/// Everything to try out in the grey room. `what` and `rank` go straight into `try`.
pub fn things(g: &Game) -> Value {
    let list: Vec<Value> = sim::gifts::everything(&g.sim)
        .into_iter()
        .map(|e| {
            let text = format!("{} {}", e.words.much, e.words.text).trim().to_string();
            json!({ "what": e.card.what, "rank": e.card.rank, "name": e.words.name, "kind": e.words.rank, "text": text, "more": e.words.more, "have": e.have })
        })
        .collect();
    json!({ "weapon": g.sim.arms.weapon, "things": list })
}

/// What happened, oldest first. Long lists keep the start and the end.
pub fn events(g: &Game) -> Value {
    let one = |(t, e): &(f32, Event)| {
        let mut v = serde_json::to_value(e).unwrap_or_default();
        round_all(&mut v);
        json!([(*t as f64 * 100.0).round() / 100.0, v])
    };
    let n = g.log.len();
    if n <= 40 {
        return g.log.iter().map(one).collect();
    }
    let mut out: Vec<Value> = g.log[..15].iter().map(one).collect();
    out.push(json!(format!("... {} more ...", n - 40)));
    out.extend(g.log[n - 25..].iter().map(one));
    Value::Array(out)
}

fn round_all(v: &mut Value) {
    match v {
        Value::Array(a) => a.iter_mut().for_each(round_all),
        Value::Object(o) => o.values_mut().for_each(round_all),
        Value::Number(n) if n.is_f64() => *v = json!((n.as_f64().unwrap() * 10.0).round() / 10.0),
        _ => {}
    }
}

/// The map from above, one character per cell, with -z at the top.
pub fn map(g: &Game, cell: f32, radius: f32) -> Value {
    let s = &g.sim;
    let c = s.player.pos;
    let n = (radius / cell).round().clamp(2.0, 60.0) as i32;
    // From under the lid that keeps you inside a room.
    const TOP: f32 = 36.0;
    let mut rows = vec![];
    for j in -n..=n {
        let mut row = String::new();
        for i in -n..=n {
            let at = Vec3::new(c.x + i as f32 * cell, TOP, c.z + j as f32 * cell);
            let ch = if i == 0 && j == 0 {
                'P'
            } else if let Some(e) = s.enemies.iter().find(|e| {
                e.alive() && (e.pos.x - at.x).abs() <= cell * 0.5 && (e.pos.z - at.z).abs() <= cell * 0.5
            }) {
                e.kind.chars().next().unwrap_or('e')
            } else if s.solid.inside(at, Vec3::ZERO).is_some() {
                '#'
            } else {
                match s.solid.ray(at, Vec3::NEG_Y, 120.0) {
                    (_, None) => ' ',
                    (d, _) => match TOP - d {
                        h if h < 0.3 => '.',
                        h if h < 9.5 => char::from_digit(h.round().max(1.0) as u32, 10).unwrap_or('9'),
                        _ => '+',
                    },
                }
            };
            row.push(ch);
        }
        rows.push(row);
    }
    json!({
        "key": "P you, . floor, 1-9 height in metres, + higher than 9, # outside, letters are enemies (first letter of the kind). Up is -z (yaw 0), left is -x (yaw 90).",
        "cell_metres": cell, "middle": round3(c), "rows": rows,
    })
}
