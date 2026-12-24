//! Items: a printed card on its side with the thing itself hanging from its corner, like a charm on a ring of keys.
//! A relic's card is metal. What is one of a kind has no card, only its name.

use super::*;
use crate::cut::Hung;
use crate::print::turned;

/// A card on its side, in the units of the others. It's as far down as they are at its upper edge.
pub const SIDEWAYS: [f32; 4] = [-144.0, 0.0, 784.0, 554.0];
/// How much more room one of them needs next to the others.
pub const ROOM: f32 = (SIDEWAYS[2] - SIDEWAYS[0]) / W;
/// Where the ring goes through the paper, and through the tin.
const HOLE: (f32, f32) = (708.0, 494.0);
const HOLE_IN_TIN: (f32, f32) = (677.0, 499.0);
/// The picture the thing is drawn on: how large, and how far below its upper edge it hangs.
const SPACE: f32 = 500.0;
const ABOVE: f32 = 36.0;
/// The same for something that's one of a kind, which is twice as large, and its name.
const LARGE: f32 = 680.0;
const NAME: [f32; 4] = [-90.0, 590.0, 730.0, 771.0];

/// It hangs, so it swings when the card moves.
#[derive(Clone, Copy, Default)]
pub struct Swing {
    angle: f32,
    speed: f32,
    /// Where it hung a moment ago, how fast that moved, and when.
    from: (f32, f32),
    moved: f32,
    when: f32,
}
impl Swing {
    fn step(&mut self, at: (f32, f32), size: f32, time: f32) {
        let dt = time - self.when;
        self.when = time;
        if !(0.0..0.2).contains(&dt) || self.from == (0.0, 0.0) {
            (self.from, self.moved) = (at, 0.0);
            return;
        }
        if dt <= 0.0 {
            return;
        }
        let now = ((at.0 - self.from.0) / size.max(0.001) / dt).clamp(-9000.0, 9000.0);
        let push = ((now - self.moved) / 300.0).clamp(-6.0, 6.0);
        (self.from, self.moved) = (at, now);
        self.speed += push;
        // In small steps, whatever the frame rate.
        let n = (dt * 240.0).ceil().max(1.0);
        for _ in 0..n as i32 {
            self.speed += (-62.0 * self.angle.sin() - 2.6 * self.speed) * dt / n;
            self.angle = (self.angle + self.speed * dt / n).clamp(-0.9, 0.9);
        }
    }
}

/// Lines on the left, as large as fits into this many.
fn left(print: &Print, s: &str, f: Face, q: f32, wide: f32, from: f32, most: usize) -> (f32, Vec<String>) {
    let fold = |px: f32| {
        let mut out: Vec<String> = vec![];
        for w in s.split(' ') {
            match out.last_mut() {
                Some(l) if print.width(&format!("{l} {w}"), px * q, f) <= wide * q => *l = format!("{l} {w}"),
                _ => out.push(w.into()),
            }
        }
        let over = out.iter().any(|l| print.width(l, px * q, f) > wide * q);
        (out, over)
    };
    let mut px = from;
    loop {
        let (lines, over) = fold(px);
        if !over && lines.len() <= most || px < 26.0 {
            return (px, lines);
        }
        px -= 1.5;
    }
}

