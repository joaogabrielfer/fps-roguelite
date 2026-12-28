//! Keyboard, mouse and controller, turned into the same `Input` for the rules.

use raylib::ffi;
use sim::Input;
use std::collections::BTreeMap;
use toml::{Table, Value};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Button {
    Key(i32),
    Mouse(i32),
    Pad(i32),
    /// A trigger, which is an axis.
    Trigger(i32),
}

pub struct Controls {
    keys: BTreeMap<String, Vec<Button>>,
    held: BTreeMap<String, bool>,
    hit: BTreeMap<String, bool>,
    /// Presses the rules haven't seen yet. A tap shorter than a frame must still count.
    waiting: u8,
    /// Buttons that are down, and the rules know it.
    known: u8,
    /// Buttons that were pressed in a menu. They don't count until you let go of them.
    spent: u8,
    /// Which way the left stick was pushed last frame.
    pushed: (i32, i32),
    /// One step in a menu, from the arrows of the pad or a push of the stick: right and down are 1.
    pub nudge: (i32, i32),
    pub mouse_scale: f32,
    pub stick: Stick,
    /// Whether the last thing touched was a controller.
    pub on_pad: bool,
    /// What the button for the candle does, from the settings.
    pub burns: Burns,
    kept: Kept,
}

pub struct Stick {
    dead: f32,
    curve: f32,
    pub turn: f32,
    pub tilt: f32,
    pub slow_near: f32,
    pub slow_angle: f32,
}

const ACTIONS: [(&str, u8); 8] = [
    ("jump", Input::JUMP),
    ("slide", Input::SLIDE),
    ("attack", Input::ATTACK),
    ("second", Input::SECOND),
    ("reload", Input::RELOAD),
    ("gear", Input::GEAR),
    ("gear2", Input::GEAR2),
    ("burn", Input::BURN),
];

fn key_code(n: &str) -> Option<Button> {
    let named = |n: &str| {
        Some(match n {
            "SPACE" => 32,
            "ESCAPE" => 256,
            "ENTER" => 257,
            "TAB" => 258,
            "BACKSPACE" => 259,
            // The one left of 1. On a Brazilian keyboard that is the apostrophe.
            "GRAVE" => 96,
            "RIGHT" => 262,
            "LEFT" => 263,
            "DOWN" => 264,
            "UP" => 265,
            "CAPS_LOCK" => 280,
            "LEFT_SHIFT" => 340,
            "LEFT_CONTROL" => 341,
            "LEFT_ALT" => 342,
            "RIGHT_SHIFT" => 344,
            "RIGHT_CONTROL" => 345,
            "RIGHT_ALT" => 346,
            _ => return None,
        })
    };
    let mouse = ["MOUSE_LEFT", "MOUSE_RIGHT", "MOUSE_MIDDLE", "MOUSE_SIDE", "MOUSE_EXTRA"];
    if let Some(i) = mouse.iter().position(|m| *m == n) {
        return Some(Button::Mouse(i as i32));
    }
    if n.len() == 1 && n.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()) {
        return Some(Button::Key(n.as_bytes()[0] as i32));
    }
    if let Some(i) = n.strip_prefix('F').and_then(|i| i.parse::<i32>().ok()).filter(|i| (1..=12).contains(i)) {
        return Some(Button::Key(289 + i));
    }
    let digits = ["ZERO", "ONE", "TWO", "THREE", "FOUR", "FIVE", "SIX", "SEVEN", "EIGHT", "NINE"];
    if let Some(i) = digits.iter().position(|d| *d == n) {
        return Some(Button::Key(48 + i as i32));
    }
    named(n).map(Button::Key)
}

fn pad_code(n: &str) -> Option<Button> {
    let names = ["UP", "RIGHT", "DOWN", "LEFT", "Y", "B", "A", "X", "LB", "", "RB", "", "VIEW", "GUIDE", "START", "L3", "R3"];
    match n {
        "LT" => Some(Button::Trigger(4)),
        "RT" => Some(Button::Trigger(5)),
        _ => names.iter().position(|x| *x == n && !n.is_empty()).map(|i| Button::Pad(i as i32 + 1)),
    }
}

