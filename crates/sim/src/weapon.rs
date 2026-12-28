//! Attacks. Every weapon is described in `data/weapons`, there is no code for a single weapon here.

use crate::data::{Attack, Data, Shape, Stat, Weapon};
use crate::enemy::Enemy;
use crate::player::Input;
use crate::world::{Event, Hurt, Sim};
use crate::{DT, Rng, look_dir};
use glam::Vec3;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Arms {
    pub weapon: String,
    /// Shots left before a reload.
    pub loaded: u32,
    pub cooldown: f32,
    /// Time left until the attack that was started hits. The bool is the second attack.
    pub windup: Option<(f32, bool)>,
    pub reloading: f32,
    pub since_attack: f32,
    pub since_second: f32,
    /// The enemy on the end of the weapon.
    pub holding: Option<u32>,
    pub held_for: f32,
    /// Seconds left to reach the one you're flying at.
    pub meeting: f32,
    /// Already hopped off the floor since the last landing.
    pub hopped: bool,
    /// Whatever hits right now comes from the second attack.
    pub(crate) now_second: bool,
    /// How many the one circling you has hit, and where on the circle they are.
    pub turns: u32,
    /// How many first attacks have started, so the picture knows which hand it is: an odd number is the right one.
    pub fist: u32,
    /// For a weapon whose first attack is a row: which blow comes next, which one it was last, and how long nothing came.
    pub next: usize,
    pub blow: usize,
    pub idle: f32,
    pub around: f32,
    pub(crate) want: [f32; 2],
    /// The Tailwhip's sweep, while it is going around.
    pub tail: Option<Tail>,
    /// Loose Screw: how many turns out the screw is, 0 to 7. The eighth goes off in your face.
    pub screw: u32,
    /// Only for a gun with a cylinder.
    pub six: crate::revolver::Six,
}

/// The Tailwhip going around you as you turn.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Tail {
    /// Where the first crack pointed, where the sweep has reached, and how long since the attack began.
    pub from: f32,
    pub last: f32,
    pub age: f32,
    pub delay: f32,
    /// The next part of the turn has to be swept. No hit before the crack lands.
    pub armed: bool,
    pub range: f32,
    pub damage: f32,
    pub push: f32,
    pub lift: f32,
    pub sweet_from: Option<f32>,
    pub sweet_damage: f32,
    pub close_until: f32,
    pub close_damage: f32,
    pub snap: f32,
    pub snap_damage: f32,
    pub thickness: f32,
    pub hit: Vec<u32>,
}

impl Arms {
    pub fn new(weapon: &str, data: &Data) -> Self {
        Arms {
            weapon: weapon.into(),
            loaded: data.weapons.get(weapon).map_or(0, |w| w.magazine),
            cooldown: 0.0,
            windup: None,
            reloading: 0.0,
            since_attack: 9.0,
            since_second: 9.0,
            holding: None,
            held_for: 0.0,
            meeting: 0.0,
            hopped: false,
            now_second: false,
            turns: 0,
            fist: 0,
            next: 0,
            blow: 0,
            idle: 9.0,
            around: 0.0,
            want: [9.0; 2],
            tail: None,
            screw: 0,
            six: Default::default(),
        }
    }

    /// The attack button counts as pressed just now, or not at all.
    pub(crate) fn wants_attack(&mut self, yes: bool) {
        self.want[0] = if yes { 0.0 } else { 9.0 };
    }

    /// What stays of a weapon while it's on your back: its shells and its cooldown. A reload has to start again.
    pub fn put_away(mut self, data: &Data) -> Self {
        let fresh = Arms::new(&self.weapon, data);
        self = Arms { loaded: self.loaded.min(fresh.loaded), cooldown: self.cooldown, hopped: self.hopped, screw: self.screw, ..fresh };
        self
    }
}

/// A weapon with the second attack that was chosen for it.
pub fn chosen(data: &Data, seconds: &std::collections::BTreeMap<String, String>, weapon: &str) -> Option<Weapon> {
    let mut w = data.weapons.get(weapon)?.clone();
    if let Some(a) = seconds.get(weapon).and_then(|s| w.others.get(s)) {
        w.second = Some(a.clone());
    }
    Some(w)
}

/// What the second attack is called that a weapon has now.
pub fn second_name<'a>(data: &'a Data, seconds: &'a std::collections::BTreeMap<String, String>, weapon: &str) -> Option<&'a str> {
    let w = data.weapons.get(weapon)?;
    let other = seconds.get(weapon).filter(|s| w.others.contains_key(*s));
    Some(other.unwrap_or(&w.second_name)).filter(|_| w.second.is_some()).map(String::as_str)
}

/// A press this many seconds too early still counts, for a gun where every shot has its own.
const EARLY: f32 = 0.25;

