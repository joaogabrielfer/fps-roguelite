//! The first page of the menu in the workshop: a few large words, and the room behind them. The word you are on lies on a
//! strip of paper. Below them is what it does, or the weapon you take with you.

use super::*;
use crate::gfx::{fade, stroke};

/// The weapons there are, in the order of `TAKE`.
const WEAPONS: [&str; 4] = ["whip", "shotgun", "revolver", "gauntlets"];
const GOLD: Rgb = [250, 214, 110];
const DIM: Rgb = [186, 170, 142];

/// One word: what it says, its paper, its camera in the workshop, what it's for, and what it does.
struct Word(&'static str, Rgb, &'static str, &'static str, Goes);

const START: [Word; 5] = [
    Word("Go out", YELLOW, "go", "Into the night. First you choose what you take with you.", Goes::To(Page::Take)),
    Word("Which night", ORANGE, "night", "How long it is, what makes it harder, and the night of the day.", Goes::To(Page::Tonight)),
    Word("Practice", PINK, "practice", "Movement, the time trial and people to hit. Nothing can hurt you.", Goes::Asks(Ask::Practice)),
    Word("Settings", CREAM, "settings", "How it feels, looks and sounds, your mouse, and the buttons.", Goes::To(Page::More)),
    Word("Leave", BLUE, "leave", "Close the game. It will still be Tuesday.", Goes::Asks(Ask::Quit)),
];
/// After "Go out": what you take with you.
const TAKE: [Word; 5] = [
    Word("The whip", YELLOW, "take", "Long, and strongest at its very end.", Goes::Asks(Ask::Run("whip"))),
    Word("The shotgun", TEAL, "take", "Up close and louder.", Goes::Asks(Ask::Run("shotgun"))),
    Word("The revolver", PINK, "take", "Heavy shots that go where you aim. The head counts twice.", Goes::Asks(Ask::Run("revolver"))),
    Word("The gauntlets", ORANGE, "take", "Whoever you punch flies, and hurts whoever they hit.", Goes::Asks(Ask::Run("gauntlets"))),
    Word("Back", BLUE, "take", "", Goes::To(Page::Home)),
];
const PAUSED: [Word; 5] = [
    Word("Go on", YELLOW, "go", "Back to where you were.", Goes::Asks(Ask::Resume)),
    Word("Your things", CREAM, "go", "You, your masks, the parts on your weapon and what you learned.", Goes::Asks(Ask::Bag)),
    Word("Photo mode", PINK, "go", "Go back through the last minute and film it.", Goes::Asks(Ask::Photo)),
    Word("Settings", TEAL, "settings", "How it feels, looks and sounds, your mouse, and the buttons.", Goes::To(Page::More)),
    Word("Back to the workshop", BLUE, "go", "", Goes::Asks(Ask::Home)),
];
const MORE: [Word; 7] = [
    Word("Feel", BLUE, "settings", "How the camera, the weapon and the hits feel. Try the versions and mark the ones you like.", Goes::To(Page::Feel)),
    Word("Picture", ORANGE, "settings", "How everything looks: dirt, dots, colours, old screens and letters.", Goes::To(Page::Picture)),
    Word("Sound", TEAL, "settings", "What the fight and the song do together, and how loud your steps and the wind are.", Goes::To(Page::Sound)),
    Word("Mouse, volume, window", CREAM, "settings", "And how wide you see.", Goes::To(Page::Settings)),
    Word("Controls", YELLOW, "settings", "What every button does.", Goes::To(Page::Controls)),
    Word("Copy report", PINK, "settings", "Copies what you marked and how your runs went, ready to paste.", Goes::Asks(Ask::Copy)),
    Word("Back", BLUE, "settings", "", Goes::To(Page::Home)),
];

#[derive(Default)]
pub struct Words {
    /// The word you are on: on the first page, on the one of the settings, and on the one of the weapons.
    at: [usize; 3],
    /// How far each strip of paper is out, 0 to 1.
    out: [f32; 7],
    /// Leaving a night has to be said twice.
    sure: bool,
}

impl Words {
    pub fn first(&mut self) {
        self.at = [0; 3];
        self.sure = false;
    }
    fn list(page: Page, playing: bool) -> &'static [Word] {
        match (page, playing) {
            (Page::More, _) => &MORE,
            (Page::Take, _) => &TAKE,
            (_, true) => &PAUSED,
            _ => &START,
        }
    }
    /// The camera for what you are on.
    pub fn shot(&self, page: Page) -> &'static str {
        match page {
            Page::Home => START[self.at[0].min(START.len() - 1)].2,
            Page::Tonight => "night",
            Page::Take => "take",
            _ => "settings",
        }
    }
}

