//! The feel lab and the picture lab: effects with several versions each, and what you think of them.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use toml::{Table, Value};

pub struct Effect {
    pub id: String,
    /// The page of the menu it's on: "feel", "picture" or "sound". The last one is a group in data/feel.toml.
    pub lab: &'static str,
    pub name: String,
    pub about: String,
    order: i64,
    pub options: Vec<(String, Table)>,
    pub pick: usize,
    default: usize,
    /// Decided for good. It isn't in the menu any more, only in the console and the file.
    pub settled: bool,
    pub verdict: Verdict,
}

#[derive(Clone, Copy, Default, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    #[default]
    None,
    Like,
    Maybe,
    No,
}

/// What is remembered between sessions, in save/settings.toml. What a file doesn't say is as in `default`.
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// How fast the mouse turns you, in percent as in Fortnite: the same number there and here turns you the same.
    pub mouse: f32,
    /// How it was called before, when 1 was what is 9% now.
    #[serde(rename = "sensitivity", skip_serializing)]
    pub old_mouse: Option<f32>,
    pub stick: f32,
    pub fov: f32,
    pub volume: f32,
    pub music: f32,
    pub effects: f32,
    pub overlay: bool,
    pub ghost: bool,
    pub vsync: bool,
    pub invert: bool,
    /// Explanations that stop the game were turned off, and which ones were already seen.
    pub no_tips: bool,
    pub seen: Vec<String>,
    /// Every night can be chosen, without winning the one before.
    pub all_open: bool,
    /// What the button for the candle does: "burst", "toggle", "once" or "hold". Older files have a `burns`, which nobody
    /// had chosen, so it isn't read any more.
    #[serde(rename = "candle")]
    pub burns: String,
    /// What you went out with last.
    pub weapon: String,
    /// The second attack chosen for each weapon.
    pub seconds: BTreeMap<String, String>,
    /// What there is to choose: the weapon, its name, and the attacks.
    #[serde(skip)]
    pub choices: Vec<(String, String, Vec<String>)>,
    pub feel: BTreeMap<String, (String, Verdict)>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            mouse: 9.0,
            old_mouse: None,
            stick: 1.0,
            fov: 0.0,
            volume: 0.6,
            music: 1.0,
            effects: 1.0,
            overlay: true,
            ghost: true,
            vsync: false,
            invert: false,
            no_tips: false,
            seen: vec![],
            all_open: false,
            burns: "burst".into(),
            weapon: "whip".into(),
            seconds: BTreeMap::new(),
            choices: vec![],
            feel: BTreeMap::new(),
        }
    }
}

/// Writes something that has to survive: beside the old file first, and then in its place. If the computer goes off in
/// the middle, one of the two is whole.
pub fn keep(file: &Path, text: &str) {
    let _ = std::fs::create_dir_all(file.parent().unwrap_or(file));
    let new = file.with_extension("new");
    if std::fs::write(&new, text).is_ok() {
        let _ = std::fs::rename(&new, file);
    }
}

impl Settings {
    pub fn load(root: &Path) -> Settings {
        let (file, good) = (root.join("save/settings.toml"), root.join("save/settings.good.toml"));
        // An empty one was lost while it was written. No mouse speed at all can't be chosen, so that one was lost too.
        let read = |f: &Path| {
            let text = std::fs::read_to_string(f).map_err(|e| e.to_string())?;
            let mut set: Settings = toml::from_str(&text).map_err(|e| e.to_string())?;
            if let Some(old) = set.old_mouse.take() {
                set.mouse = (old * 90.0).round() / 10.0;
            }
            if text.trim().is_empty() || set.mouse <= 0.0 || set.stick <= 0.0 { Err("it's empty".to_string()) } else { Ok((set, text)) }
        };
        match read(&file) {
            Ok((set, text)) => {
                keep(&good, &text);
                set
            }
            Err(_) if !file.exists() => Settings::default(),
            Err(e) => {
                // It's kept aside instead of being overwritten.
                eprintln!("save/settings.toml: {e}. Going back to the last good settings");
                let _ = std::fs::rename(&file, root.join("save/settings.broken.toml"));
                read(&good).map_or_else(|_| Settings::default(), |s| s.0)
            }
        }
    }
    pub fn save(&self, root: &Path) {
        if let Ok(t) = toml::to_string(self) {
            keep(&root.join("save/settings.toml"), &t);
        }
    }
}

