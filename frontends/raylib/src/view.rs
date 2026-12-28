//! Draws the game and gives it feel. Reads the rules, never changes them.

use crate::doors::{self, Doors};
use crate::crowd::{self, Crowd, Many};
use crate::feel::{Feel, Settings};
use crate::files::Files;
use crate::gfx::{Air, Camera, Finish, Fire, Gfx, Surface, Loose, Mat4, Mesh, Paint, Rgb, Shape, hex};
use crate::light::{Light, Night, Probe};
use crate::models::{self, Held, Look, NECK, PERSON_HEIGHT, Person, Stranger, SHOULDER};
use crate::sound::Sounds;
use glam::{EulerRot, Quat};
use sim::data::{BlowKind, MapDef};
use sim::collide::Solid;
use sim::enemy::{Act, BALL_PULL, Enemy};
use sim::player::flat;
use sim::replay::Ghost;
use sim::run::Phase;
use sim::world::Timed;
use sim::{DT, Event, Rng, Sim, Vec3, angle_diff, look_dir};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use toml::{Table, Value};

mod blaze;
mod den;
mod six;
mod tail;
mod hooks;
mod glass;
mod fists;
mod hand;
mod judges;
mod movers;
mod outside;
mod catch;
mod screw;
mod susan;
pub use hand::fallen::Fallen;
pub(crate) use outside::cover;

pub struct Picture {
    fine: i32,
    smooth: i32,
    palette: Vec<f32>,
    pub air: Air,
    pub fov: f32,
    weapon_fov: f32,
    poses: f32,
    looks: BTreeMap<String, Look>,
}

impl Picture {
    pub fn load(raw: &Table) -> Result<Picture, String> {
        let t = raw.get("look").and_then(Value::as_table).ok_or("data/look.toml is missing")?;
        let num = |k: &str| {
            t.get(k)
                .and_then(|v| v.as_float().or(v.as_integer().map(|i| i as f64)))
                .map(|v| v as f32)
                .ok_or(format!("look: {k} is missing or isn't a number"))
        };
        let col = |k: &str| t.get(k).and_then(Value::as_str).map(hex).ok_or(format!("look: {k} is missing"));
        // Light adds up, colours on a screen don't. This turns one into the other.
        let light = |k: &str| -> Result<Vec3, String> {
            let c = col(k)?.map(|c| (c as f32 / 255.0).powf(2.2));
            Ok(Vec3::from(c) * num(&format!("{k}_power"))?)
        };
        let list = |k: &str| -> Option<Vec3> {
            let v: Vec<f32> = t.get(k)?.as_array()?.iter().filter_map(|v| v.as_float().or(v.as_integer().map(|i| i as f64))).map(|v| v as f32).collect();
            (v.len() == 3).then(|| Vec3::from_slice(&v))
        };
        Ok(Picture {
            fine: (num("fine")? as i32).clamp(1, 4),
            smooth: num("smooth")? as i32,
            palette: raw
                .get("picture")
                .and_then(|p| p.get("palette")?.as_array())
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .flat_map(|c| hex(c).map(|c| c as f32 / 255.0))
                .chain(std::iter::repeat(0.0))
                .take(96)
                .collect(),
            air: Air {
                top: col("sky_top")?,
                mid: col("sky_middle")?,
                low: col("sky_low")?,
                far: num("fog_far")?.max(1.0),
                grain: num("grain")?,
                candle: num("candle")?,
                night: Night {
                    moon_from: list("moon_from").ok_or("look: moon_from needs three numbers")?.normalize_or(Vec3::Y),
                    moon: light("moon")?,
                    above: light("above")?,
                    below: light("below")?,
                    detail: num("light_detail")?.clamp(0.1, 4.0),
                },
                weather: Default::default(),
            },
            fov: num("fov")?,
            weapon_fov: num("weapon_fov")?,
            poses: num("poses")?.max(1.0),
            looks: t
                .get("looks")
                .and_then(Value::as_table)
                .into_iter()
                .flatten()
                .map(|(k, v)| {
                    let color = hex(v.get("color").and_then(Value::as_str).unwrap_or("#ff00ff"));
                    let name = v.get("paint").and_then(Value::as_str).unwrap_or("plain");
                    let paint = Paint::named(name).ok_or(format!("look: {k} has paint = \"{name}\", which doesn't exist"))?;
                    let trim = v.get("trim").and_then(Value::as_str).map(hex);
                    Ok((k.clone(), Look { color, paint, trim }))
                })
                .collect::<Result<_, String>>()?,
        })
    }
}

/// You, among the numbers of the enemies.
const ME: u32 = u32::MAX;
/// Where the light of what's on rails is kept.
const FLOATS: u32 = u32::MAX - 100;

struct Bit {
    at: Vec3,
    vel: Vec3,
    size: f32,
    color: Rgb,
    left: f32,
    spin: f32,
    /// Leaves a splat where it lands.
    wet: bool,
    /// Dust floats and shrinks.
    dust: bool,
    glow: bool,
}

/// Light on its way from somebody you killed into your candle.
struct Soul {
    from: Vec3,
    /// 0 to 1.
    t: f32,
    /// How bright: more kills in a row, more light.
    strong: f32,
    side: f32,
    /// How much the candle leaps when it gets there.
    gives: f32,
}
/// Seconds it takes, and how many there can be. More than that go into the ones that are flying already.
const FLIES: f32 = 0.62;
const SOULS: usize = 9;
/// A blow that runs over the ground, cut in dashes like in a woodcut.
struct Ring {
    at: Vec3,
    wide: f32,
    age: f32,
    color: Rgb,
}
/// Seconds until it's as wide as it gets, and until it's gone.
const RUNS: (f32, f32) = (0.22, 0.34);
/// Seconds the ground stays up after a slam, until it has sunk back.
const STAYS: f32 = 0.9;
/// Below this part of your health the edges turn red and your heart beats.
const LOW_HEALTH: f32 = 0.35;
/// Seconds the thread between two rings shines after a wound went along it.
const SHARED: f32 = 0.35;

struct Stain {
    at: Mat4,
    mesh: usize,
    light: Probe,
}

/// A map, ready to draw.
struct Scene {
    level: Mesh,
    movers: movers::Moving,
    sky: Mesh,
    land: Option<Mesh>,
    light: Light,
    /// The light on the map, as a picture.
    dots: (usize, Vec<u8>),
}

impl Scene {
    fn new(def: &MapDef, solid: &Solid, pic: &Picture) -> Scene {
        Plan::new(def, solid, &pic.looks, pic.air.night, false).build(&pic.air)
    }
}

/// A map worked out, but not on the graphics card yet. Any thread can do this part.
struct Plan {
    shape: Shape,
    movers: Vec<(movers::What, Shape)>,
    land: Option<Shape>,
    light: Light,
    dots: (usize, Vec<u8>),
}

impl Plan {
    fn new(def: &MapDef, solid: &Solid, looks: &BTreeMap<String, Look>, night: Night, quietly: bool) -> Plan {
        let mut s = Shape::default();
        models::level(&mut s, solid.brushes.iter().filter(|b| !b.weak && !movers::own(def, &b.id, b.rides)), looks);
        let mut glow = models::props(&mut s, &def.prop, solid);
        doors::houses(&mut s, &mut glow, def.room.as_ref().map_or(&[], |r| &r.exit[..]));
        let mut stops = solid.clone();
        stops.brushes.retain(|b| b.visible && !movers::own(def, &b.id, b.rides));
        stops.brushes.extend(glow.stops);
        let light = Light::new(night, stops, glow.lamps);
        // They are lit with the rest, and then cut off again.
        let (what, froms): (Vec<_>, Vec<_>) = movers::parts(def, solid, looks).into_iter().map(|(w, p)| (w, s.join(p))).unzip();
        let dots = light.bake(&mut s, quietly);
        let mut own: Vec<_> = what.into_iter().zip(froms).rev().map(|(w, from)| (w, s.split(from))).collect();
        own.reverse();
        Plan { shape: s, movers: own, land: models::land(&def.prop), light, dots }
    }
    fn build(self, air: &Air) -> Scene {
        let sky = models::sky(air, self.land.is_none());
        Scene { level: self.shape.build(), movers: self.movers.into_iter().map(|(w, s)| (w, s.build())).collect(), sky, land: self.land.map(Shape::build), light: self.light, dots: self.dots }
    }
}

/// Works out the maps of a run in the background, so that going through a door never makes you wait.
struct Ahead {
    done: Receiver<(String, Plan)>,
    stop: Arc<AtomicBool>,
}

impl Ahead {
    fn new(sim: &Sim, pic: &Picture) -> Ahead {
        let (send, done) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let (data, looks, night, halt) = (sim.data.clone(), pic.looks.clone(), pic.air.night, stop.clone());
        std::thread::spawn(move || {
            for id in data.run.maps() {
                let def = &data.maps[id];
                let Ok(solid) = sim::map::build(def) else { continue };
                if halt.load(Ordering::Relaxed) || send.send((id.clone(), Plan::new(def, &solid, &looks, night, true))).is_err() {
                    return;
                }
            }
        });
        Ahead { done, stop }
    }
}
impl Drop for Ahead {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

struct Crack {
    to: Vec3,
    age: f32,
    whip: bool,
    side: f32,
}

pub struct Marker {
    pub age: f32,
    pub kill: bool,
    pub sweet: bool,
    pub damage: f32,
}

/// How much a hit did, thrown up from where it landed.
pub struct Number {
    pub enemy: u32,
    pub at: Vec3,
    pub damage: f32,
    pub sweet: bool,
    pub crit: bool,
    pub kill: bool,
    pub age: f32,
    /// Which way it's thrown, -1 left to 1 right.
    pub side: f32,
}

/// Who you are aiming at, for the crosshair.
#[derive(Clone, Copy)]
pub struct Aim {
    pub id: u32,
    pub far: f32,
    /// In the part of the range where it hits hardest.
    pub strong: bool,
    pub reached: bool,
}

/// A timed press, for the overlay.
pub struct Press {
    pub what: Timed,
    pub ms: f32,
    pub good: bool,
    pub age: f32,
}

/// Where the photo mode looks from.
pub struct Lens {
    pub at: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    /// Radians.
    pub tilt: f32,
    /// Sideways degrees.
    pub fov: f32,
    /// How much stronger your candle is, and how much further you see through the fog.
    pub light: f32,
    pub fog: f32,
    /// Whether you're in the picture.
    pub you: bool,
}

/// What to look at on you, while the game waits.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Focus {
    #[default]
    You,
    Belt,
    /// The mask on this hook.
    Mask(usize),
    Weapon,
    /// One place of the weapon, like "Barrel".
    Place(String),
}

/// The camera in front of the stage: how you are turned, what it looks at, and from how far.
#[derive(Clone, Copy)]
struct Pose {
    turn: f32,
    at: Vec3,
    far: f32,
}

/// Where a mask hangs around your body, in radians from the front, to your right.
const HOOKS: [f32; 6] = [-0.62, 0.52, -1.45, 1.40, -2.3, 2.3];
const BELT: f32 = 0.80;

/// The candle is the clock, so it's big enough to read out of the corner of your eye.
const TALL: f32 = 0.20;

/// With nobody in front of you the aim of Both Barrels stays as if somebody stood this many metres away.
const RESTS: f32 = 5.0;

pub struct View {
    den: den::Den,
    pub pic: Picture,
    /// Every map seen so far, so going through a door never makes you wait.
    scenes: HashMap<String, Scene>,
    ahead: Option<Ahead>,
    now: String,
    /// Light on everyone who moves, by enemy.
    lit: HashMap<u32, (Vec3, Probe)>,
    people: Vec<Stranger>,
    /// You, from outside.
    myself: Person,
    held: Held,
    kit: hand::Kit,
    splats: Vec<Many>,
    blob: Many,
    neighbour: Mesh,
    /// There is ash on the ground here.
    in_ash: bool,
    /// Your steps sound of bone, with Bone Stilts.
    bone: bool,
    /// Seconds until the King breathes again, once it's quiet.
    breathes: f32,
    /// The faces of whoever waits, by the name of their map.
    pub faces: BTreeMap<String, raylib::ffi::RenderTexture2D>,
    /// Who and what comes in one piece.
    things: BTreeMap<String, Many>,
    print: movers::Posters,
    /// How far everything on rails was one tick ago.
    rails: Vec<Vec3>,
    /// The houses you leave through.
    pub doors: Doors,
    /// The masks that can hang from your belt.
    masks: BTreeMap<String, Mesh>,
    stage: Mesh,
    pose: Pose,
    stage_places: Vec<(String, (f32, f32))>,
    /// How much one place of the weapon is looked at, 0 to 1.
    looked_at: f32,
    before: HashMap<u32, (Vec3, f32)>,
    pub last_pos: Vec3,
    rng: Rng,
    pub time: f32,
    // Camera
    eye: f32,
    step_up: f32,
    roll: f32,
    slide_roll: f32,
    /// How long you've been slamming, and whether it throws people when it lands.
    slams: Option<(f32, bool)>,
    /// How far your body is into a slide, seen from outside.
    slid: f32,
    slide_side: f32,
    turn_roll: f32,
    nod: f32,
    dip: f32,
    dip_speed: f32,
    fov_extra: f32,
    shake: f32,
    kick: f32,
    stride: f32,
    moving: f32,
    last_yaw: f32,
    last_pitch: f32,
    /// How much narrower the weapon's view is than the world's.
    lens: f32,
    // Weapon
    sway: (f32, f32),
    weapon_kick: f32,
    weapon_slide: f32,
    // Things in the world
    bits: Vec<Bit>,
    /// Drops that just hit the ground, and how long ago.
    splashes: Vec<(Vec3, f32)>,
    souls: Vec<Soul>,
    /// Wounds that went over from one ring to the other, and how long ago.
    shared: Vec<(Vec3, Vec3, f32)>,
    rings: Vec<Ring>,
    /// Where a slam broke up the ground: where, how wide, how high and how long ago.
    broken: Vec<(Vec3, f32, f32, f32)>,
    /// How much everything sways after the Rum Cake, 0 to 1.
    drunk: f32,
    /// Where the iron ball is in this picture.
    iron: std::cell::Cell<Option<Vec3>>,
    stains: VecDeque<Stain>,
    layer: u32,
    cracks: Vec<Crack>,
    dust_due: f32,
    /// The Piston's launch: waiting on the Lift, time since it started, and time since it fired.
    piston_armed: bool,
    piston_launch: f32,
    piston_fired: f32,
    pub markers: Vec<Marker>,
    pub numbers: Vec<Number>,
    /// The camera of the last picture: where it was, ahead, up, and how wide a slope it sees.
    lens_at: (Vec3, Vec3, Vec3, f32),
    pub aim: Option<Aim>,
    /// Smooth distance to what you look at, for the two-barrel crosshair.
    pub sight: f32,
    /// Half the view, top to bottom, as a slope. Turns angles into places on the screen.
    pub half_view: f32,
    pub presses: VecDeque<Press>,
    /// Where you were hurt from, and how long ago.
    pub hurts: Vec<(Vec3, f32)>,
    /// How far you can see now.
    far: f32,
    /// Seconds since you came into this room, or since something in it changed.
    pub arrived: f32,
    /// Seconds in which you saw none of those who are left.
    pub alone: f32,
    /// The clock everybody but the Gentleman keeps while the picture stands still for him.
    pub still: Option<f32>,
    pub opened: f32,
    /// Seconds since the Neighbour pulled at the mask.
    pub pulled: f32,
    /// The mask that grew last, and how long ago.
    pub grew: Option<(String, f32)>,
    pub edge: f32,
    /// How close the candle is to going out, 0 to 1, and how far through a heartbeat we are.
    dying: f32,
    /// The same for your health.
    weak: f32,
    beat: f32,
    /// The candle as drawn. It follows the real one, so you see it grow.
    wax: f32,
    /// How tall it can get, and how full it has to be for the Neighbour to go.
    most: f32,
    goes_at: Option<f32>,
    /// How you lie there, once a night is over.
    pub fallen: Option<Fallen>,
    blaze: blaze::Blaze,
    six: six::Six,
    tails: tail::Tails,
    /// The Wrecking Ball's claw opens to 1 and closes to 0.
    claw: f32,
    grapple: Option<hooks::Grapple>,
    catch: catch::Catch,
    screw: screw::Screw,
    susan: susan::Susan,
    fists: fists::Fists,
    /// The wheel of the Spur: how far it turned and how fast, and the kicks in a row that raise its sound.
    spur: crate::mounted::Spur,
    spur_steps: u32,
    spur_at: f32,
    /// The Bell Cord's row count last time, so a miss can end it.
    bell_row: u32,
    outside: outside::Outside,
    /// How much of the inside of the mask covers the picture, 0 to 1.
    mask: f32,
    /// Jumps to 1 when a kill feeds the candle.
    flare: f32,
    /// How loud a heartbeat is that should sound now.
    pub thump: f32,
    /// Every blood stain there ever was.
    pub spilled: u64,
    /// A foot came down.
    pub tread: bool,
    /// Seconds the game should hold still.
    pub freeze: f32,
    pub rumble: (f32, f32),
}

/// The sawn-off one that only a kick loads.
fn short_gun(sim: &Sim) -> bool {
    sim.run.as_ref().is_some_and(|r| r.weapon == sim.arms.weapon && r.part("short_goodbye"))
}

/// What a change in the Bell Cord's row does. The notes come from the rules; only a miss is heard here.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Bell {
    Lost,
    Forget,
}
fn bell_change(before: u32, now: u32, missed: bool) -> Option<Bell> {
    if now != 0 || before == 0 {
        return None;
    }
    Some(if missed && before >= 3 { Bell::Lost } else { Bell::Forget })
}
fn ease(now: f32, to: f32, speed: f32, dt: f32) -> f32 {
    to + (now - to) * (-speed * dt).exp()
}

/// Not somebody but something.
fn wooden(sim: &Sim, id: u32) -> bool {
    sim.enemy(id).is_some_and(|e| models::THINGS.contains(&sim.data.enemies[&e.kind].model.as_str()))
}
/// How far into the ash you are, for how much of the colours is left: 0 to 1.
fn ashen(sim: &Sim) -> f32 {
    sim.run.as_ref().filter(|r| r.ash > 0).map_or(0.0, |r| (0.34 + 0.05 * r.ash as f32).min(0.92))
}

/// What the King is about to do, and for how long.
fn king_blow(sim: &Sim) -> Option<(sim::boss::Blow, f32)> {
    match &sim.run.as_ref()?.boss.as_ref()?.kind {
        sim::boss::Kind::King(k) => k.blow,
        _ => None,
    }
}

fn faces(files: &crate::files::Files, data: &sim::Data) -> Result<BTreeMap<String, raylib::ffi::RenderTexture2D>, String> {
    let all = data.maps.iter().filter_map(|(id, m)| Some((id, &m.room.as_ref()?.boss.as_ref()?.face))).filter(|f| !f.1.is_empty());
    all.map(|(id, f)| Ok((id.clone(), crate::doors::face(&models::thing(files, f)?)))).collect()
}

impl View {
    pub fn new(sim: &Sim, g: &mut Gfx, files: &Files) -> Result<View, String> {
        let pic = Picture::load(&sim.data.raw)?;
        let outside = outside::Outside::load(&sim.data.raw)?;
        let scene = Scene::new(sim.map_def(), &sim.solid, &pic);
        let (people, myself) = models::people(files)?;
        let mut view = View {
            den: den::Den::load(&sim.data.raw)?,
            far: pic.air.far,
            hurts: vec![],
            arrived: 9.0,
            alone: 0.0,
            still: None,
            opened: 9.0,
            pulled: 9.0,
            grew: None,
            numbers: vec![],
            lens_at: (Vec3::ZERO, Vec3::NEG_Z, Vec3::Y, 1.0),
            dying: 0.0,
            weak: 0.0,
            beat: 0.9,
            wax: 0.85,
            most: 1.0,
            goes_at: None,
            blaze: Default::default(),
            six: Default::default(),
            tails: Default::default(),
            claw: 1.0,
            grapple: None,
            catch: Default::default(),
            screw: Default::default(),
            susan: Default::default(),
            fists: Default::default(),
            spur: Default::default(),
            spur_steps: 0,
            spur_at: -10.0,
            bell_row: 0,
            outside,
            mask: 0.0,
            souls: vec![],
            shared: vec![],
            rings: vec![],
            broken: vec![],
            drunk: 0.0,
            iron: Default::default(),
            flare: 0.0,
            thump: 0.0,
            spilled: 0,
            tread: false,
            neighbour: models::thing(files, "neighbour")?,
            breathes: 0.0,
            in_ash: false,
            bone: false,
            faces: faces(files, &sim.data)?,
            things: movers::things(files, &sim.data)?,
            print: movers::Posters::new(files, &sim.data)?,
            rails: vec![],
            doors: Doors::new(files, &sim.data.raw)?,
            masks: sim.data.masks.keys().filter_map(|id| Some((id.clone(), models::mask(files, id)?))).collect(),
            stage: models::stage(),
            pose: Pose { turn: 0.0, at: Vec3::Y, far: 9.0 },
            stage_places: vec![],
            looked_at: 0.0,
            scenes: HashMap::from([(sim.map.clone(), scene)]),
            ahead: None,
            now: sim.map.clone(),
            lit: HashMap::new(),
            pic,
            people,
            myself,
            held: Held::new(files)?,
            kit: hand::Kit::new(sim, files)?,
            splats: (1..7).map(|i| Many::simple(models::splat(i))).collect(),
            blob: Many::simple(models::blob()),
            before: HashMap::new(),
            last_pos: sim.player.pos,
            rng: Rng::new(3),
            time: 0.0,
            eye: sim.data.movement.body.eye,
            step_up: 0.0,
            roll: 0.0,
            slide_roll: 0.0,
            slams: None,
            slid: 0.0,
            fallen: None,
            slide_side: 1.0,
            turn_roll: 0.0,
            nod: 0.0,
            dip: 0.0,
            dip_speed: 0.0,
            fov_extra: 0.0,
            shake: 0.0,
            kick: 0.0,
            stride: 0.0,
            moving: 0.0,
            last_yaw: sim.player.yaw,
            last_pitch: 0.0,
            lens: 1.0,
            sway: (0.0, 0.0),
            weapon_kick: 0.0,
            weapon_slide: 0.0,
            bits: vec![],
            splashes: vec![],
            stains: VecDeque::new(),
            layer: 0,
            cracks: vec![],
            dust_due: 0.0,
            piston_armed: false,
            piston_launch: 9.0,
            piston_fired: 9.0,
            markers: vec![],
            aim: None,
            sight: RESTS,
            half_view: 1.0,
            presses: VecDeque::new(),
            edge: 0.0,
            freeze: 0.0,
            rumble: (0.0, 0.0),
        };
        view.light(g);
        view.doors.moved(sim, &view.scenes[&view.now].light);
        Ok(view)
    }

