//! The candle is speed: the more of it you have, the faster you can get, and you can burn it on purpose.
//! Everything that belongs to it is here: the button, the gear and items for it, small fires, the Neighbour, and what
//! can only be seen with enough light. The numbers stand in `data/run.toml`.

use crate::data::{Data, Movement};
use crate::items::much;
use crate::player::{Input, Player, flat};
use crate::run::{End, Neighbour, Phase, Run, Stop};
use crate::world::{Event, Hurt, Sim};
use crate::{DT, gifts, look_dir};
use glam::Vec3;
use serde::Serialize;

/// What the candle remembers.
#[derive(Clone, Debug, Default)]
pub struct Flame {
    pub burning: bool,
    /// Seconds of this burn.
    pub long: f32,
    /// Seconds the Snuffer still keeps it out.
    pub out: f32,
    /// And until it can be put out again.
    pub rest: f32,
    /// Seconds the button is down, if it was pressed at the right time.
    pressed: Option<f32>,
    /// Seconds the button has been up while it still burns.
    pub(crate) gap: f32,
    /// Presses in a row, and seconds since it went out.
    pub(crate) presses: u32,
    pub(crate) since_out: f32,
    /// How often the Neighbour came in this run.
    pub visits: u32,
    /// Everyone goes for this place instead of you, for so many seconds.
    pub lure: Option<(Vec3, f32)>,
    last_fire: Vec3,
    flared: f32,
    /// How much a door made the candle taller.
    pub taller: f32,
    /// False Step: which way, seconds left, and how fast you were.
    dash: Option<(Vec3, f32, f32)>,
    pub dash_rest: f32,
    /// Coffin Springs: bounces in a row, up to the most that add speed.
    pub springs: u32,
    /// What lies in this room and only shows in good light.
    pub offers: Vec<Vec3>,
}

/// A bit of ground that burns. It never hurts you.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Fire {
    pub at: Vec3,
    pub wide: f32,
    pub left: f32,
    /// Hurts this much, a few times a second.
    pub damage: f32,
    next: f32,
}

/// What a ring of fire around you comes from.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Flare {
    Bellows,
    Springs,
    Relit,
    /// The ring that jumps out when you press the button, if it hurts.
    Burn,
}

impl Run {
    /// Whether the ring of fire from the button for burning hurts people: with Lamp Oil or the Lantern.
    pub fn fire_ring(&self) -> bool {
        self.item("lamp_oil") || self.mask("lantern").is_some()
    }
    /// How full it is for everything that asks for light, from 0 to 1. A taller candle only lasts longer.
    pub fn light(&self) -> f32 {
        if self.flame.out > 0.0 { 0.0 } else { self.wax.min(1.0) }
    }
    /// How full the candle has to be until the Neighbour goes. None if only a door helps now.
    pub fn goes_at(&self, data: &Data) -> Option<f32> {
        let d = &data.run.neighbour;
        let more = self.night.much(data, "stays").unwrap_or(0.0);
        let at = d.leave + more + d.leave_more * self.flame.visits.saturating_sub(1) as f32;
        // The last time it's the most, and after that they stay.
        let times = ((d.leave_most - d.leave) / d.leave_more.max(0.001)).ceil() as u32 + 1;
        (self.flame.visits <= times).then_some(at.min(d.leave_most + more))
    }
    /// Whether the button would do anything now.
    pub fn can_burn(&self, data: &Data) -> bool {
        !self.item("second_wick") && self.wax > data.run.candle.low && self.neighbour.is_none() && self.flame.out <= 0.0 && !matches!(self.phase, Phase::Over(_)) && (self.practice || self.place().kind != Stop::Calm)
    }
}

/// The fastest you can get with this much candle.
pub fn top(data: &Data, r: &Run, full: f32, running: f32) -> f32 {
    let red = r.wax < data.run.candle.low;
    if r.flame.burning || red && r.item("black_wick") {
        return full;
    }
    running + (full - running).max(0.0) * r.wax.clamp(0.0, 1.0)
}

