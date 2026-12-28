//! The camera leaves your eyes for some attacks: it goes behind you, and comes back in an arc with the mask closing
//! around your eyes. The rules never read any of this.

use super::*;
use crate::gfx::triangle;
use sim::data::Shape;
use sim::{Input, Vec3};

/// Seconds out, and seconds coming back.
const OUT: f32 = 0.14;
const BACK: f32 = 0.26;
/// Degrees wider while it is out.
const WIDE: f32 = 8.0;
/// Seconds of the way back that the inside of the mask covers.
const MASK: f32 = 0.13;
/// The draw does `light * 1.8` with a lens, so this keeps the candle as bright as in your eyes.
const LIGHT: f32 = 1.0 / 1.8;
/// How long the held attacks are shown with `--outside`, before the way back.
const HELD: f32 = 1.0;
/// How close the camera may get while you are still drawn.
const NEAR: f32 = 0.9;
/// How far the floor has to be for the umbrella: to go out, and to stay out.
const HIGH: f32 = 1.9;
const LANDS: f32 = 0.9;
/// Seconds something may lift you before the umbrella ends.
const GLIDE: f32 = 0.25;
/// Room needed to go out at all.
const ROOM: f32 = 1.1;
/// Kept clear of walls, floors and ceilings.
const MARGIN: f32 = 0.3;

/// What is seen from outside: the big attacks, Handstand, falling under the Paper Umbrella, and holding the button
/// to look at yourself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Name {
    WreckingBall,
    SpinningTop,
    Stomp,
    BothFeet,
    Handstand,
    Umbrella,
    Watch,
}

impl Name {
    const ALL: [Name; 7] = [Name::WreckingBall, Name::SpinningTop, Name::Stomp, Name::BothFeet, Name::Handstand, Name::Umbrella, Name::Watch];

    fn word(self) -> &'static str {
        match self {
            Name::WreckingBall => "wrecking_ball",
            Name::SpinningTop => "spinning_top",
            Name::Stomp => "stomp",
            Name::BothFeet => "both_feet",
            Name::Handstand => "handstand",
            Name::Umbrella => "umbrella",
            Name::Watch => "watch",
        }
    }
    fn parse(s: &str) -> Option<Name> {
        Name::ALL.into_iter().find(|n| n.word() == s)
    }
    fn allowed(self, mode: f32) -> bool {
        self == Name::Watch || mode >= 1.5 || mode >= 0.5 && matches!(self, Name::WreckingBall | Name::SpinningTop | Name::Umbrella)
    }
    fn duration(self) -> f32 {
        match self {
            Name::Stomp => 0.62,
            Name::BothFeet => 0.60,
            Name::Handstand => 0.50,
            Name::WreckingBall | Name::SpinningTop | Name::Umbrella | Name::Watch => HELD,
        }
    }
}

/// Where the camera sits when out.
#[derive(Clone, Copy, Default)]
struct Params {
    back: f32,
    up: f32,
    side: f32,
    /// Degrees a second around you.
    turn: f32,
}

#[derive(Clone, Copy)]
enum From {
    Back { b: f32, start: f32, params: Params },
    Out { t: f32, params: Params },
    Hold(Params),
}

#[derive(Clone, Copy, Default)]
enum State {
    #[default]
    Off,
    Out(f32),
    Hold,
    Back {
        t: f32,
        start: f32,
        params: Params,
    },
    Turn {
        t: f32,
        from: From,
    },
}

impl Default for From {
    fn default() -> From {
        From::Hold(Params::default())
    }
}

/// What the body is doing, for `you` in hand.rs.
#[derive(Clone, Copy)]
pub(super) struct Pose {
    pub name: Name,
    pub mix: f32,
    pub age: f32,
    pub spin: f32,
}

pub(super) struct Outside {
    params: [Params; 7],
    mode: f32,
    /// The button to see yourself is held.
    watching: bool,
    /// For pictures: a state at a fixed time after an attack starts.
    force: Option<(Name, f32)>,
    name: Option<Name>,
    state: State,
    drift: f32,
    cover: f32,
    spin_grace: f32,
    /// Falling under the umbrella: seconds it still counts after you let go or something lifts you.
    glide: f32,
    last_second: f32,
    both_air: bool,
    hush: Option<Name>,
    last_health: Option<f32>,
    last_map: String,
    last_room: Option<u32>,
    pose_name: Option<Name>,
    pose_mix: f32,
    pose_age: f32,
    pose_spin: f32,
}

impl Outside {
    fn new(params: [Params; 7]) -> Outside {
        Outside {
            params,
            mode: 0.0,
            watching: false,
            force: None,
            name: None,
            state: State::Off,
            drift: 0.0,
            cover: 0.0,
            spin_grace: 0.0,
            glide: 0.0,
            last_second: 9.0,
            both_air: false,
            hush: None,
            last_health: None,
            last_map: String::new(),
            last_room: None,
            pose_name: None,
            pose_mix: 0.0,
            pose_age: 0.0,
            pose_spin: 0.0,
        }
    }

    pub(super) fn load(raw: &Table) -> Result<Outside, String> {
        let t = raw.get("outside").and_then(Value::as_table).ok_or("data/outside.toml is missing")?;
        let mut params = [Params::default(); 7];
        let mut seen = [false; 7];
        for (name, v) in t {
            let n = Name::parse(name).ok_or_else(|| format!("data/outside.toml: there is no attack called \"{name}\""))?;
            let table = v.as_table().ok_or_else(|| format!("outside: {name} has to be a table"))?;
            let mut p = Params::default();
            for (k, val) in table {
                let num = val.as_float().or_else(|| val.as_integer().map(|i| i as f64)).ok_or_else(|| format!("outside: {name}.{k} has to be a number"))? as f32;
                match k.as_str() {
                    "back" => p.back = num,
                    "up" => p.up = num,
                    "side" => p.side = num,
                    "turn" => p.turn = num,
                    _ => return Err(format!("data/outside.toml: {name} has no word \"{k}\"")),
                }
            }
            params[n as usize] = p;
            seen[n as usize] = true;
        }
        for n in Name::ALL {
            if !seen[n as usize] {
                return Err(format!("data/outside.toml has no [{}]", n.word()));
            }
        }
        Ok(Outside::new(params))
    }