    fn light(&mut self, g: &mut Gfx) {
        if let Some(s) = self.scenes.get_mut(&self.now) {
            g.set_light(s.dots.0, &mut s.dots.1);
        }
    }

    /// Starts to work out all the maps of a run.
    pub fn look_ahead(&mut self, sim: &Sim) {
        self.ahead = Some(Ahead::new(sim, &self.pic));
    }

    /// Shows the map the game is on.
    pub fn follow(&mut self, sim: &Sim, g: &mut Gfx) {
        // One a frame: putting it on the graphics card takes a moment too.
        if let Some((id, plan)) = self.ahead.as_ref().and_then(|a| a.done.try_recv().ok()) {
            self.scenes.entry(id).or_insert_with(|| plan.build(&self.pic.air));
        }
        if self.now != sim.map {
            self.now = sim.map.clone();
            if !self.scenes.contains_key(&self.now) {
                self.scenes.insert(self.now.clone(), Scene::new(sim.map_def(), &sim.solid, &self.pic));
            }
            self.light(g);
            self.doors.moved(sim, &self.scenes[&self.now].light);
            self.clean();
            self.lit.clear();
            self.cracks.clear();
            self.last_pos = sim.player.pos;
        }
    }

    /// The map or the look changed on disk.
    pub fn rebuild(&mut self, sim: &Sim, g: &mut Gfx, files: &Files) -> Result<(), String> {
        self.ahead = None;
        ((self.people, self.myself), self.held, self.neighbour) = (models::people(files)?, Held::new(files)?, models::thing(files, "neighbour")?);
        self.things = movers::things(files, &sim.data)?;
        self.kit = hand::Kit::new(sim, files)?;
        self.pic = Picture::load(&sim.data.raw)?;
        self.outside = outside::Outside::load(&sim.data.raw)?;
        self.den = den::Den::load(&sim.data.raw)?;
        self.mask = 0.0;
        self.scenes.clear();
        self.scenes.insert(sim.map.clone(), Scene::new(sim.map_def(), &sim.solid, &self.pic));
        self.now = sim.map.clone();
        self.look_ahead(sim);
        self.light(g);
        self.doors = Doors::new(files, &sim.data.raw)?;
        self.doors.moved(sim, &self.scenes[&self.now].light);
        self.lit.clear();
        Ok(())
    }

    /// Call before every tick of the rules.
    pub fn before_tick(&mut self, sim: &Sim) {
        self.last_pos = sim.player.pos;
        self.rails.clone_from(&sim.solid.moved);
        self.before.clear();
        self.before.extend(sim.enemies.iter().map(|e| (e.id, (e.pos, e.yaw))));
    }

