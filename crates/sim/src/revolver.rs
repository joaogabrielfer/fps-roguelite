//! What a gun with a cylinder does that the others don't: exact shots that get wilder, heads, shells one by one,
//! emptying it at once, looking closer, shots that find somebody, and its parts. The numbers are in the weapon's file.

use crate::data::{Attack, Data, Shape, Weapon};
use crate::player::Input;
use crate::world::{Event, Hurt, Sim};
use crate::DT;
use glam::Vec3;
use serde::Serialize;

/// Seconds until an Echo comes, and between two shells with Lazy Susan. An empty Merry-Go-Round gets one this often.
const ECHO: f32 = 0.5;
const SUSAN: f32 = 0.5;
const EMPTY: f32 = 0.6;
/// Shells for every kill with the Merry-Go-Round.
const MERRY: u32 = 2;
/// How much harder the last one hits with the Ninth Chamber, and a shot that bounced with Trick Shot.
const LAST: f32 = 1.5;
const BOUNCED: f32 = 1.5;
/// Needle's Eye: this much more for everyone it went through already. Long Nose: from here on, this much more a metre, and at most.
const LINE: f32 = 0.5;
const NOSE: (f32, f32, f32) = (4.0, 0.07, 1.8);
/// Seconds to load up a shot with Cold Thumb, and how much harder it gets. However long you hold, it has to be worth more
/// than clicking as fast as you can in that time, so what makes you shoot faster also makes this faster.
const THUMB: f32 = 0.7;
const LOADED_UP: f32 = 4.0;
/// Kills without a miss for Dead Man's Hand.
pub const HAND: u32 = 5;
/// How many degrees wilder emptying the whole cylinder can get.
const WILDEST: f32 = 16.0;
/// How early you can press for a shot that finds somebody.
const EARLY: f32 = 0.4;
/// From this part of the height on it's the head. They wear big ones.
const HEAD: f32 = 0.70;

/// What the revolver remembers from one step to the next.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Six {
    /// How many degrees wilder the next shot is.
    pub bloom: f32,
    /// Seconds until the next one, while the whole cylinder goes.
    pub fan: Option<f32>,
    /// Looking closer: whether you do, seconds left for it, and seconds until you can again.
    pub aiming: bool,
    pub breath: f32,
    pub rest: f32,
    /// Holding for a shot that finds somebody: how long already, whom it has, and whom it would take now.
    pub pick: Option<f32>,
    /// How long it takes to find the first one, this time.
    pub pull: f32,
    pub marks: Vec<u32>,
    pub next: Option<u32>,
    /// How far a shot is loaded up, 0 to 1.
    pub thumb: Option<f32>,
    load: f32,
    /// Shots that come again.
    echoes: Vec<Again>,
    /// Kills without a miss.
    pub hand: u32,
    /// Spinning it on your finger in the air.
    pub twirl: f32,
    turning: f32,
    last: bool,
    /// This shot is a bounce or an echo, so it isn't one of yours any more.
    loose: bool,
    /// Glass Eye: whom the eye stares at.
    pub eye: Option<u32>,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
struct Again {
    left: f32,
    from: Vec3,
    dir: Vec3,
    damage: f32,
    head: f32,
    range: f32,
}

fn part(sim: &Sim, id: &str) -> bool {
    sim.run.as_ref().is_some_and(|r| r.part(id))
}

/// How fast time runs, for whoever turns seconds into steps. The rules always count in steps.
pub fn pace(sim: &Sim) -> f32 {
    let Some(a) = sim.weapon().and_then(|w| w.second.as_ref()).filter(|a| a.aims > 0.0 && sim.arms.six.aiming) else { return 1.0 };
    if a.sliding && !sim.player.sliding { 1.0 } else { a.slows.clamp(0.1, 1.0) }
}