pub struct Feel {
    pub list: Vec<Effect>,
    /// What is decided and can't be picked any more, by the same names.
    fixed: Table,
    /// What the weather adds right now, see weather.rs.
    pub sky: crate::weather::Sky,
}

impl Effect {
    pub fn is_default(&self) -> bool {
        self.pick == self.default
    }
}

impl Feel {
    pub fn load(raw: &Table, kept: &Settings) -> Result<Feel, String> {
        let mut list = vec![];
        let mut all = vec![];
        let mut fixed = Table::new();
        for lab in ["feel", "picture"] {
            let t = raw.get(lab).and_then(|f| f.as_table()).ok_or(format!("data/{lab}.toml is missing"))?;
            fixed.extend(t.get("fixed").and_then(Value::as_table).cloned().unwrap_or_default());
            all.extend(t.iter().filter(|e| e.1.is_table() && e.0 != "fixed").map(|(id, v)| (lab, id, v)));
        }
        for (lab, id, v) in all {
            let word = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
            let mut options: Vec<(String, Table)> = v
                .get("options")
                .and_then(Value::as_table)
                .ok_or(format!("{lab}: {id} has no options"))?
                .iter()
                .filter_map(|(k, o)| Some((k.clone(), o.as_table()?.clone())))
                .collect();
            // The number in front only sets the order.
            options.sort_by(|a, b| a.0.cmp(&b.0));
            for o in &mut options {
                if let Some((n, rest)) = o.0.split_once('_')
                    && n.parse::<u32>().is_ok()
                {
                    o.0 = rest.to_string();
                }
            }
            let find = |name: &str| options.iter().position(|o| o.0 == name);
            let default = find(&word("pick")).ok_or(format!("{lab}: {id} picks \"{}\", which isn't an option", word("pick")))?;
            let (pick, verdict) = kept
                .feel
                .get(id)
                .map_or((default, Verdict::None), |(n, v)| (find(n).unwrap_or(default), *v));
            list.push(Effect {
                id: id.clone(),
                lab: if word("group") == "Sound" { "sound" } else { lab },
                name: word("name"),
                about: word("about"),
                order: v.get("order").and_then(Value::as_integer).unwrap_or(999),
                options,
                pick,
                default,
                settled: v.get("settled").and_then(Value::as_bool).unwrap_or(false),
                verdict,
            });
        }
        list.sort_by_key(|e| e.order);
        Ok(Feel { list, fixed, sky: Default::default() })
    }

    pub fn keep(&self, s: &mut Settings) {
        s.feel = self
            .list
            .iter()
            .filter(|e| e.pick != e.default || e.verdict != Verdict::None)
            .map(|e| (e.id.clone(), (e.options[e.pick].0.clone(), e.verdict)))
            .collect();
    }

    fn value(&self, id: &str, key: &str) -> Option<&Value> {
        match self.list.iter().find(|e| e.id == id) {
            Some(e) => e.options[e.pick].1.get(key),
            None => self.fixed.get(id)?.get(key),
        }
    }

    /// One number of the version that is on. 0 if there is no such number.
    pub fn get(&self, id: &str, key: &str) -> f32 {
        let picked = match self.value(id, key) {
            Some(Value::Float(f)) => *f as f32,
            Some(Value::Integer(i)) => *i as f32,
            _ => 0.0,
        };
        match self.sky.add(id, key) {
            0.0 => picked,
            more => (picked + more).max(0.0),
        }
    }

    /// A word of the version that is on.
    pub fn word(&self, id: &str, key: &str) -> &str {
        self.value(id, key).and_then(Value::as_str).unwrap_or_default()
    }

    pub fn change(&mut self, i: usize, by: i32) {
        let n = self.list[i].options.len() as i32;
        self.pick(i, (self.list[i].pick as i32 + by).rem_euclid(n) as usize);
    }

