//! Draws the game and gives it feel. Reads the rules, never changes them.

use crate::feel::{Feel, Settings};
use crate::gfx::{Air, Camera, Finish, Gfx, Loose, Mat4, Mesh, Paint, Rgb, hex, shade};
use crate::models::{self, Held, Look, NECK, PERSON_HEIGHT, Person, SHOULDER};
use crate::sound::Sounds;
use glam::{EulerRot, Quat};
use sim::enemy::Enemy;
use sim::player::flat;
use sim::replay::Ghost;
use sim::world::Timed;
use sim::{DT, Event, Rng, Sim, Vec3, angle_diff, look_dir};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::f32::consts::{FRAC_PI_2, PI};
use toml::{Table, Value};

pub struct Picture {
    pub lines: i32,
    pub step: f32,
    pub wobble: f32,
    pub air: Air,
    sky_top: Rgb,
    sky_low: Rgb,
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
        let on = |v: &Value, k: &str| v.get(k).and_then(Value::as_bool).unwrap_or(false);
        Ok(Picture {
            lines: num("lines")? as i32,
            step: num("step")?,
            wobble: num("wobble")?,
            air: Air { fog: col("fog")?, far: num("fog_far")?.max(1.0), grain: num("grain")?, candle: num("candle")? },
            sky_top: col("sky_top")?,
            sky_low: col("sky_low")?,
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
                    let paint =
                        if on(v, "grid") { Paint::Grid } else if on(v, "cobble") { Paint::Cobble } else { Paint::Plain };
                    (k.clone(), Look { color, paint })
                })
                .collect(),
        })
    }
}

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
}

struct Stain {
    at: Mat4,
    mesh: usize,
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

/// A timed press, for the overlay.
pub struct Press {
    pub what: Timed,
    pub ms: f32,
    pub good: bool,
    pub age: f32,
}

pub struct View {
    pub pic: Picture,
    level: Mesh,
    props: Mesh,
    sky: Mesh,
    people: Vec<Person>,
    held: Held,
    splats: Vec<Mesh>,
    blob: Mesh,
    before: HashMap<u32, (Vec3, f32)>,
    last_pos: Vec3,
    rng: Rng,
    time: f32,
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
    cracks: Vec<Crack>,
    dust_due: f32,
    pub markers: Vec<Marker>,
    pub presses: VecDeque<Press>,
    pub edge: f32,
    /// Seconds the game should hold still.
    pub freeze: f32,
    pub rumble: (f32, f32),
}

fn ease(now: f32, to: f32, speed: f32, dt: f32) -> f32 {
    to + (now - to) * (-speed * dt).exp()
}

impl View {
    pub fn new(sim: &Sim) -> Result<View, String> {
        let pic = Picture::load(&sim.data.raw)?;
        Ok(View {
            level: models::level(&sim.solid, &pic.looks),
            props: models::props(&sim.map_def().prop, &sim.solid),
            sky: models::sky(pic.sky_top, pic.sky_low),
            pic,
            people: (0..4).map(Person::new).collect(),
            held: Held::new(),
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
            cracks: vec![],
            dust_due: 0.0,
            markers: vec![],
            presses: VecDeque::new(),
            edge: 0.0,
            freeze: 0.0,
            rumble: (0.0, 0.0),
        })
    }

