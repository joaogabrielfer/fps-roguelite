//! Which parts sit where on a weapon, from data/mounts.toml: in your hand, and on the table in a menu.

use glam::{EulerRot, Quat};
use serde::Deserialize;
use sim::Vec3;
use std::collections::BTreeMap;
use toml::{Table, Value};

/// Degrees around x, y and z, like `turn` in tools/models/shapes.py.
pub fn turned(d: [f32; 3]) -> Quat {
    Quat::from_euler(EulerRot::YXZ, d[1].to_radians(), d[0].to_radians(), d[2].to_radians())
}

fn one() -> f32 {
    1.0
}

/// One model and where it sits.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Piece {
    pub file: String,
    #[serde(default)]
    pub at: [f32; 3],
    #[serde(default)]
    pub turn: [f32; 3],
    #[serde(default = "one")]
    pub size: f32,
    /// Turns a second, around the way the weapon points or around its own x.
    #[serde(default)]
    pub spin: f32,
    #[serde(default)]
    pub roll: f32,
    /// Something the view keeps the speed of, like "spur" for the wheel the Spur spins.
    #[serde(default)]
    pub driven: String,
    #[serde(default)]
    pub jump: f32,
    /// It swings along with what sits in this place, not with its own.
    pub with: Option<String>,
    /// It sits in this place, not in its own.
    pub on: Option<String>,
    /// Only there while no part is in this place.
    pub unless: Option<String>,
    /// Only there while something is loaded.
    #[serde(default)]
    pub loaded: bool,
    /// Mirrored across x. For a piece made for the right hand that sits on the left one.
    #[serde(default)]
    pub flip: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    #[serde(default)]
    pub hand: [f32; 3],
    #[serde(default)]
    pub laid: [f32; 3],
    /// Where a label points on the table, if not there.
    pub mark: Option<[f32; 3]>,
    /// And in your hand: how far that is from the place.
    #[serde(default)]
    pub point: [f32; 3],
    /// How far you turn to show this place, in degrees, and how many metres of the world are in the picture then.
    #[serde(default)]
    pub show: f32,
    #[serde(default = "one")]
    pub tall: f32,
    /// Whether it is a place of a part, with a label on the bench. Off for places like the candle.
    #[serde(default = "yes")]
    pub shown: bool,
    /// On the left one, when a weapon has one for each hand.
    #[serde(default)]
    pub left: bool,
    /// On both hands at once, like parts on the fists.
    #[serde(default)]
    pub both: bool,
}
fn yes() -> bool {
    true
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Move {
    #[serde(default)]
    pub hand: [f32; 3],
    #[serde(default)]
    pub laid: [f32; 3],
    #[serde(default = "one")]
    pub size: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Strung {
    pub file: String,
    pub at: Vec<f32>,
    #[serde(default = "one")]
    pub size: f32,
    /// The cord goes through it. The others hang from the cord.
    #[serde(default)]
    pub threaded: bool,
}

/// How a cord looks in your hand.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Cord {
    pub thick: f32,
    pub thin: f32,
    pub colours: Vec<String>,
    pub loops: f32,
    pub wide: f32,
    pub tails: usize,
    pub spikes: Option<String>,
    pub strung: Option<Strung>,
    /// It's a stick this long, and never coiled. 0 is a soft one.
    pub stiff: f32,
}
impl Default for Cord {
    fn default() -> Cord {
        Cord { thick: 1.0, thin: 0.6, colours: vec!["#5a3420".into(), "#7a4a2e".into()], loops: 2.3, wide: 1.0, tails: 1, spikes: None, strung: None, stiff: 0.0 }
    }
}

/// Where a hand holds a weapon. The hand itself closes around whatever is there.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Grip {
    pub at: Option<[f32; 3]>,
    /// Which way the thing goes there, towards the first finger.
    pub along: Option<[f32; 3]>,
    /// around, grip, under, over or cord.
    pub kind: Option<String>,
    /// Where the first finger goes, like a trigger.
    pub finger: Option<[f32; 3]>,
    /// From where the palm comes, and how far the wrist is turned back, if the kind doesn't have it right.
    pub palm: Option<[f32; 3]>,
    pub tilt: Option<f32>,
}
impl Grip {
    /// For the hand on the other side.
    pub fn mirrored(self) -> Grip {
        Grip { palm: self.palm.map(|p| [-p[0], p[1], p[2]]), ..self }
    }
    /// This one, with what a part says instead.
    pub fn with(&self, o: &Grip) -> Grip {
        Grip { at: o.at.or(self.at), along: o.along.or(self.along), kind: o.kind.clone().or(self.kind.clone()), finger: o.finger.or(self.finger), palm: o.palm.or(self.palm), tilt: o.tilt.or(self.tilt) }
    }
}