/// Runs the weapon for one step. `pressed` holds the buttons that went down just now.
pub fn step(sim: &mut Sim, input: &Input, pressed: u8) {
    let data = sim.data.clone();
    let Some(w) = sim.weapon().cloned() else { return };
    let w = &w;
    let rate = sim.run.as_ref().map_or(1.0, |r| r.rate(&data));
    let quick = sim.run.as_ref().is_some_and(|r| r.has(Stat::Handling)) && sim.player.sliding;
    let free = sim.run.as_ref().is_some_and(|r| r.has(Stat::Capacity)) && sim.rng.unit() < 0.1;
    let grace = data.movement.slide.hold_grace;
    let landed = sim.player.on_ground;
    tail_step(sim, &data);
    let a = &mut sim.arms;
    a.now_second = false;
    a.hopped &= !landed;
    a.idle = if a.cooldown > 0.0 { 0.0 } else { (a.idle + DT).min(9.0) };
    a.cooldown = (a.cooldown - DT).max(0.0);
    a.since_attack = (a.since_attack + DT).min(9.0);
    a.since_second = (a.since_second + DT).min(9.0);
    for (i, b) in [Input::ATTACK, Input::SECOND].into_iter().enumerate() {
        // The second attack needs a new press each time, and so does a gun with `each`. Other first attacks repeat while held.
        let on = if i == 0 && !w.attack.each { input.has(b) } else { pressed & b != 0 };
        a.want[i] = if on { 0.0 } else { (a.want[i] + DT).min(9.0) };
    }

    let part = |id: &str| sim.run.as_ref().is_some_and(|r| r.part(id));
    let sewn = |id: &str| sim.run.as_ref().is_some_and(|r| r.stitched(id));
    let (full, hang, last) = (sewn("full_pockets"), sewn("hang_time"), sewn("last_shell"));
    let (seat, top, skid) = (part("ejector_seat"), part("spinning_top"), part("skid_plate"));
    let mut bursts = false;
    let (twirls, sealed) = (crate::revolver::twirls(sim, input), crate::revolver::sealed(sim));
    let a = &mut sim.arms;
    if a.reloading > 0.0 {
        if hang && !landed && !sim.player.slamming {
            sim.player.vel.y = sim.player.vel.y.max(-1.2);
        }
        let soles = sim.player.sliding && sim.run.as_ref().is_some_and(|r| r.item("greased_soles"));
        a.reloading -= if quick { 9.0 } else if soles { DT / crate::items::much(&data, "greased_soles", 2).max(0.1) } else { DT };
        if w.by_one > 0.0 {
            // How many still have to go in after this moment.
            let missing = (a.reloading.max(0.0) / w.by_one).ceil() as u32;
            let there = w.magazine.saturating_sub(missing);
            if there > a.loaded && a.reloading > 0.0 {
                a.loaded = there;
                sim.events.push(Event::Loaded);
            }
            // Shooting closes it, with what's in there.
            if a.loaded > 0 && pressed & Input::ATTACK != 0 && a.reloading > 0.0 {
                a.reloading = 0.0;
                sim.events.push(Event::Closed);
            }
        }
        if a.reloading <= 0.0 && !matches!(sim.events.last(), Some(Event::Closed)) {
            a.reloading = 0.0;
            a.loaded = w.magazine;
            a.screw = 0;
            if let Some(r) = sim.run.as_mut().filter(|_| full) {
                r.twice = true;
            }
            sim.events.push(Event::Reloaded);
        }
    } else if w.reloads()
        && !twirls
        && !sealed
        && a.windup.is_none()
        && a.six.pick.is_none()
        && a.six.fan.is_none()
        && (a.loaded == 0 || pressed & Input::RELOAD != 0 && a.loaded < w.magazine)
    {
        a.reloading = w.reload + w.by_one * (w.magazine - a.loaded.min(w.magazine)) as f32;
        bursts = last && a.loaded == 0;
        if seat && !landed {
            sim.player.vel.y = sim.player.vel.y.max(8.5);
            sim.player.slamming = false;
        }
        sim.events.push(Event::Reloading);
    }
    if bursts {
        let at = sim.player.middle(&data.movement);
        crate::run::blast(sim, at, 4.5, 24.0);
    }

    if sim.arms.meeting > 0.0 {
        meet(sim, &data);
        return;
    }
    if sim.arms.holding.is_some() {
        hold(sim, &data, input.has(Input::SECOND));
        return;
    }

    if crate::revolver::step(sim, &data, w, input, pressed) {
        return;
    }

    if top && !landed && input.has(Input::ATTACK) && !sim.player.slamming {
        spin(sim, &data, &w.attack, rate);
        return;
    }

    let beggar = sim.run.as_ref().map_or(1.0, |r| if r.gear.reloads() { 1.0 } else { 1.0 + r.power("beggar") });
    let a = &mut sim.arms;
    if let Some((left, second)) = a.windup {
        let left = left - DT;
        if left > 0.0 {
            a.windup = Some((left, second));
            return;
        }
        a.windup = None;
        let first = w.blow(a.blow);
        let def = if second { w.second.as_ref() } else { Some(&first) };
        if let Some(def) = def {
            strike(sim, &data, def, second);
        }
        return;
    }
    if a.cooldown > 0.0 {
        return;
    }
    if a.idle > w.row_ends {
        a.next = 0;
    }
    let first = w.blow(a.next);
    for second in [false, true] {
        let Some(def) = (if second { w.second.as_ref() } else { Some(&first) }) else { continue };
        // Those two are held, and have their own way.
        if second && (def.aims > 0.0 || def.finds > 0.0) {
            continue;
        }
        // Something that needs no shells can be done while the other hand loads.
        let busy = a.reloading > 0.0 && (def.cost > 0 || !second);
        if busy || a.want[second as usize] > if def.each { EARLY } else { grace } || (w.magazine > 0 && a.loaded < def.cost.min(w.magazine)) {
            continue;
        }
        a.want[second as usize] = 9.0;
        a.loaded -= if free { 0 } else { def.cost.min(a.loaded) };
        let normal = def.cooldown / rate;
        a.cooldown = if second { normal / beggar } else { normal };
        a.windup = Some((def.windup, second));
        if second {
            a.since_second = 0.0;
        } else {
            a.since_attack = 0.0;
        }
        sim.events.push(Event::Attack { second });
        if second {
            // Whoever is caught is waited for when you let go.
            if def.shape != Shape::Grab {
                let cooled = normal / beggar;
                sim.arms.cooldown = crate::items::wait(sim, cooled);
            }
            crate::items::used_second(sim);
        }
        if !second {
            let tailwhip = sim.run.as_ref().is_some_and(|r| r.part("tailwhip"));
            let a = &mut sim.arms;
            a.fist += 1;
            a.blow = a.next;
            a.next = if w.row.is_empty() { 0 } else { (a.next + 1) % w.row.len() };
            if tailwhip {
                a.tail = Some(Tail {
                    from: sim.player.yaw,
                    last: sim.player.yaw,
                    age: 0.0,
                    delay: def.windup,
                    armed: false,
                    range: def.range,
                    damage: def.damage,
                    push: def.push,
                    lift: def.lift,
                    sweet_from: def.sweet_from,
                    sweet_damage: def.sweet_damage,
                    close_until: def.close_until,
                    close_damage: def.close_damage,
                    snap: def.snap,
                    snap_damage: def.snap_damage,
                    thickness: def.thickness,
                    hit: vec![],
                });
            }
            step_in(sim, &data, def);
            if skid && sim.player.sliding && sim.player.on_ground {
                let m = sim.movement().clone();
                sim.player.gain(3.0, &m);
            }
            if let Some(r) = &mut sim.run {
                r.since_row = 0.0;
                if w.magazine > 0 {
                    r.row += 1;
                }
            }
        }
        if def.windup <= 0.0 {
            sim.arms.windup = None;
            strike(sim, &data, def, second);
        }
        return;
    }
}

/// How fast you jump up to somebody at most, in m/s, and how much of that is left going up after the blow.
const LEAP: f32 = 24.0;
const HANGS: f32 = 6.0;

/// Somebody threw them, and they haven't come down.
fn flies(e: &crate::enemy::Enemy) -> bool {
    e.thrown && !e.on_ground
}

/// Somebody is just too far away, right in front of you: you go to them with the blow.
fn step_in(sim: &mut Sim, data: &Data, def: &Attack) {
    if def.steps_in <= 0.0 {
        return;
    }
    let (eye, look) = (sim.player.eye(&data.movement), sim.player.look());
    let near = sim.enemies.iter().filter(|e| e.alive() && !e.calm()).filter_map(|e| {
        let d = &data.enemies[&e.kind];
        let to = e.middle(d) - eye;
        let far = to.length() - d.width * 0.5;
        let more = if flies(e) { def.leaps.max(1.3) } else { 1.3 };
        (far > def.range * 0.55 && far < def.range + more && to.dot(look) > to.length() * 0.86 && sim.solid.ray(eye, to.normalize_or_zero(), to.length()).1.is_none()).then_some((far, to, flies(e)))
    });
    let Some((far, to, up)) = near.min_by(|a, b| a.0.total_cmp(&b.0)) else { return };
    if up && def.leaps > 0.0 {
        // Up to them, and there when the blow lands.
        let fast = ((far - def.range * 0.6) / def.windup.max(0.07)).clamp(7.0, LEAP);
        let dir = to.normalize_or_zero();
        let more = fast - sim.player.vel.dot(dir);
        if more > 0.0 {
            sim.player.vel += dir * more;
            sim.player.on_ground &= sim.player.vel.y <= 0.0;
        }
        return;
    }
    let dir = crate::player::flat(to).normalize_or_zero();
    let more = def.steps_in - sim.player.vel.dot(dir);
    if more > 0.0 {
        sim.player.vel += dir * more;
    }
}