/// Before you move: how fast you can be, and what the button does. `released` has the buttons that just went up.
pub(crate) fn before(sim: &mut Sim, input: &Input, pressed: u8, released: u8, m: &mut Movement) {
    let data = sim.data.clone();
    let d = &data.run.burn;
    let safe = sim.safe;
    // The grey room has a candle too, as soon as you want to burn it.
    if pressed & Input::BURN != 0 {
        crate::run::practice(sim);
    }
    let mut row = 0;
    {
        let Some(r) = &mut sim.run else { return };
        let can = r.can_burn(&data);
        let snuffer = r.item("snuffer");
        let f = &mut r.flame;
        for t in [&mut f.rest, &mut f.dash_rest, &mut f.flared] {
            *t = (*t - DT).max(0.0);
        }
        let was_burning = f.burning;
        if !was_burning {
            f.since_out = (f.since_out + DT).min(9.0);
        }
        if let Some((_, left)) = &mut f.lure {
            *left -= DT;
            if *left <= 0.0 {
                f.lure = None;
            }
        }

        let mut accepted = false;
        let mut out = false;
        if pressed & Input::BURN != 0 {
            if snuffer {
                if can || f.rest <= 0.0 {
                    f.pressed = Some(0.0);
                } else {
                    sim.events.push(Event::Fizzle);
                }
            } else if f.burning {
                if can {
                    accepted = true;
                }
            } else if can {
                (f.burning, f.long, f.gap, f.pressed) = (true, 0.0, 0.0, None);
                sim.events.push(Event::Burn { on: true, long: 0.0 });
                accepted = true;
            } else {
                sim.events.push(Event::Fizzle);
            }
        }
        // A short press puts it out, if you have something for that. So a long one takes a moment to begin.
        if let Some(t) = &mut f.pressed {
            if !input.has(Input::BURN) || released & Input::BURN != 0 {
                out = snuffer && *t < d.tap && f.rest <= 0.0 && f.out <= 0.0;
                f.pressed = None;
            } else {
                *t += DT;
                if *t > d.tap && can {
                    if !f.burning {
                        (f.burning, f.long, f.gap) = (true, 0.0, 0.0);
                        sim.events.push(Event::Burn { on: true, long: 0.0 });
                    }
                    f.pressed = None;
                    accepted = true;
                }
            }
        }
        if out {
            let me = sim.player.pos;
            f.out = much(&data, "snuffer", 0);
            f.rest = f.out + much(&data, "snuffer", 1);
            f.lure = Some((me, f.out));
            sim.events.push(Event::Snuffed);
        }
        let mut stopping = false;
        if f.burning {
            if out || !can {
                stopping = true;
            } else if input.has(Input::BURN) {
                f.gap = 0.0;
            } else {
                f.gap += DT;
                stopping = f.gap > d.gap;
            }
        }
        if stopping {
            let long = f.long;
            (f.burning, f.pressed, f.gap) = (false, None, 0.0);
            sim.events.push(Event::Burn { on: false, long });
        }
        let since_out = f.since_out;
        if f.burning {
            f.since_out = 0.0;
        }
        // The row the press counts in. Presses soon after it went out are the same row.
        if accepted {
            let same = was_burning || since_out <= d.row;
            f.presses = if same { (f.presses + 1).min(d.press_most.max(1)) } else { 1 };
            row = f.presses;
            sim.events.push(Event::BurnPress { row });
        }
    }
    if row > 0 {
        press(sim, &data, row);
    }
    let Some(r) = &mut sim.run else { return };

    // Gear changes how you move.
    let burning = r.flame.burning;
    if r.item("greased_soles") {
        let k = much(&data, "greased_soles", 0);
        m.slide.drag *= k;
        m.slide.drag_min *= k;
        m.run.over_speed_drag *= k;
        // Letting go of everything doesn't stop you either, and turning around takes a while.
        let holds = much(&data, "greased_soles", 3);
        m.run.brake *= holds;
        // Nor does looking somewhere else turn you. In the air you steer as always.
        let steers = much(&data, "greased_soles", 4);
        m.run.turn *= steers;
        m.slide.turn *= steers;
        if sim.player.speed() > m.run.speed * 0.6 {
            m.run.accel *= holds.max(0.1);
        }
    }
    if r.item("false_step") {
        m.run.speed *= much(&data, "false_step", 3);
    }
    if r.item("coffin_springs") {
        m.jump.speed *= much(&data, "coffin_springs", 2);
        m.jump.from_slide *= much(&data, "coffin_springs", 2);
    }
    if r.item("comet_tail") {
        m.air.turn *= much(&data, "comet_tail", 3);
    }
    m.run.soft_cap = top(&data, r, m.run.soft_cap, m.run.speed).max(1.0);
    if burning {
        m.run.speed *= d.run;
        for a in [&mut m.run.accel, &mut m.air.accel] {
            *a *= d.accel;
        }
        for g in [&mut m.slide.boost, &mut m.jump.slide_gain, &mut m.landing.perfect_speed, &mut m.landing.held_speed, &mut m.wall.gain] {
            *g *= d.gains;
        }
        if !safe || r.practice {
            r.wax = (r.wax - DT / data.run.candle.seconds * d.times).max(0.0);
        }
        r.flame.long += DT;
    } else if r.practice {
        r.wax = (r.wax + DT * 0.2).min(1.0);
    }
    if m.run.speed > m.run.soft_cap {
        m.run.soft_cap = m.run.speed;
    }

    // Faster than your candle allows: it wears off, it doesn't stop you.
    let p = &mut sim.player;
    let v = p.speed();
    if v > m.run.soft_cap {
        let k = 1.0 - (v - m.run.soft_cap) * d.over * DT / v;
        p.vel.x *= k;
        p.vel.z *= k;
    }
    dash(sim, input, pressed, &data);
}

