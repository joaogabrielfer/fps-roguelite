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
    /// Which way the left stick was pushed last frame.
    pushed: (i32, i32),
    /// One step in a menu, from the arrows of the pad or a push of the stick: right and down are 1.
    pub nudge: (i32, i32),
    pub mouse_scale: f32,
    pub stick: Stick,
    /// Whether the last thing touched was a controller.
    pub on_pad: bool,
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
            if self.hit(a) {
                self.waiting |= b;
            }
        }
    }

    pub fn held(&self, a: &str) -> bool {
        self.held.get(a).copied().unwrap_or(false)
    }
    pub fn hit(&self, a: &str) -> bool {
        self.hit.get(a).copied().unwrap_or(false)
    }

    /// Buttons for the next tick of the rules.
    pub fn buttons(&mut self) -> u8 {
        let down = ACTIONS.iter().filter(|(a, _)| self.held(a)).fold(0, |m, (_, b)| m | b);
        down | std::mem::take(&mut self.waiting)
    }
    /// Forgets presses made in a menu.
    pub fn forget(&mut self) {
        self.waiting = 0;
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