/// Around and around, for as long as you hold it in the air.
fn spin(sim: &mut Sim, data: &Data, def: &Attack, rate: f32) {
    sim.player.vel.y = sim.player.vel.y.max(-3.0);
    if sim.arms.cooldown > 0.0 {
        return;
    }
    sim.arms.cooldown = 0.26 / rate;
    sim.arms.since_attack = 0.0;
    let at = sim.player.middle(&data.movement);
    sim.events.push(Event::Spin { at });
    let wide = def.range * 0.55;
    let near: Vec<(u32, Vec3)> = sim
        .enemies
        .iter()
        .filter(|e| e.alive() && !e.grabbed)
        .map(|e| (e.id, e.middle(&data.enemies[&e.kind]) - at))
        .filter(|(_, to)| to.length() < wide && sim.solid.ray(at, to.normalize_or_zero(), to.length()).1.is_none())
        .collect();
    for (id, to) in near {
        let (damage, crit) = crate::run::worth(sim, id, def.damage * 0.6);
        let push = crate::player::flat(to).normalize_or_zero() * def.push + Vec3::Y * def.lift;
        sim.hurt(id, Hurt { damage, push, sweet: false, crit, knock: false, crash: false, burn: false });
    }
}

/// What parts do to an attack at this moment.
fn moved(sim: &mut Sim, data: &Data, def: &Attack) -> Attack {
    let mut d = def.clone();
    let speed = sim.player.speed();
    let Some(r) = &mut sim.run else { return d };
    if r.part("bell_cord") {
        let n = r.row.min(10) as f32;
        d.damage *= 1.0 + 0.07 * n;
        d.push *= 1.0 + 0.2 * n;
    }
    if r.part("faster_than_sound") && speed > 16.0 && r.since_bang > 4.0 {
        r.since_bang = 0.0;
        let at = sim.player.pos;
        for e in sim.enemies.iter_mut().filter(|e| e.alive() && data.enemies[&e.kind].attack.is_some()) {
            e.act = crate::enemy::Act::Rest(1.3);
        }
        sim.events.push(Event::Bang { at });
    }
    d
}

/// Eight hits in a row: the tune is done, the big bell rings, and everyone near you stops for a second.
const BELL_NOTES: u32 = 8;
const BELL_NEAR: f32 = 8.0;
const BELL_STILL: f32 = 1.0;

/// One hit of the Bell Cord: it still hurts more and now rings the next note of the song. A miss starts again.
pub(crate) fn bell_hit(sim: &mut Sim, _data: &Data, hit: bool) {
    let Some(note) = (|| {
        let r = sim.run.as_mut().filter(|r| r.part("bell_cord"))?;
        if !hit {
            (r.row, r.since_row) = (0, 0.0);
            return None;
        }
        let note = r.row.min(BELL_NOTES - 1);
        r.since_row = 0.0;
        if r.row + 1 >= BELL_NOTES {
            r.row = 0;
        } else {
            r.row += 1;
        }
        Some(note)
    })() else {
        return;
    };
    sim.events.push(Event::BellNote { note });
    if note + 1 < BELL_NOTES {
        return;
    }
    let me = sim.player.pos;
    sim.events.push(Event::Bell { at: me + Vec3::Y * 0.5 });
    for e in sim.enemies.iter_mut().filter(|e| e.alive() && !e.grabbed && e.pos.distance(me) <= BELL_NEAR) {
        e.still = BELL_STILL;
        e.act = crate::enemy::Act::Rest(BELL_STILL);
    }
}

/// How long the Tailwhip keeps sweeping after the crack lands.
const TAIL_TIME: f32 = 0.24;

/// The Tailwhip follows your turn: everyone in the arc you swept gets hit once.
fn tail_step(sim: &mut Sim, data: &Data) {
    let Some(mut t) = sim.arms.tail.clone() else { return };
    t.age += DT;
    if !t.armed || t.age < t.delay {
        if t.age > t.delay + TAIL_TIME + 1.0 {
            sim.arms.tail = None;
        } else if let Some(x) = &mut sim.arms.tail {
            x.age = t.age;
        }
        return;
    }
    if t.age > t.delay + TAIL_TIME {
        if t.hit.is_empty() {
            bell_hit(sim, data, false);
        }
        sim.arms.tail = None;
        return;
    }
    let eye = sim.player.eye(&data.movement);
    let from = t.last;
    let to = sim.player.yaw;
    let delta = crate::angle_diff(to, from);
    if delta.abs() > 0.002 {
        sim.events.push(Event::Tail { from, to, range: t.range });
    }
    let mut found: Vec<(u32, Vec3, f32)> = vec![];
    for e in sim.enemies.iter().filter(|e| e.alive() && !e.grabbed && !t.hit.contains(&e.id)) {
        let d = &data.enemies[&e.kind];
        let mid = e.middle(d);
        let off = mid - eye;
        let dist = off.length();
        if dist > t.range + d.width * 0.5 {
            continue;
        }
        let flat_off = crate::player::flat(off);
        let len = flat_off.length();
        if len < 0.05 {
            continue;
        }
        let ang = crate::angles_to(flat_off).0;
        let rel = crate::angle_diff(ang, from);
        let tol = libm::atan2f((d.width * 0.5 + t.thickness).max(0.0), len.max(0.2));
        let inside = if delta >= 0.0 { rel >= -tol && rel <= delta + tol } else { rel <= tol && rel >= delta - tol };
        if !inside || sim.solid.ray(eye, off.normalize_or_zero(), dist).1.is_some() {
            continue;
        }
        found.push((e.id, mid, dist));
    }
    let def = Attack {
        range: t.range,
        sweet_from: t.sweet_from,
        sweet_damage: t.sweet_damage,
        close_until: t.close_until,
        close_damage: t.close_damage,
        snap: t.snap,
        snap_damage: t.snap_damage,
        ..Default::default()
    };
    let was_empty = t.hit.is_empty();
    let mut snapped = vec![];
    for (id, mid, dist) in found {
        let (k, sweet) = strength(&def, dist);
        let (damage, crit) = crate::run::worth(sim, id, t.damage * k);
        let dir = crate::player::flat(mid - eye).normalize_or_zero();
        let push = dir * t.push + Vec3::Y * t.lift;
        sim.hurt(id, Hurt { damage, push, sweet, crit, knock: false, crash: false, burn: false });
        t.hit.push(id);
        if sweet && t.snap > 0.0 {
            snapped.push(mid);
        }
    }
    if !snapped.is_empty() {
        snap(sim, data, &Attack { damage: t.damage, push: t.push, lift: t.lift, snap: t.snap, snap_damage: t.snap_damage, ..def }, &t.hit, &snapped);
    }
    if was_empty && !t.hit.is_empty() {
        crate::items::landed(sim);
        bell_hit(sim, data, true);
    }
    t.last = to;
    sim.arms.tail = Some(t);
}