/// Part of the weapon swings open around a point.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Opens {
    pub at: [f32; 3],
    pub pieces: Vec<String>,
    pub places: Vec<String>,
}

/// The weapon itself.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Bare {
    /// The files in data/models it is made of. Without any it's the one with its name.
    pub models: Vec<String>,
    /// The same for the one on your left hand, if there is one for each. Your own hands are inside of them then.
    pub left: Vec<String>,
    /// Where it is in front of your eye.
    pub held: [f32; 3],
    /// A cord hangs from its place "Cord" instead of anything flying out of "Muzzle".
    pub cord: bool,
    /// Pieces that slide back after a shot.
    pub slides: Vec<String>,
    pub opens: Opens,
    /// What you pull back before a shot, and what goes one further with it.
    pub cocks: Opens,
    pub turns: Vec<String>,
    /// What it turns around when you spin it on a finger.
    pub spins: [f32; 3],
}
impl Default for Bare {
    fn default() -> Bare {
        Bare { models: vec![], left: vec![], held: [0.25, -0.26, -0.68], cord: false, slides: vec![], opens: Opens::default(), cocks: Opens::default(), turns: vec![], spins: [0.0; 3] }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Part {
    pub hand: Vec<Piece>,
    /// Pieces for the left hand, when they are not the right ones in a mirror.
    pub left: Vec<Piece>,
    pub laid: Vec<Piece>,
    /// Pieces on the table when the part is on the left one.
    #[serde(default)]
    pub laid_left: Vec<Piece>,
    /// Its pieces float beside you instead of sitting on the weapon.
    #[serde(default)]
    pub float: bool,
    pub hides: Vec<String>,
    pub moves: BTreeMap<String, Move>,
    pub holds: [f32; 3],
    /// Hands that go somewhere else because of it: "right" and "left".
    pub grips: BTreeMap<String, Grip>,
    pub cord: Option<Cord>,
    /// Something heavy at the end of the cord lies on the ground, so the cord is never coiled at your side.
    pub drags: bool,
    /// More ends of the cord on the table, from the first one. What sits on the tip sits on these too.
    pub ends: Vec<[f32; 3]>,
    /// Its place on the weapon, from data/parts.
    #[serde(skip)]
    pub place: String,
}

#[derive(Clone, Debug, Default)]
pub struct Weapon {
    pub bare: Bare,
    pub grips: BTreeMap<String, Grip>,
    pub places: BTreeMap<String, Place>,
    pub parts: BTreeMap<String, Part>,
}

#[derive(Clone, Debug, Default)]
pub struct Mounts(pub BTreeMap<String, Weapon>);

/// A model, its place on the weapon, how it's turned and how large it is.
pub struct On<'a> {
    pub part: &'a str,
    /// The place it sits in.
    pub seat: &'a str,
    pub piece: &'a Piece,
    pub at: Vec3,
    pub turn: Quat,
    pub size: f32,
    /// Mirrored across x.
    pub flip: bool,
}

impl Mounts {
    pub fn load(raw: &Table) -> Result<Mounts, String> {
        let mut out = Mounts::default();
        for (weapon, all) in raw.get("mounts").and_then(Value::as_table).into_iter().flatten() {
            let mut w = Weapon::default();
            for (id, v) in all.as_table().into_iter().flatten() {
                let bad = |e| format!("mounts: {weapon}.{id}: {e}");
                match id.as_str() {
                    "places" => w.places = v.clone().try_into().map_err(bad)?,
                    "weapon" => w.bare = v.clone().try_into().map_err(bad)?,
                    "grips" => w.grips = v.clone().try_into().map_err(bad)?,
                    _ => {}
                }
                if ["places", "weapon", "grips"].contains(&id.as_str()) {
                    continue;
                }
                let mut p: Part = v.clone().try_into().map_err(bad)?;
                let part = raw.get("parts").and_then(|t| t.get(weapon)).and_then(|w| w.get(id));
                let mut place = part.and_then(|p| p.get("place")?.as_str()).unwrap_or_default().to_string();
                if let Some(def) = raw.get("weapons").and_then(|t| t.get(weapon)) {
                    let places: Vec<String> = def.get("places").and_then(Value::as_array).map(|a| a.iter().filter_map(|v| Some(v.as_str()?.into())).collect()).unwrap_or_default();
                    if !places.is_empty() && !places.contains(&place) {
                        let prefers = part.and_then(|p| p.get("prefers")?.as_str()).unwrap_or_default();
                        if !prefers.is_empty() && places.contains(&prefers.to_string()) {
                            place = prefers.into();
                        } else if let Some(slot) = places.iter().find(|s| def.get("fits").and_then(|f| f.get(s.as_str())).and_then(Value::as_str) == Some(place.as_str())) {
                            place = slot.clone();
                        }
                    }
                }
                p.place = place;
                w.parts.insert(id.clone(), p);
            }
            out.0.insert(weapon.clone(), w);
        }
        // A weapon nobody wrote anything about is held anyway.
        for w in raw.get("weapons").and_then(Value::as_table).into_iter().flatten() {
            if let Some(model) = w.1.get("model").and_then(Value::as_str) {
                out.0.entry(model.into()).or_default();
            }
        }
        for (name, w) in out.0.iter_mut().filter(|w| w.1.bare.models.is_empty()) {
            w.bare.models.push(name.clone());
        }
        Ok(out)
    }
    pub fn weapon(&self, name: &str) -> &Weapon {
        static NONE: std::sync::LazyLock<Weapon> = std::sync::LazyLock::new(Weapon::default);
        self.0.get(name).unwrap_or(&NONE)
    }
}

impl Weapon {
    /// One for each hand, instead of something that is held.
    pub fn pair(&self) -> bool {
        !self.bare.left.is_empty()
    }
    /// These parts, without the ones nobody gave a look.
    pub fn worn<'a>(&'a self, ids: &'a [String]) -> impl Iterator<Item = (&'a str, &'a Part)> {
        ids.iter().filter_map(|id| Some((id.as_str(), self.parts.get(id)?)))
    }
    pub fn hides(&self, ids: &[String], piece: &str) -> bool {
        self.worn(ids).any(|(_, p)| p.hides.iter().any(|h| h == piece))
    }
    /// Something hangs on the end that is too heavy to carry.
    pub fn drags(&self, ids: &[String]) -> bool {
        self.worn(ids).any(|(_, p)| p.drags)
    }
    /// Where a place is now that these parts are on, and how much larger what sits there has to be.
    pub fn place(&self, ids: &[String], name: &str, laid: bool) -> (Vec3, f32) {
        let pick = |hand: [f32; 3], on_table: [f32; 3]| Vec3::from(if laid { on_table } else { hand });
        let start = self.places.get(name).map_or(Vec3::ZERO, |p| pick(p.hand, p.laid));
        self.worn(ids).filter_map(|(_, p)| p.moves.get(name)).fold((start, 1.0), |(at, size), m| (at + pick(m.hand, m.laid), size * m.size))
    }
    /// Which place a part is in, from the slots it was put in or its own place.
    fn spot<'a>(&'a self, id: &str, spots: Option<&'a BTreeMap<String, String>>) -> &'a str {
        spots.and_then(|s| s.get(id)).map(String::as_str).unwrap_or_else(|| self.parts.get(id).map_or("", |p| p.place.as_str()))
    }
    /// Every model on it.
    pub fn on<'a>(&'a self, ids: &'a [String], laid: bool) -> Vec<On<'a>> {
        self.on_side(ids, None, laid, false)
    }
    /// Every model on one hand of it. `left` picks the pieces made for the left one, or the right ones mirrored.
    pub fn on_side<'a>(&'a self, ids: &'a [String], spots: Option<&'a BTreeMap<String, String>>, laid: bool, left: bool) -> Vec<On<'a>> {
        let ends: Vec<Vec3> = std::iter::once(Vec3::ZERO).chain(self.worn(ids).flat_map(|(_, p)| p.ends.iter().map(|e| Vec3::from(*e)))).collect();
        let mut out = vec![];
        for (id, p) in self.worn(ids).filter(|(_, p)| !(p.float && !laid)) {
            let place_name = self.spot(id, spots);
            if self.hides(ids, place_name) || self.hides(ids, &p.place) {
                continue;
            }
            let pieces = if laid {
                if self.places.get(place_name).is_some_and(|place| place.left) && !p.laid_left.is_empty() { &p.laid_left } else { &p.laid }
            } else if left {
                if p.left.is_empty() { &p.hand } else { &p.left }
            } else {
                &p.hand
            };
            for piece in pieces {
                if piece.unless.as_ref().is_some_and(|there| self.worn(ids).any(|(other, _)| other != id && self.spot(other, spots) == there)) {
                    continue;
                }
                let seat = piece.on.as_deref().unwrap_or(place_name);
                let (mut place, big) = self.place(ids, seat, laid);
                // Another part can also push just this one.
                for m in self.worn(ids).filter_map(|(_, other)| other.moves.get(id)) {
                    place += Vec3::from(if laid { m.laid } else { m.hand });
                }
                for end in ends.iter().take(if laid && seat == "Tip" { ends.len() } else { 1 }) {
                    let flip = piece.flip || left && !laid && p.left.is_empty();
                    out.push(On { part: id, seat, piece, at: place + *end + Vec3::from(piece.at) * big, turn: turned(piece.turn), size: piece.size * big, flip });
                }
            }
        }
        out
    }
    /// Moved in your hand, so that something large stays out of the way.
    pub fn holds(&self, ids: &[String]) -> Vec3 {
        self.worn(ids).map(|(_, p)| Vec3::from(p.holds)).sum()
    }
    /// Where "right" or "left" goes with these parts on.
    pub fn grip(&self, ids: &[String], hand: &str) -> Option<Grip> {
        let start = self.grips.get(hand).cloned();
        self.worn(ids).filter_map(|(id, p)| Some((id, p, p.grips.get(hand)?))).fold(start, |g, (id, p, o)| {
            // If another part moved it, your hand goes along.
            let moved: Vec3 = self.worn(ids).filter(|(other, _)| *other != id).filter_map(|(_, other)| Some(Vec3::from(other.moves.get(&p.place)?.hand))).sum();
            let o = Grip { at: o.at.map(|at| (Vec3::from(at) + moved).to_array()), ..o.clone() };
            Some(g.unwrap_or_default().with(&o))
        })
    }
    pub fn cord(&self, ids: &[String]) -> Cord {
        self.worn(ids).filter(|(_, p)| !self.hides(ids, &p.place)).find_map(|(_, p)| p.cord.clone()).unwrap_or_default()
    }
}

