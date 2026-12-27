//! The page for choosing a night: how long it is, what makes it harder, the ones that are put together already, and
//! the night of the day. What isn't open yet is only a dark shape.

use super::{Ask, Did};
use crate::controls::Controls;
use crate::gfx::{Rgb, rect, stroke};
use crate::hud::{BLOOD, Hud, INK, PAPER};
use crate::nights::{self, MONTHS, Nights, WEEK};
use crate::print::{Face, turned};
use sim::data::Data;
use sim::night::Night;

const WEAPONS: [(&str, &str, &str); 4] = [("whip", "whip", "Whip"), ("shotgun", "shotgun", "Shotgun"), ("revolver", "revolver", "Revolver"), ("gauntlets", "gauntlets", "Gauntlets")];
const GOLD: Rgb = [250, 214, 110];
const SHEET: Rgb = [220, 204, 172];
/// What the calendar is printed on.
const LEAF: Rgb = [238, 228, 204];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spot {
    Long(usize),
    Step(usize, usize),
    Ready(usize),
    Today,
    Go(usize),
}

/// Left, top, width and height.
type Area = (f32, f32, f32, f32);

/// The closest one that way.
fn towards(all: &[(Spot, Area)], from: Spot, (dx, dy): (f32, f32)) -> Spot {
    let mid = |a: &Area| (a.0 + a.2 * 0.5, a.1 + a.3 * 0.5);
    let Some(me) = all.iter().find(|s| s.0 == from).map(|s| mid(&s.1)) else { return all[0].0 };
    all.iter()
        .filter_map(|(s, a)| {
            let to = mid(a);
            let (x, y) = (to.0 - me.0, to.1 - me.1);
            let along = x * dx + y * dy;
            let off = (x * dy).abs() + (y * dx).abs();
            (along > 4.0).then_some((*s, along + off * 2.2))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(from, |s| s.0)
}

/// A night in one line.
pub fn summed(data: &Data, n: &Night) -> String {
    let name = &data.night.names[n.long];
    let with: Vec<&str> = data.night.arm.iter().flat_map(|a| &a.step).filter(|s| n.has(&s.id)).map(|s| s.name.as_str()).collect();
    let ready = data.night.ready.iter().find(|r| r.with.len() == n.with.len() && r.with.iter().all(|w| n.has(w)));
    let minutes = format!("{name}, {:.0} minutes", data.night.minutes[n.long]);
    match (ready, with.len()) {
        (Some(r), _) => format!("{minutes}, {}", r.name),
        (_, 0) => minutes,
        (_, 1 | 2) => format!("{minutes}, with {}", with.join(" and ")),
        (_, k) => format!("{minutes}, with {k} handicaps"),
    }
}

fn times(n: u32) -> String {
    match n {
        0 => "Not won yet".into(),
        1 => "Won once".into(),
        n => format!("Won {n} times"),
    }
}

pub fn page(hud: &Hud, d: &Did, c: &Controls, at: &mut Spot, age: f32, nights: &mut Nights, data: &Data) -> (Ask, bool) {
    let def = &data.night;
    let k = (hud.h / 1080.0).min(hud.w / 1920.0);
    let q = |v: f32| v * k;
    // Everything is laid out for 1920 times 1080, in the middle.
    let slide = if d.dt > 0.0 { (1.0 - age * 5.0).max(0.0).powi(2) * -hud.h * 0.5 } else { 0.0 };
    let (ox, oy) = ((hud.w - q(1920.0)) * 0.5, (hud.h - q(1080.0)) * 0.5 + slide);
    let area = |x: f32, y: f32, w: f32, h: f32| -> Area { (ox + q(x), oy + q(y), q(w), q(h)) };
    let today = nights::today();
    let (daily, weapon) = sim::night::daily(data, today as u64);
    let next = nights.next(data);

    let mut all: Vec<(Spot, Area)> = (0..3).map(|i| (Spot::Long(i), area(70.0 + i as f32 * 394.0, 176.0, 370.0, 176.0))).collect();
    for (i, a) in def.arm.iter().enumerate() {
        all.extend((0..a.step.len()).map(|j| (Spot::Step(i, j), area(70.0 + i as f32 * 294.0, 456.0 + j as f32 * 142.0, 276.0, 134.0))));
    }
    all.push((Spot::Today, area(1286.0, 176.0, 566.0, 372.0)));
    all.extend((0..def.ready.len().min(3)).map(|i| (Spot::Ready(i), area(1286.0 + i as f32 * 194.0, 606.0, 178.0, 276.0))));
    all.extend((0..WEAPONS.len()).map(|i| (Spot::Go(i), area(1184.0 + i as f32 * 168.0, 914.0, 160.0, 114.0))));

    let was = *at;
    for (on, way) in [(d.left, (-1.0, 0.0)), (d.right, (1.0, 0.0)), (d.up, (0.0, -1.0)), (d.down, (0.0, 1.0))] {
        if on {
            *at = towards(&all, *at, way);
        }
    }
    let over = all.iter().find(|(_, a)| d.mouse.0 >= a.0 && d.mouse.0 < a.0 + a.2 && d.mouse.1 >= a.1 && d.mouse.1 < a.1 + a.3).map(|s| s.0);
    if let Some(s) = over.filter(|_| d.mouse_moved && age > 0.3 || d.click) {
        *at = s;
    }
    let mut ask = if *at != was { Ask::Sound } else { Ask::Nothing };
    let go = d.enter || d.click && over == Some(*at);

    let open = |n: &Nights, s: Spot| match s {
        Spot::Long(i) => n.long_open(i),
        Spot::Step(i, j) => n.step_open(data, &def.arm[i].step[j].id),
        Spot::Ready(_) => n.tree_open(),
        Spot::Today | Spot::Go(_) => true,
    };
    if go {
        ask = Ask::Sound;
        if open(nights, *at) {
            // From what really counts now, so nothing closed stays switched on unseen.
            let mut n = Night { knows: Default::default(), ..next.clone() };
            match *at {
                Spot::Long(i) => n.long = i,
                Spot::Step(i, j) => {
                    let id = &def.arm[i].step[j].id;
                    if !n.with.remove(id) {
                        n.with.insert(id.clone());
                    }
                }
                Spot::Ready(i) => {
                    let with = &def.ready[i].with;
                    n.with = if nights.is_ready(with, &n) { Default::default() } else { with.iter().cloned().collect() };
                }
                Spot::Today => ask = Ask::Daily,
                Spot::Go(i) => ask = Ask::Run(WEAPONS[i].0),
            }
            nights.chosen = n;
        }
    }
    let next = nights.next(data);

    // The sheet.
    rect(0.0, 0.0, hud.w, hud.h, INK, 0.45);
    let (x, y, w, h) = area(26.0, 24.0, 1868.0, 1032.0);
    hud.block(x + q(10.0), y + q(12.0), w, h, INK, 0.6);
    hud.print.surface("sheet", x, y, w, h, q(90.0), SHEET, 1.0);
    hud.print.picture("tonight", ox + q(62.0), oy + q(40.0), q(124.0), q(124.0), INK, None, 1.0);
    hud.fit("Which night", ox + q(206.0), oy + q(50.0), q(700.0), q(100.0), INK);
    let back = format!("{}   back", if c.on_pad { "Start".into() } else { c.name("menu") });
    let bw = hud.width(&back, 1);
    let b = (ox + q(1836.0) - bw, oy + q(52.0));
    let on_back = d.mouse.0 > b.0 - q(20.0) && d.mouse.0 < b.0 + bw + q(20.0) && d.mouse.1 > b.1 - q(12.0) && d.mouse.1 < b.1 + q(40.0);
    if on_back {
        hud.block(b.0 - q(18.0), b.1 - q(8.0), bw + q(36.0), q(42.0), INK, 1.0);
    }
    hud.write(&back, b.0, b.1, 1, if on_back { SHEET } else { INK });

    // The strings the arms hang on.
    let cord = |x0: f32, y0: f32, x1: f32, y1: f32| {
        stroke(ox + q(x0), oy + q(y0), ox + q(x1), oy + q(y1), q(5.0), INK, 1.0);
        stroke(ox + q(x0), oy + q(y0), ox + q(x1), oy + q(y1), q(2.0), [176, 142, 92], 1.0);
    };
    let col = |i: usize| 70.0 + i as f32 * 294.0;
    cord(1043.0, 352.0, 1043.0, 384.0);
    cord(col(0) + 62.0, 384.0, 1043.0, 384.0);
    for i in 0..def.arm.len() {
        cord(col(i) + 62.0, 384.0, col(i) + 62.0, 470.0 + 142.0 * (def.arm[i].step.len() - 1) as f32);
    }

    for (s, a) in &all {
        let (x, y, w, h) = *a;
        let on = s == at;
        let there = open(nights, *s);
        match *s {
            Spot::Long(i) => {
                let picked = next.long == i;
                let ink = if picked { SHEET } else { INK };
                hud.block(x, y, w, h, INK, if picked { 1.0 } else if on { 0.26 } else { 0.10 });
                let side = h * 0.94;
                shape(hud, ["long_0", "long_1", "long_2"][i], (x + q(6.0), y + h * 0.03, side, side), ink, there);
                let left = x + side + q(4.0);
                if there {
                    hud.fit(&def.names[i], left, y + q(22.0), w - side - q(24.0), q(46.0), ink);
                    hud.write(&format!("{:.0} minutes", def.minutes[i]), left, y + q(78.0), 1, ink);
                    hud.write(&times(nights.kings[i]), left, y + q(110.0), 1, if picked { GOLD } else { BLOOD });
                } else {
                    hud.fit(&format!("{:.0} minutes", def.minutes[i]), left, y + q(22.0), w - side - q(24.0), q(46.0), INK);
                    hud.lines(&format!("Win {} first", def.names[i - 1]), left, y + q(78.0), w - side - q(20.0), INK);
                }
            }
            Spot::Step(i, j) => {
                let step = &def.arm[i].step[j];
                if j == 0 {
                    // The name of the arm on its string.
                    let name = &def.arm[i].name;
                    let t = q(44.0);
                    let wide = hud.print.width(name, t, Face::Title);
                    hud.block(x, y - q(60.0), wide + q(32.0), q(50.0), INK, 1.0);
                    hud.print.write(name, x + q(16.0), y - q(58.0), t, Face::Title, SHEET, 1.0);
                }
                let picked = next.has(&step.id);
                let side = q(124.0);
                if on {
                    hud.block(x, y, w, h, INK, 0.20);
                }
                let tilt = if picked { -2.5 } else { [1.2, -0.8, 0.9][(i + j) % 3] };
                turned(x + side * 0.5, y + side * 0.5, tilt, 1.0, || {
                    hud.block(x + q(2.0), y + q(4.0), side, side, INK, 0.55);
                    hud.block(x, y, side, side, if picked { BLOOD } else if there { LEAF } else { [168, 150, 122] }, 1.0);
                    shape(hud, &step.id, (x + side * 0.06, y + side * 0.06, side * 0.88, side * 0.88), if picked { LEAF } else { INK }, there);
                });
                let left = x + side + q(14.0);
                if there {
                    let y = hud.lines(&step.name, left, y + q(16.0), w - side - q(18.0), if picked { BLOOD } else { INK });
                    if let Some(n) = nights.with.get(&step.id) {
                        hud.write(&times(*n), left, y + q(4.0), 1, [110, 90, 66]);
                    }
                }
            }
            Spot::Today => calendar(hud, (x, y, w, h), k, on, nights, today, &daily, &weapon, data),
            Spot::Ready(i) => {
                let r = &def.ready[i];
                let picked = nights.is_ready(&r.with, &next);
                let paper = if !there { [168, 150, 122] } else { [[226, 196, 104], [214, 128, 122], [150, 170, 184]][i] };
                let up = if on { q(6.0) } else { 0.0 };
                turned(x + w * 0.5, y + h * 0.5, [-1.4, 0.9, -0.6][i], 1.0, || {
                    let y = y - up;
                    hud.block(x + q(5.0), y + q(7.0) + up, w, h, INK, 0.5);
                    hud.print.picture("booklet", x, y, w, h, paper, None, 1.0);
                    if picked {
                        hud.block(x + q(8.0), y + h - q(96.0), w - q(14.0), q(88.0), BLOOD, 1.0);
                    }
                    let side = w * 0.86;
                    shape(hud, ["won", "command", "unmasked"][i], (x + w * 0.10, y + q(12.0), side, side), INK, there);
                    if there {
                        let ink = if picked { LEAF } else { INK };
                        let (a, b) = r.name.split_once(' ').unwrap_or((&r.name, ""));
                        for (n, t) in [a, b].iter().enumerate().filter(|t| !t.1.is_empty()) {
                            let tall = if b.is_empty() { q(46.0) } else { q(38.0) };
                            let wide = hud.print.width(t, tall, Face::Title).min(w - q(30.0));
                            let top = y + h - q(if b.is_empty() { 76.0 } else { 92.0 }) + n as f32 * q(38.0);
                            hud.fit(t, x + (w - wide) * 0.5, top, w - q(30.0), tall, ink);
                        }
                    }
                });
            }
            Spot::Go(_) => {}
        }
    }

    // What the picked one does, and off you go.
    let (x, y, w, h) = area(52.0, 906.0, 1812.0, 130.0);
    hud.block(x, y, w, h, INK, 1.0);
    let (name, text) = said(*at, open(nights, *at), nights, data, today);
    hud.fit(&name, x + q(28.0), y + q(12.0), q(1040.0), q(44.0), GOLD);
    hud.lines(&text, x + q(28.0), y + q(58.0), q(1060.0), PAPER);
    let pay = nights::pays(&next);
    let all_of_it = format!("Tonight: {}{}", summed(data, &next), if pay > 1.0 { format!(". {:.0}% more teeth", (pay - 1.0) * 100.0) } else { String::new() });
    hud.write(&all_of_it, x + q(28.0), y + q(92.0), 1, [176, 160, 132]);
    for (s, (x, y, w, h)) in &all {
        if let Spot::Go(i) = s {
            let on = s == at;
            let ink = if on { INK } else { SHEET };
            hud.block(*x, *y, *w, *h, if on { GOLD } else { [64, 44, 56] }, 1.0);
            // The picture above its name, so a fourth one fits on the paper.
            let side = q(84.0);
            hud.print.picture(WEAPONS[*i].1, x + (w - side) * 0.5, y + q(1.0), side, side, ink, None, 1.0);
            let wide = hud.print.width(WEAPONS[*i].2, q(31.0), Face::Title).min(w - q(12.0));
            hud.fit(WEAPONS[*i].2, x + (w - wide) * 0.5, y + q(81.0), w - q(12.0), q(31.0), ink);
        }
    }
    (ask, d.back || on_back && d.click)
}

/// A picture, or only its shape if it isn't open yet.
fn shape(hud: &Hud, name: &str, (x, y, w, h): Area, ink: Rgb, there: bool) {
    if there {
        hud.print.picture(name, x, y, w, h, ink, None, 1.0);
    } else {
        hud.print.layer(name, true, x, y, w, h, [44, 28, 40], 0.92);
    }
}

/// Name and explanation of whatever is picked.
fn said(at: Spot, open: bool, nights: &Nights, data: &Data, today: i64) -> (String, String) {
    let def = &data.night;
    let closed = |t: &str| ("Not open yet".to_string(), t.to_string());
    match at {
        Spot::Long(i) if !open => closed(&format!("Win {} first. Everybody is stronger in it, bosses most of all.", def.names[i - 1])),
        Spot::Long(0) => (def.names[0].clone(), "Three acts, a boss at the end of each, and the last one is the King. After him you may walk on.".into()),
        Spot::Long(i) => (
            def.names[i].clone(),
            format!("{:.0} minutes until the King. Everybody has {:.0}% more health, and bosses {:.0}% more.", def.minutes[i], (def.tougher[i] - 1.0) * 100.0, (def.tougher[i] * def.bosses[i] - 1.0) * 100.0),
        ),
        Spot::Step(i, j) if !open => closed(&if nights.tree_open() { format!("Win a night with {} first.", def.arm[i].step[j - 1].name) } else { format!("Win {} first.", def.names[2]) }),
        Spot::Step(i, j) => (def.arm[i].step[j].name.clone(), format!("{}.", def.arm[i].step[j].text)),
        Spot::Ready(_) if !open => closed(&format!("Win {} first.", def.names[2])),
        Spot::Ready(i) => (def.ready[i].name.clone(), format!("{}, put together already.", def.ready[i].text)),
        Spot::Today => match nights.days.get(&today) {
            Some(d) => ("The night of the day".into(), format!("Your first try counts: room {}, {}:{:02}{}. Go again as often as you like.", d.rooms, d.seconds / 60, d.seconds % 60, if d.king { ", and the King fell" } else { "" })),
            None => ("The night of the day".into(), "The same for everybody, and only today. Try it as often as you like, the first try counts.".into()),
        },
        Spot::Go(i) => (WEAPONS[i].2.into(), "Start the night with it.".into()),
    }
}

#[allow(clippy::too_many_arguments)]
fn calendar(hud: &Hud, (x, y, w, h): Area, k: f32, on: bool, nights: &Nights, today: i64, daily: &Night, weapon: &str, data: &Data) {
    let q = |v: f32| v * k;
    let (year, month, day) = nights::date(today);
    turned(x + w * 0.5, y + h * 0.5, 0.6, if on { 1.012 } else { 1.0 }, || {
        hud.block(x + q(6.0), y + q(9.0), w, h, INK, 0.55);
        hud.block(x, y, w, h, LEAF, 1.0);
        hud.block(x, y, w, q(58.0), BLOOD, 1.0);
        hud.print.write(MONTHS[month - 1], x + q(20.0), y + q(5.0), q(46.0), Face::Title, LEAF, 1.0);
        let t = year.to_string();
        hud.write(&t, x + w - hud.width(&t, 2) - q(20.0), y + q(8.0), 2, LEAF);
        hud.fit_mid(&day.to_string(), x + q(116.0), y + q(62.0), q(190.0), q(178.0), INK);
        // It is always the same day here.
        let t = "Tuesday";
        hud.write(t, x + q(116.0) - hud.width(t, 1) * 0.5, y + q(236.0), 1, INK);
        let left = x + q(232.0);
        hud.print.picture(weapon, left, y + q(66.0), q(130.0), q(130.0), INK, None, 1.0);
        let name = data.weapons.get(weapon).map_or("", |w| w.name.as_str());
        hud.fit(name, left + q(142.0), y + q(92.0), w - q(390.0), q(44.0), INK);
        hud.write(&format!("{:.0} minutes", data.night.minutes[daily.long]), left + q(142.0), y + q(140.0), 1, INK);
        let names: Vec<&str> = data.night.arm.iter().flat_map(|a| &a.step).filter(|s| daily.has(&s.id)).map(|s| s.name.as_str()).collect();
        for (i, n) in names.iter().enumerate() {
            hud.write(n, left + q(8.0), y + q(196.0 + 27.0 * i as f32), 1, BLOOD);
        }
        // This week.
        let first = today - nights::weekday(today) as i64;
        let each = (w - q(36.0)) / 7.0;
        for i in 0..7 {
            let at = first + i as i64;
            let (bx, by, side) = (x + q(18.0) + i as f32 * each, y + h - q(88.0), each - q(8.0));
            hud.block(bx, by, side, q(74.0), INK, if at == today { 0.9 } else { 0.14 });
            hud.write(WEEK[i], bx + q(9.0), by + q(4.0), 1, if at == today { LEAF } else { INK });
            if let Some(d) = nights.days.get(&at) {
                // A stamp, a little different every day.
                let turn = ((at * 37) % 23) as f32 - 11.0;
                let c = if at == today { [236, 96, 80] } else { BLOOD };
                turned(bx + side * 0.56, by + q(40.0), turn, 1.0, || {
                    let s = q(60.0);
                    let pic = if d.king { "won" } else { "door_mask" };
                    hud.print.picture(pic, bx + side * 0.56 - s * 0.5, by + q(40.0) - s * 0.5, s, s, c, None, 0.95);
                });
            }
        }
    });
}
