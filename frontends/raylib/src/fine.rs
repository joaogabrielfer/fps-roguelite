//! Masks and weapon parts as they really are: twenty times as fine as in the world, and never in it. Each is drawn
//! on its own little picture, which then hangs on a card, on a string or on the bench.
//! tools/models/fine.py makes the models and works out the light on them.

use crate::files::Files;
use crate::gfx::{Mat4, Mesh, Program, matrix};
use raylib::ffi;
use sim::Vec3;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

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
    mesh: Mesh,
    /// Its middle and half of its longest side, where it was modelled.
    mid: Vec3,
    half: f32,
}

pub struct Fine {
    files: Files,
    program: Program,
    material: ffi::Material,
    models: RefCell<HashMap<String, Option<Model>>>,
    pub time: Cell<f32>,
}

const FOV: f32 = 22.0;

impl Fine {
    pub fn new(files: &Files) -> Fine {
        let program = Program::new(Some(include_str!("shaders/fine.vs")), include_str!("shaders/fine.fs"));
        let mut material = unsafe { ffi::LoadMaterialDefault() };
        material.shader = program.raw;
        Fine { files: files.clone(), program, material, models: Default::default(), time: Cell::new(0.0) }
    }
    /// Files changed on disk.
    pub fn reload(&mut self, files: &Files) {
        self.files = files.clone();
        self.models.borrow_mut().clear();
    }
    /// Whether there is one. Without it, its woodcut is used.
    pub fn has(&self, name: &str) -> bool {
        self.models.borrow_mut().entry(name.into()).or_insert_with(|| load(&self.files.read(&format!("models/fine_{name}.mask")).ok()?)).is_some()
    }

    /// Draws one onto a picture that belongs to somebody else. Not while something else is being drawn on.
    pub fn draw(&self, on: &mut ffi::RenderTexture2D, name: &str, h: Held) {
        self.several(on, &[(name, Vec3::ZERO, 1.0, h)]);
    }
    /// Several at once, each with a place and a size. The picture is 2 high, and x goes to the right.
    pub fn several(&self, on: &mut ffi::RenderTexture2D, all: &[(&str, Vec3, f32, Held)]) {
        let far = 1.06 / (FOV.to_radians() * 0.5).tan();
        let p = &self.program;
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
        for (name, at, size, h) in all {
            if !self.has(name) {
                continue;
            }
            let models = self.models.borrow();
            let Some(m) = models.get(*name).and_then(Option::as_ref) else { continue };
            p.set("flash", &[h.flash]);
            p.set("dark", &[if h.light > 0.0 { h.light } else { 1.0 }]);
            let (spot, lit, rest) = h.spot.unwrap_or_default();
            p.set("spot", &[(spot[0] - m.mid.x) / m.half, (spot[1] - m.mid.y) / m.half, (spot[2] - m.mid.x) / m.half, (spot[3] - m.mid.y) / m.half]);
            p.set("lit", &[lit]);
            p.set("rest", &rest);
            // The camera looks along z, so right is -x.
            let at = Mat4::from_translation(Vec3::new(-at.x, at.y, at.z))
                * Mat4::from_rotation_z(h.roll)
                * Mat4::from_rotation_x(h.lean)
                * Mat4::from_rotation_y(-h.turn)
                * Mat4::from_scale(Vec3::splat(size * if h.near > 0.0 { h.near } else { 1.0 }));
            unsafe { ffi::DrawMesh(m.mesh.raw, self.material, matrix(at)) };
        }
        unsafe {
            ffi::EndMode3D();
            ffi::EndTextureMode();
            ffi::rlEnableBackfaceCulling();
            ffi::GenTextureMipmaps(&mut on.texture);
            ffi::SetTextureFilter(on.texture, 2);
        }
    }
    /// Where a point of a model ends up in `several`'s measure, when it lies there unturned.
    pub fn place(&self, name: &str, at: [f32; 3]) -> Option<Vec3> {
        self.has(name);
        let models = self.models.borrow();
        let m = models.get(name)?.as_ref()?;
        let p = (Vec3::from_array(at) - m.mid) / m.half;
        Some(Vec3::new(-p.x, p.y, p.z))
    }
}

fn load(b: &[u8]) -> Option<Model> {
    let word = |i: usize| Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?));
    let real = |i: usize| word(i).map(f32::from_bits);
    if b.get(..4)? != b"MASK" {
        return None;
    }
    let (points, tris) = (word(4)? as usize, word(8)? as usize);
    let (mid, half) = (Vec3::new(real(12)?, real(16)?, real(20)?), real(24)?);
    let (at, way, col, tri) = (28, 28 + points * 6, 28 + points * 10, 28 + points * 14);
    if b.len() < tri + tris * 6 || points > 65535 {
        return None;
    }
    let pos: Vec<f32> = b[at..way].chunks(2).map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32000.0).collect();
    let (mut normal, mut kind) = (Vec::with_capacity(points * 3), Vec::with_capacity(points * 2));
    for c in b[way..col].chunks(4) {
        normal.extend(c[..3].iter().map(|v| *v as i8 as f32 / 127.0));
        kind.extend([c[3] as f32 / 255.0, 0.0]);
    }
    let index: Vec<u16> = b[tri..tri + tris * 6].chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    index.iter().all(|i| (*i as usize) < points).then(|| Model { mesh: Mesh::indexed(&pos, &normal, &b[col..tri], &kind, &index), mid, half })
}
