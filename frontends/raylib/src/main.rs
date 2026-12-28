//! The game with a window. The rules live in the `sim` crate; this only shows them and reads your hands.

// Finished builds don't open a black console behind the game. See windows.rs for where messages go instead.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod bag;
mod bench;
mod cards;
mod console;
mod controls;
mod crowd;
mod cut;
mod doors;
mod feel;
mod files;
mod film;
mod fine;
mod gfx;
mod gl;
mod grasp;
mod hud;
mod intro;
mod light;
mod menu;
mod models;
mod mounted;
mod nights;
mod panel;
mod parts;
mod patterns;
mod passing;
mod ending;
mod photo;
mod preview;
mod print;
mod sack;
mod smith;
mod sound;
mod tryout;
mod view;
mod weather;
#[cfg(windows)]
mod windows;

use bag::Bag;
use console::{Act, Console, Now};
use cards::{Choice, Deck, Picks};
use controls::Controls;
use feel::{Feel, Settings, Verdict};
use files::Files;
use fine::Fine;
use gfx::Gfx;
use hud::{Hud, Meter};
use parts::Parts;
use menu::{Ask, Did, Menu, Page};
use passing::Passing;
use ending::Ending;
use photo::{Past, Photo};
use preview::Preview;
use print::Print;
use glam::{EulerRot, Quat};
use raylib::ffi;
use sim::replay::{Ghost, Replay};
use sim::gifts::Thing;
use sim::run::{Card, Phase};
use sim::{Command, DT, Data, Event, Input, Sim};
use sound::Sounds;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant, SystemTime};
use tryout::Table;
use view::View;

const USAGE: &str = "\
game                      play
  --place ID              start at yard, course, street or wall
  --weapon ID             start with whip, shotgun, revolver or gauntlets
  --run ID                start a run with this weapon at once
  --room N                and go straight to this room
  --replay FILE           watch a recording, for example one from reports/
  --root DIR              the folder with data/ and mods/
For tests, without showing a window:
  --shot SECONDS:FILE     save a picture at that moment (can be repeated)
  --film LIST:OUT         many pictures without anything written on them, as OUT.rgb, and the sound as OUT.f32. LIST has
                          a line for each: SECONDS, or SECONDS X Y Z YAW PITCH TILT FOV LIGHT FOG YOU
  --model NAME            look at one model instead, or at person_0 to person_2.
                          Then SECONDS is how far it's turned, in degrees, and --room its colours
  --laid whip/a,b         the weapon as it lies in a menu, with these parts. The last one glows if there's a + in front
  --size 1280x720   --feel EFFECT=OPTION
  --tip candle            with the explanation of the candle on top, or of burn
  --cards damage:2,item/rooster   with these to choose from. 0 to 2 for Worn to Royal. With --stall they cost something
  --give mask/eel,part/x  after getting these, and with --teeth 60
  --wax 0.25              with this much of the candle left
  --mouse X,Y             where the mouse is
  --from X,Y,Z,YAW,PITCH  stand and look like this, in metres and degrees
  --meet 6                look at whoever is big in this room, from this close, or at somebody ordinary if there is nobody big
  --buy 2                 with --talk: buys what lies in this place on the stall, counted from 1
  --dying 1.0             you die, this many seconds after the last blow, with --end killed or unmasked
  --passing 1.2           the Gentleman walks by, this many seconds after everything stood still
  --over                  as if everyone in the room was dead
  --doors mask,part       and these are the ways out. --boss-next: with a boss behind them
  --curse 0               with something bad on you, 0 to 2, and T=2 to see it start
  --weather storm         dry, rain or storm. Without it a picture has your own settings
  --open                  every night can be chosen
  --bolt                  with lightning far away, with --weather storm
  --take part             choosing what is behind such a door
  --shop                  in the room with the stall and the smith
  --talk                  after talking to one of them, with --shop and --from
  --act attack:0.1        this long after pressing a button: attack, second, reload, jump, slide, burn or gear,
                          or two at once: burn+gear. --hold keeps it down, --ahead runs, --back looks behind,
                          --turn 180 turns that far in the first 0.3 seconds
  --drop 12,-40           with --act: from this high in the air, looking this far up or down
  --outside NAME:SECONDS  show the outside camera of wrecking_ball, spinning_top, stomp, both_feet, handstand, umbrella or watch, this long
                          after it starts, also on the way back (held ones let go after 1 s)
  --look-at Barrel        with --bag, a place of the weapon
  --bag 0                 what you carry, pointing at the first thing. Or --bag none, or --bag left,left,up
                          for these arrows, one after the other
  --table masks           the table of the grey room at weapons, parts, masks, level-ups, enemies or you
  --console 'give eel;ma' the console, after these lines and while writing the last one
  --crowd 80              with this many people running after you
  --end won               with the run over: killed, unmasked or won
  --menu PAGE             home, tonight, feel, picture, sound, settings or controls
  --row N                 and this row of that page, from 0
  --speed-test N          draw N runners as fast as possible and print the frame rate
  --benchmark             all of the benchmark, like in the menu under Settings, and print the results
  --really SECONDS        play normally for so long, with a window and sound, and print where the time went";

#[derive(Default)]
struct Args {
    root: Option<PathBuf>,
    place: Option<String>,
    weapon: Option<String>,
    run: Option<String>,
    room: Option<u32>,
    /// A run that begins on this map, and what the night is like.
    visit: Option<String>,
    night: sim::night::Night,
    /// Every night can be chosen.
    open: bool,
    boss_next: bool,
    replay: Option<PathBuf>,
    shots: Vec<(f32, String)>,
    /// Many pictures in a row, without anything written on them, and where they and the sound go.
    film: Option<(Vec<Frame>, String)>,
    tip: Option<String>,
    cards: Vec<Card>,
    give: Vec<Card>,
    teeth: Option<u32>,
    /// Holds what `--bag` points at.
    hold: bool,
    /// Running from the button on, and looking back in the picture.
    ahead: bool,
    /// With --act: turns this far in the first 0.3 seconds.
    turn: f32,
    meet: Option<f32>,
    passing: Option<f32>,
    dying: Option<f32>,
    /// Buys what lies in this place on the stall.
    buy: Vec<usize>,
    back: bool,
    /// A mask that just reached this level, like eel:4.
    grew: Option<(String, u32)>,
    grew_age: Option<f32>,
    mouse: (f32, f32),
    wax: Option<f32>,
    from: Option<[f32; 5]>,
    over: bool,
    doors: Vec<sim::data::DoorKind>,
    talk: bool,
    curse: Option<usize>,
    weather: Option<String>,
    /// With lightning, at its brightest.
    bolt: bool,
    /// Something an item does, this many seconds before the picture.
    see: Option<(String, f32)>,
    take: Option<sim::data::DoorKind>,
    shop: bool,
    bag: Option<String>,
    table: Option<String>,
    console: Option<String>,
    end: Option<sim::run::End>,
    size: Option<(i32, i32)>,
    feel: Vec<(String, String)>,
    menu: Option<Page>,
    row: Option<usize>,
    model: Option<String>,
    laid: Option<String>,
    stall: bool,
    act: Option<(u8, f32)>,
    outside: Option<(String, f32)>,
    drop: Option<(f32, f32)>,
    look_at: Option<String>,
    speed_test: Option<u32>,
    /// Console commands right at the start of the picture, and the minute it is then.
    first: Option<String>,
    clock: Option<f32>,
    crowd: Option<u32>,
    benchmark: bool,
    really: Option<f32>,
}

/// Anything but a level-up needs its kind too: mask/eel, part/needle, item/rooster, stitch/eel/slime, hook or drink.
fn cards_named(list: &str) -> Result<Vec<Card>, String> {
    let one = |c: &str| {
        let (stat, rank) = c.split_once(':').unwrap_or((c, "0"));
        let of: Vec<&str> = stat.split('/').collect();
        let what = match of[..] {
            ["mask", id] => Thing::Mask(id.into()),
            ["part", id] => Thing::Part(id.into()),
            ["item", id] => Thing::Item(id.into()),
            ["stitch", mask, name] => Thing::Stitch { mask: mask.into(), name: name.into() },
            ["hook"] => Thing::Hook,
            ["drink"] => Thing::Drink,
            ["candles"] => Thing::Candles,
            _ => Thing::Stat(serde_json::from_value(stat.into()).map_err(|_| format!("no card \"{stat}\""))?),
        };
        Ok(Card { what, rank: rank.parse().unwrap_or(0).min(2), price: 0 })
    };
    list.split(',').map(one).collect()
}

fn args() -> Result<Args, String> {
    let mut a = Args::default();
    let mut it = std::env::args().skip(1);
    while let Some(k) = it.next() {
        let mut v = || it.next().ok_or(format!("{k} needs a value"));
        match k.as_str() {
            "--root" => a.root = Some(v()?.into()),
            "--place" => a.place = Some(v()?),
            "--weapon" => a.weapon = Some(v()?),
            "--run" => a.run = Some(v()?),
            "--room" => a.room = v()?.parse().ok(),
            "--visit" => a.visit = Some(v()?),
            "--long" => a.night.long = v()?.parse().map_err(|_| "--long wants 0, 1 or 2")?,
            "--with" => a.night.with = v()?.split(',').map(String::from).collect(),
            "--replay" => a.replay = Some(v()?.into()),
            "--shot" => {
                let s = v()?;
                let (t, f) = s.split_once(':').ok_or("--shot wants SECONDS:FILE")?;
                a.shots.push((t.parse().map_err(|_| "--shot wants SECONDS:FILE")?, f.into()));
            }
            "--film" => {
                let s = v()?;
                let (list, out) = s.split_once(':').ok_or("--film wants LIST:OUT")?;
                let text = std::fs::read_to_string(list).map_err(|e| format!("{list}: {e}"))?;
                let frames = text.lines().filter(|l| !l.trim().is_empty()).map(|l| Frame::read(l).ok_or(format!("--film can't read \"{l}\""))).collect::<Result<Vec<_>, _>>()?;
                a.shots = frames.iter().map(|f| (f.when, String::new())).collect();
                a.film = Some((frames, out.into()));
            }
            "--size" => {
                let s = v()?;
                a.size = s.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)));
            }
            "--feel" => {
                let s = v()?;
                a.feel.extend(s.split_once('=').map(|(k, v)| (k.to_string(), v.to_string())));
            }
            "--menu" => a.menu = Some(Page::named(&v()?).ok_or("--menu wants home, tonight, feel, picture, sound, settings or controls")?),
            "--row" => a.row = v()?.parse().ok(),
            "--wax" => a.wax = v()?.parse().ok(),
            "--over" => a.over = true,
            "--doors" => a.doors = v()?.split(',').map(|k| serde_json::from_value(k.into()).map_err(|_| format!("no door \"{k}\""))).collect::<Result<_, _>>()?,
            "--take" => {
                let k = v()?;
                a.take = Some(serde_json::from_value(k.as_str().into()).map_err(|_| format!("no door \"{k}\""))?);
            }
            "--open" => a.open = true,
            "--boss-next" => a.boss_next = true,
            "--bolt" => a.bolt = true,
            "--see" => {
                let t = v()?;
                let (what, ago) = t.split_once(':').unwrap_or((&t, "0.15"));
                a.see = Some((what.into(), ago.parse().map_err(|_| "--see wants NAME:SECONDS")?));
            }
            "--weather" => a.weather = Some(v()?),
            "--curse" => a.curse = v()?.parse().ok(),
            "--talk" => a.talk = true,
            "--shop" => a.shop = true,
            "--bag" => a.bag = Some(v()?),
            "--table" => a.table = Some(v()?),
            "--console" => a.console = Some(v()?),
            "--first" => a.first = Some(v()?),
            "--clock" => a.clock = v()?.parse().ok(),
            "--end" => a.end = Some(serde_json::from_value(v()?.into()).map_err(|_| "--end wants killed, unmasked or won")?),
            "--from" => {
                let v: Vec<f32> = v()?.split(',').filter_map(|n| n.trim().parse().ok()).collect();
                a.from = Some(v.try_into().map_err(|_| "--from wants X,Y,Z,YAW,PITCH")?);
            }
            "--meet" => a.meet = v()?.parse().ok(),
            "--buy" => a.buy.push(v()?.parse::<usize>().map_err(|e| e.to_string())?),
            "--dying" => a.dying = v()?.parse().ok(),
            "--passing" => a.passing = v()?.parse().ok(),
            "--tip" => a.tip = Some(v()?),
            "--cards" => {
                a.cards = cards_named(&v()?)?;
            }
            "--give" => a.give = cards_named(&v()?)?,
            "--teeth" => a.teeth = v()?.parse().ok(),
            "--hold" => a.hold = true,
            "--ahead" => a.ahead = true,
            "--back" => a.back = true,
            "--turn" => a.turn = v()?.parse::<f32>().map_err(|_| "--turn wants degrees")?.to_radians(),
            "--grew-age" => a.grew_age = v()?.parse().ok(),
            "--grew" => a.grew = v()?.split_once(':').and_then(|(m, l)| Some((m.into(), l.parse().ok()?))),
            "--mouse" => a.mouse = v()?.split_once(',').and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?))).ok_or("--mouse wants X,Y")?,
            "--model" => a.model = Some(v()?),
            "--stall" => a.stall = true,
            "--laid" => a.laid = Some(v()?),
            "--look-at" => a.look_at = Some(v()?),
            "--act" => {
                let s = v()?;
                let (what, t) = s.split_once(':').ok_or("--act wants BUTTON:SECONDS")?;
                // Several at once with a +, like burn+gear.
                let mut b = 0;
                for one in what.split('+') {
                    b |= match one { "attack" => Input::ATTACK, "second" => Input::SECOND, "reload" => Input::RELOAD, "jump" => Input::JUMP, "burn" => Input::BURN, "slide" => Input::SLIDE, "gear" => Input::GEAR, _ => return Err(format!("no button \"{one}\"")) };
                }
                a.act = Some((b, t.parse().map_err(|_| "--act wants BUTTON:SECONDS")?));
            }
            "--outside" => {
                let s = v()?;
                let (name, t) = s.split_once(':').ok_or("--outside wants NAME:SECONDS")?;
                a.outside = Some((name.into(), t.parse().map_err(|_| "--outside wants NAME:SECONDS")?));
            }
            "--drop" => a.drop = Some(v()?.split_once(',').and_then(|(m, d)| Some((m.parse().ok()?, d.parse().ok()?))).ok_or("--drop wants METRES,DEGREES")?),
            "--benchmark" => a.benchmark = true,
            "--really" => a.really = v()?.parse().ok(),
            "--crowd" => a.crowd = v()?.parse().ok(),
            "--speed-test" => a.speed_test = v()?.parse().ok(),
            _ => return Err(USAGE.into()),
        }
    }
    Ok(a)
}