/// The weapon after this one, or before it.
fn next(weapon: &str, by: i32) -> &'static str {
    WEAPONS[(place(weapon) as i32 + by).rem_euclid(WEAPONS.len() as i32) as usize]
}
fn place(weapon: &str) -> usize {
    WEAPONS.iter().position(|w| *w == weapon).unwrap_or(0)
}
/// A weapon there is, whatever the file says.
pub fn known(weapon: &str) -> &'static str {
    next(weapon, 0)
}

impl Menu {
    pub(super) fn words(&mut self, hud: &Hud, d: &Did, set: &mut Settings, tonight: &str, data: &Data) -> Ask {
        let k = hud.h / 1080.0;
        let q = |v: f32| v * k;
        let (more, take) = (self.page == Page::More, self.page == Page::Take);
        let paused = self.playing;
        let list: Vec<&Word> = Words::list(self.page, paused).iter().filter(|w| !matches!(w.4, Goes::Asks(Ask::Bag)) || self.in_run).collect();
        let n = list.len();
        let me = if more { 1 } else if take { 2 } else { 0 };
        if take && self.age <= d.dt {
            // The one you had last time.
            self.words.at[me] = place(&set.weapon);
        }
        let mut ask = Ask::Nothing;
        let was = self.words.at[me];
        let mut at = self.words.at[me].min(n - 1);
        if d.down {
            at = (at + 1) % n;
        }
        if d.up {
            at = (at + n - 1) % n;
        }

        // Darker on the left, so the words are easy to read over any room.
        if paused {
            rect(0.0, 0.0, hud.w, hud.h, INK, 0.45);
        }
        let mid = (hud.w * 0.26).round();
        fade(0.0, 0.0, mid, hud.h, INK, 0.90, 0.62);
        fade(mid, 0.0, (hud.w * 0.32).round(), hud.h, INK, 0.62, 0.0);

        // It comes in from the side, one word after the other.
        let come = |i: usize| if d.dt > 0.0 { (1.0 - (self.age - i as f32 * 0.03).max(0.0) * 5.0).max(0.0).powi(3) } else { 0.0 };
        let left = q(118.0);
        let title = if take { "What do you take?" } else if more { "Settings" } else if paused { "Wait a moment" } else { "Tuesday, again" };
        hud.print.write(title, left, q(84.0), q(58.0), Face::Title, GOLD, 1.0);
        let tw = hud.print.width(title, q(58.0), Face::Title);
        stroke(left, q(160.0), left + tw, q(158.0), q(3.0), GOLD, 0.8);

        let (line, tall) = if n > 5 { (q(76.0), q(58.0)) } else { (q(100.0), q(76.0)) };
        let top = q(214.0);
        let mut hit = false;
        for i in 0..n {
            let y = top + i as f32 * line;
            let w = hud.print.width(list[i].0, tall, Face::Title);
            let over = d.mouse.0 > left - q(40.0) && d.mouse.0 < left + w + q(70.0) && d.mouse.1 >= y && d.mouse.1 < y + line;
            if over && (d.mouse_moved && self.age > 0.3 || d.click) {
                at = i;
            }
            hit |= over && d.click;
        }
        for (i, word) in list.iter().enumerate() {
            let y = top + i as f32 * line;
            let x = left - come(i) * q(420.0);
            let out = &mut self.words.out[i];
            *out += ((i == at) as u8 as f32 - *out) * if d.dt > 0.0 { 1.0 - (-d.dt * 20.0).exp() } else { 1.0 };
            let out = *out;
            let w = hud.print.width(word.0, tall, Face::Title);
            if out > 0.02 {
                let (px, pw) = (x - q(34.0), (w + q(76.0)) * (0.25 + 0.75 * out));
                turned(px, y + line * 0.5, -1.1 * out, 1.0, || {
                    hud.block(px + q(7.0), y + q(12.0), pw, line - q(8.0), INK, 0.6 * out);
                    hud.block(px, y + q(3.0), pw, line - q(8.0), word.1, out);
                });
            }
            let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * out) as u8;
            let ink: Rgb = std::array::from_fn(|c| mix(PAPER[c], INK[c]));
            turned(x - q(34.0), y + line * 0.5, -1.1 * out, 1.0, || {
                if out < 0.5 {
                    hud.print.write(word.0, x + q(3.0), y + (line - tall) * 0.42 + q(3.0), tall, Face::Title, INK, 0.7);
                }
                hud.print.write(word.0, x + q(8.0) * out, y + (line - tall) * 0.42, tall, Face::Title, ink, 1.0);
            });
        }
        if at != was {
            self.words.sure = false;
        }

