//! The Picture page of the menu shows every version of the option you're on, side by side. Click one to pick it.
//! One is drawn in every picture of the game, so they move, and it costs little.

use crate::cards::{Deck, Picks, drop_target, printed};
use crate::controls::Controls;
use crate::feel::{Feel, Settings};
use crate::fine::Fine;
use crate::gfx::{Gfx, Rgb};
use crate::hud::{Hud, INK, PAPER};
use crate::print::{Face, Print};
use crate::view::View;
use raylib::ffi;
use sim::data::{DoorKind, Stat};
use sim::gifts::{Ask, Thing};
use sim::run::Card;
use sim::{Command, Input, Sim};

const LIT: Rgb = [255, 214, 110];

#[derive(Default)]
pub struct Preview {
    /// Which effect, and how large the window was.
    of: Option<(usize, (i32, i32))>,
    tiles: Vec<Tile>,
    next: usize,
}
struct Tile {
    /// Where it hangs, and its picture.
    at: [f32; 4],
    picture: Option<ffi::RenderTexture2D>,
}

/// What is laid out to show this effect. None if it's about the street.
fn cards(sim: &Sim, id: &str) -> Option<(Ask, Vec<Card>)> {
    let of = |what: Thing, rank: usize| Card { what, rank, price: 0 };
    let data = &sim.data;
    let sewn = |n: usize| data.masks.iter().skip(n).filter_map(|(m, d)| Some(of(Thing::Stitch { mask: m.clone(), name: d.stitch.keys().next()?.clone() }, 1)));
    Some(match id {
        "prints" | "behind" => (Ask::LevelUp, vec![of(Thing::Stat(Stat::Damage), 0), of(Thing::Stat(Stat::Speed), 1), of(Thing::Stat(Stat::Luck), 2)]),
        "faces" => (Ask::Door(DoorKind::Mask), data.masks.keys().skip(1).take(2).map(|m| of(Thing::Mask(m.clone()), 0)).chain(sewn(1).take(1)).collect()),
        "badge" => (Ask::Door(DoorKind::Mask), sewn(1).take(3).collect()),
        "parts" => {
            let on = |id: &String| sim.run.as_ref().is_some_and(|r| r.part(id));
            let all = data.parts.get(&sim.arms.weapon)?;
            (Ask::Door(DoorKind::Part), all.iter().filter(|p| !on(p.0)).take(3).map(|(id, p)| of(Thing::Part(id.clone()), p.rank)).collect())
        }
        _ => return None,
    })
}

/// As large as they can be, next to the paper at the left.
fn places(n: usize, (w, h): (f32, f32)) -> Vec<[f32; 4]> {
    let k = h / 1080.0;
    let (x0, gap) = (962.0 * k, 22.0 * k);
    let (wide, high) = (w - x0 - 26.0 * k, h - 48.0 * k);
    if wide < 200.0 * k {
        return vec![];
    }
    let shape = w / h;
    let size = |across: usize| {
        let down = n.div_ceil(across);
        let a = (wide - gap * (across - 1) as f32) / across as f32;
        let b = (high - gap * (down - 1) as f32) / down as f32;
        a.min(b * shape)
    };
    let across = if size(1) >= size(2) { 1 } else { 2 };
    let (a, b) = (size(across), size(across) / shape);
    let down = n.div_ceil(across);
    let y0 = (h - b * down as f32 - gap * (down - 1) as f32) * 0.5;
    let x1 = x0 + (wide - a * across as f32 - gap * (across - 1) as f32) * 0.5;
    (0..n).map(|i| [x1 + (i % across) as f32 * (a + gap), y0 + (i / across) as f32 * (b + gap), a, b]).collect()
}

/// Everything it takes to draw the game.
pub struct With<'a> {
    pub g: &'a mut Gfx,
    pub view: &'a mut View,
    pub sim: &'a Sim,
    pub set: &'a Settings,
    pub keys: &'a Controls,
    pub print: &'a Print,
    pub fine: &'a Fine,
    pub look: (f32, f32),
    pub window: (i32, i32),
}

impl Preview {
    pub fn close(&mut self) {
        self.of = None;
        self.tiles.drain(..).filter_map(|t| t.picture).for_each(drop_target);
    }

