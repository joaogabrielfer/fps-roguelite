//! How you move. Height turns into speed, and speed turns into height.

use crate::collide::Solid;
use crate::data::Movement;
use crate::world::{Event, Timed};
use crate::{DT, look_dir};
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// What the hands are doing during one step. Buttons are "is it down", never "was it pressed".
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Input {
    /// -1 left to 1 right.
    pub x: f32,
    /// -1 back to 1 forward.
    pub z: f32,
    /// Radians. 0 looks towards -z, positive turns left.
    pub yaw: f32,
    pub pitch: f32,
    pub buttons: u8,
}

impl Input {
    pub const JUMP: u8 = 1;
    pub const SLIDE: u8 = 2;
    pub const ATTACK: u8 = 4;
    pub const SECOND: u8 = 8;
    pub const RELOAD: u8 = 16;
    pub const GEAR: u8 = 32;
    pub const GEAR2: u8 = 64;
    pub const BURN: u8 = 128;

    pub fn has(&self, b: u8) -> bool {
        self.buttons & b != 0
    }
    /// Keeps numbers from outside (agents, broken controllers) inside sane limits.
    pub fn clean(mut self) -> Self {
        let f = |v: f32| if v.is_finite() { v } else { 0.0 };
        self.x = f(self.x).clamp(-1.0, 1.0);
        self.z = f(self.z).clamp(-1.0, 1.0);
        self.yaw = f(self.yaw) % std::f32::consts::TAU;
        self.pitch = f(self.pitch).clamp(-1.55, 1.55);
        self
    }
}

const LONG_AGO: f32 = 9.0;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Player {
    /// Between the feet.
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub on_ground: bool,
    pub ground: Vec3,
    pub sliding: bool,
    pub slamming: bool,
    /// The body is in its short shape.
    pub low: bool,
    /// How much taller the body is than usual, with Bone Stilts.
    pub lift: f32,
    /// Sliding is off, with Bone Stilts.
    pub no_slide: bool,
    pub held: u8,
    /// Seconds since each thing happened.
    pub since_jump: f32,
    pub since_slide: f32,
    pub since_slide_up: f32,
    pub since_land: f32,
    pub since_ground: f32,
    /// How hard the last landing was, and how much of it hasn't been used yet.
    pub fall: f32,
    pub fall_left: f32,
    /// How fast your way bends, in radians per second, over the last moments. Others read it to cut you off.
    pub bend: f32,
    /// Nobody can tell where you're going.
    pub blur: bool,
    /// Jumps in the air as often as you like.
    pub strings: bool,
    /// Handstand is on, and seconds since a slam landed on your hands.
    pub hands: bool,
    pub since_hands: f32,
    /// The highest point since leaving the ground.
    pub peak: f32,
    /// What your own jumps still pay when you land, from 1 down to nearly nothing. See `again` in movement.toml.
    pub fresh: f32,
    /// What the last landing pays.
    pub pays: f32,
    /// How high the ground was that you jumped from. None if something else put you in the air.
    from: Option<f32>,
    /// Where you were going a step ago.
    way: Vec3,
    /// The last wall you kicked off, until you land.
    kicked: Option<Vec3>,
    /// How fast you were before you flew into a wall, and how long ago that was.
    hit_wall: (f32, f32),
    /// How much water lies on the ground, from 0 to 1.
    pub wet: f32,
    /// How little the feet hold on what you stand on, from 0 to 1.
    pub slick: f32,
    /// Seconds of the slide you're in.
    slid: f32,
    jump_ready: bool,
    jumped: bool,
    judged_slide: bool,
    judged_jump: bool,
    /// The last landing was a slide or a slam. For a moment after it, a jump goes as high as one out of a slide.
    landed_low: bool,
}