    /// Picks a version. One with a `set` also picks versions of others.
    pub fn pick(&mut self, i: usize, to: usize) {
        self.list[i].pick = to;
        let sets = |o: &Table| o.get("set").and_then(Value::as_table).cloned();
        if let Some(set) = sets(&self.list[i].options[to].1) {
            for (id, name) in &set {
                if let Some(e) = self.list.iter_mut().find(|e| e.id == *id)
                    && let Some(at) = e.options.iter().position(|o| Some(o.0.as_str()) == name.as_str())
                {
                    e.pick = at;
                }
            }
            return;
        }
        // Changing one thing may leave the ready-made look, or arrive at another one.
        let now: Vec<(String, String)> = self.list.iter().map(|e| (e.id.clone(), e.options[e.pick].0.clone())).collect();
        let same = |o: &(String, Table)| {
            sets(&o.1).is_some_and(|s| s.iter().all(|(id, name)| now.iter().any(|n| n.0 == *id && Some(n.1.as_str()) == name.as_str())))
        };
        for k in 0..self.list.len() {
            let e = &mut self.list[k];
            if k != i && e.options.iter().any(|o| o.1.contains_key("set")) {
                e.pick = e.options.iter().position(same).unwrap_or(e.options.len() - 1);
            }
        }
    }

    /// Text to paste back into the conversation.
    pub fn report(&self, changed: &[String], extra: &[String]) -> String {
        let mut s = String::from("GAME REPORT\n");
        for (v, title) in [
            (Verdict::Like, "Like"),
            (Verdict::Maybe, "Maybe"),
            (Verdict::No, "Don't like any version"),
            (Verdict::None, "No opinion, left on"),
        ] {
            let mine: Vec<_> = self.list.iter().filter(|e| e.verdict == v).collect();
            if mine.is_empty() {
                continue;
            }
            s += &format!("\n{title}\n");
            for e in mine {
                s += &format!("- {}: {}\n", e.name, e.options[e.pick].0);
            }
        }
        if !changed.is_empty() {
            s += "\nNumbers I changed\n";
            for c in changed {
                s += &format!("- {c}\n");
            }
        }
        if !extra.is_empty() {
            s += "\nPlayed\n";
            for c in extra {
                s += &format!("- {c}\n");
            }
        }
        s + "\nNotes:\n"
    }
}

/// Which numbers differ between two versions of the data, as "movement.jump.speed: 9 -> 10".
pub fn differences(old: &Table, new: &Table, path: &str, out: &mut Vec<String>) {
    for (k, n) in new {
        let p = if path.is_empty() { k.clone() } else { format!("{path}.{k}") };
        match (old.get(k), n) {
            (Some(Value::Table(a)), Value::Table(b)) => differences(a, b, &p, out),
            (Some(a), b) if a == b => {}
            (Some(a), b) => out.push(format!("{p}: {a} -> {b}")),
            (None, b) => out.push(format!("{p}: new, {b}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lost_file_never_turns_everything_off() {
        let root = std::env::temp_dir().join(format!("fps-settings-{}", std::process::id()));
        let file = root.join("save/settings.toml");
        let _ = std::fs::remove_dir_all(&root);
        assert!(Settings::load(&root).volume > 0.0, "nothing there yet");
        let mine = Settings { mouse: 6.4, volume: 0.3, ..Default::default() };
        mine.save(&root);
        assert_eq!(Settings::load(&root).mouse, 6.4);
        // The computer went off, or an older game wrote zeros over it.
        for bad in ["", "sensitivity = 0.0\nvolume = 0.0\n", "mouse = 0.0\nvolume = 0.0\n", "mouse = "] {
            std::fs::write(&file, bad).unwrap();
            let s = Settings::load(&root);
            assert_eq!((s.mouse, s.volume), (6.4, 0.3), "{bad:?}");
            s.save(&root);
        }
        // Something it doesn't say is as in a new game. One from before the percent turns you as fast as it did.
        std::fs::write(&file, "sensitivity = 2.0\n").unwrap();
        let s = Settings::load(&root);
        assert!(s.mouse == 18.0 && s.volume > 0.0 && s.overlay && s.stick == 1.0);
        let _ = std::fs::remove_dir_all(&root);
    }
}
