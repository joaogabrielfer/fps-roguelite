//! Everything flat is printed: letters, paper, and the woodcuts in data/art.

use crate::feel::Feel;
use crate::files::Files;
use crate::gfx::{Rgb, rgba, text};
use raylib::ffi;
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::CString;

#[derive(Clone, Copy, PartialEq)]
pub enum Face {
    Title,
    Text,
    /// Large numbers. In some old fonts a 1 looks like an I.
    Digits,
}

#[derive(Clone, Default, PartialEq)]
struct Letters {
    file: String,
    size: f32,
    /// Pixels at which one dot of a pixel font is one dot on the screen. 0 for other fonts.
    step: f32,
}

/// A woodcut: where there is ink, and where the thing itself is. For paper both are the same.
struct Cut {
    ink: ffi::Texture2D,
    under: ffi::Texture2D,
}

pub struct Print {
    files: Files,
    title: Letters,
    digits: Letters,
    text: Letters,
    fonts: RefCell<HashMap<(String, i32), ffi::Font>>,
    /// Only digits, in one size, for numbers that change size all the time.
    loud: RefCell<Option<(String, ffi::Font)>>,
    cuts: RefCell<HashMap<String, Option<Cut>>>,
}

/// These have their own colour, and so has everything in data/art/real. In all others grey means ink.
const PAPERS: [&str; 4] = ["sheet", "booklet", "block", "frame"];

fn upload(w: i32, h: i32, dots: &mut [u8]) -> ffi::Texture2D {
    let img = ffi::Image { data: dots.as_mut_ptr().cast(), width: w, height: h, mipmaps: 1, format: 7 };
    unsafe {
        let mut t = ffi::LoadTextureFromImage(img);
        ffi::GenTextureMipmaps(&mut t);
        // Smooth at any size.
        ffi::SetTextureFilter(t, 2);
        ffi::SetTextureWrap(t, 1);
        t
    }
}

impl Print {
    pub fn new(files: &Files) -> Print {
        Print { files: files.clone(), title: Letters::default(), digits: Letters::default(), text: Letters::default(), fonts: Default::default(), loud: Default::default(), cuts: Default::default() }
    }

    /// The fonts picked in the picture lab. True when they changed.
    pub fn letters(&mut self, feel: &Feel) -> bool {
        let of = |k: &str| Letters {
            file: feel.word("letters", k).to_string(),
            size: match feel.get("letters", &format!("{k}_size")) {
                s if s > 0.0 => s,
                _ => 1.0,
            },
            step: feel.get("letters", &format!("{k}_step")),
        };
        let (title, text) = (of("title"), of("text"));
        let digits = if feel.word("letters", "digits").is_empty() { title.clone() } else { of("digits") };
        let new = (&title, &text, &digits) != (&self.title, &self.text, &self.digits);
        if new {
            (self.title, self.text, self.digits) = (title, text, digits);
            self.forget_fonts();
        }
        new
    }
    fn forget_fonts(&self) {
        let loud = self.loud.borrow_mut().take().map(|l| l.1);
        for f in self.fonts.borrow_mut().drain().map(|f| f.1).chain(loud) {
            unsafe { ffi::UnloadFont(f) }
        }
    }
    /// Files changed on disk.
    pub fn reload(&mut self, files: &Files) {
        self.files = files.clone();
        self.forget_fonts();
        for c in self.cuts.borrow_mut().drain().filter_map(|c| c.1) {
            unsafe {
                ffi::UnloadTexture(c.ink);
                ffi::UnloadTexture(c.under);
            }
        }
    }

    fn cut<T>(&self, name: &str, draw: impl FnOnce(&Cut) -> T) -> Option<T> {
        let mut all = self.cuts.borrow_mut();
        if !all.contains_key(name) {
            all.insert(name.to_string(), self.load(name));
        }
        all[name].as_ref().map(draw)
    }
    fn load(&self, name: &str) -> Option<Cut> {
        let bytes = self.files.read(&format!("art/{name}.png")).map_err(|e| eprintln!("{e}")).ok()?;
        unsafe {
            let mut img = ffi::LoadImageFromMemory(c".png".as_ptr(), bytes.as_ptr(), bytes.len() as i32);
            if img.data.is_null() {
                eprintln!("data/art/{name}.png can't be read");
                return None;
            }
            ffi::ImageFormat(&mut img, 7);
            let (w, h) = (img.width, img.height);
            let dots = std::slice::from_raw_parts_mut(img.data.cast::<u8>(), (w * h * 4) as usize);
            let cut = if PAPERS.contains(&name) || name.starts_with("real/") {
                Cut { ink: upload(w, h, dots), under: std::mem::zeroed() }
            } else {
                let mut ink: Vec<u8> = dots.chunks(4).flat_map(|d| [255, 255, 255, d[0]]).collect();
                let mut under: Vec<u8> = dots.chunks(4).flat_map(|d| [255, 255, 255, d[3]]).collect();
                Cut { ink: upload(w, h, &mut ink), under: upload(w, h, &mut under) }
            };
            ffi::UnloadImage(img);
            Some(cut)
        }
    }