    /// The map or the look changed on disk.
    pub fn rebuild(&mut self, sim: &Sim) -> Result<(), String> {
        self.pic = Picture::load(&sim.data.raw)?;
        self.level = models::level(&sim.solid, &self.pic.looks);
        self.props = models::props(&sim.map_def().prop, &sim.solid);
        self.sky = models::sky(self.pic.sky_top, self.pic.sky_low);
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
        let whip = sim.data.weapons.get(&sim.arms.weapon).is_some_and(|w| w.model == "whip");
        let mut lines = 0;
        for e in &sim.events {
            match e {
                Event::Jump { perfect, .. } => snd.play("jump", 0.7, if *perfect { 1.3 } else { 1.0 }),
                Event::Slam => snd.play("jump", 0.5, 0.6),
                Event::Land { fall, slam, .. } => {
                    let k = (fall / 30.0).min(1.3);
                    if *fall > 3.0 {
                        snd.play(if *slam { "slam" } else { "land" }, 0.35 + k * 0.6, 1.15 - k * 0.25);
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
                        snd.play("perfect", 0.55 * feel.get("perfect_sign", "sound"), if *what == Timed::Jump { 1.12 } else { 1.0 });
                        self.edge = feel.get("perfect_sign", "edge");
                        self.fov_extra += feel.get("perfect_sign", "kick");
                        self.rumble = (1.0, 0.1);
                    } else {
                        snd.play("late", 0.4, 1.0);
                    }
                }
                Event::Bounce { .. } => {
                    snd.play("bounce", 0.8, 1.0);
                    self.rumble = (0.5, 0.1);
                }
                Event::FloorHop => snd.play("bounce", 0.4, 1.5),
                Event::Line { to, wall, second, .. } => {
                    lines += 1;
                    if whip {
                        let side = if self.rng.unit() < 0.5 { -1.0 } else { 1.0 };
                        self.cracks.push(Crack { to: *to, age: 0.0, whip: true, side });
                        if lines == 1 {
                            snd.play("whip", if *second { 0.5 } else { 0.8 }, if *second { 0.8 } else { 1.0 });
                        }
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
                Event::Attack { second: true } if !whip => snd.play("jump", 0.7, 0.7),
                Event::Caught { .. } => snd.play("hit", 0.6, 1.5),
                Event::Threw { .. } => snd.play("whip", 0.4, 0.6),
                Event::Hit { damage, sweet, at, .. } => {
                    snd.play(if *sweet { "sweet" } else { "hit" }, 0.8, 1.0);
                    self.markers.push(Marker { age: 0.0, kill: false, sweet: *sweet, damage: *damage });
                    let ms = feel.get("hit_stop", if *sweet { "sweet" } else { "hit" });
                    self.freeze = self.freeze.max(ms / 1000.0);
                    self.shake = self.shake.max(if *sweet { 0.55 } else { 0.2 });
                    self.gore(*at, Vec3::ZERO, 0.25, feel);
                }
                Event::Kill { at, push, .. } => {
                    snd.play("kill", 0.9, self.rng.range(0.9, 1.1));
                    if let Some(m) = self.markers.last_mut() {
                        m.kill = true;
                    }
                    self.freeze = self.freeze.max(feel.get("hit_stop", "kill") / 1000.0);
                    self.shake = self.shake.max(0.8);
                    self.gore(*at, *push, 1.0, feel);
                }
                Event::Reloading => snd.play("reload", 0.6, 1.0),
                Event::Gate { .. } => snd.play("gate", 0.7, 1.0),
                Event::Lap { best, .. } => snd.play("perfect", 0.8, if *best { 1.5 } else { 0.8 }),
                _ => {}
            }
        }
        self.markers.truncate(40);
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
                self.bits.push(Bit { at, vel: v, size: 0.1, color: hex("#7d1020"), left: 3.0, spin: 0.0, wet: true, dust: false });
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
            self.stride += dt * (speed / m.run.speed).min(1.3);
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
            let k = (0.4 + s * 6.0 * self.rng.range(0.7, 1.5)) * size;
            let lift = 0.012 + self.rng.unit() * 0.012;
            let yaw = self.rng.range(0.0, 6.28);
            let mesh = self.rng.next_u32() as usize % self.splats.len();
            self.stains.push_back(Stain { at: models::lay(at + n * lift, n, yaw, k), mesh });
        }
        while self.stains.len() > 350 {
            self.stains.pop_front();
        }
        for c in &mut self.cracks {
            c.age += dt;
        }
        self.cracks.retain(|c| c.age < 0.4);
        for k in &mut self.markers {
            k.age += dt;
        }
        self.markers.retain(|k| k.age < 0.7);
        for k in &mut self.presses {
            k.age += dt;
        }
    }

    pub fn clean(&mut self) {
        self.stains.clear();
        self.bits.clear();
    }

    /// Sideways degrees to the vertical ones raylib wants.
    fn tall(fov: f32, aspect: f32) -> f32 {
        (2.0 * ((fov.clamp(40.0, 150.0).to_radians() * 0.5).tan() / aspect).atan()).to_degrees()
    }

    /// Draws the whole world into the small picture. `k` is how far we are between two ticks.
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
    ) {
        g.resize(if set.lines >= 0 { set.lines } else { self.pic.lines }, window);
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

        let fov = if set.fov > 0.0 { set.fov } else { self.pic.fov };
        let cam = Camera { at: eye, to: eye + fwd, up, fov: Self::tall(fov + self.fov_extra, aspect) };
        let half = |f: f32| (f.to_radians() * 0.5).tan();
        self.lens = half(Self::tall(self.pic.weapon_fov, aspect)) / half(cam.fov);
        let flicker = 1.0 + (self.time * 11.0).sin() * 0.04 + (self.time * 17.3).sin() * 0.05;
        let air = Air { candle: self.pic.air.candle * flicker, ..self.pic.air };
        g.begin(eye, &air, self.pic.wobble);
        g.camera(&cam, 0.05, 400.0, |g| {
            g.behind(|| g.draw(&self.sky, Mat4::from_translation(eye)));
            g.draw(&self.level, Mat4::IDENTITY);
            g.draw(&self.props, Mat4::IDENTITY);
            for s in &self.stains {
                g.draw(&self.splats[s.mesh], s.at);
            }
            let mut loose = Loose::default();
            g.on_body(true);
            for e in &sim.enemies {
                self.enemy(g, sim, feel, e, k, &mut loose);
            }
            if let Some(q) = ghost.filter(|_| set.ghost && sim.lap.running).and_then(|h| h.at(sim.lap.ticks as f32 + k)) {
                self.ghost(g, q, eye);
            }
            g.on_body(false);
            for b in &self.bits {
                loose.cube(b.at, b.size, b.spin, b.color);
            }
            g.loose(&loose);
        });
        self.weapon(g, sim, feel, eye, fwd, up, aspect);
        g.end();
    }