    /// Call after every tick, to turn what happened into feel.
    pub fn after_tick(&mut self, sim: &Sim, feel: &Feel, snd: &mut Sounds) {
        let p = &sim.player;
        // Steps are climbed at once, the view follows smoothly.
        let rise = p.pos.y - self.last_pos.y;
        let slope = p.vel.y.abs() * DT;
        if p.on_ground && rise.abs() > slope + 0.06 && rise.abs() < 0.7 {
            self.step_up -= rise;
        }
        if p.pos.distance(self.last_pos) > 3.0 {
            // Moved by a command, not by walking.
            self.last_pos = p.pos;
            self.step_up = 0.0;
        }
        let whip = sim.weapon().is_some_and(|w| w.model == "whip");
        let mut lines = 0;
        // How loud something is from there, and on which side.
        let heard = |at: Vec3| {
            let to = at - p.pos;
            let right = Vec3::new(p.yaw.cos(), 0.0, -p.yaw.sin());
            (1.0 / (1.0 + to.length() / 9.0), to.normalize_or_zero().dot(right))
        };
        self.in_ash = ashen(sim) > 0.0;
        self.bone = sim.run.as_ref().is_some_and(|r| r.item("bone_stilts"));
        self.six_clicks(snd);
        self.screw.sounds(snd);
        if sim::boss::quiet(sim) {
            self.breathes -= DT;
            if self.breathes <= 0.0 {
                self.breathes = 3.1;
                let king = sim.run.as_ref().and_then(|r| r.boss.as_ref()).and_then(|b| sim.enemy(*b.who.first()?));
                let (_, side) = heard(king.map_or(p.pos, |e| e.pos));
                snd.play_from("breath", 0.55, 0.42, side * 0.5);
            }
        }
        for e in &sim.events {
            if matches!(e, Event::Loaded) && sim.run.as_ref().is_some_and(|r| r.part("spur")) {
                self.spur_kick(snd);
            }
            if self.six_happens(e, sim, feel, snd) || self.fist_happens(e, sim, feel, snd) {
                continue;
            }
            match e {
                Event::Jump { perfect, .. } => snd.play("jump", 1.0, if *perfect { 1.15 } else { 1.0 }),
                Event::Slam => snd.play("swing", 1.2, 0.7),
                Event::Land { fall, slam, .. } => {
                    let k = (fall / 30.0).min(1.3);
                    if *fall > 3.0 {
                        snd.play(if *slam { "slam" } else { "land" }, (0.5 + k * 0.6).min(1.1), 1.12 - k * 0.2);
                    }
                    let m = feel.get("landing_dip", "metres");
                    self.dip_speed -= m * (0.25 + k) * feel.get("landing_dip", "stiff") * 1.8;
                    if *slam {
                        let hit = feel.get("slam_camera", "hit");
                        self.shake = self.shake.max(hit * (0.4 + k));
                        let wide = sim.movement().ram.land_reach;
                        if feel.get("slam_sign", "wave") > 0.0 {
                            self.slammed(p.pos, wide, fall * p.pays > sim.movement().ram.land_from);
                        }
                        self.rumble = (0.6 * k.min(1.0), 0.12);
                    } else if *fall > 12.0 {
                        self.shake = self.shake.max(k * 0.5);
                    }
                }
                Event::Timing { what, ms, good } => {
                    self.presses.push_front(Press { what: *what, ms: *ms, good: *good, age: 0.0 });
                    self.presses.truncate(6);
                    if *good {
                        // The same hop again and again sounds duller each time, because it pays less.
                        let worth = sim.player.pays;
                        let loud = 0.9 * feel.get("perfect_sign", "sound") * (0.45 + 0.55 * worth);
                        snd.play("perfect", loud, if *what == Timed::Jump { 1.12 } else { 1.0 });
                        // The band answers with a few notes, and with more and more hands.
                        snd.play("landed", loud, 1.0);
                        self.edge = feel.get("perfect_sign", "edge") * worth;
                        self.fov_extra += feel.get("perfect_sign", "kick") * worth;
                        self.rumble = (1.0, 0.1);
                    } else {
                        snd.play("late", 1.0, 1.0);
                        snd.forget("landed");
                    }
                }
                Event::Bounce { enemy } => {
                    snd.play("bounce", 1.0, 1.0);
                    if let Some((_, hard)) = self.slams.filter(|_| feel.get("slam_sign", "wave") > 0.0) {
                        let at = sim.enemy(*enemy).map_or(p.pos, |e| e.pos);
                        self.slammed(at, sim.movement().ram.land_reach, hard);
                    }
                    self.rumble = (0.5, 0.1);
                }
                Event::WallKick { at, .. } => {
                    snd.play("kick", 1.0, 1.0);
                    for _ in 0..8 {
                        self.puff(*at, 3.5);
                    }
                    // A push you can feel.
                    self.fov_extra += feel.get("perfect_sign", "kick") * 0.5;
                    self.dip_speed -= feel.get("landing_dip", "metres") * feel.get("landing_dip", "stiff") * 0.5;
                    self.rumble = (0.5, 0.08);
                }
                Event::Snap { at, wide } => {
                    snd.play("snap", 1.0, 1.0);
                    self.shake = self.shake.max(0.7);
                    for i in 0..14 {
                        self.puff(*at, wide * 5.0);
                        let b = self.bits.last_mut().unwrap();
                        (b.color, b.glow, b.size, b.left) = (hex(["#fff2c8", "#ffd070", "#ffb040"][i % 3]), true, b.size * 1.3, b.left * 0.45);
                    }
                }
                Event::FloorHop => snd.play("bounce", 0.45, 1.5),
                // Reaching out for somebody with a hook isn't a shot. Catching them has a sound of its own.
                Event::Line { second: true, .. } if !whip && sim.weapon().and_then(|w| w.second.as_ref()).is_some_and(|d| d.shape == sim::data::Shape::Grab) => {
                    snd.play("swing", 0.9, 1.15);
                }
                Event::Line { to, wall, .. } => {
                    lines += 1;
                    if whip {
                        let side = if self.rng.unit() < 0.5 { -1.0 } else { 1.0 };
                        self.cracks.push(Crack { to: *to, age: 0.0, whip: true, side });
                    } else {
                        self.cracks.push(Crack { to: *to, age: 0.0, whip: false, side: 0.0 });
                        if lines == 1 {
                            let big = short_gun(sim);
                            let horn = sim.run.as_ref().is_some_and(|r| r.part("brass_horn"));
                            let loud = if big { 1.3 } else { 1.0 } * if horn { 0.8 } else { 1.0 };
                            let pitch = if big { 0.68 } else { 1.0 };
                            let twin = sim.weapon().is_some_and(|w| w.attack.apart > 0.0);
                            snd.play(if twin { "slugs" } else { "shot" }, loud, pitch);
                            if horn {
                                snd.play("horn_shot", 1.0, pitch);
                            }
                            self.weapon_kick = feel.get("recoil", "weapon") * if big { 1.7 } else { 1.0 };
                            self.kick += feel.get("recoil", "view") * if big { 1.8 } else { 1.0 };
                            self.shake = self.shake.max(if twin { 1.0 } else { 0.7 });
                            self.rumble = (0.8, 0.12);
                            if loose_screw(sim) {
                                let turns = sim.arms.screw as f32;
                                if turns > 0.0 {
                                    snd.play("spur_spin", 0.66 + 0.03 * turns, 0.84 + 0.09 * turns);
                                    if turns >= 2.0 {
                                        snd.play("hiss", 0.10 + 0.03 * turns, 0.95 + 0.06 * turns);
                                    }
                                }
                            }
                        }
                    }
                    if let Some(n) = wall {
                        for _ in 0..if whip { 5 } else { 2 } {
                            self.puff(*to + *n * 0.05, 1.6);
                        }
                    }
                }
                // It starts with your click, so the crack in it comes with the hit.
                Event::Attack { second } if whip => {
                    snd.play(if *second { "swing" } else { "whip" }, 1.0, 1.0);
                    if *second && self.weapon_parts(sim).iter().any(|p| p == "fishermans_reel") {
                        snd.play("reel", 1.0, 1.0);
                    }
                }
                Event::Attack { second: true } if sim.weapon().and_then(|w| w.second.as_ref()).is_some_and(|s| s.fuse > 0.0) => snd.play("rocket", 1.0, 1.0),
                Event::Attack { second: true } => snd.play("swing", 1.2, 0.85),
                Event::Caught { .. } => snd.play("caught", 1.0, 1.0),
                Event::Loaded if short_gun(sim) => {
                    snd.play("shell", 1.0, 0.75);
                    snd.play("shut", 1.0, 0.72);
                }
                Event::Loaded => snd.play("shell", 0.8, 1.0),
                Event::Lit { .. } => snd.play("fuse", 0.9, 1.0),
                Event::Returned { at } => {
                    snd.play("sweet", 1.0, 1.2);
                    self.freeze = self.freeze.max(0.03);
                    self.shake = self.shake.max(0.6);
                    for _ in 0..12 {
                        self.puff(*at, 6.0);
                        let b = self.bits.last_mut().unwrap();
                        (b.color, b.glow) = (hex("#ffd070"), true);
                    }
                }
                Event::Grapple { enemy, at } => {
                    self.grapple = Some(hooks::Grapple::new(*enemy, *at));
                    let (loud, side) = heard(*at);
                    snd.play_from("clang", 0.5 + 0.4 * loud, 1.5, side * 0.5);
                    snd.play("reel", 1.0, 1.35);
                    snd.play("dash", 0.7, 0.9);
                    self.fov_extra += feel.get("perfect_sign", "kick") * 1.1;
                    self.shake = self.shake.max(0.8);
                    self.rumble = (1.0, 0.2);
                    for _ in 0..8 {
                        self.puff(*at, 5.0);
                    }
                }
                Event::Met { at, .. } => {
                    snd.play("ram", 1.0, 0.95);
                    self.shake = self.shake.max(1.0);
                    self.freeze = self.freeze.max(0.035);
                    self.fov_extra += feel.get("perfect_sign", "kick") * 0.7;
                    self.rumble = (1.0, 0.14);
                    for _ in 0..12 {
                        self.puff(*at, 6.0);
                    }
                }
                Event::Threw { .. } => snd.play("throw", 1.0, 1.0),
                Event::Hit { damage, sweet, at, crit, enemy } => {
                    self.six_hit(*at, sim);
                    let sum = feel.get("numbers", "total") > 0.0;
                    match self.numbers.iter_mut().rev().find(|n| n.enemy == *enemy && (n.age < 0.05 || sum && n.age < 1.1 && !n.kill)) {
                        Some(n) => {
                            n.damage += damage;
                            (n.sweet, n.crit) = (n.sweet | sweet, n.crit | crit);
                            (n.age, n.at) = (0.0, *at);
                        }
                        None => {
                            let side = self.rng.range(-1.0, 1.0);
                            self.numbers.push(Number { enemy: *enemy, at: *at, damage: *damage, sweet: *sweet, crit: *crit, kill: false, age: 0.0, side });
                        }
                    }
                    let (loud, side) = heard(*at);
                    snd.play_from(if *crit { "crit" } else if *sweet { "sweet" } else { "hit" }, 0.6 + 0.4 * loud, 1.0, side * 0.5);
                    self.markers.push(Marker { age: 0.0, kill: false, sweet: *sweet, damage: *damage });
                    let ms = feel.get("hit_stop", if *sweet { "sweet" } else { "hit" });
                    self.freeze = self.freeze.max(ms / 1000.0);
                    self.shake = self.shake.max(if *sweet { 0.55 } else { 0.2 });
                    if wooden(sim, *enemy) {
                        let n = if sim.enemy(*enemy).is_some_and(|e| e.kind == "stand_leg") { 16 } else { 7 };
                        self.splinters(*at, Vec3::ZERO, n);
                    } else {
                        self.gore(*at, Vec3::ZERO, 0.25, feel)
                    }
                }
                Event::Pulled => {
                    snd.play("pulled", 1.0, 1.0);
                    self.shake = 1.6;
                    self.opened = 0.0;
                    self.pulled = 0.0;
                    self.rumble = (1.0, 0.4);
                }
                Event::Ram { at, speed, .. } => {
                    let k = (speed / 24.0).min(1.3);
                    snd.play("ram", 0.55 + 0.45 * k, 1.12 - 0.2 * k);
                    self.shake = self.shake.max(0.5 + 0.7 * k);
                    self.fov_extra += feel.get("perfect_sign", "kick") * 0.4 * k;
                    self.freeze = self.freeze.max(feel.get("hit_stop", "hit") / 1000.0);
                    self.rumble = (0.9, 0.12);
                    for _ in 0..(6.0 + 8.0 * k) as usize {
                        self.puff(*at - Vec3::Y * 0.4, 5.0);
                    }
                }
                Event::Crash { at, speed, into, .. } => {
                    let (loud, side) = heard(*at);
                    let k = (speed / 26.0).min(1.3);
                    snd.play_from("crash", (0.25 + 0.75 * loud) * (0.4 + 0.6 * k), if into.is_some() { 1.12 } else { 0.95 } - 0.15 * k, side * 0.6);
                    self.shake = self.shake.max(k * loud * 0.7);
                    for _ in 0..(5.0 + 9.0 * k) as usize {
                        self.puff(*at, 4.0 + 3.0 * k);
                    }
                }
                Event::Cracked { at, enemy } => {
                    let (loud, side) = heard(*at);
                    // Closest sound we have to a shell cracking: a dry snap, pitched low.
                    snd.play_from("snap", 0.35 + 0.55 * loud, 0.58, side * 0.6);
                    self.freeze = self.freeze.max(feel.get("hit_stop", "hit") / 1000.0 * 0.6);
                    self.shake = self.shake.max(0.3);
                    let tall = sim.enemy(*enemy).map_or(1.2, |e| sim.data.enemies[&e.kind].height);
                    // Wax shards fall off the shell to the ground.
                    for i in 0..16 {
                        let r = &mut self.rng;
                        let a = r.range(0.0, PI * 2.0);
                        let out = r.range(0.3, 1.4);
                        let p = *at + Vec3::new(a.cos() * 0.32, r.range(-0.42, 0.30) * tall.min(2.0), a.sin() * 0.32);
                        let c = ["#d9bc7a", "#eeddb4", "#c9a26a", "#e6cf9a"][i % 4];
                        self.bits.push(Bit {
                            at: p,
                            vel: Vec3::new(a.cos() * out, r.range(0.5, 2.2), a.sin() * out),
                            size: r.range(0.028, 0.07),
                            color: hex(c),
                            left: r.range(0.7, 1.5),
                            spin: r.range(0.0, 6.0),
                            wet: false,
                            dust: false,
                            glow: false,
                        });
                    }
                    for _ in 0..3 {
                        self.puff(*at, 1.6);
                        self.bits.last_mut().unwrap().color = hex("#c9a26a");
                    }
                }
                Event::Topple { at, dir, length, enemy } => {
                    let (loud, side) = heard(*at);
                    snd.play_from("crash", (0.4 + 0.6 * loud).min(1.1), 0.68, side * 0.5);
                    self.shake = self.shake.max(0.55 + 0.35 * loud);
                    self.rumble = (0.8, 0.14);
                    // A line of dust where the body hit the ground.
                    let n = 16;
                    for i in 0..n {
                        let p = *at + *dir * (*length * (i as f32 + 0.5) / n as f32);
                        self.puff(p, 2.4);
                        let b = self.bits.last_mut().unwrap();
                        b.color = hex(if i % 3 == 0 { "#c9a26a" } else { "#8a6a44" });
                        b.left = 0.5;
                    }
                    let _ = enemy;
                }
                Event::Kill { at, push, enemy, crash, .. } => {
                    if let Some(n) = self.numbers.iter_mut().rev().find(|n| n.enemy == *enemy) {
                        n.kill = true;
                    }
                    if let Some(r) = &sim.run {
                        // Louder the more it was needed.
                        let need = (1.0 - r.wax).clamp(0.0, 1.0);
                        let more = if *crash { 0.3 } else { 0.0 };
                        let gives = 0.35 + 0.65 * need + more;
                        let shown = feel.get("souls", "size");
                        if shown <= 0.0 {
                            self.flare = self.flare.max(gives);
                        } else {
                            let strong = shown * (0.55 + 0.45 * (r.streak as f32 / 10.0).min(1.0) + more * 0.5);
                            let full = self.souls.len() >= SOULS;
                            match self.souls.last_mut().filter(|_| full) {
                                Some(s) => (s.strong, s.gives) = ((s.strong + 0.08).min(shown * 1.4), s.gives.max(gives)),
                                _ => {
                                    let side = self.rng.range(-1.0, 1.0);
                                    self.souls.push(Soul { from: *at, t: 0.0, strong, side, gives });
                                }
                            }
                        }
                        snd.play("flare", 0.2 + 0.7 * need * need + more, 1.0 + r.wax * 0.4 + more * 0.5);
                        // Light flies out of them: this one gave more.
                        for i in 0..if *crash { 12 } else { 0 } {
                            self.puff(*at, 4.5);
                            let b = self.bits.last_mut().unwrap();
                            (b.color, b.glow, b.size, b.left) = (hex(["#fff2c8", "#ffd070", "#ffb040"][i % 3]), true, b.size * 1.2, b.left * 0.7);
                        }
                    }
                    let (loud, side) = heard(*at);
                    snd.play_from("kill", 0.6 + 0.4 * loud, 1.0, side * 0.5);
                    // A little bell on top, brighter for one that was rammed, thrown or slammed.
                    let bright = *crash || feel.get("kill_sound", "bright") > 0.0;
                    snd.kill(feel.get("kill_sound", "volume") * (0.75 + 0.25 * loud), bright, side * 0.4);
                    // This one climbs while you go on, and every fifth in a row gets an extra.
                    if !snd.sing(0.75 + 0.25 * loud, side * 0.4) {
                        snd.play_from("pop", 0.75 + 0.25 * loud, 1.0, side * 0.4);
                    }
                    if snd.row("pop") >= 5 && snd.row("pop") % 5 == 0 && !snd.shout() {
                        snd.play("streak", 1.0, 1.0);
                    }
                    // Many in a row, or at once, and the drums say so.
                    if snd.row("pop") >= 5 && snd.row("pop") % 5 == 0 || sim.events.iter().filter(|e| matches!(e, Event::Kill { .. })).count() >= 3 {
                        snd.play("fill", 1.0, 1.0);
                    }
                    if let Some(m) = self.markers.last_mut() {
                        m.kill = true;
                    }
                    self.freeze = self.freeze.max(feel.get("hit_stop", "kill") / 1000.0);
                    self.shake = self.shake.max(0.8);
                    if wooden(sim, *enemy) {
                        self.splinters(*at, *push, 60);
                        self.wave(sim.enemy(*enemy).map_or(*at, |e| e.pos), 5.0);
                    } else {
                        self.gore(*at, *push, 1.0, feel);
                    }
                }
                Event::Reloading => snd.play("reload", 1.0, 1.0),
                Event::Gate { .. } => snd.play("gate", 1.0, 1.0),
                Event::Spring => {
                    snd.play("bounce", 1.0, 0.8);
                    self.rumble = (0.4, 0.1);
                }
                Event::Room { .. } => {
                    self.arrived = 0.0;
                    self.hurts.clear();
                    self.outside.reset();
                }
                Event::Came { at, .. } => {
                    for _ in 0..4 {
                        self.puff(*at + Vec3::Y * 0.4, 2.2);
                    }
                }
                Event::Warn { what, at, enemy } => {
                    let (loud, side) = heard(*at);
                    let name = match what {
                        BlowKind::Claw | BlowKind::Stab => "claw",
                        BlowKind::Rush => "rush",
                        BlowKind::Spit => "breath",
                    };
                    snd.play_from(name, 0.35 + loud * 0.6, 1.0, side);
                    if let Some(e) = sim.enemy(*enemy) {
                        snd.call(&e.kind, 0.35 + loud * 0.6, side);
                    }
                }
                Event::Swing { .. } => snd.play("swing", 0.8, 1.2),
                Event::Spat { at, .. } => {
                    let (loud, side) = heard(*at);
                    snd.play_from("spit", 0.2 + loud * 0.8, 1.0, side);
                }
                Event::Burst { at, wide, yours } => {
                    // The Loose Screw, right in front of your eyes.
                    if !*yours && loose_screw(sim) && sim.arms.screw == 0 && sim.arms.since_attack < 0.05 && at.distance(p.eye(&sim.data.movement)) < 1.5 {
                        self.screw.bursts();
                    }
                    let (loud, side) = heard(*at);
                    snd.play_from("burst", 0.3 + loud * 0.7, if *yours { 0.85 } else { 1.1 }, side);
                    for i in 0..26 {
                        self.puff(*at, wide * 2.6);
                        let c = if *yours { ["#ffd070", "#ffb040", "#fff0c0"] } else { ["#ff4a6a", "#ff7a8a", "#d02850"] };
                        let b = self.bits.last_mut().unwrap();
                        (b.color, b.glow, b.size) = (hex(c[i % 3]), true, b.size * 2.4);
                    }
                    if *yours {
                        self.shake = self.shake.max(loud * 0.8);
                    }
                }
                Event::Harmed { damage, from } => {
                    snd.play("hurt", 1.0, 1.0);
                    self.outside.hurt(sim);
                    self.hurts.push((*from, 0.0));
                    self.shake = self.shake.max(0.5 + damage / 40.0);
                    self.rumble = (0.9, 0.15);
                }
                Event::Cards => {
                    self.outside.hurt(sim);
                    match sim.run.as_ref().map(|r| &r.ask) {
                        Some(sim::gifts::Ask::LevelUp) => snd.play("level", 1.0, 1.0),
                        _ => snd.play("flip", 1.0, 0.9),
                    }
                }
                Event::Door { kind } => {
                    snd.play("door", 1.0, 1.0);
                    if *kind == sim::data::DoorKind::Wax {
                        snd.play("wax", 1.0, 1.0);
                    }
                    if matches!(kind, sim::data::DoorKind::Cursed | sim::data::DoorKind::Question) {
                        snd.play("curse", 1.0, 1.0);
                    }
                }
                Event::ChurchKey { .. } => snd.play("letter", 0.7, 1.2),
                Event::Teeth { got } => {
                    if *got > 5 {
                        snd.play("paid", 1.0, 1.0);
                    }
                    for _ in 0..(*got).min(8) {
                        snd.play("tooth", 1.0, 1.0);
                    }
                }
                Event::Poor => snd.play("poor", 1.0, 1.0),
                Event::Grew { mask, .. } => {
                    snd.play("grew", 1.0, 1.0);
                    self.grew = Some((mask.clone(), 0.0));
                }
                Event::Blocked { .. } => {
                    snd.play("blocked", 1.0, 1.0);
                    self.edge = self.edge.max(0.5);
                }
                Event::Spin { at } => {
                    snd.play("swing", 1.0, 1.25);
                    let n = 24;
                    for i in 0..n {
                        let (s, c) = (i as f32 / n as f32 * PI * 2.0).sin_cos();
                        self.puff(*at + Vec3::new(s, 0.0, c) * 2.6, 1.5);
                    }
                }
                Event::Broke { .. } => {
                    snd.play("nought", 1.0, 1.0);
                    self.shake = self.shake.max(0.35);
                }
                Event::BreaksFree { at, .. } => {
                    snd.play("got_up", 1.0, 0.86);
                    self.shake = self.shake.max(1.1);
                    self.rumble = (1.0, 0.32);
                    self.freeze = self.freeze.max(0.045);
                    self.wave(*at, 8.0);
                    self.rings.push(Ring { at: *at + Vec3::Y * 0.2, wide: 9.0, age: 0.0, color: hex("#ffcf5a") });
                    for i in 0..36 {
                        self.puff(*at + Vec3::Y * (0.2 + (i % 6) as f32 * 0.35), 6.0);
                        let b = self.bits.last_mut().unwrap();
                        b.size *= 1.5;
                        b.color = hex(["#ffcf5a", "#ff5a70", "#efe4c8"][i % 3]);
                    }
                }
                Event::JudgeDown { at, .. } => {
                    let (loud, side) = heard(*at);
                    snd.play_from("jump", 0.55 + loud * 0.4, 0.72, side);
                    for _ in 0..8 {
                        self.puff(*at + Vec3::Y * 0.1, 2.6);
                    }
                }
                Event::JudgeUp { enemy, at } => {
                    let (loud, side) = heard(*at);
                    snd.play_from("jump", 0.4 + loud * 0.35, 1.15, side);
                    if let Some(e) = sim.enemy(*enemy) {
                        for _ in 0..4 {
                            self.puff(e.pos + Vec3::Y * 0.1, 2.0);
                        }
                    }
                }
                Event::JudgeWarn { at, rule, .. } => {
                    let (loud, side) = heard(*at);
                    let (name, pitch) = match rule {
                        sim::data::Rule::Still => ("claw", 0.82),
                        sim::data::Rule::Ground => ("swing", 1.15),
                        sim::data::Rule::Second => ("breath", 1.22),
                    };
                    snd.play_from(name, 0.35 + loud * 0.6, pitch, side);
                }
                Event::SignSlam { at, wide } => {
                    snd.play("quake", 0.95, 1.08);
                    self.shake = self.shake.max(0.9);
                    self.rumble = (0.9, 0.25);
                    self.wave(*at, *wide);
                    for _ in 0..10 {
                        self.puff(*at + Vec3::Y * 0.08, 2.4);
                    }
                }
                Event::SignSweep { at, wide, hit } => {
                    snd.play("swing", if *hit { 1.0 } else { 0.8 }, 0.8);
                    self.shake = self.shake.max(if *hit { 0.6 } else { 0.25 });
                    self.rings.push(Ring { at: *at + Vec3::Y * 0.9, wide: *wide, age: 0.0, color: hex(if *hit { "#ff5a70" } else { "#e8dcc8" }) });
                }
                Event::Creak { .. } => {
                    snd.play("creak", 1.0, 1.0);
                    self.shake = self.shake.max(0.5);
                }
                Event::Collapsed { at } => {
                    snd.play("collapse", 1.0, 1.0);
                    self.shake = self.shake.max(1.4);
                    self.rumble = (1.0, 0.5);
                    self.wave(*at, 9.0);
                    self.wave(*at, 4.5);
                    for i in 0..70 {
                        let o = Vec3::new(self.rng.range(-7.0, 7.0), self.rng.range(0.4, 4.0), self.rng.range(-2.2, 2.2));
                        self.puff(*at + o, 5.0);
                        let b = self.bits.last_mut().unwrap();
                        (b.size, b.left) = (b.size * 1.9, b.left * 2.0);
                        b.color = hex(["#a79aa8", "#8f6f56", "#a8322c", "#f2c04a"][i % 4]);
                    }
                }
                Event::Rising { .. } => {
                    snd.play("rising", 1.0, 1.0);
                    self.shake = self.shake.max(0.45);
                }
                Event::Drains { .. } => snd.play("drains", 1.0, 1.0),
                Event::Wet { at } => {
                    snd.play("splash", 0.8, 1.0);
                    for _ in 0..10 {
                        self.puff(*at + Vec3::Y * 0.1, 3.4);
                        self.bits.last_mut().unwrap().color = hex("#7fb0c4");
                    }
                }
                Event::Back { at, .. } => {
                    snd.play("back", 1.0, 1.0);
                    self.shake = self.shake.max(0.7);
                    self.rings.push(Ring { at: *at + Vec3::Y * 1.0, wide: 5.0, age: 0.0, color: hex("#ffc040") });
                    for i in 0..40 {
                        self.puff(*at + Vec3::Y * 2.2, 7.0);
                        let b = self.bits.last_mut().unwrap();
                        (b.size, b.color) = (b.size * 1.6, hex(["#7fb0c4", "#cfb27a", "#d0503e"][i % 3]));
                    }
                }
                Event::Heave { side, .. } => {
                    snd.play_from("heave", 1.0, 1.0, 0.5 + side * 0.18);
                    self.shake = self.shake.max(0.12);
                }
                Event::Clang { at } => {
                    let (loud, side) = heard(*at);
                    snd.play_from("clang", loud.max(0.5), 1.0, side);
                    self.shake = self.shake.max(0.45);
                    self.rumble = (0.5, 0.12);
                    for _ in 0..8 {
                        self.puff(*at, 5.0);
                        let b = self.bits.last_mut().unwrap();
                        (b.size, b.color, b.left) = (b.size * 0.45, hex("#ffd58a"), b.left * 0.5);
                    }
                }
                Event::Through { at, size } => {
                    snd.play("through", 1.0, 1.0);
                    self.shake = self.shake.max(1.1);
                    self.rumble = (1.0, 0.3);
                    for i in 0..40 {
                        let r = &mut self.rng;
                        let p = *at + Vec3::new(r.range(-0.5, 0.5) * size.x, 0.0, r.range(-0.5, 0.5) * size.z);
                        if i % 2 == 0 {
                            self.splinters(p, Vec3::NEG_Y * 9.0, 2);
                        } else {
                            self.puff(p, 2.4);
                            self.bits.last_mut().unwrap().size *= 2.2;
                        }
                    }
                }
                Event::Small { calm: false, .. } => snd.play("small", 1.0, 1.0),
                Event::Small { calm: true, enemy } => {
                    let (loud, side) = sim.enemy(*enemy).map_or((1.0, 0.5), |e| heard(e.pos));
                    snd.play_from("stroll", loud.max(0.5), 1.0, side);
                }
                Event::Angry { at, .. } => {
                    snd.play("small", 1.0, 1.0);
                    self.shake = self.shake.max(0.5);
                    self.rings.push(Ring { at: *at + Vec3::Y * 0.3, wide: 6.0, age: 0.0, color: hex("#ff3050") });
                }
                Event::SmallDown { at } => {
                    snd.play("small_down", 1.0, 1.0);
                    self.shake = self.shake.max(1.0);
                    self.breathes = self.breathes.max(1.2);
                    for i in 0..46 {
                        self.puff(*at + Vec3::Y * (0.6 + (i % 5) as f32 * 0.6), 6.0);
                        let b = self.bits.last_mut().unwrap();
                        (b.size, b.color) = (b.size * 1.5, hex(["#ece4d0", "#7a1a3a", "#eeb43c", "#c23a2c"][i % 4]));
                    }
                }
                Event::Silence { on } => {
                    snd.play(if *on { "silence" } else { "drop" }, 1.0, 1.0);
                    self.shake = self.shake.max(if *on { 1.0 } else { 0.6 });
                    self.breathes = 2.6;
                }
                Event::Quake { at, wide } => {
                    snd.play("quake", 1.0, 1.0);
                    self.shake = self.shake.max(1.3);
                    self.rumble = (1.0, 0.3);
                    // The King stands on his float.
                    let high = sim.run.as_ref().is_some_and(|r| r.boss.is_some());
                    let floor = if high { Vec3::new(at.x, p.pos.y.min(at.y - 4.2).max(0.0), at.z) } else { *at };
                    self.wave(floor, *wide);
                    self.rings.push(Ring { at: floor + Vec3::Y * 0.2, wide: *wide, age: 0.0, color: hex("#ff5a70") });
                }
                Event::GotUp { at } => {
                    snd.play("got_up", 1.0, 1.0);
                    self.shake = self.shake.max(0.9);
                    self.rings.push(Ring { at: *at + Vec3::Y * 0.3, wide: 8.0, age: 0.0, color: hex("#ff3050") });
                }
                Event::Uncorked { by } => {
                    snd.play("cork", 1.0, 1.0);
                    self.flare = self.flare.max(0.5);
                    for i in 0..(by * 1.2) as usize + 14 {
                        self.puff(p.pos + Vec3::Y * 0.2, 4.0);
                        let b = self.bits.last_mut().unwrap();
                        (b.vel.y, b.color) = (b.vel.y.abs() + 3.0, hex(["#c22a34", "#7d1020"][i % 2]));
                    }
                }
                Event::Shoved { at, .. } | Event::Buffer { at, .. } => {
                    let (loud, side) = heard(*at);
                    snd.play_from(if matches!(e, Event::Shoved { .. }) { "shoved" } else { "buffer" }, 0.35 + 0.65 * loud, 1.0, side * 0.6);
                    self.shake = self.shake.max(0.5 * loud);
                }
                Event::Borrowed { .. } => snd.play("borrowed", 1.0, 1.0),
                Event::BellNote { note } => {
                    if !snd.bell_note(*note as usize, 1.0) {
                        snd.play("bell_row", 1.0, 1.0);
                    }
                }
                Event::Tail { from, to, range } => {
                    if self.tails.add(*from, *to, *range) {
                        snd.play("swing", 0.8, 1.12);
                    }
                }
                Event::Torn { at, .. } => {
                    let (loud, side) = heard(*at);
                    snd.play_from("snap", 0.55 + 0.45 * loud, 1.25, side * 0.5);
                    self.shake = self.shake.max(0.35);
                    for _ in 0..7 {
                        self.puff(*at, 3.6);
                    }
                }
                Event::Glass { at, .. } => {
                    let (loud, side) = heard(*at);
                    snd.play_from("sweet", 0.7 + 0.3 * loud, 1.35, side * 0.5);
                    self.shake = self.shake.max(0.5);
                    self.freeze = self.freeze.max(0.015);
                    for i in 0..12 {
                        self.puff(*at, 4.2);
                        let b = self.bits.last_mut().unwrap();
                        (b.color, b.glow, b.size) = (hex(if i % 2 == 0 { "#ff4050" } else { "#ffe6c0" }), true, b.size * 1.4);
                    }
                }
                Event::Bell { at } | Event::Bang { at } => {
                    snd.play(if matches!(e, Event::Bell { .. }) { "bell" } else { "bang" }, 1.0, 1.0);
                    self.shake = self.shake.max(1.0);
                    self.rumble = (0.8, 0.2);
                    // A ring of dust that runs away from it.
                    for i in 0..40 {
                        let (s, c) = (i as f32 / 40.0 * PI * 2.0).sin_cos();
                        self.puff(*at + Vec3::Y * 0.4, 1.0);
                        let b = self.bits.last_mut().unwrap();
                        (b.vel, b.size, b.left) = (Vec3::new(s, 0.05, c) * 17.0, b.size * 2.2, 0.55);
                    }
                }
                Event::Carried { at } => {
                    snd.play("shove", 0.85, 1.15);
                    self.shake = self.shake.max(0.5);
                    self.rumble = (0.7, 0.12);
                    self.wave(*at, 4.0);
                    for _ in 0..12 {
                        self.puff(*at + Vec3::Y * 0.2, 2.2);
                    }
                }
                Event::Shock { at, wide, hard } => {
                    let k = (hard / 46.0).clamp(0.15, 1.0);
                    snd.play("quake", 0.55 + 0.45 * k, 0.85 + 0.25 * k);
                    self.shake = self.shake.max(0.7 + 0.7 * k);
                    self.rumble = (0.9, 0.18);
                    self.wave(*at, *wide);
                    self.rings.push(Ring { at: *at + Vec3::Y * 0.12, wide: *wide, age: 0.0, color: hex("#d8c7a2") });
                    for i in 0..28 {
                        let (s, c) = (i as f32 / 28.0 * PI * 2.0).sin_cos();
                        self.puff(*at + Vec3::Y * 0.15, 1.0);
                        let b = self.bits.last_mut().unwrap();
                        (b.vel, b.size, b.left) = (Vec3::new(s, 0.08, c) * wide * 3.6, b.size * 1.9, 0.5);
                    }
                }
                Event::Stomp { at, wide } => {
                    snd.play("slam", 1.0, 0.9);
                    self.shake = self.shake.max(1.1);
                    self.rumble = (1.0, 0.16);
                    self.freeze = self.freeze.max(0.02);
                    self.rings.push(Ring { at: *at + Vec3::Y * 0.1, wide: *wide, age: 0.0, color: hex("#e8dcc8") });
                    self.wave(*at, *wide);
                    // What lay on the ground jumps up with them.
                    for _ in 0..26 {
                        let (s, c) = self.rng.range(0.0, PI * 2.0).sin_cos();
                        let far = wide * self.rng.unit().sqrt();
                        self.puff(*at + Vec3::new(s, 0.05, c) * far, 1.0);
                        let up = self.rng.range(4.0, 8.0);
                        let b = self.bits.last_mut().unwrap();
                        (b.vel, b.dust, b.left) = (Vec3::new(s * 0.6, up, c * 0.6), false, 0.9);
                    }
                }
                Event::Drum { count, of } if count < of => snd.play("drum", 0.8, 1.0 + 0.09 * (*count as f32 - 1.0)),
                Event::Drum { .. } => {
                    snd.play("drum_all", 1.0, 1.0);
                    self.shake = self.shake.max(0.9);
                    self.rumble = (1.0, 0.15);
                    let wide = sim.data.items.get("marching_drum").and_then(|d| d.much.get(2)).copied().unwrap_or(8.0);
                    self.rings.push(Ring { at: p.pos + Vec3::Y * 0.25, wide, age: 0.0, color: hex("#ffcf5a") });
                    self.wave(p.pos, wide);
                }
                Event::Crow { at, .. } => {
                    let (loud, side) = heard(*at);
                    // It has to be found, so it never gets too quiet.
                    snd.play_from("crow", 0.45 + 0.55 * loud, 1.0, side);
                }
                Event::Along => {
                    snd.play("along", 1.0, 1.0);
                    self.fov_extra += 5.0;
                }
                Event::Again => {
                    snd.play("again", 1.0, 1.0);
                    self.edge = self.edge.max(0.35);
                }
                Event::Shared { from, to } => {
                    let (loud, side) = heard(*to);
                    snd.play_from("shared", 0.4 + 0.6 * loud, 1.0, side * 0.6);
                    self.shared.push((*from, *to, 0.0));
                }
                Event::Kneel => {
                    snd.play("kneel", 1.0, 1.0);
                    for e in sim.enemies.iter().filter(|e| e.kneel > 0.0) {
                        for _ in 0..4 {
                            self.puff(e.pos + Vec3::Y * 0.1, 1.6);
                        }
                    }
                }
                Event::Stub => {
                    snd.play("stub", 1.0, 1.0);
                    self.flare = self.flare.max(0.8);
                }
                Event::Letter { .. } => {
                    snd.play("letter", 1.0, 1.0);
                    for i in 0..18 {
                        self.puff(p.pos + Vec3::Y * 0.5, 2.5);
                        let b = self.bits.last_mut().unwrap();
                        (b.color, b.glow) = (hex(["#f2e6c4", "#ffd070"][i % 2]), true);
                    }
                }
                Event::Burn { on: true, .. } => {
                    snd.play("ignite", 1.0, 1.0);
                    self.flare = self.flare.max(1.4);
                    self.rumble = (0.7, 0.18);
                    self.shake = self.shake.max(0.8);
                    self.fov_extra += 6.0;
                    self.ignite(sim.player.pos);
                }
                Event::Burn { on: false, long } => {
                    snd.play("hiss", (0.45 + long * 0.2).min(1.0), 1.0);
                    self.fov_extra -= 4.0;
                    self.quench(sim);
                }
                Event::Fizzle => {
                    snd.play("fizzle", 1.0, 1.0);
                    self.flare = self.flare.max(0.35);
                }
                Event::Singed { enemy, damage, at } => {
                    match self.numbers.iter_mut().rev().find(|n| n.enemy == *enemy && n.age < 0.6 && !n.kill) {
                        Some(n) => (n.damage, n.age, n.at) = (n.damage + damage, 0.0, *at),
                        None => {
                            let side = self.rng.range(-1.0, 1.0);
                            self.numbers.push(Number { enemy: *enemy, at: *at, damage: *damage, sweet: false, crit: false, kill: false, age: 0.0, side });
                        }
                    }
                    let (loud, side) = heard(*at);
                    snd.play_from("singe", 0.3 + 0.7 * loud, 1.0, side * 0.5);
                    for i in 0..4 {
                        self.puff(*at, 2.5);
                        let b = self.bits.last_mut().unwrap();
                        (b.color, b.glow) = (hex(["#ffd070", "#ff8a30"][i % 2]), true);
                    }
                }
                // Its picture is the ring in blaze.rs.
                Event::Flare { wide, what: sim::candle::Flare::Burn, .. } => {
                    self.blaze.wide = *wide;
                    snd.play("ring", 0.5, 1.1);
                }
                Event::Flare { at, wide, what } => {
                    let big = !matches!(what, sim::candle::Flare::Bellows);
                    snd.play("ring", if big { 1.0 } else { 0.75 }, if big { 1.0 } else { 1.2 });
                    self.shake = self.shake.max(if big { 0.9 } else { 0.4 });
                    self.flare = self.flare.max(1.0);
                    self.rings.push(Ring { at: *at + Vec3::Y * 0.2, wide: *wide, age: 0.0, color: hex("#ffb83c") });
                    for i in 0..34 {
                        let (s, c) = (i as f32 / 34.0 * PI * 2.0).sin_cos();
                        let up = self.rng.range(0.5, 4.0);
                        self.puff(*at + Vec3::Y * 0.4, 1.0);
                        let b = self.bits.last_mut().unwrap();
                        (b.vel, b.size, b.left) = (Vec3::new(s, 0.0, c) * wide * 4.0 + Vec3::Y * up, b.size * 1.7, 0.42);
                        (b.color, b.glow) = (hex(["#fff0b0", "#ffb842", "#e86022"][i % 3]), true);
                    }
                }
                Event::Snuffed => snd.play("snuffed", 1.0, 1.0),
                Event::Comet { hard } => {
                    let k = hard / 26.0;
                    snd.play("comet", 0.5 + 0.5 * k, 1.15 - 0.2 * k);
                    self.fov_extra += 6.0 + 9.0 * k;
                    self.shake = self.shake.max(0.5 + 0.6 * k);
                    self.rumble = (1.0, 0.2);
                    for i in 0..24 {
                        self.puff(p.pos + Vec3::Y * 0.5, 5.0);
                        let b = self.bits.last_mut().unwrap();
                        (b.color, b.glow, b.size) = (hex(["#fff0b0", "#ffb842", "#e86022"][i % 3]), true, b.size * 1.6);
                    }
                }
                Event::Dash { from, copy, .. } => {
                    snd.play("dash", 1.0, 1.0);
                    self.fov_extra += 6.0;
                    if *copy {
                        snd.play("ignite", 0.8, 0.85);
                    }
                    for _ in 0..10 {
                        self.puff(*from + Vec3::Y * 0.6, 3.0);
                    }
                }
                Event::Boing { .. } => {
                    snd.play("bounce", 1.0, 0.9);
                    self.rumble = (0.4, 0.1);
                }
                Event::Offering { at, .. } => {
                    snd.play("offering", 1.0, 1.0);
                    for i in 0..16 {
                        self.puff(*at + Vec3::Y * 0.3, 3.0);
                        let b = self.bits.last_mut().unwrap();
                        (b.color, b.glow) = (hex(["#f2b632", "#fff0b0"][i % 2]), true);
                    }
                }
                Event::Neighbour { here } => {
                    self.opened = 0.0;
                    snd.play(if *here { "known" } else { "gone" }, 1.0, 1.0);
                }
                Event::Cleared => {
                    self.opened = 0.0;
                    // A boss has an end of its own in the song.
                    if sim.run.as_ref().is_some_and(|r| r.boss.is_some()) || !snd.ending() {
                        snd.play("cleared", 1.0, 1.0);
                    }
                }
                Event::Over { end } => {
                    self.outside.hurt(sim);
                    snd.play(if end.home() { "won" } else { "lost" }, 1.0, 1.0);
                }
                Event::Lap { best, .. } => snd.play(if *best { "streak" } else { "landed" }, 1.0, 1.0),
                Event::Wave => snd.play("wave", 1.0, 1.0),
                Event::Handstand { at } => {
                    for i in 0..10 {
                        self.puff(*at + Vec3::Y * 0.08, 2.0);
                        let b = self.bits.last_mut().unwrap();
                        let (s, c) = (i as f32 * 0.628).sin_cos();
                        (b.vel, b.color, b.size) = (Vec3::new(s * 4.0, 0.6, c * 4.0), hex("#c9a888"), b.size * 1.1);
                    }
                    self.rumble = (1.0, 0.12);
                }
                Event::Whistle { .. } => {
                    snd.play("ready", 1.0, 1.08);
                }
                Event::Launch { .. } => {
                    snd.play("hiss", 1.0, 1.12);
                    snd.play("swing", 1.0, 0.78);
                    self.shake = self.shake.max(0.85);
                    self.fov_extra += feel.get("perfect_sign", "kick") * 0.8;
                    self.rumble = (1.0, 0.16);
                    self.freeze = self.freeze.max(feel.get("hit_stop", "hit") / 1000.0);
                }
                _ => {}
            }
        }
        let piston_on = sim.run.as_ref().is_some_and(|r| r.part("piston"));
        let starting = sim.events.iter().any(|e| matches!(e, Event::Attack { second: true })) && sim.arms.launch;
        if piston_on && starting {
            self.piston_armed = true;
            self.piston_launch = 0.0;
        }
        if sim.events.iter().any(|e| matches!(e, Event::Launch { .. })) {
            self.piston_armed = false;
            self.piston_fired = 0.0;
        }
        if !piston_on {
            self.piston_armed = false;
            self.piston_fired = 9.0;
        }
        if self.piston_armed {
            self.piston_launch = (self.piston_launch + DT).min(9.0);
        }
        self.piston_fired = (self.piston_fired + DT).min(9.0);
        self.six_nose(snd);
        self.bell(sim, snd);
        self.markers.truncate(40);
        let many = self.numbers.len().saturating_sub(48);
        self.numbers.drain(..many);
    }