impl Printed {
    fn hole(&self) -> (f32, f32) {
        match self.form {
            Form::Name => (W * 0.5, 14.0),
            _ if self.look == 5 => HOLE_IN_TIN,
            _ => HOLE,
        }
    }
    /// Draws the thing on its string again.
    pub(super) fn dangle(&mut self, fine: &Fine, p: &Pose, time: f32, lift: f32) {
        let Some(name) = &self.solid else { return };
        let large = self.form == Form::Name;
        let hole = self.hole();
        self.swing.step(p.at(hole.0, hole.1, 0.0), p.size, time);
        let Some((long, wide)) = fine.cuts.shape(name) else { return };
        let space = if large { LARGE } else { SPACE };
        let half = space * 0.5;
        let (chain, size, room) = if large { ("gold", 200.0, 425.0) } else if self.look == 5 { ("ribbon", 200.0, 325.0) } else { ("steel", 165.0, 335.0) };
        let size = (size / half, fine.cuts.shape(chain).map_or(0.0, |c| c.0 - 0.04));
        let big = (room / long).min(room * if large { 0.62 } else { 0.54 } / wide) / half;
        let at = (0.0, 1.0 - if large { 24.0 } else { ABOVE } / half);
        let s = self.swing.angle;
        let end = (at.0 + s.sin() * size.0 * size.1, at.1 - s.cos() * size.0 * size.1);
        // It turns a little back and forth, and towards you when you point at the card.
        let idle = 0.42 + (time * 0.7).sin() * 0.30;
        let turn = if p.turn.cos() < 0.0 { idle } else { idle * (1.0 - lift * 0.35) + p.turn * 1.6 };
        let nod = -0.13 + p.lean * 0.9;
        fine.cuts.draw(
            &mut self.figure,
            &[
                Hung { name: chain, at, size: size.0, turn: turn * 0.3, swing: s, ..Default::default() },
                Hung { name, at: end, size: big, turn, nod, swing: s * 1.25, ..Default::default() },
            ],
        );
    }
}

