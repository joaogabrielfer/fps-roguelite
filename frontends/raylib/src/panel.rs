//! When a mask grows: one panel torn out of a comic, with the mask bursting out of it and how much more it does now.

use crate::cards::{Deck, drop_target, printed};
use crate::fine::{Fine, Held};
use crate::gfx::{Rgb, disc, rgba, shade, triangle};
use crate::hud::{Hud, INK};
use crate::print::{Face, Print};
use raylib::ffi;
use sim::Sim;
use sim::world::Event;
use std::collections::VecDeque;

/// Its size when it's printed. On a screen 540 high it's this many times smaller.
const W: f32 = 860.0;
const H: f32 = 430.0;
const SMALL: f32 = 4.1;
const PAGE: Rgb = [246, 236, 206];
const YELLOW: Rgb = [252, 200, 52];

struct New {
    mask: String,
    level: u32,
}
struct Up {
    picture: ffi::RenderTexture2D,
    age: f32,
}

/// All that waits to be shown, and the one that is.
#[derive(Default)]
pub struct Panels {
    waiting: VecDeque<New>,
    up: Option<Up>,
}

type P = (f32, f32);
/// A shape with straight sides and no dents.
fn shape(p: &[P], c: Rgb) {
    for i in 1..p.len() - 1 {
        triangle([p[0], p[i], p[i + 1]], c, 1.0);
    }
}
/// The same, larger by this much all around.
fn grown(p: &[P], by: f32) -> Vec<P> {
    let n = p.len();
    let turn: f32 = (0..n).map(|i| p[i].0 * p[(i + 1) % n].1 - p[(i + 1) % n].0 * p[i].1).sum();
    let out = |a: P, b: P| {
        let (x, y) = (b.1 - a.1, a.0 - b.0);
        let l = x.hypot(y).max(0.001) * turn.signum();
        (x / l, y / l)
    };
    (0..n)
        .map(|i| {
            let (a, b) = (out(p[(i + n - 1) % n], p[i]), out(p[i], p[(i + 1) % n]));
            let k = by / (1.0 + a.0 * b.0 + a.1 * b.1).max(0.35);
            (p[i].0 + (a.0 + b.0) * k, p[i].1 + (a.1 + b.1) * k)
        })
        .collect()
}
/// A star with sharp points around something loud.
fn star(at: P, wide: f32, tall: f32, points: usize, inner: f32, c: Rgb) {
    let on = |i: usize| {
        let a = i as f32 / (points * 2) as f32 * std::f32::consts::TAU + 0.12;
        let odd = 1.0 + 0.13 * ((i * 7 % 5) as f32 / 2.0 - 1.0);
        let r = if i % 2 == 0 { odd } else { inner };
        (at.0 + a.cos() * wide * r, at.1 + a.sin() * tall * r)
    };
    for i in 0..points * 2 {
        triangle([at, on(i), on((i + 1) % (points * 2))], c, 1.0);
    }
}
/// Letters with a thick line around them.
fn loud(print: &Print, s: &str, x: f32, y: f32, px: f32, f: Face, c: Rgb, line: f32) {
    for i in 0..16 {
        let (sin, cos) = (i as f32 / 16.0 * std::f32::consts::TAU).sin_cos();
        print.write(s, x + cos * line, y + sin * line, px, f, INK, 1.0);
        print.write(s, x + cos * line + line * 0.7, y + sin * line + line, px, f, INK, 1.0);
    }
    print.write(s, x, y, px, f, c, 1.0);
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
        self.up.take().map(|u| drop_target(u.picture));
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
                self.up.take().map(|u| drop_target(u.picture));
            }
        }
        if self.up.is_none()
            && let Some(n) = self.waiting.pop_front()
            && let Some(picture) = draw(sim, deck, print, fine, high, &n)
        {
            self.up = Some(Up { picture, age: 0.0 });
        }
    }
    /// How long one stays, in seconds.
    fn long(&self) -> f32 {
        if self.waiting.is_empty() { 2.6 } else { 1.5 }
    }
    pub fn draw(&self, hud: &Hud) {
        let Some(u) = &self.up else { return };
        // Up from below in a few hard steps, like a page that is turned, and down again.
        let steps = [1.05, 0.40, -0.04, -0.02, 0.0];
        let k = steps[((u.age * 24.0) as usize).min(4)] + if u.age > self.long() - 0.12 { ((u.age - self.long() + 0.12) * 24.0).ceil() * 0.45 } else { 0.0 };
        let (w, h) = (hud.px(W / SMALL), hud.px(H / SMALL));
        let (x, y) = ((hud.w - w) * 0.5, hud.h - h - hud.px(6.0) + k * h);
        let t = u.picture.texture;
        unsafe {
            ffi::BeginBlendMode(5);
            ffi::DrawTexturePro(t, ffi::Rectangle { x: 0.0, y: 0.0, width: t.width as f32, height: -t.height as f32 }, ffi::Rectangle { x, y, width: w, height: h }, ffi::Vector2 { x: 0.0, y: 0.0 }, 0.0, rgba([255; 3], 1.0));
            ffi::EndBlendMode();
        }
    }
}