    /// For `--outside NAME:SECONDS`.
    pub(super) fn force(&mut self, name: &str, at: f32) -> Result<(), String> {
        let n = Name::parse(name).ok_or_else(|| format!("--outside has no attack \"{name}\", only wrecking_ball, spinning_top, stomp, both_feet, handstand, umbrella and watch"))?;
        self.force = Some((n, at.max(0.0)));
        Ok(())
    }

    /// The button to see yourself is held, or let go.
    pub(super) fn watch(&mut self, on: bool) {
        self.watching = on;
    }

    pub(super) fn cover(&self) -> f32 {
        self.cover
    }

    /// You're in the picture.
    pub(super) fn seen(&self) -> bool {
        !matches!(self.state, State::Off)
    }

    pub(super) fn pose(&self) -> Option<Pose> {
        self.pose_name.map(|name| Pose { name, mix: self.pose_mix, age: self.pose_age, spin: self.pose_spin })
    }

    /// Ends at once and does not start again until the attack that was going stops.
    pub(super) fn hurt(&mut self, sim: &Sim) {
        let spin = spins(sim);
        let active = self.active_name(sim, spin).or(self.name.filter(|n| *n != Name::Watch));
        self.hush = active;
        self.clear_pose();
        if self.watching {
            // Still looking at yourself: an attack camera goes back to the held view instead of your eyes.
            self.cover = 0.0;
            if self.name == Some(Name::Watch) && matches!(self.state, State::Hold) {
                return;
            }
            if self.name.is_some() {
                let from = match self.state {
                    State::Out(t) => From::Out { t, params: self.old_params() },
                    State::Back { t: b, start, params } => From::Back { b, start, params },
                    State::Hold | State::Turn { .. } | State::Off => From::Hold(self.old_params()),
                };
                self.start_turn(Name::Watch, from);
                return;
            }
        }
        self.name = None;
        self.state = State::Off;
        self.drift = 0.0;
        self.cover = 0.0;
    }

    pub(super) fn reset(&mut self) {
        self.name = None;
        self.state = State::Off;
        self.drift = 0.0;
        self.cover = 0.0;
        self.hush = None;
        self.clear_pose();
    }

    fn clear_pose(&mut self) {
        self.pose_name = None;
        self.pose_mix = 0.0;
        self.pose_age = 0.0;
        self.pose_spin = 0.0;
    }

    /// After a jump in time: starts from whatever the sim is doing now.
    pub(super) fn seek(&mut self, sim: &Sim, feel: &Feel) {
        self.reset();
        self.mode = feel.get("outside", "mode");
        self.remember(sim);
        let spin = spins(sim);
        self.spin_grace = if spin { 0.25 } else { 0.0 };
        self.glide = if glides(sim, false) { GLIDE } else { 0.0 };
        self.last_second = sim.arms.since_second;
        self.both_air = !sim.player.on_ground || sim.player.since_ground < self.last_second;
        if let Some((n, t)) = self.force {
            if self.mode >= 0.5 && n.allowed(self.mode) {
                self.force_state(n, t);
                self.cover = self.cover_of_state();
                self.set_pose(if t < n.duration() { Some(n) } else { None }, sim, Some(t), 0.0);
            }
            return;
        }
        if self.mode < 0.5 {
            return;
        }
        let active = self.active_name(sim, spin).filter(|n| n.allowed(self.mode));
        let (name, state, drift) = if let Some(n) = active {
            let (s, d) = self.synced(n, sim);
            (Some(n), s, d)
        } else if let Some((n, s, d)) = self.infer(sim).filter(|(n, ..)| n.allowed(self.mode)) {
            (Some(n), s, d)
        } else {
            (None, State::Off, 0.0)
        };
        self.name = name;
        self.state = state;
        self.drift = drift;
        self.cover = self.cover_of_state();
        if let Some(n) = name {
            self.set_pose(Some(n), sim, None, 0.0);
            self.pose_mix = 1.0;
        }
    }

    fn remember(&mut self, sim: &Sim) {
        self.last_health = sim.run.as_ref().map(|r| r.health);
        self.last_map = sim.map.clone();
        self.last_room = sim.run.as_ref().map(|r| r.room);
    }

    /// Call once per drawn frame with real time.
    pub(super) fn animate(&mut self, sim: &Sim, feel: &Feel, dt: f32) {
        let dt = dt.max(0.0);
        self.mode = feel.get("outside", "mode");
        let health = sim.run.as_ref().map(|r| r.health);
        let room = sim.run.as_ref().map(|r| r.room);
        if self.last_map.is_empty() {
            self.remember(sim);
        }
        let moved = self.last_map != sim.map || self.last_room != room;
        let hurt = self.last_health.is_some_and(|h| health.is_some_and(|n| n < h - 0.001));
        let waiting = sim.run.as_ref().is_some_and(|r| !r.cards.is_empty() || matches!(r.phase, Phase::Over(_)));
        (self.last_health, self.last_map, self.last_room) = (health, sim.map.clone(), room);
        if moved {
            self.reset();
        } else if hurt || waiting {
            self.hurt(sim);
            return;
        }
        if self.mode < 0.5 && !self.watching {
            if !matches!(self.state, State::Off) || self.name.is_some() {
                self.reset();
            }
            self.update_pose(None, sim, None, dt);
            return;
        }
        let spin = spins(sim);
        self.spin_grace = if spin { 0.25 } else { (self.spin_grace - dt).max(0.0) };
        self.glide = if glides(sim, self.glide > 0.0) { GLIDE } else if sim.player.on_ground || sim.player.held & Input::JUMP == 0 { 0.0 } else { (self.glide - dt).max(0.0) };
        let sec = sim.arms.since_second;
        if sec < self.last_second - 1e-5 {
            self.both_air = !sim.player.on_ground || sim.player.since_ground < sec;
        }
        self.last_second = sec;

        if let Some((n, t)) = self.force {
            if n.allowed(self.mode) {
                self.force_state(n, t);
                self.cover = self.cover_of_state();
                let active = (t < n.duration()).then_some(n);
                self.update_pose(active, sim, Some(t), dt);
            } else {
                self.reset();
                self.cover = 0.0;
                self.update_pose(None, sim, None, dt);
            }
            return;
        }

        let want = if self.mode >= 0.5 { self.active_name(sim, spin).filter(|n| n.allowed(self.mode)) } else { None };
        let want = want.or_else(|| self.watching.then_some(Name::Watch));
        let want = self.step(want, sim, dt);
        let active = if let State::Turn { .. } = self.state { self.name } else { want };
        self.update_pose(active, sim, None, dt);
    }

