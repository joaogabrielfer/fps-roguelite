//! The rules of the game. Knows nothing about windows, sound or graphics.
//!
//! Everything advances in fixed steps (see [`HZ`]), and the same inputs always
//! give the same result, so a list of inputs is a replay, a bug report and a test.

pub mod boss;
pub mod candle;
pub mod collide;
pub mod data;
pub mod enemy;
pub mod gifts;
pub mod glide;
pub mod heavy;
pub mod intro;
pub mod items;
pub mod layer;
pub mod map;
pub mod nav;
pub mod night;
pub mod player;
pub mod rails;
pub mod replay;
pub mod revolver;
pub mod run;
pub mod small;
pub mod stilt;
pub mod weapon;
pub mod world;

pub use data::Data;
pub use glam::Vec3;
pub use player::Input;
pub use world::{Command, Event, Sim};

/// Steps per second.
pub const HZ: u32 = 120;
pub const DT: f32 = 1.0 / HZ as f32;

/// Unit vector for a view direction. Yaw 0 looks towards -z, positive yaw turns left.
pub fn look_dir(yaw: f32, pitch: f32) -> Vec3 {
    let (sy, cy) = libm::sincosf(yaw);
    let (sp, cp) = libm::sincosf(pitch);
    Vec3::new(-sy * cp, sp, -cy * cp)
}

/// The yaw and pitch that look along `d`.
pub fn angles_to(d: Vec3) -> (f32, f32) {
    let flat = (d.x * d.x + d.z * d.z).sqrt();
    (libm::atan2f(-d.x, -d.z), libm::atan2f(d.y, flat))
}

/// Difference between two angles, between -pi and pi.
pub fn angle_diff(to: f32, from: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let mut d = (to - from) % TAU;
    if d > PI {
        d -= TAU
    }
    if d < -PI {
        d += TAU
    }
    d
}

/// Small random numbers with a visible state, so saving the game saves the luck too.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Rng(pub u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn next_u32(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 32) as u32
    }
    /// From 0 up to, but not including, 1.
    pub fn unit(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 / (1u32 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
}
