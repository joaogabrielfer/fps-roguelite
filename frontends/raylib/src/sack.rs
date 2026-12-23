//! Your sack, next to your weapon, while you point at a part that would go into it. The part drops in, over and over.
//! What's in it sticks out, and with a full sack you see which one falls out. Take the part, and it drops in for real.

use crate::cards::{drop_target, printed};
use crate::fine::{Fine, Held};
use crate::gfx::{Rgb, stroke};
use crate::hud::{BLOOD, Hud, PAPER};
use crate::print::Face;
use raylib::ffi;
use sim::Sim;
use sim::gifts::Goes;
use std::collections::BTreeMap;

const LIT: Rgb = [255, 214, 110];
/// Seconds from one drop to the next.
const EVERY: f32 = 1.5;
/// And until it's in.
const DROP: f32 = 0.62;

#[derive(Default)]
pub struct Sack {
    picture: Option<ffi::RenderTexture2D>,
    parts: BTreeMap<String, ffi::RenderTexture2D>,
    /// The part you point at, what falls out for it, and how long you've been pointing.
    now: Option<(String, Option<String>)>,
    t: f32,
    /// Seconds since you took it. It drops in once more, and the sack swallows.
    took: Option<f32>,
    /// It just landed in there.
    pub landed: bool,
    /// How much of all this is there.
    shown: f32,
}

impl Sack {
    pub fn close(&mut self) {
        self.picture.take().map(drop_target);
        std::mem::take(&mut self.parts).into_values().for_each(drop_target);
        *self = Sack::default();
    }

    /// Seconds since this drop began. When you took it there is only one, and it's already on its way.
    fn beat(&self) -> f32 {
        self.took.map_or(self.t % EVERY, |t| t.min(1.4))
    }
    /// It is on its way in, or just went in.
    pub fn swallows(&self) -> bool {
        self.took.is_some()
    }
    /// You took the one you pointed at.
    pub fn take(&mut self, id: &str) {
        if self.now.as_ref().is_some_and(|n| n.0 == id) && self.shown > 0.2 {
            self.took = Some(0.18);
        }
    }

    /// Call it before anything is drawn on the window.
    pub fn update(&mut self, sim: &Sim, fine: &Fine, high: i32, at: Option<(&str, &Goes)>, dt: f32) {
        // Whatever comes off your weapon for it goes in there too, and that's for the smith to show.
        let new = at.filter(|(_, g)| g.waits || g.taken.is_some()).map(|(id, g)| (id.to_string(), g.lost.clone()));
        self.landed = false;
        if new.is_some() {
            self.took = None;
        }
        if let Some(t) = &mut self.took {
            let was = *t;
            *t += dt;
            self.landed = was < DROP && *t >= DROP;
            if *t > 1.05 {
                self.took = None;
            }
        }
        let on = new.is_some() || self.took.is_some();
        if new.is_some() && new != self.now {
            (self.now, self.t) = (new, 0.0);
        }
        self.t += dt;
        self.shown += (on as u8 as f32 - self.shown) * (1.0 - (-dt * 12.0).exp());
        if !on && self.shown < 0.01 {
            (self.shown, self.now) = (0.0, None);
            return;
        }
        let Some(r) = &sim.run else { return };
        let side = high as f32 * 0.30;
        // It gets fatter when something lands in it.
        let hit = (1.0 - (self.beat() - DROP).abs() * 7.0).max(0.0) * if self.took.is_some() { 2.4 } else { 1.0 };
        let held = Held { turn: 0.20 + (self.t * 0.9).sin() * 0.05, lean: 0.42, near: 0.90 + hit * 0.05, ..Default::default() };
        fine.draw(self.picture.get_or_insert_with(|| printed(side, side, || {})), "sack", held);
        for id in r.sack.iter().chain(self.now.iter().map(|n| &n.0)) {
            if !self.parts.contains_key(id) {
                let mut t = printed(side * 0.6, side * 0.6, || {});
                fine.draw(&mut t, id, Held { turn: 0.25, lean: 0.06, near: 0.93, ..Default::default() });
                self.parts.insert(id.clone(), t);
            }
        }
    }

    /// Around this point, this large.
    pub fn draw(&self, hud: &Hud, sim: &Sim, x: f32, y: f32, side: f32) {
        let (Some(p), Some((new, lost)), Some(r)) = (&self.picture, &self.now, &sim.run) else { return };
        let a = self.shown;
        let room = sim.data.run.parts.sack;
        let name = |id: &str| sim.data.parts.get(&r.weapon).and_then(|all| all.get(id)).map_or(id.to_string(), |p| p.name.clone());
        let y = y + side * 0.35 * (1.0 - a);
        let mouth = y - side * 0.36;
        // What's in there already looks out over the edge.
        let n = r.sack.len();
        for (i, id) in r.sack.iter().enumerate() {
            // It's in there by the rules already, but not yet to look at.
            if self.took.is_some_and(|t| t < DROP) && id == new {
                continue;
            }
            let Some(t) = self.parts.get(id) else { continue };
            let out = lost.as_ref() == Some(id);
            // The one that has to go falls over the side.
            let k = if out { (self.beat() - 0.55).clamp(0.0, 0.6) / 0.6 } else { 0.0 };
            let (px, s) = (x + (i as f32 - (n as f32 - 1.0) * 0.5) * side * 0.20, side * 0.42);
            hud.thing(t, px - k * side * 0.55, mouth - side * 0.12 - (k * std::f32::consts::PI).sin() * side * 0.16 + k * k * side * 0.75, s, s, a * (1.0 - (k - 0.75).max(0.0) * 4.0));
        }
        hud.thing(p, x, y, side, side, a);
        // The new one, from above. Once you've taken it, it comes from where it hung, and the cards draw that.
        if let Some(t) = self.parts.get(new).filter(|_| self.took.is_none()) {
            let k = (self.beat() / DROP).min(1.0);
            let s = side * (0.62 - 0.30 * k * k);
            let gone = 1.0 - ((k - 0.82) / 0.18).clamp(0.0, 1.0);
            if k < 1.0 {
                hud.thing(t, x, mouth - side * 0.62 * (1.0 - k * k), s, s, a * gone * (k * 6.0).min(1.0));
            }
        }
        // One stitch for each place in it, bright when it's taken.
        let low = y + side * 0.50;
        for i in 0..room {
            let sx = x + (i as f32 - (room as f32 - 1.0) * 0.5) * hud.px(17.0);
            let c = if i < n { PAPER } else if i == n { LIT } else { [120, 96, 78] };
            stroke(sx - hud.px(5.5), low, sx + hud.px(5.5), low, hud.px(3.4), c, a);
        }
        let mid = |t: &str, y: f32, px: f32, c: Rgb| {
            let w = hud.print.width(t, px, Face::Title);
            hud.print.write(t, x - w * 0.5 + hud.px(1.0), y + hud.px(1.0), px, Face::Title, [24, 14, 18], a);
            hud.print.write(t, x - w * 0.5, y, px, Face::Title, c, a);
        };
        match lost {
            None => {}
            Some(old) => {
                let t = format!("{} falls out", name(old));
                let w = hud.print.width(&t, hud.px(17.0), Face::Title) + hud.px(18.0);
                hud.print.surface("block", x - w * 0.5, low + hud.px(5.0), w, hud.px(23.0), hud.px(5.0), BLOOD, 0.95 * a);
                mid(&t, low + hud.px(7.0), hud.px(17.0), if self.t % 0.7 < 0.35 { PAPER } else { [255, 206, 180] });
            }
        }
    }
}