    /// One step with what should be out now, after remembering what a hurt attack may not start again.
    fn step(&mut self, mut want: Option<Name>, sim: &Sim, dt: f32) -> Option<Name> {
        if let Some(h) = self.hush {
            if want == Some(h) {
                want = None;
            } else {
                self.hush = None;
            }
        }
        if self.name.is_some_and(|n| !n.allowed(self.mode)) {
            self.reset();
            want = None;
        }
        self.advance(want, sim, dt);
        want
    }

    fn advance(&mut self, want: Option<Name>, sim: &Sim, dt: f32) {
        match self.state {
            State::Off => {
                if let Some(n) = want {
                    let (state, drift) = self.fresh(n);
                    self.name = Some(n);
                    self.state = state;
                    self.drift = drift;
                }
            }
            State::Out(t) => match want {
                None => self.start_back(sim, ease_out((t / OUT).clamp(0.0, 1.0))),
                Some(n) if Some(n) != self.name => self.start_turn(n, From::Out { t, params: self.old_params() }),
                Some(_) => {
                    let t = t + dt;
                    self.advance_drift(dt);
                    self.state = if t >= OUT { State::Hold } else { State::Out(t) };
                }
            },
            State::Hold => match want {
                None => self.start_back(sim, 1.0),
                Some(n) if Some(n) != self.name => self.start_turn(n, From::Hold(self.old_params())),
                Some(_) => self.advance_drift(dt),
            },
            State::Back { t, start, params } => {
                if let Some(n) = want {
                    self.name = Some(n);
                    self.state = State::Turn { t: 0.0, from: From::Back { b: t, start, params } };
                } else {
                    let t = t + dt;
                    if t >= BACK {
                        self.state = State::Off;
                        self.name = None;
                    } else {
                        self.state = State::Back { t, start, params };
                    }
                }
            }
            State::Turn { t, from } => {
                let t = t + dt;
                self.advance_drift(dt);
                if t >= OUT {
                    self.state = if want.is_some() {
                        State::Hold
                    } else {
                        let params = self.old_params();
                        self.name = None;
                        State::Back { t: 0.0, start: 1.0, params }
                    };
                } else {
                    self.state = State::Turn { t, from };
                }
            }
        }
        if self.name.is_none() && matches!(self.state, State::Off) {
            self.drift = 0.0;
        }
        self.cover = self.cover_of_state();
    }

    fn old_params(&self) -> Params {
        self.name.map_or(Params::default(), |n| self.params[n as usize])
    }

    fn active_name(&self, sim: &Sim, spin: bool) -> Option<Name> {
        let second = sim.weapon().and_then(|w| w.second.as_ref());
        // The claw shuts around them first, and you see that with your own eyes.
        if sim.arms.holding.is_some() && second.is_some_and(|s| s.orbit > 0.0) && sim.arms.held_for >= super::catch::SEEN {
            return Some(Name::WreckingBall);
        }
        if spin || self.spin_grace > 0.0 {
            return Some(Name::SpinningTop);
        }
        let sec = sim.arms.since_second;
        if second.is_some_and(|s| s.shape == Shape::Ring) && sec < Name::Stomp.duration() {
            return Some(Name::Stomp);
        }
        if sim.second_name().as_deref() == Some("both_feet") && sec < Name::BothFeet.duration() && self.both_air {
            return Some(Name::BothFeet);
        }
        if sim.player.since_hands < Name::Handstand.duration() {
            return Some(Name::Handstand);
        }
        (self.glide > 0.0).then_some(Name::Umbrella)
    }

    fn fresh(&self, n: Name) -> (State, f32) {
        let _ = n;
        (State::Out(0.0), 0.0)
    }

    fn synced(&self, n: Name, sim: &Sim) -> (State, f32) {
        let p = self.params[n as usize];
        let age = match n {
            Name::Stomp | Name::BothFeet => sim.arms.since_second,
            Name::Handstand => sim.player.since_hands,
            Name::WreckingBall => sim.arms.held_for,
            Name::SpinningTop | Name::Umbrella | Name::Watch => 0.0,
        };
        let age = age.clamp(0.0, n.duration().max(OUT));
        let state = if age >= OUT { State::Hold } else { State::Out(age) };
        (state, p.turn.to_radians() * age)
    }