/// What the button for burning the candle does.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Burns {
    /// Every press burns it for a moment, and the presses add up.
    #[default]
    Burst,
    /// Press it and it burns, press it again and it stops.
    Toggle,
    /// Press it once and it burns for a few seconds.
    Once,
    Hold,
}
impl Burns {
    pub const ALL: [(Burns, &str, &str); 4] =
        [(Burns::Burst, "burst", "short bursts"), (Burns::Toggle, "toggle", "press on, press off"), (Burns::Once, "once", "press once, 4 seconds"), (Burns::Hold, "hold", "hold it")];
    pub fn of(name: &str) -> Burns {
        Burns::ALL.iter().find(|b| b.1 == name).map_or(Burns::Burst, |b| b.0)
    }
}
/// How long it burns when one press is enough.
const ONCE: f32 = 4.0;
/// How long it burns for one press when presses add up, and the most that can be waiting.
const BURST: f32 = 1.0;
const MOST: f32 = 5.0;

/// Keeps the button down for you. The rules only know a button that is held.
#[derive(Default)]
struct Kept {
    on: bool,
    was: bool,
    /// The press that ended it doesn't count for anything else.
    spent: bool,
    burned: bool,
    age: f32,
    down: f32,
    /// Seconds that are paid for.
    left: f32,
    /// This press made it longer.
    fed: bool,
    /// Ticks to let the rules see the button up, so they see the new press.
    skip: u8,
    /// The rules still burn through that short gap.
    pulse: bool,
}
impl Kept {
    /// One tick of the rules. `raw` is the real button, `tap` how short a press has to be to mean something else.
    fn step(&mut self, raw: bool, how: Burns, burning: bool, tap: f32) -> bool {
        let pressed = raw && !self.was;
        self.was = raw;
        if how == Burns::Hold {
            *self = Kept { was: raw, ..Kept::default() };
            return raw;
        }
        let burning = burning || self.pulse;
        self.pulse = false;
        self.fed = false;
        self.down = if pressed { 0.0 } else if raw { self.down + sim::DT } else { self.down };
        if pressed && how == Burns::Burst && self.on {
            self.left = (self.left + BURST).min(MOST);
            self.fed = burning;
            if burning {
                self.skip = 1;
                self.pulse = true;
            }
        } else if pressed {
            (self.on, self.spent) = (!self.on, self.on);
            (self.age, self.burned, self.left) = (0.0, false, BURST);
        }
        self.spent &= raw;
        if self.on {
            self.age += sim::DT;
            self.burned |= burning;
            // The time that was paid for begins with the fire.
            self.left -= if burning { sim::DT } else { 0.0 };
            // It went out by itself, or it never began. Or that was the short press for putting it out.
            let gone = if self.burned { !burning } else { self.age > 0.4 };
            if gone || (!raw && self.down < tap && !self.burned) || (how == Burns::Once && self.age > ONCE) || (how == Burns::Burst && self.left <= 0.0) {
                self.on = false;
            }
        }
        if self.skip > 0 {
            self.skip -= 1;
            return false;
        }
        self.on && !self.spent
    }
}

/// Holding a key to end a short film. A press alone does nothing, and what was down before it began doesn't count.
#[derive(Default)]
pub struct Skip {
    pub part: f32,
    free: bool,
    /// Seconds since you pressed anything for it, to show how it works.
    since: Option<f32>,
}
impl Skip {
    /// True once it was held long enough. `film` is whether there is one at all.
    pub fn step(&mut self, film: bool, down: bool, hold: f32, dt: f32) -> bool {
        if !film {
            *self = Skip::default();
            return false;
        }
        self.free |= !down;
        self.part = if down && self.free { (self.part + dt / hold.max(0.01)).min(1.0) } else { 0.0 };
        self.since = if down { Some(0.0) } else { self.since.map(|s| s + dt) };
        self.part >= 1.0
    }
    /// How strongly the note about it shows.
    pub fn shows(&self) -> f32 {
        self.since.map_or(0.0, |s| ((1.4 - s) / 0.3).clamp(0.0, 1.0))
    }
}

impl Controls {
    pub fn load(raw: &Table) -> Result<Controls, String> {
        let t = raw.get("controls").and_then(Value::as_table).ok_or("data/controls.toml is missing")?;
        let mut keys: BTreeMap<String, Vec<Button>> = BTreeMap::new();
        for (part, find) in [("keys", key_code as fn(&str) -> Option<Button>), ("pad", pad_code)] {
            for (action, list) in t.get(part).and_then(Value::as_table).into_iter().flatten() {
                for n in list.as_array().into_iter().flatten().filter_map(Value::as_str) {
                    let b = find(n).ok_or(format!("controls: {part}.{action}: there is no button \"{n}\""))?;
                    keys.entry(action.clone()).or_default().push(b);
                }
            }
        }
        let num = |p: &str, k: &str, d: f32| {
            t.get(p).and_then(|p| p.get(k)).and_then(Value::as_float).map_or(d, |v| v as f32)
        };
        Ok(Controls {
            keys,
            held: BTreeMap::new(),
            hit: BTreeMap::new(),
            waiting: 0,
            known: 0,
            spent: 0,
            pushed: (0, 0),
            nudge: (0, 0),
            mouse_scale: num("mouse", "degrees_per_dot", 0.005555),
            stick: Stick {
                dead: num("stick", "dead", 0.14),
                curve: num("stick", "curve", 1.8),
                turn: num("stick", "turn", 260.0),
                tilt: num("stick", "tilt", 170.0),
                slow_near: num("stick", "slow_near", 0.55),
                slow_angle: num("stick", "slow_angle", 5.0),
            },
            on_pad: false,
            burns: Burns::default(),
            kept: Kept::default(),
        })
    }