fn find_root() -> PathBuf {
    let starts = [std::env::current_dir().ok(), std::env::current_exe().ok()];
    for s in starts.into_iter().flatten() {
        if let Some(d) = s.ancestors().find(|d| d.join("data/movement.toml").exists()) {
            return d.into();
        }
    }
    ".".into()
}

/// The newest change in the data and mods folders.
fn newest(dir: &Path) -> Option<SystemTime> {
    let mut last = None;
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        let p = e.path();
        // Not `p.is_dir()`: on Windows that opens every single file, and this already knows.
        let dir = e.file_type().is_ok_and(|t| t.is_dir() || t.is_symlink() && p.is_dir());
        let t = if dir { newest(&p) } else { e.metadata().ok().and_then(|m| m.modified().ok()) };
        last = last.max(t);
    }
    last
}
fn stamp(root: &Path) -> Option<SystemTime> {
    newest(&root.join("data")).max(newest(&root.join("mods")))
}

/// Says when a file in data/ or mods/ was changed. On the side, because going through hundreds of files takes
/// long on some drives, and the picture stood still for that.
fn watch_files(root: &Path) -> Receiver<()> {
    let (send, changed) = channel();
    let root = root.to_path_buf();
    std::thread::spawn(move || {
        let mut seen = stamp(&root);
        loop {
            let began = Instant::now();
            let s = stamp(&root);
            if s != seen {
                seen = s;
                if send.send(()).is_err() {
                    return;
                }
            }
            // A slow drive is looked at less often.
            std::thread::sleep((began.elapsed() * 5).max(Duration::from_millis(250)));
        }
    });
    changed
}

/// The numbers the game was built with, to tell which ones you changed.
fn shipped() -> toml::Table {
    let mut t = toml::Table::new();
    for (k, s) in [
        ("movement", include_str!("../../../data/movement.toml")),
        ("look", include_str!("../../../data/look.toml")),
        ("run", include_str!("../../../data/run.toml")),
    ] {
        t.insert(k.into(), toml::Value::Table(s.parse().unwrap_or_default()));
    }
    let mut w = toml::Table::new();
    for (k, s) in [
        ("whip", include_str!("../../../data/weapons/whip.toml")),
        ("shotgun", include_str!("../../../data/weapons/shotgun.toml")),
        ("revolver", include_str!("../../../data/weapons/revolver.toml")),
        ("gauntlets", include_str!("../../../data/weapons/gauntlets.toml")),
    ] {
        w.insert(k.into(), toml::Value::Table(s.parse().unwrap_or_default()));
    }
    t.insert("weapons".into(), toml::Value::Table(w));
    t
}

fn load_ghost(path: &Path, map: &str) -> Option<Ghost> {
    let g: Ghost = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    (g.map == map).then_some(g)
}

/// A run that ended, kept in save/runs.json and put in the report.
#[derive(serde::Serialize, serde::Deserialize)]
struct Gone {
    weapon: String,
    room: u32,
    end: String,
    seconds: u32,
    kills: u32,
    cards: u32,
    /// What you took home.
    #[serde(default)]
    teeth: u32,
}
impl Gone {
    fn line(&self) -> String {
        format!("{}: {} in room {} after {}:{:02}, {} kills, {} cards", self.weapon, self.end, self.room, self.seconds / 60, self.seconds % 60, self.kills, self.cards)
    }
}

/// The lap being driven and the best one so far.
struct Laps {
    run: Ghost,
    best: Option<Ghost>,
}

impl Laps {
    /// Call after every tick. True when the best lap was just beaten.
    fn after_tick(&mut self, sim: &Sim) -> bool {
        if sim.lap.running {
            if sim.lap.ticks == 0 {
                self.run.path.clear();
            }
            self.run.record(sim);
        }
        let best = sim.events.iter().any(|e| matches!(e, Event::Lap { best: true, .. }));
        if best {
            self.run.ticks = sim.lap.last.unwrap_or(0);
            self.best = Some(self.run.clone());
        }
        best
    }
}

/// Pictures a second while you're in another window.
const AWAY: i32 = 30;

fn main() {
    #[cfg(windows)]
    windows::use_terminal();
    if let Err(e) = play() {
        eprintln!("{e}");
        #[cfg(windows)]
        windows::show_error(&e);
        std::process::exit(1);
    }
}