impl Player {
    pub fn new(pos: Vec3, yaw: f32) -> Self {
        Player {
            pos,
            vel: Vec3::ZERO,
            yaw,
            pitch: 0.0,
            on_ground: false,
            ground: Vec3::Y,
            sliding: false,
            slamming: false,
            low: false,
            lift: 0.0,
            no_slide: false,
            held: 0,
            since_jump: LONG_AGO,
            since_slide: LONG_AGO,
            since_slide_up: LONG_AGO,
            since_land: LONG_AGO,
            since_ground: LONG_AGO,
            fall: 0.0,
            fall_left: 0.0,
            bend: 0.0,
            blur: false,
            strings: false,
            hands: false,
            since_hands: LONG_AGO,
            peak: pos.y,
            fresh: 1.0,
            pays: 1.0,
            from: None,
            way: Vec3::ZERO,
            kicked: None,
            hit_wall: (0.0, LONG_AGO),
            slid: 0.0,
            jump_ready: false,
            jumped: true,
            judged_slide: true,
            wet: 0.0,
            slick: 0.0,
            judged_jump: true,
            landed_low: false,
        }
    }

    pub fn half(&self, m: &Movement) -> Vec3 {
        let h = if self.low { m.body.slide_height } else { m.body.height + self.lift };
        Vec3::new(m.body.width, h, m.body.width) * 0.5
    }
    pub fn middle(&self, m: &Movement) -> Vec3 {
        self.pos + Vec3::Y * self.half(m).y
    }
    pub fn eye(&self, m: &Movement) -> Vec3 {
        self.pos + Vec3::Y * if self.low { m.body.slide_eye } else { m.body.eye + self.lift }
    }
    pub fn look(&self) -> Vec3 {
        look_dir(self.yaw, self.pitch)
    }
    /// How far from here you'll be after this long, if you keep doing what you're doing.
    pub fn ahead(&self, time: f32) -> Vec3 {
        if self.blur {
            return Vec3::ZERO;
        }
        let (v, w) = (flat(self.vel), self.bend);
        if w.abs() < 0.05 {
            return v * time;
        }
        let (s, c) = libm::sincosf(w * time);
        let side = Vec3::new(v.z, 0.0, -v.x);
        (v * s + side * (1.0 - c)) / w
    }
    /// The fastest you could fall from your highest point to this height.
    pub fn earned(&self, height: f32, m: &Movement) -> f32 {
        (2.0 * m.air.gravity * m.slam.gravity * (self.peak - height).max(0.0)).sqrt()
    }
    /// How hard a slam from here would count on ground this high, with what the same hop again takes away.
    pub fn would_land(&self, height: f32, m: &Movement) -> f32 {
        let worth = (((self.peak - height).max(0.0) - m.landing.low) / (m.landing.full - m.landing.low).max(0.01)).clamp(0.0, 1.0);
        let own = self.from.is_some_and(|f| height > f - m.landing.drop);
        (self.earned(height, m) * worth).min(m.landing.max_fall) * if own { self.fresh } else { 1.0 }
    }
    /// Speed over the ground, ignoring height.
    pub fn speed(&self) -> f32 {
        flat(self.vel).length()
    }

    /// Adds speed forwards. Every gain shrinks as you get closer to the soft cap.
    pub fn gain(&mut self, amount: f32, m: &Movement) -> f32 {
        let v = self.speed();
        let dir = if v > 0.5 { flat(self.vel) / v } else { look_dir(self.yaw, 0.0) };
        let add = amount * (1.0 - v / m.run.soft_cap).max(0.0);
        self.vel += dir * add;
        add
    }

    /// Pushed by your own weapon. What would make you faster fades towards `cap`.
    pub fn push(&mut self, by: Vec3, cap: f32) {
        let was = flat(self.vel);
        let now = was + flat(by);
        let (a, b) = (was.length(), now.length());
        let to = if b > a && cap > 0.0 { a + (b - a) * (1.0 - a / cap).max(0.0) } else { b };
        let now = scale_to(now, to);
        self.vel = Vec3::new(now.x, self.vel.y + by.y, now.z);
    }