    fn infer(&self, sim: &Sim) -> Option<(Name, State, f32)> {
        let second = sim.weapon().and_then(|w| w.second.as_ref());
        let sec = sim.arms.since_second;
        if second.is_some_and(|s| s.shape == Shape::Ring) && sec < Name::Stomp.duration() + BACK {
            let p = self.params[Name::Stomp as usize];
            let d = Name::Stomp.duration();
            if sec < d {
                let state = if sec < OUT { State::Out(sec) } else { State::Hold };
                return Some((Name::Stomp, state, p.turn.to_radians() * sec.min(d)));
            }
            return Some((Name::Stomp, State::Back { t: sec - d, start: 1.0, params: p }, p.turn.to_radians() * d));
        }
        if sim.second_name().as_deref() == Some("both_feet") && sec < Name::BothFeet.duration() + BACK {
            let air = !sim.player.on_ground || sim.player.since_ground < sec;
            if air {
                let p = self.params[Name::BothFeet as usize];
                let d = Name::BothFeet.duration();
                if sec < d {
                    let state = if sec < OUT { State::Out(sec) } else { State::Hold };
                    return Some((Name::BothFeet, state, p.turn.to_radians() * sec.min(d)));
                }
                return Some((Name::BothFeet, State::Back { t: sec - d, start: 1.0, params: p }, p.turn.to_radians() * d));
            }
        }
        if sim.player.since_hands < Name::Handstand.duration() + BACK {
            let age = sim.player.since_hands;
            let p = self.params[Name::Handstand as usize];
            let d = Name::Handstand.duration();
            if age < d {
                let state = if age < OUT { State::Out(age) } else { State::Hold };
                return Some((Name::Handstand, state, p.turn.to_radians() * age.min(d)));
            }
            return Some((Name::Handstand, State::Back { t: age - d, start: 1.0, params: p }, p.turn.to_radians() * d));
        }
        if sim.arms.holding.is_some() && second.is_some_and(|s| s.orbit > 0.0) {
            let (state, drift) = self.synced(Name::WreckingBall, sim);
            return Some((Name::WreckingBall, state, drift));
        }
        if spins(sim) {
            return Some((Name::SpinningTop, State::Out(0.0), 0.0));
        }
        if self.glide > 0.0 {
            return Some((Name::Umbrella, State::Out(0.0), 0.0));
        }
        None
    }

    fn start_back(&mut self, _sim: &Sim, start: f32) {
        let params = self.old_params();
        self.name = None;
        self.state = State::Back { t: 0.0, start, params };
    }

    fn start_turn(&mut self, n: Name, from: From) {
        self.name = Some(n);
        self.state = State::Turn { t: 0.0, from };
    }

    fn advance_drift(&mut self, dt: f32) {
        if let Some(n) = self.name {
            self.drift += self.params[n as usize].turn.to_radians() * dt;
        }
    }

    fn force_state(&mut self, n: Name, t: f32) {
        let d = n.duration();
        let p = self.params[n as usize];
        if t < 0.0 || t >= d + BACK {
            self.name = None;
            self.state = State::Off;
            self.drift = 0.0;
            return;
        }
        if t < d {
            self.name = Some(n);
            self.state = if t < OUT { State::Out(t) } else { State::Hold };
            self.drift = p.turn.to_radians() * t;
        } else {
            self.name = None;
            self.state = State::Back { t: t - d, start: 1.0, params: p };
            self.drift = p.turn.to_radians() * d;
        }
    }

    fn cover_of_state(&self) -> f32 {
        match self.state {
            State::Back { t, .. } if t > BACK - MASK => ((t - (BACK - MASK)) / MASK).clamp(0.0, 1.0),
            _ => 0.0,
        }
    }

    fn update_pose(&mut self, active: Option<Name>, sim: &Sim, forced: Option<f32>, dt: f32) {
        if let Some(n) = active {
            self.pose_name = Some(n);
            self.pose_mix = ease(self.pose_mix, 1.0, 18.0, dt);
            self.pose_age = match n {
                Name::Stomp | Name::BothFeet => forced.unwrap_or(sim.arms.since_second),
                Name::Handstand => forced.unwrap_or(sim.player.since_hands),
                Name::WreckingBall => forced.unwrap_or(sim.arms.held_for),
                Name::SpinningTop | Name::Umbrella | Name::Watch => 0.0,
            };
            if n == Name::SpinningTop {
                self.pose_spin = forced.map_or(self.pose_spin + dt * 18.0, |t| t * 18.0);
            }
        } else {
            self.pose_mix = ease(self.pose_mix, 0.0, 10.0, dt);
            self.pose_age += dt;
            if self.pose_mix < 0.002 {
                self.clear_pose();
            }
        }
    }

    fn set_pose(&mut self, active: Option<Name>, sim: &Sim, forced: Option<f32>, dt: f32) {
        if let Some(n) = active {
            self.pose_name = Some(n);
            self.pose_mix = 1.0;
            self.pose_age = match n {
                Name::Stomp | Name::BothFeet => forced.unwrap_or(sim.arms.since_second),
                Name::Handstand => forced.unwrap_or(sim.player.since_hands),
                Name::WreckingBall => forced.unwrap_or(sim.arms.held_for),
                Name::SpinningTop | Name::Umbrella | Name::Watch => 0.0,
            };
            if n == Name::SpinningTop {
                self.pose_spin = forced.map_or(0.0, |t| t * 18.0);
            }
        } else {
            self.update_pose(None, sim, forced, dt);
        }
    }

    pub(super) fn weapon_drop(&self) -> Option<f32> {
        match self.state {
            State::Back { t, .. } if t >= BACK - 0.10 => {
                let k = ((t - (BACK - 0.10)) / 0.10).clamp(0.0, 1.0);
                let k = k * k * (3.0 - 2.0 * k);
                Some((1.0 - k) * 1.8)
            }
            _ => None,
        }
    }

    /// Where the crosshair points along the look.
    fn aim_point(sim: &Sim, eye: Vec3, look: (f32, f32)) -> Vec3 {
        let fwd = look_dir(look.0, look.1);
        let far = sim.solid.ray(eye, fwd, 60.0).0.clamp(6.0, 60.0);
        eye + fwd * far
    }