    /// The Spur's wheel was kicked: spin it up, and a little higher for each hit in a row.
    fn spur_kick(&mut self, snd: &mut Sounds) {
        self.spur.kick();
        self.spur_steps = if self.time - self.spur_at <= 1.5 { (self.spur_steps + 1).min(5) } else { 0 };
        self.spur_at = self.time;
        snd.play("spur_spin", 0.9, 1.0 + 0.04 * self.spur_steps as f32);
    }

    /// The Bell Cord rings once for every crack that hits, a note higher in a row, and low when a miss ends one.
    fn bell(&mut self, sim: &Sim, snd: &mut Sounds) {
        let Some(r) = sim.run.as_ref().filter(|r| r.weapon == sim.arms.weapon && r.part("bell_cord")) else {
            self.bell_row = 0;
            return;
        };
        let now = r.row;
        if now == self.bell_row {
            return;
        }
        let missed = r.since_row < 1.4 && !sim.events.iter().any(|e| matches!(e, Event::Bell { .. }));
        match bell_change(self.bell_row, now, missed) {
            Some(Bell::Lost) => {
                snd.play("bell_lost", 1.0, 1.0);
                snd.forget("bell_row");
            }
            Some(Bell::Forget) => snd.forget("bell_row"),
            None => {}
        }
        self.bell_row = now;
    }

    /// Dust that runs out over the ground until it's this wide.
    fn wave(&mut self, at: Vec3, wide: f32) {
        for i in 0..44 {
            let (s, c) = (i as f32 / 44.0 * PI * 2.0).sin_cos();
            self.puff(at + Vec3::Y * 0.12, 1.0);
            let b = self.bits.last_mut().unwrap();
            // Dust slows down by three each second, so this is about how far it gets in its time.
            (b.vel, b.size, b.left) = (Vec3::new(s, 0.04, c) * wide * 4.2, b.size * 1.9, 0.45);
        }
    }

    /// You came down in a slam. The ground stands up as far as it hits.
    fn slammed(&mut self, at: Vec3, wide: f32, hard: bool) {
        self.broken.push((at, wide, if hard { 0.17 } else { 0.07 }, 0.0));
    }

    /// Ground pushed up in a ring: one low lip of dirt with a jagged edge.
    fn spikes(&self, sim: &Sim, at: Vec3, wide: f32, high: f32, loose: &mut Loose) {
        let n = (wide * 34.0) as usize;
        let odd = |i: usize, s: f32| (((i % n) as f32 * 78.233 + s * 37.719).sin() * 43758.547).rem_euclid(1.0);
        // The foot on both sides and the edge between them, on whatever is under it, also on steps.
        let points: Vec<Option<[Vec3; 3]>> = (0..n)
            .map(|i| {
                let a = (i as f32 + (odd(i, 1.0) - 0.5) * 0.7) / n as f32 * TAU;
                let out = Vec3::new(a.sin(), 0.0, a.cos());
                let from = at + out * (wide + (odd(i, 2.0) - 0.5) * 0.10);
                let (far, hit) = sim.solid.ray(from + Vec3::Y * 1.0, Vec3::NEG_Y, 2.4);
                hit?;
                let foot = from + Vec3::Y * (1.004 - far);
                // Every other one is a tip, and now and then one is taller.
                let tall = high * if i % 2 == 0 { 0.55 + 0.45 * odd(i, 3.0) + 0.35 * (odd(i, 4.0) > 0.85) as u8 as f32 } else { 0.12 + 0.2 * odd(i, 5.0) };
                let thick = 0.03 + high * (0.35 + 0.35 * odd(i, 6.0));
                Some([foot - out * thick, foot + out * tall * 0.35 + Vec3::Y * tall, foot + out * thick * 1.2])
            })
            .collect();
        for i in 0..n {
            let (Some(p), Some(q)) = (points[i], points[(i + 1) % n]) else { continue };
            if (p[0].y - q[0].y).abs() > 0.12 {
                continue;
            }
            // Lighter where it broke open, dark on the far side.
            let c = [["#8a736a", "#3b3037"], ["#9a8472", "#443740"], ["#77625f", "#352b34"]][(odd(i, 7.0) * 3.0) as usize % 3];
            for (l, c) in [(0, c[0]), (1, c[1])] {
                let quad = [p[l], q[l], q[l + 1], p[l + 1]];
                loose.quad(quad, hex(c), Paint::Plain);
                loose.quad([quad[3], quad[2], quad[1], quad[0]], hex(c), Paint::Plain);
            }
        }
    }

    /// Where a slam will land, and the air that goes by on the way down.
    fn slam_sign(&self, sim: &Sim, k: f32, eye: Vec3, sign: (f32, f32), loose: &mut Loose) {
        let Some((age, _)) = self.slams else { return };
        let p = &sim.player;
        let at = p.pos + p.vel * (k - 1.0) * DT;
        let (far, hit) = sim.solid.ray(at + Vec3::Y * 0.3, Vec3::NEG_Y, 40.0);
        let come = (age / 0.07).min(1.0);
        if let (true, Some(_)) = (sign.0 > 0.0, hit) {
            let m = sim.movement();
            let floor = at + Vec3::Y * (0.34 - far);
            let hard = p.would_land(floor.y, &sim.data.movement) > m.ram.land_from;
            let wide = m.ram.land_reach;
            // It rises the closer you are, and stays low when the slam won't throw anybody.
            let near = (1.0 - far / 12.0).clamp(0.0, 1.0);
            self.spikes(sim, floor, wide, come * if hard { 0.05 + 0.06 * near } else { 0.03 }, loose);
        }
        if sign.1 > 0.0 {
            // Thin lines that stay where they are while you fall past them.
            for i in 0..26 {
                let odd = |s: f32| ((i as f32 * 12.9898 + s).sin() * 43758.547).rem_euclid(1.0);
                let a = i as f32 / 26.0 * TAU + odd(1.0) * 0.2;
                let out = Vec3::new(a.sin(), 0.0, a.cos());
                let y = (odd(2.0) * 5.0 + self.time * 24.0).rem_euclid(5.0) - 2.4;
                let mid = eye + out * (1.5 + 1.3 * odd(3.0)) + Vec3::Y * y;
                let (up, side) = (Vec3::Y * (0.35 + 0.5 * odd(4.0)) * come, out.cross(Vec3::Y) * 0.007);
                let q = [mid - up, mid + side, mid + up, mid - side];
                loose.quad(q, hex("#d9d2e6"), Paint::Glow);
                loose.quad([q[3], q[2], q[1], q[0]], hex("#d9d2e6"), Paint::Glow);
            }
        }
    }

    /// Somebody heavy comes down: dust all around.
    pub fn thud(&mut self, at: Vec3, n: usize) {
        self.shake = self.shake.max(1.0);
        self.rumble = (1.0, 0.2);
        for i in 0..n {
            let a = i as f32 / n as f32 * TAU;
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            self.puff(at + out * 0.7 + Vec3::Y * 0.08, 1.4);
            let b = self.bits.last_mut().unwrap();
            (b.vel, b.left) = (b.vel * 0.5 + out * 2.6 + Vec3::Y * 0.7, b.left * 1.7);
        }
    }
    fn puff(&mut self, at: Vec3, speed: f32) {
        let r = &mut self.rng;
        self.bits.push(Bit {
            at,
            vel: Vec3::new(r.range(-1.0, 1.0), r.range(0.1, 0.8), r.range(-1.0, 1.0)) * speed,
            size: r.range(0.03, 0.09),
            color: hex("#a79aa8"),
            left: r.range(0.25, 0.6),
            spin: r.range(0.0, 6.0),
            wet: false,
            dust: true,
            glow: false,
        });
    }

    /// What comes off things made of wood.
    fn splinters(&mut self, at: Vec3, push: Vec3, n: usize) {
        for i in 0..n {
            self.puff(at, 6.5);
            let b = self.bits.last_mut().unwrap();
            b.vel += push * 0.25 + Vec3::Y * 1.5;
            (b.size, b.left) = (b.size * (1.0 + (i % 3) as f32 * 0.5), b.left * 1.8);
            b.color = hex(["#8a5a3a", "#b98a5a", "#5b3a26", "#c23c3c", "#e0b050"][i % 5]);
        }
    }

    fn gore(&mut self, at: Vec3, push: Vec3, much: f32, feel: &Feel) {
        let n = (feel.get("blood", "pieces") * much) as usize;
        let size = feel.get("blood", "size");
        for i in 0..n {
            let r = &mut self.rng;
            let v = Vec3::new(r.range(-1.0, 1.0), r.range(0.0, 1.2), r.range(-1.0, 1.0)) * r.range(2.0, 8.0);
            let c = ["#a3182a", "#7d1020", "#c22a34", "#e8d5b0"][if i % 7 == 6 { 3 } else { i % 3 }];
            self.bits.push(Bit {
                at: at + v * 0.02,
                vel: v + push * 0.35,
                size: r.range(0.035, 0.12) * size,
                color: hex(c),
                left: r.range(1.0, 2.6),
                spin: r.range(0.0, 6.0),
                wet: i % 3 == 0,
                dust: false,
                glow: false,
            });
        }
        if self.bits.len() > 900 {
            let extra = self.bits.len() - 900;
            self.bits.drain(..extra);
        }
        if much >= 1.0 {
            for _ in 0..feel.get("blood", "splats") as usize {
                let r = &mut self.rng;
                let d = Vec3::new(r.range(-1.0, 1.0), 0.0, r.range(-1.0, 1.0)) * size * 0.8;
                let v = d * 3.0 + push * 0.2 + Vec3::Y;
                self.bits.push(Bit { at, vel: v, size: 0.1, color: hex("#7d1020"), left: 3.0, spin: 0.0, wet: true, dust: false, glow: false });
            }
        }
    }