    /// Reads all buttons once per frame.
    pub fn poll(&mut self) {
        let pad = unsafe { ffi::IsGamepadAvailable(0) };
        for (action, list) in &self.keys {
            let was = self.held.get(action).copied().unwrap_or(false);
            let (mut down, mut tapped) = (false, false);
            for b in list {
                let (d, t) = unsafe {
                    match *b {
                        Button::Key(k) => (ffi::IsKeyDown(k), ffi::IsKeyPressed(k)),
                        Button::Mouse(k) => (ffi::IsMouseButtonDown(k), ffi::IsMouseButtonPressed(k)),
                        Button::Pad(k) if pad => (ffi::IsGamepadButtonDown(0, k), ffi::IsGamepadButtonPressed(0, k)),
                        Button::Trigger(a) if pad => (ffi::GetGamepadAxisMovement(0, a) > if was { -0.6 } else { -0.4 }, false),
                        _ => (false, false),
                    }
                };
                if d || t {
                    self.on_pad = matches!(b, Button::Pad(_) | Button::Trigger(_));
                }
                down |= d;
                tapped |= t;
            }
            self.hit.insert(action.clone(), tapped || (down && !was));
            self.held.insert(action.clone(), down);
        }
        let (sx, sy) = self.stick(0, 1.0);
        let way = |v: f32, was: i32| if v.abs() > if was != 0 { 0.35 } else { 0.6 } { v.signum() as i32 } else { 0 };
        let now = (way(sx, self.pushed.0), way(sy, self.pushed.1));
        let new = |a: i32, b: i32| if a != b { a } else { 0 };
        self.nudge = (new(now.0, self.pushed.0), new(now.1, self.pushed.1));
        self.pushed = now;
        if pad {
            let hit = |k: i32| unsafe { ffi::IsGamepadButtonPressed(0, k) } as i32;
            self.nudge.0 += hit(2) - hit(4);
            self.nudge.1 += hit(3) - hit(1);
            self.on_pad |= self.nudge != (0, 0);
        }
        self.nudge = (self.nudge.0.clamp(-1, 1), self.nudge.1.clamp(-1, 1));
        for (a, b) in ACTIONS {
            let (hit, held) = (self.hit(a), self.held(a));
            self.button(b, hit, held);
        }
    }
    /// What one button did since the last frame.
    fn button(&mut self, b: u8, hit: bool, held: bool) {
        if hit || !held {
            (self.known, self.spent) = (self.known & !b, self.spent & !b);
        }
        if hit {
            self.waiting |= b;
        }
    }
    fn down(&self) -> u8 {
        ACTIONS.iter().filter(|(a, _)| self.held(a)).fold(0, |m, (_, b)| m | b)
    }

    pub fn held(&self, a: &str) -> bool {
        self.held.get(a).copied().unwrap_or(false)
    }
    /// Whether you hold what ends a short film.
    pub fn skips(&self) -> bool {
        self.held("jump") || self.held("menu")
    }
    pub fn hit(&self, a: &str) -> bool {
        self.hit.get(a).copied().unwrap_or(false)
    }