        // What it does, always in the same place.
        let word = list[at];
        let foot = q(770.0);
        // Whatever word you are on is in your hands.
        if let Goes::Asks(Ask::Run(w)) = word.4 {
            set.weapon = w.into();
            let mut second = sim::weapon::second_name(data, &set.seconds, w).map(|n| (n.replace('_', " "), sim::weapon::chosen(data, &set.seconds, w).and_then(|d| Some(d.second?.text)).unwrap_or_default()));
            if let Some(t) = &mut second {
                t.0 = format!("{}{}", t.0[..1].to_uppercase(), &t.0[1..]);
            }
            // As narrow as the words above, so that it never lies over you. Every line has its own place.
            let most = q(640.0).min(hud.w * 0.42);
            let mut lines: Vec<(String, Rgb, f32)> = hud.broken(word.3, most).into_iter().map(|l| (l, PAPER, 34.0)).collect();
            if let Some((title, text)) = second {
                lines.last_mut().unwrap().2 = 48.0;
                lines.push((title, GOLD, 34.0));
                lines.extend(hud.broken(&text, most).into_iter().map(|l| (l, PAPER, 34.0)));
            }
            lines.last_mut().unwrap().2 = 48.0;
            lines.extend(hud.broken(tonight, most).into_iter().map(|l| (l, DIM, 34.0)));
            let wide = lines.iter().map(|l| hud.width(&l.0, 1)).fold(0.0, f32::max);
            let high: f32 = lines.iter().map(|l| q(l.2)).sum();
            // Below the last word, and never over the edge.
            let mut y = (top + n as f32 * line + q(24.0)).min(hud.h - high - q(40.0));
            hud.block(left - q(20.0), y - q(14.0), wide + q(44.0), high + q(20.0), INK, 0.88);
            for (text, c, step) in &lines {
                hud.write(text, left, y, 1, *c);
                y += q(*step);
            }
        } else {
            let text = match word.4 {
                Goes::Asks(Ask::Home) if self.words.sure => "Really? Press it again, and this night is over.",
                Goes::Asks(Ask::Home) if self.in_run => "This night ends here, and what you carry is gone.",
                Goes::Asks(Ask::Home) => "To the first page.",
                _ => word.3,
            };
            if !text.is_empty() {
                hud.block(left - q(20.0), foot + q(6.0), hud.width(text, 1) + q(40.0), q(50.0), INK, 0.92);
                hud.write(text, left, foot + q(17.0), 1, PAPER);
            }
        }

        self.words.at[me] = at;
        if at != was {
            ask = Ask::Sound;
        }
        if hit || d.enter {
            match word.4 {
                Goes::Asks(Ask::Home) if self.in_run && !self.words.sure => {
                    self.words.sure = true;
                    ask = Ask::Sound;
                }
                Goes::Asks(a) => ask = a,
                Goes::To(p) => {
                    self.go(p);
                    ask = Ask::Sound;
                }
            }
        }
        ask
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_weapons_go_around() {
        assert_eq!(next("whip", 1), "shotgun");
        assert_eq!(next("whip", -1), "gauntlets");
        assert_eq!(known("something else"), "whip");
    }
}