    /// Thrown back up by something you landed on.
    /// A jump pressed just before or as you land, for Coffin Springs. It uses up the press.
    pub(crate) fn spring_press(&mut self, window: f32) -> bool {
        let timed = self.since_jump <= window;
        if timed {
            self.jump_ready = false;
        }
        timed
    }
    /// Off the ground again from a spring: it keeps your speed and adds a little.
    pub(crate) fn spring(&mut self, up: f32, add: f32, m: &Movement) {
        self.gain(add, m);
        self.vel.y = up;
        (self.on_ground, self.sliding, self.slamming) = (false, false, false);
        self.jumped = true;
        self.jump_ready = false;
        self.since_ground = LONG_AGO;
        self.peak = self.pos.y;
        self.from = None;
        self.fresh = 1.0;
        self.kicked = None;
    }

    /// Thrown back up by something you landed on.
    pub fn bounce(&mut self, m: &Movement) {
        self.vel.y = m.slam.bounce_min.max(-self.vel.y * m.slam.bounce_keep);
        self.gain(m.slam.bounce_gain, m);
        self.slamming = false;
        self.sliding = false;
        self.on_ground = false;
        self.jumped = true;
        self.since_ground = LONG_AGO;
        self.peak = self.pos.y;
        self.from = None;
        self.fresh = 1.0;
        self.kicked = None;
    }

    pub fn step(&mut self, input: &Input, m: &Movement, solid: &Solid, events: &mut Vec<Event>) {
        let pressed = input.buttons & !self.held;
        let released = self.held & !input.buttons;
        self.held = input.buttons;
        self.yaw = input.yaw;
        self.pitch = input.pitch;
        for t in [
            &mut self.since_jump,
            &mut self.since_slide,
            &mut self.since_slide_up,
            &mut self.since_land,
            &mut self.since_ground,
            &mut self.since_hands,
            &mut self.hit_wall.1,
        ] {
            *t = (*t + DT).min(LONG_AGO);
        }
        if pressed & Input::JUMP != 0 {
            self.since_jump = 0.0;
            self.jump_ready = true;
        }
        if pressed & Input::SLIDE != 0 {
            self.since_slide = 0.0;
        }
        if released & Input::SLIDE != 0 {
            self.since_slide_up = 0.0;
        }
        let slide_held = input.has(Input::SLIDE) || self.since_slide_up < m.slide.hold_grace;
        let slide_hit = pressed & Input::SLIDE != 0;

        let wish = {
            let (s, c) = libm::sincosf(self.yaw);
            let w = Vec3::new(c, 0.0, -s) * input.x + Vec3::new(-s, 0.0, -c) * input.z;
            if w.length() > 1.0 { w.normalize() } else { w }
        };

        self.peak = if self.on_ground { self.pos.y } else { self.peak.max(self.pos.y) };
        if self.on_ground {
            self.since_ground = 0.0;
            self.judge_late(pressed, m, events);
            self.ground_step(wish, slide_hit, slide_held, m);
            let buffer = if self.hands && self.since_hands <= m.handstand.window { m.handstand.window.max(m.jump.buffer) } else { m.jump.buffer };
            if self.jump_ready && self.since_jump <= buffer {
                self.jump(m, events);
            }
        } else if self.jump_ready && !self.jumped && pressed & Input::JUMP != 0 && self.since_ground <= m.jump.coyote {
            // Just ran off an edge: still counts as standing on it.
            self.since_land = LONG_AGO;
            self.jump(m, events);
        } else if self.strings && pressed & Input::JUMP != 0 && !self.kick(wish, m, solid, events) {
            // Nothing holds you down any more.
            self.since_land = LONG_AGO;
            self.vel.y = self.vel.y.max(m.jump.speed);
            (self.slamming, self.jump_ready) = (false, false);
            self.peak = self.pos.y;
            events.push(Event::Jump { from_slide: false, perfect: false });
        } else {
            if pressed & Input::JUMP != 0 && !self.strings {
                self.kick(wish, m, solid, events);
            }
            self.air_step(wish, slide_hit, m, events);
        }

        self.set_height(m, solid);
        let before = flat(self.vel);
        let was = std::mem::replace(&mut self.way, before);
        self.travel(slide_held, m, solid, events);
        let turned = if before.length() > 4.0 && was.length() > 4.0 { crate::angle_diff(crate::angles_to(before).0, crate::angles_to(was).0) / DT } else { 0.0 };
        self.bend += (turned.clamp(-2.0, 2.0) - self.bend) * 5.0 * DT;
    }