fn draw(sim: &Sim, deck: &Deck, print: &Print, fine: &Fine, high: i32, n: &New) -> Option<ffi::RenderTexture2D> {
    let d = sim.data.masks.get(&n.mask)?;
    let levels = sim.data.run.masks.levels;
    let at = |level: u32| d.amounts[0] + (d.amounts[1] - d.amounts[0]) * (level.clamp(1, levels) - 1) as f32 / (levels - 1).max(1) as f32;
    let much = |v: f32| if d.whole { format!("+{v:.0}") } else { format!("+{:.0}%", v * 100.0) };
    // Sharp, but not larger than it is on the screen.
    let q = high as f32 / 540.0 / SMALL * 1.5;
    let mut face = printed(400.0 * q, 400.0 * q, || {});
    let solid = fine.has(&n.mask);
    if solid {
        fine.draw(&mut face, &n.mask, Held { turn: 0.38, lean: 0.06, near: 0.97, ..Default::default() });
    }
    let paint = deck.paint(&n.mask);
    let out = printed(W * q, H * q, || {
        let to = |p: &[P]| p.iter().map(|p| (p.0 * q, p.1 * q)).collect::<Vec<_>>();
        let page = to(&[(34.0, 92.0), (812.0, 42.0), (836.0, 330.0), (62.0, 384.0)]);
        shape(&grown(&page.iter().map(|p| (p.0 + 8.0 * q, p.1 + 11.0 * q)).collect::<Vec<_>>(), 15.0 * q), INK);
        shape(&grown(&page, 15.0 * q), INK);
        shape(&grown(&page, 9.0 * q), PAGE);
        shape(&grown(&page, 1.0 * q), INK);
        let inside = grown(&page, -4.0 * q);
        let bright = paint.map(|c| (c as f32 * 1.25 + 14.0).min(255.0) as u8);
        shape(&inside, bright);
        // Everything after this stays inside the frame.
        let mid = (228.0 * q, 222.0 * q);
        let cut = |p: P| {
            // How far a line from the middle goes before it meets the frame.
            let (dx, dy) = (p.0 - mid.0, p.1 - mid.1);
            let mut k = 1.0f32;
            for i in 0..4 {
                let (a, b) = (inside[i], inside[(i + 1) % 4]);
                let (ex, ey) = (b.0 - a.0, b.1 - a.1);
                let det = dx * ey - dy * ex;
                if det.abs() > 0.001 {
                    let t = ((a.0 - mid.0) * ey - (a.1 - mid.1) * ex) / det;
                    if t > 0.0 {
                        k = k.min(t);
                    }
                }
            }
            (mid.0 + dx * k, mid.1 + dy * k)
        };
        // Lines that come out of the mask.
        let light = bright.map(|c| (c as f32 * 1.16 + 34.0).min(255.0) as u8);
        for i in 0..26 {
            let a = i as f32 / 26.0 * std::f32::consts::TAU;
            let w = 0.045 + 0.035 * ((i * 5 % 7) as f32 / 7.0);
            let far = |a: f32| cut((mid.0 + a.cos() * 2000.0 * q, mid.1 + a.sin() * 2000.0 * q));
            triangle([mid, far(a - w), far(a + w)], light, 1.0);
        }
        // Dots that get larger towards the lower right.
        let dark = shade(paint, 0.50);
        for j in 0..34 {
            for i in 0..62 {
                let p = ((i as f32 * 14.0 + (j % 2) as f32 * 7.0) * q, j as f32 * 12.2 * q);
                let r = ((p.0 / q - 260.0) / 560.0 + (p.1 / q - 190.0) / 330.0) * 6.6;
                let c = cut(p);
                if r > 0.8 && (c.0 - p.0).hypot(c.1 - p.1) < 0.5 {
                    disc(p.0, p.1, r.min(8.4) * q, dark, 1.0);
                }
            }
        }
        // The mask, larger than its panel.
        if solid {
            let side = 400.0 * q;
            for i in 0..14 {
                let (s, c) = (i as f32 / 14.0 * std::f32::consts::TAU).sin_cos();
                deck.stick(&face, mid.0 - side * 0.5 + c * 7.0 * q, mid.1 - side * 0.5 + s * 7.0 * q, side, true);
            }
            deck.stick(&face, mid.0 - side * 0.5, mid.1 - side * 0.5, side, false);
        } else {
            let side = 340.0 * q;
            print.layer(&n.mask, true, mid.0 - side * 0.5, mid.1 - side * 0.5, side, side, PAGE, 1.0);
            print.layer(&n.mask, false, mid.0 - side * 0.5, mid.1 - side * 0.5, side, side, INK, 1.0);
        }
        // Its name on a strip that is cut slanted.
        let mut px = 58.0;
        px *= (360.0 / (print.width(&d.name, px * q, Face::Title) / q)).min(1.0);
        let w = print.width(&d.name, px * q, Face::Title) / q;
        let strip = to(&[(430.0, 26.0), (478.0 + w, 14.0), (466.0 + w, 82.0), (420.0, 92.0)]);
        shape(&grown(&strip, 6.0 * q), INK);
        shape(&strip, YELLOW);
        print.write(&d.name, 450.0 * q, (53.0 - px * 0.52) * q, px * q, Face::Title, INK, 1.0);
        // What it was, and what it is now.
        let (old, new) = (much(at(n.level - 1)), much(at(n.level)));
        let (small, big) = (56.0, 128.0);
        let ow = print.width(&old, small * q, Face::Digits) / q;
        let nw = print.width(&new, big * q, Face::Digits) / q;
        let x = 426.0 + ((392.0 - ow - nw - 46.0) * 0.5).max(0.0);
        loud(print, &old, x * q, (176.0 - small * 0.5) * q, small * q, Face::Digits, [214, 204, 186], 4.0 * q);
        let (ax, ay) = ((x + ow + 14.0) * q, 176.0 * q);
        triangle([(ax - 5.0 * q, ay - 24.0 * q), (ax - 5.0 * q, ay + 24.0 * q), (ax + 30.0 * q, ay)], INK, 1.0);
        triangle([(ax, ay - 14.0 * q), (ax, ay + 14.0 * q), (ax + 21.0 * q, ay)], PAGE, 1.0);
        loud(print, &new, (x + ow + 46.0) * q, (168.0 - big * 0.5) * q, big * q, Face::Digits, [255, 226, 96], 7.0 * q);
        // What that is.
        let mut px = 40.0;
        px *= (372.0 / (print.width(&d.text, px * q, Face::Text) / q)).min(1.0);
        let w = print.width(&d.text, px * q, Face::Text) / q;
        let (l, r) = (622.0 - w * 0.5 - 18.0, 622.0 + w * 0.5 + 18.0);
        let note = to(&[(l, 243.0), (r + 5.0, 238.0), (r, 294.0), (l + 4.0, 298.0)]);
        shape(&grown(&note, 5.0 * q), INK);
        shape(&note, PAGE);
        print.write(&d.text, (622.0 - w * 0.5) * q, (268.0 - px * 0.52) * q, px * q, Face::Text, INK, 1.0);
        // How far it is.
        for i in 0..levels {
            let x = 432.0 + i as f32 * 39.0;
            let y = 324.0 - i as f32 * 2.3;
            let block = to(&[(x, y), (x + 32.0, y - 2.0), (x + 29.0, y + 21.0), (x - 3.0, y + 23.0)]);
            shape(&grown(&block, 4.0 * q), INK);
            shape(&block, if i + 1 == n.level { [255, 250, 226] } else if i < n.level { YELLOW } else { shade(paint, 0.62) });
        }
        // And loud, over its chin.
        let c = (92.0 * q, 330.0 * q);
        star((c.0 + 5.0 * q, c.1 + 7.0 * q), 104.0 * q, 84.0 * q, 11, 0.70, INK);
        star(c, 102.0 * q, 82.0 * q, 11, 0.70, INK);
        star(c, 88.0 * q, 69.0 * q, 11, 0.70, [206, 44, 40]);
        let t = n.level.to_string();
        let word = "Level";
        let (a, b) = (print.width(word, 34.0 * q, Face::Title), print.width(&t, 68.0 * q, Face::Digits));
        print.write(word, c.0 - a * 0.5, c.1 - 45.0 * q, 34.0 * q, Face::Title, PAGE, 1.0);
        loud(print, &t, c.0 - b * 0.5, c.1 - 24.0 * q, 68.0 * q, Face::Digits, YELLOW, 4.0 * q);
    });
    drop_target(face);
    Some(out)
}