    /// Moves everything that isn't part of the rules. `dt` is real time.
    pub fn animate(&mut self, sim: &Sim, feel: &Feel, yaw: f32, pitch: f32, strafe: f32, dt: f32) {
        let p = &sim.player;
        let m = sim.movement();
        self.time += dt;
        let speed = p.speed();
        let right = Vec3::new(yaw.cos(), 0.0, -yaw.sin());

        let target = p.eye(m).y - p.pos.y;
        let drop = if p.sliding { feel.get("slide_camera", "drop_speed").max(8.0) } else { 14.0 };
        self.eye = ease(self.eye, target, drop, dt);
        self.splashes.iter_mut().for_each(|s| s.1 += dt);
        self.splashes.retain(|s| s.1 < 0.21);
        let hard = (feel.get("rain", "amount") - 0.45).max(0.0) * 420.0 * dt.min(0.05);
        for _ in 0..hard as u32 + (self.rng.unit() < hard.fract()) as u32 {
            // More of them close by, and in front of you.
            let (a, far) = (yaw + self.rng.range(-1.5, 1.5), 1.2 + self.rng.unit() * 8.5);
            let from = p.eye(m) + Vec3::new(-a.sin(), 0.0, -a.cos()) * far + Vec3::Y * 3.0;
            if let (t, Some(n)) = sim.solid.ray(from, -Vec3::Y, 14.0)
                && t > 0.05
                && n.n.y > 0.6
            {
                self.splashes.push((from - Vec3::Y * (t - 0.02), 0.0));
            }
        }
        // Dust behind everyone who flies fast enough to hurt somebody.
        for e in sim.enemies.iter().filter(|e| e.thrown && e.vel.length() > m.crash.from) {
            if dt > 0.0 && self.rng.unit() < dt * 45.0 {
                self.puff(e.pos + Vec3::Y * 0.5, 1.2);
            }
        }
        self.step_up = ease(self.step_up, 0.0, 14.0, dt);

        // Quake leans by sideways speed, so it also works when drifting without pressing anything.
        let side = (p.vel.dot(right) / m.run.speed).clamp(-1.0, 1.0);
        let lean = side * 0.7 + strafe * 0.3;
        self.roll = ease(self.roll, -lean * feel.get("strafe_tilt", "degrees"), feel.get("strafe_tilt", "speed").max(1.0), dt);
        if side.abs() > 0.25 {
            self.slide_side = side.signum();
        }
        let sr = if p.sliding { feel.get("slide_camera", "roll") * self.slide_side } else { 0.0 };
        // Down at once, and up again a little slower.
        self.slid = (self.slid + if p.sliding { dt * 9.0 } else { -dt * 6.0 }).clamp(0.0, 1.0);
        if p.sliding && p.on_ground && speed > 6.0 && self.outside.seen() && self.rng.unit() < dt * 42.0 {
            // Dust from your heels, and it stays behind.
            let to = flat(p.vel).normalize_or_zero();
            let aside = self.rng.range(-0.1, 0.5);
            self.puff(p.pos + to * 0.85 + right * aside + Vec3::Y * 0.06, 1.0);
            let b = self.bits.last_mut().unwrap();
            b.vel = b.vel * 0.6 + flat(p.vel) * 0.35 + Vec3::Y * 0.8;
        }
        self.slide_roll = ease(self.slide_roll, -sr, 11.0, dt);
        let turning = angle_diff(yaw, self.last_yaw) / dt.max(1e-4);
        let tr = (turning * 0.35).clamp(-1.0, 1.0) * (speed / 20.0).min(1.0) * feel.get("turn_tilt", "degrees");
        self.turn_roll = ease(self.turn_roll, tr, 6.0, dt);
        let nod = if p.on_ground { 0.0 } else { (p.vel.y / 14.0).clamp(-1.0, 1.0) * feel.get("jump_nod", "degrees") };
        self.nod = ease(self.nod, nod, 7.0, dt);

        // A spring, solved in small steps so it acts the same at any frame rate.
        let stiff = feel.get("landing_dip", "stiff").max(6.0);
        let loose = feel.get("landing_dip", "loose");
        let mut left = dt.min(0.1);
        while left > 0.0 {
            let h = left.min(1.0 / 240.0);
            let damping = 2.0 * stiff * (1.0 - loose);
            self.dip_speed += (-stiff * stiff * self.dip - damping * self.dip_speed) * h;
            self.dip += self.dip_speed * h;
            left -= h;
        }
        self.dip = self.dip.clamp(-0.6, 0.3);

        let fast = ((speed - m.run.speed) / 22.0).clamp(0.0, 1.0);
        self.slams = p.slamming.then(|| {
            let (far, _) = sim.solid.ray(p.pos + Vec3::Y * 0.3, Vec3::NEG_Y, 40.0);
            (self.slams.map_or(0.0, |s| s.0 + dt), p.would_land(p.pos.y + 0.3 - far, &sim.data.movement) > sim.movement().ram.land_from)
        });
        let slam = if p.slamming { feel.get("slam_camera", "fov") } else { 0.0 };
        self.fov_extra = ease(self.fov_extra, fast * feel.get("speed_view", "degrees") + slam + self.blaze.on * feel.get("burn_view", "degrees"), 7.0, dt);
        let rough = if p.sliding { feel.get("slide_camera", "shake") } else { 0.0 }
            + if p.slamming { feel.get("slam_camera", "shake") } else { 0.0 };
        self.shake = (self.shake * (-feel.get("shake", "fade").max(1.0) * dt).exp()).max(rough);
        self.kick = ease(self.kick, 0.0, 9.0, dt);
        self.edge = ease(self.edge, 0.0, 5.0, dt);
        self.rumble.1 -= dt;

        let walking = p.on_ground && !p.sliding && speed > 1.0;
        self.moving = ease(self.moving, walking as u8 as f32, 9.0, dt);
        if walking {
            // A foot comes down each time the view is at its lowest.
            let foot = |s: f32| (s * feel.get("walk_bob", "rate") / std::f32::consts::PI + 0.25).floor();
            let before = foot(self.stride);
            self.stride += dt * (speed / m.run.speed).min(1.3);
            self.tread |= foot(self.stride) != before;
        }

        let amount = feel.get("weapon_sway", "amount");
        let follow = feel.get("weapon_sway", "speed").max(1.0);
        let dy = angle_diff(yaw, self.last_yaw) * amount;
        let dp = (pitch - self.last_pitch) * amount;
        self.sway.0 = ease((self.sway.0 - dy).clamp(-0.22, 0.22), 0.0, follow, dt);
        self.sway.1 = ease((self.sway.1 - dp).clamp(-0.16, 0.16), 0.0, follow, dt);
        self.weapon_kick = ease(self.weapon_kick, 0.0, 8.0, dt);
        let hangs = short_gun(sim) && sim.arms.loaded == 0 && sim.arms.since_attack > 0.16;
        self.six.broke = ease(self.six.broke, hangs as u8 as f32, if hangs { 13.0 } else { 34.0 }, dt);
        self.weapon_slide = ease(self.weapon_slide, p.sliding as u8 as f32, 12.0, dt);
        self.last_yaw = yaw;
        self.last_pitch = pitch;

        if p.sliding && speed > 5.0 {
            self.dust_due += dt * feel.get("slide_dust", "rate");
            let spark = feel.get("slide_dust", "spark") > 0.0 && speed > 14.0;
            while self.dust_due > 1.0 {
                self.dust_due -= 1.0;
                let side = self.rng.range(0.5, 1.2) * if self.rng.unit() < 0.5 { -1.0 } else { 1.0 };
                let at = p.pos + flat(p.vel).normalize_or_zero() * 1.9 + right * side + Vec3::Y * 0.05;
                self.puff(at, 1.4);
                let b = self.bits.last_mut().unwrap();
                b.vel += flat(p.vel) * 0.55;
                b.size *= 0.5;
                if spark {
                    b.color = hex("#ffb84a");
                    b.size *= 0.5;
                    b.dust = false;
                    b.vel.y += 3.0;
                    b.left = 0.5;
                }
            }
        }

        let g = m.air.gravity;
        let mut wet = vec![];
        for b in &mut self.bits {
            b.left -= dt;
            if b.dust {
                b.vel *= 1.0 - (3.0 * dt).min(1.0);
                b.size *= 1.0 - (1.2 * dt).min(1.0);
                b.at += b.vel * dt;
                continue;
            }
            b.vel.y -= g * dt;
            let d = b.vel * dt;
            if b.vel.length_squared() < 0.02 {
                continue;
            }
            let h = sim.solid.trace(b.at, d, Vec3::ZERO);
            b.at += d * h.t;
            b.spin += dt * 9.0;
            if h.t < 1.0 && !h.stuck {
                if b.wet {
                    wet.push((b.at, h.n, b.size));
                    b.left = 0.0;
                }
                b.at += h.n * 0.01;
                b.vel = (b.vel - h.n * b.vel.dot(h.n) * 1.35) * 0.45;
                if b.vel.length() < 1.0 {
                    b.vel = Vec3::ZERO;
                }
            }
        }
        self.bits.retain(|b| b.left > 0.0 && b.size > 0.004);
        let size = feel.get("blood", "size");
        for (at, n, s) in wet {
            let mut k = (0.4 + s * 6.0 * self.rng.range(0.7, 1.5)) * size;
            // Smaller near an edge, so it doesn't hang in the air.
            let (u, w) = n.any_orthonormal_pair();
            let held = |k: f32| {
                [u, -u, w, -w].iter().all(|d| {
                    let from = at + *d * k * 0.55 + n * 0.1;
                    sim.solid.inside(from, Vec3::ZERO).is_none() && sim.solid.ray(from, -n, 0.2).1.is_some()
                })
            };
            for _ in 0..3 {
                if !held(k) {
                    k *= 0.55;
                }
            }
            // Each one a little higher than the last, so two never fight for the same spot.
            self.layer = (self.layer + 1) % 64;
            let lift = 0.012 + self.layer as f32 * 0.0006;
            let yaw = self.rng.range(0.0, 6.28);
            let mesh = self.rng.next_u32() as usize % self.splats.len();
            let light = self.scenes[&self.now].light.at(at + n * 0.1);
            self.spilled += 1;
            self.stains.push_back(Stain { at: models::lay(at + n * lift, n, yaw, k), mesh, light });
        }
        while self.stains.len() > 350 {
            self.stains.pop_front();
        }
        self.aim = aim(sim);
        let eye = sim.player.eye(m);
        let sight = if let Some(a) = self.aim {
            sim.enemy(a.id).map_or(a.far, |e| (e.middle(&sim.data.enemies[&e.kind]) - eye).length())
        } else {
            RESTS
        };
        self.sight = ease(self.sight, sight, 8.0, dt);
        for h in &mut self.hurts {
            h.1 += dt;
        }
        self.hurts.retain(|h| h.1 < 1.0);
        self.arrived += dt;
        let (eye, still) = (self.lens_at.0, sim.run.as_ref().is_some_and(|r| r.phase == sim::run::Phase::Fight && r.coming() == 0));
        let seen = still && sim.enemies.iter().filter(|e| e.alive()).any(|e| {
            let to = e.middle(&sim.data.enemies[&e.kind]) - eye;
            self.on_screen(eye + to).is_some_and(|(x, y, far)| x.abs() < 1.0 && y.abs() < 1.0 && far < 40.0)
                && sim.solid.ray(eye, to.normalize_or_zero(), to.length()).1.is_none()
        });
        self.alone = if still && !seen { self.alone + dt } else { 0.0 };
        self.opened += dt;
        self.doors.animate(sim, dt);
        self.pulled += dt;
        self.grew = self.grew.take().filter(|g| g.1 < 1.0).map(|g| (g.0, g.1 + dt));
        for s in &mut self.souls {
            s.t += dt / FLIES;
            if s.t >= 1.0 {
                self.flare = self.flare.max(s.gives);
            }
        }
        self.souls.retain(|s| s.t < 1.0);
        self.broken.iter_mut().for_each(|b| b.3 += dt);
        self.broken.retain(|b| b.3 < STAYS);
        self.rings.iter_mut().for_each(|r| r.age += dt);
        self.rings.retain(|r| r.age < RUNS.1);
        self.shared.iter_mut().for_each(|s| s.2 += dt);
        self.shared.retain(|s| s.2 < SHARED);
        self.drunk = ease(self.drunk, sim.run.as_ref().is_some_and(|r| r.quirks.sways) as u8 as f32, 0.9, dt);
        self.burn(sim, feel, dt);
        self.blaze(sim, dt);
        self.six(sim, dt);
        let holding = sim.arms.holding.is_some() && sim.run.as_ref().is_some_and(|r| r.weapon == sim.arms.weapon && r.part("wrecking_ball"));
        self.claw = ease(self.claw, if holding { 0.0 } else { 1.0 }, if holding { 22.0 } else { 13.0 }, dt);
        self.screw.step(&sim.arms, dt);
        if self.catch.step(sim, dt) {
            // It snaps shut around them.
            self.shake = self.shake.max(0.45);
            self.rumble = (0.8, 0.10);
            if let Some((at, _)) = self.catch.end(p.eye(&sim.data.movement)) {
                (0..9).for_each(|_| self.puff(at, 3.2));
            }
        }
        if let Some(w) = sim.weapon().filter(|w| w.by_one > 0.0) {
            self.susan.step(&sim.arms, w.magazine, dt);
        }
        let full = (m.run.speed + m.slide.boost).max(0.1);
        let push = if p.sliding && p.on_ground { speed / full } else { 0.0 };
        self.spur.step(dt, push);
        self.fists(sim, dt);
        self.outside.animate(sim, feel, dt);
        // A low candle brings the fog in, until people only appear at arm's length.
        let open = self.pic.air.far;
        let far = sim.run.as_ref().map_or(open, |r| {
            let low = sim.data.run.candle.low;
            let k = if r.phase == Phase::Fight { (r.wax / low * 0.9).clamp(0.0, 1.0) } else { 1.0 };
            if k < 1.0 { 9.0 + 24.0 * k } else { open }
        });
        self.far = ease(self.far, far, if far < self.far { 1.3 } else { 0.9 }, dt);

        // Light is only looked up again after moving a little, and changes smoothly.
        let me = std::iter::once((ME, p.pos + Vec3::Y * 1.2));
        let floats = self.scenes[&self.now].movers.iter().filter_map(|(w, _)| match w {
            movers::What::Float(i, _, mid) => Some((FLOATS + *i as u32, *mid + sim.solid.moved.get(i - 1).copied().unwrap_or_default() + Vec3::Y * 3.5)),
            movers::What::Stand(_, on) => Some((FLOATS, *on + Vec3::new(0.0, 0.8, 1.6))),
            _ => None,
        });
        for (id, at) in me.chain(floats).chain(sim.enemies.iter().map(|e| (e.id, e.pos + Vec3::Y * 1.0))) {
            let near = self.lit.get(&id).is_some_and(|l| l.0.distance_squared(at) < 0.25);
            if !near {
                let now = self.scenes[&self.now].light.at(at);
                let was = self.lit.get(&id).map_or(now, |l| l.1);
                self.lit.insert(id, (at, was.lerp(now, 0.35)));
            }
        }

        for c in &mut self.cracks {
            c.age += dt;
        }
        self.cracks.retain(|c| c.age < 0.4);
        self.tails.animate(sim, dt);
        self.grapple = self.grapple.take().and_then(|mut g| g.step(sim, dt).then_some(g));
        for k in &mut self.markers {
            k.age += dt;
        }
        self.markers.retain(|k| k.age < 0.7);
        for n in &mut self.numbers {
            n.age += dt;
        }
        self.numbers.retain(|n| n.age < if n.kill { 1.0 } else { 0.8 });
        for k in &mut self.presses {
            k.age += dt;
        }
    }

    /// The sounds that come from moving on, not from something that happened: your steps, your heart, the note at a door.
    pub fn steps(&mut self, feel: &Feel, snd: &mut Sounds) {
        if self.thump > 0.0 {
            snd.play("heart", self.thump, 1.0);
        }
        if self.tread {
            snd.play("step", feel.get("steps", "volume"), if self.bone { 1.6 } else { 1.0 });
            if self.in_ash {
                for _ in 0..5 {
                    self.puff(self.last_pos + Vec3::Y * 0.08, 1.6);
                    let b = self.bits.last_mut().unwrap();
                    (b.color, b.size) = (hex("#b9b3bc"), b.size * 1.5);
                }
            }
        }
        (self.thump, self.tread) = (0.0, false);
        if let Some(far) = self.doors.thrown.take() {
            snd.play("open", (16.0 / far).clamp(0.4, 1.0), 1.0);
        }
        if let Some(bad) = self.doors.said.take() {
            snd.play("note", 1.0, 1.0);
            snd.play("read", 1.0, if bad { 0.5 } else { 1.0 });
        }
    }

    /// The world jumped to another moment. Forgets what was in the air, and takes back blood that isn't there yet.
    pub fn jump(&mut self, sim: &Sim, feel: &Feel, look: (f32, f32), spilled: u64, time: f32) {
        for _ in 0..self.spilled.saturating_sub(spilled) {
            self.stains.pop_back();
        }
        self.spilled = self.spilled.min(spilled);
        self.bits.clear();
        self.souls.clear();
        self.shared.clear();
        self.rings.clear();
        self.calm();
        self.six_calm();
        self.numbers.clear();
        self.markers.clear();
        self.hurts.clear();
        self.cracks.clear();
        self.tails.clear();
        self.grapple = None;
        (self.freeze, self.flare, self.edge, self.kick, self.shake, self.weapon_kick) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        // Everything that follows slowly gets there at once.
        (self.last_yaw, self.last_pitch) = look;
        for _ in 0..12 {
            self.animate(sim, feel, look.0, look.1, 0.0, 0.12);
        }
        self.bits.clear();
        (self.time, self.thump, self.tread) = (time, 0.0, false);
        self.outside.reset();
        self.outside.seek(sim, feel);
        self.mask = 0.0;
    }

    pub fn clean(&mut self) {
        self.stains.clear();
        self.bits.clear();
        self.outside.reset();
        self.mask = 0.0;
        self.piston_armed = false;
        self.piston_launch = 9.0;
        self.piston_fired = 9.0;
    }

    /// Ends the outside camera at once, for going into photo mode.
    pub fn stop_outside(&mut self) {
        self.outside.reset();
        self.mask = 0.0;
    }

    /// Holding the button to see yourself from outside. Only the picture changes.
    pub fn watch(&mut self, on: bool) {
        self.outside.watch(on);
    }

    /// For pictures: shows an attack from outside at a fixed time after it starts.
    pub fn set_outside(&mut self, name: &str, at: f32) -> Result<(), String> {
        self.outside.force(name, at)
    }

    /// Sideways degrees to the vertical ones raylib wants.
    fn tall(fov: f32, aspect: f32) -> f32 {
        Self::tall_of(fov.clamp(40.0, 150.0), aspect)
    }
    fn tall_of(fov: f32, aspect: f32) -> f32 {
        (2.0 * ((fov.to_radians() * 0.5).tan() / aspect).atan()).to_degrees()
    }

    /// Draws the whole world into the small picture. With a `lens` it's seen from there, and you're in it. `k` is how far we are between two ticks.
    pub fn draw(
        &mut self,
        g: &mut Gfx,
        sim: &Sim,
        feel: &Feel,
        set: &Settings,
        look: (f32, f32),
        k: f32,
        ghost: Option<&Ghost>,
        window: (i32, i32),
        lens: Option<&Lens>,
    ) {
        surfaces(g, feel, &self.pic, window);
        self.pic.air.weather = crate::gfx::Clouds {
            cover: feel.sky.storm.clamp(0.0, 1.0),
            runs: ((feel.get("rain", "amount") - 0.45) / 0.9).clamp(0.0, 1.0),
            bolt: feel.sky.bolt,
            from: feel.sky.from,
            time: self.time,
        };
        let aspect = g.width as f32 / g.height as f32;
        let (yaw, pitch) = look;
        let p = &sim.player;
        let feet = self.last_pos.lerp(p.pos, k);

        self.kit.ready(sim, false);
        let phase = |r: f32| self.stride * r;
        let bob = |key: &str| feel.get("walk_bob", key) * self.moving;
        let step = phase(feel.get("walk_bob", "rate"));
        let right = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
        let shake = feel.get("shake", "degrees").to_radians() * self.shake;
        // Sines of odd speeds instead of random jumps, so it doesn't flicker at high frame rates.
        let w = |a: f32, b: f32| ((self.time * a).sin() + (self.time * b).sin()) * 0.5 * shake;
        let eye = feet
            + Vec3::Y * (self.eye + self.step_up + self.dip + bob("up") * (step * 2.0).sin())
            + right * bob("side") * step.sin();
        // A blow takes your head along, and your aim comes back by itself.
        let blow = self.fist_head(sim, feel);
        let pitch_all = pitch
            + (self.kick + self.nod + blow.x).to_radians()
            + (self.dip * feel.get("landing_dip", "pitch") * 5.0).to_radians()
            + w(71.0, 113.0);
        let yaw_all = yaw + blow.y.to_radians() + w(83.0, 59.0);
        let fwd = look_dir(yaw_all, pitch_all.clamp(-1.553, 1.553));
        // The Rum Cake: the street leans, but what you aim at stays in the middle.
        let sways = self.drunk * ((self.time * 0.83).sin() * 5.0 + (self.time * 1.37).sin() * 2.5);
        let roll = (self.roll + self.slide_roll + self.turn_roll + bob("roll") * step.sin() + sways + blow.z).to_radians() + w(67.0, 97.0);
        let side = Vec3::new(yaw_all.cos(), 0.0, -yaw_all.sin());
        let up = Quat::from_axis_angle(fwd, roll) * side.cross(fwd);
        let (my_eye, my_fwd, my_up) = (eye, fwd, up);
        let base_fov = if set.fov > 0.0 { set.fov } else { self.pic.fov } + self.fov_extra + self.drunk * (self.time * 1.1).sin() * 3.5;
        let given = lens;
        let out_lens = if given.is_none() { self.outside.lens(sim, feet + Vec3::Y * self.eye, look, base_fov) } else { None };
        let shaking_outside = given.is_none() && out_lens.is_some();
        self.mask = if shaking_outside { self.outside.cover() } else { 0.0 };
        let lens = given.or(out_lens.as_ref());
        // Your candle, for whoever looks at you from outside.
        let mine = lens.map_or(eye, |_| feet + Vec3::Y * (self.eye - 0.15) + look_dir(yaw, 0.0) * 0.6);

        let fov = base_fov;
        let (eye, fwd, up, fov) = lens.map_or((eye, fwd, up, fov), |l| {
            let (ly, lp) = if shaking_outside { (l.yaw + w(83.0, 59.0), (l.pitch + w(71.0, 113.0)).clamp(-1.553, 1.553)) } else { (l.yaw, l.pitch) };
            let fwd = look_dir(ly, lp);
            let side = Vec3::new(ly.cos(), 0.0, -ly.sin());
            let tilt = l.tilt + if shaking_outside { w(67.0, 97.0) } else { 0.0 };
            (l.at, fwd, Quat::from_axis_angle(fwd, tilt) * side.cross(fwd), l.fov)
        });
        // Looking closer.
        let fov = if lens.is_none() { ((fov.to_radians() * 0.5).tan() / self.zoom()).atan().to_degrees() * 2.0 } else { fov };
        let cam = Camera { at: eye, to: eye + fwd, up, fov: Self::tall_of(fov, aspect) };
        let half = |f: f32| (f.to_radians() * 0.5).tan();
        self.half_view = half(cam.fov);
        self.lens_at = (eye, fwd, up, aspect);
        self.lens = half(Self::tall(self.pic.weapon_fov, aspect)) / self.half_view;
        let flicker = 1.0 + (self.time * 11.0).sin() * 0.04 + (self.time * 17.3).sin() * 0.05;
        let lit = self.level(sim) * (1.0 + self.flare * 1.4) * (1.0 + 0.45 * self.blaze.on) * self.breath(feel);
        // Further into the ash you see less far.
        let far = self.far * lens.map_or(1.0, |l| l.fog) * (1.0 - 0.34 * ashen(sim));
        let air = Air { candle: self.pic.air.candle * flicker * lit * lens.map_or(1.0, |l| l.light * 1.8), far, ..self.pic.air };
        let scene = &self.scenes[&self.now];
        g.begin(eye, mine, &air);
        g.camera(&cam, 0.1, 400.0, |g| {
            g.ways(&self.doors.ways(sim));
            g.baked(true);
            g.draw(&scene.level, Mat4::IDENTITY);
            g.baked(false);
            if let Some(land) = &scene.land {
                g.draw(land, Mat4::IDENTITY);
            }
            self.doors.draw(g, sim, eye, self.poster(sim));
            // Only where nothing stands in front of it.
            g.behind(|| g.draw(&scene.sky, Mat4::from_translation(eye)));
            let mut stains = Crowd::default();
            for s in &self.stains {
                stains.add(&self.splats[s.mesh], 0, s.at, &crowd::Look { light: s.light, ..Default::default() });
            }
            g.crowd(&stains);
            let mut loose = Loose::default();
            let (mut crowd, mut shadows) = (Crowd::default(), Crowd::default());
            let dots = 540.0 / g.height as f32;
            for e in &sim.enemies {
                self.enemy(sim, feel, e, k, (eye, fwd, far, dots), &mut crowd, &mut shadows, &mut loose);
            }
            self.folk(eye, dots, &mut crowd, &mut shadows);
            self.big_masks(&mut crowd);
            self.movers(g, sim, k, &mut crowd);
            self.iron.set(sim.iron.as_ref().map(|i| if i.was.distance(i.at) > 2.0 { i.at } else { i.was.lerp(i.at, k) }));
            self.ball(sim, &mut crowd, &mut shadows);
            for b in sim.balls.iter().filter(|b| judges::paper(b)) {
                judges::mark(self.things.get("bad_mark"), b.at + b.vel * (k - 1.0) * DT, b.vel, self.time, &mut crowd);
            }
            g.crowd(&crowd);
            g.crowd(&shadows);
            self.horizon(g, sim, eye, far);
            if let Some(q) = ghost.filter(|_| set.ghost && sim.lap.running).and_then(|h| h.at(sim.lap.ticks as f32 + k)) {
                self.ghost(g, q, eye);
            }
            g.probe(&self.light_of(ME));
            if lens.is_some_and(|l| l.you) {
                match &self.fallen {
                    Some(f) => self.lying(g, sim, feel, f, &mut loose),
                    None => self.you(g, sim, feel, &sim.player, feet, look, &mut loose, false),
                }
            }
            if ashen(sim) > 0.0 {
                self.ash(eye, ashen(sim), &mut loose);
            }
            for b in &self.bits {
                // Right in front of your eyes they shrink, so blood never hides who is behind it.
                let near = ((b.at.distance(eye) - 0.6) / 3.0).clamp(0.12, 1.0);
                if b.glow {
                    loose.cube(b.at, b.size * near, b.spin, b.color, Paint::Glow);
                } else {
                    loose.drop(b.at, b.vel, b.size * near, b.spin, b.color);
                }
            }
            self.dangers(sim, k, &mut loose);
            crate::intro::effects(sim, eye, &mut loose);
            self.teeth(sim, k, &mut loose);
            self.carried(sim, k, eye, &mut loose);
            for (at, wide, high, age) in &self.broken {
                // Up at once, and slowly back.
                let up = (age / 0.04).min(1.0) * (1.0 - ((age - 0.35) / (STAYS - 0.35)).clamp(0.0, 1.0).powi(2));
                self.spikes(sim, *at, *wide, high * up, &mut loose);
            }
            self.slam_sign(sim, k, eye, (feel.get("slam_sign", "ring"), feel.get("slam_sign", "streaks")), &mut loose);
            let mut fire = Fire::default();
            self.embers(g, sim, feel, eye, look, &mut loose, &mut fire);
            self.streaks(eye, &mut loose);
            self.tails.draw(eye, &mut loose);
            if self.catch.out() {
                let right = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
                self.caught(g, sim.player.eye(&sim.data.movement) - Vec3::Y * 0.35 + right * 0.30, &mut loose);
            }
            glass::draw(sim, self.time, eye, &mut loose);
            if let Some(n) = sim.run.as_ref().and_then(|r| r.neighbour) {
                // The one thing the fog doesn't hide.
                g.fog(60.0);
                g.probe(&Probe { around: Vec3::splat(0.55), ..Probe::default() });
                let to = flat(eye - n.at);
                let turn = Quat::from_rotation_y(sim::angles_to(to).0) * Quat::from_rotation_z((self.time * 3.0).sin() * 0.02);
                g.draw(&self.neighbour, Mat4::from_rotation_translation(turn, n.at + Vec3::Y * (self.time * 6.0).sin().abs() * 0.03));
                g.fog(far);
            }
            g.loose(&loose);
            g.fire(&fire);
            let rain = feel.get("rain", "amount");
            if rain > 0.0 {
                g.behind(|| {
                    g.loose(&self.rain(eye, rain));
                    g.loose(&self.splashes(eye));
                });
            }
        });
        // Whoever shoots on the way back sees the weapon at once.
        let shoots = sim.arms.since_attack < 0.25;
        let drop = if shaking_outside { self.outside.weapon_drop().map(|d| if shoots { 0.0 } else { d }) } else { None };
        if given.is_none() && !shaking_outside {
            self.weapon(g, sim, feel, my_eye, my_fwd, my_up, aspect, 0.0);
        } else if let Some(drop) = drop {
            self.weapon(g, sim, feel, my_eye, my_fwd, my_up, aspect, drop);
        }
        g.end();
    }

