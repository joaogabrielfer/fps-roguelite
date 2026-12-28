//! Places that share parts: an arm part fits either arm, goes where it is preferred, and can be moved.

use sim::gifts::{self, Thing, Work};
use sim::{Command, Data, Event, Input, Sim};
use std::path::Path;

fn data() -> Data {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let mut d = Data::load(root).unwrap();
    // Two places for the stock, like the two arms of the gauntlets.
    let w = d.weapons.get_mut("shotgun").unwrap();
    w.places.push("Stock2".into());
    w.fits.insert("Stock2".into(), "Stock".into());
    d.parts.get_mut("shotgun").unwrap().get_mut("coat_hook").unwrap().prefers = "Stock2".into();
    d.parts.get_mut("shotgun").unwrap().get_mut("both_feet").unwrap().prefers = "Stock".into();
    d
}

fn give(s: &mut Sim, id: &str) {
    s.step(&Input::default(), &[Command::Give(Thing::Part(id.into()))]);
}

#[test]
fn a_part_that_fits_two_places_goes_where_it_does_more_then_the_other() {
    let mut s = Sim::new(std::sync::Arc::new(data()), "grey_room", 3).unwrap();
    s.step(&Input::default(), &[Command::Run("shotgun".into())]);
    give(&mut s, "coat_hook");
    assert!(s.events.contains(&Event::Fitted { part: "coat_hook".into(), place: "Stock2".into() }));
    give(&mut s, "both_feet");
    assert!(s.events.contains(&Event::Fitted { part: "both_feet".into(), place: "Stock".into() }));
    let r = s.run.as_ref().unwrap();
    assert_eq!((r.in_place(&s.data, "Stock").map(String::as_str), r.in_place(&s.data, "Stock2").map(String::as_str)), (Some("both_feet"), Some("coat_hook")));
    // Both places are taken, so a third one waits in the sack.
    let r = s.run.as_ref().unwrap();
    let g = gifts::goes(&s.data, r, "ejector_seat").unwrap();
    assert!(g.waits && g.taken.is_some(), "{g:?}");
    give(&mut s, "ejector_seat");
    let r = s.run.as_ref().unwrap();
    assert_eq!(r.sack, ["ejector_seat"]);
    assert_eq!(gifts::goes(&s.data, r, "ejector_seat").unwrap().off.as_deref(), Some("both_feet"));
}

#[test]
fn the_smith_moves_a_part_to_the_other_place() {
    let mut d = data();
    d.parts.get_mut("shotgun").unwrap().get_mut("coat_hook").unwrap().prefers = String::new();
    let mut s = Sim::new(std::sync::Arc::new(d), "grey_room", 3).unwrap();
    s.step(&Input::default(), &[Command::Weapon("shotgun".into())]);
    s.step(&Input::default(), &[Command::Try { what: Thing::Part("coat_hook".into()), rank: 0 }]);
    s.step(&Input::default(), &[Command::Try { what: Thing::Part("both_feet".into()), rank: 0 }]);
    let r = s.run.as_ref().unwrap();
    assert_eq!((r.in_place(&s.data, "Stock").map(String::as_str), r.in_place(&s.data, "Stock2").map(String::as_str)), (Some("coat_hook"), Some("both_feet")));
    // Moving them swaps their places.
    gifts::work(&mut s, Work::PutOn { part: "coat_hook", instead: None, at: Some("Stock2") });
    let r = s.run.as_ref().unwrap();
    assert_eq!((r.in_place(&s.data, "Stock").map(String::as_str), r.in_place(&s.data, "Stock2").map(String::as_str)), (Some("both_feet"), Some("coat_hook")));
    // And moving one where nothing sits leaves the other alone.
    gifts::work(&mut s, Work::TakeOff("both_feet"));
    gifts::work(&mut s, Work::PutOn { part: "coat_hook", instead: None, at: Some("Stock") });
    let r = s.run.as_ref().unwrap();
    assert_eq!((r.in_place(&s.data, "Stock").map(String::as_str), r.in_place(&s.data, "Stock2").map(String::as_str)), (Some("coat_hook"), None));
}

#[test]
fn in_the_middle_of_a_night_a_part_changes_arms_but_nothing_else_changes() {
    let mut s = Sim::new(std::sync::Arc::new(data()), "grey_room", 3).unwrap();
    s.step(&Input::default(), &[Command::Run("gauntlets".into())]);
    give(&mut s, "piston");
    s.step(&Input::default(), &[Command::PutOn { part: "piston".into(), instead: None, at: Some("Left arm".into()) }]);
    let r = s.run.as_ref().unwrap();
    assert_eq!((r.in_place(&s.data, "Left arm").map(String::as_str), r.in_place(&s.data, "Right arm")), (Some("piston"), None));
    // Something from the sack still needs a smith.
    give(&mut s, "clap");
    give(&mut s, "one_two");
    assert_eq!(s.run.as_ref().unwrap().sack, ["one_two"]);
    s.step(&Input::default(), &[Command::PutOn { part: "one_two".into(), instead: None, at: Some("Fists".into()) }]);
    assert_eq!(s.run.as_ref().unwrap().sack, ["one_two"]);
}