    /// The landing already happened. Says how late a press was, and still pays if it was close.
    fn judge_late(&mut self, pressed: u8, m: &Movement, events: &mut Vec<Event>) {
        if self.fall < 3.0 {
            return;
        }
        let ms = self.since_land * 1000.0;
        if pressed & Input::SLIDE != 0 && !self.judged_slide && self.since_land < 0.4 {
            self.judged_slide = true;
            let good = self.since_land <= m.landing.window;
            if good {
                self.gain(self.fall * m.landing.perfect_speed * self.fall_left * self.pays, m);
                self.fall_left = 0.0;
                self.sliding = true;
            }
            events.push(Event::Timing { what: Timed::Slide, ms, good });
        }
        // After a small hop there was nothing to win, so being late isn't worth a message.
        if pressed & Input::JUMP != 0
            && !self.judged_jump
            && self.fall > m.landing.jump_min_fall
            && self.since_land < 0.4
            && self.since_land > m.landing.window
        {
            self.judged_jump = true;
            events.push(Event::Timing { what: Timed::Jump, ms, good: false });
        }
    }

    fn ground_step(&mut self, wish: Vec3, slide_hit: bool, slide_held: bool, m: &Movement) {
        let mut v = flat(self.vel);
        let settled = self.since_land > m.landing.window || self.fall < 3.0;
        if self.no_slide {
            self.sliding = false;
        }
        if slide_hit && !self.sliding && !self.no_slide {
            self.sliding = true;
            let speed = v.length();
            if speed < m.slide.boost_below && settled {
                let dir = if wish.length() > 0.1 {
                    wish.normalize()
                } else if speed > 0.5 {
                    v / speed
                } else {
                    look_dir(self.yaw, 0.0)
                };
                v = dir * (speed + m.slide.boost.min(m.slide.boost_below - speed));
            }
        }
        if !slide_held {
            self.sliding = false;
        }
        self.slid = if self.sliding { self.slid + DT } else { 0.0 };
        if self.since_land >= if self.sliding { m.landing.fresh_slide } else { m.landing.fresh_run } {
            self.fresh = 1.0;
        }

        // Slopes pull you down, a lot more when sliding.
        let n = self.ground;
        let side = Vec3::new(n.x, 0.0, n.z);
        let speed = v.length();
        if self.sliding {
            v += side * n.y * m.air.gravity * m.slope.slide_pull * DT;
        } else if speed > 0.5 {
            v += side * n.y * m.air.gravity * m.slope.run_pull * DT;
        }

        let speed = v.length();
        if self.sliding || self.low {
            let drag = m.slide.drag_min.max((speed - m.slide.free_speed) * m.slide.drag);
            let slower = (speed - drag * (1.0 - self.wet * m.slide.wet) * (1.0 - self.slick) * DT).max(0.0);
            v = scale_to(v, slower);
            v = turn(v, wish, m.slide.turn * DT);
            // Not on a slope, where it would hold you in place instead of letting you slide down.
            if slower < m.slide.crawl && !(self.sliding && side.length() > 0.05) {
                v = approach(v, wish * m.slide.crawl, m.run.accel * 0.5 * DT);
            }
        } else if speed > m.run.speed + 0.01 {
            let drag = if wish.length() > 0.1 { m.run.over_speed_drag } else { m.run.brake } * (1.0 - self.slick);
            v = scale_to(v, (speed - drag * DT).max(m.run.speed));
            if wish.length() > 0.1 && wish.dot(v) < -0.5 * v.length() {
                v = approach(v, wish * m.run.speed, m.run.brake * (1.0 - self.slick) * DT);
            } else {
                v = turn(v, wish, m.run.turn * (1.0 - self.slick * 0.6) * DT);
            }
        } else {
            let rate = if wish.length() > 0.1 { m.run.accel } else { m.run.brake } * (1.0 - self.slick);
            v = approach(v, wish * m.run.speed, rate * DT);
        }
        self.vel = along(v, n);
    }