    fn wanted(look: (f32, f32), p: Params, drift: f32) -> Vec3 {
        let fwd = look_dir(look.0, look.1);
        let right = Vec3::new(look.0.cos(), 0.0, -look.0.sin());
        let off = -fwd * p.back + Vec3::Y * p.up + right * p.side;
        Quat::from_rotation_y(drift) * off
    }

    fn safe_offset(sim: &Sim, eye: Vec3, off: Vec3) -> Vec3 {
        let len = off.length();
        if len < 1e-4 {
            return Vec3::ZERO;
        }
        let dir = off / len;
        let (far, hit) = sim.solid.ray(eye, dir, len);
        let keep = if hit.is_some() { (far - MARGIN).max(0.0) } else { len };
        if keep >= len { off } else { dir * keep }
    }

    fn out_target(&self, sim: &Sim, eye: Vec3, look: (f32, f32), p: Params, drift: f32) -> Option<Vec3> {
        let off = Self::wanted(look, p, drift);
        let len = off.length();
        if len < 1e-4 {
            return None;
        }
        let dir = off / len;
        let (far, hit) = sim.solid.ray(eye, dir, len);
        let room = if hit.is_some() { (far - MARGIN).max(0.0) } else { len };
        if room < ROOM {
            return None;
        }
        Some(dir * len.min(room))
    }

    #[allow(clippy::too_many_arguments)]
    fn back_offset(&self, sim: &Sim, eye: Vec3, look: (f32, f32), b: f32, start: f32, p: Params, drift: f32) -> Option<Vec3> {
        let full = self.out_target(sim, eye, look, p, drift)?;
        let p0 = full * start.clamp(0.0, 1.0);
        let b = b.clamp(0.0, 1.0);
        let s = b * b;
        let om = 1.0 - s;
        let right = Vec3::new(look.0.cos(), 0.0, -look.0.sin());
        let arc = (p0.length() / 1.5).min(1.0);
        let ctrl = p0 * 0.25 + right * (0.85 * arc) + Vec3::Y * (0.25 * arc);
        let off = p0 * (om * om) + ctrl * (2.0 * s * om);
        Some(Self::safe_offset(sim, eye, off))
    }

    fn old_offset(&self, from: From, sim: &Sim, eye: Vec3, look: (f32, f32), drift: f32) -> Option<Vec3> {
        match from {
            From::Back { b, start, params } => self.back_offset(sim, eye, look, b / BACK, start, params, drift),
            From::Out { t, params } => {
                let full = self.out_target(sim, eye, look, params, drift)?;
                Some(full * ease_out((t / OUT).clamp(0.0, 1.0)))
            }
            From::Hold(params) => self.out_target(sim, eye, look, params, drift),
        }
    }

    fn old_away(from: From) -> f32 {
        match from {
            From::Back { b, .. } => 1.0 - (b / BACK).clamp(0.0, 1.0),
            From::Out { t, .. } => ease_out((t / OUT).clamp(0.0, 1.0)),
            From::Hold(_) => 1.0,
        }
    }

    pub(super) fn lens(&self, sim: &Sim, eye: Vec3, look: (f32, f32), base_fov: f32) -> Option<Lens> {
        let watching = self.watching || self.name == Some(Name::Watch);
        if matches!(self.state, State::Off) || self.mode < 0.5 && !watching {
            return None;
        }
        let aim = Self::aim_point(sim, eye, look);
        let (offset, away) = match self.state {
            State::Off => return None,
            State::Out(t) => {
                let n = self.name?;
                if !n.allowed(self.mode) {
                    return None;
                }
                let p = self.params[n as usize];
                let k = ease_out((t / OUT).clamp(0.0, 1.0));
                (self.out_target(sim, eye, look, p, self.drift)? * k, k)
            }
            State::Hold => {
                let n = self.name?;
                if !n.allowed(self.mode) {
                    return None;
                }
                let p = self.params[n as usize];
                (self.out_target(sim, eye, look, p, self.drift)?, 1.0)
            }
            State::Back { t, start, params } => {
                let off = self.back_offset(sim, eye, look, t / BACK, start, params, self.drift)?;
                (off, 1.0 - (t / BACK).clamp(0.0, 1.0))
            }
            State::Turn { t, from } => {
                let n = self.name?;
                if !n.allowed(self.mode) {
                    return None;
                }
                let p = self.params[n as usize];
                let old = self.old_offset(from, sim, eye, look, self.drift)?;
                let new = self.out_target(sim, eye, look, p, self.drift)?;
                let u = (t / OUT).clamp(0.0, 1.0);
                let s = u * u * (3.0 - 2.0 * u);
                let off = Self::safe_offset(sim, eye, old.lerp(new, s));
                (off, Self::old_away(from) * (1.0 - s) + s)
            }
        };
        let at = eye + offset;
        let (yaw, pitch) = sim::angles_to(aim - at);
        let dist = at.distance(eye);
        let cover = self.cover_of_state();
        Some(Lens { at, yaw, pitch, tilt: 0.0, fov: base_fov + WIDE * away, light: LIGHT, fog: 1.0, you: dist >= NEAR && cover <= 0.0 })
    }
}

fn spins(sim: &Sim) -> bool {
    let top = sim.run.as_ref().is_some_and(|r| r.part("spinning_top"));
    sim.weapon().is_some_and(|w| w.model == "whip")
        && top
        && !sim.player.on_ground
        && sim.player.held & Input::ATTACK != 0
        && !sim.player.slamming
        && sim.arms.holding.is_none()
        && sim.arms.meeting <= 0.0
}

/// Whether you fall under the Paper Umbrella with room below. A normal hop isn't enough, or the camera would fly out
/// with every one of them, and it comes back a bit before you land.
fn glides(sim: &Sim, already: bool) -> bool {
    let p = &sim.player;
    if p.on_ground || p.slamming || p.vel.y >= 0.0 || p.held & Input::JUMP == 0 || !sim.run.as_ref().is_some_and(|r| r.item("paper_umbrella")) {
        return false;
    }
    let room = if already { LANDS } else { HIGH };
    sim.solid.ray(p.pos + Vec3::Y * 0.3, Vec3::NEG_Y, room + 0.3).1.is_none()
}