    /// Prints a picture. `under` is a second colour below the ink, always a little off, as when two blocks don't quite meet.
    #[allow(clippy::too_many_arguments)]
    pub fn picture(&self, name: &str, x: f32, y: f32, w: f32, h: f32, ink: Rgb, under: Option<Rgb>, a: f32) {
        self.cut(name, |c| {
            let put = |t: ffi::Texture2D, dx: f32, dy: f32, c: Rgb, a: f32| unsafe {
                ffi::DrawTexturePro(
                    t,
                    ffi::Rectangle { x: 0.0, y: 0.0, width: t.width as f32, height: t.height as f32 },
                    ffi::Rectangle { x: x + dx, y: y + dy, width: w, height: h },
                    ffi::Vector2 { x: 0.0, y: 0.0 },
                    0.0,
                    rgba(c, a),
                )
            };
            if let Some(u) = under {
                put(c.under, w * 0.012, w * 0.009, u, a);
            }
            put(c.ink, 0.0, 0.0, ink, a);
        });
    }

    /// One of the two blocks of a picture, exactly where you say.
    #[allow(clippy::too_many_arguments)]
    pub fn layer(&self, name: &str, under: bool, x: f32, y: f32, w: f32, h: f32, c: Rgb, a: f32) {
        self.cut(name, |cut| unsafe {
            let t = if under { cut.under } else { cut.ink };
            ffi::DrawTexturePro(
                t,
                ffi::Rectangle { x: 0.0, y: 0.0, width: t.width as f32, height: t.height as f32 },
                ffi::Rectangle { x, y, width: w, height: h },
                ffi::Vector2 { x: 0.0, y: 0.0 },
                0.0,
                rgba(c, a),
            )
        });
    }

    /// Prints a surface at any size. Its edges, `edge` wide, keep their shape and only the middle is stretched.
    #[allow(clippy::too_many_arguments)]
    pub fn surface(&self, name: &str, x: f32, y: f32, w: f32, h: f32, edge: f32, c: Rgb, a: f32) {
        let edge = edge.min(w * 0.5).min(h * 0.5).max(0.5);
        self.cut(name, |cut| {
            let t = cut.ink;
            // This much of the picture is edge.
            let e = if name == "sheet" { 90.0 } else { 40.0f32 };
            let (tw, th) = (t.width as f32, t.height as f32);
            let (sx, sy) = ([0.0, e, tw - e, tw], [0.0, e, th - e, th]);
            let (dx, dy) = ([x, x + edge, x + w - edge, x + w], [y, y + edge, y + h - edge, y + h]);
            for j in 0..3 {
                for i in 0..3 {
                    unsafe {
                        ffi::DrawTexturePro(
                            t,
                            ffi::Rectangle { x: sx[i], y: sy[j], width: sx[i + 1] - sx[i], height: sy[j + 1] - sy[j] },
                            ffi::Rectangle { x: dx[i], y: dy[j], width: dx[i + 1] - dx[i], height: dy[j + 1] - dy[j] },
                            ffi::Vector2 { x: 0.0, y: 0.0 },
                            0.0,
                            rgba(c, a),
                        )
                    }
                }
            }
        });
    }

    /// Something long at any width. This part of each end keeps its shape and only the middle gets longer or shorter.
    #[allow(clippy::too_many_arguments)]
    pub fn strip(&self, name: &str, x: f32, y: f32, w: f32, h: f32, end: f32, c: Rgb, a: f32) {
        self.cut(name, |cut| {
            let t = cut.ink;
            let (tw, th) = (t.width as f32, t.height as f32);
            let (e, to) = (tw * end, (tw * end * h / th).min(w * 0.5));
            let (sx, dx) = ([0.0, e, tw - e, tw], [x, x + to, x + w - to, x + w]);
            for i in 0..3 {
                unsafe {
                    ffi::DrawTexturePro(t, ffi::Rectangle { x: sx[i], y: 0.0, width: sx[i + 1] - sx[i], height: th }, ffi::Rectangle { x: dx[i], y, width: dx[i + 1] - dx[i], height: h }, ffi::Vector2 { x: 0.0, y: 0.0 }, 0.0, rgba(c, a))
                }
            }
        });
    }