    fn jump(&mut self, m: &Movement, events: &mut Vec<Event>) {
        let just_landed = self.since_land <= m.landing.window;
        let from_slide = self.sliding || (self.landed_low && just_landed);
        // Straight out of a landing, the extra height of a slide wears off too.
        let k = if just_landed { self.pays } else { 1.0 };
        let mut up = m.jump.speed + if from_slide { (m.jump.from_slide - m.jump.speed) * k } else { 0.0 };
        if self.hands && self.since_hands <= m.handstand.window {
            up = up.max(m.handstand.jump);
        }
        if self.sliding && self.slid >= m.jump.slide_first {
            self.gain(m.jump.slide_gain, m);
        }
        let mut perfect = false;
        if self.since_land <= m.landing.window && self.fall > m.landing.jump_min_fall && self.fall_left > 0.0 {
            up += self.fall * m.landing.jump_height * self.fall_left * self.pays;
            self.fall_left = 0.0;
            self.judged_jump = true;
            perfect = true;
            events.push(Event::Timing {
                what: Timed::Jump,
                ms: (self.since_land - self.since_jump) * 1000.0,
                good: true,
            });
        }
        // Running up a slope throws you higher.
        up += self.vel.y.max(0.0) * m.slope.jump_lift;
        events.push(Event::Jump { from_slide, perfect });
        self.vel.y = up;
        self.from = Some(self.pos.y);
        self.on_ground = false;
        self.sliding = false;
        self.slamming = false;
        self.jump_ready = false;
        self.jumped = true;
        self.since_jump = LONG_AGO;
    }

    /// Off a wall next to you, away from it and up. Flying into it doesn't cost you your speed if you're quick.
    /// Off a wall. True if the press was for that, or for the floor right below you.
    fn kick(&mut self, wish: Vec3, m: &Movement, solid: &Solid, events: &mut Vec<Event>) -> bool {
        let (mid, half) = (self.middle(m), self.half(m));
        // This close to the floor the press is for the landing.
        let soon = (-self.vel.y * m.jump.buffer).max(0.3);
        if solid.trace(mid, Vec3::NEG_Y * soon, half).t < 1.0 {
            return true;
        }
        let near = (0..8)
            .map(|i| {
                let (s, c) = libm::sincosf(i as f32 * std::f32::consts::FRAC_PI_4);
                solid.trace(mid, Vec3::new(s, 0.0, c) * m.wall.reach, half)
            })
            .filter(|h| h.t < 1.0 && !h.stuck && h.n.y.abs() < 0.3 && self.kicked.is_none_or(|k| k.dot(h.n) < 0.7))
            .min_by(|a, b| a.t.total_cmp(&b.t));
        let Some(h) = near else { return false };
        let n = flat(h.n).normalize_or_zero();
        let was = flat(self.vel);
        let before = if self.hit_wall.1 < m.wall.memory { self.hit_wall.0 } else { 0.0 };
        let speed = (was.length().max(before) * m.wall.keep).max(m.wall.out);
        let into = was.dot(n);
        let mut to = was - n * into + n * m.wall.out.max(-into);
        // Where you hold is where you go, as long as that isn't back into the wall.
        if wish.dot(n) > 0.0 {
            to = to.normalize_or(n) + wish;
        }
        self.vel = scale_to(to, speed);
        self.gain(m.wall.gain, m);
        self.vel.y = m.wall.up.max(self.vel.y);
        self.kicked = Some(n);
        self.slamming = false;
        self.jump_ready = false;
        self.since_jump = LONG_AGO;
        // Height you got from the place, so the landing pays.
        self.from = None;
        self.fresh = 1.0;
        self.peak = self.pos.y;
        events.push(Event::WallKick { at: self.pos + Vec3::Y * 0.5 - n * half.x, n });
        true
    }

