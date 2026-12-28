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
    /// One-Two: how many hits in a row since the last miss or wait.
    pub two: u32,
    /// The blow on its way is the Piston's launch, not Lift.
    pub launch: bool,
    /// How much faster the next punch is than the weapon's own, for One-Two and the pause after it.
    pub quick: f32,
    pub(crate) want: [f32; 2],
    /// Until the next second attack, for one that is `free`: the first attack doesn't wait for it.
    pub again: f32,
    /// The Tailwhip's sweep, while it is going around.
    pub tail: Option<Tail>,
    /// Loose Screw: how many turns out the screw is, 0 to 7. The eighth goes off in your face.
    pub screw: u32,
    /// Only for a gun with a cylinder.
    pub six: crate::revolver::Six,
}

/// The Tailwhip. It stays out for as long as you hold, and goes wherever you turn.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Tail {
    /// Where the sweep has got to: yaw and pitch.
    pub last: [f32; 2],
    /// How fast it goes right now, in radians a second.
    pub speed: f32,
    /// How long it still goes on after you let go. It starts with the crack.
    pub left: f32,
    /// The crack it goes on from. None before it lands.
    #[serde(skip)]
    pub def: Option<Box<Attack>>,
    /// Whom it has hit, with the crack too, and how long ago.
    pub hit: Vec<(u32, f32)>,
}
impl Tail {
    /// It lies out there in front of you.
    pub fn out(&self) -> bool {
        self.def.is_some()
    }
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
            two: 0,
            launch: false,
            quick: 1.0,
            want: [9.0; 2],
            again: 0.0,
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
        self = Arms { loaded: self.loaded.min(fresh.loaded), cooldown: self.cooldown, again: self.again, hopped: self.hopped, screw: self.screw, ..fresh };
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

/// A blow that Too Many Hands copies a moment later.
#[derive(Clone, Debug)]
pub struct Echo {
    left: f32,
    def: Attack,
    /// Who the first blow hit, so the copy can pick somebody else if there is somebody.
    skip: Vec<u32>,
    eye: Vec3,
    look: Vec3,
}

/// A number from a part's `much`, or what the rules fall back to.
fn much(data: &Data, weapon: &str, id: &str, i: usize, fallback: f32) -> f32 {
    data.parts.get(weapon).and_then(|all| all.get(id)).and_then(|p| p.much.get(i)).copied().unwrap_or(fallback)
}

/// Copies of blows from Too Many Hands that are due.
fn copies(sim: &mut Sim, data: &Data) {
    let due: Vec<Echo> = match &mut sim.run {
        Some(r) => {
            r.echoes.iter_mut().for_each(|e| e.left -= DT);
            let (due, keep): (Vec<Echo>, Vec<Echo>) = r.echoes.drain(..).partition(|e| e.left <= 0.0);
            r.echoes = keep;
            due
        }
        None => return,
    };
    for e in due {
        let at = sim.player.middle(&data.movement);
        sim.events.push(Event::CopyHands { at });
        hit_from(sim, data, &e.def, false, e.eye, e.look, &e.skip);
    }
}

/// Runs the weapon for one step. `pressed` holds the buttons that went down just now.
pub fn step(sim: &mut Sim, input: &Input, pressed: u8) {
    let data = sim.data.clone();
    copies(sim, &data);
    let Some(w) = sim.weapon().cloned() else { return };
    let w = &w;
    let (one_two, clap, piston_act, launch, two_per, two_most) = {
        let r = sim.run.as_ref().filter(|r| r.weapon == sim.arms.weapon);
        let part = |id: &str| r.is_some_and(|r| r.part(id));
        let act = |id: &str| r.and_then(|r| data.parts.get(&r.weapon)?.get(id)).and_then(|p| w.acts.get(&p.act)).cloned();
        let piston_act = if part("piston") { act("piston") } else { None };
        let launch = if piston_act.is_some() && r.is_some_and(|r| r.steam >= 1.0) { piston_act.clone() } else { None };
        let one = part("one_two");
        (
            one,
            if part("clap") { act("clap") } else { None },
            piston_act,
            launch,
            r.map(|r| much(&data, &r.weapon, "one_two", 0, 0.1)).unwrap_or(0.1),
            r.map(|r| much(&data, &r.weapon, "one_two", 1, 0.8)).unwrap_or(0.8),
        )
    };
    let rate = sim.run.as_ref().map_or(1.0, |r| r.rate(&data));
    let quick = sim.run.as_ref().is_some_and(|r| r.has(Stat::Handling)) && sim.player.sliding;
    let free = sim.run.as_ref().is_some_and(|r| r.has(Stat::Capacity)) && sim.rng.unit() < 0.1;
    let grace = data.movement.slide.hold_grace;
    let landed = sim.player.on_ground;
    tail_step(sim, &data, input.has(Input::ATTACK), rate);
    let out = sim.arms.tail.is_some();
    let a = &mut sim.arms;
    a.now_second = false;
    a.hopped &= !landed;
    a.idle = if a.cooldown > 0.0 { 0.0 } else { (a.idle + DT).min(9.0) };
    a.cooldown = (a.cooldown - DT).max(0.0);
    a.again = (a.again - DT).max(0.0);
    a.since_attack = (a.since_attack + DT).min(9.0);
    a.since_second = (a.since_second + DT).min(9.0);
    for (i, b) in [Input::ATTACK, Input::SECOND].into_iter().enumerate() {
        // The second attack needs a new press each time, and so does a gun with `each`. Other first attacks repeat while held.
        // With the Tailwhip out it's the tail that hits while you hold, and no more cracks.
        let on = if i == 0 && !w.attack.each && !out { input.has(b) } else { pressed & b != 0 };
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
            if !w.empty(a.loaded) && pressed & Input::ATTACK != 0 && a.reloading > 0.0 {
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
        && (w.empty(a.loaded) || pressed & Input::RELOAD != 0 && a.loaded < w.magazine)
    {
        a.reloading = w.reload + w.by_one * (w.magazine - a.loaded.min(w.magazine)) as f32;
        bursts = last && w.empty(a.loaded);
        if seat && !landed {
            sim.player.vel.y = sim.player.vel.y.max(EJECTS);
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
        let launching = a.launch;
        a.launch = false;
        let first = w.blow(a.blow);
        let def = if second {
            if launching { piston_act.as_ref() } else { w.second.as_ref() }
        } else {
            Some(&first)
        };
        if let Some(def) = def {
            strike(sim, &data, def, second);
        }
        return;
    }
    if a.cooldown > 0.0 {
        return;
    }
    if !one_two {
        a.two = 0;
        a.quick = 1.0;
    }
    if a.idle > w.row_ends {
        a.next = 0;
        a.two = 0;
    }
    if one_two && !w.row.get(a.next).is_some_and(|b| matches!(b.how.as_str(), "right" | "left")) {
        a.next = (0..w.row.len()).map(|step| (a.next + step) % w.row.len()).find(|i| matches!(w.row.get(*i).map(|b| b.how.as_str()), Some("right" | "left"))).unwrap_or(0);
    }
    let first = match &clap {
        Some(act) if w.row.get(a.next).is_some_and(|b| b.how == "hook") => act.clone(),
        _ => w.blow(a.next),
    };
    for second in [false, true] {
        let launching = second && launch.is_some();
        let Some(def) = (if second { if launching { launch.as_ref() } else { w.second.as_ref() } } else { Some(&first) }) else { continue };
        // Those two are held, and have their own way.
        if second && (def.aims > 0.0 || def.finds > 0.0) {
            continue;
        }
        if second && a.again > 0.0 {
            continue;
        }
        // Something that needs no shells can be done while the other hand loads.
        let busy = a.reloading > 0.0 && (def.cost > 0 || !second);
        if busy || a.want[second as usize] > if def.each { EARLY } else { grace } || (w.magazine > 0 && a.loaded < def.cost.min(w.magazine)) {
            continue;
        }
        a.want[second as usize] = 9.0;
        a.loaded -= if free { 0 } else { def.cost.min(a.loaded) };
        let quicker = if one_two && !second { 1.0 + (two_per * a.two as f32).min(two_most) } else { 1.0 };
        if one_two && !second {
            a.quick = quicker;
        }
        let normal = def.cooldown / rate;
        a.cooldown = if second { normal / beggar } else { normal / quicker };
        a.windup = Some((def.windup / quicker, second));
        a.launch = launching;
        if launching {
            if let Some(r) = sim.run.as_mut() {
                r.steam = 0.0;
            }
        }
        if second {
            a.since_second = 0.0;
        } else {
            a.since_attack = 0.0;
        }
        sim.events.push(Event::Attack { second });
        if second {
            tail_ends(sim);
            // Whoever is caught is waited for when you let go.
            if def.shape == Shape::Grab {
                if def.free {
                    sim.arms.again = std::mem::take(&mut sim.arms.cooldown);
                }
            } else {
                rest(sim, def, normal / beggar);
            }
            crate::items::used_second(sim);
        }
        if !second {
            if sim.run.as_ref().is_some_and(|r| r.part("tailwhip")) {
                tail_ends(sim);
                sim.arms.tail = Some(Tail { last: [sim.player.yaw, sim.player.pitch], speed: 0.0, left: TAIL_TIME, def: None, hit: vec![] });
            }
            let a = &mut sim.arms;
            a.fist += 1;
            a.blow = a.next;
            if one_two {
                let next = (1..=w.row.len()).map(|step| (a.next + step) % w.row.len()).find(|i| matches!(w.row.get(*i).map(|b| b.how.as_str()), Some("right" | "left")));
                a.next = next.unwrap_or(0);
            } else {
                a.next = if w.row.is_empty() { 0 } else { (a.next + 1) % w.row.len() };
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

/// How long you wait after a second attack. One that is `free` keeps only itself waiting.
fn rest(sim: &mut Sim, def: &Attack, normal: f32) {
    let long = crate::items::wait(sim, normal);
    (sim.arms.cooldown, sim.arms.again) = if def.free { (0.0, long) } else { (long, 0.0) };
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
    tail_ends(sim);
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
        d.damage *= 1.0 + 0.1 * n;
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

/// The Bell Cord: how many hits in a row finish the tune, and how near you everybody stops then, for how long.
const BELL_NOTES: u32 = 8;
const BELL_NEAR: f32 = 8.0;
const BELL_STILL: f32 = 1.0;

/// An attack with the Bell Cord hit somebody and rings the next note of the song, or it hit nobody and the tune starts again.
pub(crate) fn bell_hit(sim: &mut Sim, hit: bool) {
    // As long as the tail goes around, nobody knows yet.
    if !hit && sim.arms.tail.is_some() {
        return;
    }
    let Some(r) = sim.run.as_mut().filter(|r| r.part("bell_cord")) else { return };
    r.since_row = 0.0;
    if !hit {
        r.row = 0;
        return;
    }
    let note = r.row.min(BELL_NOTES - 1);
    r.row = (note + 1) % BELL_NOTES;
    sim.events.push(Event::BellNote { note });
    if r.row > 0 {
        return;
    }
    let me = sim.player.pos;
    sim.events.push(Event::Bell { at: me + Vec3::Y * 0.5 });
    // The big ones don't care about bells.
    let data = sim.data.clone();
    for e in sim.enemies.iter_mut().filter(|e| e.alive() && !e.grabbed && e.pos.distance(me) <= BELL_NEAR && !data.enemies[&e.kind].lasts()) {
        e.still = BELL_STILL;
        if e.on_ground && !e.thrown {
            e.vel = Vec3::ZERO;
        }
    }
}

/// How long the Tailwhip goes on after you let go, and how far above and below your aim it reaches, in radians.
const TAIL_TIME: f32 = 0.24;
const TAIL_HIGH: f32 = 0.7;
/// It only hits while it goes faster than this, in radians a second. At the second number it hits as hard as a crack,
/// and it never gets stronger than the third says.
const TAIL_SLOW: f32 = 1.6;
const TAIL_FULL: f32 = 7.0;
const TAIL_MOST: f32 = 1.6;
/// The same one gets hit again after this many seconds.
const TAIL_AGAIN: f32 = 0.30;

/// The Tailwhip has gone around. If it hit nobody at all, that was a miss.
fn tail_ends(sim: &mut Sim) {
    if sim.arms.tail.take().is_some_and(|t| t.def.is_some() && t.hit.is_empty()) {
        bell_hit(sim, false);
    }
}

/// The Tailwhip goes the way you turn, and hits everybody on that side. While you hold it stays out, and hits them again.
fn tail_step(sim: &mut Sim, data: &Data, holds: bool, rate: f32) {
    let heavy = sim.iron.is_some();
    let swings = sim.iron.as_ref().is_some_and(|i| i.swing.is_some());
    let Some(Tail { last, speed, left, def: Some(def), hit }) = &mut sim.arms.tail else { return };
    if swings {
        // First the ball goes around once.
        *last = [sim.player.yaw, sim.player.pitch];
        return;
    }
    *left = if holds { TAIL_TIME } else { *left - DT };
    if *left < 0.0 {
        return tail_ends(sim);
    }
    for h in hit.iter_mut() {
        h.1 += DT;
    }
    let to = [sim.player.yaw, sim.player.pitch];
    let from = std::mem::replace(last, to);
    let (turn, tilt) = (crate::angle_diff(to[0], from[0]), to[1] - from[1]);
    let moved = (turn * turn + tilt * tilt).sqrt();
    // The hand moves in jumps, once in every picture.
    *speed += (moved / DT - *speed) * 0.25;
    let fast = *speed;
    if moved < 0.004 || fast < TAIL_SLOW {
        return;
    }
    let (def, mut hit) = (def.clone(), hit.clone());
    sim.events.push(Event::Tail { from: from[0], to: from[0] + turn, range: def.range });
    let again = TAIL_AGAIN / rate.max(0.1);
    let eye = sim.player.eye(&data.movement);
    let found: Vec<(u32, Vec3)> = sim
        .enemies
        .iter()
        .filter(|e| e.alive() && !e.grabbed && !hit.iter().any(|h| h.0 == e.id && h.1 < again))
        .filter_map(|e| {
            let d = &data.enemies[&e.kind];
            let off = e.middle(d) - eye;
            let (far, flat) = (off.length(), crate::player::flat(off).length());
            let (yaw, high) = crate::angles_to(off);
            let more = libm::atan2f(d.width * 0.5 + def.thickness, flat.max(0.2));
            // How far they are from the piece of the way it went just now.
            let (x, y) = (crate::angle_diff(yaw, from[0]), high - from[1]);
            let (x, y) = (x - x.clamp(turn.min(0.0), turn.max(0.0)), y - y.clamp(tilt.min(0.0), tilt.max(0.0)));
            (far < def.range + d.width * 0.5 && x.abs() < more && y.abs() < TAIL_HIGH + more && sim.solid.ray(eye, off.normalize_or_zero(), far).1.is_none()).then_some((e.id, off))
        })
        .collect();
    if found.is_empty() {
        return;
    }
    // One swing through many is one hit in a row.
    let first = hit.iter().all(|h| h.1 >= again);
    let hooks = sim.run.as_ref().is_some_and(|r| r.part("fish_hooks"));
    let hard = (fast / TAIL_FULL).clamp(0.5, TAIL_MOST);
    let mut snapped = vec![];
    for (id, off) in found {
        let (k, sweet) = strength(&def, off.length());
        let (damage, crit) = crate::run::worth(sim, id, def.damage * k * hard);
        if hooks {
            hook(sim, id, damage);
        }
        // They fly the way it goes, and a little away from you.
        let out = crate::player::flat(off).normalize_or_zero();
        let along = Vec3::new(out.z, 0.0, -out.x) * turn.signum() * (turn.abs() / moved);
        let push = (out + along).normalize_or(out) * def.push * hard + Vec3::Y * def.lift;
        sim.hurt(id, Hurt { damage, push, sweet, crit, knock: heavy, crash: false, burn: false });
        if heavy {
            if let Some(e) = sim.enemy_mut(id) {
                e.fling();
            }
            sim.events.push(Event::Clang { at: eye + off });
        }
        hit.retain(|h| h.0 != id);
        hit.push((id, 0.0));
        if sweet && def.snap > 0.0 {
            snapped.push(eye + off);
        }
    }
    let done: Vec<u32> = hit.iter().filter(|h| h.1 < again).map(|h| h.0).collect();
    snap(sim, data, &def, &done, &snapped);
    if let Some(t) = &mut sim.arms.tail {
        t.hit = hit;
    }
    if first {
        crate::items::landed(sim);
        crate::items::close_hit(sim);
        bell_hit(sim, true);
    }
}

/// How long the line of a Fish Hook is at least, and how much further than now you always have to go.
const LINE: f32 = 6.0;
const LINE_MORE: f32 = 3.0;

/// A Fish Hook goes into somebody and stays there.
pub(crate) fn hook(sim: &mut Sim, id: u32, damage: f32) {
    let me = sim.player.pos;
    if let Some(e) = sim.enemy_mut(id) {
        let far = e.pos.distance(me) + LINE_MORE;
        let (before, line) = e.hooked.unwrap_or((0.0, far.max(LINE)));
        e.hooked = Some((damage.max(before), line));
    }
}

/// As soon as one line is at its end, all of the hooks tear out. The faster you go, the more it hurts.
pub(crate) fn hooks(sim: &mut Sim) {
    let me = sim.player.pos;
    for e in &mut sim.enemies {
        // Whoever flies away from you takes more line with them. Only your own steps pull on it.
        if let Some((_, line)) = &mut e.hooked {
            *line += crate::player::flat(e.vel).dot(crate::player::flat(e.pos - me).normalize_or_zero()).max(0.0) * DT;
        }
    }
    if !sim.enemies.iter().any(|e| e.alive() && e.hooked.is_some_and(|(_, line)| e.pos.distance(me) > line)) {
        return;
    }
    let k = (0.3 + 0.06 * sim.player.speed()).min(1.8);
    let data = sim.data.clone();
    let torn: Vec<_> = sim.enemies.iter_mut().filter(|e| e.alive()).filter_map(|e| Some((e.id, e.hooked.take()?.0, e.pos, e.middle(&data.enemies[&e.kind])))).collect();
    for (id, damage, pos, at) in torn {
        let push = crate::player::flat(me - pos).normalize_or_zero() * 5.0 + Vec3::Y * 1.5;
        sim.events.push(Event::Torn { enemy: id, at });
        sim.hurt(id, Hurt { damage: damage * k, push, sweet: false, crit: false, knock: false, crash: false, burn: false });
    }
}

/// The Loose Screw goes off in your face with this shot. Until then every turn makes it stronger, up to this much.
const SCREW_BURSTS: u32 = 8;
const SCREW_MOST: f32 = 2.5;

/// The screw comes out one more turn. How much harder this shot is, or None if it went off in your face.
fn screw(sim: &mut Sim, data: &Data) -> Option<f32> {
    sim.arms.screw += 1;
    let turns = sim.arms.screw;
    if turns < SCREW_BURSTS {
        return Some(1.0 + (SCREW_MOST - 1.0) * (turns - 1) as f32 / (SCREW_BURSTS - 2) as f32);
    }
    sim.arms.screw = 0;
    let look = sim.player.look();
    let ahead = crate::player::flat(look).normalize_or_zero();
    sim.events.push(Event::Burst { at: sim.player.eye(&data.movement) + look * 0.8, wide: 1.1, yours: false });
    sim.player.push(Vec3::Y * 4.0 - ahead * 11.0, 22.0);
    sim.player.on_ground = false;
    let from = sim.player.pos + ahead;
    sim.harm_spare(12.0, from);
    None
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
    let hit = sim.events[before..].iter().any(|e| matches!(e, Event::Hit { .. } | Event::Caught { .. }));
    if !second && sim.run.as_ref().is_some_and(|r| r.weapon == sim.arms.weapon && r.part("one_two")) {
        if sim.events[before..].iter().any(|e| matches!(e, Event::Hit { .. })) {
            sim.arms.two = sim.arms.two.saturating_add(1);
        } else {
            sim.arms.two = 0;
        }
    }
    if !second && sim.run.as_ref().is_some_and(|r| r.weapon == sim.arms.weapon && r.part("too_many_hands")) {
        let skip: Vec<u32> = sim.events[before..].iter().filter_map(|e| if let Event::Hit { enemy, .. } = e { Some(*enemy) } else { None }).collect();
        if !skip.is_empty() {
            let (eye, look) = (sim.player.eye(&data.movement), sim.player.look());
            let delay = sim.run.as_ref().map_or(0.28, |r| much(data, &r.weapon, "too_many_hands", 0, 0.28));
            if let Some(r) = sim.run.as_mut() {
                r.echoes.push(Echo { left: delay, def: def.clone(), skip, eye, look });
            }
        }
    }
    if hit {
        crate::items::landed(sim);
        crate::items::close_hit(sim);
        if second && short(sim) && sim.weapon().is_some_and(|w| sim.arms.loaded < w.magazine) {
            // The only way a shell gets in. And the shot may follow at once.
            sim.arms.loaded += 1;
            if !sim.player.on_ground && sim.run.as_ref().is_some_and(|r| r.part("ejector_seat")) {
                sim.player.vel.y = sim.player.vel.y.max(EJECTS);
                sim.player.slamming = false;
            }
            sim.arms.cooldown = sim.arms.cooldown.min(0.16);
            sim.events.push(Event::Loaded);
        }
    }
}

/// Up to this far away the Coat Hook kicks whoever is too heavy for it.
const KICKS: f32 = 3.4;
/// How fast the Ejector Seat throws you up.
const EJECTS: f32 = 8.5;

/// The sawn-off one with a single shell.
pub(crate) fn short(sim: &Sim) -> bool {
    sim.run.as_ref().is_some_and(|r| r.weapon == sim.arms.weapon && r.part("short_goodbye"))
}

fn blow(sim: &mut Sim, data: &Data, def: &Attack, second: bool) {
    let k = run_up(sim, def);
    let def = Attack { damage: def.damage * k, blast_damage: def.blast_damage * k, range: def.range * (1.0 + (k - 1.0) * 0.2), ..def.clone() };
    if def.launch > 0.0 {
        let look = sim.player.look();
        sim.player.launch(look, def.launch, def.launch_up);
        sim.events.push(Event::Launch { at: sim.player.pos });
    }
    if second {
        return hit(sim, data, &def, second);
    }
    let part = |sim: &Sim, id: &str| sim.run.as_ref().is_some_and(|r| r.part(id));
    let mut def = def;
    if part(sim, "loose_screw") {
        let Some(k) = screw(sim, data) else { return };
        def.damage *= k;
    }
    let def = moved(sim, data, &def);
    if part(sim, "brass_horn") {
        // A gust that also turns balls of fire around.
        let gust = Attack { shape: Shape::Cone, angle: 100.0, range: 5.0, push: 13.0, lift: 4.0, returns: 24.0, ..Default::default() };
        hit(sim, data, &gust, false);
    }
    if crate::heavy::swing(sim, &def) {
        // It stays out on the tail after its swing.
        if let Some(t) = &mut sim.arms.tail {
            t.def = Some(Box::new(def));
        }
        return;
    }
    let before = sim.events.len();
    hit(sim, data, &def, false);
    if sim.run.as_mut().is_some_and(|r| std::mem::take(&mut r.twice)) {
        hit(sim, data, &def, false);
    }
    let already = sim.events[before..].iter().filter_map(|e| if let Event::Hit { enemy, .. } = e { Some((*enemy, 0.0)) } else { None }).collect();
    if let Some(t) = &mut sim.arms.tail {
        (t.def, t.hit) = (Some(Box::new(def)), already);
    }
}

fn hit(sim: &mut Sim, data: &Data, def: &Attack, second: bool) {
    let eye = sim.player.eye(&data.movement);
    let look = sim.player.look();
    hit_from(sim, data, def, second, eye, look, &[]);
}

fn hit_from(sim: &mut Sim, data: &Data, def: &Attack, second: bool, eye: Vec3, look: Vec3, skip: &[u32]) {
    // Balls that go home when you hit them, with anything you have.
    let (reach, wide) = match def.shape {
        Shape::Line => (def.range, 1.1),
        Shape::Cone => (def.range, 2.2),
        Shape::Grab => (def.range, 1.1),
        Shape::Ring => (def.range * 0.5, 3.0),
    };
    let before = sim.events.len();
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
            if !skip.is_empty() && hits.iter().any(|h| !skip.contains(&h.0)) {
                hits.retain(|h| !skip.contains(&h.0));
            }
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
                if def.shield && far < KICKS {
                    // Too heavy to carry: a kick, and it loads like any other. Or nothing would load the Short Goodbye against a boss.
                    let (damage, crit) = crate::run::worth(sim, id, def.damage);
                    sim.player.vel = -crate::player::flat(look) * 6.0 + Vec3::Y * 5.0;
                    sim.hurt(id, Hurt { damage, push: Vec3::ZERO, sweet: false, crit, knock: false, crash: false, burn: false });
                }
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
        // A kick needs somebody to push yourself off from, or you could fly by kicking the air.
        if !second || sim.events[before..].iter().any(|e| matches!(e, Event::Hit { .. })) {
            sim.player.push(-look * def.recoil, def.recoil_cap);
        }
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
    if !second {
        bell_hit(sim, !hurt.is_empty());
    }
    // The hook goes into the one most of the shot hit.
    let reeled = hits.iter().filter(|_| choke).max_by(|a, b| a.3.total_cmp(&b.3).then(b.0.cmp(&a.0))).map(|h| h.0);
    if let Some(id) = reeled {
        reel(sim, data, id);
    }
    let mut snapped = vec![];
    for (id, damage, sweet, k, glass) in hits {
        let both = barrels.iter().filter(|b| b.0 == id && b.2).fold(0, |all, b| all | b.1) == 3;
        let (damage, sweet) = if both { (damage * def.meets_damage, true) } else { (damage, sweet) };
        let force = k / def.pellets.max(1) as f32;
        let damage = damage * air(sim, def, id);
        if crate::revolver::sure_crit(sim, def)
            && let Some(r) = &mut sim.run
        {
            r.sure_crit = true;
        }
        let (damage, crit) = crate::run::worth(sim, id, damage);
        let damage = crate::revolver::hand(sim, data, id, damage);
        if hooks {
            hook(sim, id, damage);
        }
        let mut push = look * def.push * force + Vec3::Y * def.lift * force;
        if pulls && sim.enemy(id).is_some_and(|e| e.pos.distance(eye) > def.range * 0.75) {
            push = Vec3::new(-look.x * 9.0, push.y.max(3.0), -look.z * 9.0);
        }
        if reeled == Some(id) {
            // They stay where the hook has them, and you come to them.
            push *= 0.15;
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

/// Reverse Choke: the rope pulls you off your feet and to them, faster the further away they are.
fn reel(sim: &mut Sim, data: &Data, id: u32) {
    let Some(at) = sim.enemy(id).map(|e| e.middle(&data.enemies[&e.kind])) else { return };
    sim.events.push(Event::Grapple { enemy: id, at });
    let p = &mut sim.player;
    let to = at - p.middle(&data.movement);
    let far = to.length();
    if far < REEL_NEAR {
        return;
    }
    let dir = to / far;
    let fast = (REEL_SPEED.0 + far * REEL_SPEED.1).min(REEL_SPEED.2).max(p.vel.dot(dir));
    // What you had to the sides stays by half. And a little up, so you come down where they are.
    let aside = (p.vel - dir * p.vel.dot(dir)) * 0.5;
    p.vel = dir * fast + aside.with_y(0.0) + Vec3::Y * (data.movement.air.gravity * far / fast * 0.5).clamp(2.5, 9.0);
    (p.on_ground, p.slamming, p.sliding) = (false, false, false);
}
/// Closer than this there is nothing to pull. Then how fast at least, how much more for every metre, and at most, in m/s.
const REEL_NEAR: f32 = 2.2;
const REEL_SPEED: (f32, f32, f32) = (17.0, 0.7, 34.0);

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
        rest(sim, &def, cooled);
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
        rest(sim, &def, cooled);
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
            let (dist, along) = line_to_post(from, dir, reach, e.pos + Vec3::Y * r, e.pos + Vec3::Y * r + e.up(d) * (top - r));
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