/// Fish Hooks tear out together once you get this far away from any of them.
const HOOK_REACH: f32 = 6.0;

/// Fish Hooks stay in until you get away; then all of them tear out at once, harder the faster you go.
pub(crate) fn hooks(sim: &mut Sim) {
    let me = sim.player.pos;
    let hooked: Vec<(u32, f32)> = sim.enemies.iter().filter(|e| e.alive() && e.hooked.is_some()).map(|e| (e.id, e.hooked.unwrap_or(0.0))).collect();
    for e in sim.enemies.iter_mut().filter(|e| !e.alive() && e.hooked.is_some()) {
        e.hooked = None;
    }
    if hooked.is_empty() {
        return;
    }
    let far = hooked.iter().any(|(id, _)| sim.enemy(*id).is_some_and(|e| e.pos.distance(me) >= HOOK_REACH));
    if !far {
        return;
    }
    let speed = sim.player.speed();
    let scale = (0.45 + 0.10 * speed).min(2.8);
    let data = sim.data.clone();
    for (id, base) in hooked {
        if let Some(e) = sim.enemy_mut(id) {
            e.hooked = None;
        }
        let Some(e) = sim.enemy(id) else { continue };
        let at = e.middle(&data.enemies[&e.kind]);
        let push = crate::player::flat(me - e.pos).normalize_or_zero() * 5.0 + Vec3::Y * 1.5;
        sim.events.push(Event::Torn { enemy: id, at });
        sim.hurt(id, Hurt { damage: base * scale, push, sweet: false, crit: false, knock: false, crash: false, burn: false });
    }
}

/// How many times harder something hits because you're fast. Falling counts too.
pub fn run_up(sim: &Sim, def: &Attack) -> f32 {
    1.0 + (def.run_up * (sim.player.vel.length() - 8.0)).clamp(0.0, def.run_up_most)
}

pub(crate) fn strike(sim: &mut Sim, data: &Data, def: &Attack, second: bool) {
    sim.arms.now_second = second;
    let before = sim.events.len();
    let def = &crate::revolver::ready(sim, def, second);
    blow(sim, data, def, second);
    if sim.events[before..].iter().any(|e| matches!(e, Event::Hit { .. } | Event::Caught { .. })) {
        crate::items::landed(sim);
        crate::items::close_hit(sim);
        if second && short(sim) && sim.arms.loaded == 0 {
            // The only way a shell gets in. And the shot may follow at once.
            sim.arms.loaded = 1;
            sim.arms.cooldown = sim.arms.cooldown.min(0.16);
            sim.events.push(Event::Loaded);
        }
    }
}

/// The sawn-off one with a single shell.
pub(crate) fn short(sim: &Sim) -> bool {
    sim.run.as_ref().is_some_and(|r| r.weapon == sim.arms.weapon && r.part("short_goodbye"))
}

fn blow(sim: &mut Sim, data: &Data, def: &Attack, second: bool) {
    let k = run_up(sim, def);
    let def = Attack { damage: def.damage * k, blast_damage: def.blast_damage * k, range: def.range * (1.0 + (k - 1.0) * 0.2), ..def.clone() };
    if second {
        return hit(sim, data, &def, second);
    }
    let part = |sim: &Sim, id: &str| sim.run.as_ref().is_some_and(|r| r.part(id));
    let mut def = def;
    if part(sim, "loose_screw") {
        let turns = sim.arms.screw + 1;
        if turns >= 8 {
            sim.arms.screw = 0;
            let eye = sim.player.eye(&data.movement);
            let look = sim.player.look();
            let from = sim.player.pos + crate::player::flat(look);
            sim.events.push(Event::Burst { at: eye + look * 0.8, wide: 1.1, yours: false });
            sim.events.push(Event::Bang { at: eye });
            let back = crate::player::flat(-look).normalize_or_zero();
            sim.player.push(back * 11.0 + Vec3::Y * 4.0, 22.0);
            sim.player.on_ground = false;
            sim.harm_spare(12.0, from);
            return;
        }
        sim.arms.screw = turns;
        // The first turn is one times as hard, and the seventh is two and a half times.
        def.damage *= 1.0 + 1.5 * ((turns - 1) as f32 / 6.0).min(1.0);
    }
    let def = moved(sim, data, &def);
    if part(sim, "brass_horn") {
        // A gust that also turns balls of fire around.
        let gust = Attack { shape: Shape::Cone, angle: 100.0, range: 5.0, push: 13.0, lift: 4.0, returns: 24.0, ..Default::default() };
        hit(sim, data, &gust, false);
    }
    if crate::heavy::swing(sim, &def) {
        sim.arms.tail = None;
        return;
    }
    if part(sim, "tailwhip") {
        let (eye, look) = (sim.player.eye(&data.movement), sim.player.look());
        let (reach, wall) = sim.solid.ray(eye, look, def.range);
        sim.events.push(Event::Line { from: eye, to: eye + look * reach, wall: wall.map(|h| h.n), enemy: false, second: false });
        crate::boss::bat(sim, eye, look, def.range, 2.2);
        if let Some(t) = &mut sim.arms.tail {
            t.armed = true;
            (t.range, t.damage, t.push, t.lift) = (def.range, def.damage, def.push, def.lift);
            (t.sweet_from, t.sweet_damage) = (def.sweet_from, def.sweet_damage);
            (t.close_until, t.close_damage) = (def.close_until, def.close_damage);
            (t.snap, t.snap_damage, t.thickness) = (def.snap, def.snap_damage, def.thickness);
        }
        return;
    }
    hit(sim, data, &def, false);
    if sim.run.as_mut().is_some_and(|r| std::mem::take(&mut r.twice)) {
        hit(sim, data, &def, false);
    }
}