    /// Drops around you. Each has a place of its own in a box that goes with you, so walking doesn't drag them along.
    fn rain(&self, eye: Vec3, amount: f32) -> Loose {
        const BOX: Vec3 = Vec3::new(22.0, 11.0, 22.0);
        let mut all = Loose::default();
        let mut rng = sim::Rng::new(77);
        let wind = Vec3::new(1.6, 0.0, -0.9);
        for _ in 0..(900.0 * amount) as usize {
            let speed = rng.range(13.0, 19.0);
            let from = Vec3::new(rng.unit(), rng.unit(), rng.unit()) * BOX + (wind - Vec3::Y * speed) * self.time;
            let at = eye + (from - eye).rem_euclid(BOX) - BOX * Vec3::new(0.5, 0.35, 0.5);
            let far = flat(at - eye).length();
            let fade = ((far - 0.8) / 1.5).clamp(0.0, 1.0) * (1.0 - far / 11.0).clamp(0.0, 1.0);
            let long = (wind - Vec3::Y * speed) * 0.032;
            all.thread(at, at + long, 0.006 + far * 0.0011, eye, [176, 176, 214], fade * 0.34);
        }
        all
    }

    /// Where drops hit the ground in hard rain: three small flat pictures, one after the other. A thud, a crown, a ring.
    fn splashes(&self, eye: Vec3) -> Loose {
        let mut all = Loose::default();
        for (at, age) in &self.splashes {
            let d = *at - eye;
            let side = Vec3::new(d.z, 0.0, -d.x).normalize_or(Vec3::X);
            let far = d.length();
            let a = (1.0 - far / 12.0).clamp(0.0, 1.0) * 0.75;
            let c = [186, 188, 222];
            let s = 0.020 + far * 0.0012;
            let mut dot = |x: f32, y: f32, k: f32, a: f32| {
                let p = *at + side * x + Vec3::Y * y;
                all.thread(p, p + Vec3::Y * s * k, s, eye, c, a);
            };
            match (age * 24.0) as u32 {
                0 => dot(0.0, 0.0, 2.6, a),
                1 | 2 => [(-0.055, 0.03), (0.0, 0.06), (0.055, 0.035)].iter().for_each(|p| dot(p.0, p.1, 1.0, a)),
                _ => [(-0.10, 0.05), (0.10, 0.045), (-0.045, 0.0), (0.045, 0.0)].iter().for_each(|p| dot(p.0, p.1, 0.8, a * 0.6)),
            }
        }
        all
    }

    pub(self) fn who(&self, kind: usize, colours: usize) -> &models::Stranger {
        let n = models::KINDS;
        &self.people[if kind < n { kind * models::COLOURS + colours } else { n * models::COLOURS + kind - n }]
    }