/// A press of the button for burning does what items, masks and its own ring do.
fn press(sim: &mut Sim, data: &Data, row: u32) {
    let Some(r) = &sim.run else { return };
    if matches!(r.phase, Phase::Over(_)) {
        return;
    }
    let comet = r.item("comet_tail");
    let oil = r.item("lamp_oil");
    let lit = r.fire_ring();
    let wildfire = r.stitched("wildfire");
    if comet {
        let hard = (much(data, "comet_tail", 0) + much(data, "comet_tail", 1) * (row.saturating_sub(1)) as f32).min(much(data, "comet_tail", 2));
        let p = &mut sim.player;
        let dir = flat(p.vel).normalize_or(look_dir(p.yaw, 0.0));
        // Never faster than one hard throw at top speed, however often you press.
        let most = (data.movement.run.soft_cap + much(data, "comet_tail", 2)).max(flat(p.vel).length());
        let along = (flat(p.vel) + dir * hard).clamp_length_max(most);
        (p.vel.x, p.vel.z) = (along.x, along.z);
        // It lifts you off the ground, but pressing on and on is no flying.
        if p.on_ground || row == 1 {
            p.vel.y = p.vel.y.max(hard * 0.25);
        }
        (p.on_ground, p.sliding, p.slamming) = (false, false, false);
        sim.events.push(Event::Comet { hard });
    }
    // For everybody else the ring is only a picture.
    if !lit {
        return;
    }
    let base = if oil {
        (much(data, "lamp_oil", 0) + much(data, "lamp_oil", 1) * (row.saturating_sub(1)) as f32).min(much(data, "lamp_oil", 2))
    } else {
        data.run.burn.ring
    };
    let at = sim.player.pos;
    let wide = ring(sim, at, base, data.run.burn.ring_damage, data.run.burn.ring_push, Flare::Burn);
    if wildfire {
        let left = data.masks.get("lantern").and_then(|m| m.stitch.get("wildfire")).and_then(|s| s.much.first()).copied().unwrap_or(1.5);
        sim.fires.push(Fire { at, wide, left, damage: data.run.burn.fire, next: 0.0 });
    }
}

