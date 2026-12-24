//! Loads `data/` and lays `mods/` over it.
//!
//! The path of a file is its place in the tree: `data/weapons/whip.toml` is `weapons.whip`.
//! A mod has the same folders. Its files are merged over the originals, so a mod only
//! writes what it changes. Lists whose entries have an `id` are merged by that id.

use glam::Vec3;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;
use toml::{Table, Value};

#[derive(Clone, Debug)]
pub struct Data {
    pub movement: Movement,
    pub weapons: BTreeMap<String, Weapon>,
    pub enemies: BTreeMap<String, Enemy>,
    pub maps: BTreeMap<String, MapDef>,
    pub run: RunDef,
    pub masks: BTreeMap<String, MaskDef>,
    /// By weapon.
    pub parts: BTreeMap<String, BTreeMap<String, PartDef>>,
    pub items: BTreeMap<String, ItemDef>,
    /// Everything that was read, for parts of the program that have their own files (feel, controls, look).
    pub raw: Table,
    pub mods: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Movement {
    pub body: Body,
    pub run: Run,
    pub air: Air,
    pub jump: Jump,
    pub slide: Slide,
    pub slam: Slam,
    pub landing: Landing,
    pub wall: Wall,
    pub slope: Slope,
    pub ram: Ram,
    pub crash: Crash,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Body {
    pub width: f32,
    pub height: f32,
    pub slide_height: f32,
    pub eye: f32,
    pub slide_eye: f32,
    pub step: f32,
    pub ledge: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Run {
    pub speed: f32,
    pub accel: f32,
    pub brake: f32,
    pub over_speed_drag: f32,
    pub turn: f32,
    pub soft_cap: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Air {
    pub gravity: f32,
    pub accel: f32,
    pub turn: f32,
    pub brake: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Jump {
    pub speed: f32,
    pub from_slide: f32,
    pub slide_gain: f32,
    pub slide_first: f32,
    pub buffer: f32,
    pub coyote: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slide {
    pub boost: f32,
    pub boost_below: f32,
    pub free_speed: f32,
    pub drag: f32,
    pub drag_min: f32,
    pub turn: f32,
    pub crawl: f32,
    pub hold_grace: f32,
    /// How much of the drag water on the ground takes away.
    pub wet: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slam {
    pub speed: f32,
    pub gravity: f32,
    pub damage: f32,
    pub bounce_min: f32,
    pub bounce_keep: f32,
    pub bounce_gain: f32,
    pub reach: f32,
}

/// Going into people fast, on a slide or a landing.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ram {
    pub from: f32,
    pub least: f32,
    pub damage: f32,
    pub push: f32,
    pub lift: f32,
    pub reach: f32,
    pub keeps: f32,
    pub again: f32,
    pub down: f32,
    pub help: f32,
    pub land_from: f32,
    pub land_push: f32,
    pub land_reach: f32,
}

/// Anyone who flies fast hurts whoever they hit, and themselves.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Crash {
    pub from: f32,
    pub damage: f32,
    pub back: f32,
    pub keeps: f32,
    pub passes: f32,
    pub most: f32,
    pub bounce: f32,
}

impl Crash {
    /// The damage of hitting something this fast.
    pub fn hurts(&self, speed: f32) -> f32 {
        (speed - self.from).max(0.0) * self.damage
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Landing {
    pub window: f32,
    pub perfect_speed: f32,
    pub held_speed: f32,
    pub jump_height: f32,
    pub jump_min_fall: f32,
    pub low: f32,
    pub full: f32,
    pub max_fall: f32,
    pub again: f32,
    pub least: f32,
    pub drop: f32,
    pub fresh_slide: f32,
    pub fresh_run: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wall {
    pub reach: f32,
    pub up: f32,
    pub out: f32,
    pub keep: f32,
    pub gain: f32,
    pub memory: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slope {
    pub slide_pull: f32,
    pub run_pull: f32,
    pub jump_lift: f32,
    pub max_degrees: f32,
    pub launch: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Weapon {
    pub name: String,
    /// Which model the game draws in your hand.
    #[serde(default)]
    pub model: String,
    /// Shots before a reload. 0 means it never runs out.
    #[serde(default)]
    pub magazine: u32,
    #[serde(default)]
    pub reload: f32,
    /// Shells go in one by one, each this long, after `reload` seconds to open it. 0 loads everything at the end of `reload`.
    #[serde(default)]
    pub by_one: f32,
    /// Seconds before it can be used after taking it out.
    #[serde(default)]
    pub draw: f32,
    pub attack: Attack,
    pub second: Option<Attack>,
    /// Other second attacks to choose from, by name.
    #[serde(default)]
    pub others: BTreeMap<String, Attack>,
    /// What the second attack that comes with it is called there.
    #[serde(default)]
    pub second_name: String,
    /// Where parts go on it, in the order one sees them. Places that only a part names come after these.
    #[serde(default)]
    pub places: Vec<String>,
}

impl Weapon {
    /// Seconds from empty to full.
    pub fn whole_reload(&self) -> f32 {
        self.reload + self.by_one * self.magazine as f32
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    /// One or more straight lines, thick or thin.
    #[default]
    Line,
    /// Everything in front of you.
    Cone,
    /// Holds an enemy until you let go, then throws it.
    Grab,
    /// Everyone around your feet.
    Ring,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Attack {
    /// What it does, in one sentence. Second attacks have one.
    pub text: String,
    pub shape: Shape,
    pub damage: f32,
    pub range: f32,
    pub cooldown: f32,
    /// Time between the press and the hit.
    pub windup: f32,
    /// Ammunition used per attack.
    pub cost: u32,
    pub pellets: u32,
    pub spread: f32,
    /// How thick a line is.
    pub thickness: f32,
    pub pierce: bool,
    /// The pellets go out in a row this wide, in degrees.
    pub fan: f32,
    /// Full angle of a cone, in degrees.
    pub angle: f32,
    /// Damage is multiplied by `sweet_damage` from this distance on.
    pub sweet_from: Option<f32>,
    pub sweet_damage: f32,
    /// A hit from `sweet_from` on also hurts everyone this close to it, with this part of the damage.
    pub snap: f32,
    pub snap_damage: f32,
    /// Damage is multiplied by `close_damage` up to this distance.
    pub close_until: f32,
    pub close_damage: f32,
    /// Damage fades from here to the end of the range.
    pub fade_from: Option<f32>,
    pub push: f32,
    pub lift: f32,
    /// Pushes you away from where you aim, only in the air.
    pub recoil: f32,
    /// The push fades towards this speed, so shooting backwards isn't an engine. 0 means no limit.
    pub recoil_cap: f32,
    /// Upwards speed from hitting the ground while falling, once until you land.
    pub floor_hop: f32,
    /// Longest time an enemy can be held.
    pub hold: f32,
    /// How far in front of you a caught enemy hangs, and how quickly it follows where you look.
    pub reel: f32,
    pub drag: f32,
    /// Part of your own speed that goes into a throw.
    pub own_speed: f32,
    /// Every m/s of yours above 8 adds this part of the damage, up to `run_up_most` parts. It also reaches a little further.
    pub run_up: f32,
    pub run_up_most: f32,
    /// Whoever you hold hurts those you swing them into, by how fast they swing.
    pub flail: bool,
    /// This many times harder.
    pub flail_harder: f32,
    /// The one you caught circles you this far away without holding anything, until it hit `turns` people.
    pub orbit: f32,
    pub turns: u32,
    /// Whoever you hold takes the hits that come from the front.
    pub shield: bool,
    /// Heavy ones can be caught with it like anybody else: they stay, and you do the flying.
    pub heavy: bool,
    /// The one you catch and you fly at each other this fast, and they bounce off you in the middle.
    pub meet: f32,
    /// Damage is multiplied by this for somebody who is flying.
    pub air_damage: f32,
    /// Whoever it hits flies, and hurts those they hit.
    pub flings: bool,
    /// Shells loaded for everyone that somebody it sent flying hits.
    pub loads: u32,
    /// Balls of fire it reaches fly back this fast.
    pub returns: f32,
    /// Leaves something burning on whoever it hits. It goes off after this many seconds, or at once if they die.
    pub fuse: f32,
    pub blast: f32,
    pub blast_damage: f32,
    /// Damage is multiplied by this for the head. Above 0 it's a gun with a cylinder, see `revolver.rs`.
    pub head: f32,
    /// Every shot makes the next one this many degrees wilder, and that wears off by `calms` a second. Not in a slide with `steady`.
    pub bloom: f32,
    pub calms: f32,
    pub steady: bool,
    /// It goes on by itself with this many seconds between, until nothing is left. For `finds`, seconds for one more.
    pub every: f32,
    /// Hold to look closer for this many seconds, and wait `rest` afterwards. Time runs at `slows`, with `sliding` only then.
    /// Kills give `gives` seconds back.
    pub aims: f32,
    pub rest: f32,
    pub slows: f32,
    pub sliding: bool,
    pub gives: f32,
    /// Hold, and it finds somebody this many degrees around where you look. In the air up to `marks` of them.
    pub finds: f32,
    pub marks: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mind {
    #[default]
    Stand,
    Chase,
    Hover,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Enemy {
    pub name: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub mind: Mind,
    /// Not one of the many. For things that turn normal people into special ones and back.
    #[serde(default)]
    pub special: bool,
    /// What kills anybody at once doesn't kill them.
    #[serde(default)]
    pub boss: bool,
    pub health: f32,
    pub width: f32,
    pub height: f32,
    #[serde(default)]
    pub speed: f32,
    #[serde(default)]
    pub accel: f32,
    /// How close a chaser gets.
    #[serde(default)]
    pub stop_at: f32,
    /// 1 is a normal person. Twice as heavy moves half as far.
    pub weight: f32,
    /// Seconds until it stands up again. 0 means it stays dead.
    #[serde(default)]
    pub respawn: f32,
    /// Jumps onto things up to this high to get to you.
    #[serde(default)]
    pub climb: f32,
    /// How much of your own movement they count on when they run to you. 1 is all of it, 0 runs at where you are.
    #[serde(default)]
    pub lead: f32,
    /// This many come out side by side.
    #[serde(default)]
    pub row: u32,
    /// Without one it's a dummy.
    #[serde(default)]
    pub attack: Option<Blow>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BlowKind {
    /// Hits whoever is still close when the wind-up ends.
    #[default]
    Claw,
    /// Runs in a straight line and can't stop.
    Rush,
    /// A ball in a high curve. Being hit during the wind-up makes it burst.
    Spit,
}

/// How an enemy attacks. `windup` is the warning: one pose and one sound, always the same.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Blow {
    pub kind: BlowKind,
    /// Starts when you are between these two distances.
    pub from: f32,
    pub range: f32,
    /// How close you must be to get hurt.
    pub reach: f32,
    pub windup: f32,
    pub rest: f32,
    pub damage: f32,
    /// The attack goes to where you'll be if you keep going like this. 0 goes to where you are.
    pub lead: f32,
    /// Of the run, or of the ball.
    pub speed: f32,
    pub time: f32,
    pub burst: f32,
    pub swallow: f32,
    pub swallow_damage: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunDef {
    pub act: Vec<ActDef>,
    pub doors: DoorsDef,
    pub shop: ShopDef,
    pub teeth: TeethDef,
    pub masks: MasksDef,
    pub parts: PartsDef,
    pub items: ItemsDef,
    pub candle: CandleDef,
    pub burn: BurnDef,
    pub body: RunBody,
    pub neighbour: NeighbourDef,
    pub room: RoomRules,
    pub level: LevelDef,
    pub cards: BTreeMap<Stat, CardDef>,
}
/// A part of the night: some rooms, somebody at the end, and a quiet place.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActDef {
    pub name: String,
    pub rooms: Vec<String>,
    pub length: u32,
    #[serde(default)]
    pub boss: String,
    #[serde(default)]
    pub after: String,
    /// This many times more people than `[room]` says, with this much more health, who hurt this much more.
    #[serde(default = "one")]
    pub people: f32,
    #[serde(default = "one")]
    pub tougher: f32,
    #[serde(default = "one")]
    pub harder: f32,
}
fn one() -> f32 {
    1.0
}
/// What a door has behind it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DoorKind {
    Part,
    Mask,
    Vault,
    Double,
    Cursed,
    /// The quiet room with the stall and the smith, instead of a reward.
    Shop,
    /// A taller candle for the rest of the run.
    Wax,
    /// Nothing, only the way on.
    Onward,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DoorsDef {
    pub part: f32,
    pub mask: f32,
    pub vault: f32,
    /// A taller candle: how often, how much, and how much of it in one run.
    pub wax: f32,
    pub wax_more: f32,
    pub wax_most: f32,
    pub double: f32,
    pub double_more: f32,
    pub cursed: f32,
    pub fine: f32,
    pub royal: f32,
}
/// The quiet room behind a shop door.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct ShopDef {
    /// Without a map there is no such door.
    pub map: String,
    /// How likely it is that one of the doors leads there.
    pub chance: f32,
    /// This many fights come before the first one, and at least this many between two of them.
    pub from: u32,
    pub rest: u32,
    /// Things on the counter, and how many of them you can buy.
    pub things: usize,
    pub buys: u32,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TeethDef {
    pub chance: f32,
    pub reach: f32,
    pub vault: u32,
    pub keep: f32,
    pub part: u32,
    pub mask: u32,
    pub stitch: u32,
    pub hook: u32,
    pub hooks: usize,
    pub drink: u32,
    pub drink_heals: f32,
    pub candles: u32,
    /// Everything costs this much more for every fight you had.
    #[serde(default)]
    pub dearer: f32,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MasksDef {
    pub hooks: usize,
    pub levels: u32,
    pub stitches: usize,
    pub at_level_up: f32,
    /// Every other mask on your belt makes a level take this much longer.
    #[serde(default)]
    pub crowded: f32,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartsDef {
    pub most: usize,
    pub sack: usize,
    /// What the smith pays for a Worn, a Fine and a Royal one.
    pub sell: [u32; 3],
}

/// Something you wear on your belt. It grows by doing what it is about.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaskDef {
    pub name: String,
    pub text: String,
    /// How it grows, in words, and the name the rules know that by.
    pub grows: String,
    pub by: String,
    pub first: f32,
    pub more: f32,
    /// At level 1 and at the last level.
    pub amounts: [f32; 2],
    /// Only for weapons that reload.
    #[serde(default)]
    pub magazine: bool,
    /// The amount is a number, not a percentage.
    #[serde(default)]
    pub whole: bool,
    #[serde(default)]
    pub stitch: BTreeMap<String, StitchDef>,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StitchDef {
    pub name: String,
    pub text: String,
    #[serde(default)]
    pub magazine: bool,
}

/// Something that goes on one weapon.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartDef {
    pub name: String,
    pub place: String,
    pub rank: usize,
    pub text: String,
    /// Numbers of the attack that are multiplied, and those that are replaced.
    #[serde(default)]
    pub times: BTreeMap<String, f32>,
    #[serde(default)]
    pub set: Table,
    /// Numbers of the weapon itself that are replaced.
    #[serde(default)]
    pub weapon: Table,
    /// The second attack it brings, one of `others` in the weapon's file.
    #[serde(default)]
    pub second: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    #[default]
    Item,
    /// Rare, on a metal card.
    Relic,
    /// At most one in a run.
    Single,
    /// How you move. Pinned before a run, never found in one.
    Gear,
}
/// Something you carry for the whole run.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemDef {
    pub kind: ItemKind,
    pub name: String,
    pub text: String,
    /// The numbers it works with.
    #[serde(default)]
    pub much: Vec<f32>,
    /// The second attack it brings.
    #[serde(default)]
    pub second: String,
    /// Only for this weapon.
    #[serde(default)]
    pub weapon: String,
    /// Only for weapons that reload.
    #[serde(default)]
    pub loads: bool,
    /// Only for weapons with a second attack.
    #[serde(default)]
    pub fighting: bool,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemsDef {
    pub at_level_up: f32,
    pub price: u32,
    pub relic: f32,
    pub single: f32,
}

impl RunDef {
    /// Every map a run can go to, each once, in the order you can get there.
    pub fn maps(&self) -> Vec<&String> {
        let mut out: Vec<&String> = vec![];
        for id in self.act.iter().flat_map(|a| a.rooms.iter().chain([&a.boss, &a.after])).chain([&self.shop.map]) {
            if !id.is_empty() && !out.contains(&id) {
                out.push(id);
            }
        }
        out
    }
}

/// Burning the candle on purpose, fires on the ground, and what only shows in good light.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BurnDef {
    pub run: f32,
    pub accel: f32,
    pub gains: f32,
    pub times: f32,
    pub over: f32,
    pub tap: f32,
    pub fire: f32,
    pub fire_every: f32,
    pub offers: u32,
    pub offer_chance: f32,
    pub offer_light: f32,
    pub offer_teeth: u32,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CandleDef {
    pub seconds: f32,
    pub crowd: f32,
    pub faster: f32,
    pub kill: f32,
    pub low: f32,
    pub low_refill: f32,
    pub streak: f32,
    pub streak_most: f32,
    pub streak_time: f32,
    pub crash: f32,
    pub start: f32,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunBody {
    pub health: f32,
    pub kill: f32,
    pub mercy: f32,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NeighbourDef {
    pub far: f32,
    pub near: f32,
    pub faster_again: f32,
    pub leave_more: f32,
    pub leave_most: f32,
    pub speed: f32,
    pub faster: f32,
    pub reach: f32,
    pub damage: f32,
    pub leave: f32,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoomRules {
    pub more: f32,
    pub slower: f32,
    pub tougher: f32,
    pub harder: f32,
    pub attackers: usize,
    /// This many more of them for every fight you had, up to `attackers_most`.
    pub attackers_more: f32,
    pub attackers_most: usize,
    pub last: usize,
    pub arrive: f32,
}
impl RoomRules {
    /// How many times more people a room has after this many fights. It grows slower and slower.
    pub fn crowd(&self, fights: u32) -> f32 {
        let n = fights as f32;
        1.0 + self.more * n / (1.0 + self.slower * n)
    }
    /// How many may attack at the same time.
    pub fn at_once(&self, fights: u32) -> usize {
        (self.attackers + (self.attackers_more * fights as f32) as usize).min(self.attackers_most.max(self.attackers))
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LevelDef {
    pub first: u32,
    pub more: u32,
    pub fine: f32,
    pub royal: f32,
    pub luck: f32,
    pub crit_chance: f32,
    pub crit_damage: f32,
}

/// What a level-up card can raise.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Stat {
    Damage,
    Rate,
    Handling,
    CritChance,
    CritDamage,
    Reach,
    Capacity,
    Shove,
    Speed,
    Health,
    Wax,
    Luck,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CardDef {
    pub name: String,
    /// Worn, Fine and Royal.
    pub amounts: [f32; 3],
    pub text: String,
    /// What a Royal one does on top.
    pub royal: String,
    /// Only for weapons that reload.
    #[serde(default)]
    pub magazine: bool,
    /// The amount is a number, not a percentage.
    #[serde(default)]
    pub whole: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct MapDef {
    pub name: String,
    pub spawn: Spot,
    /// Falling below this puts you back.
    pub floor: f32,
    #[serde(rename = "box")]
    pub boxes: Vec<BoxDef>,
    pub ramp: Vec<RampDef>,
    pub prop: Vec<PropDef>,
    pub enemy: Vec<EnemySpot>,
    pub place: Vec<Place>,
    pub course: Option<Course>,
    pub room: Option<Room>,
}

/// What makes a map a room of a run. You come in at `spawn`.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Room {
    /// Where enemies come from.
    pub door: Vec<Vec3>,
    pub exit: Vec<Exit>,
    /// Without any, it's a quiet place.
    pub wave: Vec<Wave>,
    /// Where somebody sells things.
    pub stall: Option<Spot>,
    /// Where somebody works on your weapon.
    pub smith: Option<Spot>,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exit {
    pub at: Vec3,
    pub size: Vec3,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wave {
    /// Comes when this many or fewer are left.
    pub when: usize,
    pub who: BTreeMap<String, u32>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Spot {
    pub at: Vec3,
    /// Degrees. 0 looks towards -z, 90 towards -x.
    pub yaw: f32,
}

/// `at` is the middle of the bottom face.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoxDef {
    #[serde(default)]
    pub id: String,
    pub at: Vec3,
    pub size: Vec3,
    #[serde(default)]
    pub yaw: f32,
    #[serde(default)]
    pub look: String,
    /// Landing on it throws you this many metres up.
    #[serde(default)]
    pub bounce: f32,
    /// Slam on it and everybody stops to listen.
    #[serde(default)]
    pub bell: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RampDef {
    #[serde(default)]
    pub id: String,
    pub at: Vec3,
    pub size: Vec3,
    /// The side that is high: "+x", "-x", "+z" or "-z".
    pub up: String,
    #[serde(default)]
    pub look: String,
}

/// Something with its own model. Solid if it has a `size`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PropDef {
    #[serde(default)]
    pub id: String,
    pub model: String,
    pub at: Vec3,
    #[serde(default)]
    pub yaw: f32,
    #[serde(default)]
    pub size: Vec3,
    #[serde(default)]
    pub solid: bool,
    #[serde(default)]
    pub look: String,
    /// The other end, for things that hang between two points.
    #[serde(default)]
    pub to: Vec3,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnemySpot {
    #[serde(default)]
    pub id: String,
    pub kind: String,
    pub at: Vec3,
    #[serde(default)]
    pub yaw: f32,
}

/// A named spot that can be jumped to.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    pub id: String,
    pub name: String,
    pub at: Vec3,
    #[serde(default)]
    pub yaw: f32,
}

/// Gates are boxes you pass through, in order. The first starts the clock and the last stops it.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Course {
    pub start: Spot,
    pub gate: Vec<Gate>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gate {
    pub id: String,
    pub at: Vec3,
    pub size: Vec3,
}

impl Data {
    /// Reads `root/data` and every folder in `root/mods`, in alphabetical order.
    pub fn load(root: &Path) -> Result<Data, String> {
        let mut raw = read_dir(&root.join("data"))?;
        let mut mods = vec![];
        if let Ok(list) = std::fs::read_dir(root.join("mods")) {
            let mut dirs: Vec<_> = list.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
            dirs.sort();
            for d in dirs {
                let name = d.file_name().unwrap_or_default().to_string_lossy().into_owned();
                // A folder starting with "_" is switched off.
                if name.starts_with('_') || name.starts_with('.') {
                    continue;
                }
                merge(&mut raw, read_dir(&d)?);
                mods.push(name);
            }
        }
        Self::from_table(raw, mods)
    }

    pub fn from_table(raw: Table, mods: Vec<String>) -> Result<Data, String> {
        let data = Data {
            movement: part(raw.get("movement").cloned(), "movement")?,
            weapons: parts(&raw, "weapons")?,
            enemies: parts(&raw, "enemies")?,
            maps: parts(&raw, "maps")?,
            run: part(raw.get("run").cloned(), "run")?,
            masks: parts(&raw, "masks")?,
            parts: parts(&raw, "parts")?,
            items: part(raw.get("items").cloned(), "items")?,
            raw,
            mods,
        };
        data.check()?;
        Ok(data)
    }

    /// Mistakes that parse fine but would break the game.
    fn check(&self) -> Result<(), String> {
        let m = &self.movement;
        for (what, v) in [
            ("run.speed", m.run.speed),
            ("run.soft_cap", m.run.soft_cap),
            ("body.width", m.body.width),
            ("body.height", m.body.height),
            ("body.slide_height", m.body.slide_height),
            ("air.gravity", m.air.gravity),
        ] {
            if !(v > 0.0) {
                return Err(format!("movement: {what} must be more than 0"));
            }
        }
        if m.body.slide_height > m.body.height {
            return Err("movement: body.slide_height is taller than body.height".into());
        }
        if self.weapons.is_empty() || self.maps.is_empty() {
            return Err("at least one weapon and one map are needed".into());
        }
        for (id, e) in &self.enemies {
            if !(e.weight > 0.0 && e.width > 0.0 && e.height >= e.width) {
                return Err(format!("enemies/{id}: weight and width must be more than 0, and height at least width"));
            }
        }
        for (id, map) in &self.maps {
            for e in &map.enemy {
                if !self.enemies.contains_key(&e.kind) {
                    return Err(format!("maps/{id}: there is no enemy called \"{}\"", e.kind));
                }
            }
            for r in &map.ramp {
                if !["+x", "-x", "+z", "-z"].contains(&r.up.as_str()) {
                    return Err(format!("maps/{id}: a ramp has up = \"{}\", use +x, -x, +z or -z", r.up));
                }
            }
            for w in map.room.iter().flat_map(|r| &r.wave) {
                if let Some(k) = w.who.keys().find(|k| !self.enemies.contains_key(*k)) {
                    return Err(format!("maps/{id}: a wave has \"{k}\", which is no enemy"));
                }
            }
            if map.course.as_ref().is_some_and(|c| c.gate.len() < 2) {
                return Err(format!("maps/{id}: a course needs at least two gates"));
            }
        }
        for a in &self.run.act {
            if a.rooms.is_empty() || a.length == 0 {
                return Err(format!("run: the act \"{}\" needs rooms and a length", a.name));
            }
            if !a.after.is_empty() && self.maps.get(&a.after).is_none_or(|m| m.room.as_ref().is_none_or(|r| r.exit.is_empty())) {
                return Err(format!("run: \"{}\" has to be a map with a [room] and an exit", a.after));
            }
        }
        let shop = &self.run.shop.map;
        if !shop.is_empty() && self.maps.get(shop).and_then(|m| m.room.as_ref()).is_none_or(|r| r.exit.is_empty() || r.stall.is_none()) {
            return Err(format!("run: the shop \"{shop}\" has to be a map with a [room], an exit and a stall"));
        }
        for (weapon, all) in &self.parts {
            for id in all.keys() {
                crate::gifts::fit(self, &BTreeMap::new(), weapon, &[id.clone()]).map_err(|e| format!("parts/{weapon}: {id}: {e}"))?;
                let second = &all[id].second;
                if !second.is_empty() && !self.weapons[weapon].others.contains_key(second) {
                    return Err(format!("parts/{weapon}: {id}: the weapon has no second attack \"{second}\""));
                }
            }
        }
        for (id, i) in &self.items {
            let known = |w: &String| self.weapons.get(w).is_some_and(|w| i.second.is_empty() || w.others.contains_key(&i.second));
            if !(i.weapon.is_empty() && i.second.is_empty() || known(&i.weapon)) {
                return Err(format!("items: {id}: there is no weapon \"{}\" with a second attack \"{}\"", i.weapon, i.second));
            }
        }
        for r in self.run.act.iter().flat_map(|a| a.rooms.iter().chain((!a.boss.is_empty()).then_some(&a.boss))) {
            let Some(room) = self.maps.get(r).map(|m| &m.room) else {
                return Err(format!("run: there is no map \"{r}\""));
            };
            if room.as_ref().is_none_or(|r| r.door.is_empty() || r.exit.is_empty() || r.wave.is_empty()) {
                return Err(format!("maps/{r}: to be in a run it needs a [room] with doors, exits and waves"));
            }
        }
        if self.run.act.is_empty() || self.run.cards.len() < 3 || self.run.candle.seconds <= 0.0 {
            return Err("run: it needs a room, three cards and a candle that lasts more than 0 seconds".into());
        }
        Ok(())
    }
}

fn part<T: serde::de::DeserializeOwned>(v: Option<Value>, name: &str) -> Result<T, String> {
    v.ok_or(format!("data/{name}.toml is missing"))?.try_into().map_err(|e| format!("{name}: {e}"))
}

fn parts<T: serde::de::DeserializeOwned>(raw: &Table, folder: &str) -> Result<BTreeMap<String, T>, String> {
    let mut out = BTreeMap::new();
    if let Some(Value::Table(t)) = raw.get(folder) {
        for (id, v) in t {
            out.insert(id.clone(), part(Some(v.clone()), &format!("{folder}/{id}"))?);
        }
    }
    Ok(out)
}

fn read_dir(dir: &Path) -> Result<Table, String> {
    let mut out = Table::new();
    let list = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for path in list.flatten().map(|e| e.path()) {
        let stem = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        if stem.starts_with('.') {
            continue;
        }
        let v = if path.is_dir() {
            read_dir(&path)?
        } else if path.extension().is_some_and(|e| e == "toml") {
            let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            text.parse::<Table>().map_err(|e| format!("{}: {e}", path.display()))?
        } else {
            continue;
        };
        out.insert(stem, Value::Table(v));
    }
    Ok(out)
}

/// Lays `over` on top of `base`.
pub fn merge(base: &mut Table, over: Table) {
    for (k, v) in over {
        match (base.get_mut(&k), v) {
            (Some(Value::Table(b)), Value::Table(o)) => merge(b, o),
            (Some(Value::Array(b)), Value::Array(o)) if o.iter().all(|x| id_of(x).is_some()) => {
                for item in o {
                    let found = b.iter_mut().find(|x| id_of(x) == id_of(&item));
                    match (found, item) {
                        (Some(Value::Table(b)), Value::Table(o)) => merge(b, o),
                        (_, item) => b.push(item),
                    }
                }
            }
            (_, v) => {
                base.insert(k, v);
            }
        }
    }
}

fn id_of(v: &Value) -> Option<&str> {
    v.get("id")?.as_str()
}