/// Before anything else of the weapon. True if nothing else happens in this step.
pub(crate) fn step(sim: &mut Sim, data: &Data, w: &Weapon, input: &Input, pressed: u8) -> bool {
    if w.attack.head <= 0.0 {
        return false;
    }
    if part(sim, "glass_eye") {
        let live = sim.arms.six.eye.is_some_and(|id| glass_in_front(sim, data, id));
        if !live {
            sim.arms.six.eye = next_target(sim, data, None);
        }
    } else {
        sim.arms.six.eye = None;
    }
    let six = &mut sim.arms.six;
    six.bloom = (six.bloom - w.attack.calms * DT).max(0.0);
    six.loose = false;
    six.last = false;
    echoes(sim, data);
    shells(sim, w, input);
    look_closer(sim, w, input, pressed);
    if fan(sim, data, w, input) || find(sim, data, w, input, pressed) {
        return true;
    }
    thumb(sim, data, w, input);
    false
}

fn echoes(sim: &mut Sim, data: &Data) {
    let six = &mut sim.arms.six;
    six.echoes.iter_mut().for_each(|e| e.left -= DT);
    let due: Vec<Again> = six.echoes.iter().filter(|e| e.left <= 0.0).cloned().collect();
    six.echoes.retain(|e| e.left > 0.0);
    for e in due {
        let def = Attack { shape: Shape::Line, damage: e.damage, head: e.head, range: e.range, thickness: 0.12, push: 5.0, lift: 1.5, ..Default::default() };
        sim.arms.six.loose = true;
        sim.events.push(Event::Echo { at: e.from });
        crate::weapon::line(sim, data, &def, false, e.from, e.dir);
        sim.arms.six.loose = false;
    }
}

/// Shells that come back by themselves.
fn shells(sim: &mut Sim, w: &Weapon, input: &Input) {
    let (air, most) = (!sim.player.on_ground, w.magazine);
    let (susan, merry, twirl) = (part(sim, "lazy_susan"), part(sim, "merry_go_round"), part(sim, "twirl"));
    let a = &mut sim.arms;
    let was = a.loaded;
    let every = if susan && air { SUSAN } else if merry && a.loaded == 0 { EMPTY } else { 0.0 };
    if every > 0.0 && a.loaded < most {
        a.six.turning += DT;
        if a.six.turning >= every {
            a.six.turning = 0.0;
            a.loaded += 1;
        }
    } else {
        a.six.turning = 0.0;
    }
    if a.loaded > was {
        sim.events.push(Event::Loaded);
        if a.loaded >= most && a.reloading > 0.0 {
            a.reloading = 0.0;
            sim.events.push(Event::Reloaded);
        }
    }
    let a = &mut sim.arms;
    if !twirl {
        return;
    }
    if air && input.has(Input::RELOAD) {
        if !sim.player.slamming {
            sim.player.vel.y = sim.player.vel.y.max(-2.6);
        }
        a.six.twirl += DT;
        a.reloading = 0.0;
    } else {
        // Held until the ground, or nearly.
        if !air && a.six.twirl > 0.25 && a.loaded < most {
            (a.loaded, a.reloading) = (most, 0.0);
            sim.events.push(Event::Reloaded);
        }
        a.six.twirl = 0.0;
    }
}

/// Whether the reload button does something else right now.
pub(crate) fn twirls(sim: &Sim, input: &Input) -> bool {
    !sim.player.on_ground && input.has(Input::RELOAD) && part(sim, "twirl")
}
/// The Merry-Go-Round is never opened.
pub(crate) fn sealed(sim: &Sim) -> bool {
    part(sim, "merry_go_round")
}