    /// Draws one of them. Call it before anything is drawn on the window. `which` is the effect you're on.
    pub fn update(&mut self, which: Option<usize>, feel: &mut Feel, w: With) {
        let Some(i) = which else { return self.close() };
        if self.of != Some((i, w.window)) {
            self.close();
            self.of = Some((i, w.window));
            self.next = 0;
            self.tiles = places(feel.list[i].options.len(), (w.window.0 as f32, w.window.1 as f32)).into_iter().map(|at| Tile { at, picture: None }).collect();
        }
        if self.tiles.is_empty() {
            return;
        }
        let n = self.next % self.tiles.len();
        let staged = cards(w.sim, &feel.list[i].id);
        // Cards lie still, so once is enough.
        if staged.is_some() && self.tiles[n].picture.is_some() {
            return;
        }
        self.next = n + 1;
        // The game looks like that version for as long as it takes.
        let was: Vec<usize> = feel.list.iter().map(|e| e.pick).collect();
        feel.pick(i, n);
        let [_, _, wide, high] = self.tiles[n].at;
        let size = (wide.round() as i32, high.round() as i32);
        // Cards hang in the middle, so only that part of the screen is shown, and larger.
        let near = match (&staged, feel.list[i].id.as_str()) {
            (None, _) | (_, "parts") => 1.0,
            _ => 1.55,
        };
        let full = ((size.0 as f32 * near) as i32, (size.1 as f32 * near) as i32);
        let mut deck = None;
        if let Some((ask, list)) = staged {
            let mut sim = w.sim.clone();
            if sim.run.is_none() {
                sim.step(&Input::default(), &[Command::Try { what: Thing::Hook, rank: 0 }]);
            }
            if let Some(r) = &mut sim.run {
                (r.ask, r.cards) = (ask, list);
            }
            let mut d = Deck::new(&sim.data.raw);
            d.pick(Picks::of(feel));
            d.reload(&sim.data.raw);
            let hud = Hud::new(full.0, full.1, w.print);
            // Until they have fallen and turned over. This goes nowhere.
            let nowhere = unsafe { ffi::LoadRenderTexture(full.0, full.1) };
            for _ in 0..8 {
                d.update(&sim, w.print, w.fine, size.1.max(540), 0.4);
                unsafe { ffi::BeginTextureMode(nowhere) };
                d.draw(&hud, w.keys, (-99.0, -99.0), &sim, false, 0.4);
                unsafe { ffi::EndTextureMode() };
            }
            d.update(&sim, w.print, w.fine, size.1.max(540), 0.0);
            drop_target(nowhere);
            deck = Some((d, sim));
        }
        w.view.draw(w.g, w.sim, feel, w.set, w.look, 1.0, None, w.window, None);
        let mut finish = w.view.finish(w.sim, feel);
        if let Some((d, _)) = &deck {
            finish.hush = d.hush(feel);
        }
        w.g.finish(&finish);
        let on = self.tiles[n].picture.get_or_insert_with(|| printed(size.0 as f32, size.1 as f32, || {}));
        let whole = unsafe { ffi::LoadRenderTexture(full.0, full.1) };
        unsafe { ffi::BeginTextureMode(whole) };
        w.g.show(full, &finish);
        if let Some((d, sim)) = &mut deck {
            d.draw(&Hud::new(full.0, full.1, w.print), w.keys, (-99.0, -99.0), sim, false, 0.0);
        }
        unsafe {
            ffi::EndTextureMode();
            ffi::BeginTextureMode(*on);
            let (sw, sh, fw, fh) = (size.0 as f32, size.1 as f32, full.0 as f32, full.1 as f32);
            let r = |x: f32, y: f32, width: f32, height: f32| ffi::Rectangle { x, y, width, height };
            ffi::DrawTexturePro(whole.texture, r((fw - sw) * 0.5, (fh - sh) * 0.5, sw, -sh), r(0.0, 0.0, sw, sh), ffi::Vector2 { x: 0.0, y: 0.0 }, 0.0, crate::gfx::rgba([255; 3], 1.0));
            ffi::EndTextureMode();
            ffi::UnloadRenderTexture(whole);
            ffi::GenTextureMipmaps(&mut on.texture);
        }
        if let Some((mut d, _)) = deck {
            d.forget();
        }
        for (e, p) in feel.list.iter_mut().zip(was) {
            e.pick = p;
        }
    }

    /// Hangs them next to the page. Gives the one you clicked.
    pub fn draw(&self, hud: &Hud, feel: &Feel, mouse: (f32, f32), click: bool) -> Option<usize> {
        let e = &feel.list[self.of?.0];
        let mut hit = None;
        let k = hud.h / 1080.0;
        for (n, t) in self.tiles.iter().enumerate() {
            let (Some(p), Some((name, _))) = (&t.picture, e.options.get(n)) else { continue };
            let [x, y, w, h] = t.at;
            let over = mouse.0 > x && mouse.0 < x + w && mouse.1 > y && mouse.1 < y + h;
            if over && click {
                hit = Some(n);
            }
            let on = e.pick == n;
            let edge = if on { 6.0 } else if over { 5.0 } else { 3.0 } * k;
            hud.print.surface("block", x - edge + 7.0 * k, y - edge + 9.0 * k, w + edge * 2.0, h + edge * 2.0, 10.0 * k, INK, 0.6);
            hud.print.surface("block", x - edge, y - edge, w + edge * 2.0, h + edge * 2.0, 10.0 * k, if on { LIT } else if over { PAPER } else { INK }, 1.0);
            hud.thing(p, x + w * 0.5, y + h * 0.5, w, h, 1.0);
            let px = 30.0 * k;
            let tw = hud.print.width(name, px, Face::Text) + 28.0 * k;
            hud.print.surface("block", x + 12.0 * k, y + h - 28.0 * k, tw, 42.0 * k, 8.0 * k, if on { LIT } else { INK }, 0.95);
            hud.print.write(name, x + 26.0 * k, y + h - 23.0 * k, px, Face::Text, if on { INK } else { PAPER }, 1.0);
        }
        hit
    }
}