fn play() -> Result<(), String> {
    let args = args()?;
    let root = args.root.clone().unwrap_or_else(find_root);
    let data = Arc::new(Data::load(&root)?);
    let test = !args.shots.is_empty() || args.speed_test.is_some() || args.benchmark;
    let mut set = Settings::load(&root);
    if test {
        // Pictures must not depend on somebody's settings.
        set = Settings { volume: 0.0, ..Default::default() };
    }

    let watch: Option<Replay> = match &args.replay {
        Some(p) => {
            let bytes = std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?;
            Some(Replay::read(&bytes).map_err(|e| format!("{}: {e}", p.display()))?.1)
        }
        None => None,
    };
    let (map, seed) = watch.as_ref().map_or(("grey_room".into(), 1), |w| (w.map.clone(), w.seed));
    let mut sim = Sim::new(data.clone(), &map, seed)?;
    let mut feel = Feel::load(&data.raw, &set)?;
    let mut weather = weather::Weather::default();
    for (k, v) in &args.feel {
        let i = feel.list.iter().position(|e| e.id == *k).ok_or(format!("no effect \"{k}\""))?;
        let to = feel.list[i].options.iter().position(|o| o.0 == *v).ok_or(format!("{k} has no option \"{v}\""))?;
        feel.pick(i, to);
    }
    let mut keys = Controls::load(&data.raw)?;

    let size = args.size.unwrap_or((1280, 720));
    unsafe {
        ffi::SetTraceLogLevel(4);
        // Resizable, and hidden for tests.
        ffi::SetConfigFlags(0x4 | if test { 0x80 } else { 0 } | if set.vsync { 0x40 } else { 0 });
        ffi::InitWindow(size.0, size.1, c"Grey room".as_ptr());
        if !ffi::IsWindowReady() {
            return Err("the window couldn't be opened".into());
        }
        ffi::SetExitKey(0);
        if !test {
            let m = ffi::GetCurrentMonitor();
            let (w, h) = (ffi::GetMonitorWidth(m), ffi::GetMonitorHeight(m));
            if w > 0 && args.size.is_none() {
                ffi::SetWindowSize(w * 4 / 5, h * 4 / 5);
                ffi::SetWindowPosition(w / 10, h / 10);
                // Full screen from the start. The key for it leaves it, and then it has the size above.
                ffi::ToggleBorderlessWindowed();
            }
        }
    }
    let mut g = Gfx::new();
    let files = Files::new(&root, &data.mods);
    if let Some(name) = &args.model {
        let pic = view::Picture::load(&data.raw)?;
        return portraits(&args, name, &files, &pic, &mut g, &feel, size);
    }
    let mut print = Print::new(&files);
    let mut deck = Deck::new(&data.raw);
    let mut fine = Fine::new(&files, &data.raw);
    if let Some(l) = &args.laid {
        return args.shots.iter().try_for_each(|s| fine.photo(l, size, Path::new(&s.1)));
    }
    deck.pick(Picks::of(&feel));
    deck.reload(&data.raw);
    let mut snd = Sounds::new(!test || args.film.is_some(), &files, &data.raw);
    let mut view = View::new(&sim, &mut g, &files)?;

    if test {
        if args.curse.is_some() && args.run.is_none() {
            return Err("--curse only works with --run".into());
        }
        let mut todo = vec![];
        if let Some(p) = &args.place {
            todo.push(Command::Place(p.clone()));
        }
        if let Some(w) = &args.weapon {
            todo.push(Command::Weapon(w.clone()));
        }
        todo.push(Command::Night(args.night.clone()));
        todo.extend(args.run.clone().map(Command::Run));
        todo.extend(args.room.map(|r| Command::Room(r.saturating_sub(1))));
        todo.extend(args.visit.clone().map(Command::Visit));
        todo.extend(args.give.iter().map(|c| Command::Give(c.what.clone())));
        if args.benchmark {
            let mut stage = bench::Stage { data, view: &mut view, g: &mut g, feel: &mut feel, set: &set, keys: &keys, snd: &mut snd, print: &mut print, deck: &mut deck, fine: &fine };
            let r = bench::run(&mut stage, !args.shots.is_empty()).ok_or("the benchmark was stopped")?;
            println!("{}", r.report());
            for (_, file) in &args.shots {
                unsafe { ffi::BeginDrawing() };
                bench::show(&Hud::new(size.0, size.1, &print), &r, true);
                unsafe {
                    ffi::rlDrawRenderBatchActive();
                    gfx::save_png(ffi::LoadImageFromScreen(), Path::new(file))?;
                    ffi::EndDrawing();
                }
            }
            return Ok(());
        }
        if let Some(n) = args.speed_test {
            return speed_test(n, todo, &mut sim, &mut view, &mut g, &feel, &set, &mut snd, &mut print, size);
        }
        return shots(&args, todo, watch, &mut sim, &mut view, &mut g, &mut feel, &mut set, &keys, &mut snd, &mut print, &mut deck, &fine, size);
    }

    view.look_ahead(&sim);
    set.choices = choices(&sim);
    let ghost_file = root.join("save/ghost_grey_room.json");
    let mut laps = Laps { run: Ghost { map: map.clone(), ..Default::default() }, best: load_ghost(&ghost_file, &map) };
    sim.lap.best = laps.best.as_ref().map(|b| b.ticks);
    let mut menu = Menu::new();
    let mut nights = nights::Nights::load(&root);
    // The day of the daily night you're in, and what a run that ended has opened.
    let mut day: Option<i64> = None;
    let mut fresh: Vec<String> = vec![];
    let mut preview = Preview::default();
    let mut meter = Meter::default();
    let (mut yaw, mut pitch) = (sim.player.yaw, 0.0f32);
    let mut todo: Vec<Command> = vec![];
    if let Some(p) = &args.place {
        todo.push(Command::Place(p.clone()));
    }
    if let Some(w) = &args.weapon {
        todo.push(Command::Weapon(w.clone()));
    }
    todo.push(Command::Night(args.night.clone()));
    todo.extend(args.run.clone().map(Command::Run));
    todo.extend(args.room.map(|r| Command::Room(r.saturating_sub(1))));
    todo.extend(args.visit.clone().map(Command::Visit));
    let runs_file = root.join("save/runs.json");
    let mut runs: Vec<Gone> = std::fs::read_to_string(&runs_file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let old_runs = runs.len();
    // Where you died last time, for the Letter to Yourself.
    let grave_file = root.join("save/grave.json");
    let grave = || std::fs::read_to_string(&grave_file).ok().and_then(|t| serde_json::from_str(&t).ok()).map(Command::Grave);
    if args.run.is_some() {
        todo.splice(0..0, grave());
    }
    let mut beats = None;
    // Seconds the cards, or the end, have been on screen.
    let mut shown = 0.0f32;
    let mut still = 0;
    // Seconds an explanation has been on screen. The game waits for it.
    let mut tip: Option<(&str, f32)> = None;
    // Start over with this weapon. Empty means the grey room.
    let mut again: Option<String> = None;
    let mut place = 0;
    let mut behind = 0.0f32;
    let mut past = Past::default();
    let mut photo = Photo::new();
    let mut bag = Bag::default();
    let mut bag_new = false;
    let (mut table, mut console) = (Table::default(), Console::default());
    // Numbers the console changed, how fast time goes, and whether it helped in this run.
    let mut tweaks: BTreeMap<String, toml::Value> = BTreeMap::new();
    let (mut pace, mut helped) = (1.0f32, false);
    let mut record = Replay::new(&map, seed);
    let mut data_changed = false;
    // Every run of yours is kept, for a small player that learns from them. Not the ones you only watch.
    let mut keeps = !test && watch.is_none();
    let changed = watch_files(&root);
    let mut parts = Parts::default();
    let started = Instant::now();
    let mut panels = panel::Panels::default();
    let mut toast: (String, bool, f32) = (String::new(), false, 9.0);
    let (mut effect, mut effect_age) = (0usize, 9.0f32);
    let mut played = 0.0f32;
    let mut crowd_note: Option<String> = None;
    let mut watching = watch.map(|w| w.runs.into_iter().flat_map(|r| {
        (0..r.ticks).map(move |i| (r.input, if i == 0 { r.commands.clone() } else { vec![] }))
    }).collect::<Vec<_>>().into_iter());
    // What the benchmark found, while it's on the screen.
    let mut measured: Option<bench::Results> = None;
    let mut last = Instant::now();
    if args.run.is_none() && args.place.is_none() && args.weapon.is_none() && watching.is_none() {
        menu.show();
        // So there is light on your hands before you start.
        view.animate(&sim, &feel, yaw, pitch, 0.0, 0.0);
    } else {
        menu.playing = true;
        unsafe { ffi::DisableCursor() };
    }

    let mut calm_rate = 0;
    let mut passing: Option<Passing> = None;
    let mut skip = controls::Skip::default();
    let mut ending: Option<Ending> = None;
    loop {
        if unsafe { ffi::WindowShouldClose() } {
            break;
        }
        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f32();
        last = now;
        meter.add(dt);
        let dt = dt.min(0.1);
        parts.begin();
        let window = unsafe { (ffi::GetScreenWidth().max(1), ffi::GetScreenHeight().max(1)) };
        keys.poll();
        if let Some(r) = &measured {
            unsafe { ffi::BeginDrawing() };
            bench::show(&Hud::new(window.0, window.1, &print), r, true);
            let gone = unsafe {
                ffi::EndDrawing();
                ffi::GetKeyPressed() != 0 || ffi::IsMouseButtonPressed(0) || ffi::IsGamepadButtonPressed(0, 7)
            };
            if gone {
                measured = None;
                keys.forget();
            }
            continue;
        }
        // A menu that draws as fast as it can takes the graphics card away from everything else, the mouse pointer too.
        // Only one thing may hold it back: the monitor or the clock, never both.
        // A window nobody sees gets about one picture a second from the monitor, and is still waiting for it when you
        // come back. So while you're somewhere else the clock does it.
        let away = args.really.is_none() && unsafe { !ffi::IsWindowFocused() };
        let sync = set.vsync && !away;
        unsafe {
            if sync != ffi::IsWindowState(0x40) {
                if sync { ffi::SetWindowState(0x40) } else { ffi::ClearWindowState(0x40) }
            }
        }
        let most = if away {
            AWAY
        } else if !sync && (menu.open || bag.open || table.open || console.open) {
            unsafe { ffi::GetMonitorRefreshRate(ffi::GetCurrentMonitor()).max(60) }
        } else {
            0
        };
        if most != calm_rate {
            calm_rate = most;
            unsafe { ffi::SetTargetFPS(most) };
        }
        (snd.volume, snd.music, snd.effects, snd.ideas) = (set.volume, set.music, set.effects, sound::Ideas::of(&feel));
        if !menu.open || menu.page != Page::Sound {
            snd.hide();
        }
        toast.2 += dt;
        effect_age += dt;

        let entered = keys.hit("photo") && !menu.open && !console.open && !photo.on;
        if entered {
            let fov = if set.fov > 0.0 { set.fov } else { view.pic.fov };
            photo.enter(&sim, &past, &mut view, (yaw, pitch), fov);
            unsafe { ffi::DisableCursor() };
        }
        // Everything waits while the Gentleman walks by, and longer if you're somewhere else.
        if let Some(p) = passing.as_mut().filter(|_| !menu.open && !photo.on && unsafe { ffi::IsWindowFocused() }) {
            if skip.step(true, keys.skips(), sim.data.run.intro.hold, dt) {
                p.skip();
            }
            let goes_on = p.step(&mut view, dt);
            for name in ["wind", "scrape", "dread"] {
                snd.hum(name, 0.0, 1.0, dt);
            }
            snd.band(&sound::Scene { mood: "stroll", ..scene(&sim, &feel) }, dt);
            snd.update();
            view.follow(&p.sim, &mut g);
            view.draw(&mut g, &p.sim, &feel, &set, (yaw, pitch), 1.0, None, window, Some(&p.lens()));
            let mut finish = view.finish(&p.sim, &feel);
            p.polish(&mut finish);
            g.finish(&finish);
            print.letters(&feel);
            unsafe {
                ffi::BeginDrawing();
                ffi::ClearBackground(gfx::rgba([0; 3], 1.0));
            }
            g.show(window, &finish);
            p.draw(&Hud::new(window.0, window.1, &print));
            Hud::new(window.0, window.1, &print).skip(&keys, &skip);
            if keys.hit("picture") {
                toast = save_picture(&root);
            }
            unsafe { ffi::EndDrawing() };
            if !goes_on {
                passing = None;
                behind = 0.0;
                view.follow(&sim, &mut g);
            }
            keys.forget();
            continue;
        }
        if photo.on {
            let mouse = unsafe { ffi::GetMouseDelta() };
            // A film has its own clock.
            let dt = if photo.film.is_some() { 1.0 / film::RATE } else { dt };
            let scale = ((keys.mouse_scale * set.mouse).to_radians(), keys.stick.turn.to_radians() * 0.5 * set.stick, if set.invert { -1.0 } else { 1.0 });
            let shown = photo.frame(&keys, (mouse.x, mouse.y), unsafe { ffi::GetMouseWheelMove() }, scale, &past, &mut view, &feel, &mut snd, dt);
            for name in ["wind", "scrape", "dread"] {
                snd.hum(name, 0.0, 1.0, dt);
            }
            snd.band(&sound::Scene { mood: "photo", ..scene(&sim, &feel) }, dt);
            snd.update();
            let world = photo.sim.as_ref().unwrap_or(&sim);
            view.follow(world, &mut g);
            view.draw(&mut g, world, &feel, &set, shown.look, shown.k, None, window, shown.lens.as_ref());
            let mut finish = view.finish(world, &feel);
            if shown.lens.is_some() {
                (finish.edge[3], finish.lines) = (0.0, 0.0);
            }
            finish.wash = finish.wash.map(|w| w * photo.brightness());
            g.finish(&finish);
            print.letters(&feel);
            unsafe {
                ffi::BeginDrawing();
                ffi::ClearBackground(gfx::rgba([0; 3], 1.0));
            }
            g.show(window, &finish);
            let hud = Hud::new(window.0, window.1, &print);
            match photo.screen {
                1 => hud.numbers(&feel, &view),
                2 => view_hud(&hud, world, &feel, &view, None, &meter, &set, None),
                _ => {}
            }
            if shown.save {
                // Before anything of the mode itself is on it.
                toast = save_picture(&root);
            }
            if let Some((what, bad)) = photo.roll(&root.join("save"), &mut snd) {
                toast = (what, bad, -2.0);
            }
            photo.draw(&hud, &keys, &past);
            if toast.2 < 2.0 && !photo.playing {
                hud.toast(&toast.0, toast.1, 0.06);
            }
            unsafe { ffi::EndDrawing() };
            if keys.hit("photo") && !entered || keys.hit("menu") || unsafe { ffi::WindowShouldClose() } {
                if photo.film.is_some() {
                    photo.playing = false;
                    photo.roll(&root.join("save"), &mut snd);
                }
                photo.leave(&sim, &mut view, &feel, (yaw, pitch));
                snd.slow = 1.0;
                shown_again(&mut still, sim.run.as_ref().is_some_and(|r| !r.cards.is_empty()));
                keys.forget();
                meter.clear();
            }
            continue;
        }

        // What you carry. Also while there are cards on the table, because that's when you want to know.
        let playing = sim.in_run() && sim.run.as_ref().is_some_and(|r| !matches!(r.phase, Phase::Over(_)));
        // The console and the table of the grey room lie over everything, and nothing moves under them.
        let calm = !menu.open && !bag.open && watching.is_none();
        let mut laid = false;
        if keys.hit("console") && calm && !console.open {
            console.show();
            laid = !table.open;
        } else if keys.hit("bag") && calm && !console.open && !table.open && !sim.in_run() {
            table.show();
            laid = true;
        }
        if console.open || table.open {
            if laid {
                // Only once: this also puts the mouse in the middle.
                unsafe { ffi::EnableCursor() };
            }
            let typing = console.open;
            let (m, d, click, wheel) = unsafe { (ffi::GetMousePosition(), ffi::GetMouseDelta(), ffi::IsMouseButtonPressed(0), ffi::GetMouseWheelMove()) };
            let mut acts = if typing { console.read(&Now { sim: &sim, feel: &feel, changed: &tweaks }, wheel) } else { vec![] };
            for name in ["wind", "scrape", "dread"] {
                snd.hum(name, 0.0, 1.0, dt);
            }
            snd.band(&sound::Scene { under: true, ..scene(&sim, &feel) }, dt);
            snd.update();
            table.update(&sim, &fine, window.1, dt);
            view.follow(&sim, &mut g);
            view.draw(&mut g, &sim, &feel, &set, (yaw, pitch), 1.0, None, window, None);
            let finish = view.finish(&sim, &feel);
            g.finish(&finish);
            print.letters(&feel);
            unsafe {
                ffi::BeginDrawing();
                ffi::ClearBackground(gfx::rgba([0; 3], 1.0));
            }
            g.show(window, &finish);
            let hud = Hud::new(window.0, window.1, &print);
            view_hud(&hud, &sim, &feel, &view, None, &meter, &set, Some(&keys));
            if table.open {
                let enter = !typing && !laid && unsafe { ffi::IsKeyPressed(257) || ffi::IsGamepadAvailable(0) && ffi::IsGamepadButtonPressed(0, 7) };
                let did = tryout::Did { mouse: (m.x, m.y), moved: !typing && (d.x, d.y) != (0.0, 0.0), click: click && !typing, enter, step: if typing { (0, 0) } else { bag::arrows(&keys) } };
                acts.extend(table.draw(&hud, &keys, did, &sim, pace));
            }
            if console.open {
                console.draw(&hud, &Now { sim: &sim, feel: &feel, changed: &tweaks }, dt);
            }
            if keys.hit("picture") {
                toast = save_picture(&root);
            }
            unsafe { ffi::EndDrawing() };
            for (name, volume, pitch) in table.sounds.drain(..) {
                snd.play(name, volume, pitch);
            }
            let leave = !laid && if typing { keys.hit("console") || keys.hit("menu") } else { keys.hit("bag") || keys.hit("menu") || keys.hit("leave") && keys.on_pad };
            if leave {
                acts.push(Act::Close);
            }

            let mut cmds = vec![];
            let mut renew = false;
            for a in acts {
                match a {
                    Act::Do(c) => {
                        helped |= sim.in_run();
                        cmds.push(c);
                    }
                    Act::Second(weapon, name) => {
                        set.seconds.insert(weapon, name);
                    }
                    Act::Feel(i, to) => feel.pick(i, to),
                    Act::Set(path, v) => {
                        tweaks.insert(path, v);
                        renew = true;
                    }
                    Act::Undo => {
                        tweaks.clear();
                        renew = true;
                    }
                    Act::Slow(v) => pace = v,
                    Act::Weather(name) => _ = weather.set(&sim, &name),
                    Act::Grey => again = Some(String::new()),
                    Act::Clean => view.clean(),
                    Act::Copy => unsafe { ffi::SetClipboardText(gfx::text(&console.text()).as_ptr()) },
                    Act::Wipe => console.wipe(),
                    Act::Close if typing => console.close(),
                    Act::Close => table.close(),
                }
            }
            if renew {
                helped = true;
                feel.keep(&mut set);
                match reload(&root, &tweaks, &mut sim, &mut view, &mut g, &mut print, &set) {
                    Ok((f, k)) => {
                        (feel, keys) = (f, k);
                        set.choices = choices(&sim);
                        deck.reload(&sim.data.raw);
                        snd.reload(&sim.data.raw);
                        past.forget();
                        data_changed = true;
                    }
                    Err(e) => {
                        // What was wrong is one of these, and the last good numbers are still in use.
                        tweaks.clear();
                        console.fault(&format!("That doesn't work: {e}\nAll changed numbers were forgotten."));
                    }
                }
            }
            cmds.extend(wanted(&set, &sim));
            if !cmds.is_empty() {
                // One moment of the game for all of it, so you see it at once.
                let input = Input { yaw, pitch, ..Default::default() };
                view.before_tick(&sim);
                record.add(&input, &cmds);
                past.note(&sim, &view, &input, &cmds);
                sim.step(&input, &cmds);
                if cmds.iter().any(|c| matches!(c, Command::Place(_) | Command::Restart | Command::Run(_) | Command::Room(_))) {
                    (yaw, pitch) = (sim.player.yaw, 0.0);
                    view.last_pos = sim.player.pos;
                }
                view.after_tick(&sim, &feel, &mut snd);
                panels.note(&sim);
                if let Some(p) = moments(&sim, &feel, &set, &mut view, &mut keys, &mut snd, (yaw, pitch), watching.is_none()) {
                    (passing, behind) = (Some(p), 0.0);
                }
            }
            if !console.open && !table.open {
                shown_again(&mut still, sim.run.as_ref().is_some_and(|r| !r.cards.is_empty()));
                if sim.run.as_ref().is_none_or(|r| r.cards.is_empty()) {
                    unsafe { ffi::DisableCursor() };
                }
                feel.keep(&mut set);
                set.save(&root);
                meter.clear();
            }
            keys.forget();
            if unsafe { ffi::WindowShouldClose() } {
                break;
            }
            continue;
        }
        let opened = keys.hit("bag") && playing && !menu.open && !bag.open && tip.is_none();
        if opened {
            bag.show(&sim, false);
        }
        if bag.open {
            let fresh = std::mem::take(&mut bag_new) || opened;
            if fresh {
                // Only once: every call also puts the mouse back in the middle.
                unsafe { ffi::EnableCursor() };
            }
            let mouse = unsafe {
                (ffi::GetMousePosition(), ffi::GetMouseDelta(), ffi::IsMouseButtonDown(0), ffi::IsMouseButtonPressed(0), ffi::IsMouseButtonPressed(1))
            };
            for name in ["wind", "scrape", "dread"] {
                snd.hum(name, 0.0, 1.0, dt);
            }
            snd.band(&sound::Scene { under: true, ..scene(&sim, &feel) }, dt);
            snd.update();
            bag.update(&mut deck, &sim, &print, &fine, window);
            let finish = view.on_stage(&mut g, &sim, &feel, window, bag.focus(), bag.turn, fresh, dt);
            g.finish(&finish);
            print.letters(&feel);
            unsafe {
                ffi::BeginDrawing();
                ffi::ClearBackground(gfx::rgba([0; 3], 1.0));
            }
            g.show(window, &finish);
            let hud = Hud::new(window.0, window.1, &print);
            let did = bag::Did {
                mouse: (mouse.0.x, mouse.0.y),
                mouse_moved: mouse.1.x != 0.0 || mouse.1.y != 0.0,
                drag: mouse.2.then_some((mouse.1.x, mouse.1.y)),
                click: mouse.3,
                turn: keys.look(),
                step: bag::arrows(&keys),
                pull: keys.hit("talk"),
                stage: view.places_on_stage(),
                swap: keys.hit("reload") || keys.hit("swap"),
            };
            bag.run(&hud, &did, &keys, &sim, &deck, dt);
            if let Some(cmd) = bag.command.take() {
                let from_menu = bag.from_menu;
                let (input, cmds) = (Input { yaw, pitch, ..Default::default() }, [cmd]);
                view.before_tick(&sim);
                record.add(&input, &cmds);
                past.note(&sim, &view, &input, &cmds);
                sim.step(&input, &cmds);
                view.after_tick(&sim, &feel, &mut snd);
                bag.show(&sim, from_menu);
            }
            if keys.hit("picture") {
                toast = save_picture(&root);
            }
            unsafe { ffi::EndDrawing() };
            if bag.sound {
                snd.play("tick", 0.5, 1.0);
            }
            if bag.rustle {
                snd.play("note", 0.8, 1.0);
            }
            // Back to everything first, if you hold something. Tab closes it all.
            let back = keys.hit("menu") || keys.hit("leave") && keys.on_pad || mouse.4;
            let held = back && bag.back();
            if (keys.hit("bag") || back && !held && !mouse.4) && !opened || unsafe { ffi::WindowShouldClose() } {
                let back = bag.from_menu;
                bag.close();
                if back {
                    menu.show();
                } else {
                    shown_again(&mut still, sim.run.as_ref().is_some_and(|r| !r.cards.is_empty()));
                    if sim.run.as_ref().is_some_and(|r| r.cards.is_empty()) {
                        unsafe { ffi::DisableCursor() };
                    }
                }
                keys.forget();
                meter.clear();
            }
            continue;
        }

        // Edited files take effect at once.
        if changed.try_iter().count() > 0 {
            feel.keep(&mut set);
            match reload(&root, &tweaks, &mut sim, &mut view, &mut g, &mut print, &set) {
                Ok((f, k)) => {
                    (feel, keys) = (f, k);
                    set.choices = choices(&sim);
                    fine.reload(&Files::new(&root, &sim.data.mods), &sim.data.raw);
                    deck.reload(&sim.data.raw);
                    snd.reload(&sim.data.raw);
                    // The old minute wouldn't go the same way with new numbers.
                    past.forget();
                    effect = effect.min(feel.list.len() - 1);
                    data_changed = true;
                    toast = ("Numbers changed".into(), false, 0.0);
                }
                // Halfway through a save, or a typo. The game goes on with the old numbers.
                Err(e) => toast = (e, true, -4.0),
            }
        }
        parts.was("files");

        // Choosing a card needs the mouse, and so does nothing else outside the menu.
        let choosing = sim.run.as_ref().is_some_and(|r| !r.cards.is_empty()) && watching.is_none();
        let over = sim.run.as_ref().is_some_and(|r| matches!(r.phase, Phase::Over(_)));
        if !over && ending.take().is_some() {
            view.fallen = None;
        }
        // First you see yourself fall, and then how it went.
        let falling = ending.as_ref().is_some_and(|e| !e.done());
        if (choosing || over && !falling) && !menu.open {
            if shown == 0.0 && choosing {
                unsafe { ffi::EnableCursor() };
            }
            shown += dt;
        } else if !choosing && !over {
            if shown > 0.0 && !menu.open {
                unsafe { ffi::DisableCursor() };
                // The jump of the mouse to the middle isn't you looking around.
                unsafe { ffi::GetMouseDelta() };
                still = 2;
            }
            shown = 0.0;
        }

        // The same button leaves a page of the menu, and then the menu.
        // The stall and the smith close with it too.
        let mut left = false;
        if keys.hit("menu") && !menu.open && choosing && sim.run.as_ref().is_some_and(|r| matches!(r.ask, sim::gifts::Ask::Stall | sim::gifts::Ask::Smith)) {
            if !deck.smith.back() {
                todo.push(Command::Leave);
            }
            left = true;
            keys.forget();
        }
        let back = keys.hit("menu") && menu.open && menu.page != Page::Home;
        // On the first page of the workshop there is no game to go back to.
        let stays = menu.shot(&feel).is_some();
        // The same key ends a short film, so it opens nothing meanwhile.
        let film = !menu.open && watching.is_none() && (falling || intro::active(&sim).is_some());
        if keys.hit("menu") && !back && !left && !stays && !film {
            if menu.open {
                menu.open = false;
                menu.playing = true;
            } else {
                menu.show();
            }
            unsafe { if menu.open || choosing { ffi::EnableCursor() } else { ffi::DisableCursor() } }
            keys.forget();
            feel.keep(&mut set);
            set.save(&root);
            meter.clear();
        }
        if skip.step(film, keys.skips(), sim.data.run.intro.hold, dt) && falling {
            ending.iter_mut().for_each(Ending::skip);
        }
        if !unsafe { ffi::IsWindowFocused() } && !menu.open && args.really.is_none() {
            menu.show();
            unsafe { ffi::EnableCursor() };
        }
        if keys.hit("full") {
            unsafe { ffi::ToggleBorderlessWindowed() };
        }

        // The first time the candle gets low, early in a run. And in the second room, that you can burn it.
        let new = |what: &str| !set.seen.iter().any(|s| s == what);
        if tip.is_none() && !choosing && !set.no_tips && watching.is_none() && let Some(r) = sim.run.as_ref().filter(|r| r.phase == Phase::Fight && !r.practice) {
            if r.room < 3 && r.wax < sim.data.run.candle.low && new("candle") {
                tip = Some(("candle", 0.0));
            } else if r.room >= 1 && r.time > 1.5 && r.light() > 0.5 && !r.flame.burning && new("burn") {
                tip = Some(("burn", 0.0));
            }
        }
        if !menu.open && let Some((what, age)) = &mut tip {
            *age += dt;
            // A moment first, so a jump you were already doing doesn't close it unread.
            if *age > 0.7 && keys.hit("jump") {
                set.seen.push(what.to_string());
                tip = None;
                set.save(&root);
                keys.forget();
            }
        }
        let choosing = choosing || tip.is_some();
        view.watch(keys.held("third") && !menu.open && !choosing && !over && watching.is_none());

        if !menu.open {
            played += dt;
            // The view turns every frame, long before the rules run.
            let near = keys.on_pad && near_enemy(&sim, keys.stick.slow_angle);
            let (mut mx, mut my) = unsafe { let d = ffi::GetMouseDelta(); (d.x, d.y) };
            if choosing || over || still > 0 {
                (mx, my) = (0.0, 0.0);
                still = (still - 1).max(0);
            }
            let up = if set.invert { -1.0 } else { 1.0 };
            // Slower while you look closer, so that it feels the same on the picture.
            let calm = view.calm_hand();
            let k = (keys.mouse_scale * set.mouse).to_radians() * calm;
            yaw -= mx * k;
            pitch -= my * k * up;
            let (sx, sy) = if choosing || over { (0.0, 0.0) } else { keys.look() };
            let slow = if near { keys.stick.slow_near } else { 1.0 } * set.stick * calm * dt;
            yaw -= sx * keys.stick.turn.to_radians() * slow;
            pitch -= sy * keys.stick.tilt.to_radians() * slow * up;
            pitch = pitch.clamp(-1.55, 1.55);
            yaw %= std::f32::consts::TAU;

            // A moment first, so a key you were already pressing doesn't choose for you.
            if choosing && tip.is_none() && deck.age > cards::READY && !deck.smith.open {
                for i in 0..5 {
                    if keys.hit(["card1", "card2", "card3", "card4", "card5"][i])
                        && let Some(which) = deck.at_place(i)
                    {
                        todo.push(Command::Pick(which));
                    }
                }
            }
            if !choosing && !over && keys.hit("talk") && (sim::gifts::at_stall(&sim) || sim::gifts::at_smith(&sim)) {
                todo.push(Command::Talk);
            }
            if over && shown > 0.8 && (keys.hit("jump") || keys.hit("restart")) {
                again = Some(sim.arms.weapon.clone());
            }
            let grey = !sim.in_run();
            for (k, w) in [("whip", "whip"), ("shotgun", "shotgun"), ("revolver", "revolver"), ("gauntlets", "gauntlets")] {
                if keys.hit(k) && grey {
                    todo.push(Command::Weapon(w.into()));
                }
            }
            if keys.hit("swap") && grey {
                todo.push(Command::Weapon(match sim.arms.weapon.as_str() { "whip" => "shotgun", "shotgun" => "revolver", "revolver" => "gauntlets", _ => "whip" }.into()));
            }
            // The Understudy: the second weapon on your back.
            if !grey && let Some(w) = sim.on_your_back().filter(|w| keys.hit("swap") || keys.hit(w)) {
                todo.push(Command::Weapon(w.into()));
            }
            if keys.hit("restart") && grey {
                todo.push(Command::Restart);
            }
            if keys.hit("crowd") && grey {
                if let Some(n) = crowd_line(&sim, &meter) {
                    crowd_note = Some(n);
                }
                todo.push(Command::Crowd(20));
                meter.clear();
            }
            if keys.hit("clear") && grey {
                if let Some(n) = crowd_line(&sim, &meter) {
                    crowd_note = Some(n);
                }
                todo.push(Command::ClearCrowd);
                view.clean();
                meter.clear();
            }
            if keys.hit("place") && grey {
                let l = &sim.map_def().place;
                if !l.is_empty() {
                    place = (place + 1) % l.len();
                    todo.push(Command::Place(l[place].id.clone()));
                    toast = (l[place].name.clone(), false, 0.5);
                }
            }
            if keys.hit("try") && !choosing && !over
                && let Some((id, _, all)) = set.choices.iter().find(|c| c.0 == sim.arms.weapon)
            {
                let now = set.seconds.get(id).and_then(|s| all.iter().position(|a| a == s)).unwrap_or(0);
                let next = &all[(now + 1) % all.len()];
                set.seconds.insert(id.clone(), next.clone());
                toast = (format!("Second attack: {next}"), false, 0.0);
            }
            if watching.is_none() {
                todo.extend(wanted(&set, &sim));
            }
            if keys.hit("overlay") {
                set.overlay ^= true;
            }
            let n = feel.list.len();
            // Not from a pad: its arrows are too easy to touch while playing.
            let by = if choosing || keys.on_pad { 0 } else { keys.hit("effect_down") as usize + keys.hit("effect_up") as usize * (n - 1) };
            if by > 0 {
                // The first press only shows which one it is.
                if effect_age < 2.2 {
                    effect = (effect + by) % n;
                }
                effect_age = 0.0;
            }
            let turn = if choosing || keys.on_pad { 0 } else { keys.hit("option_right") as i32 - keys.hit("option_left") as i32 };
            if turn != 0 {
                feel.change(effect, turn);
                effect_age = 0.0;
                snd.play("tick", 0.6, 1.0);
            }

            if view.freeze > 0.0 {
                view.freeze -= dt;
            } else if tip.is_none() {
                behind += dt * pace * sim::revolver::pace(&sim);
            }
            let walk = keys.walk();
            // The Marching Drum listens to the band. In a recording the beats are written down.
            let now = snd.beats();
            if now != beats && now.is_some() && watching.is_none() && sim.run.as_ref().is_some_and(|r| r.item("marching_drum")) {
                todo.push(Command::Beat);
            }
            beats = now;
            let began = Instant::now();
            let mut ran = 0;
            while behind >= DT {
                behind -= DT;
                let (input, cmds) = match watching.as_mut().map(|w| w.next()) {
                    Some(Some((i, c))) => {
                        (yaw, pitch) = (i.yaw, i.pitch);
                        (i, c)
                    }
                    Some(None) => {
                        watching = None;
                        toast = ("The recording is over. You play from here".into(), false, -2.0);
                        continue;
                    }
                    None => {
                        let i = Input { x: walk.0, z: walk.1, yaw, pitch, buttons: keys.buttons(&sim) | if film && keys.held("menu") { Input::JUMP } else { 0 } };
                        (i, std::mem::take(&mut todo))
                    }
                };
                view.before_tick(&sim);
                record.add(&input, &cmds);
                past.note(&sim, &view, &input, &cmds);
                sim.step(&input, &cmds);
                ran += 1;
                if cmds.iter().any(|c| matches!(c, Command::Place(_) | Command::Restart)) || sim.events.iter().any(|e| matches!(e, Event::Fell | Event::Room { .. })) {
                    yaw = sim.player.yaw;
                    pitch = 0.0;
                }
                view.after_tick(&sim, &feel, &mut snd);
                panels.note(&sim);
                if let Some(p) = moments(&sim, &feel, &set, &mut view, &mut keys, &mut snd, (yaw, pitch), watching.is_none()) {
                    // Everything else waits for him.
                    (passing, behind) = (Some(p), 0.0);
                }
                if let Some(t) = news(&sim) {
                    toast = (t.0, t.1, -0.6);
                }
                if let Some(Event::Over { end }) = sim.events.iter().find(|e| matches!(e, Event::Over { .. }))
                    && let Some(r) = sim.run.as_ref().filter(|_| watching.is_none() && !helped)
                {
                    let kept = (r.teeth as f32 * if end.home() { 1.0 } else { sim.data.run.teeth.keep } * nights::pays(&r.night)).round() as u32;
                    fresh = nights.over(&sim.data, r, *end, kept, day);
                    nights.save(&root);
                    runs.push(Gone { teeth: kept, weapon: r.weapon.clone(), room: r.fights + 1, end: format!("{end:?}").to_lowercase(), seconds: r.time as u32, kills: r.kills, cards: r.taken.len() as u32 });
                    feel::keep(&runs_file, &serde_json::to_string(&runs).unwrap_or_default());
                }
                if watching.is_none() && !helped {
                    if sim.events.iter().any(|e| matches!(e, Event::Letter { .. })) {
                        let _ = std::fs::remove_file(&grave_file);
                    }
                    let died = sim.events.iter().any(|e| matches!(e, Event::Over { end } if !end.home()));
                    if let Some(g) = sim::items::grave(&sim).filter(|_| died) {
                        feel::keep(&grave_file, &serde_json::to_string(&g).unwrap_or_default());
                    }
                }
                if sim.events.iter().any(|e| matches!(e, Event::Over { .. })) {
                    if feel.get("death", "on") > 0.0 {
                        ending = Ending::new(&sim, &view, (yaw, pitch), if set.fov > 0.0 { set.fov } else { view.pic.fov });
                    }
                    keep_run(&root, &sim, &record, data_changed, helped, &mut keeps);
                }
                // Somebody else's recording never becomes your best lap on disk.
                if laps.after_tick(&sim) && watching.is_none() {
                    feel::keep(&ghost_file, &serde_json::to_string(&laps.best).unwrap_or_default());
                    toast = ("New best lap".into(), false, -1.0);
                }
                if let Err(e) = sim.check() {
                    toast = (save_fault(&root, &e, &record, data_changed), true, -8.0);
                    let s = sim.map_def().spawn;
                    todo.push(Command::Place("yard".into()));
                    yaw = s.yaw.to_radians();
                }
                if view.freeze > 0.0 {
                    break;
                }
            }
            if ran > 0 {
                meter.rules_ms = meter.rules_ms * 0.95 + began.elapsed().as_secs_f32() * 1000.0 / ran as f32 * 0.05;
            }
            if let Some(e) = &mut ending {
                e.step(&mut view, &mut snd, dt);
                view.animate(&e.sim, &feel, yaw, pitch, 0.0, dt * e.pace());
            } else {
                // Everything stands still while you choose.
                view.animate(&sim, &feel, yaw, pitch, walk.0, if choosing || over { 0.0 } else { dt * pace });
            }
            let v = sim.player.vel.length();
            let k = ((v - 9.0) / 28.0).clamp(0.0, 1.0);
            snd.hum("wind", k * k.sqrt() * feel.get("wind", "volume"), 0.7 + k * 0.9, dt);
            let s = if sim.player.sliding && sim.player.on_ground { (sim.player.speed() / 24.0).min(1.0) } else { 0.0 };
            snd.hum("scrape", s * 0.7, 0.7 + s * 0.6, dt);
            let dread = sim.run.as_ref().filter(|_| !over).and_then(|r| r.neighbour).map_or(0.0, |n| 1.0 / (1.0 + n.at.distance(sim.player.pos) / 10.0));
            snd.hum("dread", dread, 0.8 + dread * 0.5, dt);
            view.steps(&feel, &mut snd);
            if view.rumble.1 > 0.0 && keys.on_pad {
                unsafe { ffi::SetGamepadVibration(0, view.rumble.0, view.rumble.0, view.rumble.1) };
                view.rumble.1 = 0.0;
            }
        } else {
            let k = snd.gust();
            snd.hum("wind", k * k.sqrt() * feel.get("wind", "volume"), 0.7 + k * 0.9, dt);
            snd.hum("scrape", 0.0, 1.0, dt);
            snd.hum("dread", 0.0, 1.0, dt);
        }
        parts.was("rules");
        // The band comes closer when you fight, and goes behind a door while there's something to choose.
        let mut heard = scene(&sim, &feel);
        if menu.open && !menu.playing {
            heard.mood = "menu";
        }
        heard.under = menu.open && menu.playing || choosing;
        snd.band(&heard, dt);
        snd.update();
        if let Some(e) = snd.fault.take() {
            toast = (e, true, -4.0);
        }
        if let Some(w) = again.take() {
            passing = None;
            view.still = None;
            tip = None;
            past.forget();
            keep_run(&root, &sim, &record, data_changed, helped, &mut keeps);
            keeps = !test && watching.is_none();
            // A new game each time, with its own luck and its own recording.
            let night = day.map_or_else(|| nights.next(&sim.data), |d| sim::night::daily(&sim.data, d as u64).0);
            let seed = night.seed.unwrap_or_else(|| SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(1, |d| d.as_millis() as u64));
            fresh.clear();
            sim = Sim::new(sim.data.clone(), &map, seed)?;
            record = Replay::new(&map, seed);
            sim.lap.best = laps.best.as_ref().map(|b| b.ticks);
            data_changed = false;
            helped = !tweaks.is_empty();
            todo.clear();
            if !w.is_empty() {
                // The night of the day is the same for everybody.
                if day.is_none() {
                    todo.extend(wanted(&set, &sim));
                    todo.extend(grave());
                }
                todo.extend([Command::Night(night), Command::Run(w)]);
                view.before_tick(&sim);
                record.add(&Input::default(), &todo);
                sim.step(&Input::default(), &std::mem::take(&mut todo));
                view.after_tick(&sim, &feel, &mut snd);
            }
            (yaw, pitch, behind) = (sim.player.yaw, 0.0, 0.0);
            keys.fresh();
            meter.clear();
        }
        parts.was("sound");
        weather.update(&sim, feel.get("weather", "on") > 0.0, if choosing || menu.open { 0.0 } else { dt });
        todo.extend(weather.wet().map(Command::Wet));
        // In the menu you see what you pick, and nothing on top of it.
        feel.sky = if menu.open { weather::Sky::default() } else { weather.now };
        // The workshop, if that's what is behind the menu.
        let den = menu.shot(&feel);
        if den.is_none() {
            view.follow(&sim, &mut g);
        }
        parts.was("streets getting ready");

        let which = menu.picked(&feel);
        preview.update(which, &mut feel, preview::With { g: &mut g, view: &mut view, sim: &sim, set: &set, keys: &keys, print: &print, fine: &fine, look: (yaw, pitch), window });
        let mut finish = match den {
            Some(shot) => view.in_den(&mut g, &sim.data, &feel, window, shot, menu::words::known(&set.weapon), dt)?,
            None => {
                let (seen, lens) = ending.as_ref().map_or((&sim, None), |e| (&e.sim, Some(e.lens())));
                let fov = if set.fov > 0.0 { set.fov } else { view.pic.fov };
                let auto = if lens.is_none() { intro::lens(&sim, (yaw, pitch), fov) } else { None };
                view.draw(&mut g, seen, &feel, &set, (yaw, pitch), if lens.is_some() { 1.0 } else { (behind / DT).min(1.0) }, laps.best.as_ref(), window, lens.as_ref().or(auto.as_ref()));
                let mut finish = view.finish(seen, &feel);
                ending.iter().for_each(|e| e.polish(&mut finish));
                finish
            }
        };
        if menu.open || over {
            // It warned you. Now it's only in the way of reading.
            finish.edge[3] *= 0.25;
            finish.lines = 0.0;
        }
        if !menu.open {
            finish.hush = deck.hush(&feel);
        }
        g.finish(&finish);
        parts.was("the world");
        if print.letters(&feel) || deck.pick(Picks::of(&feel)) {
            deck.reload(&sim.data.raw);
        }
        if !menu.open {
            deck.update(&sim, &print, &fine, window.1, dt);
            panels.update(&sim, &deck, &print, &fine, window.1, sim.run.as_ref().is_some_and(|r| r.waits()), dt);
        }
        for (name, volume, pitch) in deck.sounds.drain(..) {
            snd.play(name, volume, pitch);
        }
        unsafe {
            ffi::BeginDrawing();
            ffi::ClearBackground(gfx::rgba([0; 3], 1.0));
        }
        g.show(window, &finish);
        let hud = Hud::new(window.0, window.1, &print);
        let mut quit = false;
        menu.in_run = sim.in_run() && sim.run.as_ref().is_some_and(|r| !matches!(r.phase, Phase::Over(_)));
        if den.is_some() {
            gfx::rect(0.0, 0.0, hud.w, hud.h, [0; 3], view.den_dark());
        }
        if menu.open {
            let says = snd.shown().map(|(i, s)| (i, format!("You hear: {}", example(&sim, s))));
            let mut done = Did { back, dt, says, ..did(&keys) };
            if let Some(n) = preview.draw(&hud, &feel, done.mouse, done.click) {
                if let Some(i) = which {
                    feel.pick(i, n);
                }
                snd.play("tick", 0.6, 1.0);
                done.click = false;
            }
            let ask = menu.run(&hud, &done, &mut feel, &mut set, &keys, view.pic.fov, &mut nights, &sim.data.clone());
            match ask {
                Ask::Resume => {
                    menu.open = false;
                    menu.playing = true;
                    unsafe { ffi::DisableCursor() };
                    keys.forget();
                    feel.keep(&mut set);
                    set.save(&root);
                    meter.clear();
                }
                Ask::Run(_) | Ask::Practice | Ask::Daily => {
                    day = (ask == Ask::Daily).then(nights::today);
                    again = Some(match (ask, day) {
                        (Ask::Run(w), _) => w.into(),
                        (_, Some(day)) => sim::night::daily(&sim.data, day as u64).1,
                        _ => String::new(),
                    });
                    nights.save(&root);
                    menu.open = false;
                    menu.playing = true;
                    unsafe { ffi::DisableCursor() };
                    still = 2;
                    keys.forget();
                    feel.keep(&mut set);
                    set.save(&root);
                }
                Ask::Home => {
                    // A fresh grey room, for whoever practices next.
                    (day, again) = (None, Some(String::new()));
                    menu.playing = false;
                    menu.show();
                    feel.keep(&mut set);
                    set.save(&root);
                }
                Ask::Copy => {
                    let mut changed = vec![];
                    let old = shipped();
                    let now: toml::Table = ["movement", "look", "run", "weapons"]
                        .iter()
                        .filter_map(|k| Some((k.to_string(), sim.data.raw.get(*k)?.clone())))
                        .collect();
                    feel::differences(&old, &now, "", &mut changed);
                    let mut extra = vec![hud::minutes((played / DT) as u64)];
                    if let Some(b) = &laps.best {
                        extra.push(format!("best lap {} s", hud::clock(b.ticks)));
                    }
                    extra.extend(crowd_line(&sim, &meter).or(crowd_note.clone()));
                    extra.push(format!("{} runs today, {} in all", runs.len() - old_runs, runs.len()));
                    extra.extend(runs.iter().rev().take(12).map(Gone::line));
                    extra.extend(set.choices.iter().map(|(id, name, all)| format!("{name}, second attack: {}", set.seconds.get(id).unwrap_or(&all[0]))));
                    extra.extend(parts.lines());
                    extra.push(if keys.on_pad { "with a controller" } else { "with mouse and keyboard" }.into());
                    let text = feel.report(&changed, &extra);
                    let _ = std::fs::create_dir_all(root.join("save"));
                    let _ = std::fs::write(root.join("save/feel-report.txt"), &text);
                    unsafe { ffi::SetClipboardText(gfx::text(&text).as_ptr()) };
                    toast = ("Report copied. It's also in save/feel-report.txt".into(), false, -2.0);
                    snd.play("landed", 0.5, 1.0);
                }
                Ask::Photo => {
                    menu.open = false;
                    menu.playing = true;
                    feel.keep(&mut set);
                    set.save(&root);
                    let fov = if set.fov > 0.0 { set.fov } else { view.pic.fov };
                    photo.enter(&sim, &past, &mut view, (yaw, pitch), fov);
                    unsafe { ffi::DisableCursor() };
                }
                Ask::Bag => {
                    menu.open = false;
                    bag.show(&sim, true);
                    bag_new = true;
                    keys.forget();
                }
                Ask::Bench => {
                    // The frame that asked for it is still open.
                    unsafe { ffi::EndDrawing() };
                    feel.keep(&mut set);
                    let mut stage = bench::Stage { data: sim.data.clone(), view: &mut view, g: &mut g, feel: &mut feel, set: &set, keys: &keys, snd: &mut snd, print: &mut print, deck: &mut deck, fine: &fine };
                    measured = bench::run(&mut stage, false);
                    if let Some(r) = &measured {
                        let mut text = r.report();
                        for l in parts.lines() {
                            text += &format!("\nThe game itself, {l}");
                        }
                        let _ = std::fs::create_dir_all(root.join("save"));
                        let _ = std::fs::write(root.join("save/benchmark.txt"), &text);
                        unsafe { ffi::SetClipboardText(gfx::text(&text).as_ptr()) };
                    }
                    view.follow(&sim, &mut g);
                    meter.clear();
                    last = Instant::now();
                    continue;
                }
                Ask::Quit => quit = true,
                Ask::Show(i) => {
                    snd.play("tick", 0.5, 1.0);
                    snd.show(&feel.list, i);
                    feel.keep(&mut set);
                    set.save(&root);
                }
                Ask::Sound => {
                    snd.play("tick", 0.5, 1.0);
                    feel.keep(&mut set);
                    set.save(&root);
                }
                Ask::Nothing => {}
            }
        } else if sim.in_run() {
            view_hud(&hud, &sim, &feel, &view, None, &meter, &set, Some(&keys));
            let (m, click) = unsafe { (ffi::GetMousePosition(), ffi::IsMouseButtonPressed(0)) };
            if let Some(c) = deck.draw(&hud, &keys, (m.x, m.y), &sim, click && tip.is_none(), dt) {
                todo.push(match c {
                    Choice::Card(i) => Command::Pick(i),
                    Choice::Leave => Command::Leave,
                    Choice::Work(c) => c,
                });
                // The same button also jumps.
                keys.forget();
            }
            if !sim.run.as_ref().is_some_and(|r| r.waits()) {
                panels.draw(&hud);
            }
            if let Some(e) = &ending {
                e.draw(&hud);
            }
            hud.skip(&keys, &skip);
            hud.over(&sim, &keys, runs.iter().map(|r| r.room).max().unwrap_or(0), &fresh, shown);
            if let Some((what, age)) = tip {
                hud.tip(&keys, what, age);
            }
            hud.effect(&feel, effect, effect_age);
        } else {
            view_hud(&hud, &sim, &feel, &view, laps.best.as_ref(), &meter, &set, Some(&keys));
            hud.skip(&keys, &skip);
            hud.hints(&keys, if played < 14.0 && watching.is_none() && !table.open { 1.0 } else { 0.0 });
            hud.effect(&feel, effect, effect_age);
        }
        if toast.2 < 2.0 {
            hud.toast(&toast.0, toast.1, if menu.open { 0.862 } else { 0.66 });
        }
        if keys.hit("picture") {
            toast = save_picture(&root);
        }
        parts.was("everything on top");
        keys.burns = controls::Burns::of(&set.burns);
        unsafe {
            ffi::EndDrawing();
        }
        parts.was("waiting for the graphics card and the monitor");
        if !menu.open {
            parts.keep();
        }
        if args.really.is_some_and(|s| started.elapsed().as_secs_f32() > s) {
            println!("{}", parts.lines().join("\n"));
            break;
        }
        if quit {
            break;
        }
    }
    keep_run(&root, &sim, &record, data_changed, helped, &mut keeps);
    feel.keep(&mut set);
    set.save(&root);
    Ok(())
}

/// Something that happened in a run and needs a few words. The second part is whether it's bad.
fn news(sim: &Sim) -> Option<(String, bool)> {
    sim.run.as_ref()?;
    sim.events.iter().rev().find_map(|e| match e {
        Event::Poor => Some(("You don't have enough teeth for that".into(), true)),
        Event::ChurchKey { kind } => sim::items::door_words(*kind).map(|w| (format!("Church Key: {w} from the door you didn't take"), false)),
        Event::Neighbour { .. } => None,
        _ => None,
    })
}

/// Every weapon with more than one second attack, and their names.
fn choices(sim: &Sim) -> Vec<(String, String, Vec<String>)> {
    let all = sim.data.weapons.iter().filter(|(_, w)| !w.others.is_empty());
    all.map(|(id, w)| (id.clone(), w.name.clone(), std::iter::once(w.second_name.clone()).chain(w.others.keys().cloned()).collect())).collect()
}

/// What has to be changed in the game so it has the second attacks you chose.
fn wanted(set: &Settings, sim: &Sim) -> Vec<Command> {
    let pick = |from: &std::collections::BTreeMap<String, String>, id: &str, all: &[String]| from.get(id).filter(|n| all.contains(n)).unwrap_or(&all[0]).clone();
    let differs = set.choices.iter().filter(|(id, _, all)| pick(&set.seconds, id, all) != pick(&sim.seconds, id, all));
    differs.map(|(id, _, all)| Command::Second { weapon: id.clone(), name: pick(&set.seconds, id, all) }).collect()
}

/// Saves what is on the screen, and says so.
fn save_picture(root: &Path) -> (String, bool, f32) {
    let n = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis());
    let _ = std::fs::create_dir_all(root.join("save"));
    let img = unsafe {
        ffi::rlDrawRenderBatchActive();
        ffi::LoadImageFromScreen()
    };
    match gfx::save_png(img, &root.join(format!("save/picture-{n}.png"))) {
        Ok(()) => (format!("Saved save/picture-{n}.png"), false, 0.0),
        Err(e) => (e, true, 0.0),
    }
}