    /// Someone, or something, that comes in one piece.
    #[allow(clippy::too_many_arguments)]
    fn thing<'a>(&'a self, sim: &Sim, feel: &Feel, e: &Enemy, m: &'a Many, at: Vec3, yaw: f32, copy: usize, crowd: &mut Crowd<'a>, shadows: &mut Crowd<'a>) {
        let d = &sim.data.enemies[&e.kind];
        let clock = self.still.filter(|_| !e.calm()).unwrap_or(self.time);
        let t = (clock * self.pic.poses).floor() / self.pic.poses + e.id as f32 * 0.37;
        let (mut lean, mut up, mut size) = (Vec3::ZERO, 0.0, Vec3::ONE);
        match d.model.as_str() {
            "barrel" => {
                // It floats.
                lean = Vec3::new((t * 1.7).sin() * 0.07, 0.0, (t * 1.3).cos() * 0.08);
                up = (t * 2.2).sin() * 0.10;
            }
            "drum_cart" => {
                // Two beats, and it jumps with each.
                let beat = (t * 2.3).fract();
                let hit = (1.0 - (beat * 6.0).min(1.0)) + 0.6 * (1.0 - ((beat - 0.38).max(0.0) * 6.0).min(1.0)) * (beat > 0.38) as u8 as f32;
                (up, lean.x) = (hit * 0.07, hit * 0.03);
                size = Vec3::new(1.0 + hit * 0.02, 1.0 - hit * 0.03, 1.0 + hit * 0.02);
            }
            "stand_leg" => {
                // It wobbles on every hit.
                let hit = if e.since_hurt < 0.45 { (1.0 - e.since_hurt / 0.45).powi(2) } else { 0.0 };
                lean.z += (self.time * 47.0).sin() * 0.14 * hit;
                lean.x += (self.time * 39.0).sin() * 0.08 * hit;
            }
            _ => {}
        }
        let mut warn = 0.0;
        if let (Act::Wind(age), Some(b), true) = (e.act, &d.attack, e.alive()) {
            let q = (age / b.windup).min(1.0);
            warn = 0.2 + 0.35 * (q * PI * 5.0).sin().abs();
            size *= 1.0 + 0.12 * q;
            lean.x += 0.22 * q;
        }
        if e.since_hurt < 0.25 {
            let q = (1.0 - e.since_hurt / 0.25) * feel.get("hurt_look", "flinch");
            lean.z += (self.time * 60.0).sin() * 0.05 * q;
            lean.x += 0.05 * q;
        }
        if !e.alive() {
            // Down on one side, and into the ground.
            let q = (e.dead_for * 1.8).min(1.0);
            lean.z += q * q * 0.9;
            up -= (e.dead_for - 0.35).max(0.0) * d.height * 0.6;
            if e.dead_for > 2.2 {
                return;
            }
        }
        let flash = if e.since_hurt < 0.09 { feel.get("hurt_look", "flash") } else { 0.0 };
        let c = hex("#ff3050").map(|c| c as f32 / 255.0);
        let look = crowd::Look { light: self.light_of(e.id), flash, tint: if warn > 0.0 && flash <= 0.0 { [c[0], c[1], c[2], warn] } else { [0.0; 4] } };
        let (lift_add, lean_add) = crate::intro::thing_pose(sim, e);
        (up, lean) = (up + lift_add, lean + lean_add);
        let mat = Mat4::from_scale_rotation_translation(size, Quat::from_euler(EulerRot::YXZ, yaw, lean.x, lean.z), at + Vec3::Y * up);
        crowd.add(m, copy, mat, &look);
        shadows.add(&self.blob, 0, models::lay(at + Vec3::Y * 0.03, Vec3::Y, 0.0, d.width * 1.5), &look);
    }

    fn light_of(&self, id: u32) -> Probe {
        self.lit.get(&id).map_or(Probe::default(), |l| l.1)
    }

    /// Where a point is on the screen, from -1 to 1 across and up. None if it's behind you. Also how far away it is.
    pub fn on_screen(&self, at: Vec3) -> Option<(f32, f32, f32)> {
        let (eye, fwd, up, aspect) = self.lens_at;
        let d = at - eye;
        let z = d.dot(fwd);
        let s = self.half_view.max(0.01) * z;
        (z > 0.1).then(|| (d.dot(fwd.cross(up)) / (s * aspect), d.dot(up) / s, z))
    }

    /// Everything about the candle that changes on its own.
    fn burn(&mut self, sim: &Sim, feel: &Feel, dt: f32) {
        self.wax = ease(self.wax, wax(sim), 9.0, dt);
        self.most = ease(self.most, sim.run.as_ref().map_or(1.0, |r| r.most_wax), 5.0, dt);
        self.goes_at = sim.run.as_ref().filter(|r| r.neighbour.is_some()).and_then(|r| r.goes_at(&sim.data));
        if wax(sim) <= 0.0 && self.wax < 0.004 {
            self.wax = 0.0;
        }
        self.flare = ease(self.flare, 0.0, 4.5, dt);
        let low = sim.data.run.candle.low;
        let now = sim.run.as_ref().filter(|r| r.phase == Phase::Fight && (r.wax > 0.0 || r.quirks.stub > 0.0) && r.wax < low).map_or(0.0, |r| 0.25 + 0.75 * (1.0 - r.wax / low));
        self.dying = ease(self.dying, now, 5.0, dt);
        if self.dying < 0.02 {
            self.dying = 0.0;
        }
        let part = sim.run.as_ref().filter(|r| r.health > 0.0).map_or(1.0, |r| r.health / r.most_health);
        // In a street with nobody left it's only a reminder.
        let calm = if sim.run.as_ref().is_some_and(|r| r.phase == Phase::Fight) { 1.0 } else { 0.4 };
        let weak = if part < LOW_HEALTH { (0.35 + 0.65 * (1.0 - part / LOW_HEALTH)) * calm } else { 0.0 };
        self.weak = ease(self.weak, weak, 5.0, dt);
        if self.weak < 0.02 {
            self.weak = 0.0;
        }
        if self.dying == 0.0 && self.weak == 0.0 {
            self.beat = 0.9;
            return;
        }
        let scared = self.dying.max(self.weak);
        // From a calm heart to a scared one. Never fast enough to be a strobe.
        let was = self.beat;
        self.beat += dt * (1.0 + 1.3 * scared);
        let of = |k: f32, from: &str| if k > 0.0 { (0.35 + 0.65 * k) * feel.get(from, "sound") } else { 0.0 };
        let loud = of(self.dying, "candle_low").max(if calm < 1.0 { 0.0 } else { of(self.weak, "health_low") });
        if self.beat >= 1.0 {
            self.beat -= 1.0;
            self.thump = loud;
        } else if was < DUB && self.beat >= DUB {
            self.thump = loud * 0.6;
        }
    }

    /// How much light the candle gives for what is left of it. It falls a little all the way down, and a lot when it's nearly out.
    fn level(&self, sim: &Sim) -> f32 {
        let low = sim.data.run.candle.low.max(0.05);
        let near = ((self.wax - low * 0.82) / (low * 0.36)).clamp(0.0, 1.0);
        let near = near * near * (3.0 - 2.0 * near);
        (1.0 - 0.72 * self.blaze.out) * (0.45 + 0.55 * (self.wax * 1.25).min(1.0)) * (0.30 + 0.70 * near) * (0.35 + 0.65 * (self.wax / low).min(1.0))
    }

    /// How hard your heart beats right now because your health is low. 0 to 1.
    pub fn throb(&self) -> f32 {
        self.weak.sqrt() * self.pulse()
    }

    /// One heartbeat, strong and then weaker. 0 to 1.
    fn pulse(&self) -> f32 {
        let hit = |t: f32| if t < 0.0 { 0.0 } else { (t * 14.0).min(1.0) * (-t * 5.5).exp() };
        (hit(self.beat) * 1.35 + hit(self.beat - DUB) * 0.8).min(1.0)
    }

    /// How bright the candle is because it's dying. 1 while it isn't.
    fn breath(&self, feel: &Feel) -> f32 {
        let beat = 0.25 + 4.2 * self.pulse();
        let k = self.dying.sqrt() * feel.get("candle_low", "light");
        let wild = (self.time * 31.0).sin() * (self.time * 13.7).sin() + (self.time * 47.0).sin() * 0.4;
        let gone = 0.45 + 0.55 * (0.4 + wild).clamp(0.0, 1.4);
        let s = self.dying.sqrt() * feel.get("candle_low", "sputter");
        (1.0 + (beat - 1.0) * k) * (1.0 + (gone - 1.0) * s)
    }

    pub fn finish(&self, sim: &Sim, feel: &Feel) -> Finish {
        let from = feel.get("speed_lines", "from");
        let fast = ((sim.player.vel.length() - from) / 14.0).clamp(0.0, 1.0);
        let mut polish = polish(feel, self.half_view, self.time);
        crate::intro::polish(sim, &mut polish);
        polish.mask = self.mask;
        // When time slows down the colours step back and the edges come in.
        polish.saturation *= 1.0 - 0.75 * self.six.slow;
        polish.saturation *= 1.0 - self.weak * feel.get("health_low", "grey");
        let ash = ashen(sim);
        polish.saturation *= 1.0 - 0.88 * ash;
        for (w, most) in polish.wash.iter_mut().zip([0.02, 0.05, 0.03]) {
            *w *= 1.0 + most * ash;
        }
        polish.film[1] += 0.9 * self.six.slow + 0.10 * self.six.closer;
        let (eye, fwd, up, _) = self.lens_at;
        polish.from = [eye, fwd, fwd.cross(up), up];
        polish.air = Some(self.pic.air);
        if sim.run.as_ref().is_some_and(|r| r.phase == Phase::Fight) {
            // The whole street gets darker with the candle, colder too.
            let k = self.level(sim).min(1.0);
            for (w, most) in polish.wash.iter_mut().zip([0.54, 0.52, 0.38]) {
                *w *= 1.0 - most * (1.0 - k).powf(1.3);
            }
        }
        Finish {
            lines: (fast * feel.get("speed_lines", "amount")).max(self.blaze.on * 0.5 * (sim.player.speed() / 12.0).min(1.0)),
            edge: {
                let hurt = self.hurts.iter().map(|h| 1.0 - h.1 / 0.6).fold(0.0f32, f32::max);
                let weak = self.weak.sqrt() * feel.get("health_low", "edge") * (0.42 + 0.58 * self.pulse());
                let bad = (hurt * 0.9).max(weak);
                // The dark comes closer between two heartbeats.
                let dark = self.dying.sqrt() * feel.get("candle_low", "edge") * (1.0 - 0.75 * self.pulse()) * 1.15;
                if dark > bad.max(self.edge) {
                    let mut f = polish;
                    // The whole street dims with it, and glows again on the beat.
                    let dim = self.dying.sqrt() * feel.get("candle_low", "light");
                    let p = self.pulse();
                    for (w, warm) in f.wash.iter_mut().zip([0.16, 0.05, -0.02]) {
                        *w *= 1.0 - dim * 0.42 * (1.0 - p) + dim * warm * p;
                    }
                    f.lines = fast * feel.get("speed_lines", "amount");
                    // Both at once: the dark is red.
                    f.edge = [0.02 + 0.40 * self.weak, 0.0, 0.03, dark];
                    return f;
                }
                if bad > self.edge { [0.85, 0.06, 0.16, bad] } else { [1.0, 0.78, 0.3, self.edge] }
            },
            ..polish
        }
    }

    /// Balls of fire, and where each one comes down.
    fn dangers(&self, sim: &Sim, k: f32, loose: &mut Loose) {
        let (hot, pink, dark) = (hex("#ff5a70"), hex("#ffb0b8"), hex("#c02048"));
        // What burns on people. It flickers faster and faster.
        for e in &sim.enemies {
            let Some((left, ..)) = e.fuse else { continue };
            let d = &sim.data.enemies[&e.kind];
            let at = e.pos + e.vel * (k - 1.0) * DT + Vec3::Y * d.height * 0.72;
            let on = (self.time * (14.0 + 26.0 * (1.0 - left).max(0.0))).sin() > 0.0;
            loose.stick(at - Vec3::Y * 0.3, at + Vec3::Y * 0.14, 0.05, 0.05, hex("#a83028"), Paint::Plain);
            loose.cube(at + Vec3::Y * 0.2, if on { 0.17 } else { 0.09 }, self.time * 12.0, hex("#ffe0a0"), Paint::Glow);
        }
        if let Some((sim::boss::Blow::Quake, t)) = king_blow(sim)
            && let Some(d) = sim.map_def().room.as_ref().and_then(|r| r.boss.as_ref()?.king.as_ref())
            && let Some(at) = sim.run.as_ref().and_then(|r| r.boss.as_ref()).and_then(|b| sim.enemy(*b.who.first()?)).map(|e| e.pos)
        {
            // It runs outwards over the ground. When it gets to the edge, don't stand on anything.
            let q = (t / d.quake[0]).clamp(0.0, 1.0);
            let n = 56;
            for (r, thick, c) in [(d.quake[1], 0.16, dark), (d.quake[1] * q, 0.34, hot)] {
                let p = |i: usize, r: f32| { let a = i as f32 / n as f32 * PI * 2.0; Vec3::new(at.x + a.cos() * r, 0.05, at.z + a.sin() * r) };
                for i in (0..n).filter(|i| r < d.quake[1] || i % 2 == 0) {
                    loose.quad([p(i, r), p(i + 1, r), p(i + 1, (r - thick).max(0.0)), p(i, (r - thick).max(0.0))], c, Paint::Glow);
                }
            }
        }
        for (at, wide) in judges::waves(sim) {
            self.spikes(sim, at, wide, 0.30, loose);
            judges::edge(at, wide, loose);
        }
        let wet = matches!(sim.run.as_ref().and_then(|r| r.boss.as_ref()).map(|b| &b.kind), Some(sim::boss::Kind::Flood(_)));
        for b in &sim.balls {
            let (hot, pink, dark) = if b.yours { (hex("#ffc040"), hex("#fff0c0"), hex("#d08020")) } else { (hot, pink, dark) };
            let at = b.at + b.vel * (k - 1.0) * DT;
            if judges::paper(b) {
                // It has a model of its own.
            } else if wet && !b.yours || b.wax {
                // A ball of wax with water in it. The big one has a ring of gold: hit it, and it goes back.
                let shell = if b.wax { hex("#b59a62") } else { [hex("#3f9f94"), hex("#d0503e"), hex("#e0a83c"), hex("#6487c8")][(b.vel.x.abs() * 10.0) as usize % 4] };
                let r = if b.wax { 0.52 } else { 0.27 };
                loose.orb(at, r, self.time * 5.0, shell, Paint::Mask);
                if b.wax {
                    let to = (at - self.last_pos).normalize_or(Vec3::Z);
                    let (u, w) = to.any_orthonormal_pair();
                    let wide = r * (1.55 + 0.25 * (self.time * 16.0).sin());
                    let n = 18;
                    let q = |i: usize, r: f32| { let a = i as f32 / n as f32 * PI * 2.0; at + (u * a.cos() + w * a.sin()) * r };
                    for i in 0..n {
                        loose.quad([q(i, wide), q(i + 1, wide), q(i + 1, wide - 0.07), q(i, wide - 0.07)], hex("#ffc040"), Paint::Glow);
                    }
                }
                for i in 1..5 {
                    let back = i as f32 * 0.05;
                    let was = at - b.vel * back - Vec3::Y * BALL_PULL * 0.5 * back * back;
                    loose.cube(was + Vec3::new((i as f32 * 2.1).sin(), 0.4, (i as f32 * 3.7).cos()) * r * 0.4, r * (0.34 - i as f32 * 0.05), self.time * 5.0 + i as f32, hex("#8fc4d8"), Paint::Plain);
                }
            } else {
            let r = 0.24 + (self.time * 30.0).sin() * 0.03;
            loose.cube(at, r, self.time * 9.0, hot, Paint::Glow);
            loose.cube(at, r * 0.75, -self.time * 7.0, pink, Paint::Glow);
            for i in 1..5 {
                let back = i as f32 * 0.035;
                let was = at - b.vel * back - Vec3::Y * BALL_PULL * 0.5 * back * back;
                loose.cube(was, r * (1.0 - i as f32 * 0.17), self.time * 5.0 + i as f32, if i < 3 { hot } else { dark }, Paint::Glow);
            }
            }
            let (mut p, mut v) = (b.at, b.vel);
            for _ in 0..if b.yours { 0 } else { 90 } {
                let d = v * 0.05;
                let h = sim.solid.trace(p, d, Vec3::splat(0.15));
                if h.t < 1.0 {
                    let mid = p + d * h.t - h.n * 0.11;
                    let (u, w) = h.n.any_orthonormal_pair();
                    let n = 14;
                    for i in 0..n {
                        let q = |i: usize, r: f32| {
                            let a = i as f32 / n as f32 * PI * 2.0;
                            mid + (u * a.cos() + w * a.sin()) * r
                        };
                        loose.quad([q(i, b.burst), q(i + 1, b.burst), q(i + 1, b.burst - 0.12), q(i, b.burst - 0.12)], hot, Paint::Glow);
                    }
                    break;
                }
                p += d;
                v.y -= BALL_PULL * 0.05;
            }
        }
    }

    /// Flakes that never stop coming down. Each has its place in a box around you that repeats.
    fn ash(&self, eye: Vec3, much: f32, loose: &mut Loose) {
        const BOX: f32 = 22.0;
        for i in 0..(60.0 + 260.0 * much) as usize {
            let f = i as f32;
            let r = |k: f32| (f * k + 0.5).sin() * 43758.547;
            let r = |k: f32| { let x = r(k); x - x.floor() };
            let fall = 0.5 + 0.5 * r(3.1);
            let t = self.time;
            let p = Vec3::new(r(12.9) * BOX + (t * 0.6 + f).sin() * 0.5 + t * 0.35, r(78.2) * BOX - t * fall, r(37.7) * BOX + (t * 0.5 + f * 1.7).cos() * 0.5);
            let d = (p - eye).map(|x| (x + BOX * 0.5).rem_euclid(BOX) - BOX * 0.5);
            let far = d.length();
            if far < 1.0 || far > BOX * 0.5 {
                continue;
            }
            // Some of it still glows.
            let hot = i % 23 == 0;
            let size = (0.026 + 0.034 * r(5.3)) * (1.0 - far / BOX);
            loose.cube(eye + d, size, t * 1.5 + f, hex(if hot { "#ff9a4a" } else if i % 3 == 0 { "#8d8890" } else { "#c4bfc6" }), if hot { Paint::Glow } else { Paint::Plain });
        }
    }

    /// What your items put into the room: the two rings and the thread between them, and your letter.
    fn carried(&self, sim: &Sim, k: f32, eye: Vec3, loose: &mut Loose) {
        for r in &self.rings {
            let out = 1.0 - (1.0 - (r.age / RUNS.0).clamp(0.0, 1.0)).powi(2);
            let left = ((RUNS.1 - r.age) / (RUNS.1 - RUNS.0)).clamp(0.0, 1.0);
            let far = r.wide * (0.12 + 0.88 * out);
            // Three rows of dashes, each thinner and further behind.
            for (row, back, thick) in [(0, 0.0, 0.16), (1, 0.34, 0.09), (2, 0.60, 0.05)] {
                let far = far - back * out;
                let n = 40;
                for i in 0..n {
                    // Uneven, but the same ones all the way out.
                    let odd = ((i * 7 + row * 5) % 11) as f32 / 11.0;
                    let at = |k: f32, far: f32| {
                        let (s, c) = ((i as f32 + k + row as f32 * 0.4) / n as f32 * PI * 2.0).sin_cos();
                        r.at + Vec3::new(s, 0.0, c) * far
                    };
                    let (from, to) = (0.06, 0.50 + 0.42 * odd);
                    // Long and thin also while it's small.
                    let w = (thick * (0.6 + 0.8 * odd)).min(far * (to - from) * PI / n as f32 * 0.36) * left;
                    let mid = (from + to) * 0.5;
                    // Pointed at both ends, flat on the ground.
                    let p = [at(from, far), at(mid, far + w), at(to, far), at(mid, far - w)];
                    loose.quad(p, r.color, Paint::Glow);
                    loose.quad([p[3], p[2], p[1], p[0]], r.color, Paint::Glow);
                }
            }
        }
        let Some(r) = &sim.run else { return };
        let gold = hex("#ffd070");
        if let Some((a, b)) = r.quirks.pair {
            let over = |id: u32| sim.enemies.iter().find(|e| e.id == id && e.alive()).map(|e| e.pos + e.vel * (k - 1.0) * DT + Vec3::Y * (sim.data.enemies[&e.kind].height + 0.22));
            if let (Some(a), Some(b)) = (over(a), over(b)) {
                for (at, way) in [(a, 1.0), (b, -1.0)] {
                    // A ring that turns around itself, not a halo. Far away it's larger, or you'd never see it.
                    let size = 0.15 + 0.005 * at.distance(eye);
                    let turn = self.time * 1.5 * way;
                    let side = Vec3::new(turn.cos(), 0.0, turn.sin());
                    let q = |i: usize| {
                        let (s, c) = (i as f32 / 12.0 * PI * 2.0).sin_cos();
                        at + (side * c + Vec3::Y * s) * size
                    };
                    for i in 0..12 {
                        loose.stick(q(i), q(i + 1), size * 0.17, size * 0.17, gold, Paint::Glow);
                    }
                }
                let shine = self.shared.iter().map(|s| 1.0 - s.2 / SHARED).fold(0.0, f32::max);
                let far = a.distance(b);
                let hang = |t: f32| a.lerp(b, t) - Vec3::Y * (t * (1.0 - t) * 4.0) * (0.06 * far).min(0.5) * (1.0 - shine);
                for i in 0..10 {
                    let (from, to) = (hang(i as f32 / 10.0), hang((i + 1) as f32 / 10.0));
                    loose.thread(from, to, 0.012 + 0.0012 * from.distance(eye) + 0.03 * shine, eye, gold, 0.30 + 0.70 * shine);
                }
            }
        }
        for (a, b, age) in &self.shared {
            // The one it went to may already be dead, so the thread has its own places.
            let left = 1.0 - age / SHARED;
            loose.thread(*a, *b, 0.05 * left + 0.001 * a.distance(eye), eye, [255, 236, 180], left);
        }
        if let Some(at) = r.quirks.letter {
            // Folded once, it stands on its two edges like a tent, and light comes out from under it.
            let turn = 0.6f32;
            let (x, z) = (Vec3::new(turn.cos(), 0.0, turn.sin()), Vec3::new(-turn.sin(), 0.0, turn.cos()));
            let top = at + Vec3::Y * 0.30;
            for (way, c) in [(1.0, "#f6ecd0"), (-1.0, "#cdbd96")] {
                let p = [top - x * 0.26, top + x * 0.26, at + x * 0.26 + z * 0.17 * way, at - x * 0.26 + z * 0.17 * way];
                loose.quad(p, hex(c), Paint::Glow);
                loose.quad([p[1], p[0], p[3], p[2]], hex(c), Paint::Glow);
                let mid = (p[0] + p[2]) * 0.5 + z * 0.012 * way;
                loose.cube(mid, 0.05, 0.0, hex("#9c1e2a"), Paint::Glow);
            }
            // So it can be found: sparks go up from it.
            for i in 0..14 {
                let t = (self.time * 0.28 + i as f32 / 14.0).fract();
                let a = i as f32 * 2.4 + t * 1.5;
                let p = top + Vec3::new(a.cos() * 0.16, 0.05 + t * 3.6, a.sin() * 0.16);
                loose.cube(p, (0.014 + 0.0018 * p.distance(eye)) * (1.0 - t).sqrt(), a, gold, Paint::Glow);
            }
        }
    }

    /// Gold teeth: a crown and two roots.
    fn teeth(&self, sim: &Sim, k: f32, loose: &mut Loose) {
        for (i, t) in sim.teeth.iter().enumerate() {
            let at = t.at + t.vel * (k - 1.0) * DT;
            let still = t.vel == Vec3::ZERO;
            let at = at + Vec3::Y * if still { 0.12 + (self.time * 3.0 + i as f32).sin() * 0.04 } else { 0.0 };
            let turn = self.time * if still { 1.6 } else { 9.0 } + i as f32;
            let side = Vec3::new(turn.cos(), 0.0, turn.sin());
            let shine = (self.time * 2.3 + i as f32 * 1.7).sin().max(0.0).powi(12);
            let c = if shine > 0.5 { hex("#fff3c4") } else { hex("#f2b632") };
            loose.cube(at + Vec3::Y * 0.05, 0.075, turn, c, Paint::Glow);
            for d in [-1.0, 1.0] {
                loose.stick(at + side * 0.04 * d, at + side * 0.055 * d - Vec3::Y * 0.12, 0.034, 0.008, hex("#d8952a"), Paint::Glow);
            }
        }
    }

    /// The person you raced last time, see-through by leaving out every other stripe.
    fn ghost(&self, g: &Gfx, q: [f32; 5], eye: Vec3) {
        let at = Vec3::new(q[0], q[1], q[2]);
        if flat(at - eye).length() < 1.2 {
            return;
        }
        let low = q[4] > 0.5;
        let s = 1.8 / PERSON_HEIGHT;
        let m = Mat4::from_scale_rotation_translation(
            Vec3::new(s, if low { s * 0.6 } else { s }, s),
            Quat::from_rotation_y(q[3]) * Quat::from_rotation_x(if low { 0.5 } else { -0.12 }),
            at,
        );
        g.tint(hex("#8fd0ff"), 0.75);
        let who = &self.myself;
        g.draw(&who.body, m);
        g.draw(&who.head, m * Mat4::from_translation(NECK));
        g.tint([0; 3], 0.0);
    }

    /// People who live on the map and want nothing from you. They look at you when you come close.
    /// `look` is what kind they are and their colours, `id` what they do: serve, hammer, dance or nothing.
    fn folk<'a>(&'a self, eye: Vec3, dots: f32, crowd: &mut Crowd<'a>, shadows: &mut Crowd<'a>) {
        for (i, (p, lit)) in self.doors.stand.iter().filter(|p| p.0.model == "person").enumerate() {
            let mut n = p.look.split(' ').filter_map(|w| w.parse::<usize>().ok());
            let (kind, colours) = (n.next().unwrap_or(0) % models::KINDS, n.next().unwrap_or(0) % models::COLOURS);
            let who = self.who(kind, colours);
            let t = (self.time * self.pic.poses).floor() / self.pic.poses + i as f32 * 1.7;
            let far = eye.distance(p.at);
            let copy = Many::copy(far * dots);
            let yaw = p.yaw.to_radians();
            let s = if p.size.y > 0.0 { p.size.y } else { 1.9 } / PERSON_HEIGHT;
            let to = angle_diff(sim::angles_to(eye - p.at).0, yaw).clamp(-1.0, 1.0) * ((9.0 - far) / 3.0).clamp(0.0, 1.0);
            // How they lean, how high they are, and how each arm swings and is raised.
            let (lean, turn, up, left, right) = match p.id.as_str() {
                "hammer" => {
                    let k = (t * 0.55).fract();
                    let swing = if k < 0.6 { k / 0.6 } else { 1.0 - ((k - 0.6) / 0.12).min(1.0) };
                    (0.12 + 0.12 * (1.0 - swing), 0.0, 0.0, (0.7, 0.05), (0.75 + 1.35 * swing, 0.05))
                }
                "dance" => ((t * 3.1).sin() * 0.07, (t * 1.55).sin() * 0.5, (t * 6.2).sin().abs() * 0.12, (0.5 + (t * 6.2).sin() * 0.5, 0.9), (0.5 - (t * 6.2).sin() * 0.5, 0.9)),
                "serve" => (0.05, 0.0, 0.0, (0.75, 0.12), (0.75 + (t * 0.9).sin().max(0.6) - 0.6, 0.12)),
                _ => ((t * 0.8).sin() * 0.03, (t * 0.5).sin() * 0.08, 0.0, ((t * 0.9).sin() * 0.08, 0.10), ((t * 0.7).sin() * 0.10, 0.10)),
            };
            let base = Mat4::from_scale_rotation_translation(Vec3::splat(s), Quat::from_euler(EulerRot::YXZ, yaw + turn, -lean, 0.0), p.at + Vec3::Y * up);
            let look = crowd::Look { light: *lit, ..Default::default() };
            crowd.add(&who.body, copy, base, &look);
            let nod = Quat::from_euler(EulerRot::YXZ, to, 0.0, (t * 1.1).sin() * 0.05);
            crowd.add(&who.head, copy, base * Mat4::from_rotation_translation(nod, NECK), &look);
            for (mirror, (swing, raise)) in [(-1.0, left), (1.0, right)] {
                let q = Quat::from_euler(EulerRot::ZXY, raise * mirror, swing, 0.0);
                crowd.add(&who.arm, copy, base * Mat4::from_scale_rotation_translation(Vec3::new(mirror, 1.0, 1.0), q, Vec3::new(SHOULDER.x * mirror, SHOULDER.y, SHOULDER.z)), &look);
            }
            shadows.add(&self.blob, 0, models::lay(p.at + Vec3::Y * 0.03, Vec3::Y, 0.0, 1.1), &look);
        }
    }

    /// `from` is where you are, which way you look, how far you see, and how much coarser than 540 lines the picture is.
    #[allow(clippy::too_many_arguments)]
    fn enemy<'a>(&'a self, sim: &Sim, feel: &Feel, e: &Enemy, k: f32, from_eye: (Vec3, Vec3, f32, f32), crowd: &mut Crowd<'a>, shadows: &mut Crowd<'a>, loose: &mut Loose) {
        let d = &sim.data.enemies[&e.kind];
        let (from, from_yaw) = self.before.get(&e.id).copied().unwrap_or((e.pos, e.yaw));
        // Position and hitbox move smoothly, only the pose jumps.
        let at = if from.distance(e.pos) > 3.0 { e.pos } else { from.lerp(e.pos, k) };
        let at = at + crate::intro::enemy_offset(sim, e);
        let yaw = from_yaw + angle_diff(e.yaw, from_yaw) * k;
        let hanging = d.model == "hanging";
        let dead = !e.alive();
        if dead && e.dead_for > 1.6 && d.respawn > 0.0 {
            return;
        }
        // Nobody sees what is behind them, or lost in the fog.
        let (eye, ahead, fog, dots) = from_eye;
        let to = at + Vec3::Y * d.height * 0.5 - eye;
        let distance = to.length();
        if distance > fog * 2.3 || distance > 4.0 && to.dot(ahead) < -2.0 {
            return;
        }
        let copy = Many::copy(distance * dots);
        let (colours, kind_of, wide) = models::who(&d.model, e.id);
        if let Some(m) = self.things.get(judges::broken(sim, e.id).unwrap_or(&d.model)) {
            let yaw = crate::intro::face_camera(sim, e, at, eye, yaw);
            return self.thing(sim, feel, e, m, at, yaw, copy, crowd, shadows);
        }
        let who = self.who(kind_of, colours);
        let t = (self.time * self.pic.poses).floor() / self.pic.poses + e.id as f32 * 0.37;
        let speed = flat(e.vel).length();
        if let Some(leg) = &who.leg {
            return self.on_stilts(feel, e, d, who, leg, at, yaw, t, copy, crowd, shadows);
        }
        let s = d.height / PERSON_HEIGHT;

        let mut lift = 0.0;
        let mut lean = Vec3::ZERO; // pitch, yaw, roll
        let (mut left, mut right) = ((0.0f32, 0.0f32), (0.0f32, 0.0f32)); // swing, raise
        if hanging {
            lean.z = (t * 1.7).sin() * 0.1;
            lean.y = t * 0.4;
            left = (0.0, 1.2 + (t * 2.0).sin() * 0.1);
            right = (0.0, 1.2 - (t * 2.0).sin() * 0.1);
            let top = at + Vec3::Y * d.height;
            loose.stick(top - Vec3::Y * 0.15, top + Vec3::Y * 14.0, 0.02, 0.02, hex("#3a2a34"), Paint::Plain);
        } else if speed > 0.8 && e.on_ground && e.down <= 0.0 {
            let a = t * 13.0;
            lift = a.sin().abs() * 0.16;
            lean = Vec3::new(-0.2, 0.0, a.sin() * 0.13);
            left = (a.sin() * 0.9, 0.0);
            right = (-a.sin() * 0.9, 0.0);
        } else {
            lean.z = (t * 2.1).sin() * 0.04;
            left.0 = (t * 1.6).sin() * 0.1;
            right.0 = -(t * 1.6).sin() * 0.1;
        }
        // The warning before an attack: one pose each, held long enough to read.
        let blow = d.attack.as_ref();
        let kind = blow.map(|b| b.kind);
        let mut puffed = 1.0;
        let mut warn = 0.0;
        match e.act {
            Act::Wind(age) if !dead => {
                let q = (age / blow.map_or(1.0, |b| b.windup)).min(1.0);
                let fast = (q * 5.0).min(1.0);
                let tremble = (t * 50.0).sin() * 0.05;
                warn = 0.2 + 0.35 * (q * PI * 5.0).sin().abs();
                lift = 0.0;
                match kind {
                    Some(BlowKind::Rush) => {
                        // Down like a runner at the start.
                        lean = Vec3::new(-0.75 * fast, 0.0, tremble);
                        left = (-1.0, 0.25);
                        right = (1.5, 0.25);
                    }
                    Some(BlowKind::Spit) => {
                        // Leans back and swells.
                        lean = Vec3::new(0.5 * fast, 0.0, tremble * 0.6);
                        left = (-0.5, 0.9 * fast);
                        right = (-0.5, 0.9 * fast);
                        puffed = 1.0 + 0.4 * q;
                    }
                    _ => {
                        lean = Vec3::new(0.25 * fast, 0.0, tremble);
                        left = (0.4, 2.5 * fast);
                        right = (0.4, 2.5 * fast);
                    }
                }
            }
            Act::Rush { .. } => {
                lean = Vec3::new(-0.6, 0.0, (t * 26.0).sin() * 0.16);
                left = (-1.5, 0.5);
                right = (-1.5, 0.5);
            }
            Act::Rest(rest) if blow.is_some_and(|b| b.rest - rest < 0.22 && b.rest >= rest) && kind == Some(BlowKind::Claw) => {
                lean = Vec3::new(-0.55, 0.0, 0.0);
                left = (1.7, 0.1);
                right = (1.7, 0.1);
            }
            _ => {}
        }
        if d.model == "king" && !dead {
            // He sits, with one hand on his staff, and beats time while they play.
            let quiet = sim::boss::quiet(sim);
            let beat = if quiet { 0.0 } else { (t * 2.3 * PI).sin().max(0.0) };
            lean = Vec3::new(if quiet { -0.10 - 0.05 * (t * 2.0).sin() } else { 0.0 }, 0.0, (t * 1.1).sin() * 0.04);
            left = (0.55 + 0.25 * beat, 0.35);
            right = (0.75, 0.25);
            lift = 0.0;
            if let Some((b, age)) = king_blow(sim) {
                let q = (age * 3.4).min(1.0);
                let tremble = (t * 50.0).sin() * 0.05;
                warn = 0.2 + 0.35 * (age * 14.0).sin().abs();
                match b {
                    sim::boss::Blow::Quake => (right, left, lean) = ((2.7 * q, 0.15), (2.2 * q, 0.35), Vec3::new(0.26 * q, 0.0, tremble)),
                    sim::boss::Blow::Hand => (left, lean) = ((1.2, 1.5 * q), Vec3::new(0.1, -0.7 * q, tremble)),
                    sim::boss::Blow::Fire => (left, right, lean, puffed) = ((-0.5, 0.9 * q), (0.75, 0.25), Vec3::new(0.35 * q, 0.0, tremble), 1.0 + 0.16 * q),
                }
            }
        }
        if d.model == "gentleman" && !dead {
            if e.calm() {
                // Slowly, swaying, and a deep bow now and then.
                let a = t * 3.4;
                let still = speed < 0.4;
                (lift, lean) = (a.sin().abs() * 0.05, Vec3::new(if still { -0.5 } else { 0.0 }, 0.0, a.sin() * 0.07));
                (left, right) = ((a.sin() * 0.35, 0.12), if still { (0.9, 0.5) } else { (-a.sin() * 0.35, 0.12) });
            }
            if let Some(age) = sim.run.as_ref().and_then(|r| r.small.as_ref()).filter(|s| s.id == e.id).and_then(|s| s.twirl) {
                let warns = sim.data.night.small.twirl[0];
                let q = (age / warns).min(1.0);
                let up = 1.12 * (q * 2.5).min(1.0);
                (left, right, lift) = ((0.0, up), (0.0, up), 0.0);
                // Winds up the other way first.
                lean = Vec3::new(0.0, if q < 1.0 { -0.9 * q } else { -0.9 + (age - warns) * 11.0 }, (t * 9.0).sin() * 0.05);
                warn = 0.25 + 0.3 * (age * 16.0).sin().abs();
            }
        }
        if d.model == "judge" && !dead {
            if let Some(sim::boss::Kind::Judges(j)) = sim.run.as_ref().and_then(|r| r.boss.as_ref()).map(|b| &b.kind)
                && j.since_broke < 1.1
            {
                // A nought from all of them.
                let q = (j.since_broke * 7.0).min(1.0) * ((1.1 - j.since_broke) * 5.0).min(1.0);
                right = (right.0 * (1.0 - q) + 2.5 * q, right.1 * (1.0 - q) + 0.15 * q);
            }
            judges::pose(sim, e.id, t, &mut left, &mut right, &mut lean, &mut warn);
        }
        // Whoever broke free shakes with it, arms up.
        if !dead
            && sim.run.as_ref().and_then(|r| r.boss.as_ref()).is_some_and(|b| b.freeing.is_some() && b.who.contains(&e.id))
        {
            let q = 1.0 - (sim.run.as_ref().and_then(|r| r.boss.as_ref()).and_then(|b| b.freeing).unwrap_or(0.0) / 1.5).clamp(0.0, 1.0);
            warn = warn.max(0.25 + 0.25 * (t * 17.0).sin().abs());
            lean.x += 0.10 * (q * 6.0).sin() * q;
            left.1 += 0.9 * (0.4 + 0.6 * q);
            right.1 += 0.9 * (0.4 + 0.6 * q);
        }
        crate::intro::pose(sim, e, &mut lean, &mut lift, &mut left, &mut right, &mut puffed, &mut warn);
        if e.kneel > 0.0 && !dead && !hanging && e.down <= 0.0 {
            // On their knees with the robe on the ground, bent over their hands. Down fast, up slowly.
            let q = (e.kneel * 4.0).min(1.0);
            lift = -PERSON_HEIGHT * 0.24 * q;
            lean = Vec3::new(-0.34 * q, 0.0, (t * 1.2).sin() * 0.02);
            left = (1.25 * q, -0.22 * q);
            right = (1.25 * q, -0.22 * q);
        }
        if e.grabbed {
            lean = Vec3::new(0.35, 0.0, (t * 40.0).sin() * 0.12);
            left = (1.8, 0.7);
            right = (1.8, 0.7);
        }
        let flinch = feel.get("hurt_look", "flinch");
        if e.since_hurt < 0.25 {
            let q = (1.0 - e.since_hurt / 0.25) * flinch;
            lean.x += 0.45 * q;
            lean.z += 0.25 * q * if e.id % 2 == 0 { 1.0 } else { -1.0 };
            left.1 += 0.9 * q;
            right.1 += 0.9 * q;
        }
        let mut squash = 1.0;
        if e.since_bounce < 0.3 {
            squash = 1.0 - 0.45 * (1.0 - e.since_bounce / 0.3);
        }
        // Falling over backwards, and getting up.
        let lying = if dead { (e.dead_for * 5.0).min(1.0) } else if e.down > 0.0 { (e.down * 4.0).min(1.0) } else { 0.0 };
        if lying > 0.0 && !hanging {
            lean.x = lean.x * (1.0 - lying) + FRAC_PI_2 * 0.96 * lying;
            lift += 0.3 * lying;
            left.1 += 1.1 * lying;
            right.1 += 1.3 * lying;
        }
        if dead {
            squash *= 1.0 - (e.dead_for - 0.9).clamp(0.0, 0.7) * 1.3;
        }
        let base = Mat4::from_scale_rotation_translation(
            Vec3::new(s * wide * puffed.sqrt(), s * squash, s * wide * puffed.sqrt()),
            Quat::from_euler(EulerRot::YXZ, yaw + lean.y, lean.x, lean.z),
            at + Vec3::Y * lift * s,
        );
        let flash = if e.since_hurt < 0.09 { feel.get("hurt_look", "flash") } else { 0.0 };
        // The whip's strong part is hard to judge by eye, so whoever stands in it glows.
        let glows = self.aim.is_some_and(|a| a.strong && a.id == e.id) && sim.weapon().is_some_and(|w| w.attack.sweet_from.is_some());
        let mut look = crowd::Look { light: self.light_of(e.id), flash, tint: [0.0; 4] };
        let mut tint = |c: Rgb, k: f32| look.tint = [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, k];
        if warn > 0.0 && flash <= 0.0 {
            // Whatever is about to hurt you is red.
            tint(hex("#ff3050"), warn);
        } else if glows && flash <= 0.0 && feel.get("crosshair", "reach") > 0.0 {
            tint(hex("#ffc040"), 0.26 + 0.08 * (self.time * 9.0).sin());
        } else if e.shell && flash <= 0.0 {
            // A pale coat of wax, until the first hit cracks it.
            tint(hex(WAXED.0), WAXED.1);
        }
        crowd.add(&who.body, copy, base, &look);
        let bow = if e.kneel > 0.0 && !dead { -0.45 * (e.kneel * 4.0).min(1.0) } else { 0.0 };
        let (turn, nod_pitch, nod_roll) = crate::intro::head_turn(sim, e);
        let nod = Quat::from_euler(EulerRot::YXZ, (t * 1.3).sin() * 0.12 + turn, bow + nod_pitch, (t * 2.3).sin() * 0.07 + nod_roll);
        let big = Vec3::splat(if kind == Some(BlowKind::Spit) { puffed } else { 1.0 }) / Vec3::new(wide, 1.0, wide).max(Vec3::ONE);
        let head = base * Mat4::from_scale_rotation_translation(big, nod, NECK);
        if let Some(heads) = crate::intro::triplet_heads(sim, e, head, big) {
            for (m, kind_of) in heads {
                let hw = self.who(kind_of, 0);
                crowd.add(&hw.head, copy, m, &look);
            }
        } else {
            crowd.add(&who.head, copy, head, &look);
        }
        if let Some((m, kind_of)) = crate::intro::small_face(sim, e, base, big) {
            let fw = self.who(kind_of, 0);
            crowd.add(&fw.head, copy, m, &look);
        }
        // What they wear on top of that, later in the night.
        let worn = e.dress.checked_sub(1).and_then(|i| d.dress.get(i as usize)).filter(|w| !w.pot || e.pot);
        let worn = worn.and_then(|w| Some((w.on.as_str(), self.things.get(&w.model)?)));
        match worn {
            Some(("head", m)) => crowd.add(m, copy, head, &look),
            Some(("body", m)) => crowd.add(m, copy, base, &look),
            _ => {}
        }
        for (mirror, (swing, raise)) in [(-1.0, left), (1.0, right)] {
            let q = Quat::from_euler(EulerRot::ZXY, raise * mirror, swing, 0.0);
            let m = Mat4::from_scale_rotation_translation(
                Vec3::new(mirror, 1.0, 1.0),
                q,
                Vec3::new(SHOULDER.x * mirror, SHOULDER.y, SHOULDER.z),
            );
            crowd.add(&who.arm, copy, base * m, &look);
            let sign = judges::sign(sim, e.id).and_then(|n| self.things.get(n));
            if let Some(h) = sign.or(who.hold.as_ref()).filter(|_| mirror > 0.0) {
                crowd.add(h, copy, base * m, &look);
            }
            if let Some(("hands", h)) = worn {
                crowd.add(h, copy, base * m, &look);
            }
        }
        if distance > 45.0 {
            return;
        }
        let (far, hit) = sim.solid.ray(at + Vec3::Y * 0.3, Vec3::NEG_Y, 14.0);
        if let Some(h) = hit {
            let size = d.width * 1.5 * (1.0 - far / 16.0);
            shadows.add(&self.blob, 0, models::lay(at + Vec3::Y * (0.3 - far) + h.n * 0.03, h.n, 0.0, size), &look);
        }
    }

    /// Somebody on stilts. The legs are pieces of their own, and all of it goes over like a tree.
    #[allow(clippy::too_many_arguments)]
    fn on_stilts<'a>(&'a self, feel: &Feel, e: &Enemy, d: &sim::data::Enemy, who: &'a Stranger, leg: &'a Many, at: Vec3, yaw: f32, t: f32, copy: usize, crowd: &mut Crowd<'a>, shadows: &mut Crowd<'a>) {
        let dead = !e.alive();
        let speed = flat(e.vel).length();
        // How far each leg is in front, how the upper body leans, and the arms.
        let (mut step, mut sway) = (0.0, (t * 1.3).sin() * 0.035);
        let mut lean = Vec3::new(-0.10, 0.0, 0.0);
        let (mut left, mut right) = ((0.25 + (t * 1.6).sin() * 0.1, 0.55), (0.35, 0.18));
        if speed > 0.8 && e.on_ground {
            let a = t * 6.5;
            (step, sway) = (a.sin() * 0.42, a.cos() * 0.07);
            left = (-a.sin() * 0.7, 0.75);
            right = (0.45 + a.sin() * 0.25, 0.2);
        }
        let mut warn = 0.0;
        let blow = d.attack.as_ref();
        match e.act {
            _ if dead || e.tip.is_some() => {
                // Arms out, as if there was something to hold on to.
                (left, right, lean, step) = ((0.9, 1.6), (0.7, 1.3), Vec3::new(0.15, 0.0, 0.0), 0.14);
            }
            Act::Wind(age) => {
                // The umbrella goes all the way up and stays there, so you see it over everybody's head.
                let q = (age / blow.map_or(1.0, |b| b.windup)).min(1.0);
                let fast = (q * 4.0).min(1.0);
                warn = 0.2 + 0.35 * (q * PI * 5.0).sin().abs();
                lean = Vec3::new(0.24 * fast, 0.0, (t * 50.0).sin() * 0.03);
                (left, right, step, sway) = ((1.5 * fast, 0.2), (3.0 * fast, 0.1), 0.2, 0.0);
            }
            Act::Rest(rest) if blow.is_some_and(|b| b.rest - rest < 0.4 && b.rest >= rest) => {
                // And down, with everything above the hips behind it.
                (left, right, lean, step) = ((-0.9, 0.5), (1.0, 0.0), Vec3::new(-0.78, 0.0, 0.0), 0.3);
            }
            _ => {}
        }
        if e.grabbed {
            (left, right, sway) = ((1.8, 0.9), (1.6, 0.9), (t * 40.0).sin() * 0.06);
        }
        if e.since_hurt < 0.25 {
            let q = (1.0 - e.since_hurt / 0.25) * feel.get("hurt_look", "flinch");
            lean.x += 0.35 * q;
            left.1 += 0.8 * q;
            right.1 += 0.6 * q;
        }
        // Killed on their feet, they go over backwards.
        let over = match e.tip {
            Some(tip) => Some((tip.dir, tip.lean(d))),
            None if dead => Some((-sim::look_dir(yaw, 0.0), (e.dead_for / 0.45).min(1.0).powi(2) * 1.5)),
            None => None,
        };
        let fallen = over.map_or(Quat::IDENTITY, |(dir, a)| Quat::from_axis_angle(Vec3::Y.cross(dir).normalize_or(Vec3::X), a));
        let lying = over.map_or(0.0, |o| o.1 / 1.5);
        let flatter = if dead { 1.0 - (e.dead_for - 0.9).clamp(0.0, 0.7) * 1.3 } else { 1.0 };
        let ground = Mat4::from_scale_rotation_translation(Vec3::new(1.0, flatter, 1.0), Quat::IDENTITY, at + Vec3::Y * 0.12 * lying);
        // Both feet stay on the ground, so the hips come down a little with every step.
        let hips = ground * Mat4::from_quat(fallen) * Mat4::from_rotation_translation(Quat::from_euler(EulerRot::YXZ, yaw, 0.0, sway), Vec3::Y * models::STILT * step.cos());
        let flash = if e.since_hurt < 0.09 { feel.get("hurt_look", "flash") } else { 0.0 };
        let glows = self.aim.is_some_and(|a| a.strong && a.id == e.id) && feel.get("crosshair", "reach") > 0.0;
        let tint = match () {
            _ if flash > 0.0 => None,
            _ if warn > 0.0 => Some(("#ff3050", warn)),
            _ if glows => Some(("#ffc040", 0.26 + 0.08 * (self.time * 9.0).sin())),
            _ if e.shell => Some(WAXED),
            _ => None,
        };
        let tint = tint.map_or([0.0; 4], |(c, k)| {
            let c = hex(c).map(|x| x as f32 / 255.0);
            [c[0], c[1], c[2], k]
        });
        let look = crowd::Look { light: self.light_of(e.id), flash, tint };
        let hip = models::HIP;
        for mirror in [-1.0, 1.0] {
            let q = Quat::from_euler(EulerRot::ZXY, 0.05 * mirror, step * mirror, 0.0);
            crowd.add(leg, copy, hips * Mat4::from_scale_rotation_translation(Vec3::new(mirror, 1.0, 1.0), q, Vec3::X * hip.x * mirror), &look);
        }
        // Everything else turns around the hips.
        let body = hips * Mat4::from_quat(Quat::from_euler(EulerRot::YXZ, lean.y, lean.x, lean.z)) * Mat4::from_translation(Vec3::NEG_Y * hip.y);
        crowd.add(&who.body, copy, body, &look);
        let nod = Quat::from_euler(EulerRot::YXZ, (t * 1.3).sin() * 0.14, -0.22 - lean.x * 0.5, (t * 1.9).sin() * 0.06);
        crowd.add(&who.head, copy, body * Mat4::from_rotation_translation(nod, NECK), &look);
        for (mirror, (swing, raise)) in [(-1.0, left), (1.0, right)] {
            let q = Quat::from_euler(EulerRot::ZXY, raise * mirror, swing, 0.0);
            let m = body * Mat4::from_scale_rotation_translation(Vec3::new(mirror, 1.0, 1.0), q, Vec3::new(SHOULDER.x * 0.84 * mirror, SHOULDER.y, SHOULDER.z));
            crowd.add(&who.arm, copy, m, &look);
            if let Some(h) = who.hold.as_ref().filter(|_| mirror > 0.0) {
                crowd.add(h, copy, m, &look);
            }
        }
        shadows.add(&self.blob, 0, models::lay(at + Vec3::Y * 0.03, Vec3::Y, 0.0, d.width * 1.6), &look);
    }
}