    /// What counts right now: what is down and wasn't pressed in a menu, and presses that are already over.
    fn give(&mut self) -> u8 {
        let down = self.down() & !self.spent;
        self.known |= down;
        down | std::mem::take(&mut self.waiting)
    }
    /// Buttons for the next tick of the rules.
    pub fn buttons(&mut self, sim: &sim::Sim) -> u8 {
        let down = self.give();
        let run = sim.run.as_ref();
        let tap = if run.is_some_and(|r| r.item("snuffer")) { sim.data.run.burn.tap } else { 0.0 };
        let burns = self.kept.step(down & Input::BURN != 0, self.burns, run.is_some_and(|r| r.flame.burning), tap);
        if burns { down | Input::BURN } else { down & !Input::BURN }
    }
    /// When every press adds a bit: how much is left, 0 to 1, and whether this press made it longer.
    pub fn fuel(&mut self) -> Option<(f32, bool)> {
        (self.burns == Burns::Burst && self.kept.on).then(|| (self.kept.left / MOST, std::mem::take(&mut self.kept.fed)))
    }
    /// Forgets presses made in a menu, also the one that is still down. What you held before the menu goes on.
    pub fn forget(&mut self) {
        self.waiting = 0;
        self.spent |= self.down() & !self.known;
    }
    /// A new night begins: nothing that is down now counts.
    pub fn fresh(&mut self) {
        self.known = 0;
        self.forget();
    }

    pub fn walk(&self) -> (f32, f32) {
        let k = |a: &str, b: &str| self.held(a) as i32 as f32 - self.held(b) as i32 as f32;
        let (sx, sy) = self.stick(0, 1.0);
        ((k("right", "left") + sx).clamp(-1.0, 1.0), (k("forward", "back") - sy).clamp(-1.0, 1.0))
    }

    /// The right stick, with the curve already applied.
    pub fn look(&self) -> (f32, f32) {
        self.stick(2, self.stick.curve)
    }

    fn stick(&self, axis: i32, curve: f32) -> (f32, f32) {
        let (x, y) = unsafe {
            if !ffi::IsGamepadAvailable(0) {
                return (0.0, 0.0);
            }
            (ffi::GetGamepadAxisMovement(0, axis), ffi::GetGamepadAxisMovement(0, axis + 1))
        };
        let l = x.hypot(y);
        if l <= self.stick.dead {
            return (0.0, 0.0);
        }
        let k = ((l - self.stick.dead) / (1.0 - self.stick.dead)).min(1.0).powf(curve) / l;
        (x * k, y * k)
    }

