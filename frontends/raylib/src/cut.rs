//! Items as real things: cut with a knife in flat planes, and painted. Each hangs from a point of a picture of its own,
//! which then goes on a card. tools/models/cuts.py makes them.

use crate::files::Files;
use crate::gfx::{Mat4, Mesh, Program, matrix};
use raylib::ffi;
use sim::Vec3;
use std::cell::RefCell;
use std::collections::HashMap;

/// How one of them hangs. Turns are in radians: around the upright line, nodding, and swinging.
#[derive(Clone, Copy)]
pub struct Hung<'a> {
    pub name: &'a str,
    /// Where it hangs, in half heights of the picture from its middle. x goes right and y goes up.
    pub at: (f32, f32),
    /// How long one of its metres is, in the same measure.
    pub size: f32,
    pub turn: f32,
    pub nod: f32,
    pub swing: f32,
    /// 1 is as painted.
    pub light: f32,
}
impl Default for Hung<'_> {
    fn default() -> Self {
        Hung { name: "", at: (0.0, 0.9), size: 1.0, turn: 0.0, nod: 0.0, swing: 0.0, light: 1.0 }
    }
}

struct Model {
    mesh: Mesh,
    top: Vec3,
    /// How far down it goes from where it hangs, and how far to the sides.
    long: f32,
    wide: f32,
}

pub struct Cuts {
    files: Files,
    program: Program,
    press: Program,
    material: ffi::Material,
    models: RefCell<HashMap<String, Option<Model>>>,
}

impl Cuts {
    pub fn new(files: &Files) -> Cuts {
        let program = Program::new(Some(include_str!("shaders/cut.vs")), include_str!("shaders/cut.fs"));
        let mut material = unsafe { ffi::LoadMaterialDefault() };
        material.shader = program.raw;
        Cuts { files: files.clone(), program, press: Program::new(None, include_str!("shaders/press.fs")), material, models: Default::default() }
    }
    /// Files changed on disk.
    pub fn reload(&mut self, files: &Files) {
        self.files = files.clone();
        self.models.borrow_mut().clear();
    }
    /// Whether there is one, how far it hangs down and how wide it is, in its own metres.
    pub fn shape(&self, name: &str) -> Option<(f32, f32)> {
        self.models.borrow_mut().entry(name.into()).or_insert_with(|| load(&self.files.read(&format!("models/cut_{name}.cut")).ok()?)).as_ref().map(|m| (m.long, m.wide))
    }

