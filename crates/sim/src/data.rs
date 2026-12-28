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
    pub night: NightDef,
    /// What everybody in an act is dipped in, by name.
    pub layers: BTreeMap<String, LayerDef>,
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
    pub handstand: Handstand,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Handstand {
    /// Speeds of the jump from your hands, and seconds after a slam landing it is there.
    pub jump: f32,
    pub window: f32,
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
    pub flies: f32,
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
    /// Seconds. 0 means you can't load it yourself.
    #[serde(default)]
    pub reload: f32,
    /// Shells go in one by one, each this long, after `reload` seconds to open it. 0 loads everything at the end of `reload`.
    #[serde(default)]
    pub by_one: f32,
    /// What goes into it, for texts that talk about shells. Nothing means shells.
    #[serde(default)]
    pub shell: String,
    /// Cards that never come for it, by their names in `run.toml`.
    #[serde(default)]
    pub never: Vec<Stat>,
    /// Seconds before it can be used after taking it out.
    #[serde(default)]
    pub draw: f32,
    pub attack: Attack,
    /// The first attack is a row of different blows, one after the other. Without any it's always the same one.
    #[serde(default)]
    pub row: Vec<Blows>,
    /// Seconds without a blow until the row starts again.
    #[serde(default)]
    pub row_ends: f32,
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
    /// Places that share parts with another place: for each such place, what its parts call their place.
    /// A part whose `place` is not a place of its own fits every place mapped to it.
    #[serde(default)]
    pub fits: BTreeMap<String, String>,
    /// Extra attacks a part uses, by the name in its `act`.
    #[serde(default)]
    pub acts: BTreeMap<String, Attack>,
}

/// One blow in a row. Numbers that are left out stay as they are in `[attack]`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Blows {
    /// Which movement the picture shows: "right", "left", "hook" or "smash".
    pub how: String,
    /// So many times the damage, the push and the range of `[attack]`.
    #[serde(default = "one")]
    pub damage: f32,
    #[serde(default = "one")]
    pub push: f32,
    /// So many times the wait after it.
    #[serde(default = "one")]
    pub cooldown: f32,
    pub windup: Option<f32>,
    pub lift: Option<f32>,
    pub angle: Option<f32>,
    #[serde(default = "one")]
    pub range: f32,
    pub most: Option<u32>,
    pub flings: Option<bool>,
    pub topples: Option<f32>,
    /// This part of the push goes to your left.
    #[serde(default)]
    pub across: f32,
}

