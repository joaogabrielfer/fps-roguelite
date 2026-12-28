//! What you turn on in the Sound page of the menu is played there right away: a few seconds of a fight that isn't there,
//! with the band in front of the door if it has anything to do with it.

use super::{Kills, Scene, Sounds, WIPE};
use crate::feel::Effect;
use std::sync::atomic::Ordering;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Does {
    /// Any sound, as loud as in the game.
    Play(&'static str),
    /// Somebody dies: the thud and what comes on top of it.
    Kill,
    /// Only the little bell of it.
    Bell,
    /// The bell starts from its first note.
    Again,
    /// The fifth in a row.
    Fifth,
    Last,
    /// This kind of enemy warns you.
    Call(&'static str),
    Step,
}

pub(super) struct Show {
    /// Which one in the list of effects, and its name.
    of: usize,
    id: String,
    /// Kills in a row in this show.
    clean: u32,
    began: f64,
    list: Vec<(f32, Does)>,
    next: usize,
    long: f32,
    /// How loud the bell and the steps are, if the bell is a bright one, and if there is wind.
    bell: f32,
    bright: bool,
    step: f32,
    wind: bool,
    /// The band plays a fight. Without it you hear small things on their own.
    pub(super) band: bool,
    /// The street is empty now.
    empty: bool,
    /// How hot the fight was before, and how well you moved.
    kept: (f32, f32),
}

/// What happens for this row of the page, and how many seconds all of it takes.
pub(super) fn plan(id: &str) -> Option<(Vec<(f32, Does)>, f32)> {
    use Does::*;
    // People don't die in time with the music. That the notes do is the point.
    const KILLS: [f32; 10] = [0.5, 0.79, 1.12, 1.36, 1.71, 1.98, 2.3, 2.64, 2.9, 3.24];
    let kills = |n: usize| KILLS[..n].iter().map(|t| (*t, Kill)).collect::<Vec<_>>();
    let after = |gap: f32, all: &[Does]| all.iter().enumerate().map(|(i, d)| (0.5 + gap * i as f32, *d)).collect::<Vec<_>>();
    Some(match id {
        "song_tune" => (kills(10), 4.6),
        "song_end" => ([kills(4), vec![(1.37, Last)]].concat(), 7.0),
        "song_key" | "kill_sound" => {
            // Twice, because the chord is another one by then.
            let row = |from: f32| (0..5).map(move |i| (from + 0.27 * i as f32, Bell));
            (row(0.5).chain([(2.3, Again)]).chain(row(2.4)).collect(), 4.4)
        }
        "song_room" => ((0..5).map(|i| (1.0 + 0.85 * i as f32, Play("shot"))).collect(), 5.8),
        "song_brass" => {
            let mut l = kills(10);
            l.insert(5, (KILLS[4], Fifth));
            l.push((KILLS[9], Fifth));
            (l, 5.2)
        }
        "more_takes" => {
            let l = [("heavy", 0.5), ("cock", 0.95), ("heavy", 1.4), ("cock", 1.85), ("heavy", 2.3), ("reload", 3.3), ("reload", 4.6), ("reload", 5.9), ("shell", 7.2), ("shell", 7.65), ("chamber", 8.1), ("chamber", 8.45)];
            (l.map(|(n, t)| (t, Play(n))).to_vec(), 9.2)
        }
        "enemy_calls" => (after(1.0, &super::CALLS.map(Call)), 13.0),
        "steps" => (after(0.31, &[Step; 8]), 3.4),
        "wind" => (vec![], 3.2),
        "band" => (vec![], 6.0),
        "band_lineup" => (after(0.55, &[Kill; 6]), 5.0),
        "band_tired" => (vec![], 5.0),
        "band_solo" => (vec![], 5.0),
        "band_calm" => (vec![], 5.0),
        "band_acts" => (vec![], 5.0),
        _ => return None,
    })
}

impl Sounds {
    /// Something on the page was changed. If it's on now it's played, and if not, whatever was playing stops.
    pub fn show(&mut self, list: &[Effect], i: usize) {
        self.hide();
        let number = |e: &Effect, key: &str| e.options[e.pick].1.get(key).and_then(super::number).unwrap_or(0.0);
        let of = |id: &str, key: &str| list.iter().find(|e| e.id == id).map_or(0.0, |e| number(e, key));
        let Some((plan, long)) = plan(&list[i].id).filter(|_| list[i].options[list[i].pick].1.keys().any(|k| number(&list[i], k) > 0.0)) else { return };
        let bell = of("kill_sound", "volume");
        self.show = Some(Show {
            of: i,
            id: list[i].id.clone(),
            clean: 0,
            began: self.time(),
            list: plan,
            next: 0,
            long,
            // Turned off it would say nothing about the notes.
            bell: if bell > 0.0 { bell } else { 1.0 },
            bright: of("kill_sound", "bright") > 0.0,
            step: of("steps", "volume"),
            wind: list[i].id == "wind",
            band: !matches!(list[i].id.as_str(), "more_takes" | "enemy_calls" | "steps" | "wind"),
            empty: false,
            kept: (self.heat, self.flow),
        });
        (self.heat, self.flow) = (0.8, 0.3);
        self.fresh();
    }

    /// Stops it. What the band was going to play for it is forgotten.
    pub fn hide(&mut self) {
        if let Some(s) = self.show.take() {
            (self.heat, self.flow) = s.kept;
            WIPE.store(true, Ordering::Relaxed);
            self.fresh();
        }
    }

    /// Nobody died yet.
    fn fresh(&mut self) {
        self.forget("pop");
        self.kills = Kills::default();
        self.waiting.clear();
    }

    /// How hard the wind blows in it, 0 to 1.
    pub fn gust(&self) -> f32 {
        self.show.as_ref().filter(|s| s.wind).map_or(0.0, |s| ((self.time() - s.began) as f32 / s.long * std::f32::consts::PI).sin().max(0.0))
    }

    /// Which effect is being played, and which enemy or which thing you hear, if it has several.
    pub fn shown(&self) -> Option<(usize, &'static str)> {
        let s = self.show.as_ref()?;
        match s.list.get(s.next.checked_sub(1)?)?.1 {
            Does::Call(name) => Some((s.of, &name["call_".len()..])),
            Does::Play(name) if !s.band => Some((s.of, name)),
            _ => None,
        }
    }

    /// The band plays as in a fight, and as after one when the last of them is dead.
    pub(super) fn staged(&self, scene: &Scene) -> Scene {
        match &self.show {
            Some(s) if s.band => Scene {
                mood: if s.id == "band_calm" || s.empty { "calm" } else { "fight" },
                under: false,
                people: 12,
                near: 0.5,
                speed: 0.0,
                life: if s.id == "band_tired" { 0.0 } else { 1.0 },
                drunk: 0.0,
                burning: s.id == "band_solo",
                clean: if s.id == "band_lineup" { s.clean } else { 99 },
                ..*scene
            },
            _ => *scene,
        }
    }

    /// Once a frame: everything whose time has come.
    pub(super) fn go_on(&mut self) {
        let now = self.time();
        while let Some(s) = &mut self.show {
            let t = (now - s.began) as f32;
            let (bell, bright, step) = (s.bell, s.bright, s.step);
            let Some(&(_, what)) = s.list.get(s.next).filter(|x| x.0 <= t) else {
                if t >= s.long {
                    self.hide();
                }
                return;
            };
            s.next += 1;
            s.empty |= what == Does::Last;
            match what {
                Does::Play(name) => self.play(name, 1.0, 1.0),
                Does::Kill => {
                    s.clean = s.clean.saturating_add(1);
                    self.play("kill", 0.9, 1.0);
                    self.kill(bell * 0.9, bright, 0.0);
                    if !self.sing(0.9, 0.0) {
                        self.play("pop", 0.9, 1.0);
                    }
                }
                Does::Bell => {
                    self.play("kill", 0.6, 1.0);
                    self.kill(bell, bright, 0.0);
                }
                Does::Again => self.fresh(),
                Does::Fifth => {
                    if !self.shout() {
                        self.play("streak", 1.0, 1.0);
                    }
                    self.play("fill", 1.0, 1.0);
                }
                Does::Last => {
                    if !self.ending() {
                        self.play("cleared", 1.0, 1.0);
                    }
                }
                Does::Call(name) => self.call(&name["call_".len()..], 0.95, 0.0),
                Does::Step => self.play("step", step, 1.0),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_on_the_page_can_be_heard() {
        let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/feel.toml");
        let all: toml::Table = std::fs::read_to_string(data).unwrap().parse().unwrap();
        let mut n = 0;
        for (id, _) in all.iter().filter(|e| e.1.get("group").and_then(|g| g.as_str()) == Some("Sound")) {
            let (list, long) = plan(id).unwrap_or_else(|| panic!("{id} has nothing to play"));
            assert!(list.windows(2).all(|w| w[0].0 <= w[1].0), "{id} is not in order");
            assert!(list.last().is_none_or(|l| l.0 < long), "{id} ends too soon");
            for (_, d) in list {
                if let Does::Play(name) = d {
                    assert!(super::super::ONCE.contains(&name), "{name}");
                }
            }
            n += 1;
        }
        assert_eq!(n, 16);
    }
}