impl Deck {
    /// The card of an item, a relic, a hook for your belt or something to drink. `kind` is what `Printed::look` is.
    pub(super) fn print_item(&self, sim: &Sim, print: &Print, fine: &Fine, say: &gifts::Words, q: f32) -> Printed {
        let relic = say.rank == "Relic";
        let def = sim.data.items.get(&say.art);
        let [x0, _, x1, tall] = SIDEWAYS;
        let wide = x1 - x0;
        // The picture is the thing itself, cut in wood.
        let side = 480.0;
        let mut cut = unsafe { ffi::LoadRenderTexture((side * q) as i32, (side * q) as i32) };
        let paper = if relic { [255; 3] } else { [240, 228, 196] };
        if let Some((long, w)) = fine.cuts.shape(&say.art) {
            let size = (1.72 / long).min(if relic { 0.76 } else { 0.70 } / w);
            fine.cuts.print(&mut cut, &Hung { name: &say.art, at: (0.0, long * size * 0.5), size, turn: 0.42, nod: -0.10, ..Default::default() }, paper);
        }
        let sort = match def {
            Some(d) if !d.second.is_empty() => "item_second",
            Some(d) if d.fighting => "item_fighting",
            Some(_) => "item",
            None => "item_body",
        };
        let behind = self.style.behind(sort);
        let front = printed(wide * q, tall * q, || {
            if relic {
                print.layer("real/plate_tin", false, 0.0, 0.0, wide * q, tall * q, [255; 3], 1.0);
                fine.cuts.press(&cut, 4.0 * q, 36.0 * q, side * q);
            } else {
                turned(wide * 0.5 * q, tall * 0.5 * q, 90.0, 1.0, || print.layer("booklet", false, (wide - tall) * 0.5 * q, (tall - wide) * 0.5 * q, tall * q, wide * q, self.style.ranks[1].paper, 1.0));
                stripes(wide, tall, q);
                let [px, py, pw, ph] = [48.0, 48.0, 352.0, tall - 96.0];
                rect((px - 5.0) * q, (py - 5.0) * q, (pw + 10.0) * q, (ph + 10.0) * q, INK, 1.0);
                let part = [0.5 - pw / ph * 0.5, 0.0, 0.5 + pw / ph * 0.5, 1.0];
                rect(px * q, py * q, pw * q, ph * q, behind.colors[0], 1.0);
                let scene = format!("scene_{}", behind.scene);
                print.crop(&scene, true, part, [px * q, py * q, pw * q, ph * q], behind.colors[1], 1.0);
                print.crop(&scene, false, part, [px * q, py * q, pw * q, ph * q], INK, 1.0);
                let s = 410.0;
                self.sheet_flat(&cut, (px + pw * 0.5 - s * 0.5) * q, (py + ph * 0.5 - s * 0.5) * q, s * q);
            }
            let x = if relic { 478.0 } else { 432.0 };
            let room = wide - x - if relic { 84.0 } else { 58.0 };
            // Letters on metal are cut into it, so their lower edge catches light.
            let put = |s: &str, y: f32, px: f32, f: Face, c: Rgb| {
                if relic {
                    print.write(s, x * q, (y + 2.2) * q, px * q, f, [246, 240, 222], 0.5);
                }
                print.write(s, x * q, y * q, px * q, f, if relic { [30, 21, 30] } else { c }, 1.0);
            };
            let text = if say.much.is_empty() { say.text.clone() } else { format!("{} {}", say.much, say.text) };
            let (px, name) = left(print, &say.name, Face::Title, q, room, 84.0, 2);
            let (bx, text) = left(print, &text, Face::Text, q, room, 50.0, if say.more.is_empty() { 5 } else { 3 });
            let (mx, more) = if say.more.is_empty() { (0.0, vec![]) } else { left(print, &say.more, Face::Text, q, room - 90.0, 42.0, 2) };
            let high = name.len() as f32 * px * 0.92 + 20.0 + text.len() as f32 * bx * 1.0;
            // In the middle, but never in the way of the ring.
            let mut y = ((tall - 60.0 - high) * 0.5).max(if relic { 78.0 } else { 58.0 });
            if name.len() + text.len() < 6 {
                y = y.min(104.0);
            }
            for l in &name {
                put(l, y, px, Face::Title, INK);
                y += px * 0.92;
            }
            y += 20.0;
            for l in &text {
                put(l, y, bx, Face::Text, [44, 28, 32]);
                y += bx;
            }
            y += 12.0;
            for l in &more {
                put(l, y, mx, Face::Text, [150, 38, 30]);
                y += mx;
            }
            if !relic {
                let (hx, hy) = ((HOLE.0 - x0) * q, HOLE.1 * q);
                disc(hx, hy, 25.0 * q, INK, 1.0);
                disc(hx, hy, 21.0 * q, [150, 140, 146], 1.0);
                arc(hx, hy, 17.0 * q, 4.0 * q, 180.0, 290.0, [226, 220, 214], 1.0);
                disc(hx, hy, 13.0 * q, INK, 1.0);
            }
        });
        drop_target(cut);
        let s = &self.style.back;
        let back = printed(wide * q, tall * q, || {
            if relic {
                print.layer("real/plate_tin", false, 0.0, 0.0, wide * q, tall * q, [150, 140, 144], 1.0);
                return;
            }
            turned(wide * 0.5 * q, tall * 0.5 * q, 90.0, 1.0, || {
                let [x, y, w, h] = [(wide - tall) * 0.5 * q, (tall - wide) * 0.5 * q, tall * q, wide * q];
                print.layer("booklet", false, x, y, w, h, s.paper, 1.0);
                print.layer("card_back", true, x, y, w, h, s.metal, 1.0);
                print.layer("card_back", false, x, y, w, h, INK, 1.0);
            });
        });
        let figure = printed(SPACE * q, SPACE * q, || {});
        Printed { paper: front, scene: back, figure, behind, look: if relic { 5 } else { 0 }, shine: 0, level: false, solid: Some(say.art.clone()), area: SIDEWAYS, form: Form::Sideways, swing: Swing::default() }
    }

