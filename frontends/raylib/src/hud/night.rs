//! Where you are in the night, along the top: the way to the King, whoever is in front of you now, and what they forbid.

use super::{DIM, GOLD, Hud, INK, PAPER, RED, stroke};
use crate::gfx::{Rgb, hex};
use crate::view::View;
use sim::Sim;
use sim::boss::Kind;
use sim::data::Rule;
use sim::run::{Phase, Stop};

/// How a rule is called on its tag, and what you did when you broke it.
pub fn words(r: Rule) -> (&'static str, &'static str) {
    match r {
        Rule::Ground => ("No ground", "You stayed on the ground"),
        Rule::Still => ("No standing still", "You stood still"),
        Rule::Second => ("No second attack", "You used your second attack"),
    }
}
/// Every judge has a colour of their own, on their tag up here and over their head.
const OWN: [&str; 4] = ["#3f9f94", "#d99a3a", "#c0708c", "#6487c8"];

impl Hud<'_> {
    /// The way to the King as a line, with everybody who waits on it. Gives how much room it took.
    pub(super) fn night(&self, sim: &Sim, view: &View, left: usize) -> f32 {
        let Some(r) = sim.run.as_ref().filter(|r| !r.practice) else { return 0.0 };
        let place = r.place();
        let mid = self.w * 0.5;
        if sim::boss::quiet(sim) {
            // The street stops to watch, and so does this.
            return self.px(14.0);
        }
        let y = self.px(19.0);
        let few = if r.phase == Phase::Fight && left <= 5 && left > 0 && r.wave_is_last(sim) && r.boss.is_none() { format!("{left} left") } else { String::new() };
        if r.ash > 0 || place.ash {
            let every = sim.data.night.ash.exit;
            let to = every - r.ash % every;
            let shut = r.item("crown_of_teeth");
            let way = if shut { "no way home" } else if to == every { "a way home is here" } else { &format!("a way home in {to} {}", if to == 1 { "room" } else { "rooms" }) };
            self.say_mid(&format!("The Ash, room {}   {way}{}{few}", r.ash, if few.is_empty() { "" } else { "   " }), mid, self.px(12.0), 1, DIM);
            return self.px(34.0);
        }
        let acts = &sim.data.run.act;
        let whole = r.due(&sim.data, acts.len() - 1).max(1.0);
        let long = self.px(230.0);
        let x = |minute: f32| mid - long * 0.5 + long * (minute / whole).clamp(0.0, 1.0);
        let now = x(r.time / 60.0);
        let thick = self.px(2.6);
        stroke(x(0.0), y + thick * 0.4, x(whole), y + thick * 0.4, thick * 2.2, INK, 0.75);
        stroke(x(0.0), y, x(whole), y, thick, [120, 104, 96], 0.9);
        stroke(x(0.0), y, now, y, thick, GOLD, 1.0);
        self.block(now - self.px(2.2), y - self.px(5.5), self.px(4.4), self.px(11.0), PAPER, 1.0);
        for (i, a) in acts.iter().enumerate() {
            let Some(map) = a.boss.first() else { continue };
            let at = x(r.due(&sim.data, i));
            let done = r.plan[..=(r.room as usize).min(r.plan.len() - 1)].iter().any(|p| p.act == i && p.kind == Stop::Boss) && (place.act > i || place.kind != Stop::Boss || r.phase == Phase::Clear);
            let next = !done && place.act == i;
            // The King is bigger than the others.
            let side = self.px(if i + 1 == acts.len() { 27.0 } else { 21.0 }) * if next { 1.0 } else { 0.86 };
            if let Some(t) = view.faces.get(map) {
                let edge = side * 0.5 + self.px(if next { 2.6 } else { 1.8 });
                unsafe {
                    let c = |c: Rgb, a: f32| raylib::ffi::Color { r: c[0], g: c[1], b: c[2], a: (a * 255.0) as u8 };
                    let v = raylib::ffi::Vector2 { x: at, y };
                    raylib::ffi::DrawCircleV(v, edge + self.px(1.2), c(INK, 0.9));
                    raylib::ffi::DrawCircleV(v, edge, c(if done { [74, 60, 70] } else if next { GOLD } else { [150, 132, 116] }, 1.0));
                    raylib::ffi::DrawCircleV(v, edge - self.px(1.4), c([38, 26, 44], 1.0));
                }
                self.thing(t, at, y - self.px(0.6), side, side, if done { 0.35 } else { 1.0 });
                if done {
                    let d = side * 0.42;
                    for s in [-1.0, 1.0] {
                        stroke(at - d, y - d * s, at + d, y + d * s, self.px(2.0), RED, 0.95);
                    }
                }
            }
        }
        // The name on one side and the time on the other.
        let time = format!("{}:{:02}", r.time as u32 / 60, r.time as u32 % 60);
        let gap = self.px(13.0);
        let name = &acts[place.act].name;
        self.say(name, x(0.0) - gap - self.width(name, 1), y - self.px(9.0), 1, DIM);
        self.say(&time, x(whole) + gap + self.px(9.0), y - self.px(9.0), 1, DIM);
        if !few.is_empty() {
            self.say_mid(&few, mid, y + self.px(12.0), 1, PAPER);
        }
        self.px(34.0)
    }

    /// Somebody big in a normal room. A shorter bar than for the ones at the end of an act.
    fn small(&self, sim: &Sim, view: &View, s: &sim::small::Small) -> f32 {
        let mid = self.w * 0.5;
        if view.arrived < 2.4 || sim.run.as_ref().is_some_and(|r| r.intro.is_some()) || s.over.is_some_and(|t| t > 1.2) {
            return 0.0;
        }
        if s.calm {
            if s.age > 9.0 {
                return 0.0;
            }
            self.say_mid(&s.name, mid, self.px(34.0), 2, PAPER);
            self.say_mid("Out for a walk. Leave him alone, or hit him for what he carries", mid, self.px(54.0), 1, GOLD);
            return self.px(38.0);
        }
        // The one who walked by only gets it once you made him angry.
        let age = if s.kind == sim.data.night.small.stroller { s.age + 2.4 } else { view.arrived };
        let grow = 1.0 - (1.0 - ((age - 2.4) / 0.6).clamp(0.0, 1.0)).powi(3);
        let y = self.px(58.0);
        let long = self.px(190.0) * grow;
        self.say_mid(&s.name, mid, y - self.px(24.0), 1, PAPER);
        let part = sim.enemy(s.id).filter(|e| e.alive()).map_or(0.0, |e| e.health / s.most).clamp(0.0, 1.0);
        self.bar(mid - long * 0.5, y - self.px(6.0), long.max(1.0), self.px(7.0), part, RED);
        self.px(26.0)
    }

    /// Whoever is in front of you now. Gives how much room it took.
    pub(super) fn boss(&self, sim: &Sim, view: &View) -> f32 {
        if let Some(s) = sim.run.as_ref().filter(|r| r.boss.is_none()).and_then(|r| r.small.as_ref()) {
            return self.small(sim, view, s);
        }
        let Some((r, b)) = sim.run.as_ref().and_then(|r| Some((r, r.boss.as_ref()?))) else { return 0.0 };
        // First comes their name, large, in the middle.
        if view.arrived < 2.4 || r.intro.is_some() || b.over.is_some_and(|t| t > 1.2) || !matches!(r.phase, Phase::Fight | Phase::Clear) {
            return 0.0;
        }
        let mid = self.w * 0.5;
        let y = self.px(63.0);
        let (long, high, gap) = (self.px(330.0), self.px(9.0), self.px(6.0));
        // It comes in from the middle.
        let grow = 1.0 - (1.0 - ((view.arrived - 2.4) / 0.6).clamp(0.0, 1.0)).powi(3);
        let quiet = matches!(&b.kind, Kind::King(k) if k.silent.is_some());
        let y = if quiet { self.px(16.0) } else { y };
        if !quiet {
            self.say_mid(&b.name, mid, y - self.px(29.0), 2, PAPER);
        }
        let spared = matches!(&b.kind, Kind::King(k) if k.silent.is_none());
        let open = matches!(&b.kind, Kind::Flood(f) if f.open > 0.0);
        let c = if spared { [126, 112, 120] } else if open { GOLD } else { RED };
        let rounds = b.rounds.max(1) as usize;
        if rounds > 1 {
            // One bar split into a part for each round. Each part drains to the left of the next.
            let gap = self.px(8.0);
            let each = (long * grow - gap * (rounds - 1) as f32) / rounds as f32;
            let total = (b.health / b.most.max(1.0)).clamp(0.0, 1.0);
            for i in 0..rounds {
                let x = mid - long * grow * 0.5 + (each + gap) * i as f32;
                let part = (total * rounds as f32 - i as f32).clamp(0.0, 1.0);
                self.bar(x, y, each.max(1.0), high, part, if part > 0.0 { c } else { [72, 56, 66] });
            }
        } else {
            let n = b.who.len().max(1);
            let each = (long * grow - gap * (n - 1) as f32) / n as f32;
            for (i, id) in b.who.iter().enumerate() {
                let part = sim.enemy(*id).filter(|e| e.alive()).map_or(0.0, |e| e.health / (b.most / n as f32)).clamp(0.0, 1.0);
                let x = mid - long * grow * 0.5 + (each + gap) * i as f32;
                self.bar(x, y, each.max(1.0), high, part, c);
            }
        }
        let mut under = self.px(17.0);
        if b.freeing.is_some() {
            self.say_mid("It breaks free", mid, y + under + self.px(4.0), 2, GOLD);
            under += self.px(28.0);
        }
        match &b.kind {
            Kind::King(k) if spared => {
                // The drums that still play.
                let size = self.px(13.0);
                let n = k.carts.len();
                for (i, c) in k.carts.iter().enumerate() {
                    let up = sim.enemy(*c).is_some_and(|e| e.alive());
                    let x = mid + (i as f32 - (n - 1) as f32 * 0.5) * size * 1.7;
                    self.drum(x, y + under + size * 0.35, size, up);
                }
                under += size * 1.4;
                if b.age < 9.0 || k.carts.iter().any(|c| sim.enemy(*c).is_some_and(|e| e.since_hurt < 1.5)) || sim.enemy(k.king).is_some_and(|e| e.since_hurt < 1.5) {
                    self.say_mid("Nobody dies while the drums play", mid, y + under, 1, PAPER);
                    under += self.px(15.0);
                }
            }
            Kind::Judges(j) => {
                let rules = sim::boss::rules(sim);
                let wide = self.px(106.0);
                let n = rules.len() as f32;
                for (i, (id, rule)) in rules.iter().enumerate() {
                    let own = hex(OWN[j.judges.iter().position(|x| x.0 == *id).unwrap_or(0) % 4]);
                    let hot = if j.broke == Some(*rule) { (1.0 - j.since_broke / 0.9).max(0.0) } else { 0.0 };
                    let x = mid + (i as f32 - (n - 1.0) * 0.5) * (wide + self.px(8.0));
                    self.rule(words(*rule).0, x, y + under + self.px(12.0), wide, j.fill(*rule).max(hot), own);
                }
                under += self.px(29.0);
                // Over their heads, so you know whose is whose.
                for (id, _) in &j.judges {
                    let Some(e) = sim.enemy(*id).filter(|e| e.alive()) else { continue };
                    let i = j.judges.iter().position(|x| x.0 == *id).unwrap_or(0);
                    let Some((sx, sy, far)) = view.on_screen(e.pos + sim::Vec3::Y * 2.65).filter(|p| p.0.abs() < 1.0 && p.1.abs() < 1.0) else { continue };
                    let s = self.px(13.0) * (16.0 / far.max(9.0)).clamp(0.6, 1.4);
                    let (x, sy) = (self.w * 0.5 * (1.0 + sx), self.h * 0.5 * (1.0 - sy));
                    if sy > y + under + s {
                        self.block(x - s * 0.62, sy - s * 0.62, s * 1.24, s * 1.24, INK, 0.9);
                        self.block(x - s * 0.5, sy - s * 0.5, s, s, hex(OWN[i % 4]), 1.0);
                    }
                }
                if let Some(rule) = j.broke.filter(|_| j.since_broke < 1.5) {
                    self.say_mid(words(rule).1, mid, y + under + self.px(4.0), 2, RED);
                    under += self.px(28.0);
                }
            }
            Kind::Flood(_) if open => {
                self.say_mid("It lost its lid. Now", mid, y + under, 1, GOLD);
                under += self.px(15.0);
            }
            _ => {}
        }
        if b.since_up < 2.2 {
            self.say_mid("Not yet", mid, self.h * 0.30, 3, RED);
        }
        y + under - self.px(20.0)
    }

    /// A rule on a tag, with how close you are to breaking it.
    fn rule(&self, s: &str, x: f32, y: f32, wide: f32, near: f32, own: Rgb) {
        let h = self.px(20.0);
        let left = x - wide * 0.5;
        self.print.surface("sheet", left, y - h * 0.5, wide, h, self.px(8.0), PAPER, 1.0);
        if near > 0.01 {
            self.block(left + self.px(2.0), y - h * 0.5 + self.px(2.0), (wide - self.px(4.0)) * near.min(1.0), h - self.px(4.0), [214, 74, 62], 0.45 + 0.5 * near);
        }
        self.block(left, y - h * 0.5, self.px(9.0), h, own, 1.0);
        self.write(s, x + self.px(4.0) - self.width(s, 1) * 0.5, y - self.px(8.0), 1, INK);
    }

    /// A small drum, whole or broken.
    fn drum(&self, x: f32, y: f32, s: f32, up: bool) {
        let (skin, wood): (Rgb, Rgb) = if up { ([240, 226, 190], [190, 52, 46]) } else { ([92, 80, 84], [66, 48, 58]) };
        self.block(x - s * 0.58, y - s * 0.40, s * 1.16, s * 0.98, INK, 0.9);
        self.block(x - s * 0.5, y - s * 0.16, s, s * 0.66, wood, 1.0);
        self.block(x - s * 0.5, y - s * 0.34, s, s * 0.26, skin, 1.0);
        if !up {
            for d in [-1.0, 1.0] {
                stroke(x - s * 0.5, y - s * 0.4 * d, x + s * 0.5, y + s * 0.5 * d, self.px(1.6), RED, 0.9);
            }
        }
    }
}