/// False Step: a short burst that way. While you burn, a copy of you stays behind.
fn dash(sim: &mut Sim, input: &Input, pressed: u8, data: &Data) {
    let p = &mut sim.player;
    let Some(r) = sim.run.as_mut().filter(|r| r.item("false_step")) else { return };
    let fast = much(data, "false_step", 0);
    if pressed & (Input::GEAR | Input::GEAR2) != 0 && r.flame.dash_rest <= 0.0 && r.flame.dash.is_none() {
        let (s, c) = libm::sincosf(p.yaw);
        let wish = Vec3::new(c, 0.0, -s) * input.x + Vec3::new(-s, 0.0, -c) * input.z;
        let dir = wish.normalize_or(look_dir(p.yaw, 0.0));
        r.flame.dash = Some((dir, much(data, "false_step", 1), p.speed()));
        r.flame.dash_rest = much(data, "false_step", 2);
        let copy = r.flame.burning;
        if copy {
            let long = much(data, "false_step", 4);
            r.flame.lure = Some((p.pos, long));
            let wide = 1.7 * (1.0 + r.power("lantern"));
            sim.fires.push(Fire { at: p.pos, wide, left: long, damage: data.run.burn.fire, next: 0.0 });
        }
        sim.events.push(Event::Dash { from: p.pos, dir, copy });
    }
    if let Some((dir, left, was)) = &mut r.flame.dash {
        *left -= DT;
        let ends = *left <= 0.0;
        let more = much(data, "false_step", 5);
        let speed = if ends { was.max(data.movement.run.speed * 1.3) } else { fast.max(*was * more) };
        p.vel = Vec3::new(dir.x * speed, p.vel.y.clamp(-1.0, 1.0), dir.z * speed);
        p.slamming = false;
        if ends {
            r.flame.dash = None;
        }
    }
}

/// Right after you moved, while the landing of this step can still be seen.
pub(crate) fn moved(sim: &mut Sim, _input: &Input) {
    let data = sim.data.clone();
    let landed = sim.events.iter().find_map(|e| match e {
        Event::Land { fall, slam, .. } => Some((*fall, *slam)),
        _ => None,
    });
    let p = &mut sim.player;
    let Some(r) = &mut sim.run else { return };
    let burning = r.flame.burning;

    // Greased Soles leave fire on the ground.
    let lantern = 1.0 + r.power("lantern");
    if burning && r.item("greased_soles") && p.on_ground && p.speed() > 5.0 && p.pos.distance(r.flame.last_fire) > 1.3 {
        r.flame.last_fire = p.pos;
        sim.fires.push(Fire { at: p.pos, wide: 1.2 * lantern, left: much(&data, "greased_soles", 1), damage: data.run.burn.fire, next: 0.0 });
    }
    // With Ballast the ground burns where you came down.
    if burning && p.on_ground && r.item("ballast") && sim.events.iter().any(|e| matches!(e, Event::Land { slam: true, .. })) {
        sim.fires.push(Fire { at: p.pos, wide: much(&data, "ballast", 4) * lantern, left: much(&data, "ballast", 5), damage: data.run.burn.fire, next: 0.0 });
    }
    // Coffin Springs send you up again, when the jump is pressed as you land.
    if r.item("coffin_springs") {
        if let Some((fall, slam)) = landed.filter(|_| p.on_ground) {
            let window = much(&data, "coffin_springs", 8);
            if p.spring_press(window) {
                let mut up = (fall * much(&data, "coffin_springs", 0)).clamp(much(&data, "coffin_springs", 7), much(&data, "coffin_springs", 1));
                // A slam, or burning the candle, throws you twice as high. That takes this much more speed.
                if slam {
                    up *= std::f32::consts::SQRT_2;
                }
                if burning {
                    up *= std::f32::consts::SQRT_2;
                }
                let most = much(&data, "coffin_springs", 6) as u32;
                let before = r.flame.springs;
                let row = (before + 1).min(most);
                r.flame.springs = row;
                // Each bounce in a row adds a little speed, up to the limit.
                let add = if before < most { much(&data, "coffin_springs", 5) } else { 0.0 };
                let legs = r.legs.clone();
                p.spring(up, add, &legs);
                let at = p.pos;
                sim.events.push(Event::Boing { at });
                if burning {
                    ring(sim, at, much(&data, "coffin_springs", 3), much(&data, "coffin_springs", 4), 7.0, Flare::Springs);
                }
            } else {
                r.flame.springs = 0;
            }
        }
    }
}

