//! When a mask grows: a small print of it comes up from below, made of the same things as its card. The mask jumps out
//! of the frame, the new number is stamped over the old one, and the level comes last.

use crate::cards::{Deck, drop_target, printed};
use crate::fine::{Fine, Held};
use crate::gfx::{Rgb, rgba, shade, triangle};
use crate::hud::{BLOOD, GOLD, Hud, INK, PAPER};
use crate::print::{Face, Print, turned};
use raylib::ffi;
use sim::Sim;
use sim::world::Event;
use std::collections::VecDeque;

/// Its size when it's printed. On a screen 540 high it's this many times smaller.
const W: f32 = 900.0;
const H: f32 = 420.0;
const SMALL: f32 = 4.1;
/// How much it leans: this far up for every step to the right.
const LEAN: f32 = 0.055;
/// The middle and the size of the mask, and where the new number goes.
const FACE: [f32; 3] = [206.0, 214.0, 350.0];
const NUMBER: [f32; 2] = [690.0, 206.0];
const MEDAL: [f32; 2] = [82.0, 322.0];

struct New {
    mask: String,
    level: u32,
}
struct Up {
    base: ffi::RenderTexture2D,
    face: ffi::RenderTexture2D,
    number: ffi::RenderTexture2D,
    level: u32,
    levels: u32,
    age: f32,
}
impl Up {
    fn drop(self) {
        [self.base, self.face, self.number].into_iter().for_each(drop_target);
    }
}

/// All that waits to be shown, and the one that is.
#[derive(Default)]
pub struct Panels {
    waiting: VecDeque<New>,
    up: Option<Up>,
}

/// From 0 to 1, a little too far, and back.
fn spring(t: f32) -> f32 {
    if t <= 0.0 { 0.0 } else { 1.0 - (-9.0 * t).exp() * (15.0 * t).cos() }
}
/// Draws leaning, as if the whole print was cut slanted.
fn leaning(q: f32, draw: impl FnOnce()) {
    unsafe {
        ffi::rlPushMatrix();
        // Every step to the right goes up a little.
        let m = [1.0, -LEAN, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, W * 0.5 * LEAN * q, 0.0, 1.0];
        ffi::rlMultMatrixf(m.as_ptr());
        draw();
        ffi::rlPopMatrix();
    }
}