fn ease_out(p: f32) -> f32 {
    let p = p.clamp(0.0, 1.0);
    1.0 - (1.0 - p) * (1.0 - p)
}

/// The inside of the mask, with its two eye holes opening past the screen. Plain 2D shapes, below the HUD.
pub(crate) fn cover(progress: f32, w: f32, h: f32) {
    let m = progress.clamp(0.0, 1.0);
    if m <= 0.0 || w <= 0.0 || h <= 0.0 {
        return;
    }
    let middle = w * 0.5;
    // The holes start small and far, and are wider than the picture when the mask sits on your face.
    let size = h * (0.13 + 1.45 * m.powf(1.7));
    let apart = size * (0.86 - 0.16 * m);
    let cy = h * (0.47 - 0.03 * m);
    let shade = |c: Rgb, k: f32| c.map(|v| (v as f32 * k).clamp(0.0, 255.0) as u8);
    let quad = |a: (f32, f32), b: (f32, f32), c: (f32, f32), d: (f32, f32), col: Rgb| {
        triangle([a, b, c], col, 1.0);
        triangle([a, c, d], col, 1.0);
    };
    for side in [-1.0f32, 1.0] {
        // Nothing of one half goes over the middle, so the holes grow into each other there.
        let put = |x: f32, y: f32| {
            let x = middle + side * (apart + x * size);
            (if side < 0.0 { x.min(middle) } else { x.max(middle) }, cy + y * size)
        };
        for i in 0..EYE.len() {
            let (a, b) = (EYE[i], EYE[(i + 1) % EYE.len()]);
            // Light falls through the holes onto their edges, most on the lower ones.
            let low = (a.1 + b.1) * 0.5;
            let edge = shade([0xD8, 0x96, 0x48], 0.42 + 0.62 * (low + 0.42).clamp(0.0, 0.9) + 0.07 * (i % 3) as f32);
            let near = shade([0x4A, 0x26, 0x24], 0.80 + 0.13 * (i * 7 % 4) as f32);
            let dark = shade([0x20, 0x11, 0x18], 0.80 + 0.12 * (i * 5 % 4) as f32);
            let ring = |k: f32, p: (f32, f32)| put(p.0 * k, p.1 * k + 0.012 * (k - 1.0));
            quad(ring(1.0, a), ring(1.0, b), ring(1.13, b), ring(1.13, a), edge);
            quad(ring(1.13, a), ring(1.13, b), ring(1.62, b), ring(1.62, a), near);
            quad(ring(1.62, a), ring(1.62, b), ring(40.0, b), ring(40.0, a), dark);
        }
    }
    // The back of the nose, between the holes and below them.
    let nose = |x: f32, y: f32| (middle + x * size, cy + y * size);
    let gap = (apart / size - 0.62).max(0.0);
    if gap > 0.0 {
        let wide = gap * 0.75;
        quad(nose(0.0, -0.34), nose(0.0, 0.62), nose(-wide * 1.7, 0.56), nose(-wide * 0.55, -0.22), [0x33, 0x1A, 0x1E]);
        quad(nose(0.0, -0.34), nose(0.0, 0.62), nose(wide * 1.7, 0.56), nose(wide * 0.55, -0.22), [0x44, 0x23, 0x22]);
    }
}

/// One hole of the mask, the right one, in its own size: a cut-out almond that rises to the outside.
const EYE: [(f32, f32); 11] =
    [(-0.62, 0.10), (-0.44, -0.17), (-0.14, -0.34), (0.20, -0.42), (0.54, -0.38), (0.78, -0.22), (0.72, 0.02), (0.50, 0.22), (0.18, 0.34), (-0.16, 0.34), (-0.44, 0.25)];

#[cfg(test)]
mod tests {
    use super::*;
    use sim::collide::{Brush, Plane};
    use sim::{Command, Data};
    use std::sync::Arc;

    fn open() -> (Arc<Data>, Sim, Outside) {
        let data = Arc::new(Data::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap());
        let mut sim = Sim::new(data.clone(), "grey_room", 1).unwrap();
        sim.step(&Input::default(), &[Command::Place("street".into())]);
        let mut out = Outside::load(&data.raw).unwrap();
        out.mode = 2.0;
        (data, sim, out)
    }

    fn check_timeline(fps: f32) {
        let (_data, sim, mut out) = open();
        let look = (sim.player.yaw, 0.0);
        let eye = sim.player.eye(&sim.data.movement);
        let dt = 1.0 / fps;
        let base_fov = 90.0;
        let mut last: Option<(Vec3, f32, f32, f32)> = Some((eye, look.0, look.1, base_fov));
        let mut was_out = false;
        let frames = (1.2 * fps).round() as usize;
        for i in 0..frames {
            let t = i as f32 * dt;
            // Out, back, and another attack that starts while it is flying back.
            let want = if t < 0.30 || (t > 0.42 && t < 0.72) { Some(Name::Stomp) } else { None };
            out.step(want, &sim, dt);
            let lens = out.lens(&sim, eye, look, base_fov);
            let now = lens.as_ref().map_or((eye, look.0, look.1, base_fov), |l| (l.at, l.yaw, l.pitch, l.fov));
            if let Some((oat, oy, op, of)) = last {
                let moved = oat.distance(now.0);
                let turned = (now.1 - oy).abs() + (now.2 - op).abs();
                let wide = (now.3 - of).abs();
                let small = if fps > 100.0 { 0.45 } else { 1.35 };
                assert!(moved <= small, "fps {fps} t {t}: camera jumped {moved}");
                assert!(turned <= 0.18, "fps {fps} t {t}: view jumped {turned}");
                assert!(wide <= 6.0, "fps {fps} t {t}: view widened by {wide}");
            }
            if lens.is_some() {
                was_out = true;
            }
            last = Some(now);
        }
        assert!(was_out);
    }