/// At the end of a step, when everybody who died in it is known.
pub(crate) fn killed(sim: &mut Sim) {
    let kills = sim.events.iter().filter(|e| matches!(e, Event::Kill { .. })).count() as u32;
    if kills == 0 {
        return;
    }
    let Some(w) = sim.weapon().filter(|w| w.attack.head > 0.0) else { return };
    let (most, second) = (w.magazine, w.second.as_ref().map_or((0.0, 0.0), |a| (a.aims, a.gives)));
    let merry = part(sim, "merry_go_round");
    let a = &mut sim.arms;
    if a.six.aiming {
        a.six.breath = (a.six.breath + kills as f32 * second.1).min(second.0);
    }
    if merry && a.loaded < most {
        a.loaded = (a.loaded + kills * MERRY).min(most);
        sim.events.push(Event::Loaded);
    }
}

fn look_closer(sim: &mut Sim, w: &Weapon, input: &Input, pressed: u8) {
    let Some(def) = w.second.as_ref().filter(|a| a.aims > 0.0) else {
        sim.arms.six.aiming = false;
        return;
    };
    let slows = pace(sim);
    let six = &mut sim.arms.six;
    // These are your own seconds, whatever time does.
    let dt = DT / slows;
    if !six.aiming {
        six.rest = (six.rest - dt).max(0.0);
        if pressed & Input::SECOND != 0 && six.rest <= 0.0 {
            (six.aiming, six.breath) = (true, def.aims);
            sim.arms.since_second = 0.0;
            sim.events.push(Event::Closer { on: true });
            crate::items::used_second(sim);
        }
        return;
    }
    if !def.sliding || sim.player.sliding {
        six.breath -= dt;
    }
    if !input.has(Input::SECOND) || six.breath <= 0.0 {
        // Whoever only looked for a moment waits less.
        let used = (1.0 - six.breath / def.aims).clamp(0.12, 1.0);
        six.aiming = false;
        sim.events.push(Event::Closer { on: false });
        let rest = crate::items::wait(sim, def.rest * used);
        sim.arms.six.rest = rest;
    }
}

/// The rest of the cylinder, one after the other, for as long as you hold the button.
fn fan(sim: &mut Sim, data: &Data, w: &Weapon, input: &Input) -> bool {
    let Some(left) = sim.arms.six.fan else {
        // With the Merry-Go-Round you just keep holding, and it goes on as soon as there is something in it.
        if part(sim, "merry_go_round") && input.has(Input::SECOND) && sim.arms.loaded > 0 && w.second.as_ref().is_some_and(|a| a.every > 0.0 && a.finds <= 0.0) {
            sim.arms.want[1] = 0.0;
        }
        return false;
    };
    let Some(def) = w.second.as_ref().filter(|a| input.has(Input::SECOND) && a.every > 0.0 && sim.arms.loaded >= a.cost.max(1) && sim.arms.reloading <= 0.0) else {
        sim.arms.six.fan = None;
        sim.arms.cooldown = sim.arms.cooldown.max(w.second.as_ref().map_or(0.0, |a| a.cooldown));
        return false;
    };
    let left = left - DT;
    sim.arms.six.fan = Some(left);
    if left <= 0.0 {
        sim.arms.six.fan = Some(left + def.every);
        sim.arms.loaded -= def.cost.max(1);
        sim.arms.since_second = 0.0;
        sim.events.push(Event::Attack { second: true });
        crate::weapon::strike(sim, data, def, true);
    }
    true
}

/// Everybody who can be seen from here, and how far from the middle of the picture.
fn closest(sim: &Sim, data: &Data, def: &Attack) -> Option<u32> {
    let (eye, look) = (sim.player.eye(&data.movement), sim.player.look());
    let cos = libm::cosf((def.finds * 0.5).to_radians());
    sim.enemies
        .iter()
        .filter(|e| e.alive() && !sim.arms.six.marks.contains(&e.id))
        .filter_map(|e| {
            let to = e.middle(&data.enemies[&e.kind]) - eye;
            let far = to.length().max(0.01);
            let near = to.dot(look) / far;
            (far < def.range && near > cos && sim.solid.ray(eye, to / far, far).1.is_none()).then_some((e.id, near))
        })
        .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
        .map(|e| e.0)
}