    fn air_step(&mut self, wish: Vec3, slide_hit: bool, m: &Movement, events: &mut Vec<Event>) {
        if slide_hit && !self.slamming {
            self.slamming = true;
            self.vel.y = self.vel.y.min(-m.slam.speed);
            events.push(Event::Slam);
        }

        let mut v = flat(self.vel);
        let speed = v.length();
        if wish.length() > 0.1 {
            if speed <= m.run.speed {
                v += wish * m.air.accel * DT;
                v = scale_to(v, v.length().min(m.run.speed));
            } else if wish.dot(v) < -0.5 * speed {
                v = scale_to(v, speed - m.air.brake * DT);
            } else {
                // Steering never adds speed.
                v = turn(v, wish, m.air.turn * DT);
            }
        }
        let g = m.air.gravity * if self.slamming { m.slam.gravity } else { 1.0 };
        self.vel = Vec3::new(v.x, self.vel.y - g * DT, v.z);
    }

    /// Thrown along where you look, like the Piston does.
    pub fn launch(&mut self, dir: Vec3, speed: f32, up: f32) {
        let go = flat(dir).normalize_or(look_dir(self.yaw, 0.0));
        self.vel = go * speed + Vec3::Y * up.max(self.vel.y);
        (self.on_ground, self.sliding, self.slamming) = (false, false, false);
        self.jumped = true;
        self.jump_ready = false;
        self.since_ground = LONG_AGO;
        self.peak = self.pos.y;
        self.from = None;
        self.fresh = 1.0;
        self.kicked = None;
    }

    /// Short while sliding or slamming, and tall again as soon as there is room.
    fn set_height(&mut self, m: &Movement, solid: &Solid) {
        let want = self.sliding && !self.no_slide;
        if want == self.low {
            return;
        }
        self.low = want;
        if !want && solid.inside(self.middle(m), self.half(m)).is_some() {
            self.low = true;
        }
    }

    fn travel(&mut self, slide_held: bool, m: &Movement, solid: &Solid, events: &mut Vec<Event>) {
        let half = self.half(m);
        let up = Vec3::Y * half.y;
        let walkable = libm::cosf(m.slope.max_degrees.to_radians());
        let was_on = self.on_ground;
        let start = self.pos + up;

        let before = self.speed();
        let (mut mid, mut vel, floor, wall) = slide_move(solid, start, self.vel, half, DT, walkable, was_on);

        if !was_on && wall && before > flat(vel).length() + 0.5 {
            self.hit_wall = (before, 0.0);
        }

        // A low step in the way: lift, go, and put back down.
        if was_on && wall {
            let lift = solid.trace(start, Vec3::Y * m.body.step, half);
            let high = start + Vec3::Y * m.body.step * lift.t;
            let (over, v2, ..) = slide_move(solid, high, flat(self.vel), half, DT, walkable, true);
            let down = solid.trace(over, Vec3::NEG_Y * (m.body.step * lift.t + 0.02), half);
            let landing = over + Vec3::NEG_Y * (m.body.step * lift.t + 0.02) * down.t;
            if down.t < 1.0
                && down.n.y >= walkable
                && flat(landing - start).length_squared() > flat(mid - start).length_squared() + 1e-7
            {
                mid = landing;
                vel = along(flat(v2), down.n);
                self.ground = down.n;
            }
        }

        // Coming down just below the top of something: onto it, instead of stopping dead against its side.
        let mut floor = floor;
        if !was_on && wall && floor.is_none() && self.vel.y <= 0.0 {
            let lift = solid.trace(start, Vec3::Y * m.body.ledge, half).t * m.body.ledge;
            let (over, ..) = slide_move(solid, start + Vec3::Y * lift, flat(self.vel), half, DT, walkable, true);
            let down = solid.trace(over, Vec3::NEG_Y * lift, half);
            if lift > 0.01 && down.t < 1.0 && down.n.y >= walkable && !down.stuck
                && flat(over - start).length() > flat(self.vel).length() * DT * 0.7
            {
                mid = over + Vec3::NEG_Y * lift * down.t;
                floor = Some((down.n, self.vel));
            }
        }

        if let Some((n, before)) = floor {
            self.vel = vel;
            if !was_on {
                self.land(n, before, mid.y - up.y, slide_held, m, events);
                let on = solid.trace(mid, Vec3::NEG_Y * 0.05, half).brush;
                let spring = solid.brushes.get(on).map_or(0.0, |b| b.bounce);
                if spring > 0.0 && before.y < -2.0 {
                    self.vel.y = (2.0 * m.air.gravity * spring).sqrt();
                    self.on_ground = false;
                    self.sliding = false;
                    self.jumped = true;
                    self.since_ground = LONG_AGO;
                    self.pos = mid - up;
                    self.peak = self.pos.y;
                    self.from = None;
                    self.fresh = 1.0;
                    events.push(Event::Spring);
                    return;
                }
            }
            self.ground = n;
            self.on_ground = true;
            if was_on {
                self.vel = along(flat(self.vel), n);
            }
        } else {
            self.vel = vel;
        }

        // Keep the feet on the ground over bumps, but fly off the top of a slope.
        if self.on_ground {
            let reach = m.body.step + 0.02;
            let down = solid.trace(mid, Vec3::NEG_Y * reach, half);
            let stays = down.t < 1.0 && down.n.y >= walkable && {
                let after = along(flat(self.vel), down.n).y;
                !(self.vel.y > 1.0 && self.vel.y - after > m.slope.launch)
            };
            if stays {
                mid.y -= reach * down.t;
                self.ground = down.n;
                self.slick = solid.brushes.get(down.brush).map_or(0.0, |b| b.slick);
                self.vel = along(flat(self.vel), down.n);
            } else {
                self.on_ground = false;
                self.sliding = false;
                self.jumped = false;
                self.from = None;
                events.push(Event::LeftGround);
            }
        }
        self.pos = mid - up;
    }

