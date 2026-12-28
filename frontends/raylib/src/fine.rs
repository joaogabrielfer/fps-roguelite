//! Masks and weapon parts as they really are: twenty times as fine as in the world, and never in it. Each is drawn
//! on its own little picture, which then hangs on a card, on a string or on the bench.
//! tools/models/fine.py makes the models and works out the light on them.

use crate::cut::Cuts;
use crate::files::Files;
use crate::gfx::{Mat4, Mesh, Program, matrix};
use crate::mounted::{Mounts, On};
use raylib::ffi;
use sim::Vec3;
use toml::Table;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};

/// How a thing is held in front of the camera, in radians.
#[derive(Clone, Copy, Default)]
pub struct Held {
    pub turn: f32,
    pub lean: f32,
    pub roll: f32,
    /// 1 when it just fits.
    pub near: f32,
    pub flash: f32,
    /// 0 is black.
    pub light: f32,
    /// A box in the model's own metres, how much it lights up, and what everything else becomes, and how much.
    pub spot: Option<([f32; 4], f32, [f32; 4])>,
}

struct Model {
    pieces: Vec<Solid>,
    /// Its middle and half of its longest side, where it was modelled.
    mid: Vec3,
    half: f32,
}
struct Solid {
    name: String,
    mesh: Mesh,
    /// The box around it.
    low: Vec3,
    high: Vec3,
}

/// What part of a weapon on the table a picture shows: what's in the middle, and how large. In the weapon's own measure.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub mid: Vec3,
    pub size: f32,
}
impl Frame {
    /// For going from one to another slowly, when a part makes the weapon longer.
    pub fn lerp(self, to: Frame, k: f32) -> Frame {
        Frame { mid: self.mid.lerp(to.mid, k), size: self.size + (to.size - self.size) * k }
    }
}

/// How to draw a weapon on the table with its parts.
#[derive(Clone, Copy, Default)]
pub struct Laid<'a> {
    pub held: Held,
    /// Without one it fits exactly.
    pub frame: Option<Frame>,
    /// The part you're only trying on. It glows.
    pub new: Option<&'a str>,
}

pub struct Fine {
    files: Files,
    program: Program,
    material: ffi::Material,
    models: RefCell<HashMap<String, Option<Model>>>,
    mounts: Mounts,
    pub time: Cell<f32>,
    /// Items.
    pub cuts: Cuts,
}

const FOV: f32 = 22.0;

impl Fine {
    pub fn new(files: &Files, raw: &Table) -> Fine {
        let program = Program::new(Some(include_str!("shaders/fine.vs")), include_str!("shaders/fine.fs"));
        let mut material = unsafe { ffi::LoadMaterialDefault() };
        material.shader = program.raw;
        Fine { files: files.clone(), program, material, models: Default::default(), mounts: Mounts::load(raw).unwrap_or_default(), time: Cell::new(0.0), cuts: Cuts::new(files) }
    }
    /// Files changed on disk.
    pub fn reload(&mut self, files: &Files, raw: &Table) {
        self.files = files.clone();
        if let Ok(m) = Mounts::load(raw) {
            self.mounts = m;
        }
        self.models.borrow_mut().clear();
        self.cuts.reload(files);
    }
    /// Whether there is one. Without it, its woodcut is used.
    pub fn has(&self, name: &str) -> bool {
        self.models.borrow_mut().entry(name.into()).or_insert_with(|| load(&self.files.read(&format!("models/fine_{name}.mask")).ok()?, None)).is_some()
    }
    /// A part of a weapon, in the measure of that weapon, so that the marks of the brush are as large on both.
    fn has_on(&self, name: &str, half: f32) -> bool {
        self.models.borrow_mut().entry(name.into()).or_insert_with(|| load(&self.files.read(&format!("models/fine_{name}.mask")).ok()?, Some(half))).is_some()
    }