/// The mouse after photo mode: free if there are cards to choose, and its jump isn't you looking around.
fn shown_again(still: &mut i32, choosing: bool) {
    if choosing {
        unsafe { ffi::EnableCursor() };
    }
    *still = 2;
}

#[allow(clippy::too_many_arguments)]
fn view_hud(hud: &Hud, sim: &Sim, feel: &Feel, view: &View, ghost: Option<&Ghost>, meter: &Meter, set: &Settings, keys: Option<&Controls>) {
    if intro::draw(hud, sim) {
        return;
    }
    hud.numbers(feel, view);
    hud.crosshair(sim, feel, view);
    hud.ammo(sim, keys);
    hud.run(sim, view, keys, set.overlay);
    view.doors.notes(hud, sim, view);
    if set.overlay && !sim.in_run() {
        hud.overlay(sim, view, ghost.filter(|_| set.ghost), meter);
    }
}

fn crowd_line(sim: &Sim, meter: &Meter) -> Option<String> {
    let n = sim.enemies.iter().filter(|e| e.crowd).count();
    let (fps, slow) = meter.fps();
    (n > 0).then(|| format!("{n} runners: {fps:.0} fps, slowest {slow:.0}"))
}

fn reload(root: &Path, tweaks: &BTreeMap<String, toml::Value>, sim: &mut Sim, view: &mut View, g: &mut Gfx, print: &mut Print, set: &Settings) -> Result<(Feel, Controls), String> {
    let mut data = Data::load(root)?;
    if !tweaks.is_empty() {
        for (path, v) in tweaks {
            console::put(&mut data.raw, path, v)?;
        }
        data = Data::from_table(data.raw, data.mods)?;
    }
    let data = Arc::new(data);
    let feel = Feel::load(&data.raw, set)?;
    let keys = Controls::load(&data.raw)?;
    view::Picture::load(&data.raw)?;
    let files = Files::new(root, &data.mods);
    sim.set_data(data)?;
    view.rebuild(sim, g, &files)?;
    print.reload(&files);
    Ok((feel, keys))
}

