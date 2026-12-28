//! The menu: cordel booklets hanging on two strings. Some start the game, the others open as a sheet of paper
//! on the left, so you still see the game change on the right.

use crate::controls::Controls;
use crate::feel::{Feel, Settings, Verdict};
use crate::gfx::{Rgb, rect};
use crate::hud::{BLOOD, Hud, INK, PAPER};
use crate::nights::Nights;
use crate::print::{Face, turned};
use sim::data::Data;

mod tonight;
pub mod words;

#[derive(Clone, Copy, PartialEq)]
pub enum Page {
    Home,
    /// What you take with you. Later the whole Fitting is here.
    Take,
    /// The words behind "Settings".
    More,
    /// Which night.
    Tonight,
    Feel,
    Picture,
    Sound,
    Settings,
    Controls,
}

impl Page {
    pub fn named(s: &str) -> Option<Page> {
        Some(match s {
            "home" => Page::Home,
            "take" => Page::Take,
            "more" => Page::More,
            "tonight" => Page::Tonight,
            "feel" => Page::Feel,
            "picture" => Page::Picture,
            "sound" => Page::Sound,
            "settings" => Page::Settings,
            "controls" => Page::Controls,
            _ => return None,
        })
    }
    fn lab(self) -> Option<&'static str> {
        match self {
            Page::Feel => Some("feel"),
            Page::Picture => Some("picture"),
            Page::Sound => Some("sound"),
            _ => None,
        }
    }
}