/// Sure Shot and High Noon.
fn find(sim: &mut Sim, data: &Data, w: &Weapon, input: &Input, pressed: u8) -> bool {
    let Some(def) = w.second.as_ref().filter(|a| a.finds > 0.0) else {
        sim.arms.six.pick = None;
        return false;
    };
    let Some(held) = sim.arms.six.pick else {
        // A press that came a moment too early still counts, if you kept holding.
        let a = &sim.arms;
        let asked = pressed & Input::SECOND != 0 || input.has(Input::SECOND) && a.want[1] < EARLY;
        if !asked || a.cooldown > 0.0 || a.loaded < 1 || a.windup.is_some() {
            return false;
        }
        // It has no wait afterwards. Whatever makes that shorter makes finding somebody shorter.
        let pull = crate::items::wait(sim, def.windup);
        let a = &mut sim.arms;
        a.want[1] = 9.0;
        a.reloading = 0.0;
        (a.six.pick, a.six.pull) = (Some(0.0), pull);
        a.six.marks.clear();
        a.since_second = 0.0;
        sim.events.push(Event::Cocking);
        crate::items::used_second(sim);
        return true;
    };
    let held = held + DT;
    let a = &mut sim.arms;
    a.six.pick = Some(held);
    let on = input.has(Input::SECOND);
    let many = def.marks > 1 && !sim.player.on_ground;
    let most = if many { def.marks.min(a.loaded) } else { 1 } as usize;
    let alive: Vec<u32> = a.six.marks.iter().copied().filter(|id| sim.enemies.iter().any(|e| e.id == *id && e.alive())).collect();
    a.six.marks = alive;
    let next = closest(sim, data, def);
    sim.arms.six.next = next.filter(|_| sim.arms.six.marks.len() < most);
    // The first one takes as long as always, and every one after that a little less.
    let due = sim.arms.six.pull + def.every * sim.arms.six.marks.len() as f32;
    if on && held >= due {
        if let Some(id) = sim.arms.six.next.take() {
            sim.arms.six.marks.push(id);
            if many {
                sim.events.push(Event::Marked { enemy: id });
            }
        } else if sim.arms.six.marks.len() < most {
            // Nobody there. It waits for somebody.
            sim.arms.six.pick = Some(due);
        }
    }
    let full = !sim.arms.six.marks.is_empty();
    if on && (many || !full) {
        return true;
    }
    let marks = std::mem::take(&mut sim.arms.six.marks);
    (sim.arms.six.pick, sim.arms.six.next) = (None, None);
    if !marks.is_empty() {
        sim.arms.cooldown = def.cooldown;
    }
    for id in marks {
        sim.arms.loaded = sim.arms.loaded.saturating_sub(1);
        sim.events.push(Event::Attack { second: true });
        sure(sim, data, def, id);
    }
    true
}

/// A shot that can't miss.
fn sure(sim: &mut Sim, data: &Data, def: &Attack, id: u32) {
    let eye = sim.player.eye(&data.movement);
    let Some(at) = sim.enemy(id).map(|e| e.middle(&data.enemies[&e.kind])) else { return };
    sim.arms.now_second = true;
    sim.events.push(Event::Line { from: eye, to: at, wall: None, enemy: true, second: true });
    let dir = (at - eye).normalize_or_zero();
    let glass = glass_on(sim, id, eye, dir);
    let (mut damage, crit) = crate::run::worth(sim, id, def.damage * further(sim, eye.distance(at)) * if glass { GLASS_DAMAGE } else { 1.0 });
    let before = sim.events.len();
    damage = hand(sim, data, id, damage);
    let push = dir * def.push + Vec3::Y * def.lift;
    sim.hurt(id, Hurt { damage, push, crit, knock: true, ..Default::default() });
    if glass {
        glass_taken(sim, data, id);
    }
    crate::items::landed(sim);
    counted(sim, before, true);
}