fn save_fault(root: &Path, e: &str, record: &Replay, changed: bool) -> String {
    let dir = root.join("reports");
    let _ = std::fs::create_dir_all(&dir);
    let name = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let path = dir.join(format!("played-{name}.json"));
    let v = serde_json::json!({ "problem": e, "tick": record.ticks(), "numbers_changed_while_playing": changed, "replay": record });
    match std::fs::write(&path, v.to_string()) {
        Ok(()) => format!("Something impossible happened: {e}\nA recording is in {}", path.display()),
        Err(w) => format!("Something impossible happened: {e}\nThe recording couldn't be saved: {w}"),
    }
}

/// Writes down a run that is over, in save/recordings. Only once, and nothing that was too short to learn from.
fn keep_run(root: &Path, sim: &Sim, record: &Replay, changed: bool, helped: bool, keeps: &mut bool) {
    if !*keeps || !sim.run.as_ref().is_some_and(|r| !r.practice && r.time > 20.0) {
        return;
    }
    *keeps = false;
    let when = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let about = sim::replay::About { changed, helped, when, ..sim::replay::About::of(sim, "person") };
    let dir = root.join("save/recordings");
    let bytes = record.pack(&about);
    let to = dir.join(format!("{when}-{}.run", about.weapon));
    if let Err(e) = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&to, bytes)) {
        eprintln!("the recording couldn't be kept: {}: {e}", to.display());
    }
}