fn hit(sim: &mut Sim, data: &Data, def: &Attack, second: bool) {
    let eye = sim.player.eye(&data.movement);
    let look = sim.player.look();
    // Balls that go home when you hit them, with anything you have.
    let (reach, wide) = match def.shape {
        Shape::Line => (def.range, 1.1),
        Shape::Cone => (def.range, 2.2),
        Shape::Grab => (def.range, 1.1),
        Shape::Ring => (def.range * 0.5, 3.0),
    };
    crate::boss::bat(sim, eye, look, reach, wide);
    match def.shape {
        Shape::Line => line(sim, data, def, second, eye, look),
        Shape::Cone => {
            let cos = libm::cosf((def.angle * 0.5).to_radians());
            let mut hits: Vec<(u32, f32, f32)> = sim
                .enemies
                .iter()
                .filter(|e| e.alive())
                .filter_map(|e| {
                    let d = &data.enemies[&e.kind];
                    let to = e.middle(d) - eye;
                    let l = to.length();
                    let more = if flies(e) { def.leaps * 0.5 } else { 0.0 };
                    (l < def.range + more + d.width * 0.5
                        && (l < 1.0 || to.dot(look) / l > cos)
                        && sim.solid.ray(eye, to / l.max(0.01), l).1.is_none())
                    .then(|| (e.id, l, to.dot(look) / l.max(0.01)))
                })
                .collect();
            // Those closest to where you look, then those nearest.
            hits.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.1.total_cmp(&b.1)).then(a.0.cmp(&b.0)));
            if def.most > 0 {
                hits.truncate(def.most as usize);
            }
            let bowls = sim.run.as_ref().is_some_and(|r| r.has(Stat::Shove));
            let strong = sim.run.as_ref().map_or(1.0, |r| crate::items::throw_power(data, r));
            // With a run-up it kicks harder.
            let mine = def.own_speed * sim.player.vel.dot(look).max(0.0);
            // Only after jumping up to somebody, so a big bounce of your own stays as high as it is.
            if def.leaps > 0.0 && !second && hits.iter().any(|h| sim.enemy(h.0).is_some_and(flies)) {
                sim.player.vel.y = sim.player.vel.y.min(HANGS);
            }
            let me = sim.player.clone();
            for (id, _, _) in hits {
                let aloft = def.air_push > 0.0 && sim.enemy(id).is_some_and(|e| !e.on_ground);
                let left = Vec3::new(look.z, 0.0, -look.x).normalize_or_zero();
                let out = (look + left * def.across).normalize_or(look);
                let mut push = (out * (def.push + mine) + Vec3::Y * def.lift) * if aloft && def.lift >= 0.0 { def.air_push } else { 1.0 } * strong;
                let (damage, crit) = crate::run::worth(sim, id, def.damage * air(sim, def, id));
                let stays = sim.enemy(id).is_some_and(|e| data.enemies[&e.kind].lasts());
                let mut knock = true;
                if let Some(e) = sim.enemy_mut(id).filter(|_| !stays) {
                    if e.keeps(&data.enemies[&e.kind], def.topples) {
                        // Still on their feet: only a step back.
                        (knock, push) = (false, crate::player::flat(push) * 0.6);
                    } else if def.flings || aloft && def.lift < 0.0 {
                        e.vel = Vec3::ZERO;
                        if def.above > 0.0 {
                            // Over you, also when you're in the air and they aren't. Heavy ones only just.
                            let g = data.movement.air.gravity;
                            let weight = data.enemies[&e.kind].weight;
                            let top = me.pos.y + me.vel.y.max(0.0).powi(2) / (2.0 * g) + def.above / weight.max(1.0);
                            push.y = push.y.max((2.0 * g * (top - e.pos.y).max(0.0)).sqrt() * weight);
                        }
                        e.down = e.down.max(1.3);
                        e.fling();
                        e.loads = def.loads;
                    } else if def.topples > 2.0 {
                        e.down = e.down.max(1.8);
                    }
                }
                sim.hurt(id, Hurt { damage, push, sweet: false, crit, knock, crash: false, burn: false });
                bowl(sim, id, bowls);
            }
            if def.returns > 0.0 {
                let mut back = vec![];
                for b in sim.balls.iter_mut().filter(|b| !b.yours) {
                    let to = b.at - eye;
                    if to.length() < def.range + 0.8 && to.dot(look) > to.length() * cos {
                        (b.vel, b.yours, b.age) = (look * def.returns + Vec3::Y * 1.5, true, 0.0);
                        back.push(b.at);
                    }
                }
                sim.events.extend(back.into_iter().map(|at| Event::Returned { at }));
            }
        }
        Shape::Ring => {}
        Shape::Grab => {
            let (reach, _) = sim.solid.ray(eye, look, def.range);
            let found = targets_on_line(&sim.enemies, data, eye, look, reach, def.thickness);
            let end = found.first().map_or(reach, |f| f.1);
            sim.events.push(Event::Line { from: eye, to: eye + look * end, wall: None, enemy: !found.is_empty(), second });
            let fixed = |id: u32| sim.enemy(id).is_some_and(|e| data.enemies[&e.kind].stays());
            if let Some(&(id, far)) = found.first().filter(|f| fixed(f.0)) {
                // They don't come to you, so you go to them.
                let speed = (far * 2.6).clamp(12.0, 24.0);
                let lift = 1.5 + far * 0.55;
                sim.player.vel = look * speed + Vec3::Y * lift;
                sim.player.on_ground = false;
                (sim.player.sliding, sim.player.slamming) = (false, false);
                sim.events.push(Event::Hauled { enemy: id, at: eye + look * far });
            } else if let Some(&(id, _)) = found.first() {
                sim.arms.holding = Some(id);
                sim.arms.held_for = 0.0;
                if let Some(e) = sim.enemy_mut(id) {
                    e.grabbed = true;
                    e.second = true;
                    // Whatever threw it before doesn't count any more.
                    (e.thrown, e.thrown_least, e.crash, e.stuck) = (false, 0.0, 0.0, 0.0);
                    e.vel = Vec3::ZERO;
                }
                (sim.arms.turns, sim.arms.around) = (0, 0.0);
                sim.events.push(Event::Caught { enemy: id });
                if def.meet > 0.0 {
                    sim.arms.meeting = 0.9;
                }
            }
        }
    }
    if def.shape == Shape::Ring {
        ring(sim, data, def);
    }
    if def.recoil > 0.0 && !second && short(sim) && sim.player.on_ground {
        // It also takes you off your feet.
        let back = crate::player::flat(-look).normalize_or_zero();
        sim.player.push(back * def.recoil * 0.7 + Vec3::Y * 4.5, def.recoil_cap);
        sim.player.on_ground = false;
    } else if def.recoil > 0.0 && !sim.player.on_ground {
        sim.player.push(-look * def.recoil, def.recoil_cap);
    }
}