fn thumb(sim: &mut Sim, data: &Data, w: &Weapon, input: &Input) {
    if !part(sim, "cold_thumb") {
        sim.arms.six.thumb = None;
        return;
    }
    let a = &mut sim.arms;
    if !input.has(Input::ATTACK) {
        if let Some(k) = a.six.thumb.take() {
            a.six.load = k;
            a.wants_attack(true);
        }
        return;
    }
    a.wants_attack(false);
    if a.cooldown > 0.0 || a.loaded < w.attack.cost || a.reloading > 0.0 || a.windup.is_some() {
        return;
    }
    let was = a.six.thumb.unwrap_or(0.0);
    let k = (was + DT / THUMB * sim.run.as_ref().map_or(1.0, |r| r.rate(data))).min(1.0);
    a.six.thumb = Some(k);
    if was < 1.0 && k >= 1.0 {
        sim.events.push(Event::Cocked);
    }
}

/// How an attack changes right before it goes off. It was paid for already.
pub(crate) fn ready(sim: &mut Sim, def: &Attack, second: bool) -> Attack {
    let mut d = def.clone();
    if def.head <= 0.0 {
        return d;
    }
    let steady = def.steady && sim.player.sliding;
    let merry = part(sim, "merry_go_round");
    sim.arms.six.last = sim.arms.loaded == 0;
    if last_shot(sim) {
        d.damage *= LAST;
    }
    let a = &mut sim.arms;
    if !second {
        d.damage *= 1.0 + LOADED_UP * std::mem::take(&mut a.six.load);
        d.spread = if steady || a.six.aiming { 0.0 } else { d.spread + a.six.bloom };
        a.six.bloom = if steady { 0.0 } else { (a.six.bloom + def.bloom).min(def.bloom * 3.0) };
    } else if def.every > 0.0 {
        a.six.fan.get_or_insert(def.every);
        // The heavy drum keeps it down: every shot goes where you look.
        d.spread = if merry { 0.0 } else { d.spread + a.six.bloom };
        a.six.bloom = if merry { 0.0 } else { (a.six.bloom + def.bloom).min(WILDEST) };
    }
    d
}

/// Long Nose: how much harder it hits from this far away.
fn further(sim: &Sim, dist: f32) -> f32 {
    if part(sim, "long_nose") { 1.0 + ((dist - NOSE.0) * NOSE.1).clamp(0.0, NOSE.2) } else { 1.0 }
}

/// How much more a shot is worth for the one who is number `n` on its way, and whether it hit the head.
pub fn along(sim: &Sim, data: &Data, def: &Attack, id: u32, from: Vec3, dir: Vec3, dist: f32, n: usize) -> (f32, bool) {
    let Some(e) = sim.enemy(id).filter(|_| def.head > 0.0) else { return (1.0, false) };
    let kind = &data.enemies[&e.kind];
    let lying = e.down > 0.0 && e.on_ground;
    // Where the shot passes the middle of them, not where it comes in.
    let at = from + dir * (dist + kind.width * 0.4);
    let head = !lying && (at - e.pos).dot(e.up(kind)) > kind.height * HEAD;
    let line = if part(sim, "needles_eye") { 1.0 + LINE * n as f32 } else { 1.0 };
    (if head { def.head } else { 1.0 } * further(sim, dist) * line, head)
}

/// Whether the shot that just went off was the last shell of the Ninth Chamber.
pub fn last_shot(sim: &Sim) -> bool {
    let six = &sim.arms.six;
    six.last && !six.loose && part(sim, "seventh_chamber")
}

/// Whether this shot is critical whatever the luck says.
pub(crate) fn sure_crit(sim: &Sim, def: &Attack) -> bool {
    def.head > 0.0 && last_shot(sim)
}

/// Glass Eye: how much harder a hit on the glowing spot is, and how big the spot is.
pub const GLASS_DAMAGE: f32 = 3.0;
pub const GLASS_SPOT: f32 = 0.40;