    #[test]
    fn the_timeline_is_continuous_at_60_and_240_fps() {
        check_timeline(60.0);
        check_timeline(240.0);
    }

    #[test]
    fn the_camera_is_never_behind_a_wall() {
        let (_data, sim, mut out) = open();
        let look = (sim.player.yaw, 0.0);
        let eye = sim.player.eye(&sim.data.movement);
        let dt = 1.0 / 120.0;
        for i in 0..140 {
            let t = i as f32 * dt;
            let want = if t < 0.3 { Some(Name::Stomp) } else { None };
            out.step(want, &sim, dt);
            let Some(lens) = out.lens(&sim, eye, look, 90.0) else { continue };
            let d = lens.at.distance(eye);
            assert!(!lens.you || d >= NEAR - 1e-4, "drawn from {d} m");
            assert!(sim.solid.inside(lens.at, Vec3::ZERO).is_none(), "camera in a wall");
            if d > 1e-4 {
                let (hit, h) = sim.solid.ray(eye, (lens.at - eye) / d, d);
                assert!(h.is_none() || hit >= d - 1e-3, "camera behind a wall at {t}");
            }
        }
    }

    fn wall_behind(eye: Vec3, dist: f32) -> Brush {
        let half = Vec3::new(10.0, 10.0, 0.1);
        let at = eye + Vec3::new(0.0, 0.0, dist + 0.1);
        let plane = |n: Vec3, d: f32| Plane { n, d };
        Brush::new(
            vec![
                plane(Vec3::X, at.x + half.x),
                plane(Vec3::NEG_X, -(at.x - half.x)),
                plane(Vec3::Y, at.y + half.y),
                plane(Vec3::NEG_Y, -(at.y - half.y)),
                plane(Vec3::Z, at.z + half.z),
                plane(Vec3::NEG_Z, -(at.z - half.z)),
            ],
            "stone",
            "wall",
        )
        .unwrap()
    }

    #[test]
    fn a_wall_pulls_the_camera_in_and_no_room_means_no_outside() {
        let (_data, mut sim, mut out) = open();
        let look = (0.0, 0.0);
        sim.player.pos = Vec3::new(0.0, 0.0, 0.0);
        sim.player.yaw = 0.0;
        sim.player.pitch = 0.0;
        let eye = sim.player.eye(&sim.data.movement);
        let dt = 1.0 / 120.0;
        let solid = (*sim.solid).clone();
        // A wall 2.5 m behind leaves room, so it pulls in but stays in front of the wall.
        let mut near = solid.clone();
        near.brushes.push(wall_behind(eye, 2.5));
        sim.solid = Arc::new(near);
        out.params[Name::Stomp as usize] = Params { back: 4.0, up: 0.0, side: 0.0, turn: 0.0 };
        let mut seen = false;
        for _ in 0..60 {
            out.step(Some(Name::Stomp), &sim, dt);
            if let Some(lens) = out.lens(&sim, eye, look, 90.0) {
                seen = true;
                let d = lens.at.distance(eye);
                assert!(d <= 2.5 - MARGIN + 1e-3, "went through the wall: {d}");
                assert!(sim.solid.inside(lens.at, Vec3::ZERO).is_none());
            }
        }
        assert!(seen, "should still go out with 2.5 m");
        // A wall 1.2 m behind leaves less than 1.1 m, so it does not go out at all.
        let mut tight = solid;
        tight.brushes.push(wall_behind(eye, 1.2));
        sim.solid = Arc::new(tight);
        let mut out = Outside::load(&_data.raw).unwrap();
        out.mode = 2.0;
        out.params[Name::Stomp as usize] = Params { back: 4.0, up: 0.0, side: 0.0, turn: 0.0 };
        for _ in 0..60 {
            out.step(Some(Name::Stomp), &sim, dt);
            assert!(out.lens(&sim, eye, look, 90.0).is_none());
        }
    }

    #[test]
    fn the_crosshair_point_stays_in_the_middle() {
        let (_data, sim, mut out) = open();
        let look = (sim.player.yaw, 0.15);
        let eye = sim.player.eye(&sim.data.movement);
        let fwd = look_dir(look.0, look.1);
        let aim = eye + fwd * sim.solid.ray(eye, fwd, 60.0).0.clamp(6.0, 60.0);
        let dt = 1.0 / 120.0;
        let mut checked = 0;
        for i in 0..140 {
            let t = i as f32 * dt;
            let want = if t < 0.3 { Some(Name::Stomp) } else { None };
            out.step(want, &sim, dt);
            let Some(lens) = out.lens(&sim, eye, look, 90.0) else { continue };
            let to = (aim - lens.at).normalize();
            let look = look_dir(lens.yaw, lens.pitch);
            assert!(look.dot(to) > 0.9999, "crosshair moved off centre at {t}");
            checked += 1;
        }
        assert!(checked > 20);
    }