    fn face(&self, f: Face) -> &Letters {
        match f {
            Face::Title => &self.title,
            Face::Text => &self.text,
            Face::Digits => &self.digits,
        }
    }
    /// The size this really gets: pixel fonts only look right when their dots fit the screen's.
    fn real(&self, f: Face, px: f32) -> i32 {
        let l = self.face(f);
        let px = px * l.size;
        let whole = (px / l.step.max(1.0)).round().max(1.0) * l.step;
        let px = if l.step > 0.0 && (whole / px - 1.0).abs() < 0.16 { whole } else { px };
        (px.round() as i32).clamp(6, 400)
    }
    fn font<T>(&self, f: Face, px: i32, with: impl FnOnce(ffi::Font) -> T) -> T {
        let file = &self.face(f).file;
        let mut all = self.fonts.borrow_mut();
        let font = *all.entry((file.clone(), px)).or_insert_with(|| {
            let bytes = self.files.read(&format!("fonts/{file}.ttf")).map_err(|e| eprintln!("{e}")).unwrap_or_default();
            // Letters with accents too, for the names of things here.
            let letters: Vec<i32> = (32..127).chain(161..256).collect();
            unsafe {
                if bytes.is_empty() {
                    return ffi::GetFontDefault();
                }
                // It warns about every letter a font doesn't have.
                ffi::SetTraceLogLevel(5);
                let f = ffi::LoadFontFromMemory(c".ttf".as_ptr(), bytes.as_ptr(), bytes.len() as i32, px, letters.as_ptr(), letters.len() as i32);
                ffi::SetTraceLogLevel(4);
                ffi::SetTextureFilter(f.texture, 1);
                f
            }
        });
        with(font)
    }
    pub fn width(&self, s: &str, px: f32, f: Face) -> f32 {
        let px = self.real(f, px);
        let s: CString = text(s);
        self.font(f, px, |font| unsafe { ffi::MeasureTextEx(font, s.as_ptr(), px as f32, 0.0).x })
    }
    /// `y` is the top of the line, whatever the font.
    #[allow(clippy::too_many_arguments)]
    pub fn write(&self, s: &str, x: f32, y: f32, px: f32, f: Face, c: Rgb, a: f32) {
        let real = self.real(f, px);
        let s: CString = text(s);
        // A font that ends up larger or smaller still sits on the same line.
        let y = y + (px - real as f32) * 0.5;
        self.font(f, real, |font| unsafe {
            ffi::DrawTextEx(font, s.as_ptr(), ffi::Vector2 { x: x.round(), y: y.round() }, real as f32, 0.0, rgba(c, a))
        });
    }
}

impl Print {
    /// A number around a point, painted by hand: every digit sits a little differently, on a hard shadow.
    #[allow(clippy::too_many_arguments)]
    pub fn number(&self, file: &str, s: &str, x: f32, y: f32, tall: f32, c: Rgb, ink: Rgb, a: f32) {
        let mut loud = self.loud.borrow_mut();
        if loud.as_ref().is_none_or(|l| l.0 != file) {
            let bytes = self.files.read(&format!("fonts/{file}.ttf")).map_err(|e| eprintln!("{e}")).unwrap_or_default();
            let letters: Vec<i32> = "0123456789!".chars().map(|c| c as i32).collect();
            let font = unsafe {
                if bytes.is_empty() {
                    ffi::GetFontDefault()
                } else {
                    let mut f = ffi::LoadFontFromMemory(c".ttf".as_ptr(), bytes.as_ptr(), bytes.len() as i32, 120, letters.as_ptr(), letters.len() as i32);
                    ffi::GenTextureMipmaps(&mut f.texture);
                    ffi::SetTextureFilter(f.texture, 2);
                    f
                }
            };
            if let Some((_, old)) = loud.replace((file.to_string(), font)) {
                unsafe { ffi::UnloadFont(old) }
            }
        }
        let font = loud.as_ref().unwrap().1;
        let one = |ch: char| unsafe { ffi::MeasureTextEx(font, text(&ch.to_string()).as_ptr(), tall, 0.0).x };
        // Close together, like letters painted by one hand.
        let tight = tall * 0.03;
        let wide: f32 = s.chars().map(|c| one(c) - tight).sum();
        let step = (tall * 0.028).max(1.0);
        // The whole shadow first, or it falls on the digit before.
        for layer in 0..9 {
            let mut at = x - wide * 0.5;
            for (i, ch) in s.chars().enumerate() {
                let w = one(ch);
                let odd = [-1.0, 0.8, -0.4, 1.0][(i + s.len()) % 4];
                let (mx, my) = (at + w * 0.5, y + odd * tall * 0.035);
                let (dx, dy, c, a) = match layer {
                    0..4 => {
                        let (s, c) = (layer as f32 * std::f32::consts::FRAC_PI_2 + 0.8).sin_cos();
                        (c * step * 1.5, s * step * 1.5, ink, a)
                    }
                    4..8 => (step * (layer - 3) as f32 * 0.8, step * (layer - 2) as f32, ink, a),
                    _ => (0.0, 0.0, c, a),
                };
                let word = text(&ch.to_string());
                let (pos, mid) = (ffi::Vector2 { x: mx + dx, y: my + dy }, ffi::Vector2 { x: w * 0.5, y: tall * 0.5 });
                unsafe { ffi::DrawTextPro(font, word.as_ptr(), pos, mid, odd * 4.0, tall, 0.0, rgba(c, a)) };
                at += w - tight;
            }
        }
    }
}

/// Draws something turned around a point, in degrees, and larger or smaller.
pub fn turned(x: f32, y: f32, degrees: f32, size: f32, draw: impl FnOnce()) {
    unsafe {
        ffi::rlPushMatrix();
        ffi::rlTranslatef(x, y, 0.0);
        ffi::rlRotatef(degrees, 0.0, 0.0, 1.0);
        ffi::rlScalef(size, size, 1.0);
        ffi::rlTranslatef(-x, -y, 0.0);
        draw();
        ffi::rlPopMatrix();
    }
}