/// Whether this one can be seen in front of you, so the spot is on the screen.
fn glass_in_front(sim: &Sim, data: &Data, id: u32) -> bool {
    let Some(e) = sim.enemy(id).filter(|e| e.alive() && !e.calm()) else { return false };
    let eye = sim.player.eye(&data.movement);
    let to = e.middle(&data.enemies[&e.kind]) - eye;
    let far = to.length();
    far >= 0.5 && far <= 70.0 && to.normalize_or_zero().dot(sim.player.look()) > 0.0 && sim.solid.ray(eye, to / far, far).1.is_none()
}

/// Whom the Glass Eye stares at now: somebody you see, close to where you look and not too far away.
fn next_target(sim: &Sim, data: &Data, skip: Option<u32>) -> Option<u32> {
    let eye = sim.player.eye(&data.movement);
    let look = sim.player.look();
    let seen: Vec<(u32, f32, f32)> = sim
        .enemies
        .iter()
        .filter(|e| e.alive() && !e.calm() && Some(e.id) != skip)
        .filter_map(|e| {
            let mid = e.middle(&data.enemies[&e.kind]);
            let to = mid - eye;
            let far = to.length();
            if far < 0.5 || far > 70.0 {
                return None;
            }
            if sim.solid.ray(eye, to / far, far).1.is_some() {
                return None;
            }
            let dot = to.normalize_or_zero().dot(look);
            Some((e.id, (1.0 - dot) * 12.0 + far * 0.08, dot))
        })
        .collect();
    // In front of you first, so the spot is on the screen.
    let front: Vec<_> = seen.iter().copied().filter(|s| s.2 > 0.05).collect();
    let pool = if front.is_empty() { seen } else { front };
    pool.into_iter().min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0))).map(|x| x.0)
}

/// Where the glowing spot is on the one the eye stares at, on the side you can see. It moves with time.
pub fn glass_spot(sim: &Sim, id: u32) -> Option<Vec3> {
    if sim.arms.six.eye != Some(id) || !part(sim, "glass_eye") {
        return None;
    }
    let e = sim.enemy(id).filter(|e| e.alive())?;
    let d = &sim.data.enemies[&e.kind];
    let mid = e.middle(d);
    let to = crate::player::flat(sim.player.pos - e.pos).normalize_or(Vec3::NEG_Z);
    let side = Vec3::new(to.z, 0.0, -to.x);
    let t = sim.tick as f32 * DT;
    let a = (t * 1.6 + e.id as f32 * 0.7).sin();
    let b = (t * 1.15 + e.id as f32 * 1.3 + 1.0).sin();
    let w = d.width.max(0.5);
    let h = d.height.max(0.8);
    Some(mid + to * (w * 0.46) + side * (a * w * 0.24) + Vec3::Y * (b * h * 0.22))
}

/// Whether a shot from here goes through the glowing spot of this one.
pub(crate) fn glass_on(sim: &Sim, id: u32, from: Vec3, dir: Vec3) -> bool {
    if sim.arms.six.loose || sim.arms.six.eye != Some(id) {
        return false;
    }
    let Some(spot) = glass_spot(sim, id) else { return false };
    let to = spot - from;
    let along = to.dot(dir);
    if along < 0.0 || along > 80.0 {
        return false;
    }
    (from + dir * along).distance(spot) <= GLASS_SPOT
}

/// A shot went through the spot: the eye jumps to the next one.
pub(crate) fn glass_taken(sim: &mut Sim, data: &Data, id: u32) {
    if sim.arms.six.eye != Some(id) {
        return;
    }
    let at = glass_spot(sim, id).unwrap_or_else(|| sim.enemy(id).map_or(sim.player.eye(&data.movement), |e| e.middle(&data.enemies[&e.kind])));
    sim.arms.six.eye = next_target(sim, data, Some(id));
    sim.events.push(Event::Glass { enemy: id, at });
}

