//! Draws the game and gives it feel. Reads the rules, never changes them.

use crate::feel::{Feel, Settings};
use crate::files::Files;
use crate::gfx::{Air, Camera, Finish, Gfx, Surface, Loose, Mat4, Mesh, Paint, Rgb, Shape, hex, shade};
use crate::light::{Light, Night, Probe};
use crate::models::{self, Held, Look, NECK, PERSON_HEIGHT, Person, SHOULDER};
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

pub struct Picture {
    fine: i32,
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

struct Stain {
    at: Mat4,
    mesh: usize,
    light: Probe,
}

/// A map, ready to draw.
struct Scene {
    level: Mesh,
    sky: Mesh,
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
    light: Light,
    dots: (usize, Vec<u8>),
}

impl Plan {
    fn new(def: &MapDef, solid: &Solid, looks: &BTreeMap<String, Look>, night: Night, quietly: bool) -> Plan {
        let mut s = Shape::default();
        models::level(&mut s, solid, looks);
        let glow = models::props(&mut s, &def.prop, solid);
        let mut stops = solid.clone();
        stops.brushes.retain(|b| b.visible);
        stops.brushes.extend(glow.stops);
        let light = Light::new(night, stops, glow.lamps);
        let dots = light.bake(&mut s, quietly);
        Plan { shape: s, light, dots }
    }
    fn build(self, air: &Air) -> Scene {
        Scene { level: self.shape.build(), sky: models::sky(air), light: self.light, dots: self.dots }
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
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Focus {
    #[default]
    You,
    Belt,
    /// The mask on this hook.
    Mask(usize),
    Weapon,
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

pub struct View {
    pub pic: Picture,
    /// Every map seen so far, so going through a door never makes you wait.
    scenes: HashMap<String, Scene>,
    ahead: Option<Ahead>,
    now: String,
    /// Light on everyone who moves, by enemy.
    lit: HashMap<u32, (Vec3, Probe)>,
    people: Vec<Person>,
    held: Held,
    splats: Vec<Mesh>,
    blob: Mesh,
    neighbour: Mesh,
    /// The masks that can hang from your belt.
    masks: BTreeMap<String, Mesh>,
    stage: Mesh,
    pose: Pose,
    before: HashMap<u32, (Vec3, f32)>,
    pub last_pos: Vec3,
    rng: Rng,
    pub time: f32,
    // Camera
    eye: f32,
    step_up: f32,
    roll: f32,
    slide_roll: f32,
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
    stains: VecDeque<Stain>,
    layer: u32,
    cracks: Vec<Crack>,
    dust_due: f32,
    pub markers: Vec<Marker>,
    pub numbers: Vec<Number>,
    /// The camera of the last picture: where it was, ahead, up, and how wide a slope it sees.
    lens_at: (Vec3, Vec3, Vec3, f32),
    pub aim: Option<Aim>,
    /// Half the view, top to bottom, as a slope. Turns angles into places on the screen.
    pub half_view: f32,
    pub presses: VecDeque<Press>,
    /// Where you were hurt from, and how long ago.
    pub hurts: Vec<(Vec3, f32)>,
    /// How far you can see now.
    far: f32,
    /// Seconds since you came into this room, or since something in it changed.
    pub arrived: f32,
    pub opened: f32,
    /// Seconds since the Neighbour pulled at the mask.
    pub pulled: f32,
    /// The mask that grew last, and how long ago.
    pub grew: Option<(String, f32)>,
    pub edge: f32,
    /// How close the candle is to going out, 0 to 1, and how far through a heartbeat we are.
    dying: f32,
    beat: f32,
    /// The candle as drawn. It follows the real one, so you see it grow.
    wax: f32,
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

/// The middle of a way out on the side you come from, and half its width.
fn front(sim: &Sim, x: &sim::data::Exit) -> (Vec3, Vec3) {
    let along_z = x.size.z > x.size.x || sim.map_def().spawn.at.z.abs() < x.at.x.abs() && x.size.z == x.size.x;
    let across = if along_z { Vec3::Z * x.size.z } else { Vec3::X * x.size.x } * 0.48;
    let out = if along_z { Vec3::X * x.at.x.signum() * x.size.x * 0.5 } else { Vec3::Z * x.at.z.signum() * x.size.z * 0.5 };
    (x.at - out, across)
}

fn ease(now: f32, to: f32, speed: f32, dt: f32) -> f32 {
    to + (now - to) * (-speed * dt).exp()
}

impl View {
    pub fn new(sim: &Sim, g: &mut Gfx, files: &Files) -> Result<View, String> {
        let pic = Picture::load(&sim.data.raw)?;
        let scene = Scene::new(sim.map_def(), &sim.solid, &pic);
        let mut view = View {
            far: pic.air.far,
            hurts: vec![],
            arrived: 9.0,
            opened: 9.0,
            pulled: 9.0,
            grew: None,
            numbers: vec![],
            lens_at: (Vec3::ZERO, Vec3::NEG_Z, Vec3::Y, 1.0),
            dying: 0.0,
            beat: 0.9,
            wax: 0.85,
            flare: 0.0,
            thump: 0.0,
            spilled: 0,
            tread: false,
            neighbour: models::thing(files, "neighbour")?,
            masks: sim.data.masks.keys().filter_map(|id| Some((id.clone(), models::mask(files, id)?))).collect(),
            stage: models::stage(),
            pose: Pose { turn: 0.0, at: Vec3::Y, far: 9.0 },
            scenes: HashMap::from([(sim.map.clone(), scene)]),
            ahead: None,
            now: sim.map.clone(),
            lit: HashMap::new(),
            pic,
            people: models::people(files)?,
            held: Held::new(files)?,
            splats: (1..7).map(models::splat).collect(),
            blob: models::blob(),
            before: HashMap::new(),
            last_pos: sim.player.pos,
            rng: Rng::new(3),
            time: 0.0,
            eye: sim.data.movement.body.eye,
            step_up: 0.0,
            roll: 0.0,
            slide_roll: 0.0,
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
            stains: VecDeque::new(),
            layer: 0,
            cracks: vec![],
            dust_due: 0.0,
            markers: vec![],
            aim: None,
            half_view: 1.0,
            presses: VecDeque::new(),
            edge: 0.0,
            freeze: 0.0,
            rumble: (0.0, 0.0),
        };
        view.light(g);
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
            self.clean();
            self.lit.clear();
            self.cracks.clear();
            self.last_pos = sim.player.pos;
        }
    }

    /// The map or the look changed on disk.
    pub fn rebuild(&mut self, sim: &Sim, g: &mut Gfx, files: &Files) -> Result<(), String> {
        self.ahead = None;
        (self.people, self.held, self.neighbour) = (models::people(files)?, Held::new(files)?, models::thing(files, "neighbour")?);
        self.pic = Picture::load(&sim.data.raw)?;
        self.scenes.clear();
        self.scenes.insert(sim.map.clone(), Scene::new(sim.map_def(), &sim.solid, &self.pic));
        self.now = sim.map.clone();
        self.look_ahead(sim);
        self.light(g);
        self.lit.clear();
        Ok(())
    }

    /// Call before every tick of the rules.
    pub fn before_tick(&mut self, sim: &Sim) {
        self.last_pos = sim.player.pos;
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
        for e in &sim.events {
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
                        for _ in 0..10 {
                            self.puff(p.pos, 5.0);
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
                Event::Bounce { .. } => {
                    snd.play("bounce", 1.0, 1.0);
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
                Event::Line { to, wall, .. } => {
                    lines += 1;
                    if whip {
                        let side = if self.rng.unit() < 0.5 { -1.0 } else { 1.0 };
                        self.cracks.push(Crack { to: *to, age: 0.0, whip: true, side });
                    } else {
                        self.cracks.push(Crack { to: *to, age: 0.0, whip: false, side: 0.0 });
                        if lines == 1 {
                            snd.play("shot", 1.0, 1.0);
                            self.weapon_kick = feel.get("recoil", "weapon");
                            self.kick += feel.get("recoil", "view");
                            self.shake = self.shake.max(0.7);
                            self.rumble = (0.8, 0.12);
                        }
                    }
                    if let Some(n) = wall {
                        for _ in 0..if whip { 5 } else { 2 } {
                            self.puff(*to + *n * 0.05, 1.6);
                        }
                    }
                }
                // It starts with your click, so the crack in it comes with the hit.
                Event::Attack { second } if whip => snd.play(if *second { "swing" } else { "whip" }, 1.0, 1.0),
                Event::Attack { second: true } if sim.weapon().and_then(|w| w.second.as_ref()).is_some_and(|s| s.fuse > 0.0) => snd.play("rocket", 1.0, 1.0),
                Event::Attack { second: true } => snd.play("swing", 1.2, 0.85),
                Event::Caught { .. } => snd.play("caught", 1.0, 1.0),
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
                    self.gore(*at, Vec3::ZERO, 0.25, feel);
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
                Event::Kill { at, push, enemy, crash } => {
                    if let Some(n) = self.numbers.iter_mut().rev().find(|n| n.enemy == *enemy) {
                        n.kill = true;
                    }
                    if let Some(r) = &sim.run {
                        // Louder the more it was needed.
                        let need = (1.0 - r.wax).clamp(0.0, 1.0);
                        let more = if *crash { 0.3 } else { 0.0 };
                        self.flare = self.flare.max(0.35 + 0.65 * need + more);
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
                    // This one climbs while you go on, and every fifth in a row gets an extra.
                    snd.play_from("pop", 0.75 + 0.25 * loud, 1.0, side * 0.4);
                    if snd.row("pop") >= 5 && snd.row("pop") % 5 == 0 {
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
                    self.gore(*at, *push, 1.0, feel);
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
                }
                Event::Came { at, .. } => {
                    for _ in 0..4 {
                        self.puff(*at + Vec3::Y * 0.4, 2.2);
                    }
                }
                Event::Warn { what, at, .. } => {
                    let (loud, side) = heard(*at);
                    let name = match what {
                        BlowKind::Claw => "claw",
                        BlowKind::Rush => "rush",
                        BlowKind::Spit => "breath",
                    };
                    snd.play_from(name, 0.35 + loud * 0.6, 1.0, side);
                }
                Event::Swing { .. } => snd.play("swing", 0.8, 1.2),
                Event::Spat { at, .. } => {
                    let (loud, side) = heard(*at);
                    snd.play_from("spit", 0.2 + loud * 0.8, 1.0, side);
                }
                Event::Burst { at, wide, yours } => {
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
                    self.hurts.push((*from, 0.0));
                    self.shake = self.shake.max(0.5 + damage / 40.0);
                    self.rumble = (0.9, 0.15);
                }
                Event::Cards => match sim.run.as_ref().map(|r| &r.ask) {
                    Some(sim::gifts::Ask::LevelUp) => snd.play("level", 1.0, 1.0),
                    _ => snd.play("flip", 1.0, 0.9),
                },
                Event::Door { kind } => {
                    snd.play("door", 1.0, 1.0);
                    if *kind == sim::data::DoorKind::Cursed {
                        snd.play("curse", 1.0, 1.0);
                    }
                }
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
                Event::Neighbour { here } => {
                    self.opened = 0.0;
                    snd.play(if *here { "known" } else { "gone" }, 1.0, 1.0);
                }
                Event::Cleared => {
                    self.opened = 0.0;
                    snd.play("cleared", 1.0, 1.0);
                }
                Event::Over { end } => {
                    snd.play(if *end == sim::run::End::Won { "won" } else { "lost" }, 1.0, 1.0);
                }
                Event::Lap { best, .. } => snd.play(if *best { "streak" } else { "landed" }, 1.0, 1.0),
                Event::Wave => snd.play("wave", 1.0, 1.0),
                _ => {}
            }
        }
        self.markers.truncate(40);
        let many = self.numbers.len().saturating_sub(48);
        self.numbers.drain(..many);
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
        let m = &sim.data.movement;
        self.time += dt;
        let speed = p.speed();
        let right = Vec3::new(yaw.cos(), 0.0, -yaw.sin());

        let target = if p.low { m.body.slide_eye } else { m.body.eye };
        let drop = if p.sliding { feel.get("slide_camera", "drop_speed").max(8.0) } else { 14.0 };
        self.eye = ease(self.eye, target, drop, dt);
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
        let slam = if p.slamming { feel.get("slam_camera", "fov") } else { 0.0 };
        self.fov_extra = ease(self.fov_extra, fast * feel.get("speed_view", "degrees") + slam, 7.0, dt);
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
        for h in &mut self.hurts {
            h.1 += dt;
        }
        self.hurts.retain(|h| h.1 < 1.0);
        self.arrived += dt;
        self.opened += dt;
        self.pulled += dt;
        self.grew = self.grew.take().filter(|g| g.1 < 1.0).map(|g| (g.0, g.1 + dt));
        self.burn(sim, feel, dt);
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
        for (id, at) in me.chain(sim.enemies.iter().map(|e| (e.id, e.pos + Vec3::Y * 1.0))) {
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

    /// The sounds that come from moving on, not from something that happened: your steps, and your heart.
    pub fn steps(&mut self, feel: &Feel, snd: &mut Sounds) {
        if self.thump > 0.0 {
            snd.play("heart", self.thump, 1.0);
        }
        if self.tread {
            snd.play("step", feel.get("steps", "volume"), 1.0);
        }
        (self.thump, self.tread) = (0.0, false);
    }

    /// The world jumped to another moment. Forgets what was in the air, and takes back blood that isn't there yet.
    pub fn jump(&mut self, sim: &Sim, feel: &Feel, look: (f32, f32), spilled: u64, time: f32) {
        for _ in 0..self.spilled.saturating_sub(spilled) {
            self.stains.pop_back();
        }
        self.spilled = self.spilled.min(spilled);
        self.bits.clear();
        self.numbers.clear();
        self.markers.clear();
        self.hurts.clear();
        self.cracks.clear();
        (self.freeze, self.flare, self.edge, self.kick, self.shake, self.weapon_kick) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        // Everything that follows slowly gets there at once.
        (self.last_yaw, self.last_pitch) = look;
        for _ in 0..12 {
            self.animate(sim, feel, look.0, look.1, 0.0, 0.12);
        }
        self.bits.clear();
        (self.time, self.thump, self.tread) = (time, 0.0, false);
    }

    pub fn clean(&mut self) {
        self.stains.clear();
        self.bits.clear();
    }

    /// Sideways degrees to the vertical ones raylib wants.
    fn tall(fov: f32, aspect: f32) -> f32 {
        (2.0 * ((fov.clamp(40.0, 150.0).to_radians() * 0.5).tan() / aspect).atan()).to_degrees()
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
        let aspect = g.width as f32 / g.height as f32;
        let (yaw, pitch) = look;
        let p = &sim.player;
        let feet = self.last_pos.lerp(p.pos, k);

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
        let pitch_all = pitch
            + (self.kick + self.nod).to_radians()
            + (self.dip * feel.get("landing_dip", "pitch") * 5.0).to_radians()
            + w(71.0, 113.0);
        let yaw_all = yaw + w(83.0, 59.0);
        let fwd = look_dir(yaw_all, pitch_all.clamp(-1.553, 1.553));
        let roll = (self.roll + self.slide_roll + self.turn_roll + bob("roll") * step.sin()).to_radians() + w(67.0, 97.0);
        let side = Vec3::new(yaw_all.cos(), 0.0, -yaw_all.sin());
        let up = Quat::from_axis_angle(fwd, roll) * side.cross(fwd);
        // Your candle, for whoever looks at you from outside.
        let mine = lens.map_or(eye, |_| feet + Vec3::Y * (self.eye - 0.15) + look_dir(yaw, 0.0) * 0.6);

        let fov = if set.fov > 0.0 { set.fov } else { self.pic.fov } + self.fov_extra;
        let (eye, fwd, up, fov) = lens.map_or((eye, fwd, up, fov), |l| {
            let fwd = look_dir(l.yaw, l.pitch);
            let side = Vec3::new(l.yaw.cos(), 0.0, -l.yaw.sin());
            (l.at, fwd, Quat::from_axis_angle(fwd, l.tilt) * side.cross(fwd), l.fov)
        });
        let cam = Camera { at: eye, to: eye + fwd, up, fov: Self::tall(fov, aspect) };
        let half = |f: f32| (f.to_radians() * 0.5).tan();
        self.half_view = half(cam.fov);
        self.lens_at = (eye, fwd, up, aspect);
        self.lens = half(Self::tall(self.pic.weapon_fov, aspect)) / self.half_view;
        let flicker = 1.0 + (self.time * 11.0).sin() * 0.04 + (self.time * 17.3).sin() * 0.05;
        let lit = self.level(sim) * (1.0 + self.flare * 1.4) * self.breath(feel);
        let far = self.far * lens.map_or(1.0, |l| l.fog);
        let air = Air { candle: self.pic.air.candle * flicker * lit * lens.map_or(1.0, |l| l.light * 1.8), far, ..self.pic.air };
        let scene = &self.scenes[&self.now];
        g.begin(eye, mine, &air);
        g.camera(&cam, 0.1, 400.0, |g| {
            g.behind(|| g.draw(&scene.sky, Mat4::from_translation(eye)));
            g.baked(true);
            g.draw(&scene.level, Mat4::IDENTITY);
            g.baked(false);
            for s in &self.stains {
                g.probe(&s.light);
                g.draw(&self.splats[s.mesh], s.at);
            }
            let mut loose = Loose::default();
            for e in &sim.enemies {
                g.probe(&self.light_of(e.id));
                self.enemy(g, sim, feel, e, k, &mut loose);
            }
            if let Some(q) = ghost.filter(|_| set.ghost && sim.lap.running).and_then(|h| h.at(sim.lap.ticks as f32 + k)) {
                self.ghost(g, q, eye);
            }
            g.probe(&self.light_of(ME));
            if lens.is_some_and(|l| l.you) {
                self.you(g, sim, feel, &sim.player, feet, look, &mut loose, false);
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
            self.exits(sim, &mut loose);
            self.teeth(sim, k, &mut loose);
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
            let rain = feel.get("rain", "amount");
            if rain > 0.0 {
                g.behind(|| g.loose(&self.rain(eye, rain)));
            }
        });
        if lens.is_none() {
            self.weapon(g, sim, feel, eye, fwd, up, aspect);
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
        if wax(sim) <= 0.0 && self.wax < 0.004 {
            self.wax = 0.0;
        }
        self.flare = ease(self.flare, 0.0, 4.5, dt);
        let low = sim.data.run.candle.low;
        let now = sim.run.as_ref().filter(|r| r.phase == Phase::Fight && r.wax > 0.0 && r.wax < low).map_or(0.0, |r| 0.25 + 0.75 * (1.0 - r.wax / low));
        self.dying = ease(self.dying, now, 5.0, dt);
        if self.dying < 0.02 {
            (self.dying, self.beat) = (0.0, 0.9);
            return;
        }
        // From a calm heart to a scared one. Never fast enough to be a strobe.
        let was = self.beat;
        self.beat += dt * (1.0 + 1.3 * self.dying);
        let loud = (0.35 + 0.65 * self.dying) * feel.get("candle_low", "sound");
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
        (0.45 + 0.55 * (self.wax * 1.25).min(1.0)) * (0.30 + 0.70 * near) * (0.35 + 0.65 * (self.wax / low).min(1.0))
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
            lines: fast * feel.get("speed_lines", "amount"),
            edge: {
                let hurt = self.hurts.iter().map(|h| 1.0 - h.1 / 0.6).fold(0.0f32, f32::max);
                let weak = sim.run.as_ref().map_or(0.0, |r| (0.35 - r.health / r.most_health).max(0.0) * 1.6);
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
                    f.edge = [0.02, 0.0, 0.03, dark];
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
        for b in &sim.balls {
            let (hot, pink, dark) = if b.yours { (hex("#ffc040"), hex("#fff0c0"), hex("#d08020")) } else { (hot, pink, dark) };
            let at = b.at + b.vel * (k - 1.0) * DT;
            let r = 0.24 + (self.time * 30.0).sin() * 0.03;
            loose.cube(at, r, self.time * 9.0, hot, Paint::Glow);
            loose.cube(at, r * 0.75, -self.time * 7.0, pink, Paint::Glow);
            for i in 1..5 {
                let back = i as f32 * 0.035;
                let was = at - b.vel * back - Vec3::Y * BALL_PULL * 0.5 * back * back;
                loose.cube(was, r * (1.0 - i as f32 * 0.17), self.time * 5.0 + i as f32, if i < 3 { hot } else { dark }, Paint::Glow);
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

    /// Ways out: tied shut while anyone is alive, and full of light after.
    fn exits(&self, sim: &Sim, loose: &mut Loose) {
        let (Some(r), Some(room)) = (&sim.run, &sim.map_def().room) else { return };
        let open = r.phase == Phase::Clear;
        for x in &room.exit {
            let (front, across) = front(sim, x);
            let p = |side: f32, y: f32| front + across * side + Vec3::Y * y;
            if open {
                let c = hex(if (self.time * 2.0).fract() < 0.5 { "#ffd060" } else { "#ffe08a" });
                for (a, b) in [((-1.0, 0.0), (-1.0, 4.4)), ((1.0, 0.0), (1.0, 4.4)), ((-1.0, 4.4), (1.0, 4.4))] {
                    loose.stick(p(a.0, a.1), p(b.0, b.1), 0.09, 0.09, c, Paint::Glow);
                }
                for i in 0..14 {
                    let t = (self.time * 0.45 + i as f32 * 0.37).fract();
                    let side = ((i * 37 % 14) as f32 / 7.0 - 1.0) * 0.9;
                    loose.cube(p(side, t * 4.3), 0.05 * (1.0 - t) + 0.02, self.time + i as f32, hex("#ffe9a8"), Paint::Glow);
                }
            } else {
                for y in [0.7, 1.5, 2.3] {
                    loose.stick(p(-1.0, y), p(0.0, y - 0.18), 0.03, 0.03, hex("#8a5a3a"), Paint::Plain);
                    loose.stick(p(0.0, y - 0.18), p(1.0, y), 0.03, 0.03, hex("#8a5a3a"), Paint::Plain);
                }
            }
        }
    }

    /// Where the signs hang, and which way out each one is.
    pub fn ways_out(&self, sim: &Sim) -> Vec<(Vec3, usize)> {
        let Some(room) = &sim.map_def().room else { return vec![] };
        room.exit.iter().enumerate().map(|(i, x)| (front(sim, x).0, i)).collect()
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
        let who = &self.people[1];
        g.draw(&who.body, m);
        g.draw(&who.head, m * Mat4::from_translation(NECK));
        g.tint([0; 3], 0.0);
    }

    fn enemy(&self, g: &Gfx, sim: &Sim, feel: &Feel, e: &Enemy, k: f32, loose: &mut Loose) {
        let d = &sim.data.enemies[&e.kind];
        let (from, from_yaw) = self.before.get(&e.id).copied().unwrap_or((e.pos, e.yaw));
        // Position and hitbox move smoothly, only the pose jumps.
        let at = if from.distance(e.pos) > 3.0 { e.pos } else { from.lerp(e.pos, k) };
        let yaw = from_yaw + angle_diff(e.yaw, from_yaw) * k;
        let hanging = d.model == "hanging";
        let dead = !e.alive();
        if dead && e.dead_for > 1.6 && d.respawn > 0.0 {
            return;
        }
        let (colours, kind_of, wide) = models::who(&d.model, e.id);
        let who = &self.people[kind_of * models::COLOURS + colours];
        let t = (self.time * self.pic.poses).floor() / self.pic.poses + e.id as f32 * 0.37;
        let speed = flat(e.vel).length();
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
        if flash > 0.0 {
            g.flash(flash);
        }
        // The whip's strong part is hard to judge by eye, so whoever stands in it glows.
        let glows = self.aim.is_some_and(|a| a.strong && a.id == e.id) && sim.weapon().is_some_and(|w| w.attack.sweet_from.is_some());
        if warn > 0.0 && flash <= 0.0 {
            // Whatever is about to hurt you is red.
            g.tint(hex("#ff3050"), warn);
        } else if glows && flash <= 0.0 && feel.get("crosshair", "reach") > 0.0 {
            g.tint(hex("#ffc040"), 0.26 + 0.08 * (self.time * 9.0).sin());
        }
        g.draw(&who.body, base);
        let nod = Quat::from_euler(EulerRot::YXZ, (t * 1.3).sin() * 0.12, 0.0, (t * 2.3).sin() * 0.07);
        let big = Vec3::splat(if kind == Some(BlowKind::Spit) { puffed } else { 1.0 }) / Vec3::new(wide, 1.0, wide).max(Vec3::ONE);
        g.draw(&who.head, base * Mat4::from_scale_rotation_translation(big, nod, NECK));
        for (mirror, (swing, raise)) in [(-1.0, left), (1.0, right)] {
            let q = Quat::from_euler(EulerRot::ZXY, raise * mirror, swing, 0.0);
            let m = Mat4::from_scale_rotation_translation(
                Vec3::new(mirror, 1.0, 1.0),
                q,
                Vec3::new(SHOULDER.x * mirror, SHOULDER.y, SHOULDER.z),
            );
            g.draw(&who.arm, base * m);
        }
        if flash > 0.0 {
            g.flash(0.0);
        }
        g.tint([0; 3], 0.0);
        let (far, hit) = sim.solid.ray(at + Vec3::Y * 0.3, Vec3::NEG_Y, 14.0);
        if let Some(h) = hit {
            let size = d.width * 1.5 * (1.0 - far / 16.0);
            g.draw(&self.blob, models::lay(at + Vec3::Y * (0.3 - far) + h.n * 0.03, h.n, 0.0, size));
        }
    }

    /// You on your own little stage, for the screen that shows what you carry. `turn` is how far you turned yourself.
    #[allow(clippy::too_many_arguments)]
    pub fn on_stage(&mut self, g: &mut Gfx, sim: &Sim, feel: &Feel, window: (i32, i32), focus: Focus, turn: f32, new: bool, dt: f32) -> Finish {
        self.time += dt;
        let s = 1.95 / PERSON_HEIGHT;
        let hook = |i: usize| HOOKS[i.min(HOOKS.len() - 1)];
        // Turned so that what matters faces you.
        let want = match focus {
            Focus::You => Pose { turn: 0.42, at: Vec3::new(0.0, 1.24, 0.0), far: 5.1 },
            Focus::Belt => Pose { turn: 0.0, at: Vec3::new(0.0, BELT * s, -0.3), far: 2.6 },
            Focus::Mask(i) => Pose { turn: hook(i), at: Vec3::new(0.0, BELT * s + 0.08, -0.3), far: 1.9 },
            Focus::Weapon => Pose { turn: 0.95, at: Vec3::new(-0.42, 1.25, -0.35), far: 3.1 },
        };
        let want = Pose { turn: want.turn + turn, ..want };
        let k = if new || dt <= 0.0 { 1.0 } else { 1.0 - (-dt * 7.0).exp() };
        let p = &mut self.pose;
        *p = Pose { turn: p.turn + (want.turn - p.turn) * k, at: p.at.lerp(want.at, k), far: p.far + (want.far - p.far) * k };
        let pose = *p;

        surfaces(g, feel, &self.pic, window);
        let aspect = g.width as f32 / g.height as f32;
        let fov = 38.0f32;
        let slope = (fov.to_radians() * 0.5).tan();
        // The right side of the screen is for everything else, so you stand in the left part of it.
        let aside = Vec3::NEG_X * slope * aspect * 0.60 * pose.far;
        let eye = pose.at + aside + Vec3::new(0.0, 0.06 * pose.far, -pose.far);
        let cam = Camera { at: eye, to: pose.at + aside, up: Vec3::Y, fov };
        let flicker = 1.0 + (self.time * 11.0).sin() * 0.04 + (self.time * 17.3).sin() * 0.05;
        let lit = self.level(sim) * self.breath(feel);
        let look = (pose.turn, -0.04);
        let mine = Vec3::Y * 1.35 + look_dir(look.0, 0.0) * 0.75 + Vec3::NEG_Z * 0.35;
        let air = Air { candle: self.pic.air.candle * flicker * (0.35 + lit * 0.5), far: 60.0, ..self.pic.air };
        // Standing still, whatever you were doing.
        let mut calm = sim.player.clone();
        (calm.vel, calm.sliding, calm.slamming, calm.on_ground) = (Vec3::ZERO, false, false, true);
        g.begin(eye, mine, &air);
        g.camera(&cam, 0.1, 60.0, |g| {
            let warm = |k: f32| Probe { around: Vec3::new(0.24, 0.17, 0.20) * k, lamps: Vec3::new(0.40, 0.25, 0.12) * k, moon: 0.0 };
            g.probe(&warm(0.75));
            g.draw(&self.stage, Mat4::IDENTITY);
            g.probe(&warm(1.35));
            let mut loose = Loose::default();
            self.you(g, sim, feel, &calm, Vec3::Y * 0.01, look, &mut loose, true);
            g.loose(&loose);
        });
        g.end();
        polish(feel, slope, self.time)
    }

    /// The masks on your belt. They get bigger as they grow.
    fn belt(&self, g: &Gfx, sim: &Sim, body: Mat4, swing: f32) {
        let Some(r) = &sim.run else { return };
        for (i, m) in r.masks.iter().enumerate().take(HOOKS.len()) {
            let Some(mesh) = self.masks.get(&m.id) else { continue };
            let a = HOOKS[i];
            let size = 0.36 + 0.012 * m.level as f32;
            // Where the robe is at that angle, and a little out.
            let out = Vec3::new(a.sin() * 0.46, BELT, -a.cos() * 0.39);
            let turn = Quat::from_euler(EulerRot::YXZ, -a, 0.10 + swing.abs() * 0.12, swing * 0.10 + if i % 2 == 0 { 0.10 } else { -0.08 });
            g.draw(mesh, body * Mat4::from_scale_rotation_translation(Vec3::splat(size), turn, out));
        }
    }

    /// You, seen from outside. `posing` is for the stage, where nothing of the world is drawn.
    #[allow(clippy::too_many_arguments)]
    fn you(&self, g: &Gfx, sim: &Sim, feel: &Feel, p: &sim::player::Player, feet: Vec3, look: (f32, f32), loose: &mut Loose, posing: bool) {
        let Some(def) = sim.weapon() else { return };
        let whip = def.model == "whip";
        let who = self.people.last().unwrap();
        let s = 1.95 / PERSON_HEIGHT;
        let t = (self.time * self.pic.poses).floor() / self.pic.poses;
        // The body follows where you go, the arms where you aim.
        let go = flat(p.vel);
        let turned = if go.length() > 2.0 { angle_diff(sim::angles_to(go).0, look.0) } else { 0.0 };
        // Running backwards isn't running the other way.
        let back = turned.abs() > 1.9;
        let twist = if back { turned - PI * turned.signum() } else { turned };
        let mut lean = Vec3::new(0.0, twist.clamp(-0.9, 0.9) * 0.5, 0.0);
        let (mut lift, mut left) = (0.0, ((t * 1.6).sin() * 0.1 + 0.15, 0.1));
        if p.sliding {
            lean.x = 0.95;
            lift = 0.12;
            left = (-0.4, 1.1);
        } else if p.slamming {
            lean.x = -0.5;
            left = (0.3, 2.5);
        } else if !p.on_ground {
            lean.x = (-go.length() / 60.0).max(-0.35);
            left = (0.2, 1.3 + (t * 9.0).sin() * 0.15);
        } else if go.length() > 1.0 {
            let a = t * 13.0;
            lift = a.sin().abs() * 0.14;
            lean.x = if back { 0.10 } else { -0.20 };
            lean.z = a.sin() * 0.10;
            left = (a.sin() * 0.9, 0.05);
        }
        let base = Mat4::from_scale_rotation_translation(Vec3::splat(s), Quat::from_euler(EulerRot::YXZ, look.0 + lean.y, lean.x, lean.z), feet + Vec3::Y * lift);
        g.draw(&who.body, base);
        self.belt(g, sim, base, lean.z * 6.0 + (t * 1.6).sin() * 0.1);
        // The head looks where you look, however the body leans.
        let neck = base.transform_point3(NECK);
        let head = Quat::from_euler(EulerRot::YXZ, look.0, look.1 * 0.7, 0.0);
        g.draw(&who.head, Mat4::from_scale_rotation_translation(Vec3::splat(s), head, neck));
        let arm = |mirror: f32, (swing, raise): (f32, f32), long: f32| {
            let q = Quat::from_euler(EulerRot::ZXY, raise * mirror, swing, 0.0);
            base * Mat4::from_scale_rotation_translation(Vec3::new(mirror, long, 1.0), q, Vec3::new(SHOULDER.x * mirror, SHOULDER.y, SHOULDER.z))
        };
        g.draw(&who.arm, arm(-1.0, left, 1.0));
        g.draw(&who.arm, arm(1.0, (-0.25, 0.1), 0.55));

        // The same hand and weapon as in your own eyes, held out from the shoulder.
        let a = &sim.arms;
        let mut turn = look.1 * 0.8;
        let mut at = Vec3::new(-0.12, -0.12, -0.78);
        let mut hand = Mat4::IDENTITY;
        if whip {
            let t = a.since_attack.min(a.since_second);
            if t < 0.35 {
                turn += if t < 0.05 { 1.3 } else { -0.9 * (1.0 - (t - 0.05) / 0.30) };
            }
        } else {
            at.z += self.weapon_kick * 0.2;
            turn += self.weapon_kick * 0.5;
            if a.reloading > 0.0 && def.reload > 0.0 {
                let q = 1.0 - a.reloading / def.reload;
                turn -= (q * PI).sin() * 0.5;
                hand = Mat4::from_translation(Vec3::new(0.0, 0.0, (q * PI * 4.0).sin().max(0.0) * 0.1));
            }
        }
        let shoulder = base.transform_point3(SHOULDER);
        let aim = Quat::from_euler(EulerRot::YXZ, look.0, turn, 0.0);
        let to_world = Mat4::from_scale_rotation_translation(Vec3::splat(s * 1.12), aim, shoulder + aim * (at * s));
        self.held(g, feel, whip, to_world, hand, s * 1.12, loose);
        if posing {
            g.draw(&self.blob, models::lay(feet + Vec3::Y * 0.02, Vec3::Y, 0.0, 1.2));
            return;
        }

        let muzzle = to_world.transform_point3(if whip { Vec3::new(0.0, 0.03, -0.25) } else { Vec3::new(0.0, 0.045, -0.75) });
        let held = a.holding.and_then(|id| sim.enemy(id)).map(|e| (e.pos + Vec3::Y * 0.6, 1.0));
        let crack = self.cracks.iter().rev().find(|c| c.whip && c.age < 0.22).map(|c| (c.to, c.age / 0.22));
        if let Some((to, q)) = held.or(crack).filter(|_| whip) {
            let end = muzzle.lerp(to, (q * 3.2).min(1.0));
            let wave = (1.0 - q * 2.0).max(0.0) * 0.5;
            let mut last = muzzle;
            for i in 1..=18 {
                let u = i as f32 / 18.0;
                let n = muzzle.lerp(end, u) + Vec3::Y * ((u * 9.0 - q * 14.0).sin() * wave * u * (1.0 - u) * 3.0);
                let thin = 0.028 * (1.0 - u * 0.7);
                loose.stick(last, n, thin, thin, hex("#6a3c22"), Paint::Plain);
                last = n;
            }
            if q >= 0.3 && held.is_none() {
                loose.cube(end, 0.12 * (1.0 - q), self.time * 9.0, hex("#ffe0a0"), Paint::Glow);
            }
        }
        if !whip {
            for c in self.cracks.iter().filter(|c| !c.whip && c.age < 0.06) {
                let (a, b) = (muzzle.lerp(c.to, (c.age * 8.0).min(0.7)), muzzle.lerp(c.to, (0.3 + c.age * 9.0).min(1.0)));
                loose.stick(a, b, 0.012, 0.004, hex("#ffe0a0"), Paint::Glow);
            }
            if a.since_attack < 0.05 {
                // Two stars through each other, so it looks like fire from every side.
                let (x, y, z) = (aim * Vec3::X, aim * Vec3::Y, aim * Vec3::NEG_Z);
                for i in 0..9 {
                    let ang = i as f32 / 9.0 * TAU + a.since_attack * 40.0;
                    let r = if i % 2 == 0 { 0.42 } else { 0.24 };
                    let out = |a: f32| x * a.cos() + y * a.sin();
                    loose.tri([muzzle, muzzle + out(ang) * r + z * 0.18, muzzle + out(ang + 0.55) * r * 0.35], hex("#ffd070"), Paint::Glow);
                }
                for turned in [x, y] {
                    loose.tri([muzzle + turned * 0.09, muzzle - turned * 0.09, muzzle + z * 0.85], hex("#fff2c8"), Paint::Glow);
                }
            }
        }
        let (far, hit) = sim.solid.ray(feet + Vec3::Y * 0.3, Vec3::NEG_Y, 14.0);
        if let Some(h) = hit {
            g.draw(&self.blob, models::lay(feet + Vec3::Y * (0.3 - far) + h.n * 0.03, h.n, 0.0, 1.2 * (1.0 - far / 16.0)));
        }
    }

    /// The weapon with the candle on it. `size` is how big `to_world` makes things.
    #[allow(clippy::too_many_arguments)]
    fn held(&self, g: &Gfx, feel: &Feel, whip: bool, to_world: Mat4, hand: Mat4, size: f32, loose: &mut Loose) {
        let (full, breath) = (self.wax, self.breath(feel));
        let (foot, wide, fat, high) = self.stand(whip);
        g.draw(if whip { &self.held.whip } else { &self.held.shotgun }, to_world);
        let stand = to_world * Mat4::from_translation(foot);
        g.draw(&self.held.plate, stand * Mat4::from_scale(Vec3::splat(0.34 * wide)));
        g.draw(&self.held.cage, stand * Mat4::from_scale(Vec3::new(0.62 * wide, (0.010 + TALL) * wide, 0.62 * wide)));
        g.draw(&self.held.wax, stand * Mat4::from_scale(Vec3::new(fat, high, fat)));
        if full > 0.0 {
            // Fed, it leaps. Nearly out, it shrinks and grows with the light.
            let wild = (1.0 + self.flare * 0.9) * (1.0 - self.dying * 0.4) * (0.6 + 0.4 * breath.min(3.0));
            let grow = 0.44 * (0.42 + 0.58 * (full * 1.6).min(1.0)) * wild;
            let lean = Quat::from_rotation_z((self.time * 7.0).sin() * 0.12 - self.sway.0 * 1.5);
            g.draw(&self.held.flame, stand * Mat4::from_scale_rotation_translation(Vec3::new(0.30 + grow * 0.3, grow, 0.30 + grow * 0.3) * wide, lean, Vec3::Y * high));
        }
        if self.dying > 0.0 || full <= 0.0 {
            // Smoke from a wick that wants to go out.
            for i in 0..22 {
                let t = (self.time * 0.45 + i as f32 / 22.0).fract();
                let wave = (t * 8.0 - self.time * 3.0).sin() * 0.020 * t;
                let at = stand.transform_point3(Vec3::new(wave, high + 0.035 + t * 0.17, wave * 0.6));
                let r = size * (0.0025 + 0.0045 * t) * (1.0 - t).sqrt() * (0.5 + 0.5 * self.dying.max((full <= 0.0) as u32 as f32));
                loose.cube(at, r, t * 5.0 + i as f32, hex("#b9aebb"), Paint::Glow);
            }
        }
        if !whip {
            g.draw(&self.held.pump, to_world * hand);
        }
    }

    /// Where the candle stands on a weapon, how wide its cage is, and how fat and high the wax is right now.
    fn stand(&self, whip: bool) -> (Vec3, f32, f32, f32) {
        let foot = if whip { Vec3::new(0.0, 0.028, -0.18) } else { Vec3::new(0.0, 0.092, -0.14) };
        let wide = if whip { 0.95 } else { 0.76 };
        // Fed, it swells for a moment.
        (foot, wide, 0.50 * wide * (1.0 + self.flare * 0.22), (0.010 + self.wax * TALL) * wide * (1.0 + self.flare * 0.08))
    }

    /// Your hand and weapon. Drawn very small right in front of the eye, so walls never cut through it.
    #[allow(clippy::too_many_arguments)]
    fn weapon(&self, g: &mut Gfx, sim: &Sim, feel: &Feel, eye: Vec3, fwd: Vec3, up: Vec3, aspect: f32) {
        const TINY: f32 = 0.08;
        let a = &sim.arms;
        let Some(def) = sim.weapon() else { return };
        let whip = def.model == "whip";
        let right = fwd.cross(up);
        let frame = Mat4::from_cols(right.extend(0.0), up.extend(0.0), (-fwd).extend(0.0), eye.extend(1.0));

        let bob = |key: &str| feel.get("weapon_bob", key) * self.moving;
        let step = self.stride * feel.get("weapon_bob", "rate");
        let sl = self.weapon_slide;
        let mut at = if whip { Vec3::new(0.27, -0.235, -0.72) } else { Vec3::new(0.25, -0.275, -0.64) };
        at.x += bob("side") * step.sin() + self.sway.0 * 0.5;
        at.y += bob("up") * (step * 2.0).sin() - self.sway.1 * 0.4 + feel.get("weapon_slide", "lift") * sl;
        at.z += feel.get("weapon_slide", "back") * sl;
        at.y -= (sim.player.vel.y / 40.0).clamp(-0.5, 0.5) * 0.06 + self.dip * 0.3;
        let mut turn = Vec3::new(self.sway.1 * 0.8, self.sway.0 * 0.9, 0.0); // pitch, yaw, roll
        turn.z = (feel.get("weapon_slide", "roll") * sl).to_radians();
        let mut hand = Mat4::IDENTITY;
        let kick_soon = def.second.as_ref().is_some_and(|s| s.flings) && a.since_second < 0.34;
        if whip {
            turn.x += 0.35;
            // Back, then through, then home.
            let t = a.since_attack.min(a.since_second);
            let w = def.attack.windup.max(0.02);
            let swing = if t < w {
                t / w * 0.9
            } else if t < w + 0.09 {
                0.9 - (t - w) / 0.09 * 2.0
            } else {
                -1.1 * (1.0 - ((t - w - 0.09) / 0.22).min(1.0))
            };
            if t < 0.6 {
                turn.x += swing * 0.95;
                at.z += swing.max(0.0) * 0.12 + swing.min(0.0) * 0.2;
                at.y += swing.abs() * 0.05;
            }
            if a.holding.is_some() {
                at += Vec3::new(0.0, 0.03, -0.1);
                turn.x -= 0.4;
            }
        } else {
            let back = self.weapon_kick;
            at.z += back * 0.13;
            at.y += back * 0.025;
            turn.x += back * 0.26;
            if kick_soon {
                // Out of the way of the boot.
                let q = (a.since_second / 0.34 * PI).sin();
                at += Vec3::new(0.09, 0.02, 0.05) * q;
                turn.z -= q * 0.35;
            } else if a.since_second < 0.3 && def.second.as_ref().is_some_and(|s| s.fuse <= 0.0) {
                // The shove.
                let q = (a.since_second / 0.3 * PI).sin();
                at += Vec3::new(-0.12, 0.05, -0.3) * q;
                turn.y += q * 1.0;
            }
            if a.reloading > 0.0 && def.reload > 0.0 {
                let q = 1.0 - a.reloading / def.reload;
                let dip = (q * PI).sin().powf(0.6);
                at.y -= dip * 0.1;
                turn.x -= dip * 0.55;
                turn.z += dip * 0.5;
                hand = Mat4::from_translation(Vec3::new(0.0, 0.0, (q * PI * 4.0).sin().max(0.0) * 0.1));
            } else if a.since_attack > 0.2 && a.since_attack < 0.5 {
                hand = Mat4::from_translation(Vec3::new(0.0, 0.0, ((a.since_attack - 0.2) / 0.3 * PI).sin() * 0.13));
            }
        }
        // The boot comes from below, straight ahead, and goes back.
        let kick = def.second.as_ref().is_some_and(|s| s.flings) && a.since_second < 0.34;
        let leg = kick.then(|| {
            let t = a.since_second;
            let out = if t < 0.05 { t / 0.05 } else if t < 0.13 { 1.0 } else { (1.0 - (t - 0.13) / 0.21).max(0.0) };
            let out = out * out * (3.0 - 2.0 * out);
            let at = Vec3::new(0.02 - 0.06 * out, -0.85 + 0.63 * out, 0.02 - 0.42 * out);
            frame * Mat4::from_scale(Vec3::splat(TINY)) * Mat4::from_rotation_translation(Quat::from_euler(EulerRot::YXZ, 0.10, -0.55 + 0.67 * out, 0.12), at) * Mat4::from_scale(Vec3::splat(1.25))
        });
        let local = Mat4::from_rotation_translation(Quat::from_euler(EulerRot::YXZ, turn.y, turn.x, turn.z), at);
        let to_world = frame * Mat4::from_scale(Vec3::splat(TINY)) * local;

        let mut loose = Loose::default();
        let hold = a.holding.and_then(|id| sim.enemy(id));
        let muzzle = to_world.transform_point3(if whip { Vec3::new(0.0, 0.03, -0.25) } else { Vec3::new(0.0, 0.045, -0.75) });
        if whip {
            let thick = feel.get("whip_trail", "thick").max(0.2);
            let curl = feel.get("whip_trail", "curl");
            let time = feel.get("whip_trail", "time").max(0.05);
            let crack = self.cracks.iter().rev().find(|c| c.whip && c.age < time);
            if let Some(e) = hold {
                let d = &sim.data.enemies[&e.kind];
                self.rope(&mut loose, muzzle, self.near(eye, e.pos + Vec3::Y * d.height * 0.25, fwd, up), up, right, 0.02, 0.0, 1.0, thick, false);
            } else if let Some(c) = crack {
                let q = c.age / time;
                let reach = (q * 3.2).min(1.0);
                let to = self.near(eye, c.to, fwd, up);
                let end = muzzle.lerp(to, reach);
                let bend = (1.0 - q * 2.2).max(0.0) * curl * 0.045;
                self.rope(&mut loose, muzzle, end, up, right, bend, c.side, q, thick, reach >= 1.0 && feel.get("whip_trail", "tip") > 0.0);
            } else {
                // Coiled at your side.
                let mut last = muzzle;
                for i in 1..=16 {
                    let u = i as f32 / 16.0;
                    let ang = u * 9.0 + 0.6;
                    let r = 0.10 * (1.0 - u * 0.25);
                    let q = Vec3::new(-0.02 + ang.sin() * r * 0.35, -0.1 - (1.0 - ang.cos()) * r, -0.2 + ang.sin() * r);
                    let n = to_world.transform_point3(q);
                    loose.stick(last, n, 0.010 * TINY * thick, 0.010 * TINY * thick, hex("#5a3420"), Paint::Plain);
                    last = n;
                }
            }
        } else {
            for c in self.cracks.iter().filter(|c| !c.whip && c.age < 0.06) {
                let to = self.near(eye, c.to, fwd, up);
                let (a, b) = (muzzle.lerp(to, 0.15 + c.age * 8.0), muzzle.lerp(to, 0.45 + c.age * 9.0));
                loose.stick(a, b, 0.0006, 0.0002, hex("#ffe0a0"), Paint::Glow);
            }
            if a.since_attack < 0.05 && self.cracks.iter().any(|c| !c.whip && c.age < 0.06) {
                for i in 0..7 {
                    let ang = i as f32 / 7.0 * PI * 2.0 + self.time * 50.0;
                    let r = 0.13 * TINY * if i % 2 == 0 { 1.4 } else { 0.8 };
                    let s = (right * ang.cos() + up * ang.sin()) * r;
                    let t = (right * (ang + 0.5).cos() + up * (ang + 0.5).sin()) * r * 0.35;
                    loose.tri([muzzle, muzzle + s, muzzle + t], hex("#ffd070"), Paint::Glow);
                }
            }
        }
        let cam = Camera { at: eye, to: eye + fwd, up, fov: Self::tall(self.pic.weapon_fov, aspect) };
        // Everything here is tiny, so the flame's light is the same strength on all of it.
        let full = self.wax;
        let breath = self.breath(feel);
        let (foot, _, _, high) = self.stand(whip);
        let flame = foot + Vec3::new(-0.03, high + 0.03, 0.0);
        g.candle(to_world.transform_point3(flame), 0.75 * (1.0 + self.flare * 0.8) * breath.min(1.7) * if full > 0.0 { 0.2 + 0.8 * self.level(sim) } else { 0.10 });
        g.probe(&self.light_of(ME));
        g.in_front(if whip { 0.5 } else { 0.7 });
        g.camera(&cam, 0.004, 40.0, |g| {
            self.held(g, feel, whip, to_world, hand, TINY, &mut loose);
            if let Some(leg) = leg {
                g.draw(&self.held.boot, leg);
            }
            g.loose(&loose);
        });
    }

    /// A point in the world, moved close to the eye and to where the weapon's narrower view needs it,
    /// so a rope from your hand really ends on what it hit.
    fn near(&self, eye: Vec3, at: Vec3, fwd: Vec3, up: Vec3) -> Vec3 {
        let right = fwd.cross(up);
        let d = at - eye;
        let z = d.dot(fwd).max(0.3);
        let (x, y) = (d.dot(right) / z, d.dot(up) / z);
        let k = self.lens;
        // Further things end further away, but never far enough to look flat.
        let deep = 0.12 + (z / 30.0).min(1.0) * 0.2;
        eye + (fwd + right * x * k + up * y * k) * deep
    }

    #[allow(clippy::too_many_arguments)]
    fn rope(&self, l: &mut Loose, a: Vec3, b: Vec3, up: Vec3, right: Vec3, bend: f32, side: f32, age: f32, thick: f32, tip: bool) {
        let n = 18;
        let mut last = a;
        let c = hex("#5a3420");
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let wave = (t * PI).sin() * bend;
            let p = a.lerp(b, t) + up * wave + right * side * (t * PI * 2.0).sin() * bend * 0.8;
            let r = |t: f32| 0.0011 * thick * (1.0 - t * 0.65);
            l.stick(last, p, r(t - 1.0 / n as f32), r(t), if i % 2 == 0 { c } else { shade(c, 1.35) }, Paint::Plain);
            last = p;
        }
        if tip && age < 0.7 {
            // The crack itself, a small star.
            let r = 0.006 * (1.0 - age);
            for i in 0..4 {
                let ang = i as f32 * PI * 0.5 + 0.4;
                let d = right * ang.cos() + up * ang.sin();
                let e = right * (ang + PI * 0.5).cos() + up * (ang + PI * 0.5).sin();
                l.tri([last + d * r * 1.8, last + e * r * 0.3, last - e * r * 0.3], hex("#fff0c0"), Paint::Glow);
            }
        }
    }

}

/// Where in a heartbeat the second, weaker beat comes.
const DUB: f32 = 0.26;

/// The size of the picture and its patterns, as picked in the picture lab.
pub fn surfaces(g: &mut Gfx, feel: &Feel, pic: &Picture, window: (i32, i32)) {
    g.resize(feel.get("picture_size", "lines") as i32, pic.fine, window);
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
    sim.run.as_ref().map_or(0.85, |r| r.wax)
}

/// The enemy the weapon would hit from here, or the one it would hit from a few steps closer.
fn aim(sim: &Sim) -> Option<Aim> {
    let w = &sim.weapon()?.attack;
    let (eye, look) = (sim.player.eye(&sim.data.movement), sim.player.look());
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
    Some(Aim { id, far, strong: reached && sim::weapon::strength(w, far).1, reached })
}