/// What the player did in the menu this frame.
#[derive(Default)]
pub struct Did {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub enter: bool,
    pub back: bool,
    pub verdict: Option<Verdict>,
    pub mouse: (f32, f32),
    pub click: bool,
    pub mouse_moved: bool,
    pub wheel: f32,
    /// What the example of this effect is playing right now, if it has several.
    pub says: Option<(usize, String)>,
    /// Seconds since the last frame.
    pub dt: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Ask {
    Nothing,
    Copy,
    Resume,
    /// Leaves the night, and back to the first page.
    Home,
    Quit,
    Sound,
    Photo,
    /// What you carry.
    Bag,
    /// A run with this weapon.
    Run(&'static str),
    /// The night of the day.
    Daily,
    Practice,
    /// Something in the list of effects was changed that you can hear.
    Show(usize),
    /// How fast it runs here.
    Bench,
}

#[derive(Clone, Copy)]
enum Goes {
    To(Page),
    Asks(Ask),
}

/// One booklet: its title, its picture in data/art, its paper, what it's for, and what it does.
struct Booklet(&'static str, &'static str, Rgb, &'static str, Goes);

const PINK: Rgb = [218, 140, 152];
const YELLOW: Rgb = [230, 196, 92];
const TEAL: Rgb = [142, 180, 162];
const CREAM: Rgb = [226, 214, 184];
const BLUE: Rgb = [156, 180, 202];
const ORANGE: Rgb = [224, 156, 98];
const IRON: Rgb = [174, 172, 180];

const PLAY: [Booklet; 8] = [
    Booklet("Go on", "go", ORANGE, "Back to where you were.", Goes::Asks(Ask::Resume)),
    Booklet("Your things", "door_mask", CREAM, "You, your masks, the parts on your weapon and what you learned.", Goes::Asks(Ask::Bag)),
    Booklet("The whip", "whip", YELLOW, "Kills feed your candle. Don't let it go out.", Goes::Asks(Ask::Run("whip"))),
    Booklet("The shotgun", "shotgun", TEAL, "Up close and louder.", Goes::Asks(Ask::Run("shotgun"))),
    Booklet("The revolver", "revolver", BLUE, "Six heavy shots. They go where you aim, and the head counts twice.", Goes::Asks(Ask::Run("revolver"))),
    Booklet("The gauntlets", "gauntlets", IRON, "Two iron fists. Whoever you punch flies, and hurts whoever they hit.", Goes::Asks(Ask::Run("gauntlets"))),
    Booklet("Which night", "tonight", ORANGE, "How long it is, what makes it harder, and the night of the day.", Goes::To(Page::Tonight)),
    Booklet("Grey room", "grey", PINK, "Practice movement, the time trial and the dummies. Nothing can hurt you.", Goes::Asks(Ask::Practice)),
];
const REST: [Booklet; 8] = [
    Booklet("Feel", "feel", BLUE, "How the camera, the weapon and the hits feel. Try the versions and mark the ones you like.", Goes::To(Page::Feel)),
    Booklet("Picture", "picture", ORANGE, "How everything looks: dirt, dots, colours, old screens and letters.", Goes::To(Page::Picture)),
    Booklet("Sound", "brass_horn", TEAL, "What the fight and the song do together, and how loud your steps and the wind are.", Goes::To(Page::Sound)),
    Booklet("Settings", "settings", CREAM, "Mouse, stick, volume and the window.", Goes::To(Page::Settings)),
    Booklet("Controls", "controls", YELLOW, "What every button does.", Goes::To(Page::Controls)),
    Booklet("Photo mode", "photo", PINK, "Go back through the last minute and film it: free camera, slow motion, a path to follow.", Goes::Asks(Ask::Photo)),
    Booklet("Copy report", "report", TEAL, "Copies what you marked and how your runs went, ready to paste.", Goes::Asks(Ask::Copy)),
    Booklet("Leave", "leave", BLUE, "Close the game. It's still Tuesday.", Goes::Asks(Ask::Quit)),
];

const SETTINGS: usize = 14;
/// The last of them starts something.
const BENCH: usize = SETTINGS - 1;

const KEYS: [(&str, &str); 18] = [
    ("jump", "Jump. Press it as you land to turn a fall into height"),
    ("slide", "Slide. In the air: slam"),
    ("attack", "Attack"),
    ("second", "Second attack"),
    ("burn", "Burn your candle, and run faster"),
    ("gear", "Your gear"),
    ("reload", "Reload"),
    ("third", "Hold to see yourself from outside"),
    ("bag", "What you carry, in a run"),
    ("try", "Next version of the second attack"),
    ("restart", "Time trial from the start (grey room)"),
    ("place", "Go to the next place (grey room)"),
    ("crowd", "Add 20 runners (grey room)"),
    ("clear", "Remove them, and clean the floor"),
    ("overlay", "Speed and timing on or off"),
    ("full", "Full screen"),
    ("picture", "Save a picture"),
    ("photo", "Photo mode"),
];

pub struct Menu {
    pub open: bool,
    pub page: Page,
    /// There is a game to go back to.
    pub playing: bool,
    /// It is a run.
    pub in_run: bool,
    row: usize,
    scroll: usize,
    /// The booklet picked: which string, and which one on it.
    at: (usize, usize),
    /// Angle and speed of every booklet.
    swing: [[(f32, f32); 8]; 2],
    /// How much each is lifted, 0 to 1.
    lift: [[f32; 8]; 2],
    time: f32,
    /// What is picked on the page of the nights.
    night: tonight::Spot,
    /// Seconds since this page opened.
    age: f32,
    words: words::Words,
    /// The workshop, or the booklets on their strings.
    in_den: bool,
}

impl Menu {
    pub fn new() -> Menu {
        Menu { open: false, page: Page::Home, playing: false, in_run: false, row: 0, scroll: 0, at: (0, 0), swing: [[(0.0, 0.0); 8]; 2], lift: [[0.0; 8]; 2], time: 0.0, night: tonight::Spot::Long(0), age: 0.0, words: Default::default(), in_den: true }
    }
    pub fn go(&mut self, p: Page) {
        (self.page, self.row, self.scroll, self.age) = (p, 0, 0, 0.0);
    }

    /// Opens it with the first booklet picked, so the same key and Enter bring you back.
    pub fn show(&mut self) {
        self.open = true;
        self.at = (0, 0);
        self.words.first();
        self.go(Page::Home);
    }
    /// The page that Esc brings you to from this one.
    fn above(&self) -> Page {
        if self.in_den && matches!(self.page, Page::Feel | Page::Picture | Page::Sound | Page::Settings | Page::Controls) { Page::More } else { Page::Home }
    }
    /// The camera in the workshop, if that's what is behind the menu. The pages where you try how things look and feel
    /// keep the game behind them, because that's what they change.
    pub fn shot(&self, feel: &Feel) -> Option<&'static str> {
        let den = feel.get("main_menu", "workshop") > 0.0 && self.open && !self.playing && self.page.lab().is_none();
        den.then(|| self.words.shot(self.page))
    }

    /// The effect you're on, on the Picture page.
    pub fn picked(&self, feel: &Feel) -> Option<usize> {
        let lab = self.page.lab().filter(|l| self.open && *l == "picture")?;
        (0..feel.list.len()).filter(|i| feel.list[*i].lab == lab && !(feel.list[*i].settled && feel.list[*i].is_default())).nth(self.row)
    }

    /// Reads what was done and draws the result.
    #[allow(clippy::too_many_arguments)]
    pub fn run(&mut self, hud: &Hud, d: &Did, feel: &mut Feel, set: &mut Settings, c: &Controls, base_fov: f32, nights: &mut Nights, data: &Data) -> Ask {
        nights.all = set.all_open;
        self.time += d.dt;
        self.age += d.dt;
        self.in_den = feel.get("main_menu", "workshop") > 0.0;
        if self.in_den && matches!(self.page, Page::Home | Page::Take | Page::More) {
            if d.back && self.page != Page::Home {
                self.go(Page::Home);
                return Ask::Sound;
            }
            let tonight = format!("Tonight: {}.", tonight::summed(data, &nights.next(data)));
            return self.words(hud, d, set, &tonight, data);
        }
        if matches!(self.page, Page::Home | Page::Take | Page::More) {
            return self.home(hud, d, &format!("Tonight: {}.", tonight::summed(data, &nights.next(data))));
        }
        if self.page == Page::Tonight {
            let (ask, back) = tonight::page(hud, d, c, &mut self.night, self.age, nights, data);
            if back {
                self.go(Page::Home);
                self.age = 9.0;
                return Ask::Sound;
            }
            return ask;
        }
        if d.back {
            self.go(self.above());
            // They already hang there.
            self.age = 9.0;
            return Ask::Sound;
        }
        self.sheet(hud, d, feel, set, c, base_fov)
    }

    fn home(&mut self, hud: &Hud, d: &Did, tonight: &str) -> Ask {
        let k = hud.h / 1080.0;
        // "Your things" only while there are any.
        let some: Vec<&Booklet> = PLAY.iter().filter(|b| match b.4 {
            Goes::Asks(Ask::Resume) => self.playing,
            Goes::Asks(Ask::Bag) => self.playing && self.in_run,
            _ => true,
        }).collect();
        let rows: [Vec<&Booklet>; 2] = [some, REST.iter().collect()];
        let mut ask = Ask::Nothing;
        self.at.1 = self.at.1.min(rows[self.at.0].len() - 1);
        let was = self.at;
        if d.left || d.right {
            let n = rows[self.at.0].len();
            self.at.1 = (self.at.1 + if d.right { 1 } else { n - 1 }) % n;
        }
        if d.up || d.down {
            // The nearest one on the other string.
            let (from, to) = (rows[self.at.0].len(), rows[1 - self.at.0].len());
            let part = (self.at.1 as f32 + 0.5) / from as f32;
            self.at = (1 - self.at.0, ((part * to as f32) as usize).min(to - 1));
        }

        rect(0.0, 0.0, hud.w, hud.h, INK, 0.52);
        let fit = (hud.w / ((rows[0].len() as f32 * 394.0 + 20.0) * k)).min(hud.w / (1850.0 * k)).min(1.0);
        // Height of the string at its ends, how far it hangs through, and the booklets on it.
        let strings = [(44.0 * k, 46.0 * k, 330.0 * k * fit, 440.0 * k * fit, 64.0 * k * fit), (606.0 * k, 34.0 * k, 204.0 * k * fit, 272.0 * k * fit, 26.0 * k * fit)];
        let mut hit = None;
        for (s, &(top, deep, wide, high, gap)) in strings.iter().enumerate() {
            let n = rows[s].len();
            let sag = |x: f32| top + (1.0 - (x / hud.w * 2.0 - 1.0).powi(2)) * deep;
            hud.string(&sag);
            let x0 = (hud.w - wide * n as f32 - gap * (n - 1) as f32) * 0.5;
            // The picked one last, so it's in front of the others.
            let mut order: Vec<usize> = (0..n).collect();
            order.sort_by_key(|i| (s, *i) == self.at);
            for i in order {
                let mid = x0 + i as f32 * (wide + gap) + wide * 0.5;
                let up = sag(mid);
                let inside = (d.mouse.0 - mid).abs() < wide * 0.5 && d.mouse.1 > up - 10.0 * k && d.mouse.1 < up + high;
                // The mouse jumps when it appears. That isn't you pointing at something.
                if inside && (d.mouse_moved && self.age > 0.3 || d.click) {
                    self.at = (s, i);
                }
                if inside && d.click {
                    hit = Some((s, i));
                }
                let on = (s, i) == self.at;
                let lift = &mut self.lift[s][i];
                *lift += (on as u8 as f32 - *lift) * (1.0 - (-d.dt * 16.0).exp());
                // Each hangs a little differently, and moves like something light on a string.
                let rest = [-1.6, 1.1, -0.7, 1.7, -1.2, 0.8][(i + s * 2) % 6] * (1.0 - *lift);
                let w = &mut self.swing[s][i];
                w.1 += ((rest - w.0) * 70.0 - w.1 * 5.0) * d.dt.min(0.03);
                w.0 += w.1 * d.dt.min(0.03);
                let air = (self.time * 0.9 + i as f32 * 1.3 + s as f32).sin() * 0.35;
                // The first time, they drop in.
                let t = (self.age - (i + s * 2) as f32 * 0.035).max(0.0);
                let fall = if d.dt > 0.0 { (1.0 - t * 5.0).max(0.0).powi(3) * hud.h * 0.5 } else { 0.0 };
                let (lift, angle) = (*lift, w.0 + if d.dt > 0.0 { air } else { rest });
                turned(mid, up - fall, angle, 1.0 + lift * 0.07, || self.booklet(hud, rows[s][i], mid - wide * 0.5, up - fall, wide, high, s, lift));
            }
        }
        if self.at != was {
            let from = if (self.at.0, self.at.1) > was { -1.0 } else { 1.0 };
            self.swing[self.at.0][self.at.1].1 += from * 38.0;
            ask = Ask::Sound;
        }
        // What the picked one is for.
        let b = rows[self.at.0][self.at.1];
        let text = if matches!(b.4, Goes::Asks(Ask::Run(_)) | Goes::To(Page::Tonight)) { format!("{} {tonight}", b.3) } else { b.3.to_string() };
        let w = hud.width(&text, 1) + 60.0 * k;
        hud.block((hud.w - w) * 0.5, hud.h - 76.0 * k, w, 50.0 * k, INK, 0.96);
        hud.write(&text, (hud.w - w) * 0.5 + 30.0 * k, hud.h - 65.0 * k, 1, PAPER);
        if d.enter {
            hit = Some(self.at);
        }
        if let Some((s, i)) = hit {
            match rows[s][i].4 {
                Goes::Asks(a) => ask = a,
                Goes::To(p) => {
                    self.go(p);
                    ask = Ask::Sound;
                }
            }
        }
        ask
    }

    #[allow(clippy::too_many_arguments)]
    fn booklet(&self, hud: &Hud, b: &Booklet, x: f32, top: f32, wide: f32, high: f32, row: usize, lift: f32) {
        let q = |v: f32| v * wide / 330.0;
        let y = top + q(10.0);
        hud.print.surface("block", x + q(9.0 + lift * 8.0), y + q(11.0 + lift * 10.0), wide, high, q(12.0), INK, 0.55);
        let paper = b.2.map(|c| (c as f32 * (0.80 + 0.20 * lift) + 10.0 * lift).min(255.0) as u8);
        hud.print.picture("booklet", x, y, wide, high, paper, None, 1.0);
        // The title across the top, the picture under it.
        let (left, across) = (x + q(30.0), wide - q(50.0));
        let tall = q(if row == 0 { 78.0 } else { 82.0 });
        let w = hud.print.width(b.0, tall, Face::Title).min(across);
        hud.fit(b.0, left + (across - w) * 0.5, y + q(if row == 0 { 26.0 } else { 34.0 }), across, tall, INK);
        let side = q(286.0);
        let px = left + (across - side) * 0.5;
        hud.print.picture(b.1, px, y + q(if row == 0 { 116.0 } else { 124.0 }), side, side, INK, None, 1.0);
        hud.pin(x + wide * 0.5, top, if row == 0 { 1.25 } else { 0.85 });
    }

    fn sheet(&mut self, hud: &Hud, d: &Did, feel: &mut Feel, set: &mut Settings, c: &Controls, base_fov: f32) -> Ask {
        let k = hud.h / 1080.0;
        let q = |v: f32| v * k;
        let mut ask = Ask::Nothing;
        let b = REST.iter().find(|b| matches!(b.4, Goes::To(p) if p == self.page)).unwrap_or(&REST[0]);
        let wide = q(900.0).min(hud.w * 0.96);
        let slide = if d.dt > 0.0 { (1.0 - self.age * 6.0).max(0.0).powi(2) * -wide } else { 0.0 };
        let (x, y, high) = (q(26.0) + slide, q(24.0), hud.h - q(48.0));
        let paper = b.2.map(|c| (c as f32 * 0.55 + 226.0 * 0.45) as u8);
        hud.block(x + q(10.0), y + q(12.0), wide, high, INK, 0.6);
        hud.print.surface("sheet", x, y, wide, high, q(90.0), paper, 1.0);
        let inside = |x: f32, y: f32, w: f32, h: f32| d.mouse.0 >= x && d.mouse.0 < x + w && d.mouse.1 >= y && d.mouse.1 < y + h;

        // Heading: the same picture as on its booklet.
        let (left, right) = (x + q(46.0), x + wide - q(46.0));
        hud.print.picture(b.1, left - q(6.0), y + q(22.0), q(150.0), q(150.0), INK, None, 1.0);
        hud.fit(b.0, left + q(166.0), y + q(28.0), right - left - q(166.0), q(110.0), INK);
        let back = format!("{}   back", if c.on_pad { "Start".into() } else { c.name("menu") });
        let bw = hud.width(&back, 1);
        let on_back = inside(right - bw - q(24.0), y + q(22.0), bw + q(40.0), q(44.0));
        if on_back {
            hud.block(right - bw - q(16.0), y + q(26.0), bw + q(32.0), q(40.0), INK, 1.0);
        }
        hud.write(&back, right - bw, y + q(32.0), 1, if on_back { paper } else { INK });
        if on_back && d.click {
            self.go(self.above());
            // They already hang there.
            self.age = 9.0;
            return Ask::Sound;
        }
        let about = match self.page {
            Page::Feel => "You can also change them with the arrow keys while you play.",
            Page::Sound => "Turn one on to hear it. They change at once, also in a fight.",
            Page::Picture => "The versions hang on the right. Click the one you like.",
            Page::Settings => "They are kept for next time.",
            _ => "Change them in data/controls.toml.",
        };
        hud.write(about, left + q(168.0), y + q(136.0), 1, INK);

        let top = y + q(190.0);
        let line = q(41.0);
        if self.page == Page::Controls {
            for (i, (a, t)) in KEYS.iter().enumerate() {
                let y = top + i as f32 * q(41.5);
                let name = c.names(a);
                let w = hud.width(&name, 1) + q(26.0);
                hud.block(left, y, w, q(38.0), INK, 1.0);
                hud.write(&name, left + q(13.0), y + q(5.0), 1, paper);
                hud.write(t, left + q(200.0), y + q(5.0), 1, INK);
            }
            hud.lines("Movement is in data/movement.toml. Save it while the game runs and it changes at once.", left, top + KEYS.len() as f32 * q(41.5) + q(22.0), right - left, INK);
            return ask;
        }

        // The rows this page has: places in the list of effects, or numbers of settings.
        let list: Vec<usize> = match self.page.lab() {
            Some(lab) => (0..feel.list.len()).filter(|i| feel.list[*i].lab == lab).collect(),
            None => (0..SETTINGS + set.choices.len()).collect(),
        };
        let foot = y + high - q(if self.page.lab().is_some() { 206.0 } else { 60.0 });
        let fit = (((foot - top) / line) as usize).clamp(3, list.len().max(3));
        if d.down {
            self.row = (self.row + 1) % list.len()
        }
        if d.up {
            self.row = (self.row + list.len() - 1) % list.len()
        }
        self.scroll = (self.scroll as f32 - d.wheel * 2.0).clamp(0.0, list.len().saturating_sub(fit) as f32) as usize;
        if d.up || d.down {
            self.scroll = self.scroll.clamp((self.row + 1).saturating_sub(fit), self.row);
        }
        let value = left + (right - left) * 0.52;
        // The other end of the value, where its right arrow is.
        let end = right - q(110.0);
        for (n, &i) in list.iter().enumerate().skip(self.scroll).take(fit) {
            let y = top + (n - self.scroll) as f32 * line;
            let over = inside(left - q(16.0), y, right - left + q(32.0), line);
            if over && (d.mouse_moved || d.click) {
                self.row = n;
            }
            let on = n == self.row;
            let mut by = if on { (d.right || d.enter) as i32 - d.left as i32 } else { 0 };
            if d.click && over && d.mouse.0 > value - q(20.0) {
                by = if d.mouse.0 < (value + end) * 0.5 { -1 } else { 1 };
            }
            if by != 0 || (on && d.verdict.is_some()) {
                ask = Ask::Sound;
            }
            let (name, now, mark) = if self.page.lab().is_some() {
                if by != 0 {
                    feel.change(i, by);
                    if self.page == Page::Sound {
                        ask = Ask::Show(i);
                    }
                }
                let e = &mut feel.list[i];
                if let Some(v) = d.verdict.filter(|_| on) {
                    e.verdict = if e.verdict == v { Verdict::None } else { v };
                }
                (e.name.clone(), e.options[e.pick].0.clone(), e.verdict)
            } else {
                if i == BENCH && by != 0 {
                    return Ask::Bench;
                }
                let (n, v) = setting(i, set, base_fov, by);
                (n, v, Verdict::None)
            };
            if on {
                hud.block(left - q(16.0), y, right - left + q(32.0), line, INK, 1.0);
            }
            let ink = if on { paper } else { INK };
            hud.write(&name, left, y + q(6.0), 1, ink);
            for (at, way) in [(value, -1.0), (end, 1.0f32)] {
                arrow(at, y + line * 0.5, way * q(9.0), if on { ink } else { INK }, if on { 1.0 } else { 0.55 });
            }
            hud.write(&now, (value + end) * 0.5 - hud.width(&now, 1) * 0.5, y + q(6.0), 1, if on { [250, 214, 110] } else { BLOOD });
            if let Some((t, col)) = stamp(mark) {
                turned(right - q(42.0), y + line * 0.5, -9.0, 1.0, || {
                    let w = hud.width(t, 1) + q(24.0);
                    let x = right - q(42.0) - w * 0.5;
                    hud.block(x, y + q(2.0), w, line - q(4.0), col, 0.95);
                    hud.write(t, x + q(12.0), y + q(6.0), 1, PAPER);
                });
            }
        }
        if list.len() > fit {
            let h = fit as f32 * line;
            let x = x + wide - q(24.0);
            hud.block(x, top, q(7.0), h, INK, 0.25);
            hud.block(x, top + h * self.scroll as f32 / list.len() as f32, q(7.0), h * fit as f32 / list.len() as f32, INK, 1.0);
        }

        if self.page.lab().is_some() {
            let e = &mut feel.list[list[self.row]];
            let y = foot + q(8.0);
            hud.block(left - q(16.0), y, right - left + q(32.0), q(3.0), INK, 0.8);
            hud.lines(d.says.as_ref().filter(|s| s.0 == list[self.row]).map_or(&e.about, |s| &s.1), left, y + q(14.0), right - left, INK);
            // Three stamps to press.
            let y = y + q(100.0);
            let mut x = left;
            hud.write("Mark it", x, y + q(8.0), 1, INK);
            x += hud.width("Mark it", 1) + q(24.0);
            for (v, keys) in [(Verdict::Like, ["1", "X"]), (Verdict::Maybe, ["2", "Y"]), (Verdict::No, ["3", "B"])] {
                let Some((t, col)) = stamp(v) else { continue };
                let s = format!("{}  {t}", keys[c.on_pad as usize]);
                let w = hud.width(&s, 1) + q(32.0);
                let over = inside(x, y, w, q(44.0));
                if over && d.click {
                    e.verdict = if e.verdict == v { Verdict::None } else { v };
                    ask = Ask::Sound;
                }
                let on = e.verdict == v || over;
                hud.block(x, y, w, q(44.0), if on { col } else { INK }, if on { 1.0 } else { 0.9 });
                hud.write(&s, x + q(16.0), y + q(8.0), 1, if on { PAPER } else { paper });
                x += w + q(14.0);
            }
        }
        ask
    }
}

/// How a verdict is stamped.
fn stamp(v: Verdict) -> Option<(&'static str, Rgb)> {
    match v {
        Verdict::Like => Some(("like", [44, 104, 74])),
        Verdict::Maybe => Some(("maybe", [156, 104, 24])),
        Verdict::No => Some(("no", BLOOD)),
        Verdict::None => None,
    }
}

/// A triangle that points left or right.
fn arrow(x: f32, y: f32, r: f32, c: Rgb, a: f32) {
    crate::gfx::triangle([(x + r, y), (x - r * 0.7, y - r.abs()), (x - r * 0.7, y + r.abs())], c, a);
}

fn setting(i: usize, set: &mut Settings, base_fov: f32, by: i32) -> (String, String) {
    if let Some((id, name, all)) = i.checked_sub(SETTINGS).and_then(|i| set.choices.get(i)) {
        let now = set.seconds.get(id).and_then(|s| all.iter().position(|a| a == s)).unwrap_or(0);
        let to = (now as i32 + by).rem_euclid(all.len() as i32) as usize;
        if by != 0 {
            set.seconds.insert(id.clone(), all[to].clone());
        }
        return (format!("{name}, second attack"), all[to].clone());
    }
    let (n, v) = plain(i, set, base_fov, by);
    (n.into(), v)
}

fn plain(i: usize, set: &mut Settings, base_fov: f32, by: i32) -> (&'static str, String) {
    let step = |v: &mut f32, d: f32, lo: f32, hi: f32| {
        if by != 0 {
            *v = ((*v + d * by as f32) / d).round() * d;
            *v = v.clamp(lo, hi);
        }
    };
    let yes = |b: bool| if b { "on" } else { "off" }.to_string();
    let flip = |b: &mut bool| *b ^= by != 0;
    match i {
        0 => {
            step(&mut set.mouse, 0.1, 0.1, 100.0);
            ("Mouse speed", format!("{:.1}%", set.mouse))
        }
        1 => {
            step(&mut set.stick, 0.05, 0.1, 4.0);
            ("Stick speed", format!("{:.2}", set.stick))
        }
        2 => {
            flip(&mut set.invert);
            ("Up looks down", yes(set.invert))
        }
        3 => {
            let mut f = if set.fov > 0.0 { set.fov } else { base_fov };
            let was = f;
            step(&mut f, 5.0, 70.0, 120.0);
            if f != was {
                set.fov = f;
            }
            ("How wide you see", format!("{f:.0} degrees"))
        }
        4 => {
            step(&mut set.volume, 0.05, 0.0, 1.0);
            ("Volume", format!("{:.0}%", set.volume * 100.0))
        }
        5 => {
            step(&mut set.music, 0.05, 0.0, 1.0);
            ("Volume of the music", format!("{:.0}%", set.music * 100.0))
        }
        6 => {
            step(&mut set.effects, 0.05, 0.0, 1.0);
            ("Volume of everything else", format!("{:.0}%", set.effects * 100.0))
        }
        7 => {
            flip(&mut set.overlay);
            ("Speed, timing and frame rate", yes(set.overlay))
        }
        8 => {
            flip(&mut set.ghost);
            ("Show my best lap", yes(set.ghost))
        }
        9 => {
            let mut on = !set.no_tips;
            flip(&mut on);
            if on && set.no_tips {
                // Turning them on again also shows the old ones again.
                set.seen.clear();
            }
            set.no_tips = !on;
            ("Explain things the first time", yes(on))
        }
        10 => {
            flip(&mut set.all_open);
            ("Every night open, to try things out", yes(set.all_open))
        }
        11 => {
            let all = crate::controls::Burns::ALL;
            let now = all.iter().position(|b| b.1 == set.burns).unwrap_or(0) as i32;
            let to = all[(now + by).rem_euclid(all.len() as i32) as usize];
            if by != 0 {
                set.burns = to.1.into();
            }
            ("Burn the candle", to.2.into())
        }
        BENCH => ("Benchmark: how fast it runs here", "start, 50 seconds".into()),
        _ => {
            flip(&mut set.vsync);
            ("Match the monitor", if set.vsync { "on" } else { "off, no limit" }.into())
        }
    }
}