/// Dead Man's Hand.
pub(crate) fn hand(sim: &mut Sim, data: &Data, id: u32, damage: f32) -> f32 {
    if sim.arms.six.hand < HAND || sim.arms.six.loose || !part(sim, "dead_mans_hand") {
        return damage;
    }
    let Some(e) = sim.enemy(id).filter(|e| !data.enemies[&e.kind].boss) else { return damage };
    let whole = e.health;
    sim.arms.six.hand = 0;
    sim.events.push(Event::Hand { count: HAND + 1 });
    damage.max(whole)
}

/// After a shot: kills without a miss, somebody around the corner, the ground, and the shot that comes again.
pub(crate) fn after(sim: &mut Sim, data: &Data, def: &Attack, second: bool, from: Vec3, dir: Vec3, before: usize) {
    if def.head <= 0.0 {
        return;
    }
    if sim.arms.six.loose {
        return;
    }
    let mut hit = sim.events[before..].iter().any(|e| matches!(e, Event::Hit { .. }));
    // A head pays for its own shot. Whoever aims well never has to stop.
    if part(sim, "merry_go_round") && sim.events[before..].iter().any(|e| matches!(e, Event::Hit { sweet: true, .. })) {
        let most = sim.weapon().map_or(0, |w| w.magazine);
        if sim.arms.loaded < most {
            sim.arms.loaded += def.cost.max(1).min(most - sim.arms.loaded);
            sim.events.push(Event::Loaded);
        }
    }
    let wall = sim.events[before..].iter().find_map(|e| match e {
        Event::Line { to, wall: Some(n), .. } => Some((*to, *n)),
        _ => None,
    });
    if let Some((at, n)) = wall
        && n.y > 0.6
        && at.distance(from) < 5.0
        && part(sim, "hot_foot")
    {
        let p = &mut sim.player;
        p.vel.y = (p.vel.y.max(0.0) + 7.0).min(15.0);
        (p.on_ground, p.slamming) = (false, false);
        sim.events.push(Event::FloorHop);
    }
    if let Some((at, n)) = wall.filter(|_| !hit)
        && part(sim, "trick_shot")
    {
        let at = at + n * 0.08;
        let next = sim
            .enemies
            .iter()
            .filter(|e| e.alive() && !e.grabbed)
            .map(|e| e.middle(&data.enemies[&e.kind]))
            .filter(|m| m.distance(at) < 30.0 && sim.solid.ray(at, (*m - at).normalize_or(Vec3::Y), m.distance(at)).1.is_none())
            .min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)));
        if let Some(m) = next {
            sim.arms.six.loose = true;
            sim.events.push(Event::Ricochet { at });
            crate::weapon::line(sim, data, &Attack { spread: 0.0, damage: def.damage * BOUNCED, ..def.clone() }, second, at, (m - at).normalize_or(Vec3::Y));
            sim.arms.six.loose = false;
            hit = true;
        }
    }
    if part(sim, "echo") && sim.arms.six.echoes.len() < 24 {
        let again = Again { left: ECHO, from, dir, damage: def.damage, head: def.head, range: def.range };
        sim.arms.six.echoes.push(again);
    }
    counted(sim, before, hit);
}

/// Kills in a row. A miss starts again.
fn counted(sim: &mut Sim, before: usize, hit: bool) {
    if !part(sim, "dead_mans_hand") {
        return;
    }
    let spent = sim.events[before..].iter().any(|e| matches!(e, Event::Hand { count } if *count > HAND));
    let kills = sim.events[before..].iter().filter(|e| matches!(e, Event::Kill { .. })).count() as u32;
    let was = sim.arms.six.hand;
    let now = if !hit || spent { 0 } else { (was + kills).min(HAND) };
    sim.arms.six.hand = now;
    if now != was {
        sim.events.push(Event::Hand { count: now });
    }
}
