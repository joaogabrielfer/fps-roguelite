//! Short intros before every boss and small boss: nothing moves or hurts, jump ends them, then the fight begins.

use sim::intro::Who;
use sim::run::{Phase, Run};
use sim::{Command, Data, HZ, Input, Sim, Vec3};
use std::path::Path;
use std::sync::Arc;

fn data() -> Arc<Data> {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    Arc::new(Data::from_table(Data::load(root).unwrap().raw, vec![]).unwrap())
}
fn the(s: &Sim) -> &Run {
    s.run.as_ref().unwrap()
}
fn visit(map: &str) -> Sim {
    let mut s = Sim::new(data(), "grey_room", 7).unwrap();
    s.step(&Input::default(), &[Command::Run("whip".into()), Command::Visit(map.into())]);
    s
}
fn small(kind: &str) -> Sim {
    let mut s = Sim::new(data(), "grey_room", 7).unwrap();
    s.step(&Input::default(), &[Command::Run("whip".into()), Command::Visit("bandstand".into())]);
    s.step(&Input::default(), &[Command::Add { kind: kind.into(), count: 1 }]);
    s
}

fn stage(who: Who) -> Sim {
    match who {
        Who::Judges => visit("the_stand"),
        Who::Entrudo => visit("the_flood"),
        Who::King => visit("kings_avenue"),
        Who::BigMouth => small("big_mouth"),
        Who::Godmother => small("godmother"),
        Who::Triplets => small("triplets"),
    }
}

const ALL: [Who; 6] = [Who::Judges, Who::Entrudo, Who::King, Who::BigMouth, Who::Godmother, Who::Triplets];

#[test]
fn every_boss_and_small_boss_has_a_short_intro() {
    for who in ALL {
        let s = stage(who);
        let i = the(&s).intro.as_ref().unwrap_or_else(|| panic!("{who:?} has no intro"));
        assert_eq!(i.who, who);
        assert!(!i.name.is_empty(), "{who:?}");
        assert!((2.0..=3.0).contains(&i.seconds), "{who:?}: {}", i.seconds);
        assert_eq!(the(&s).phase, Phase::Fight);
        assert!(!i.name.is_empty(), "{who:?}");
    }
}

#[test]
fn nothing_moves_or_hurts_during_an_intro() {
    for who in ALL {
        let mut s = stage(who);
        // Not safe, so only the intro keeps the player whole.
        s.step(&Input::default(), &[Command::Safe(false)]);
        let before = (
            s.player.pos,
            s.player.vel,
            s.run.as_ref().unwrap().time,
            s.run.as_ref().unwrap().wax,
            s.run.as_ref().unwrap().health,
            s.enemies.iter().map(|e| (e.id, e.pos, e.yaw, e.health)).collect::<Vec<_>>(),
        );
        for _ in 0..(1.0 * HZ as f32) as u32 {
            s.step(&Input::default(), &[]);
            s.check().unwrap();
        }
        assert!(the(&s).intro.is_some(), "{who:?}: the intro ended in one second");
        let now = (
            s.player.pos,
            s.player.vel,
            s.run.as_ref().unwrap().time,
            s.run.as_ref().unwrap().wax,
            s.run.as_ref().unwrap().health,
            s.enemies.iter().map(|e| (e.id, e.pos, e.yaw, e.health)).collect::<Vec<_>>(),
        );
        assert_eq!(before, now, "{who:?}: something moved or changed during the intro");
        // Even a blow that would kill does nothing while it lasts.
        let health = the(&s).health;
        s.harm(10000.0, Vec3::ZERO);
        assert_eq!(the(&s).health, health, "{who:?}: hurt during the intro");
    }
}

#[test]
fn jump_ends_the_intro_and_the_fight_begins_at_once() {
    for who in ALL {
        let mut s = stage(who);
        let name = the(&s).intro.as_ref().unwrap().name.clone();
        s.step(&Input { buttons: Input::JUMP, ..Default::default() }, &[]);
        assert!(the(&s).intro.is_none(), "{who:?} ({name}): jump didn't end the intro");
        assert_eq!(the(&s).phase, Phase::Fight, "{who:?}");
        // The jump only ended the intro, it didn't throw the player up.
        assert!(s.player.vel.y <= 0.0, "{who:?}");
        let time = the(&s).time;
        let boss = the(&s).boss.is_some();
        s.step(&Input::default(), &[]);
        let r = the(&s);
        assert_eq!(r.phase, Phase::Fight, "{who:?}");
        assert!(r.time > time, "{who:?}: the clock didn't start again");
        if boss {
            assert!(s.events.iter().any(|e| matches!(e, sim::Event::Wave)), "{who:?}: the fight didn't begin");
        }
    }
}

#[test]
fn an_intro_ends_by_itself_and_then_the_fight_begins_at_once() {
    for who in ALL {
        let mut s = stage(who);
        let seconds = the(&s).intro.as_ref().unwrap().seconds;
        let ticks = (seconds * HZ as f32).ceil() as u32 + 4;
        let mut ended = None;
        for t in 0..ticks {
            if the(&s).intro.is_none() {
                ended = Some(t);
                break;
            }
            s.step(&Input::default(), &[]);
            s.check().unwrap();
        }
        let ended = ended.expect("the intro never ended by itself");
        assert!(ended as f32 / HZ as f32 >= seconds - 0.05 && ended as f32 / HZ as f32 <= seconds + 0.05, "{who:?}: ended at {ended}");
        assert_eq!(the(&s).phase, Phase::Fight, "{who:?}");
        let time = the(&s).time;
        let boss = the(&s).boss.is_some();
        s.step(&Input::default(), &[]);
        let r = the(&s);
        assert!(r.time > time, "{who:?}");
        if boss {
            assert!(s.events.iter().any(|e| matches!(e, sim::Event::Wave)), "{who:?}");
        }
    }
}

#[test]
fn whoever_comes_in_holding_jump_can_still_end_it() {
    let mut s = stage(Who::Judges);
    s.player.held = Input::JUMP;
    let jump = Input { buttons: Input::JUMP, ..Default::default() };
    for _ in 0..20 {
        s.step(&jump, &[]);
    }
    assert!(the(&s).intro.is_some(), "holding it is no press");
    s.step(&Input::default(), &[]);
    s.step(&jump, &[]);
    assert!(the(&s).intro.is_none());
}