    fn land(&mut self, n: Vec3, before: Vec3, height: f32, slide_held: bool, m: &Movement, events: &mut Vec<Event>) {
        let run = flat(before);
        // Only height you really lost counts. Without this, a slam tapped at the end of
        // a tiny hop would pay like a long fall.
        let dropped = (self.peak - height).max(0.0);
        let earned = self.earned(height, m);
        // And hardly any height is worth hardly anything, or hammering jump and slide beats every
        // well timed landing.
        let worth = ((dropped - m.landing.low) / (m.landing.full - m.landing.low).max(0.01)).clamp(0.0, 1.0);
        // Landing against a slope hits harder, landing along it softer.
        self.fall = ((-before.y).min(earned) * worth + along(run, n).y * 0.5).clamp(0.0, m.landing.max_fall);
        self.fall_left = 1.0;
        // Height you made yourself with a jump, or height the place gave you?
        let own = self.from.is_some_and(|f| height > f - m.landing.drop);
        if !own {
            self.fresh = 1.0;
        }
        self.pays = self.fresh;
        if own && (worth > 0.0 || self.slamming) {
            self.fresh = (self.fresh * m.landing.again).max(m.landing.least);
        }
        self.since_land = 0.0;
        self.slid = 0.0;
        self.kicked = None;
        self.on_ground = true;
        self.jumped = false;
        self.judged_slide = false;
        self.judged_jump = false;
        self.vel = run;
        let mut gained = 0.0;
        if !self.no_slide && (slide_held || self.since_slide <= m.landing.window) {
            self.sliding = true;
            if self.since_slide <= m.landing.window {
                gained = self.gain(self.fall * m.landing.perfect_speed * self.pays, m);
                self.fall_left = 0.0;
                self.judged_slide = true;
                if self.fall >= 3.0 {
                    events.push(Event::Timing { what: Timed::Slide, ms: -self.since_slide * 1000.0, good: true });
                }
            } else {
                gained = self.gain(self.fall * m.landing.held_speed * self.pays, m);
                self.fall_left = 0.5;
            }
        }
        if !self.no_slide && self.fall >= 3.0 && !self.judged_slide && self.since_slide < 0.4 && !self.slamming {
            self.judged_slide = true;
            events.push(Event::Timing { what: Timed::Slide, ms: -self.since_slide * 1000.0, good: false });
        }
        if self.fall > m.landing.jump_min_fall && self.since_jump > m.jump.buffer && self.since_jump < 0.4 && !self.jump_ready_from_air()
        {
            self.judged_jump = true;
            events.push(Event::Timing { what: Timed::Jump, ms: -self.since_jump * 1000.0, good: false });
        }
        self.landed_low = self.sliding || self.slamming;
        let hands = self.slamming && self.hands;
        events.push(Event::Land { fall: self.fall, slam: self.slamming, gained });
        if hands {
            self.since_hands = 0.0;
            events.push(Event::Handstand { at: self.pos });
        }
        self.slamming = false;
        self.vel = along(flat(self.vel), n);
    }