/// Whether a living enemy is close to the middle of the view. Only slows the stick, never moves the aim.
fn near_enemy(sim: &Sim, degrees: f32) -> bool {
    let (eye, look) = (sim.player.eye(&sim.data.movement), sim.player.look());
    sim.enemies.iter().filter(|e| e.alive()).any(|e| {
        let d = &sim.data.enemies[&e.kind];
        let to = e.middle(d) - eye;
        let far = to.length();
        let wide = (d.width * 0.5 / far.max(0.5)).atan() + degrees.to_radians();
        far < 45.0 && to.dot(look) / far.max(0.01) > wide.cos() && sim.solid.ray(eye, to / far.max(0.01), far).1.is_none()
    })
}

fn did(keys: &Controls) -> Did {
    unsafe {
        let hit = |k: i32| ffi::IsKeyPressed(k) || ffi::IsKeyPressedRepeat(k);
        let pad = |b: i32| ffi::IsGamepadAvailable(0) && ffi::IsGamepadButtonPressed(0, b);
        let m = ffi::GetMousePosition();
        let d = ffi::GetMouseDelta();
        Did {
            up: hit(265) || keys.nudge.1 < 0,
            down: hit(264) || keys.nudge.1 > 0,
            left: hit(263) || keys.nudge.0 < 0,
            right: hit(262) || keys.nudge.0 > 0,
            enter: hit(257) || pad(7),
            verdict: if hit(49) || pad(8) {
                Some(Verdict::Like)
            } else if hit(50) || pad(5) {
                Some(Verdict::Maybe)
            } else if hit(51) || pad(6) {
                Some(Verdict::No)
            } else {
                None
            },
            mouse: (m.x, m.y),
            click: ffi::IsMouseButtonPressed(0),
            mouse_moved: d.x != 0.0 || d.y != 0.0,
            wheel: ffi::GetMouseWheelMove(),
            ..Default::default()
        }
    }
}

/// Pictures of one model from any side.
fn portraits(args: &Args, name: &str, files: &Files, pic: &view::Picture, g: &mut Gfx, feel: &Feel, size: (i32, i32)) -> Result<(), String> {
    let (parts, low, high) = models::portrait(files, name, args.room.unwrap_or(0) as usize)?;
    let target = unsafe { ffi::LoadRenderTexture(size.0, size.1) };
    let mid = (low + high) * 0.5;
    let far = (high - low).length() * 1.15;
    for (turn, file) in &args.shots {
        let at = mid + Quat::from_euler(EulerRot::YXZ, turn.to_radians(), -0.15, 0.0) * sim::Vec3::new(0.0, 0.0, -far);
        view::surfaces(g, feel, pic, size);
        g.begin(at, at, &gfx::Air { candle: 0.0, far: 1000.0, ..pic.air });
        let cam = gfx::Camera { at, to: mid, up: sim::Vec3::Y, fov: 45.0 };
        g.camera(&cam, far as f64 * 0.05, far as f64 * 4.0, |g| {
            g.probe(&light::Probe { around: sim::Vec3::splat(0.35), lamps: sim::Vec3::new(0.55, 0.38, 0.2), moon: 1.0 });
            g.pattern(if far < 2.0 { 0.6 } else { 4.0 });
            for (m, at) in &parts {
                g.draw(m, *at);
            }
        });
        g.end();
        let finish = view::polish(feel, (22.5f32).to_radians().tan(), 0.0);
        g.finish(&finish);
        unsafe { ffi::BeginTextureMode(target) };
        g.show(size, &finish);
        unsafe {
            ffi::EndTextureMode();
            let mut img = ffi::LoadImageFromTexture(target.texture);
            ffi::ImageFlipVertical(&mut img);
            gfx::save_png(img, Path::new(file))?;
        }
    }
    Ok(())
}

/// What an example on the Sound page is playing, for people.
fn example(sim: &Sim, what: &str) -> String {
    match what {
        "reload" => "the reload".into(),
        "heavy" => "the revolver".into(),
        "cock" => "the hammer going back".into(),
        "shell" => "a shell for the shotgun".into(),
        "chamber" => "a round for the revolver".into(),
        kind => sim.data.enemies.get(kind).map_or(kind, |e| &e.name).into(),
    }
}

/// What the picture and the sounds do right after one step of the rules, whoever asked for that step: the candle gets
/// longer with every press, and the Gentleman's film begins when he walks in. `yours` is false for a recording.
#[allow(clippy::too_many_arguments)]
fn moments(sim: &Sim, feel: &Feel, set: &Settings, view: &mut View, keys: &mut Controls, snd: &mut Sounds, look: (f32, f32), yours: bool) -> Option<Passing> {
    let fuel = keys.fuel().filter(|_| yours);
    view.fuel(fuel.map(|f| f.0));
    if let Some((full, true)) = fuel {
        view.feed(snd, sim.player.pos, full);
    }
    if !yours || feel.get("passing", "on") <= 0.0 || !sim.events.iter().any(|e| matches!(e, Event::Small { calm: true, .. })) {
        return None;
    }
    let p = Passing::new(sim, view, look, if set.fov > 0.0 { set.fov } else { view.pic.fov })?;
    snd.play("passing", 1.0, 1.0);
    Some(p)
}

/// What the band should know about this moment.
fn scene(sim: &Sim, feel: &Feel) -> sound::Scene {
    let run = sim.run.as_ref();
    let mood = match run.map(|r| &r.phase) {
        Some(Phase::Over(end)) if end.home() => "won",
        Some(Phase::Over(_)) => "lost",
        _ if sim::boss::quiet(sim) => "quiet",
        // The boss has all of the band, and when it's down they play the end.
        Some(_) if run.is_some_and(|r| r.boss.as_ref().is_some_and(|b| b.over.is_some())) => "end",
        Some(Phase::Fight) if run.is_some_and(|r| r.boss.is_some()) => "boss",
        Some(Phase::Fight) if run.is_some_and(|r| r.ash > 0) => "ash",
        Some(Phase::Fight) => "fight",
        _ if sim.map_def().room.as_ref().is_some_and(|r| r.stall.is_some()) => "stall",
        _ => "calm",
    };
    // The songs grow while a boss comes closer: a third of the act each.
    let part = match run {
        _ if matches!(mood, "end" | "boss") => mood,
        _ if mood == "stall" => "",
        Some(r) if r.place().kind == sim::run::Stop::Boss => "boss",
        Some(r) if r.ash == 0 => {
            let due = |act: usize| r.due(&sim.data, act) * 60.0;
            let act = r.place().act;
            let from = if act > 0 { due(act - 1) } else { 0.0 };
            match (r.time - from) / (due(act) - from).max(1.0) {
                x if x < 0.33 => "small",
                x if x < 0.66 => "middle",
                _ => "big",
            }
        }
        _ => "big",
    };
    sound::Scene {
        mood,
        part,
        room: run.map_or(0, |r| r.room as usize),
        act: run.map_or(0, |r| r.place().act),
        clean: run.map_or(0, |r| r.clean),
        people: sim.enemies.iter().filter(|e| e.alive()).count(),
        near: sim.enemies.iter().filter(|e| e.alive()).map(|e| (1.15 - e.pos.distance(sim.player.pos) / 13.0).clamp(0.0, 1.0)).sum(),
        speed: sim.player.vel.length(),
        life: run.filter(|r| r.phase == Phase::Fight).map_or(1.0, |r| (r.wax / sim.data.run.candle.low).clamp(0.0, 1.0)),
        under: false,
        // "far" is as it was mixed.
        volume: (feel.get("band", "volume") / 0.7).min(1.4),
        // Then not even the crickets.
        night: feel.get("band", "night") * if mood == "quiet" { 0.25 } else { 1.0 },
        // Quiet from the grey room on, and only what falls can be heard.
        rain: feel.get("rain", "amount"),
        storm: feel.sky.storm,
        burning: run.is_some_and(|r| r.flame.burning),
        // The band takes a breath with you.
        drunk: run.filter(|r| r.quirks.sways).map_or(0.0, |_| (sim.tick as f32 / sim::HZ as f32 * 1.3).sin()) - 6.0 * (1.0 - sim::revolver::pace(sim)),
    }
}