/// Fire that jumps out in all directions. The Lantern makes it wider while it burns. Gives the width it had.
fn ring(sim: &mut Sim, at: Vec3, wide: f32, damage: f32, push: f32, what: Flare) -> f32 {
    let data = sim.data.clone();
    let lantern = sim.run.as_ref().filter(|r| r.flame.burning).map_or(0.0, |r| r.power("lantern"));
    let wide = wide * (1.0 + lantern);
    sim.events.push(Event::Flare { at, wide, what });
    let near: Vec<(u32, Vec3)> =
        sim.enemies.iter().filter(|e| e.alive() && !e.grabbed).map(|e| (e.id, e.pos - at)).filter(|(_, d)| flat(*d).length() < wide && d.y.abs() < 2.4).collect();
    for (id, d) in near {
        let push = flat(d).normalize_or(Vec3::X) * push + Vec3::Y * push * 0.4;
        let damage = damage * strong(&data, sim.run.as_ref());
        sim.hurt(id, Hurt { damage, push, knock: true, ..Default::default() });
    }
    wide
}

/// How much stronger everything you do is, with the Second Wick.
pub(crate) fn strong(data: &Data, r: Option<&Run>) -> f32 {
    if r.is_some_and(|r| r.item("second_wick")) { much(data, "second_wick", 1) } else { 1.0 }
}

/// You ran into somebody at speed.
pub(crate) fn rammed(sim: &mut Sim) {
    let data = sim.data.clone();
    let at = sim.player.pos;
    let Some(r) = sim.run.as_mut().filter(|r| r.item("bellows") && r.flame.flared <= 0.0 && r.flame.out <= 0.0 && r.wax > 0.0) else { return };
    r.flame.flared = much(&data, "bellows", 2);
    ring(sim, at, much(&data, "bellows", 0), much(&data, "bellows", 1), 0.0, Flare::Bellows);
}

/// Where everyone thinks you are, if that's somewhere else.
pub(crate) fn seen(sim: &Sim) -> Option<Player> {
    let (at, _) = sim.run.as_ref()?.flame.lure?;
    let mut p = sim.player.clone();
    (p.pos, p.vel, p.on_ground, p.sliding, p.low) = (at, Vec3::ZERO, true, false, false);
    Some(p)
}

/// Fires, the Snuffer and what lies around. `burns` is false between fights.
pub(crate) fn step(sim: &mut Sim) {
    let data = sim.data.clone();
    let mut hits = vec![];
    for f in &mut sim.fires {
        f.left -= DT;
        f.next -= DT;
        if f.next <= 0.0 && f.left > 0.0 {
            f.next = data.run.burn.fire_every;
            for e in sim.enemies.iter().filter(|e| e.alive() && !e.grabbed && flat(e.pos - f.at).length() < f.wide && (e.pos.y - f.at.y).abs() < 1.5) {
                if !hits.iter().any(|(id, _)| *id == e.id) {
                    hits.push((e.id, f.damage));
                }
            }
        }
    }
    sim.fires.retain(|f| f.left > 0.0);
    let k = strong(&data, sim.run.as_ref());
    for (id, damage) in hits {
        sim.hurt(id, Hurt { damage: damage * k, burn: true, ..Default::default() });
    }

    let me = sim.player.pos;
    let Some(r) = &mut sim.run else { return };
    if r.flame.out > 0.0 {
        r.flame.out -= DT;
        if r.flame.out <= 0.0 {
            r.flame.out = 0.0;
            ring(sim, me, much(&data, "snuffer", 2), much(&data, "snuffer", 3), 13.0, Flare::Relit);
        }
    }
    let Some(r) = &mut sim.run else { return };
    if r.light() >= data.run.burn.offer_light
        && let Some(i) = r.flame.offers.iter().position(|o| flat(*o - me).length() < 1.5 && (o.y - me.y).abs() < 2.0)
    {
        let at = r.flame.offers.swap_remove(i);
        let teeth = data.run.burn.offer_teeth;
        sim.events.push(Event::Offering { at, teeth });
        gifts::take_teeth(sim, teeth);
    }
}

