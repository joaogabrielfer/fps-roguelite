//! The short intro before a boss or a small boss. Nothing moves and nothing hurts until it ends on its own or
//! somebody holds jump for a moment. A press alone does nothing: whoever runs in is still jumping. All of it is in the rules, so bots and recordings see the same pause.

use crate::boss::Kind;
use crate::run::{Phase, Run};
use crate::{DT, Input, Sim};
use serde::Serialize;

/// Who is on stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Who {
    Judges,
    Entrudo,
    King,
    BigMouth,
    Godmother,
    Triplets,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Intro {
    pub who: Who,
    pub name: String,
    /// Seconds since it began.
    pub age: f32,
    /// How long it lasts if you let it.
    pub seconds: f32,
    /// How much of the holding is done, 0 to 1. Only counts once jump was up.
    pub skip: f32,
    pub(crate) free: bool,
}

/// Starts the intro for whoever just came into this room. False if there is nobody with one, or it is already on.
pub fn start(sim: &mut Sim) -> bool {
    let seconds = sim.data.run.intro.seconds;
    let Some(r) = &sim.run else { return false };
    if r.intro.is_some() || r.practice {
        return false;
    }
    let (who, name) = if let Some(b) = &r.boss {
        let who = match &b.kind {
            Kind::Judges(_) => Who::Judges,
            Kind::Flood(_) => Who::Entrudo,
            Kind::King(_) => Who::King,
        };
        (who, b.name.clone())
    } else if let Some(s) = &r.small {
        if s.calm {
            return false;
        }
        let who = match s.kind.as_str() {
            "big_mouth" => Who::BigMouth,
            "godmother" => Who::Godmother,
            "triplets" => Who::Triplets,
            _ => return false,
        };
        (who, s.name.clone())
    } else {
        return false;
    };
    if let Some(r) = &mut sim.run {
        r.intro = Some(Intro { who, name, age: 0.0, seconds, skip: 0.0, free: false });
        // No waiting after it: the fight begins as soon as the intro is over.
        r.phase = Phase::Fight;
    }
    true
}

/// One step of an intro. Everything else stands still while it lasts.
pub fn step(sim: &mut Sim, input: &Input) {
    let hold = sim.data.run.intro.hold.max(DT);
    let Some(r) = &mut sim.run else { return };
    let Some(mut i) = r.intro.clone() else { return };
    i.age += DT;
    let down = input.has(Input::JUMP);
    i.free |= !down;
    i.skip = if down && i.free { i.skip + DT / hold } else { 0.0 };
    if i.skip >= 1.0 || i.age >= i.seconds {
        r.intro = None;
        r.phase = Phase::Fight;
    } else {
        r.intro = Some(i);
    }
    // What ends it is no jump in the fight.
    sim.player.held = input.buttons;
}

/// Ends an intro now, for tests and trying things out.
pub fn skip(sim: &mut Sim) {
    if let Some(r) = &mut sim.run {
        r.intro = None;
        r.phase = Phase::Fight;
    }
}

/// Whether an intro is holding the fight. Before you have chosen your cards it hasn't begun.
pub fn on(r: &Run) -> bool {
    r.intro.is_some() && !r.waits()
}