/// For pictures: something an item does, as if it just happened.
fn see(sim: &mut Sim, what: &str, ago: f32) {
    let (me, ahead) = (sim.player.pos, sim.player.look().with_y(0.0).normalize_or_zero());
    let q = sim.run.as_ref().and_then(|r| r.quirks.pair);
    if what == "steam" {
        if let Some(r) = &mut sim.run {
            r.steam = ago.clamp(0.0, 1.0);
        }
        return;
    }
    let e = match what {
        "kneel" => {
            sim.enemies.iter_mut().for_each(|e| (e.kneel, e.act) = (1.0, sim::enemy::Act::Rest(1.0)));
            Event::Kneel
        }
        // Somebody right in front of you, for what you do with your second attack.
        "near" => {
            let near = sim.enemies.iter_mut().filter(|e| e.alive()).min_by(|a, b| a.pos.distance(me).total_cmp(&b.pos.distance(me)));
            if let Some(e) = near {
                (e.pos, e.vel) = (me + ahead * 2.4, sim::Vec3::ZERO);
            }
            return;
        }
        "stomp" => Event::Stomp { at: me + ahead * 2.0, wide: 5.0 },
        "drum" => Event::Drum { count: 4, of: 4 },
        "stub" => {
            if let Some(r) = &mut sim.run {
                (r.wax, r.quirks.stub) = (0.0, 4.0);
            }
            Event::Stub
        }
        "offering" => {
            if let Some(r) = &mut sim.run {
                r.flame.offers.push(me + ahead * 4.0);
            }
            return;
        }
        "letter" => {
            if let Some(r) = &mut sim.run {
                r.quirks.letter = Some(me + ahead * 3.0);
            }
            return;
        }
        "shared" => {
            let Some((a, b)) = q else { return };
            let at = |id| sim.enemy(id).map_or(me, |e| e.pos + sim::Vec3::Y * 1.2);
            Event::Shared { from: at(a), to: at(b) }
        }
        _ => return,
    };
    sim.events.push(e);
}

/// One picture of a film: the second, and where it's seen from if not from your eyes.
struct Frame {
    when: f32,
    lens: Option<view::Lens>,
}

impl Frame {
    /// SECONDS, or SECONDS X Y Z YAW PITCH TILT FOV LIGHT FOG YOU, in metres and degrees. YOU is 1 to be in the picture.
    fn read(line: &str) -> Option<Frame> {
        let n: Vec<f32> = line.split_whitespace().map(|w| w.parse().ok()).collect::<Option<_>>()?;
        let lens = match n[..] {
            [_] => None,
            [_, x, y, z, yaw, pitch, tilt, fov, light, fog, you] => Some(view::Lens { at: sim::Vec3::new(x, y, z), yaw: yaw.to_radians(), pitch: pitch.to_radians(), tilt: tilt.to_radians(), fov, light, fog, you: you > 0.0 }),
            _ => return None,
        };
        Some(Frame { when: n[0], lens })
    }
}