/// Straight lines from here, that way: the whip, bullets and pellets.
pub(crate) fn line(sim: &mut Sim, data: &Data, def: &Attack, second: bool, eye: Vec3, look: Vec3) {
    let before = sim.events.len();
    let mut hits: Vec<(u32, f32, bool, f32, bool)> = vec![];
    // Whom each of two barrels hit, and if that was where they meet.
    let mut barrels: Vec<(u32, u8, bool)> = vec![];
    let n = def.pellets.max(1);
    for i in 0..n {
        let (from, dir) = if def.apart > 0.0 {
            let (from, aim) = barrel(def, &sim.solid, eye, look, i);
            (from, spread(aim, def.spread, &mut sim.rng))
        } else {
            let mut dir = spread(look, def.spread, &mut sim.rng);
            if def.fan > 0.0 && n > 1 {
                let (yaw, pitch) = crate::angles_to(look);
                dir = look_dir(yaw + (i as f32 / (n - 1) as f32 - 0.5) * def.fan.to_radians(), pitch);
            }
            (eye, dir)
        };
        let (reach, wall) = sim.solid.ray(from, dir, def.range);
        let mut found = targets_on_line(&sim.enemies, data, from, dir, reach, def.thickness);
        if !def.pierce {
            found.truncate(1);
        }
        let end = if def.pierce { reach } else { found.first().map_or(reach, |f| f.1) };
        sim.events.push(Event::Line {
            from,
            to: from + dir * end,
            wall: wall.filter(|_| end == reach).map(|h| h.n),
            enemy: !found.is_empty(),
            second,
        });
        if def.floor_hop > 0.0
            && !sim.arms.hopped
            && !sim.player.on_ground
            && sim.player.vel.y < 0.0
            && wall.is_some_and(|h| h.n.y > 0.6)
        {
            sim.player.vel.y = def.floor_hop;
            sim.player.slamming = false;
            sim.arms.hopped = true;
            sim.events.push(Event::FloorHop);
        }
        for (n, (id, dist)) in found.into_iter().enumerate() {
            let (k, sweet) = strength(def, dist);
            let (more, head) = crate::revolver::along(sim, data, def, id, eye, dir, dist, n);
            let (k, sweet) = (k * more, sweet | head);
            let glass = crate::revolver::glass_on(sim, id, from, dir);
            let damage = def.damage * k * if glass { crate::revolver::GLASS_DAMAGE } else { 1.0 };
            if def.apart > 0.0 {
                let ahead = (from + dir * dist - eye).dot(look);
                barrels.push((id, 1 << (i & 1), together(def, ahead)));
            }
            match hits.iter_mut().find(|h| h.0 == id) {
                Some(h) => {
                    h.1 += damage;
                    h.2 |= sweet;
                    h.3 += k;
                    h.4 |= glass;
                }
                None => hits.push((id, damage, sweet, k, glass)),
            }
        }
    }
    let pulls = sim.run.as_ref().is_some_and(|r| r.has(Stat::Reach));
    let bowls = sim.run.as_ref().is_some_and(|r| r.has(Stat::Shove));
    let hurt: Vec<u32> = hits.iter().map(|h| h.0).collect();
    let part = |id: &str| !second && sim.run.as_ref().is_some_and(|r| r.part(id));
    let (hooks, choke) = (part("fish_hooks"), part("reverse_choke"));
    bell_hit(sim, data, !hurt.is_empty());
    if choke && !hurt.is_empty() {
        sim.player.push(look * 13.0, 22.0);
        sim.player.slamming = false;
    }
    let mut snapped = vec![];
    for (id, damage, sweet, k, glass) in hits {
        let both = barrels.iter().filter(|b| b.0 == id && b.2).fold(0, |all, b| all | b.1) == 3;
        let (damage, sweet) = if both { (damage * def.meets_damage, true) } else { (damage, sweet) };
        let force = k / def.pellets.max(1) as f32;
        let damage = damage * air(sim, def, id);
        if crate::revolver::sure_crit(sim, def, second)
            && let Some(r) = &mut sim.run
        {
            r.sure_crit = true;
        }
        let (damage, crit) = crate::run::worth(sim, id, damage);
        let damage = crate::revolver::hand(sim, data, id, damage);
        if hooks && let Some(e) = sim.enemy_mut(id) {
            e.hooked = Some(damage);
        }
        let mut push = look * def.push * force + Vec3::Y * def.lift * force;
        if pulls && sim.enemy(id).is_some_and(|e| e.pos.distance(eye) > def.range * 0.75) {
            push = Vec3::new(-look.x * 9.0, push.y.max(3.0), -look.z * 9.0);
        }
        sim.hurt(id, Hurt { damage, push, sweet, crit, knock: false, crash: false, burn: false });
        if glass {
            crate::revolver::glass_taken(sim, data, id);
        }
        bowl(sim, id, bowls && force > 0.4);
        if def.fuse > 0.0
            && let Some(e) = sim.enemy_mut(id).filter(|e| e.alive())
        {
            e.fuse = Some((def.fuse, def.blast, def.blast_damage));
            sim.events.push(Event::Lit { enemy: id });
        }
        if sweet && def.snap > 0.0 {
            snapped.extend(sim.enemy(id).map(|e| e.middle(&data.enemies[&e.kind])));
        }
    }
    snap(sim, data, def, &hurt, &snapped);
    // Nobody there: it goes off where it lands.
    if def.fuse > 0.0 && hurt.is_empty() {
        let (reach, wall) = sim.solid.ray(eye, look, def.range);
        if wall.is_some() {
            crate::run::blast(sim, eye + look * (reach - 0.1), def.blast, def.blast_damage);
        }
    }
    crate::revolver::after(sim, data, def, second, eye, look, before);
}

/// The ground shakes: everyone around your feet goes up.
fn ring(sim: &mut Sim, data: &Data, def: &Attack) {
    let feet = sim.player.pos;
    let strong = sim.run.as_ref().map_or(1.0, |r| crate::items::throw_power(data, r));
    sim.events.push(Event::Stomp { at: feet, wide: def.range });
    let near: Vec<(u32, Vec3)> = sim
        .enemies
        .iter()
        .filter(|e| e.alive() && !e.grabbed)
        .map(|e| (e.id, e.pos - feet))
        .filter(|(_, to)| crate::player::flat(*to).length() < def.range && to.y.abs() < 2.6)
        .collect();
    for (id, to) in near {
        let (damage, crit) = crate::run::worth(sim, id, def.damage);
        if let Some(e) = sim.enemy_mut(id) {
            e.vel = Vec3::ZERO;
            e.fling();
        }
        // Nearly the same height for everybody, so they are up there together.
        let weight = data.enemies[&sim.enemy(id).unwrap().kind].weight;
        let push = (crate::player::flat(to).normalize_or_zero() * def.push + Vec3::Y * def.lift) * weight.sqrt() * strong;
        sim.hurt(id, Hurt { damage, push, sweet: false, crit, knock: true, crash: false, burn: false });
        let most = sim.weapon().map_or(0, |w| w.magazine);
        if def.loads > 0 && sim.arms.loaded < most {
            sim.arms.loaded = (sim.arms.loaded + def.loads).min(most);
            sim.events.push(Event::Loaded);
        }
    }
}

/// The end of a line cracks so hard that it also hurts everyone near those it hit there.
fn snap(sim: &mut Sim, data: &Data, def: &Attack, already: &[u32], places: &[Vec3]) {
    let mut done = already.to_vec();
    for &at in places {
        sim.events.push(Event::Snap { at, wide: def.snap });
        let near: Vec<(u32, Vec3)> = sim
            .enemies
            .iter()
            .filter(|e| e.alive() && !done.contains(&e.id))
            .filter_map(|e| {
                let d = &data.enemies[&e.kind];
                let to = e.middle(d) - at;
                (to.length() < def.snap + d.width * 0.5 && sim.solid.ray(at, to.normalize_or_zero(), to.length()).1.is_none()).then_some((e.id, to))
            })
            .collect();
        for (id, to) in near {
            done.push(id);
            let (damage, crit) = crate::run::worth(sim, id, def.damage * def.snap_damage);
            let push = to.normalize_or_zero() * def.push + Vec3::Y * def.lift;
            sim.hurt(id, Hurt { damage, push, sweet: false, crit, knock: false, crash: false, burn: false });
        }
    }
}