    /// True if the last jump press is the one that started this flight.
    fn jump_ready_from_air(&self) -> bool {
        !self.jump_ready
    }
}

pub fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

/// The same sideways speed, with the height needed to follow a surface.
fn along(v: Vec3, n: Vec3) -> Vec3 {
    Vec3::new(v.x, -(n.x * v.x + n.z * v.z) / n.y.max(0.1), v.z)
}

fn scale_to(v: Vec3, len: f32) -> Vec3 {
    let l = v.length();
    if l < 1e-4 { v } else { v * (len.max(0.0) / l) }
}

fn approach(v: Vec3, to: Vec3, by: f32) -> Vec3 {
    let d = to - v;
    let l = d.length();
    if l <= by { to } else { v + d * (by / l) }
}

/// Turns `v` towards `wish` by at most `by` radians, keeping its length.
fn turn(v: Vec3, wish: Vec3, by: f32) -> Vec3 {
    let l = v.length();
    if l < 0.01 || wish.length() < 0.1 {
        return v;
    }
    let (a, b) = (libm::atan2f(v.x, v.z), libm::atan2f(wish.x, wish.z));
    let d = crate::angle_diff(b, a).clamp(-by, by);
    let (s, c) = libm::sincosf(a + d);
    Vec3::new(s * l, 0.0, c * l)
}

/// Moves a box and slides it along whatever it hits.
/// Returns the new middle, the new velocity, the floor it touched (with the velocity just before),
/// and whether something too steep to walk on was in the way.
pub fn slide_move(
    solid: &Solid,
    mut at: Vec3,
    mut vel: Vec3,
    half: Vec3,
    dt: f32,
    walkable: f32,
    on_ground: bool,
) -> (Vec3, Vec3, Option<(Vec3, Vec3)>, bool) {
    let mut left = dt;
    let mut floor = None;
    let mut wall = false;
    let mut planes: Vec<Vec3> = Vec::with_capacity(4);
    for _ in 0..5 {
        if vel.length_squared() < 1e-8 || left <= 0.0 {
            break;
        }
        let h = solid.trace(at, vel * left, half);
        if h.stuck && h.t == 0.0 {
            // Inside something: a changed map, or somebody let go of too close to a wall.
            at = solid.out(at, half);
            break;
        }
        at += vel * left * h.t;
        if h.t >= 1.0 {
            break;
        }
        // A hair away from the surface, or rounding makes the rest of the move hit it again.
        at += h.n * 0.001;
        left *= 1.0 - h.t;
        if h.n.y >= walkable {
            floor.get_or_insert((h.n, vel));
            vel = along(flat(vel), h.n);
            // The ground never slows you down sideways, only walls do.
            planes.retain(|p| p.y < walkable);
        } else {
            wall = true;
            // On the ground a steep slope acts as a wall instead of a ramp.
            let n = if on_ground && h.n.y > 0.0 { flat(h.n).normalize_or(h.n) } else { h.n };
            planes.push(n);
            vel -= n * vel.dot(n).min(0.0);
            // In a corner, only the direction along both walls is left.
            for i in 0..planes.len() {
                if vel.dot(planes[i]) < -1e-4 {
                    let edge = planes[i].cross(n).normalize_or_zero();
                    vel = edge * vel.dot(edge);
                    if planes.iter().any(|p| vel.dot(*p) < -1e-3) {
                        vel = Vec3::ZERO;
                    }
                    break;
                }
            }
        }
    }
    (at, vel, floor, wall)
}