/// Plays without a window at a steady 60 pictures a second and saves some of them.
#[allow(clippy::too_many_arguments)]
fn shots(
    args: &Args,
    mut todo: Vec<Command>,
    watch: Option<Replay>,
    sim: &mut Sim,
    view: &mut View,
    g: &mut Gfx,
    feel: &mut Feel,
    set: &mut Settings,
    keys: &Controls,
    snd: &mut Sounds,
    print: &mut Print,
    deck: &mut Deck,
    fine: &Fine,
    size: (i32, i32),
) -> Result<(), String> {
    let mut inputs: Vec<(Input, Vec<Command>)> = vec![];
    for r in watch.into_iter().flat_map(|w| w.runs) {
        for i in 0..r.ticks {
            inputs.push((r.input, if i == 0 { r.commands.clone() } else { vec![] }));
        }
    }
    if let Some((name, at)) = &args.outside {
        view.set_outside(name, *at)?;
    }
    let target = unsafe { ffi::LoadRenderTexture(size.0, size.1) };
    let mut list = args.shots.clone();
    list.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut meter = Meter::default();
    let mut menu = Menu::new();
    // Somebody's, who has seen a bit of everything.
    let now = sim.data.clone();
    let mut nights = nights::Nights { kings: [4, 1, 0], chosen: args.night.clone(), ..Default::default() };
    let today = nights::today();
    nights.days = [(today, 14, false), (today - 1, 27, true), (today - 2, 9, false)].map(|(d, rooms, king)| (d, nights::Day { tries: 1, rooms, seconds: rooms * 47, king })).into();
    set.all_open = args.open;
    let mut laps = Laps { run: Ghost::default(), best: None };
    let mut tick = 0;
    let mut hands = Input { yaw: sim.player.yaw, ..Default::default() };
    snd.ideas = sound::Ideas::of(feel);
    if args.film.is_some() {
        snd.wait();
    }
    let mut film = match &args.film {
        Some((frames, out)) => {
            snd.film = Some(vec![]);
            Some((frames.iter(), std::fs::File::create(format!("{out}.rgb")).map_err(|e| format!("{out}.rgb: {e}"))?))
        }
        None => None,
    };
    // A film can be slower than the game, so it goes tick by tick.
    let steps = if film.is_some() { 1 } else { 2 };
    let mut before = hands;
    for (when, file) in list {
        while (tick as f32) * DT < when {
            snd.at = tick as f32 * DT;
            before = hands;
            for _ in 0..steps {
                let mut cmds = std::mem::take(&mut todo);
                if let Some((i, c)) = inputs.get(tick) {
                    hands = *i;
                    cmds.extend(c.clone());
                }
                if let Some((button, ago)) = args.act {
                    let left = when - tick as f32 * DT;
                    hands.buttons = if left <= ago + DT * 0.5 && (args.hold || left > ago - 0.05) { button } else { 0 };
                    if let Some((high, pitch)) = args.drop.filter(|_| (left - ago).abs() < DT * 0.5) {
                        let p = &mut sim.player;
                        (p.pos.y, p.on_ground) = (p.pos.y + high, false);
                        view.last_pos = p.pos;
                        p.peak = p.pos.y;
                        hands.pitch = pitch.to_radians();
                    }
                    hands.z = (args.ahead && left <= ago + 0.5) as u8 as f32;
                    if left <= ago && left > ago - 0.3 {
                        hands.yaw += args.turn * DT / 0.3;
                    }
                    if button == Input::RELOAD && left > ago {
                        sim.arms.loaded = sim.arms.loaded.min(1);
                    }
                }
                view.before_tick(sim);
                sim.step(&hands, &cmds);
                if inputs.is_empty() {
                    hands.yaw = sim.player.yaw;
                }
                if let Some((what, when_ago)) = args.see.as_ref().filter(|s| (when - tick as f32 * DT - s.1).abs() < DT * 0.5) {
                    see(sim, what, *when_ago);
                }
                view.after_tick(sim, feel, snd);
                if film.is_some() {
                    let heard = scene(sim, feel);
                    snd.band(&heard, DT);
                }
                view.follow(sim, g);
                laps.after_tick(sim);
                tick += 1;
            }
            if let Some(r) = sim.run.as_mut().filter(|_| !args.cards.is_empty()) {
                r.cards = args.cards.clone();
                r.cards.iter_mut().filter(|_| args.stall).for_each(|c| c.price = 35);
                r.ask = if args.stall { sim::gifts::Ask::Stall } else if matches!(r.cards[..], [Card { what: Thing::Item(_), .. }]) { sim::gifts::Ask::Found } else { sim::gifts::Ask::LevelUp };
            }
            if let Some([x, y, z, yaw, pitch]) = args.from {
                (sim.player.pos, sim.player.vel) = (sim::Vec3::new(x, y, z), sim::Vec3::ZERO);
                (view.last_pos, sim.player.on_ground) = (sim.player.pos, true);
                (hands.yaw, hands.pitch) = (yaw.to_radians(), pitch.to_radians());
                sim.player.yaw = hands.yaw;
            }
            if let Some(e) = args.meet.and_then(|_| sim.enemy(sim.run.as_ref()?.small.as_ref()?.id)) {
                // From the side the room is on.
                let to = (sim::Vec3::new(0.0, e.pos.y, 0.0) - e.pos).normalize_or_zero();
                let at = e.pos + to * args.meet.unwrap_or(6.0);
                let look = e.pos + sim::Vec3::Y * 2.0 - at - sim::Vec3::Y * 1.6;
                (sim.player.pos, sim.player.vel) = (at, sim::Vec3::ZERO);
                view.last_pos = at;
                (hands.yaw, hands.pitch) = sim::angles_to(look);
                sim.player.yaw = hands.yaw;
            }
            if tick == 2 {
                for card in args.give.iter().filter(|c| matches!(c.what, Thing::Stat(_))) {
                    if let Some(r) = &mut sim.run {
                        r.cards = vec![card.clone()];
                    }
                    sim::run::pick(sim, 0);
                }
            }
            if let (Some(m), Some(r)) = (args.clock.filter(|_| tick == 2), &mut sim.run) {
                r.time = m * 60.0;
            }
            for l in args.first.iter().filter(|_| tick == 4).flat_map(|t| t.split(';')).filter(|l| !l.trim().is_empty()) {
                let acts = Console::default().enter(l.trim(), &Now { sim, feel, changed: &BTreeMap::new() });
                todo.extend(acts.into_iter().filter_map(|a| if let Act::Do(c) = a { Some(c) } else { None }));
            }
            if let Some(far) = args.meet.filter(|_| tick == 2 && sim.run.as_ref().is_some_and(|r| r.small.is_none())) {
                // Nobody big here: then somebody ordinary, right in front of you.
                let at = sim.player.pos + sim::look_dir(sim.player.yaw, 0.0) * far;
                let e = sim::enemy::Enemy::new(9000, "reveller", &sim.data.enemies["reveller"], at, sim.player.yaw + std::f32::consts::PI);
                sim.enemies.push(e);
            }
            if let Some(n) = args.crowd.filter(|_| tick == 2) {
                sim.step(&Input::default(), &[Command::Crowd(n)]);
            }
            if args.shop && tick == 4 && sim.run.is_some() {
                sim::gifts::through(sim, sim::data::DoorKind::Shop);
                let next = sim.run.as_ref().map_or(0, |r| r.room + 1);
                todo.push(Command::Room(next));
            }
            if let Some(k) = args.take.filter(|_| tick == 20) {
                sim::gifts::through(sim, k);
            }
            if args.talk && tick == 20 {
                todo.push(Command::Talk);
            }
            if let Some(which) = args.buy.iter().enumerate().find(|(i, _)| tick == 40 + *i * 20).and_then(|(_, n)| deck.at_place(n.saturating_sub(1))) {
                todo.push(Command::Pick(which));
            }
            if let (Some(r), Some(end)) = (sim.run.as_mut(), args.end) {
                r.phase = Phase::Over(end);
            }
            if args.over && sim.run.as_ref().is_some_and(|r| r.phase == Phase::Fight) {
                sim.enemies.clear();
                sim::run::empty(sim);
            }
            if let Some(r) = sim.run.as_mut().filter(|r| r.phase == Phase::Clear && !args.doors.is_empty()) {
                r.doors = args.doors.clone();
                if args.boss_next {
                    let act = r.place().act;
                    let map = sim.data.run.act[act].boss[0].clone();
                    r.plan.truncate(r.room as usize + 1);
                    r.plan.push(sim::run::Place { map, act, kind: sim::run::Stop::Boss, ash: false });
                }
            }
            if let (Some(r), Some(n)) = (sim.run.as_mut(), args.teeth) {
                r.teeth = n;
            }
            if let (Some(r), Some(c)) = (sim.run.as_mut(), args.curse) {
                (r.curse, r.cursed_in) = (Some(sim::gifts::Curse::ALL[c.min(2)]), r.room.wrapping_sub(1));
            }
            if let (Some(r), Some(w)) = (sim.run.as_mut(), args.wax) {
                r.wax = w;
            }
            print.letters(feel);
            deck.update(sim, print, fine, size.1, steps as f32 * DT);
            meter.add(steps as f32 * DT);
            if let Some(name) = args.weather.as_ref().filter(|_| sim.run.is_some()) {
                let mut w = weather::Weather::default();
                w.set(sim, name)?;
                feel.sky = w.now;
            }
            view.animate(sim, feel, hands.yaw, hands.pitch, hands.x, steps as f32 * DT);
        }
        if let Some(name) = &args.weather {
            let mut w = weather::Weather::default();
            w.set(sim, name)?;
            feel.sky = w.now;
            if args.bolt {
                feel.sky.bolt = 1.0;
            }
        }
        view.follow(sim, g);
        if let Some((frames, out)) = &mut film {
            use std::io::Write;
            let k = (1.0 - (tick as f32 * DT - when) / DT).clamp(0.0, 1.0);
            let look = (before.yaw + sim::angle_diff(hands.yaw, before.yaw) * k, before.pitch + (hands.pitch - before.pitch) * k);
            let frame = frames.next();
            let given = frame.as_ref().and_then(|f| f.lens.as_ref());
            let fov = if set.fov > 0.0 { set.fov } else { view.pic.fov };
            let auto = if given.is_none() { intro::lens(sim, look, fov) } else { None };
            view.draw(g, sim, feel, set, look, k, None, size, given.or(auto.as_ref()));
            let finish = view.finish(sim, feel);
            g.finish(&finish);
            unsafe {
                ffi::BeginTextureMode(target);
                ffi::ClearBackground(gfx::rgba([0; 3], 1.0));
                g.show(size, &finish);
                ffi::EndTextureMode();
                let mut img = ffi::LoadImageFromTexture(target.texture);
                ffi::ImageFlipVertical(&mut img);
                ffi::ImageFormat(&mut img, 4);
                let ok = out.write_all(std::slice::from_raw_parts(img.data as *const u8, (img.width * img.height * 3) as usize));
                ffi::UnloadImage(img);
                ok.map_err(|e| e.to_string())?;
            }
            // Where everybody is, to know where to put the camera.
            let who: Vec<String> = sim.enemies.iter().filter(|e| e.alive()).map(|e| format!("{:.2},{:.2},{:.2}", e.pos.x, e.pos.y, e.pos.z)).collect();
            println!("at {when:.4} me {:.3} {:.3} {:.3} {:.2} {:.2} who {}", sim.player.pos.x, sim.player.pos.y, sim.player.pos.z, hands.yaw.to_degrees(), hands.pitch.to_degrees(), who.join(" "));
            continue;
        }
        if let Some(at) = &args.bag {
            let mut bag = Bag::default();
            bag.show(sim, false);
            bag.point(at.parse().unwrap_or(usize::MAX), args.hold);
            let steps: Vec<(i32, i32)> = at.split(',').filter_map(|w| Some(match w { "left" => (-1, 0), "right" => (1, 0), "up" => (0, -1), "down" => (0, 1), "pull" => (0, 0), w if w.contains('/') => (0, 0), _ => return None })).collect();
            // 400/300 puts the mouse there.
            let to: Vec<Option<(f32, f32)>> = at.split(',').map(|w| w.split_once('/').and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?)))).collect();
            let mut mouse = (0.0, 0.0);
            for _ in 0..20 {
                bag.update(deck, sim, print, fine, size);
            }
            // Half a second for each arrow, on the hidden window.
            for i in 0..steps.len() * 30 {
                view.on_stage(g, sim, feel, size, bag.focus(), 0.0, i == 0, 1.0 / 60.0);
                bag.update(deck, sim, print, fine, size);
                let hud = Hud::new(size.0, size.1, print);
                let step = if i % 30 == 1 { steps[i / 30] } else { (0, 0) };
                let pull = i % 30 == 1 && at.split(',').nth(i / 30) == Some("pull");
                let moved = to[i / 30].filter(|_| i % 30 == 1);
                mouse = moved.unwrap_or(mouse);
                bag.run(&hud, &bag::Did { stage: view.places_on_stage(), step, pull, mouse, mouse_moved: moved.is_some(), ..Default::default() }, keys, sim, deck, 1.0 / 60.0);
            }
            let finish = view.on_stage(g, sim, feel, size, args.look_at.clone().map_or(bag.focus(), view::Focus::Place), 0.0, steps.is_empty(), 0.0);
            g.finish(&finish);
            unsafe { ffi::BeginTextureMode(target) };
            g.show(size, &finish);
            let hud = Hud::new(size.0, size.1, print);
            bag.run(&hud, &bag::Did { stage: view.places_on_stage(), mouse, ..Default::default() }, keys, sim, deck, 0.0);
            unsafe {
                ffi::EndTextureMode();
                let mut img = ffi::LoadImageFromTexture(target.texture);
                ffi::ImageFlipVertical(&mut img);
                gfx::save_png(img, Path::new(&file))?;
            }
            println!("{file}: what you carry");
            continue;
        }
        let mut table = Table::default();
        if let Some(t) = &args.table {
            table.show();
            if !table.named(t) {
                return Err(format!("no shelf \"{t}\""));
            }
        }
        let mut console = Console::default();
        let none = BTreeMap::new();
        if let Some(t) = &args.console {
            let mut all: Vec<&str> = t.split(';').collect();
            let last = all.pop().unwrap_or_default();
            for l in all {
                let acts = console.enter(l.trim(), &Now { sim, feel, changed: &none });
                let cmds: Vec<Command> = acts.into_iter().filter_map(|a| if let Act::Do(c) = a { Some(c) } else { None }).collect();
                sim.step(&hands, &cmds);
            }
            // With nothing after the last ; it stays closed.
            console.open = !last.is_empty() || !t.contains(';');
            console.typed(last);
        }
        if let Some(t) = args.dying {
            let mut e = Ending::new(sim, view, (hands.yaw, hands.pitch), if set.fov > 0.0 { set.fov } else { view.pic.fov }).ok_or("--dying needs --end killed or unmasked")?;
            for _ in 0..(t * 60.0).round() as u32 {
                e.step(view, snd, 1.0 / 60.0);
                view.animate(&e.sim, feel, hands.yaw, hands.pitch, 0.0, e.pace() / 60.0);
            }
            print.letters(feel);
            view.draw(g, &e.sim, feel, set, (hands.yaw, hands.pitch), 1.0, None, size, Some(&e.lens()));
            let mut finish = view.finish(&e.sim, feel);
            e.polish(&mut finish);
            g.finish(&finish);
            unsafe { ffi::BeginTextureMode(target) };
            g.show(size, &finish);
            let hud = Hud::new(size.0, size.1, print);
            e.draw(&hud);
            if e.done() {
                hud.over(sim, keys, 5, &[], t - 3.0);
            }
            unsafe {
                ffi::EndTextureMode();
                let mut img = ffi::LoadImageFromTexture(target.texture);
                ffi::ImageFlipVertical(&mut img);
                gfx::save_png(img, Path::new(&file))?;
            }
            view.fallen = None;
            println!("{file}: you die");
            continue;
        }
        if let Some(t) = args.passing {
            let mut p = Passing::new(sim, view, (hands.yaw, hands.pitch), if set.fov > 0.0 { set.fov } else { view.pic.fov }).ok_or("the Gentleman isn't here")?;
            for _ in 0..(t * 60.0).round() as u32 {
                p.step(view, 1.0 / 60.0);
            }
            print.letters(feel);
            view.follow(&p.sim, g);
            view.draw(g, &p.sim, feel, set, (hands.yaw, hands.pitch), 1.0, None, size, Some(&p.lens()));
            let mut finish = view.finish(&p.sim, feel);
            p.polish(&mut finish);
            g.finish(&finish);
            unsafe { ffi::BeginTextureMode(target) };
            g.show(size, &finish);
            p.draw(&Hud::new(size.0, size.1, print));
            unsafe {
                ffi::EndTextureMode();
                let mut img = ffi::LoadImageFromTexture(target.texture);
                ffi::ImageFlipVertical(&mut img);
                gfx::save_png(img, Path::new(&file))?;
            }
            view.still = None;
            println!("{file}: the Gentleman walks by");
            continue;
        }
        let shot_look = (hands.yaw + if args.back { std::f32::consts::PI } else { 0.0 }, hands.pitch);
        let fov = if set.fov > 0.0 { set.fov } else { view.pic.fov };
        let auto = intro::lens(sim, shot_look, fov);
        view.draw(g, sim, feel, set, shot_look, 1.0, laps.best.as_ref(), size, auto.as_ref());
        print.letters(feel);
        if table.open {
            for _ in 0..20 {
                table.update(sim, fine, size.1, 0.05);
            }
            let hud = Hud::new(size.0, size.1, print);
            table.draw(&hud, keys, tryout::Did::default(), sim, 1.0);
        }
        let hud = Hud::new(size.0, size.1, print);
        let mut finish = view.finish(sim, feel);
        finish.hush = deck.hush(feel);
        g.finish(&finish);
        let mut preview = Preview::default();
        if let Some(p) = args.menu {
            menu.go(p);
            menu.playing = sim.run.is_some();
            menu.in_run = menu.playing;
            set.weapon = args.weapon.clone().unwrap_or(set.weapon.clone());
            // Until everything hangs still. This goes to the hidden window.
            for _ in 0..150 {
                menu.run(&hud, &Did { dt: 1.0 / 60.0, ..Default::default() }, feel, set, keys, view.pic.fov, &mut nights, &now);
            }
            for _ in 0..args.row.unwrap_or(0) {
                menu.run(&hud, &Did { down: true, ..Default::default() }, feel, set, keys, view.pic.fov, &mut nights, &now);
            }
            menu.open = true;
            for _ in 0..8 {
                preview.update(menu.picked(feel), feel, preview::With { g, view, sim, set, keys, print, fine, look: (hands.yaw, hands.pitch), window: size });
            }
            match menu.shot(feel) {
                Some(shot) => finish = view.in_den(g, &sim.data, feel, size, shot, menu::words::known(&set.weapon), 0.0)?,
                None => view.draw(g, sim, feel, set, (hands.yaw, hands.pitch), 1.0, laps.best.as_ref(), size, None),
            }
            g.finish(&finish);
        }
        let mut panels = panel::Panels::default();
        if let Some((mask, level)) = &args.grew {
            panels.add(mask, *level);
            panels.update(sim, deck, print, fine, size.1, false, 0.0);
            panels.update(sim, deck, print, fine, size.1, false, args.grew_age.unwrap_or(1.5));
        }
        if args.menu.is_none() {
            // What the mouse is on takes a moment to light up. This goes to the hidden window.
            let (n, dt) = if args.take.is_some() || args.console.is_some() || args.stall { (45, 1.0 / 60.0) } else { (2, 0.0) };
            for _ in 0..n {
                deck.draw(&hud, keys, args.mouse, sim, false, 1.0);
                deck.update(sim, print, fine, size.1, dt);
            }
        }
        unsafe {
            ffi::BeginTextureMode(target);
            ffi::ClearBackground(gfx::rgba([0; 3], 1.0));
        }
        g.show(size, &finish);
        if args.menu.is_some() {
            preview.draw(&hud, feel, args.mouse, false);
            menu.run(&hud, &Did { dt: 1.0 / 60.0, ..Default::default() }, feel, set, keys, view.pic.fov, &mut nights, &now);
        } else {
            view_hud(&hud, sim, feel, view, laps.best.as_ref(), &meter, set, Some(keys));
            deck.draw(&hud, keys, args.mouse, sim, false, 1.0);
            panels.draw(&hud);
            hud.over(sim, keys, 5, &if args.open { vec!["The Long Night".to_string()] } else { vec![] }, 9.0);
            if table.open {
                table.draw(&hud, keys, tryout::Did { mouse: args.mouse, moved: true, ..Default::default() }, sim, 1.0);
            }
            if console.open {
                console.draw(&hud, &Now { sim, feel, changed: &none }, 1.0);
            }
            if let Some(what) = &args.tip {
                hud.tip(keys, what, 9.0);
            }
            if tick < 240 && !sim.in_run() && args.table.is_none() {
                hud.hints(keys, 1.0);
            }
        }
        unsafe {
            ffi::EndTextureMode();
            let mut img = ffi::LoadImageFromTexture(target.texture);
            ffi::ImageFlipVertical(&mut img);
            gfx::save_png(img, Path::new(&file))?;
        }
        println!("{file}: {:.2} s, player at {:.1}, {:.1} m/s", sim.seconds(), sim.player.pos, sim.player.speed());
    }
    if let Some((_, out)) = &args.film {
        // Left and right as plain numbers, from the first second of the game on.
        let all: Vec<u8> = snd.end_film().iter().flatten().flat_map(|s| s.to_le_bytes()).collect();
        std::fs::write(format!("{out}.f32"), all).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn speed_test(
    n: u32,
    mut todo: Vec<Command>,
    sim: &mut Sim,
    view: &mut View,
    g: &mut Gfx,
    feel: &Feel,
    set: &Settings,
    snd: &mut Sounds,
    print: &mut Print,
    size: (i32, i32),
) -> Result<(), String> {
    todo.push(Command::Crowd(n));
    let mut meter = Meter::default();
    let mut rules = 0.0;
    let mut ticks = 0;
    let begin = Instant::now();
    let mut last = begin;
    let mut behind = 0.0;
    while begin.elapsed().as_secs_f32() < 6.0 {
        let dt = last.elapsed().as_secs_f32();
        last = Instant::now();
        // The first second warms things up.
        if begin.elapsed().as_secs_f32() > 1.0 {
            meter.add(dt);
        }
        behind += dt;
        let yaw = begin.elapsed().as_secs_f32() * 0.8;
        while behind > DT {
            behind -= DT;
            let t = Instant::now();
            view.before_tick(sim);
            sim.step(&Input { yaw, ..Default::default() }, &std::mem::take(&mut todo));
            view.after_tick(sim, feel, snd);
            view.follow(sim, g);
            rules += t.elapsed().as_secs_f32();
            ticks += 1;
        }
        view.animate(sim, feel, yaw, 0.0, 0.0, dt);
        view.draw(g, sim, feel, set, (yaw, 0.0), behind / DT, None, size, None);
        let finish = view.finish(sim, feel);
        g.finish(&finish);
        unsafe { ffi::BeginDrawing() };
        g.show(size, &finish);
        print.letters(feel);
        view_hud(&Hud::new(size.0, size.1, print), sim, feel, view, None, &meter, set, None);
        unsafe { ffi::EndDrawing() };
    }
    let (fps, slow) = meter.fps();
    println!("{n} runners at {}x{}: {fps:.0} fps, slowest {slow:.0}, rules {:.3} ms per tick", size.0, size.1, rules * 1000.0 / ticks as f32);
    Ok(())
}