/// Somebody pushed hard enough to hurt whoever they fly into.
fn bowl(sim: &mut Sim, id: u32, yes: bool) {
    if let Some(e) = sim.enemy_mut(id).filter(|e| yes && !e.thrown) {
        e.fling();
        e.thrown_least = 20.0;
    }
}

/// How much more a hit is worth on somebody who's flying.
fn air(sim: &Sim, def: &Attack, id: u32) -> f32 {
    if def.air_damage > 0.0 && sim.enemy(id).is_some_and(|e| e.thrown && !e.on_ground) { def.air_damage } else { 1.0 }
}

/// You and the one you caught fly at each other. In the middle they bounce off you and on, the way you look.
fn meet(sim: &mut Sim, data: &Data) {
    sim.arms.meeting -= DT;
    sim.arms.now_second = true;
    let def = sim.weapon().and_then(|w| w.second.clone()).unwrap_or_default();
    let done = |sim: &mut Sim| {
        sim.arms.meeting = 0.0;
        sim.arms.holding = None;
        let cooled = crate::items::second_time(sim, def.cooldown);
        sim.arms.cooldown = crate::items::wait(sim, cooled);
    };
    let Some(id) = sim.arms.holding else { return done(sim) };
    let me = sim.player.middle(&data.movement);
    let look = sim.player.look();
    let Some(e) = sim.enemy(id).filter(|e| e.alive()) else { return done(sim) };
    let kind = &data.enemies[&e.kind];
    let (middle, weight) = (e.middle(kind), kind.weight);
    let to = middle - me;
    let dir = to.normalize_or(look);
    let close = to.length() < 1.9;
    if !close && sim.arms.meeting > 0.0 {
        // The heavier they are, the more of it is you.
        // Those who are too heavy stay where they are, and all of it is you.
        let stays = def.heavy && weight > 1.25;
        let speed = sim.player.vel.dot(dir).max(def.meet * if stays { 1.4 } else { weight.min(1.4) });
        sim.player.vel = dir * speed + Vec3::Y * 0.6;
        sim.player.on_ground = false;
        (sim.player.sliding, sim.player.slamming) = (false, false);
        let e = sim.enemy_mut(id).unwrap();
        e.vel = if stays { Vec3::ZERO } else { -dir * def.meet / weight };
        e.on_ground = false;
        return;
    }
    done(sim);
    let mine = sim.player.vel;
    let harder = run_up(sim, &def);
    let strong = sim.run.as_ref().map_or(1.0, |r| crate::items::throw_power(data, r));
    let e = sim.enemy_mut(id).unwrap();
    e.grabbed = false;
    e.down = 1.4;
    e.on_ground = false;
    e.fling();
    if !close {
        e.vel = Vec3::ZERO;
        return;
    }
    let (yaw, pitch) = crate::angles_to(look);
    let out = look_dir(yaw, pitch.clamp(-0.12, 0.6));
    let hard = (def.push + def.own_speed * mine.length()).min(data.movement.crash.most) * strong;
    e.vel = (out * hard + Vec3::Y * def.lift) / if def.heavy { weight.min(1.0) } else { weight };
    // You keep going, with a hop over whoever is left there.
    let on = crate::player::flat(mine) * 0.8;
    sim.player.vel = Vec3::new(on.x, sim.player.vel.y.max(5.0), on.z);
    sim.events.push(Event::Met { enemy: id, at: middle });
    let (damage, crit) = crate::run::worth(sim, id, def.damage * harder);
    sim.hurt(id, Hurt { damage, push: Vec3::ZERO, sweet: false, crit, knock: true, crash: true, burn: false });
}

/// Whoever hangs on the line knocks over those you swing them into.
fn flail(sim: &mut Sim, data: &Data, def: &Attack, id: u32) {
    let c = &data.movement.crash;
    let grip = sim.run.as_ref().map_or(1.0, |r| crate::items::crash_power(data, r));
    let Some(e) = sim.enemy(id) else { return };
    let kind = &data.enemies[&e.kind];
    let (at, vel, wide) = (e.middle(kind), e.vel - sim.player.vel * 0.3, kind.width);
    let speed = vel.length();
    if speed < c.from {
        return;
    }
    let hits: Vec<(u32, Vec3)> = sim
        .enemies
        .iter()
        .filter(|o| o.id != id && o.alive() && o.since_ram > 0.35)
        .filter(|o| {
            let d = &data.enemies[&o.kind];
            let to = o.middle(d) - at;
            crate::player::flat(to).length() < (wide + d.width) * 0.5 + 0.45 && to.y.abs() < d.height
        })
        .map(|o| (o.id, o.middle(&data.enemies[&o.kind])))
        .collect();
    let dir = crate::player::flat(vel).normalize_or_zero();
    for (other, there) in hits {
        let weight = data.enemies[&sim.enemy(other).unwrap().kind].weight;
        let e = sim.enemy_mut(other).unwrap();
        e.vel = (dir * speed.min(c.most) * 0.9 + Vec3::Y * 4.0) / weight;
        e.on_ground = false;
        e.since_ram = 0.0;
        e.fling();
        e.thrown_hits.push(id);
        sim.events.push(Event::Crash { enemy: id, at: there, speed, into: Some(other) });
        let (damage, crit) = crate::run::worth(sim, other, c.hurts(speed) * def.flail_harder.max(1.0) * grip);
        sim.arms.turns += 1;
        if let Some(e) = sim.enemy_mut(other) {
            e.second = true;
        }
        sim.hurt(other, Hurt { damage, push: Vec3::ZERO, sweet: false, crit, knock: true, crash: true, burn: false });
        // The one you hold only takes a little, so you can go on for a while.
        let back = if def.orbit > 0.0 { 0.03 } else { 0.15 };
        sim.hurt(id, Hurt { damage: c.hurts(speed) * back * grip, push: Vec3::ZERO, sweet: false, crit: false, knock: true, crash: true, burn: false });
    }
}

/// How far to the left of your aim you carry somebody, in metres.
const SIDE: f32 = 0.75;