/// The coat of wax somebody wears until the first hit cracks it. Below 0 the picture knows it as wax, see scene.fs.
const WAXED: (&str, f32) = ("#ffdf9c", -1.0);

/// Where in a heartbeat the second, weaker beat comes.
const DUB: f32 = 0.26;

/// The size of the picture and its patterns, as picked in the picture lab.
pub fn surfaces(g: &mut Gfx, feel: &Feel, pic: &Picture, window: (i32, i32)) {
    g.resize(feel.get("picture_size", "lines") as i32, pic.fine, pic.smooth, window);
    g.surface(Surface {
        dots: feel.get("texture_size", "dots") as usize,
        dirt: feel.get("dirt", "amount"),
        gravel: feel.get("dirt", "gravel"),
    });
    g.palette.clone_from(&pic.palette);
}

/// What the picture lab does to a finished picture.
pub fn polish(feel: &Feel, slope: f32, time: f32) -> Finish {
    Finish {
        slope,
        corners: feel.get("corners", "amount"),
        ink: [feel.get("ink", "amount"), feel.get("ink", "dots")],
        glow: [feel.get("glow", "amount"), feel.get("glow", "from")],
        contrast: feel.get("mood", "contrast").max(0.1),
        saturation: feel.get("mood", "saturation"),
        wash: ["red", "green", "blue"].map(|k| feel.get("mood", k)),
        film: [feel.get("grain", "grain"), feel.get("grain", "edges")],
        steps: feel.get("colours", "steps"),
        levels: feel.get("colours", "levels"),
        palette: feel.get("colours", "palette") > 0.0,
        dither: feel.get("dither", "kind"),
        screen: feel.get("screen", "kind"),
        water: [feel.get("water", "damp"), feel.get("water", "puddles")],
        mirror: [feel.get("mirror", "amount"), feel.get("mirror", "broken")],
        rain: feel.get("rain", "amount"),
        dust: feel.get("dust", "amount"),
        time,
        ..Default::default()
    }
}

/// The candle as the rules have it. In the grey room it never burns down.
fn wax(sim: &Sim) -> f32 {
    // The stub is the last finger's width of it.
    sim.run.as_ref().map_or(0.85, |r| if r.quirks.stub > 0.0 { r.wax.max(0.045) } else { r.wax })
}

/// The enemy the weapon would hit from here, or the one it would hit from a few steps closer.
fn aim(sim: &Sim) -> Option<Aim> {
    let w = &sim.weapon()?.attack;
    let (eye, look) = (sim.player.eye(&sim.data.movement), sim.player.look());
    if w.apart > 0.0 {
        let mut found: Vec<(u32, f32, u8)> = vec![];
        for side in 0..2u32 {
            let (from, dir) = sim::weapon::barrel(w, &sim.solid, eye, look, side);
            let (reach, _) = sim.solid.ray(from, dir, w.range);
            let mut hits = sim::weapon::targets_on_line(&sim.enemies, &sim.data, from, dir, reach, w.thickness);
            if !w.pierce {
                hits.truncate(1);
            }
            for (id, dist) in hits {
                let ahead = (from + dir * dist - eye).dot(look);
                let zone = if sim::weapon::together(w, ahead) { 1u8 << side } else { 0 };
                match found.iter_mut().find(|f| f.0 == id) {
                    Some(f) => {
                        f.1 = f.1.min(dist);
                        f.2 |= zone;
                    }
                    None => found.push((id, dist, zone)),
                }
            }
        }
        let (id, far, zone) = *found.iter().min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))?;
        return Some(Aim { id, far, strong: zone == 3, reached: far <= w.range });
    }
    if w.pellets > 1 {
        // Anyone the cloud touches.
        let wide = (w.spread * 0.5).to_radians();
        return sim
            .enemies
            .iter()
            .filter(|e| e.alive())
            .filter_map(|e| {
                let d = &sim.data.enemies[&e.kind];
                let to = e.middle(d) - eye;
                let far = to.length().max(0.1);
                // Tall and thin, so up and down counts for less.
                let (yaw, pitch) = (angle_diff(sim::angles_to(to).0, sim.player.yaw), sim::angles_to(to).1 - sim.player.pitch);
                let hit = yaw.abs() < wide + (d.width * 0.5 / far).atan() && pitch.abs() < wide + (d.height * 0.5 / far).atan();
                let seen = hit && sim.solid.ray(eye, to / far, far).1.is_none();
                let far = (far - d.width * 0.5).max(0.0);
                seen.then(|| Aim { id: e.id, far, strong: far <= w.fade_from.unwrap_or(w.range), reached: far < w.range })
            })
            .min_by(|a, b| a.far.total_cmp(&b.far));
    }
    let reach = sim.solid.ray(eye, look, w.range * 1.7).0;
    let all = sim::weapon::targets_on_line(&sim.enemies, &sim.data, eye, look, reach, w.thickness);
    // A weapon that goes through people counts the furthest one it reaches.
    let (id, far) = *all.iter().rev().find(|t| t.1 <= w.range).or(all.first())?;
    let reached = far <= w.range;
    // The head, for a weapon that cares.
    let head = sim::revolver::along(sim, &sim.data, w, id, eye, look, far, 0).1;
    Some(Aim { id, far, strong: reached && (head || sim::weapon::strength(w, far).1), reached })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bell_row_ends_with_a_miss() {
        assert_eq!(bell_change(0, 1, true), None);
        assert_eq!(bell_change(1, 2, true), None);
        assert_eq!(bell_change(3, 0, true), Some(Bell::Lost));
        assert_eq!(bell_change(2, 0, true), Some(Bell::Forget));
        assert_eq!(bell_change(3, 0, false), Some(Bell::Forget));
        assert_eq!(bell_change(3, 1, true), None);
        assert_eq!(bell_change(3, 3, true), None);
    }
}

/// The Loose Screw is on the weapon in your hand.
fn loose_screw(sim: &Sim) -> bool {
    sim.run.as_ref().is_some_and(|r| r.weapon == sim.arms.weapon && r.part("loose_screw"))
}