impl Weapon {
    /// The first attack as it is at this place in the row.
    pub fn blow(&self, at: usize) -> Attack {
        let mut a = self.attack.clone();
        let Some(b) = self.row.get(at) else { return a };
        a.damage *= b.damage;
        a.push *= b.push;
        a.cooldown *= b.cooldown;
        a.across = b.across;
        a.windup = b.windup.unwrap_or(a.windup);
        a.lift = b.lift.unwrap_or(a.lift);
        a.angle = b.angle.unwrap_or(a.angle);
        a.range *= b.range;
        a.most = b.most.unwrap_or(a.most);
        a.flings = b.flings.unwrap_or(a.flings);
        a.topples = b.topples.unwrap_or(a.topples);
        a
    }
    /// Whether a card does something for it, and may come.
    pub fn takes(&self, stat: Stat, card: &CardDef) -> bool {
        // More shells do nothing for a gun that only ever holds one.
        (self.reloads() || !card.magazine) && (self.magazine != 1 || stat != Stat::Capacity) && !self.never.contains(&stat)
    }
    /// It runs out, and you can load it by hand. With `reload = 0` something else has to put its shells in.
    pub fn reloads(&self) -> bool {
        self.magazine > 0 && self.reload > 0.0
    }
    /// Not enough in there for one shot. With two shells a shot, a single one is as good as none.
    pub fn empty(&self, loaded: u32) -> bool {
        self.magazine > 0 && loaded < self.attack.cost.clamp(1, self.magazine)
    }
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

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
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
    /// Each of two lines starts this far to its side of you, in metres.
    pub apart: f32,
    /// The two lines cross this far ahead, in metres.
    pub meets: f32,
    /// A hit from both barrels close to where they meet is worth this many times as much.
    pub meets_damage: f32,
    /// How thick a line is.
    pub thickness: f32,
    pub pierce: bool,
    /// The pellets go out in a row this wide, in degrees.
    pub fan: f32,
    /// Full angle of a cone, in degrees.
    pub angle: f32,
    /// A cone hits only this many people, those closest to where you look first. 0 means everyone.
    pub most: u32,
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
    /// The push is multiplied by this for somebody who is in the air. 0 means no change.
    pub air_push: f32,
    /// Whoever it hits goes at least this far above the highest place you will be, wherever you are now. Heavy ones that
    /// many times less. 0 is only `lift`.
    pub above: f32,
    /// Whoever it hits flies, and hurts those they hit.
    pub flings: bool,
    /// A second attack that doesn't keep you from shooting: it only waits for itself. For the ones seen from outside, where
    /// the camera going out and back must not cost you a shot.
    pub free: bool,
    /// How many blows it counts as for somebody who only falls after a few. 0 is the same as 1.
    pub topples: f32,
    /// Somebody just out of reach in front of you: you step in this fast.
    pub steps_in: f32,
    /// Somebody you threw into the air may be this much further away: you jump up to them with the blow.
    pub leaps: f32,
    /// This part of the push goes to your left. For blows in a row.
    pub across: f32,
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
    /// Every shot needs a press of its own. Holding the button does nothing more.
    pub each: bool,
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
    /// Throws you along where you look: this many metres a second, and this much upwards.
    pub launch: f32,
    pub launch_up: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mind {
    #[default]
    Stand,
    Chase,
    Hover,
    /// Sits there. Nothing moves it.
    Sit,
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
    /// A small boss: too big to be knocked down, caught or carried, but walks like everybody.
    #[serde(default)]
    pub small: bool,
    /// The ground shakes when it hits it: how wide, and how much that hurts. Whoever is in the air feels nothing.
    #[serde(default)]
    pub quake: [f32; 2],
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
    /// So many blows close after each other until it falls over. Until then it only sways. 0 falls at once.
    #[serde(default)]
    pub footing: f32,
    /// How many kills it counts as, for your candle, your health and the next level-up. 0 is the same as 1.
    #[serde(default)]
    pub worth: u32,
    /// Seconds until it stands up again. 0 means it stays dead.
    #[serde(default)]
    pub respawn: f32,
    /// Jumps onto things up to this high to get to you.
    #[serde(default)]
    pub climb: f32,
    /// Steps over walls up to this high without going around. 0 is the usual low step.
    #[serde(default)]
    pub steps: f32,
    /// Whatever would throw them or knock them down makes them fall over like a tree instead, and they stay down.
    #[serde(default)]
    pub fall: Option<Fall>,
    /// How much of your own movement they count on when they run to you. 1 is all of it, 0 runs at where you are.
    #[serde(default)]
    pub lead: f32,
    /// This many come out side by side.
    #[serde(default)]
    pub row: u32,
    /// Slams on it until it's broken, whatever they do otherwise.
    #[serde(default)]
    pub slams: f32,
    /// Who comes out of it when it dies.
    #[serde(default)]
    pub splits: BTreeMap<String, u32>,
    /// What it can wear in later acts, one for each.
    #[serde(default)]
    pub dress: Vec<Dress>,
    /// Without one it's a dummy.
    #[serde(default)]
    pub attack: Option<Blow>,
}
/// Something they wear, and what it changes.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Dress {
    pub name: String,
    /// What it looks like, and where: "head", "hands" or "body".
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub on: String,
    /// The first hit only knocks it off.
    pub pot: bool,
    /// Reaches this much further.
    pub reach: f32,
    /// Runs this many times more, one after the other.
    pub runs: u32,
    /// Spits this many balls more.
    pub balls: u32,
    /// Something falls to the ground when they die, and bursts: how much it hurts, and how wide.
    pub bang: [f32; 2],
}
impl Enemy {
    /// Nothing pushes, throws or catches it.
    pub fn fixed(&self) -> bool {
        self.mind == Mind::Sit
    }
    /// It stays on its feet, whatever you do.
    pub fn stays(&self) -> bool {
        self.fixed() || self.small
    }
    /// What kills or breaks anybody at once doesn't work on it.
    pub fn lasts(&self) -> bool {
        self.stays() || self.boss
    }
    /// Something you can break, not somebody.
    pub fn thing(&self) -> bool {
        self.fixed() && self.attack.is_none()
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Fall {
    /// What it does to everybody it lands on. You only take as much as from the attack.
    pub damage: f32,
    /// How wide the falling body hurts.
    pub wide: f32,
    /// Seconds to fall like a tree.
    pub time: f32,
    /// Seconds it lies there, and seconds to get up.
    pub lies: f32,
    pub rises: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BlowKind {
    /// Hits whoever is still close when the wind-up ends.
    #[default]
    Claw,
    /// A stab from above, with a longer warning.
    Stab,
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
    /// This many hits in a row, so many seconds apart.
    pub hits: u32,
    pub apart: f32,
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
    pub intro: IntroDef,
    pub level: LevelDef,
    pub cards: BTreeMap<Stat, CardDef>,
}
/// How long the short intro before a boss or a small boss holds everything still.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntroDef {
    pub seconds: f32,
    /// How long you hold jump to end it sooner.
    pub hold: f32,
}
/// What everybody in an act is dipped in.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LayerDef {
    pub name: String,
    /// Switched on yet.
    #[serde(default)]
    pub on: bool,
    /// The first hit only cracks this shell.
    #[serde(default)]
    pub shell: bool,
    /// A hit this hard breaks shell and body at once.
    #[serde(default)]
    pub hard: f32,
}

/// A part of the night: some rooms, somebody at the end, and a quiet place.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActDef {
    pub name: String,
    pub rooms: Vec<String>,
    /// Minutes into a normal night. The room in which they pass is the last one before the boss.
    pub until: f32,
    /// Maps with a boss. One of them is it tonight.
    pub boss: Vec<String>,
    #[serde(default)]
    pub after: String,
    /// This many times more people than `[room]` says, with this much more health, who hurt this much more.
    #[serde(default = "one")]
    pub people: f32,
    #[serde(default = "one")]
    pub tougher: f32,
    #[serde(default = "one")]
    pub harder: f32,
    /// Who else comes among the normal ones, and which part of them.
    #[serde(default)]
    pub others: BTreeMap<String, f32>,
    /// What everybody here is dipped in, by the name in layers.toml.
    #[serde(default)]
    pub layer: String,
}
fn one() -> f32 {
    1.0
}
/// How long nights are, what makes them harder, and what comes after the King.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NightDef {
    pub minutes: [f32; 3],
    pub names: [String; 3],
    pub tougher: [f32; 3],
    pub harder: [f32; 3],
    pub bosses: [f32; 3],
    pub ahead: f32,
    pub learns: u32,
    pub small: SmallDef,
    pub arm: Vec<ArmDef>,
    pub ready: Vec<ReadyDef>,
    pub ash: AshDef,
}
impl NightDef {
    pub fn step(&self, id: &str) -> Option<&StepDef> {
        self.arm.iter().flat_map(|a| &a.step).find(|s| s.id == id)
    }
}
/// Somebody big in a normal room. At most one in an act.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SmallDef {
    /// One for each act.
    pub who: Vec<String>,
    /// The one who only walks by, how likely it is in a room, and how fast.
    pub stroller: String,
    /// He comes this many seconds into the fight, between these two.
    pub comes: [f32; 2],
    pub walks: f32,
    pub pace: f32,
    /// How often somebody big is behind a question mark. Otherwise so many times more people.
    pub unknown: f32,
    pub crowd: f32,
    /// So many times more health in each act.
    pub tougher: Vec<f32>,
    /// How many people come besides.
    pub people: f32,
    /// Teeth it loses.
    pub teeth: u32,
    /// The part of its health that a hit costs while it takes a breath.
    pub swallow: f32,
    /// How the stroller turns around: seconds of warning, seconds of turning, how fast it goes, how far the arms reach,
    /// how much they hurt, and seconds between two of them.
    pub twirl: [f32; 6],
    /// Between these heights over the ground the arms go by.
    pub arms: [f32; 2],
}
/// One arm of the tree. Its steps open one after the other.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArmDef {
    pub id: String,
    pub name: String,
    pub step: Vec<StepDef>,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepDef {
    pub id: String,
    pub name: String,
    pub text: String,
    #[serde(default)]
    pub much: Vec<f32>,
}
/// A night that is put together already.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadyDef {
    pub id: String,
    pub name: String,
    pub text: String,
    pub with: Vec<String>,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AshDef {
    pub candle: f32,
    pub tougher: f32,
    pub harder: f32,
    pub pays: f32,
    pub exit: u32,
    pub bosses: u32,
    pub fine: usize,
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
    /// A small boss, and what they leave.
    Small,
    /// Red, and nothing on it says what is in there. Something special, never a small boss.
    Question,
    /// The quiet room with the stall and the smith, instead of a reward.
    Shop,
    /// A taller candle for the rest of the run.
    Wax,
    /// Nothing, only the way on.
    Onward,
    /// The way home, with everything you have.
    Home,
    /// Past the King, into the ash.
    Ash,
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
    pub cursed: f32,
    pub small: f32,
    pub question: f32,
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
    /// What it does for everybody else, once they wear it in the ash.
    #[serde(default)]
    pub crowd: String,
    /// What it is about for weapons that don't reload.
    #[serde(default)]
    pub close: Option<CloseDef>,
    #[serde(default)]
    pub stitch: BTreeMap<String, StitchDef>,
}
impl MaskDef {
    /// What it does, how it grows, and the name the rules know that by. `loads` is whether your weapon reloads.
    pub fn says(&self, loads: bool) -> (&str, &str, &str) {
        match self.close.as_ref().filter(|_| !loads) {
            Some(c) => (&c.text, &c.grows, &c.by),
            None => (&self.text, &self.grows, &self.by),
        }
    }
}
/// The same mask in other hands.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CloseDef {
    pub text: String,
    pub grows: String,
    pub by: String,
    /// So many hits one after the other are a row, for a weapon that has no row of its own.
    pub row: u32,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StitchDef {
    pub name: String,
    pub text: String,
    #[serde(default)]
    pub magazine: bool,
    /// The numbers it works with.
    #[serde(default)]
    pub much: Vec<f32>,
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
    /// How many more shells fit in.
    #[serde(default)]
    pub shells: i64,
    /// The second attack it brings, one of `others` in the weapon's file.
    #[serde(default)]
    pub second: String,
    /// When more than one place would take it, it goes here first.
    #[serde(default)]
    pub prefers: String,
    /// An attack in the weapon's `acts` that it uses.
    #[serde(default)]
    pub act: String,
    /// Numbers the rules need for what it does, in the order they read them.
    #[serde(default)]
    pub much: Vec<f32>,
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
    /// Only a boss leaves it.
    #[serde(default)]
    pub boss: bool,
    /// Something of it is still missing, like its model: it doesn't come up, and isn't on the grey room's table either.
    #[serde(default)]
    pub waits: bool,
    /// Not for these weapons.
    #[serde(default)]
    pub not: Vec<String>,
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
        for id in self.act.iter().flat_map(|a| a.rooms.iter().chain(&a.boss).chain([&a.after])).chain([&self.shop.map]) {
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
    /// The button can be up for so many seconds between two presses, and it burns on.
    pub gap: f32,
    /// Presses this many seconds after it went out still count as one row.
    pub row: f32,
    /// The most presses one row can hold.
    pub press_most: u32,
    /// The ring of fire around you when you press the button: how wide, how hard, and how far it pushes.
    pub ring: f32,
    pub ring_damage: f32,
    pub ring_push: f32,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CandleDef {
    pub seconds: f32,
    pub crowd: f32,
    pub faster: f32,
    /// Never this many times faster than in the first room.
    pub faster_most: f32,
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
    /// The part of everybody who wears something from the second act on.
    pub dressed: f32,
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
    /// More enemies.
    Difficulty,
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
    /// Whether this room wears its act's layer.
    #[serde(default)]
    pub layer: bool,
    /// Where somebody sells things.
    pub stall: Option<Spot>,
    /// Where somebody works on your weapon.
    pub smith: Option<Spot>,
    pub boss: Option<BossDef>,
    pub rail: Vec<RailDef>,
}
/// A float on rails that you can push: hit it, or run into it.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct RailDef {
    /// Every box whose id begins like this belongs to it.
    pub float: String,
    /// What hangs on it.
    #[serde(default)]
    pub model: String,
    /// The middle of its floor and how big it is, for whoever stands in the way.
    pub mid: Vec3,
    pub size: Vec3,
    /// This far to both sides from where the map has it.
    pub way: Vec3,
    /// How much of your speed it takes on, what a hit gives it, the most of it, and what it loses every second.
    pub light: f32,
    pub hit: f32,
    pub most: f32,
    pub drag: f32,
    /// Faster than this it runs people over, for this much damage per m/s.
    pub from: f32,
    pub damage: f32,
}
/// Somebody at the end of an act. One of `judges`, `flood` and `king` says how the fight goes.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BossDef {
    pub name: String,
    /// The model of their face, for the posters and the clock.
    #[serde(default)]
    pub face: String,
    /// Hurting them to death gives back this many full candles.
    pub wax: f32,
    /// Once the waves are over there are always about this many others. More every `every` seconds.
    pub keep: usize,
    pub every: f32,
    pub who: BTreeMap<String, u32>,
    /// Items they leave behind. You take one.
    #[serde(default)]
    pub drop: Vec<String>,
    /// Rounds a fight has. In one round it can lose only its share of the health it started with.
    #[serde(default = "rounds_default")]
    pub rounds: u32,
    /// Seconds it breaks free between two rounds.
    #[serde(default = "free_default")]
    pub free: f32,
    /// How close it has to come to you by itself, and how often.
    #[serde(default = "close_default")]
    pub close: f32,
    #[serde(default = "close_every_default")]
    pub close_every: f32,
    /// Stay this far away and it throws more at you.
    #[serde(default = "far_default")]
    pub far: f32,
    pub judges: Option<JudgesDef>,
    pub flood: Option<FloodDef>,
    pub king: Option<KingDef>,
}
fn rounds_default() -> u32 { 3 }
fn free_default() -> f32 { 1.5 }
fn close_default() -> f32 { 3.2 }
fn close_every_default() -> f32 { 10.0 }
fn far_default() -> f32 { 20.0 }
/// Three on a stand. Each of them forbids something, and all of them throw fire when you do it anyway.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JudgesDef {
    /// Who sits there, and what holds the stand up.
    pub judge: String,
    pub leg: String,
    pub seat: Vec<Seat>,
    /// Who else sits there once they know you.
    pub extra: Option<Seat>,
    pub legs: Vec<Vec3>,
    /// The `id` of the box they sit on, and where that is once the legs are broken.
    pub stand: String,
    /// What hangs on it.
    #[serde(default)]
    pub stand_model: String,
    pub down_at: Vec3,
    pub down_size: Vec3,
    /// Seconds from the last leg to the fall.
    pub creak: f32,
    /// Seconds on the ground, seconds slower than `slow`.
    pub ground: f32,
    pub still: f32,
    pub slow: f32,
    /// Hit one of them or a leg from this close, and for `flinch` seconds nothing you do counts.
    pub near: f32,
    pub flinch: f32,
    /// How many balls they throw together, seconds between two of them, and seconds of peace after that.
    pub balls: u32,
    pub apart: f32,
    pub peace: f32,
    /// Seconds one who jumped down stays on the ground, how long the jump takes, and how fast it walks there.
    pub stay: f32,
    pub jump: f32,
    pub walk: f32,
    /// The sign slammed on the ground: warning, how far the wave runs, how fast, what it does.
    pub slam: [f32; 4],
    /// The sign swung in a circle above your knees: warning, how far, what it does.
    pub sweep: [f32; 3],
    /// Bad marks: warning, how slow they fly, what they do, how wide they burst, and what one sent back does.
    pub mark: [f32; 5],
    /// Seconds between two attacks on the ground, and how many marks come at once.
    pub rest: f32,
    pub marks: u32,
    /// Seconds between volleys thrown at somebody who stays far away.
    pub far_every: f32,
    /// How many can be on the ground at once in the first round, how many more in each round, and how much faster attacks get.
    pub downs: u32,
    pub more_down: u32,
    pub faster: f32,
}
/// A barrel in a street that floods. The water stops at one height after the other and hurts whoever stands in it.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FloodDef {
    pub barrel: String,
    /// It floats around this point, this far out, once in so many seconds.
    pub at: Vec3,
    pub out: f32,
    pub round: f32,
    /// The box that is the water, and how high its top gets step by step. The first is a dry street.
    pub water: String,
    pub levels: Vec<f32>,
    /// Seconds until the next step, how fast it rises, what it does to you and how often.
    pub every: f32,
    pub rise: f32,
    pub hurts: f32,
    pub again: f32,
    /// How long you can stand in it before it hurts. For weapons that have to be close: so many times longer, and this
    /// much of the hurt.
    pub dry: f32,
    pub near: [f32; 2],
    /// Balls of wax: seconds between two, how many with the extra trick, how fast, what they do to you, how wide.
    pub throws: f32,
    pub many: u32,
    pub fast: f32,
    pub damage: f32,
    pub burst: f32,
    /// What one that you send back does to it, and seconds it is open after that. Open, everything hurts it `soft` times more.
    pub back: f32,
    pub open: f32,
    pub soft: f32,
    /// Metres a second it drifts to you when it has to come within reach.
    #[serde(default = "come_default")]
    pub come: f32,
    /// Seconds between two balls of wax at somebody who stays far away.
    #[serde(default = "far_throw_default")]
    pub far_throw: f32,
}
fn come_default() -> f32 { 11.0 }
fn far_throw_default() -> f32 { 1.2 }
/// The King on his float. While the drums play nobody dies.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KingDef {
    pub king: String,
    pub cart: String,
    pub carts: u32,
    /// Where he sits on the float.
    pub seat: Vec3,
    /// Every box whose id begins like this is the float. It goes back and forth this far, this fast.
    pub float: String,
    /// What hangs on it.
    #[serde(default)]
    pub model: String,
    pub way: Vec3,
    pub speed: f32,
    /// The drums go around it in a circle like this, once in so many seconds.
    pub ring: [f32; 2],
    pub round: f32,
    /// Seconds between two things he does: with drums, and without.
    pub calm: f32,
    pub angry: f32,
    /// The staff on the floor: the warning, how wide, what it does.
    pub quake: [f32; 3],
    /// Fire: the warning, how many balls, how fast, what each does, how wide.
    pub fire: [f32; 5],
    /// The hand: the warning, how far it goes, what it does.
    pub hand: [f32; 3],
}
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seat {
    pub at: Vec3,
    pub rule: Rule,
}
/// What a judge forbids.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Rule {
    /// Staying on the ground.
    Ground,
    /// Standing still.
    Still,
    /// Using your second attack.
    Second,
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
    /// Polished: how little your feet hold on it, from 0 to 1.
    #[serde(default)]
    pub slick: f32,
    /// Wood that somebody heavy can slam through. It breaks in pieces of about five metres.
    #[serde(default)]
    pub weak: bool,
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
            night: part(raw.get("night").cloned(), "night")?,
            layers: parts(&raw, "layers")?,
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
        for (id, w) in &self.weapons {
            if let Some(b) = w.row.iter().find(|b| !["right", "left", "hook", "smash"].contains(&b.how.as_str())) {
                return Err(format!("weapons.{id}: a blow in the row is \"{}\", and there is only right, left, hook and smash", b.how));
            }
        }
        if self.weapons.is_empty() || self.maps.is_empty() {
            return Err("at least one weapon and one map are needed".into());
        }
        for (id, e) in &self.enemies {
            if !(e.weight > 0.0 && e.width > 0.0 && e.height >= e.width) {
                return Err(format!("enemies/{id}: weight and width must be more than 0, and height at least width"));
            }
            if let Some(f) = e.fall && !(f.damage > 0.0 && f.wide > 0.0 && f.time > 0.0) {
                return Err(format!("enemies/{id}: fall needs damage, wide and time above 0"));
            }
        }
        let kinds = self.enemies.values().flat_map(|e| e.splits.keys()).chain(self.run.act.iter().flat_map(|a| a.others.keys()));
        if let Some(k) = kinds.into_iter().find(|k| !self.enemies.contains_key(*k)) {
            return Err(format!("there is no enemy called \"{k}\""));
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
            if let Some(b) = map.room.as_ref().and_then(|r| r.boss.as_ref()) {
                self.check_boss(map, b).map_err(|e| format!("maps/{id}: {e}"))?;
            }
            for r in map.room.iter().flat_map(|r| &r.rail) {
                if r.float.is_empty() || r.way.length() < 0.1 || !map.boxes.iter().any(|b| b.id.starts_with(&r.float)) {
                    return Err(format!("maps/{id}: the rail \"{}\" needs a way, and boxes whose id begins like that", r.float));
                }
            }
            if map.course.as_ref().is_some_and(|c| c.gate.len() < 2) {
                return Err(format!("maps/{id}: a course needs at least two gates"));
            }
        }
        for (id, l) in &self.layers {
            if l.shell && l.hard <= 0.0 {
                return Err(format!("layers/{id}: shell needs hard above 0"));
            }
        }
        for a in &self.run.act {
            if a.rooms.is_empty() || a.boss.is_empty() || a.until.is_nan() {
                return Err(format!("run: the act \"{}\" needs rooms, a boss and minutes", a.name));
            }
            if !a.layer.is_empty() && !self.layers.contains_key(&a.layer) {
                return Err(format!("run: the act \"{}\" is dipped in \"{}\", which is no layer", a.name, a.layer));
            }
            if let Some(b) = a.boss.iter().find(|b| self.maps.get(*b).and_then(|m| m.room.as_ref()).is_none_or(|r| r.boss.is_none())) {
                return Err(format!("run: nobody waits in \"{b}\", it needs a [room.boss]"));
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
            let Some(def) = self.weapons.get(weapon) else {
                return Err(format!("parts/{weapon}: there is no weapon called \"{weapon}\""));
            };
            for (id, p) in all {
                crate::gifts::fit(self, &BTreeMap::new(), weapon, &[id.clone()]).map_err(|e| format!("parts/{weapon}: {id}: {e}"))?;
                let second = &p.second;
                if !second.is_empty() && !def.others.contains_key(second) {
                    return Err(format!("parts/{weapon}: {id}: the weapon has no second attack \"{second}\""));
                }
                let fits = def.places.iter().any(|place| place == &p.place || def.fits.get(place) == Some(&p.place));
                if !fits {
                    return Err(format!("parts/{weapon}: {id}: the weapon has no place \"{}\"", p.place));
                }
                if !p.prefers.is_empty() && !def.places.iter().any(|place| place == &p.prefers && (place == &p.place || def.fits.get(place) == Some(&p.place))) {
                    return Err(format!("parts/{weapon}: {id}: it prefers \"{}\", which is not a place it fits", p.prefers));
                }
                if !p.act.is_empty() && !def.acts.contains_key(&p.act) {
                    return Err(format!("parts/{weapon}: {id}: the weapon has no attack \"{}\" in its acts", p.act));
                }
            }
        }
        for (weapon, w) in &self.weapons {
            for (place, kind) in &w.fits {
                if !w.places.contains(place) {
                    return Err(format!("weapons.{weapon}: fits names \"{place}\", which is not one of its places"));
                }
                if w.places.contains(kind) {
                    return Err(format!("weapons.{weapon}: fits says \"{place}\" shares parts with \"{kind}\", which is a place of its own"));
                }
            }
        }
        for (id, i) in &self.items {
            let known = |w: &String| self.weapons.get(w).is_some_and(|w| i.second.is_empty() || w.others.contains_key(&i.second));
            if !(i.weapon.is_empty() && i.second.is_empty() || known(&i.weapon)) {
                return Err(format!("items: {id}: there is no weapon \"{}\" with a second attack \"{}\"", i.weapon, i.second));
            }
        }
        for r in self.run.act.iter().flat_map(|a| a.rooms.iter().chain(&a.boss)) {
            let Some(room) = self.maps.get(r).map(|m| &m.room) else {
                return Err(format!("run: there is no map \"{r}\""));
            };
            if room.as_ref().is_none_or(|r| r.door.is_empty() || r.exit.is_empty() || r.wave.is_empty()) {
                return Err(format!("maps/{r}: to be in a run it needs a [room] with doors, exits and waves"));
            }
        }
        let n = &self.night;
        if n.minutes.iter().any(|m| *m <= 0.0) || n.ash.exit == 0 || n.ash.bosses == 0 {
            return Err("night: minutes, exit and bosses must be more than 0".into());
        }
        if let Some(w) = n.ready.iter().flat_map(|r| &r.with).find(|w| n.step(w).is_none()) {
            return Err(format!("night: there is no step \"{w}\" in any arm"));
        }
        let s = &n.small;
        if s.who.is_empty() {
            return Err("night: [small] needs somebody in `who`".into());
        }
        if let Some(w) = s.who.iter().chain([&s.stroller]).find(|w| self.enemies.get(*w).is_none_or(|e| !e.small || e.mind != Mind::Chase)) {
            return Err(format!("night: \"{w}\" has to be an enemy with small = true and mind = \"chase\""));
        }
        if self.run.act.is_empty() || self.run.cards.len() < 3 || self.run.candle.seconds <= 0.0 || self.run.intro.seconds <= 0.0 {
            return Err("run: it needs a room, three cards, a candle that lasts more than 0 seconds and an intro that lasts more than 0".into());
        }
        Ok(())
    }
}