/// A new room: nothing burns yet, and somewhere lies something for those with a good candle.
pub(crate) fn enter(sim: &mut Sim) {
    let data = sim.data.clone();
    let d = &data.run.burn;
    sim.fires.clear();
    let spawn = sim.map_def().spawn.at;
    let exits: Vec<Vec3> = sim.map_def().room.iter().flat_map(|r| r.exit.iter().map(|x| x.at)).collect();
    let Some(r) = &mut sim.run else { return };
    let f = &mut r.flame;
    (f.burning, f.pressed, f.out, f.lure, f.dash) = (false, None, 0.0, None, None);
    (f.gap, f.presses, f.since_out, f.springs) = (0.0, 0, 9.0, 0);
    f.offers.clear();
    if r.practice || r.place().kind != Stop::Room {
        return;
    }
    // Away from where everybody walks anyway.
    let all: Vec<Vec3> = r.nav().0.everywhere().filter(|p| p.distance(spawn) > 12.0 && exits.iter().all(|e| e.distance(*p) > 6.0)).collect();
    for _ in 0..d.offers {
        if sim.rng.unit() < d.offer_chance && !all.is_empty() {
            let at = all[sim.rng.next_u32() as usize % all.len()];
            r.flame.offers.push(at);
        }
    }
}

/// The only one who can't be killed. Comes when the candle is out, and goes when there's enough of it again.
pub(crate) fn neighbour(sim: &mut Sim) {
    let data = sim.data.clone();
    let d = &data.run.neighbour;
    let feet = sim.player.pos;
    let doors = sim.map_def().room.as_ref().map(|r| r.door.clone()).unwrap_or_default();
    // Out of the closest door, but never right on top of you.
    let door = doors.into_iter().filter(|p| p.distance(feet) > d.near).min_by(|a, b| a.distance(feet).total_cmp(&b.distance(feet)));
    let Some(r) = &mut sim.run else { return };
    // Nobody sees you without a light, not even they.
    let hidden = r.flame.out > 0.0;
    let goes = r.goes_at(&data);
    let Some(n) = &mut r.neighbour else {
        if r.phase == Phase::Fight && r.wax <= 0.0 && !hidden {
            // Without a door: in front of you, far away, so you see them come.
            let look = look_dir(sim.player.yaw + sim.rng.range(-0.5, 0.5), 0.0);
            r.flame.visits += 1;
            r.neighbour = Some(Neighbour { at: door.unwrap_or(feet + look * d.far), age: 0.0 });
            sim.events.push(Event::Neighbour { here: true });
        }
        return;
    };
    if goes.is_some_and(|g| r.wax >= g) {
        r.neighbour = None;
        sim.events.push(Event::Neighbour { here: false });
        return;
    }
    if hidden {
        return;
    }
    n.age += DT;
    let to = feet - n.at;
    let speed = d.speed + d.faster * n.age + d.faster_again * r.flame.visits.saturating_sub(1) as f32;
    n.at += to.normalize_or_zero() * speed * DT;
    if flat(to).length() < d.reach && to.y.abs() < 1.8 && !sim.safe {
        let from = n.at;
        r.health = (r.health - d.damage).max(0.0);
        r.since_hurt = 0.0;
        r.clean = r.clean.saturating_sub(1);
        sim.events.push(Event::Harmed { damage: d.damage, from });
        sim.events.push(Event::Pulled);
        if r.health <= 0.0 {
            r.phase = Phase::Over(End::Unmasked);
            sim.events.push(Event::Over { end: End::Unmasked });
        } else {
            // Comes again from further away, so there's time to do something about it.
            let back = -flat(to).normalize_or(look_dir(sim.player.yaw, 0.0));
            r.neighbour = Some(Neighbour { at: feet + back * d.far, age: 0.0 });
        }
    }
}