/// A hit kicks the wheel of the Spur this fast, a slide pushes it towards this, and it stops in about this many seconds.
const SPUR_KICK: f32 = 7.0;
const SPUR_SLIDE: f32 = 3.0;
const SPUR_STOP: f32 = 1.2;

/// The wheel of the Spur: how far it turned, in turns, and how fast it goes, in turns a second.
#[derive(Clone, Copy, Default)]
pub struct Spur {
    pub turn: f32,
    pub speed: f32,
}
impl Spur {
    pub fn kick(&mut self) {
        self.speed = SPUR_KICK;
    }
    /// `push` is how much a slide pushes it, 0 to 1. Real time, and the same at any frame rate.
    pub fn step(&mut self, dt: f32, push: f32) {
        let target = SPUR_SLIDE * push.clamp(0.0, 1.0);
        let rate = SPUR_KICK / SPUR_STOP;
        let start = self.speed;
        let stop = ((start - target).abs() / rate).min(dt);
        // How far it turns before it gets there, and then at the target.
        let eased = if start > target { start * stop - 0.5 * rate * stop * stop } else { start * stop + 0.5 * rate * stop * stop };
        self.turn += eased + target * (dt - stop);
        self.speed = if start > target { (start - rate * dt).max(target) } else { (start + rate * dt).min(target) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_spur_wheel_runs_down_the_same_at_any_frame_rate() {
        let after = |fps: u32| {
            let mut w = Spur::default();
            w.kick();
            for _ in 0..fps * 2 {
                w.step(1.0 / fps as f32, 0.0);
            }
            w
        };
        let (slow, fast) = (after(60), after(240));
        assert!((slow.speed - fast.speed).abs() < 0.0001 && (slow.turn - fast.turn).abs() < 0.0001, "{} {} {} {}", slow.speed, fast.speed, slow.turn, fast.turn);
        assert_eq!(slow.speed, 0.0);
        assert!((slow.turn - 4.2).abs() < 0.001, "{}", slow.turn);
        // A slide pushes it up towards three turns a second.
        let mut w = Spur::default();
        for _ in 0..240 {
            w.step(1.0 / 240.0, 1.0);
        }
        assert!((w.speed - SPUR_SLIDE).abs() < 0.001, "{}", w.speed);
    }

    /// Whatever else is on the weapon, you see every part: a model of its own, or another cord.
    #[test]
    fn every_part_shows_next_to_every_other() {
        let data = sim::data::Data::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))).unwrap();
        let mounts = Mounts::load(&data.raw).unwrap();
        for (name, w) in &mounts.0 {
            let ids: Vec<&String> = w.parts.keys().collect();
            for a in &ids {
                for b in &ids {
                    let on: Vec<String> = if a == b { vec![a.to_string()] } else { vec![a.to_string(), b.to_string()] };
                    if a != b && w.parts[*a].place == w.parts[*b].place {
                        continue;
                    }
                    for id in &on {
                        assert!(w.on(&on, true).iter().any(|o| o.part == id), "{name}: {id} doesn't show on the table with {on:?}");
                        let (p, cord) = (&w.parts[id], w.cord(&on));
                        let corded = p.cord.as_ref().is_some_and(|c| c.colours == cord.colours && c.tails == cord.tails && c.stiff == cord.stiff);
                        assert!(w.on(&on, false).iter().any(|o| o.part == id) || corded || p.drags || p.float, "{name}: {id} doesn't show in your hand with {on:?}");
                    }
                }
                assert!(keeps_to_itself(w, a), "{name}: {a} takes away something in a place that isn't its own");
            }
        }
    }
    /// What a part takes away belongs to its own place. The Short Goodbye saws off the stock too, but any other stock goes on it,
    /// and the Riding Crop ends in a flap, but any other tip goes on it.
    fn keeps_to_itself(w: &Weapon, id: &str) -> bool {
        let p = &w.parts[id];
        let ok: &[&str] = match p.place.as_str() {
            "Handle" => &["handle"],
            "Cord" => if p.cord.as_ref().is_some_and(|c| c.stiff > 0.0) { &["cord", "tip"] } else { &["cord"] },
            "Tip" => &["tip"],
            "Stock" => &["stock"],
            _ => return true,
        };
        p.hides.iter().all(|h| ok.contains(&h.as_str()))
    }
}