    /// Only a name in gold on black iron, and under it what the thing does.
    pub(super) fn print_name(&self, print: &Print, say: &gifts::Words, q: f32) -> Printed {
        let [x0, _, x1, _] = SIDEWAYS;
        let wide = x1 - x0;
        let paper = printed(wide * q, H * q, || {
            let [x, y, x2, y2] = NAME;
            let (x, w, h) = (x - x0, x2 - x, y2 - y);
            print.layer("real/plate_iron", false, x * q, y * q, w * q, h * q, [255; 3], 1.0);
            let mut px = 104.0;
            px *= (w - 150.0) / (print.width(&say.name, px * q, Face::Title) / q).max(w - 150.0);
            let nx = wide * 0.5 - print.width(&say.name, px * q, Face::Title) / q * 0.5;
            for (d, c) in [(-3.5, [8, 4, 8]), (2.5, [255, 236, 170]), (0.0, [226, 158, 54])] {
                print.write(&say.name, nx * q, (y + h * 0.5 - px * 0.5 + d) * q, px * q, Face::Title, c, 1.0);
            }
            let (px, lines) = left(print, &say.text, Face::Text, q, wide - 60.0, 50.0, 2);
            for (i, l) in lines.iter().enumerate() {
                let (x, y) = (wide * 0.5 - print.width(l, px * q, Face::Text) / q * 0.5, y2 + 14.0 + i as f32 * px);
                for (dx, dy) in [(-2.5, 0.0), (2.5, 0.0), (0.0, -2.5), (0.0, 4.5), (2.0, 4.0)] {
                    print.write(l, (x + dx) * q, (y + dy) * q, px * q, Face::Text, [12, 5, 10], 0.9);
                }
                print.write(l, x * q, y * q, px * q, Face::Text, [250, 238, 212], 1.0);
            }
        });
        let figure = printed(LARGE * q, LARGE * q, || {});
        Printed { paper, figure, look: 6, solid: Some(say.art.clone()), area: [x0, 0.0, x1, H], form: Form::Name, ..self.blank() }
    }

    /// The thing on its string, wherever the card holds it. It always hangs straight down.
    pub(super) fn draw_charm(&self, card: &Printed, p: &Pose, lift: f32, flash: f32, alpha: f32, seed: f32) {
        let large = card.form == Form::Name;
        let (hole, space, up) = (card.hole(), if large { LARGE } else { SPACE }, if large { 24.0 } else { ABOVE });
        let at = p.at(hole.0, hole.1, 0.0);
        let area = [W * 0.5 - space * 0.5, H * 0.5 - up, W * 0.5 + space * 0.5, H * 0.5 - up + space];
        let here = Pose { x: at.0, y: at.1, size: p.size, ..Default::default() };
        let k = p.size * (1.0 + lift * 0.8);
        let under = Pose { x: at.0 + 12.0 * k, y: at.1 + 17.0 * k, ..here };
        self.pass(3.0, card, p, 0.0, seed, || self.sheet(&card.figure, area, 0.0, &under, false, rgba(INK, 0.5 * alpha)));
        self.pass(4.0, card, p, flash, seed, || self.sheet(&card.figure, area, 0.0, &here, false, rgba([255; 3], alpha)));
    }
}

/// A border like on a letter that goes by air, cut by hand.
fn stripes(wide: f32, tall: f32, q: f32) {
    let (a, b) = (17.0, 36.0);
    for [x, y, w, h] in [[a, a, wide - a * 2.0, b - a], [a, tall - b, wide - a * 2.0, b - a], [a, a, b - a, tall - a * 2.0], [wide - b, a, b - a, tall - a * 2.0]] {
        let long = w > h;
        let (len, deep) = if long { (w, h) } else { (h, w) };
        let n = (len / 27.0).round();
        let step = len / n;
        for i in 0..n as i32 {
            // Never the same twice.
            let odd = ((i as f32 * 12.9 + x + y).sin() * 437.5).fract() * 1.6;
            let (s, half) = (i as f32 * step + odd, step * 0.52);
            let at = |along: f32, across: f32| if long { ((x + along.clamp(0.0, len)) * q, (y + across) * q) } else { ((x + across) * q, (y + along.clamp(0.0, len)) * q) };
            let [p0, p1, p2, p3] = [at(s + 9.0, 0.0), at(s + 9.0 + half, 0.0), at(s + half - 3.0, deep), at(s - 3.0, deep)];
            for t in [[p0, p1, p2], [p0, p2, p3]] {
                // Whichever way around it goes.
                triangle(t, INK, 1.0);
                triangle([t[0], t[2], t[1]], INK, 1.0);
            }
        }
    }
}