    pub fn finish(&self, sim: &Sim, feel: &Feel) -> Finish {
        let from = feel.get("speed_lines", "from");
        let fast = ((sim.player.vel.length() - from) / 14.0).clamp(0.0, 1.0);
        Finish {
            step: self.pic.step,
            lines: fast * feel.get("speed_lines", "amount"),
            edge: [1.0, 0.78, 0.3, self.edge],
            time: self.time,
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
        g.draw(&who.heads[0], m * Mat4::from_translation(NECK));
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
        let who = &self.people[e.id as usize * 7 % self.people.len()];
        let head = &who.heads[e.id as usize % 3];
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
            Vec3::new(s, s * squash, s),
            Quat::from_euler(EulerRot::YXZ, yaw + lean.y, lean.x, lean.z),
            at + Vec3::Y * lift * s,
        );
        let flash = if e.since_hurt < 0.09 { feel.get("hurt_look", "flash") } else { 0.0 };
        if flash > 0.0 {
            g.flash(flash);
        }
        g.draw(&who.body, base);
        let nod = Quat::from_euler(EulerRot::YXZ, (t * 1.3).sin() * 0.12, 0.0, (t * 2.3).sin() * 0.07);
        g.draw(head, base * Mat4::from_rotation_translation(nod, NECK));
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
        let (far, hit) = sim.solid.ray(at + Vec3::Y * 0.3, Vec3::NEG_Y, 14.0);
        if let Some(h) = hit {
            let size = d.width * 1.5 * (1.0 - far / 16.0);
            g.draw(&self.blob, models::lay(at + Vec3::Y * (0.3 - far) + h.n * 0.03, h.n, 0.0, size));
        }
    }

    /// Your hand and weapon. Drawn very small right in front of the eye, so walls never cut through it.
    #[allow(clippy::too_many_arguments)]
    fn weapon(&self, g: &mut Gfx, sim: &Sim, feel: &Feel, eye: Vec3, fwd: Vec3, up: Vec3, aspect: f32) {
        const TINY: f32 = 0.08;
        let a = &sim.arms;
        let Some(def) = sim.data.weapons.get(&a.weapon) else { return };
        let whip = def.model == "whip";
        let right = fwd.cross(up);
        let frame = Mat4::from_cols(right.extend(0.0), up.extend(0.0), (-fwd).extend(0.0), eye.extend(1.0));

        let bob = |key: &str| feel.get("weapon_bob", key) * self.moving;
        let step = self.stride * feel.get("weapon_bob", "rate");
        let sl = self.weapon_slide;
        let mut at = if whip { Vec3::new(0.30, -0.27, -0.66) } else { Vec3::new(0.24, -0.27, -0.56) };
        at.x += bob("side") * step.sin() + self.sway.0 * 0.5;
        at.y += bob("up") * (step * 2.0).sin() - self.sway.1 * 0.4 + feel.get("weapon_slide", "lift") * sl;
        at.z += feel.get("weapon_slide", "back") * sl;
        at.y -= (sim.player.vel.y / 40.0).clamp(-0.5, 0.5) * 0.06 + self.dip * 0.3;
        let mut turn = Vec3::new(self.sway.1 * 0.8, self.sway.0 * 0.9, 0.0); // pitch, yaw, roll
        turn.z = (feel.get("weapon_slide", "roll") * sl).to_radians();
        let mut hand = Mat4::IDENTITY;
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
            if a.since_second < 0.3 {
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
        // Everything here is tiny and near the flame, so the light is set by hand.
        g.candle(eye, 0.16);
        g.camera(&cam, 0.004, 40.0, |g| {
            g.on_body(true);
            g.draw(if whip { &self.held.whip } else { &self.held.shotgun }, to_world);
            if !whip {
                g.draw(&self.held.pump, to_world * hand);
            }
            g.on_body(false);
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