    /// Draws one onto a picture that belongs to somebody else. Not while something else is being drawn on.
    pub fn draw(&self, on: &mut ffi::RenderTexture2D, name: &str, h: Held) {
        self.several(on, &[(name, Vec3::ZERO, 1.0, h)]);
    }
    /// Several at once, each with a place and a size. The picture is 2 high, and x goes to the right.
    pub fn several(&self, on: &mut ffi::RenderTexture2D, all: &[(&str, Vec3, f32, Held)]) {
        self.begin(on);
        let p = &self.program;
        for (name, at, size, h) in all {
            if !self.has(name) {
                continue;
            }
            let models = self.models.borrow();
            let Some(m) = models.get(*name).and_then(Option::as_ref) else { continue };
            p.set("flash", &[h.flash]);
            p.set("dark", &[if h.light > 0.0 { h.light } else { 1.0 }]);
            self.spot(h, m.mid, m.half);
            // The camera looks along z, so right is -x.
            let at = Mat4::from_translation(Vec3::new(-at.x, at.y, at.z))
                * Mat4::from_rotation_z(h.roll)
                * Mat4::from_rotation_x(h.lean)
                * Mat4::from_rotation_y(-h.turn)
                * Mat4::from_scale(Vec3::splat(size * if h.near > 0.0 { h.near } else { 1.0 }));
            m.pieces.iter().for_each(|q| unsafe { ffi::DrawMesh(q.mesh.raw, self.material, matrix(at)) });
        }
        self.end(on);
    }
    fn begin(&self, on: &ffi::RenderTexture2D) {
        let p = &self.program;
        let far = 1.06 / (FOV.to_radians() * 0.5).tan();
        unsafe {
            ffi::BeginTextureMode(*on);
            ffi::ClearBackground(ffi::Color { r: 0, g: 0, b: 0, a: 0 });
            ffi::rlSetClipPlanes(1.0, 20.0);
            ffi::BeginMode3D(ffi::Camera3D {
                position: ffi::Vector3 { x: 0.0, y: 0.0, z: -far },
                target: ffi::Vector3 { x: 0.0, y: 0.0, z: 0.0 },
                up: ffi::Vector3 { x: 0.0, y: 1.0, z: 0.0 },
                fovy: FOV,
                projection: 0,
            });
            ffi::rlDisableBackfaceCulling();
        }
        p.set("eye", &[0.0, 0.0, -far]);
        p.set("time", &[self.time.get()]);
    }
    fn end(&self, on: &mut ffi::RenderTexture2D) {
        unsafe {
            ffi::EndMode3D();
            ffi::EndTextureMode();
            ffi::rlEnableBackfaceCulling();
            ffi::GenTextureMipmaps(&mut on.texture);
            ffi::SetTextureFilter(on.texture, 2);
        }
    }
    fn spot(&self, h: &Held, mid: Vec3, half: f32) {
        let (spot, lit, rest) = h.spot.unwrap_or_default();
        let p = &self.program;
        p.set("spot", &[(spot[0] - mid.x) / half, (spot[1] - mid.y) / half, (spot[2] - mid.x) / half, (spot[3] - mid.y) / half]);
        p.set("lit", &[lit]);
        p.set("rest", &rest);
    }

