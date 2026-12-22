//! The feel lab: camera, weapon and hit effects with several versions each, and what you think of them.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use toml::{Table, Value};

pub struct Effect {
    pub id: String,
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
    pub lines: i32,
    pub volume: f32,
    pub overlay: bool,
    pub ghost: bool,
    pub vsync: bool,
    pub invert: bool,
    pub feel: BTreeMap<String, (String, Verdict)>,
}

impl Settings {
    pub fn load(root: &Path) -> Settings {
        let fresh = Settings {
            sensitivity: 1.0,
            stick: 1.0,
            volume: 0.6,
            overlay: true,
            ghost: true,
            lines: -1,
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
}

impl Feel {
    pub fn load(raw: &Table, kept: &Settings) -> Result<Feel, String> {
        let t = raw.get("feel").and_then(|f| f.as_table()).ok_or("data/feel.toml is missing")?;
        let mut list = vec![];
        for (id, v) in t {
            let word = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
            let mut options: Vec<(String, Table)> = v
                .get("options")
                .and_then(Value::as_table)
                .ok_or(format!("feel: {id} has no options"))?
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
            let default = find(&word("pick")).ok_or(format!("feel: {id} picks \"{}\", which isn't an option", word("pick")))?;
            let (pick, verdict) = kept
                .feel
                .get(id)
                .map_or((default, Verdict::None), |(n, v)| (find(n).unwrap_or(default), *v));
            list.push(Effect {
                id: id.clone(),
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
        Ok(Feel { list })
    }

    pub fn keep(&self, s: &mut Settings) {
        s.feel = self
            .list
            .iter()
            .filter(|e| e.pick != e.default || e.verdict != Verdict::None)
            .map(|e| (e.id.clone(), (e.options[e.pick].0.clone(), e.verdict)))
            .collect();
    }

    /// One number of the version that is on. 0 if there is no such number.
    pub fn get(&self, id: &str, key: &str) -> f32 {
        let Some(e) = self.list.iter().find(|e| e.id == id) else { return 0.0 };
        match e.options[e.pick].1.get(key) {
            Some(Value::Float(f)) => *f as f32,
            Some(Value::Integer(i)) => *i as f32,
            _ => 0.0,
        }
    }

    pub fn change(&mut self, i: usize, by: i32) {
        let e = &mut self.list[i];
        e.pick = (e.pick as i32 + by).rem_euclid(e.options.len() as i32) as usize;
    }

    /// Text to paste back into the conversation.
    pub fn report(&self, changed: &[String], extra: &[String]) -> String {
        let mut s = String::from("GREY ROOM REPORT\n");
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