    #[test]
    fn the_umbrella_is_for_real_falls_only() {
        let (_data, mut sim, mut out) = open();
        sim.step(&Input::default(), &[Command::Try { what: sim::gifts::Thing::Item("paper_umbrella".into()), rank: 0 }]);
        let feel = Feel::load(&sim.data.raw, &crate::feel::Settings::default()).unwrap();
        let mut fall = |sim: &mut Sim, high: f32, buttons: u8| {
            sim.player.pos.y += high;
            sim.player.on_ground = false;
            sim.player.vel = Vec3::ZERO;
            // Held since before, so it isn't a jump.
            sim.player.held = buttons;
            let (mut first, mut last, mut floor) = (None, 0.0, 0.0);
            for i in 0..1200 {
                sim.step(&Input { buttons, yaw: sim.player.yaw, ..Default::default() }, &[]);
                out.animate(sim, &feel, sim::DT);
                let t = i as f32 * sim::DT;
                if out.name == Some(Name::Umbrella) {
                    (first, last) = (first.or(Some(t)), t);
                }
                if sim.player.on_ground {
                    floor = t;
                    break;
                }
            }
            for _ in 0..120 {
                sim.step(&Input::default(), &[]);
                out.animate(sim, &feel, sim::DT);
            }
            assert!(out.name.is_none() && matches!(out.state, State::Off));
            (first, last, floor)
        };
        let (first, last, floor) = fall(&mut sim, 8.0, Input::JUMP);
        assert!(first.is_some_and(|t| t < 0.1), "{first:?}");
        // Back in your eyes about when you touch the ground.
        assert!(last < floor && floor - last < 0.45, "{last} {floor}");
        assert_eq!(fall(&mut sim, 1.5, Input::JUMP).0, None, "a hop");
        assert_eq!(fall(&mut sim, 8.0, 0).0, None, "without the button");
    }

    #[test]
    fn holding_the_button_shows_you_and_never_fights_an_attack() {
        let (data, mut sim, mut out) = open();
        let feel = Feel::load(&data.raw, &crate::feel::Settings::default()).unwrap();
        let eye = sim.player.eye(&sim.data.movement);
        let look = (sim.player.yaw, 0.0);
        let dt = 1.0 / 120.0;
        out.watch(true);
        for _ in 0..30 {
            out.animate(&sim, &feel, dt);
        }
        assert_eq!(out.name, Some(Name::Watch));
        let lens = out.lens(&sim, eye, look, 90.0).expect("not outside");
        assert!(lens.you && lens.at.distance(eye) > 1.0 && lens.light > 0.0);
        // The same works with the outside setting off, because you asked for it.
        let mut off = Outside::load(&data.raw).unwrap();
        off.mode = 0.0;
        off.watch(true);
        for _ in 0..30 {
            off.step(Some(Name::Watch), &sim, dt);
        }
        assert!(off.lens(&sim, eye, look, 90.0).is_some());

        // An attack takes the camera smoothly, and lets it come back when it's done.
        let mut last = lens.at;
        let mut jump = 0.0f32;
        for _ in 0..40 {
            sim.player.since_hands = 0.0;
            out.animate(&sim, &feel, dt);
            let now = out.lens(&sim, eye, look, 90.0).expect("camera dropped").at;
            jump = jump.max(now.distance(last));
            last = now;
        }
        assert_eq!(out.name, Some(Name::Handstand));
        assert!(jump < 0.6, "camera jumped {jump} m into the attack");
        sim.player.since_hands = 9.0;
        for _ in 0..50 {
            out.animate(&sim, &feel, dt);
        }
        assert_eq!(out.name, Some(Name::Watch), "it should come back to you");
        // Getting hurt while holding still shows you.
        out.hurt(&sim);
        for _ in 0..20 {
            out.animate(&sim, &feel, dt);
        }
        assert_eq!(out.name, Some(Name::Watch));
        // Let go: back into your own eyes, and the mask covers the way back.
        out.watch(false);
        let mut covered = false;
        for _ in 0..80 {
            out.animate(&sim, &feel, dt);
            covered |= out.cover() > 0.0;
        }
        assert!(out.name.is_none() && matches!(out.state, State::Off) && covered);
        assert!(out.lens(&sim, eye, look, 90.0).is_none());
    }

    #[test]
    fn off_means_never() {
        let (_data, sim, mut out) = open();
        let look = (sim.player.yaw, 0.0);
        let eye = sim.player.eye(&sim.data.movement);
        out.mode = 0.0;
        for i in 0..120 {
            let want = if (i / 30) % 2 == 0 { Some(Name::Stomp) } else { Some(Name::WreckingBall) };
            out.advance(want, &sim, 1.0 / 60.0);
            assert!(out.lens(&sim, eye, look, 90.0).is_none());
            assert_eq!(out.cover(), 0.0);
        }
    }

    #[test]
    fn getting_hurt_ends_it_at_once() {
        let (_data, sim, mut out) = open();
        let look = (sim.player.yaw, 0.0);
        let eye = sim.player.eye(&sim.data.movement);
        for _ in 0..60 {
            out.step(Some(Name::Stomp), &sim, 1.0 / 120.0);
        }
        assert!(out.lens(&sim, eye, look, 90.0).is_some());
        out.hurt(&sim);
        assert!(out.lens(&sim, eye, look, 90.0).is_none());
        for _ in 0..30 {
            out.step(Some(Name::Stomp), &sim, 1.0 / 120.0);
            assert!(out.lens(&sim, eye, look, 90.0).is_none(), "hurt attack came back");
        }
        out.step(None, &sim, 1.0 / 120.0);
        out.step(Some(Name::Stomp), &sim, 1.0 / 120.0);
        assert!(out.lens(&sim, eye, look, 90.0).is_some(), "a new attack should work again");
    }

    #[test]
    fn a_misspelled_name_says_which_file_and_word() {
        let mut raw = Table::new();
        let mut t = Table::new();
        for n in Name::ALL {
            let mut p = Table::new();
            p.insert("back".into(), Value::Float(3.0));
            p.insert("up".into(), Value::Float(1.0));
            p.insert("side".into(), Value::Float(0.0));
            p.insert("turn".into(), Value::Float(0.0));
            let key = if n == Name::Stomp { "stompp".to_string() } else { n.word().to_string() };
            t.insert(key, Value::Table(p));
        }
        raw.insert("outside".into(), Value::Table(t));
        let e = Outside::load(&raw).err().unwrap();
        assert!(e.contains("outside") && e.contains("stompp"), "{e}");
    }
}