    /// A weapon ("whip" or "shotgun") lying on its side with these parts built onto it. The picture can have any shape.
    ///
    /// ```ignore
    /// fine.laid(&mut picture, "shotgun", &run.parts, &Laid::default());
    /// // The same with one more, that glows:
    /// fine.laid(&mut picture, "shotgun", &fine.with("shotgun", &run.parts, "long_tom"), &Laid { new: Some("long_tom"), ..Default::default() });
    /// ```
    pub fn laid(&self, on: &mut ffi::RenderTexture2D, weapon: &str, parts: &[String], spots: Option<&BTreeMap<String, String>>, o: &Laid) {
        let base = format!("laid_{weapon}");
        let wide = on.texture.width as f32 / on.texture.height.max(1) as f32;
        let frame = o.frame.unwrap_or_else(|| self.frame(weapon, parts, spots, wide));
        self.begin(on);
        if self.has(&base) {
            let whole = whole(&o.held, frame);
            let (mid, half) = self.models.borrow().get(&base).and_then(Option::as_ref).map_or((Vec3::ZERO, 1.0), |m| (m.mid, m.half));
            let p = &self.program;
            p.set("flash", &[o.held.flash]);
            p.set("dark", &[if o.held.light > 0.0 { o.held.light } else { 1.0 }]);
            self.spot(&o.held, mid, half);
            let w = self.mounts.0.get(weapon);
            let on = w.map_or(vec![], |w| w.on_side(parts, spots, true, false));
            for q in &on {
                self.has_on(&q.piece.file, half);
            }
            let models = self.models.borrow();
            for q in models[&base].iter().flat_map(|m| &m.pieces).filter(|q| w.is_none_or(|w| !w.hides(parts, &q.name))) {
                unsafe { ffi::DrawMesh(q.mesh.raw, self.material, matrix(whole)) };
            }
            for q in &on {
                let Some(m) = models.get(&q.piece.file).and_then(Option::as_ref) else { continue };
                if o.new == Some(q.part) {
                    p.set("spot", &[-99.0, -99.0, 99.0, 99.0]);
                    p.set("lit", &[0.40 + 0.25 * (self.time.get() * 4.5).sin()]);
                } else {
                    self.spot(&o.held, mid, half);
                }
                let flip = if q.flip { Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0)) } else { Mat4::IDENTITY };
                m.pieces.iter().for_each(|s| unsafe { ffi::DrawMesh(s.mesh.raw, self.material, matrix(whole * mount(q, mid, half) * flip)) });
            }
        }
        self.end(on);
    }
    /// These parts and one more, which takes the place of the one that was there.
    pub fn with(&self, weapon: &str, parts: &[String], new: &str) -> Vec<String> {
        let place = |id: &str| self.mounts.0.get(weapon).and_then(|w| w.parts.get(id)).map(|p| p.place.as_str());
        parts.iter().filter(|p| *p != new && (place(p).is_none() || place(p) != place(new))).cloned().chain([new.to_string()]).collect()
    }
    /// What `laid` shows of a weapon with these parts, for a picture that is `wide` times as wide as it's high.
    pub fn frame(&self, weapon: &str, parts: &[String], spots: Option<&BTreeMap<String, String>>, wide: f32) -> Frame {
        let base = format!("laid_{weapon}");
        let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
        if self.has(&base) {
            let (mid, half) = self.models.borrow()[&base].as_ref().map_or((Vec3::ZERO, 1.0), |m| (m.mid, m.half));
            let w = self.mounts.0.get(weapon);
            let on = w.map_or(vec![], |w| w.on_side(parts, spots, true, false));
            for q in &on {
                self.has_on(&q.piece.file, half);
            }
            let models = self.models.borrow();
            for q in models[&base].iter().flat_map(|m| &m.pieces).filter(|q| w.is_none_or(|w| !w.hides(parts, &q.name))) {
                (low, high) = (low.min(q.low), high.max(q.high));
            }
            for q in &on {
                let flip = if q.flip { Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0)) } else { Mat4::IDENTITY };
                let at = mount(q, mid, half) * flip;
                for s in models.get(&q.piece.file).and_then(Option::as_ref).iter().flat_map(|m| &m.pieces) {
                    for i in 0..8 {
                        let c = Vec3::new(if i & 1 > 0 { s.low.x } else { s.high.x }, if i & 2 > 0 { s.low.y } else { s.high.y }, if i & 4 > 0 { s.low.z } else { s.high.z });
                        let c = at.transform_point3(c);
                        (low, high) = (low.min(c), high.max(c));
                    }
                }
            }
        }
        if low.x > high.x {
            return Frame { mid: Vec3::ZERO, size: 1.0 };
        }
        let size = (high - low).max(Vec3::splat(0.01)) * 0.5;
        // A little air, for when it moves.
        Frame { mid: ((low + high) * 0.5).with_z(0.0), size: (wide / size.x).min(1.0 / size.y) * 0.94 }
    }
    /// Where every place of the weapon is on the picture that `laid` draws: 0, 0 is its top left corner and 1, 1 the other one.
    pub fn places(&self, weapon: &str, parts: &[String], spots: Option<&BTreeMap<String, String>>, wide: f32, o: &Laid) -> Vec<(String, [f32; 2])> {
        let base = format!("laid_{weapon}");
        let frame = o.frame.unwrap_or_else(|| self.frame(weapon, parts, spots, wide));
        self.has(&base);
        let (mid, half) = self.models.borrow().get(&base).and_then(Option::as_ref).map_or((Vec3::ZERO, 1.0), |m| (m.mid, m.half));
        let whole = whole(&o.held, frame);
        let far = 1.06 / (FOV.to_radians() * 0.5).tan();
        let Some(w) = self.mounts.0.get(weapon) else { return vec![] };
        w.places
            .iter()
            .filter(|(_, p)| p.shown)
            .map(|(name, p)| {
                let at = w.place(parts, name, true).0 + p.mark.map_or(Vec3::ZERO, |m| Vec3::from(m) - Vec3::from(p.laid));
                let q = whole.transform_point3((at - mid) / half);
                let k = far / (far + q.z) / 1.06;
                (name.clone(), [0.5 - q.x * k / wide * 0.5, 0.5 - q.y * k * 0.5])
            })
            .collect()
    }

    /// A picture of it for a file, on brown paper. "whip/needle,+bell_cord".
    pub fn photo(&self, what: &str, size: (i32, i32), file: &std::path::Path) -> Result<(), String> {
        let (weapon, list) = what.split_once('/').unwrap_or((what, ""));
        let parts: Vec<String> = list.split(',').filter(|p| !p.is_empty()).map(|p| p.trim_start_matches('+').to_string()).collect();
        let o = Laid { new: list.split(',').find_map(|p| p.strip_prefix('+')), held: Held { lean: 0.08, ..Default::default() }, ..Default::default() };
        self.time.set(0.35);
        unsafe {
            let (mut fine, on) = (ffi::LoadRenderTexture(size.0 * 2, size.1 * 2), ffi::LoadRenderTexture(size.0, size.1));
            // One thing by its own name gets nothing behind it, to put it somewhere else.
            let alone = self.has(weapon);
            let flat = weapon.strip_prefix("print_");
            let item = weapon.strip_prefix("cut_").or(flat).and_then(|n| Some((n, self.cuts.shape(n)?)));
            if alone || item.is_some() {
                if let Some((name, (long, wide))) = item {
                    let size = (1.86 / long).min(0.95 / wide);
                    let hung = crate::cut::Hung { name, at: (0.0, 0.95), size, turn: 0.45, nod: -0.12, ..Default::default() };
                    if flat.is_some() {
                        self.cuts.print(&mut fine, &crate::cut::Hung { at: (0.0, long * size * 0.5), ..hung }, [255; 3]);
                    } else {
                        self.cuts.draw(&mut fine, &[hung]);
                    }
                } else {
                    self.draw(&mut fine, weapon, Held { turn: 0.25, lean: 0.10, near: 0.86, ..Default::default() });
                }
                let mut img = ffi::LoadImageFromTexture(fine.texture);
                ffi::ImageFlipVertical(&mut img);
                ffi::ImageResize(&mut img, size.0, size.1);
                let done = ffi::ExportImage(img, crate::gfx::text(&file.to_string_lossy()).as_ptr());
                ffi::UnloadImage(img);
                ffi::UnloadRenderTexture(fine);
                ffi::UnloadRenderTexture(on);
                return if done { Ok(()) } else { Err(format!("{} can't be written", file.display())) };
            } else {
                self.laid(&mut fine, weapon, &parts, None, &o);
            }
            ffi::BeginTextureMode(on);
            ffi::ClearBackground(ffi::Color { r: 58, g: 40, b: 34, a: 255 });
            let (w, h) = (size.0 as f32, size.1 as f32);
            let all = ffi::Rectangle { x: 0.0, y: 0.0, width: w * 2.0, height: -h * 2.0 };
            ffi::DrawTexturePro(fine.texture, all, ffi::Rectangle { x: 0.0, y: 0.0, width: w, height: h }, ffi::Vector2 { x: 0.0, y: 0.0 }, 0.0, ffi::Color { r: 255, g: 255, b: 255, a: 255 });
            for (_, at) in self.places(weapon, &parts, None, w / h, &o) {
                ffi::DrawCircleLines((at[0] * w) as i32, (at[1] * h) as i32, 5.0, ffi::Color { r: 255, g: 220, b: 120, a: 255 });
            }
            ffi::EndTextureMode();
            let mut img = ffi::LoadImageFromTexture(on.texture);
            ffi::ImageFlipVertical(&mut img);
            crate::gfx::save_png(img, file)?;
            ffi::UnloadRenderTexture(fine);
            ffi::UnloadRenderTexture(on);
        }
        Ok(())
    }
}

