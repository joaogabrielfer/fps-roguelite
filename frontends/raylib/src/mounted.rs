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
    #[serde(default)]
    pub jump: f32,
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
}
impl Default for Cord {
    fn default() -> Cord {
        Cord { thick: 1.0, thin: 0.6, colours: vec!["#5a3420".into(), "#7a4a2e".into()], loops: 2.3, wide: 1.0, tails: 1, spikes: None, strung: None }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Part {
    pub hand: Vec<Piece>,
    pub laid: Vec<Piece>,
    pub hides: Vec<String>,
    pub moves: BTreeMap<String, Move>,
    pub holds: [f32; 3],
    pub cord: Option<Cord>,
    /// More ends of the cord on the table, from the first one. What sits on the tip sits on these too.
    pub ends: Vec<[f32; 3]>,
    /// Its place on the weapon, from data/parts.
    #[serde(skip)]
    pub place: String,
}

#[derive(Clone, Debug, Default)]
pub struct Weapon {
    pub places: BTreeMap<String, Place>,
    pub parts: BTreeMap<String, Part>,
}

#[derive(Clone, Debug, Default)]
pub struct Mounts(pub BTreeMap<String, Weapon>);

/// A model, its place on the weapon, how it's turned and how large it is.
pub struct On<'a> {
    pub part: &'a str,
    pub piece: &'a Piece,
    pub at: Vec3,
    pub turn: Quat,
    pub size: f32,
}

impl Mounts {
    pub fn load(raw: &Table) -> Result<Mounts, String> {
        let mut out = Mounts::default();
        for (weapon, all) in raw.get("mounts").and_then(Value::as_table).into_iter().flatten() {
            let mut w = Weapon::default();
            for (id, v) in all.as_table().into_iter().flatten() {
                let bad = |e| format!("mounts: {weapon}.{id}: {e}");
                if id == "places" {
                    w.places = v.clone().try_into().map_err(bad)?;
                    continue;
                }
                let mut p: Part = v.clone().try_into().map_err(bad)?;
                p.place = raw.get("parts").and_then(|t| t.get(weapon)?.get(id)?.get("place")?.as_str()).unwrap_or_default().into();
                w.parts.insert(id.clone(), p);
            }
            out.0.insert(weapon.clone(), w);
        }
        Ok(out)
    }
}

impl Weapon {
    /// These parts, without the ones nobody gave a look.
    pub fn worn<'a>(&'a self, ids: &'a [String]) -> impl Iterator<Item = (&'a str, &'a Part)> {
        ids.iter().filter_map(|id| Some((id.as_str(), self.parts.get(id)?)))
    }
    pub fn hides(&self, ids: &[String], piece: &str) -> bool {
        self.worn(ids).any(|(_, p)| p.hides.iter().any(|h| h == piece))
    }
    /// Where a place is now that these parts are on, and how much larger what sits there has to be.
    pub fn place(&self, ids: &[String], name: &str, laid: bool) -> (Vec3, f32) {
        let pick = |hand: [f32; 3], on_table: [f32; 3]| Vec3::from(if laid { on_table } else { hand });
        let start = self.places.get(name).map_or(Vec3::ZERO, |p| pick(p.hand, p.laid));
        self.worn(ids).filter_map(|(_, p)| p.moves.get(name)).fold((start, 1.0), |(at, size), m| (at + pick(m.hand, m.laid), size * m.size))
    }
    /// Every model on it.
    pub fn on<'a>(&'a self, ids: &'a [String], laid: bool) -> Vec<On<'a>> {
        let ends: Vec<Vec3> = std::iter::once(Vec3::ZERO).chain(self.worn(ids).flat_map(|(_, p)| p.ends.iter().map(|e| Vec3::from(*e)))).collect();
        let mut out = vec![];
        for (id, p) in self.worn(ids) {
            let (place, big) = self.place(ids, &p.place, laid);
            for piece in if laid { &p.laid } else { &p.hand } {
                for end in ends.iter().take(if laid && p.place == "Tip" { ends.len() } else { 1 }) {
                    out.push(On { part: id, piece, at: place + *end + Vec3::from(piece.at) * big, turn: turned(piece.turn), size: piece.size * big });
                }
            }
        }
        out
    }
    /// Moved in your hand, so that something large stays out of the way.
    pub fn holds(&self, ids: &[String]) -> Vec3 {
        self.worn(ids).map(|(_, p)| Vec3::from(p.holds)).sum()
    }
    pub fn cord(&self, ids: &[String]) -> Cord {
        self.worn(ids).find_map(|(_, p)| p.cord.clone()).unwrap_or_default()
    }
}