    /// The name of the button for an action, for the kind of controls in use.
    pub fn name(&self, a: &str) -> String {
        let list = self.keys.get(a);
        let pick = list.and_then(|l| {
            l.iter().find(|b| matches!(b, Button::Pad(_) | Button::Trigger(_)) == self.on_pad).or(l.first())
        });
        self.called(pick)
    }
    /// All of them, if there is more than one.
    pub fn names(&self, a: &str) -> String {
        let all: Vec<String> = self.keys.get(a).into_iter().flatten().filter(|b| matches!(b, Button::Pad(_) | Button::Trigger(_)) == self.on_pad).map(|b| self.called(Some(b))).collect();
        if all.is_empty() { self.name(a) } else { all.join(" or ") }
    }
    fn called(&self, pick: Option<&Button>) -> String {
        match pick {
            Some(Button::Key(k @ 48..=90)) => ((*k as u8) as char).to_string(),
            Some(Button::Key(k @ 290..=301)) => format!("F{}", k - 289),
            Some(Button::Key(k)) => match k {
                32 => "Space",
                256 => "Esc",
                258 => "Tab",
                96 => "' or `",
                340 => "Shift",
                341 => "Ctrl",
                257 => "Enter",
                262..=265 => "Arrows",
                _ => "key",
            }
            .into(),
            Some(Button::Mouse(b)) => ["Left click", "Right click", "Middle click"].get(*b as usize).unwrap_or(&"Mouse").to_string(),
            Some(Button::Trigger(a)) => if *a == 4 { "LT" } else { "RT" }.into(),
            Some(Button::Pad(b)) => ["Up", "Right", "Down", "Left", "Y", "B", "A", "X", "LB", "", "RB", "", "View", "", "Start", "L3", "R3"]
                [*b as usize - 1]
                .into(),
            None => "-".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Presses given as (from, to) in seconds, and the times at which it began and stopped to burn.
    fn play(how: Burns, tap: f32, presses: &[(f32, f32)], dies: f32) -> Vec<(f32, bool)> {
        let (mut k, mut burning, mut out) = (Kept::default(), false, vec![]);
        for i in 0..(8.0 / sim::DT) as u32 {
            let t = i as f32 * sim::DT;
            let raw = presses.iter().any(|p| t >= p.0 && t < p.1);
            let now = k.step(raw, how, burning, tap) && t < dies;
            // The rules keep burning through the short gap that lets them see a new press.
            let after = now || k.pulse;
            if after != burning {
                out.push(((t * 10.0).round() / 10.0, after));
            }
            burning = after;
        }
        out
    }

    /// One frame: whether the button for attacking went down, and whether it is down.
    fn frame(k: &mut Controls, hit: bool, held: bool) {
        k.held.insert("attack".into(), held);
        k.button(Input::ATTACK, hit, held);
    }

    #[test]
    fn a_click_in_a_menu_doesnt_attack() {
        let raw = "[controls]\nkeys = { attack = [\"MOUSE_LEFT\"] }".parse().unwrap();
        let mut k = Controls::load(&raw).unwrap();
        // You click a card and keep the button down while the room begins.
        frame(&mut k, true, true);
        k.forget();
        for _ in 0..30 {
            frame(&mut k, false, true);
            assert_eq!(k.give(), 0);
        }
        // Let go and press again: that's an attack, for as long as you hold it.
        frame(&mut k, false, false);
        assert_eq!(k.give(), 0);
        frame(&mut k, true, true);
        assert_eq!((k.give(), k.give()), (Input::ATTACK, Input::ATTACK));
        // A card comes while you're attacking, and you take it with a number key: the attack goes on.
        k.forget();
        frame(&mut k, false, true);
        assert_eq!(k.give(), Input::ATTACK);
        // A new night begins with nothing.
        k.fresh();
        frame(&mut k, false, true);
        assert_eq!(k.give(), 0);
        // A tap that is shorter than a frame still counts.
        frame(&mut k, true, false);
        assert_eq!((k.give(), k.give()), (Input::ATTACK, 0));
    }

    #[test]
    fn one_press_burns_the_candle_and_the_next_one_stops_it() {
        assert_eq!(play(Burns::Toggle, 0.0, &[(1.0, 1.1), (3.0, 3.2)], 9.0), [(1.0, true), (3.0, false)]);
        // Held for long it's the same: only the press counts.
        assert_eq!(play(Burns::Toggle, 0.0, &[(1.0, 2.5), (3.0, 5.0)], 9.0), [(1.0, true), (3.0, false)]);
        assert_eq!(play(Burns::Once, 0.0, &[(1.0, 1.1)], 9.0), [(1.0, true), (5.0, false)]);
        assert_eq!(play(Burns::Once, 0.0, &[(1.0, 1.1), (2.0, 2.1)], 9.0), [(1.0, true), (2.0, false)]);
        assert_eq!(play(Burns::Hold, 0.0, &[(1.0, 2.0)], 9.0), [(1.0, true), (2.0, false)]);
    }

    #[test]
    fn every_press_burns_it_a_bit_longer() {
        let tenth = |t: f32| (t * 10.0).round() / 10.0;
        let goes = |presses: &[(f32, f32)]| play(Burns::Burst, 0.0, presses, 9.0);
        let one = [(1.0, true), (tenth(1.0 + BURST), false)];
        assert_eq!(goes(&[(1.0, 1.1)]), one);
        // Holding it isn't more than one press.
        assert_eq!(goes(&[(1.0, 4.0)]), one);
        assert_eq!(goes(&[(1.0, 1.1), (1.3, 1.4), (2.0, 2.1)]), [(1.0, true), (tenth(1.0 + BURST * 3.0), false)]);
        // After it went out it's a new one.
        assert_eq!(goes(&[(1.0, 1.1), (3.0, 3.1)]), [one[0], one[1], (3.0, true), (tenth(3.0 + BURST), false)]);
        // Ten presses in a second never pay for more than the most.
        let many: Vec<(f32, f32)> = (0..10).map(|i| (1.0 + i as f32 * 0.1, 1.05 + i as f32 * 0.1)).collect();
        let last = goes(&many);
        assert!(last.len() == 2 && last[1].0 <= 2.0 + MOST, "{last:?}");
        // With the thing that puts it out, a short press still puts it out.
        let mut k = Kept::default();
        assert!(k.step(true, Burns::Burst, false, 0.16));
        assert!(!k.step(false, Burns::Burst, false, 0.16));
    }

    #[test]
    fn a_candle_that_ran_out_needs_a_new_press() {
        // It goes out at 4 seconds. The press after that is a new start, not an end.
        let mut k = Kept::default();
        assert!(k.step(true, Burns::Toggle, false, 0.0) && k.step(false, Burns::Toggle, true, 0.0));
        assert!(!k.step(false, Burns::Toggle, false, 0.0));
        assert!(k.step(true, Burns::Toggle, false, 0.0));
        // With the thing that puts it out, a short press only puts it out.
        let mut k = Kept::default();
        assert!(k.step(true, Burns::Toggle, false, 0.16));
        assert!(!k.step(false, Burns::Toggle, false, 0.16));
    }
}