/// Puts what a frame shows onto the picture, held like this.
fn whole(h: &Held, f: Frame) -> Mat4 {
    Mat4::from_rotation_z(h.roll)
        * Mat4::from_rotation_x(h.lean)
        * Mat4::from_rotation_y(-h.turn)
        * Mat4::from_scale(Vec3::splat(f.size * if h.near > 0.0 { h.near } else { 1.0 }))
        * Mat4::from_translation(-f.mid)
}
/// Where a part goes, in the measure of its weapon.
fn mount(q: &On, mid: Vec3, half: f32) -> Mat4 {
    Mat4::from_scale_rotation_translation(Vec3::splat(q.size), q.turn, (q.at - mid) / half)
}

/// One model is "MASK", and "LAID" has several pieces in one measure. With `half` it's turned into that measure,
/// from where it was modelled.
fn load(b: &[u8], half: Option<f32>) -> Option<Model> {
    let word = |i: usize| Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?));
    let real = |i: usize| word(i).map(f32::from_bits);
    let (many, mut from) = match b.get(..4)? {
        b"MASK" => (1, 12),
        b"LAID" => (word(4)? as usize, 8),
        _ => return None,
    };
    let alone = from == 12;
    let mut m = Model { pieces: vec![], mid: Vec3::new(real(from)?, real(from + 4)?, real(from + 8)?), half: real(from + 12)? };
    from += 16;
    for _ in 0..many {
        let (name, points, tris) = if alone {
            (String::new(), word(4)? as usize, word(8)? as usize)
        } else {
            let name = String::from_utf8_lossy(b.get(from..from + 16)?).trim_end_matches('\0').to_string();
            from += 24;
            (name, word(from - 8)? as usize, word(from - 4)? as usize)
        };
        let (at, way, col, tri) = (from, from + points * 6, from + points * 10, from + points * 14);
        from = tri + tris * 6;
        if b.len() < from || points > 65535 {
            return None;
        }
        let mut pos: Vec<f32> = b[at..way].chunks(2).map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32000.0).collect();
        if let Some(h) = half {
            let mid = m.mid.to_array();
            pos.iter_mut().enumerate().for_each(|(i, p)| *p = (*p * m.half + mid[i % 3]) / h);
        }
        let (mut normal, mut kind) = (Vec::with_capacity(points * 3), Vec::with_capacity(points * 2));
        for c in b[way..col].chunks(4) {
            normal.extend(c[..3].iter().map(|v| *v as i8 as f32 / 127.0));
            kind.extend([c[3] as f32 / 255.0, 0.0]);
        }
        let index: Vec<u16> = b[tri..from].chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        if index.iter().any(|i| *i as usize >= points) {
            return None;
        }
        let (low, high) = pos.chunks(3).map(Vec3::from_slice).fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(p), h.max(p)));
        m.pieces.push(Solid { name, mesh: Mesh::indexed(&pos, &normal, &b[col..tri], &kind, &index), low, high });
    }
    Some(m)
}