/// An enemy is on the end of the weapon. It hangs in front of you, and letting go throws it where you look.
fn hold(sim: &mut Sim, data: &Data, button: bool) {
    let Some(id) = sim.arms.holding else { return };
    let def = sim.weapon().and_then(|w| w.second.clone()).unwrap_or_default();
    sim.arms.held_for += DT;
    sim.arms.now_second = true;
    let eye = sim.player.eye(&data.movement);
    let look = sim.player.look();
    let mine = sim.player.vel;
    let harder = run_up(sim, &def);
    let strong = sim.run.as_ref().map_or(1.0, |r| crate::items::throw_power(data, r));
    let circles = def.orbit > 0.0;
    let done = !button || sim.arms.held_for > def.hold || circles && sim.arms.turns >= def.turns;
    let Some(e) = sim.enemy_mut(id).filter(|e| e.alive()) else {
        sim.arms.holding = None;
        return;
    };
    let kind = &data.enemies[&e.kind];
    let middle = e.middle(kind);
    let away = middle - eye;
    if done || away.length() > def.range * 1.6 {
        // Never into the floor, and never straight up.
        let (yaw, pitch) = crate::angles_to(look);
        let dir = look_dir(yaw, pitch.clamp(-0.15, 0.7));
        // `push` already has the cards in it. Running at somebody throws harder than backing off.
        let mut hard = def.push + def.own_speed * mine.dot(dir).max(0.0);
        if def.flail {
            // What they had from swinging goes along.
            hard = hard.max(e.vel.length() * 0.9);
        }
        hard *= strong;
        e.grabbed = false;
        e.vel = (dir * hard + Vec3::Y * def.lift) / kind.weight;
        e.down = 1.4;
        e.on_ground = false;
        e.fling();
        e.loads = def.loads;
        sim.arms.holding = None;
        let cooled = crate::items::second_time(sim, def.cooldown);
        sim.arms.cooldown = crate::items::wait(sim, cooled);
        sim.events.push(Event::Threw { enemy: id });
        let (damage, crit) = crate::run::worth(sim, id, def.damage * harder);
        sim.hurt(id, Hurt { damage, push: Vec3::ZERO, sweet: false, crit, knock: true, crash: false, burn: false });
    } else if circles {
        // Around you, faster the faster you move. Walls stop them, and then they catch up.
        let speed = 15.0 + sim.player.speed() * 0.8;
        sim.arms.around += speed / def.orbit * DT;
        let at = sim.player.yaw + sim.arms.around;
        let goal = sim.player.middle(&data.movement) + look_dir(at, 0.0) * def.orbit;
        let along = look_dir(at + std::f32::consts::FRAC_PI_2, 0.0) * speed;
        let e = sim.enemy_mut(id).unwrap();
        e.vel = ((goal - middle) * 14.0 + along + mine).clamp_length_max(60.0);
        e.on_ground = false;
        flail(sim, data, &def, id);
    } else {
        // Pulled along instead of put there, so walls stop them and a quick turn swings them around.
        let goal = eye + look_dir(sim.player.yaw, sim.player.pitch.clamp(-0.25, 0.6)) * def.reel - Vec3::Y * 0.25;
        // Somebody who takes the hits for you hangs to the left of where you aim, not on it.
        let goal = if def.shield { goal + look_dir(sim.player.yaw + std::f32::consts::FRAC_PI_2, 0.0) * SIDE } else { goal };
        let e = sim.enemy_mut(id).unwrap();
        let want = (goal - middle) * def.drag / kind.weight + mine;
        e.vel = want.clamp_length_max(if def.flail { 28.0 } else { 26.0 });
        e.on_ground = false;
        if def.flail {
            flail(sim, data, &def, id);
        }
    }
}

/// Where one of two side-by-side barrels starts and aims, before spread. Even ones are on the left.
pub fn barrel(def: &Attack, solid: &crate::collide::Solid, eye: Vec3, look: Vec3, i: u32) -> (Vec3, Vec3) {
    let yaw = crate::angles_to(look).0;
    let side = Vec3::new(libm::cosf(yaw), 0.0, -libm::sinf(yaw));
    let dir = if i & 1 == 0 { -side } else { side };
    let (t, hit) = solid.ray(eye, dir, def.apart);
    let from = eye + dir * if hit.is_some() { (t - 0.02).max(0.0) } else { def.apart };
    let to = eye + look * def.meets;
    (from, (to - from).normalize_or(look))
}

/// How far a slug is from the middle at this distance ahead, in metres. Negative past where the two cross.
pub fn aside(def: &Attack, d: f32) -> f32 {
    if def.meets <= 0.0 {
        return def.apart;
    }
    def.apart * (1.0 - d / def.meets)
}

/// Whether a hit this far ahead is where the two barrels are close enough to count together.
pub fn together(def: &Attack, d: f32) -> bool {
    aside(def, d).abs() <= 0.16
}

/// How much of the damage arrives at a distance, and whether it was the sweet spot.
pub fn strength(def: &Attack, dist: f32) -> (f32, bool) {
    if def.sweet_from.is_some_and(|s| dist >= s) {
        return (def.sweet_damage, true);
    }
    if dist < def.close_until {
        return (def.close_damage, false);
    }
    match def.fade_from {
        Some(f) if dist > f && def.range > f => (1.0 - 0.8 * (dist - f) / (def.range - f), false),
        _ => (1.0, false),
    }
}

fn spread(dir: Vec3, degrees: f32, rng: &mut Rng) -> Vec3 {
    if degrees <= 0.0 {
        return dir;
    }
    let (yaw, pitch) = crate::angles_to(dir);
    let r = rng.unit().sqrt() * degrees.to_radians() * 0.5;
    let (s, c) = libm::sincosf(rng.range(0.0, std::f32::consts::TAU));
    look_dir(yaw + r * s / libm::cosf(pitch).max(0.2), pitch + r * c)
}

/// Living enemies touched by a thick line, nearest first, with the distance to the near side.
pub fn targets_on_line(list: &[Enemy], data: &Data, from: Vec3, dir: Vec3, reach: f32, thick: f32) -> Vec<(u32, f32)> {
    let mut out: Vec<(u32, f32)> = list
        .iter()
        .filter(|e| e.alive())
        .filter_map(|e| {
            let d = &data.enemies[&e.kind];
            let r = d.width * 0.5;
            let lying = e.down > 0.0 && e.on_ground;
            let top = if lying { r } else { (d.height - r).max(r) };
            let (dist, along) = line_to_post(from, dir, reach, e.pos + Vec3::Y * r, e.pos + Vec3::Y * top);
            let limit = r + thick;
            (dist <= limit).then(|| (e.id, (along - (limit * limit - dist * dist).max(0.0).sqrt()).max(0.0)))
        })
        .collect();
    out.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    out
}

/// Closest distance between a line and an upright segment, and how far along the line that is.
fn line_to_post(from: Vec3, dir: Vec3, reach: f32, a: Vec3, b: Vec3) -> (f32, f32) {
    let post = b - a;
    let w = from - a;
    let (bb, cc) = (dir.dot(post), post.dot(post).max(1e-6));
    let (d, e) = (dir.dot(w), post.dot(w));
    let den = cc - bb * bb;
    let mut s = if den.abs() < 1e-6 { 0.0 } else { (bb * e - cc * d) / den };
    s = s.clamp(0.0, reach);
    let t = ((bb * s + e) / cc).clamp(0.0, 1.0);
    s = (post * t - w).dot(dir).clamp(0.0, reach);
    ((from + dir * s).distance(a + post * t), s)
}