impl Panels {
    /// Call after every step of the rules.
    pub fn note(&mut self, sim: &Sim) {
        for e in &sim.events {
            if let Event::Grew { mask, level } = e {
                self.add(mask, *level);
            }
        }
    }
    pub fn add(&mut self, mask: &str, level: u32) {
        // Two levels at once are one panel.
        self.waiting.retain(|n| n.mask != mask);
        self.waiting.push_back(New { mask: mask.into(), level });
    }
    pub fn clear(&mut self) {
        self.waiting.clear();
        self.up.take().map(Up::drop);
    }
    /// Call before anything is drawn on the window. `still`: there is something else to look at.
    pub fn update(&mut self, sim: &Sim, deck: &Deck, print: &Print, fine: &Fine, high: i32, still: bool, dt: f32) {
        if sim.run.is_none() {
            self.clear();
        }
        if still {
            return;
        }
        let long = self.long();
        if let Some(u) = &mut self.up {
            u.age += dt;
            if u.age > long {
                self.up.take().map(Up::drop);
            }
        }
        if self.up.is_none()
            && let Some(n) = self.waiting.pop_front()
        {
            self.up = make(sim, deck, print, fine, high, &n);
        }
    }
    /// How long one stays, in seconds.
    fn long(&self) -> f32 {
        if self.waiting.is_empty() { 3.0 } else { 1.8 }
    }
    pub fn draw(&self, hud: &Hud) {
        let Some(u) = &self.up else { return };
        let q = hud.px(1.0) / SMALL;
        let t = u.age;
        // Up with a swing, down faster and faster.
        let away = ((t - (self.long() - 0.26)) / 0.26).clamp(0.0, 1.0).powi(2);
        let up = spring(t * 1.15);
        // The stamp hits, and all of it gives way for a moment.
        let hit = t - 0.46;
        let kick = if hit > 0.0 { (-hit * 16.0).exp() } else { 0.0 };
        let (w, h) = (W * q, H * q);
        let (x, y) = ((hud.w - w) * 0.5, hud.h - h - hud.px(2.0) + (1.0 - up + away * 1.25) * h * 1.15 + kick * hud.px(4.0));
        let whole = |t: &ffi::RenderTexture2D, mid: (f32, f32), wide: f32, tall: f32, alpha: f32, dark: bool| unsafe {
            let c = (alpha * 255.0) as u8;
            let c = if dark { rgba([0; 3], alpha) } else { ffi::Color { r: c, g: c, b: c, a: c } };
            ffi::BeginBlendMode(5);
            let from = ffi::Rectangle { x: 0.0, y: 0.0, width: t.texture.width as f32, height: -t.texture.height as f32 };
            ffi::DrawTexturePro(t.texture, from, ffi::Rectangle { x: mid.0 - wide * 0.5, y: mid.1 - tall * 0.5, width: wide, height: tall }, ffi::Vector2 { x: 0.0, y: 0.0 }, 0.0, c);
            ffi::EndBlendMode();
        };
        turned(hud.w * 0.5, hud.h, (1.0 - up) * 9.0 + away * 7.0, 1.0, || {
            whole(&u.base, (x + w * 0.5, y + h * 0.5), w, h, 1.0, false);
            let at = |p: [f32; 2]| (x + p[0] * q, y + (p[1] + (W * 0.5 - p[0]) * LEAN) * q);
            // The new level fills up.
            leaning_at(x, y, q, || {
                let k = ((t - 0.50) / 0.22).clamp(0.0, 1.0);
                if u.level > 0 && k > 0.0 {
                    let [px, py, pw, ph] = pip(u.level - 1, u.levels);
                    let hot = 1.0 - ((t - 0.72) / 0.5).clamp(0.0, 1.0);
                    let c: Rgb = std::array::from_fn(|i| (GOLD[i] as f32 + (255.0 - GOLD[i] as f32) * hot) as u8);
                    hud.print.surface("block", x + px * q, y + py * q, (pw * k).max(6.0) * q, ph * q, 5.0 * q, c, 1.0);
                }
            });
            // The number comes down like a stamp.
            if hit > -0.10 {
                let k = ((hit + 0.10) / 0.10).min(1.0);
                let s = 1.0 + (1.0 - k) * 1.1 - kick * 0.10;
                let m = at(NUMBER);
                whole(&u.number, m, 360.0 * q * s, 180.0 * q * s, k * k, false);
            }
            // The mask jumps out of its frame.
            let k = spring((t - 0.13) * 1.25);
            if t > 0.13 {
                let m = at([FACE[0], FACE[1]]);
                turned(m.0, m.1, (1.0 - k) * -26.0 - kick * 3.0, (0.35 + 0.65 * k) * (1.0 + kick * 0.05), || {
                    whole(&u.face, (m.0 + 7.0 * q, m.1 + 12.0 * q), FACE[2] * q, FACE[2] * q, 0.5, true);
                    whole(&u.face, m, FACE[2] * q, FACE[2] * q, 1.0, false);
                });
            }
            // And its level on a medal.
            let k = spring((t - 0.66) * 1.3);
            if t > 0.66 {
                let m = at(MEDAL);
                turned(m.0, m.1, (1.0 - k) * -200.0, 0.2 + 0.8 * k, || {
                    let r = 66.0 * q;
                    hud.print.layer("card_medal", true, m.0 - r + 4.0 * q, m.1 - r + 7.0 * q, r * 2.0, r * 2.0, INK, 0.6);
                    hud.print.layer("card_medal", true, m.0 - r, m.1 - r, r * 2.0, r * 2.0, [255, 214, 110], 1.0);
                    hud.print.layer("card_medal", false, m.0 - r, m.1 - r, r * 2.0, r * 2.0, INK, 1.0);
                    let (t, px) = (u.level.to_string(), 66.0 * q);
                    hud.print.write(&t, m.0 - hud.print.width(&t, px, Face::Digits) * 0.5, m.1 - px * 0.52, px, Face::Digits, INK, 1.0);
                });
            }
        });
    }
}
fn leaning_at(x: f32, y: f32, q: f32, draw: impl FnOnce()) {
    unsafe {
        ffi::rlPushMatrix();
        ffi::rlTranslatef(x, y, 0.0);
        leaning(q, || {
            ffi::rlTranslatef(-x, -y, 0.0);
            draw();
        });
        ffi::rlPopMatrix();
    }
}
/// Where one of its levels is: left, top, width and height.
fn pip(i: u32, levels: u32) -> [f32; 4] {
    let step = 440.0 / levels.max(1) as f32;
    [402.0 + i as f32 * step, 331.0, step - 8.0, 20.0]
}

