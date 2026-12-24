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

/// What is remembered between sessions, in save/settings.toml.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub sensitivity: f32,
    pub stick: f32,
    pub fov: f32,
    pub volume: f32,
    #[serde(default = "full")]
    pub music: f32,
    #[serde(default = "full")]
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
    /// The second attack chosen for each weapon.
    pub seconds: BTreeMap<String, String>,
    /// What there is to choose: the weapon, its name, and the attacks.
    #[serde(skip)]
    pub choices: Vec<(String, String, Vec<String>)>,
    pub feel: BTreeMap<String, (String, Verdict)>,
}

fn full() -> f32 {
    1.0
}

impl Settings {
    pub fn load(root: &Path) -> Settings {
        let fresh = Settings {
            sensitivity: 1.0,
            stick: 1.0,
            volume: 0.6,
            music: 1.0,
            effects: 1.0,
            overlay: true,
            ghost: true,
            ..Default::default()
        };
        let Ok(text) = std::fs::read_to_string(root.join("save/settings.toml")) else { return fresh };
        // A settings file that can't be read is kept aside instead of being overwritten.
        toml::from_str(&text).unwrap_or_else(|e| {
            eprintln!("save/settings.toml: {e}. Starting with fresh settings");
            let _ = std::fs::rename(root.join("save/settings.toml"), root.join("save/settings.broken.toml"));
            fresh
        })
    }
    pub fn save(&self, root: &Path) {
        let _ = std::fs::create_dir_all(root.join("save"));
        if let Ok(t) = toml::to_string(self) {
            let _ = std::fs::write(root.join("save/settings.toml"), t);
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