impl Data {
    fn check_boss(&self, map: &MapDef, b: &BossDef) -> Result<(), String> {
        let there = |k: &String| self.enemies.contains_key(k).then_some(()).ok_or(format!("the boss needs \"{k}\", which is no enemy"));
        let fixed = |k: &String| there(k).and_then(|_| self.enemies[k].fixed().then_some(()).ok_or(format!("\"{k}\" needs mind = \"sit\"")));
        let boxed = |id: &String| map.boxes.iter().any(|x| x.id.starts_with(id.as_str())).then_some(()).ok_or(format!("there is no box with the id \"{id}\""));
        b.who.keys().try_for_each(there)?;
        if let Some(i) = b.drop.iter().find(|i| !self.items.contains_key(*i)) {
            return Err(format!("the boss leaves \"{i}\", which is no item"));
        }
        if b.who.is_empty() || [b.judges.is_some(), b.flood.is_some(), b.king.is_some()].iter().filter(|x| **x).count() != 1 {
            return Err("a boss needs others who come, and one of [room.boss.judges], flood and king".into());
        }
        if let Some(j) = &b.judges {
            (fixed(&j.judge)?, fixed(&j.leg)?, boxed(&j.stand)?);
            if j.seat.is_empty() || self.enemies[&j.judge].attack.is_none() {
                return Err("the judges need seats, and an attack".into());
            }
        }
        if let Some(f) = &b.flood {
            (fixed(&f.barrel)?, boxed(&f.water)?);
            if f.levels.is_empty() {
                return Err("the flood needs at least one level".into());
            }
        }
        if let Some(k) = &b.king {
            (fixed(&k.king)?, fixed(&k.cart)?, boxed(&k.float)?);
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