fn make(sim: &Sim, deck: &Deck, print: &Print, fine: &Fine, high: i32, n: &New) -> Option<Up> {
    let d = sim.data.masks.get(&n.mask)?;
    let (text, _, _) = d.says(sim.weapon().is_some_and(|w| w.reloads()));
    let levels = sim.data.run.masks.levels;
    let at = |level: u32| d.amounts[0] + (d.amounts[1] - d.amounts[0]) * (level.clamp(1, levels) - 1) as f32 / (levels - 1).max(1) as f32;
    let much = |v: f32| if d.whole { format!("+{v:.0}") } else { format!("+{:.0}%", v * 100.0) };
    // A little larger than on the screen, so it stays sharp while it moves.
    let q = high as f32 / 540.0 / SMALL * 1.5;
    let mut real = printed(FACE[2] * q, FACE[2] * q, || {});
    let solid = fine.has(&n.mask);
    if solid {
        fine.draw(&mut real, &n.mask, Held { turn: 0.34, lean: 0.05, near: 0.93, ..Default::default() });
    }
    let side = FACE[2] * q;
    let face = printed(side, side, || {
        if solid {
            deck.stick(&real, 0.0, 0.0, side);
        } else {
            print.layer(&n.mask, true, 0.0, 0.0, side, side, PAPER, 1.0);
            print.layer(&n.mask, false, 0.0, 0.0, side, side, INK, 1.0);
        }
    });
    drop_target(real);
    let (old, new) = (much(at(n.level - 1)), much(at(n.level)));
    let red = [186, 38, 34];
    let number = printed(360.0 * q, 180.0 * q, || {
        let mut px = 138.0;
        px *= (330.0 / (print.width(&new, px * q, Face::Digits) / q)).min(1.0);
        print.write(&new, 180.0 * q - print.width(&new, px * q, Face::Digits) * 0.5, (90.0 - px * 0.52) * q, px * q, Face::Digits, red, 1.0);
    });
    let paint = deck.paint(&n.mask);
    let (scene, colors) = deck.scene(&n.mask);
    let base = printed(W * q, H * q, || {
        leaning(q, || {
            let block = |x: f32, y: f32, w: f32, h: f32, edge: f32, c: Rgb, a: f32| print.surface("block", x * q, y * q, w * q, h * q, edge * q, c, a);
            // A wooden frame in the mask's own colour, with a thin line of gold.
            block(44.0, 70.0, 832.0, 312.0, 14.0, INK, 0.55);
            block(30.0, 54.0, 832.0, 312.0, 14.0, INK, 1.0);
            block(37.0, 61.0, 818.0, 298.0, 12.0, shade(paint, 0.92), 1.0);
            block(52.0, 76.0, 788.0, 268.0, 8.0, [206, 150, 58], 1.0);
            block(57.0, 81.0, 778.0, 258.0, 8.0, INK, 1.0);
            // The scene from its card.
            let (x, y, w, h) = (62.0, 86.0, 768.0, 248.0);
            unsafe {
                ffi::rlDrawRenderBatchActive();
            }
            block(x, y, w, h, 8.0, colors[0], 1.0);
            let name = format!("scene_{scene}");
            print.crop(&name, true, [0.0, 0.18, 1.0, 0.70], [x * q, y * q, 340.0 * q, h * q], colors[1], 1.0);
            print.crop(&name, false, [0.0, 0.18, 1.0, 0.70], [x * q, y * q, 340.0 * q, h * q], INK, 1.0);
            // Paper for the words, as on every card.
            block(374.0, 104.0, 462.0, 222.0, 12.0, INK, 0.45);
            block(366.0, 96.0, 462.0, 222.0, 12.0, [230, 216, 184], 1.0);
            // Its name on the dark plate.
            let mut px = 56.0;
            px *= (400.0 / (print.width(&d.name, px * q, Face::Title) / q)).min(1.0);
            let nw = print.width(&d.name, px * q, Face::Title) / q;
            let (nx, nw2) = (597.0 - nw * 0.5 - 24.0, nw + 48.0);
            block(nx - 6.0, 30.0, nw2 + 12.0, 80.0, 10.0, INK, 1.0);
            block(nx - 2.0, 34.0, nw2 + 4.0, 72.0, 10.0, [206, 150, 58], 1.0);
            block(nx + 2.0, 38.0, nw2 - 4.0, 64.0, 10.0, [44, 36, 44], 1.0);
            print.write(&d.name, (597.0 - nw * 0.5) * q, (69.0 - px * 0.52) * q, px * q, Face::Title, PAPER, 1.0);
            // What it was.
            let px = 60.0;
            let ow = print.width(&old, px * q, Face::Digits) / q;
            let mid = NUMBER[1];
            let ox = (NUMBER[0] - 178.0 - 40.0 - ow).max(384.0);
            print.write(&old, ox * q, (mid - px * 0.52) * q, px * q, Face::Digits, [146, 120, 100], 1.0);
            let (ax, ay) = ((ox + ow + 16.0) * q, mid * q);
            triangle([(ax, ay - 13.0 * q), (ax, ay + 13.0 * q), (ax + 21.0 * q, ay)], BLOOD, 1.0);
            // What that is.
            let mut px = 46.0;
            px *= (430.0 / (print.width(text, px * q, Face::Text) / q)).min(1.0);
            print.write(text, 597.0 * q - print.width(text, px * q, Face::Text) * 0.5, (286.0 - px * 0.52) * q, px * q, Face::Text, INK, 1.0);
            // How far it is, on the wood below.
            block(392.0, 322.0, 452.0, 38.0, 8.0, INK, 1.0);
            for i in 0..levels {
                let [x, y, w, h] = pip(i, levels);
                block(x, y, w, h, 5.0, if i + 1 < n.level { GOLD } else { [92, 70, 60] }, 1.0);
            }
        });
    });
    Some(Up { base, face, number, level: n.level, levels, age: 0.0 })
}