    /// Paints these onto a picture that belongs to somebody else. Not while something else is being drawn on.
    pub fn draw(&self, on: &mut ffi::RenderTexture2D, all: &[Hung]) {
        self.make(on, all, None, 2.0)
    }
    /// The same thing as a woodcut, black on this paper.
    pub fn print(&self, on: &mut ffi::RenderTexture2D, h: &Hung, paper: [u8; 3]) {
        self.make(on, &[*h], Some(paper.map(|c| c as f32 / 255.0)), 1.0)
    }
    fn make(&self, on: &mut ffi::RenderTexture2D, all: &[Hung], paper: Option<[f32; 3]>, dots: f32) {
        let p = &self.program;
        unsafe {
            ffi::BeginTextureMode(*on);
            ffi::ClearBackground(ffi::Color { r: 0, g: 0, b: 0, a: 0 });
            ffi::rlDrawRenderBatchActive();
            ffi::rlEnableDepthTest();
            ffi::rlEnableBackfaceCulling();
        }
        p.set("print", &[paper.is_some() as u8 as f32]);
        p.set("paper", &paper.unwrap_or_default());
        p.set("dot_size", &[dots]);
        let high = on.texture.height as f32 / on.texture.width.max(1) as f32;
        for h in all {
            if self.shape(h.name).is_none() {
                continue;
            }
            let models = self.models.borrow();
            let Some(m) = &models[h.name] else { continue };
            let held = Mat4::from_rotation_z(h.swing) * Mat4::from_rotation_x(h.nod) * Mat4::from_rotation_y(h.turn);
            p.set_matrix("held", held);
            p.set("top", &m.top.to_array());
            p.set("place", &[h.at.0, h.at.1, h.size, high]);
            p.set("light", &[h.light]);
            p.set("lamp", &[h.turn.sin() * 0.3, h.nod.sin() * 0.3]);
            // First a little fatter and from inside, which leaves a dark line around it.
            for (ink, fat, side) in [(1.0, if paper.is_some() { 0.022 } else { 0.0125 }, 1), (0.0, 0.0, 0)] {
                p.set("ink", &[ink]);
                p.set("fat", &[fat]);
                unsafe {
                    ffi::rlSetCullFace(side);
                    ffi::DrawMesh(m.mesh.raw, self.material, matrix(Mat4::IDENTITY));
                }
            }
        }
        unsafe {
            ffi::rlSetCullFace(1);
            ffi::rlDisableDepthTest();
            ffi::EndTextureMode();
            ffi::GenTextureMipmaps(&mut on.texture);
            ffi::SetTextureFilter(on.texture, 2);
        }
    }
    /// Lays a woodcut over metal as if it was pressed into it from behind.
    pub fn press(&self, t: &ffi::RenderTexture2D, x: f32, y: f32, side: f32) {
        let (w, h) = (t.texture.width as f32, t.texture.height as f32);
        unsafe {
            ffi::BeginShaderMode(self.press.raw);
            let to = ffi::Rectangle { x, y, width: side, height: side };
            ffi::DrawTexturePro(t.texture, ffi::Rectangle { x: 0.0, y: 0.0, width: w, height: -h }, to, ffi::Vector2 { x: 0.0, y: 0.0 }, 0.0, ffi::Color { r: 255, g: 255, b: 255, a: 255 });
            ffi::EndShaderMode();
        }
    }
}

/// "CUT1", and what tools/models/cuts.py says. Every triangle gets corners of its own.
fn load(b: &[u8]) -> Option<Model> {
    let real = |i: usize| Some(f32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?));
    if b.get(..4)? != b"CUT1" {
        return None;
    }
    let n = u32::from_le_bytes(b.get(4..8)?.try_into().ok()?) as usize;
    let (step, top, low) = (real(8)?, Vec3::new(real(12)?, real(16)?, real(20)?), real(24)?);
    let (edges, paint, sky) = (28 + n * 18, 28 + n * 21, 28 + n * 22);
    if b.len() < sky + n * 3 || n * 3 > 65535 {
        return None;
    }
    let pos: Vec<f32> = b[28..edges].chunks(2).map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 * step).collect();
    let at = |i: usize| Vec3::from_slice(&pos[i * 3..]);
    let key = |p: Vec3| (p * 2000.0).round().as_ivec3();
    let mut sum: HashMap<_, Vec3> = HashMap::new();
    let across: Vec<Vec3> = (0..n).map(|t| (at(t * 3 + 1) - at(t * 3)).cross(at(t * 3 + 2) - at(t * 3))).collect();
    for i in 0..n * 3 {
        *sum.entry(key(at(i))).or_default() += across[i / 3].normalize_or_zero();
    }
    let (mut kind, mut normal, mut out) = (vec![], vec![], vec![]);
    for i in 0..n * 3 {
        let (t, k) = (i / 3, i % 3);
        let far = at(t * 3 + (k + 1) % 3).distance(at(t * 3 + (k + 2) % 3)).max(1e-6);
        let e = &b[edges + t * 3..edges + t * 3 + 3];
        kind.extend([across[t].length() / far, (e[0] as u32 + e[1] as u32 * 3 + e[2] as u32 * 9 + b[paint + t] as u32 * 27) as f32]);
        normal.extend(across[t].normalize_or_zero().to_array());
        out.extend(sum[&key(at(i))].normalize_or_zero().extend(b[sky + i] as f32 / 255.0).to_array());
    }
    let wide = (0..n * 3).map(|i| (at(i).x - top.x).abs()).fold(0.0, f32::max);
    Some(Model { mesh: Mesh::loose(&pos, &normal, &out, &kind), top, long: top.y - low, wide })
}
