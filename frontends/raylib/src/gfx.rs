//! The only file that talks to raylib's drawing functions without a safety net.
//! Everything else uses the small safe interface below.

use crate::crowd::{Crowd, Drawer};
use crate::gl::Smooth;
use crate::light::{Night, Probe, WIDE};
use crate::patterns::Patterns;
use raylib::ffi;
use sim::Vec3;
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::CString;

pub use glam::Mat4;

pub type Rgb = [u8; 3];

pub fn hex(h: &str) -> Rgb {
    let v = u32::from_str_radix(h.trim_start_matches('#'), 16).unwrap_or(0xff00ff);
    [(v >> 16) as u8, (v >> 8) as u8, v as u8]
}
pub fn shade(c: Rgb, k: f32) -> Rgb {
    c.map(|v| (v as f32 * k).clamp(0.0, 255.0) as u8)
}
pub fn rgba(c: Rgb, a: f32) -> ffi::Color {
    ffi::Color { r: c[0], g: c[1], b: c[2], a: (a.clamp(0.0, 1.0) * 255.0) as u8 }
}
pub fn v3(v: Vec3) -> ffi::Vector3 {
    ffi::Vector3 { x: v.x, y: v.y, z: v.z }
}
pub fn text(s: &str) -> CString {
    CString::new(s.replace('\0', "")).unwrap()
}
/// Writes a picture and frees it. raylib's own way can't open folders like C:\Users\João on Windows.
pub fn save_png(img: ffi::Image, file: &std::path::Path) -> Result<(), String> {
    unsafe {
        let (mut n, mut img) = (0, img);
        // Without alpha: what was drawn over the picture leaves holes in it.
        ffi::ImageFormat(&mut img, 4);
        let bytes = ffi::ExportImageToMemory(img, c".png".as_ptr(), &mut n);
        ffi::UnloadImage(img);
        if bytes.is_null() {
            return Err("the picture couldn't be made".into());
        }
        let done = std::fs::write(file, std::slice::from_raw_parts(bytes, n as usize));
        ffi::MemFree(bytes.cast());
        done.map_err(|e| format!("{}: {e}", file.display()))
    }
}
pub fn matrix(m: Mat4) -> ffi::Matrix {
    let c = m.to_cols_array();
    ffi::Matrix {
        m0: c[0], m1: c[1], m2: c[2], m3: c[3], m4: c[4], m5: c[5], m6: c[6], m7: c[7],
        m8: c[8], m9: c[9], m10: c[10], m11: c[11], m12: c[12], m13: c[13], m14: c[14], m15: c[15],
    }
}

/// How a surface is painted. The numbers are the `kind` in scene.fs.
#[derive(Clone, Copy, PartialEq)]
pub enum Paint {
    Plain = 0,
    Slabs = 1,
    Cobble = 2,
    /// Gives light, so it's never dark.
    Glow = 3,
    /// Exactly the colour it has.
    Flat = 4,
    /// The sky, worked out from the direction you look in.
    Dome = 5,
    Plaster = 6,
    Tiles = 7,
    /// A soft round shadow.
    Shadow = 8,
    Stripes = 9,
    /// From here on the pattern belongs to the thing and moves with it.
    Cloth = 10,
    Wood = 11,
    Metal = 12,
    /// Painted papier-mache.
    Mask = 13,
    Blood = 14,
    /// Land far outside the walls: its own colour, fading into the sky with distance.
    Far = 15,
}

impl Paint {
    /// For surfaces named in data/look.toml.
    pub fn named(s: &str) -> Option<Paint> {
        Some(match s {
            "plain" => Paint::Plain,
            "slabs" => Paint::Slabs,
            "cobble" => Paint::Cobble,
            "plaster" => Paint::Plaster,
            "tiles" => Paint::Tiles,
            "glow" => Paint::Glow,
            "stripes" => Paint::Stripes,
            "cloth" => Paint::Cloth,
            "wood" => Paint::Wood,
            "metal" => Paint::Metal,
            "mask" => Paint::Mask,
            _ => return None,
        })
    }
}

/// Collects triangles with one flat colour each.
#[derive(Default)]
pub struct Shape {
    pos: Vec<f32>,
    normal: Vec<f32>,
    color: Vec<u8>,
    kind: Vec<f32>,
    /// Where each corner finds its light, once that is known.
    spot: Vec<f32>,
    /// First corner and number of corners of every flat side.
    sides: Vec<(usize, usize)>,
}

impl Shape {
    /// Adds all of another one, and tells the corner it begins with.
    pub fn join(&mut self, o: Shape) -> usize {
        let from = self.pos.len() / 3;
        self.pos.extend(o.pos);
        self.normal.extend(o.normal);
        self.color.extend(o.color);
        self.kind.extend(o.kind);
        self.sides.extend(o.sides.iter().map(|(a, n)| (a + from, *n)));
        from
    }
    /// Everything from this corner on becomes its own shape. Where each corner finds its light stays.
    pub fn split(&mut self, from: usize) -> Shape {
        let i = self.sides.partition_point(|s| s.0 < from);
        Shape {
            pos: self.pos.split_off(from * 3),
            normal: self.normal.split_off(from * 3),
            color: self.color.split_off(from * 4),
            kind: self.kind.split_off(from * 2),
            spot: self.spot.split_off((from * 2).min(self.spot.len())),
            sides: self.sides.split_off(i).into_iter().map(|(a, n)| (a - from, n)).collect(),
        }
    }
    pub fn sides(&self) -> &[(usize, usize)] {
        &self.sides
    }
    pub fn triangles(&self) -> usize {
        self.pos.len() / 9
    }
    pub fn corner(&self, k: usize) -> Vec3 {
        Vec3::from_slice(&self.pos[k * 3..])
    }
    pub fn normal_of(&self, k: usize) -> Vec3 {
        Vec3::from_slice(&self.normal[k * 3..])
    }
    pub fn set_spot(&mut self, k: usize, u: f32, v: f32) {
        self.spot.resize(self.pos.len() / 3 * 2, 0.0);
        self.spot[k * 2] = u;
        self.spot[k * 2 + 1] = v;
    }
    fn side(&mut self, first: usize) {
        let n = self.pos.len() / 3;
        if n > first {
            self.sides.push((first, n - first));
        }
    }
    /// `out` is a point inside the thing, so the surface knows which way is outside.
    pub fn tri(&mut self, p: [Vec3; 3], out: Vec3, c: Rgb, paint: Paint) {
        let first = self.pos.len() / 3;
        self.one(p, out, c, paint);
        self.side(first);
    }
    fn one(&mut self, p: [Vec3; 3], out: Vec3, c: Rgb, paint: Paint) {
        let mut n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
        if n.dot((p[0] + p[1] + p[2]) / 3.0 - out) < 0.0 {
            n = -n;
        }
        for q in p {
            self.pos.extend(q.to_array());
            self.normal.extend(n.to_array());
            self.color.extend([c[0], c[1], c[2], 255]);
            self.kind.extend([paint as u8 as f32, 0.0]);
        }
    }
    /// One corner of a finished model. `open` is 1 in the open and 0 deep in a fold.
    pub fn corner_of_model(&mut self, p: Vec3, n: Vec3, c: Rgb, open: f32, paint: Paint) {
        self.pos.extend(p.to_array());
        self.normal.extend(n.to_array());
        self.color.extend([c[0], c[1], c[2], 255]);
        self.kind.extend([paint as u8 as f32, 1.0 - open]);
    }
    /// A flat shape with any number of corners.
    pub fn poly(&mut self, p: &[Vec3], out: Vec3, c: Rgb, paint: Paint) {
        let first = self.pos.len() / 3;
        for i in 1..p.len().saturating_sub(1) {
            self.one([p[0], p[i], p[i + 1]], out, c, paint);
        }
        self.side(first);
    }
    /// `at` is the middle of the bottom.
    pub fn block(&mut self, at: Vec3, size: Vec3, c: Rgb, paint: Paint) {
        let h = size * 0.5;
        let mid = at + Vec3::Y * h.y;
        let k = |x: f32, y: f32, z: f32| mid + Vec3::new(x * h.x, y * h.y, z * h.z);
        for (a, b) in [(Vec3::X, Vec3::Y), (Vec3::Y, Vec3::Z), (Vec3::Z, Vec3::X)] {
            let n = a.cross(b);
            for s in [-1.0, 1.0] {
                let q = [-a - b, a - b, a + b, b - a].map(|v| v + n * s);
                self.poly(&q.map(|v| k(v.x, v.y, v.z)), mid, c, paint);
            }
        }
    }
    /// Rings joined into facets: height above `at`, and two radii.
    pub fn lathe(&mut self, at: Vec3, rings: &[[f32; 3]], sides: usize, cols: &[Rgb], wobble: f32, rng: &mut sim::Rng) {
        let points: Vec<Vec<Vec3>> = rings
            .iter()
            .map(|r| {
                (0..sides)
                    .map(|i| {
                        let a = i as f32 / sides as f32 * std::f32::consts::TAU + 0.2;
                        let k = 1.0 + (rng.unit() - 0.5) * wobble;
                        at + Vec3::new(a.cos() * r[1] * k, r[0], a.sin() * r[2] * k)
                    })
                    .collect()
            })
            .collect();
        for j in 0..rings.len() - 1 {
            for i in 0..sides {
                let q = (i + 1) % sides;
                let c = cols[(i + j * 3) % cols.len()];
                let out = at + Vec3::Y * (rings[j][0] + rings[j + 1][0]) * 0.5;
                self.tri([points[j][i], points[j + 1][i], points[j + 1][q]], out, c, Paint::Plain);
                self.tri([points[j][i], points[j + 1][q], points[j][q]], out, c, Paint::Plain);
            }
        }
    }
    /// A tube between two points.
    pub fn limb(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, c: Rgb, paint: Paint) {
        self.tube::<5>(a, b, ra, rb, c, paint);
    }
    pub fn tube<const N: usize>(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, c: Rgb, paint: Paint) {
        let d = (b - a).normalize_or(Vec3::Y);
        let u = d.cross(if d.y.abs() > 0.9 { Vec3::X } else { Vec3::Y }).normalize();
        let v = d.cross(u);
        let ring = |p: Vec3, r: f32| -> [Vec3; N] {
            std::array::from_fn(|i| {
                let t = i as f32 / N as f32 * std::f32::consts::TAU;
                p + (u * t.cos() + v * t.sin()) * r
            })
        };
        let (p, q) = (ring(a, ra), ring(b, rb));
        let mid = (a + b) * 0.5;
        for i in 0..N {
            let j = (i + 1) % N;
            self.poly(&[p[i], q[i], q[j], p[j]], mid, c, paint);
        }
        self.poly(&p, mid, c, paint);
        self.poly(&q, mid, c, paint);
    }

    pub fn build(self) -> Mesh {
        let n = self.pos.len() / 3;
        let mut m = Mesh { raw: unsafe { std::mem::zeroed() } };
        if n == 0 {
            return m;
        }
        m.raw.vertexCount = n as i32;
        m.raw.triangleCount = (n / 3) as i32;
        m.raw.vertices = copy(&self.pos);
        m.raw.normals = copy(&self.normal);
        m.raw.colors = copy(&self.color);
        m.raw.texcoords = copy(&self.kind);
        if !self.spot.is_empty() {
            m.raw.texcoords2 = copy(&self.spot);
        }
        unsafe { ffi::UploadMesh(&mut m.raw, false) };
        m
    }
}

/// raylib frees these itself, so they have to come from its own allocator.
fn copy<T: Copy>(v: &[T]) -> *mut T {
    let bytes = std::mem::size_of_val(v);
    unsafe {
        let p = ffi::MemAlloc(bytes as u32) as *mut T;
        std::ptr::copy_nonoverlapping(v.as_ptr(), p, v.len());
        p
    }
}

pub struct Mesh {
    pub raw: ffi::Mesh,
}

impl Mesh {
    /// Corners that several triangles share. `kind` has two numbers for each.
    pub fn indexed(pos: &[f32], normal: &[f32], color: &[u8], kind: &[f32], index: &[u16]) -> Mesh {
        let mut raw: ffi::Mesh = unsafe { std::mem::zeroed() };
        raw.vertexCount = pos.len() as i32 / 3;
        raw.triangleCount = index.len() as i32 / 3;
        (raw.vertices, raw.normals, raw.colors, raw.texcoords, raw.indices) = (copy(pos), copy(normal), copy(color), copy(kind), copy(index));
        unsafe { ffi::UploadMesh(&mut raw, false) };
        Mesh { raw }
    }
    /// Every triangle with corners of its own. `out` has four numbers for each corner and `kind` two.
    pub fn loose(pos: &[f32], normal: &[f32], out: &[f32], kind: &[f32]) -> Mesh {
        let mut raw: ffi::Mesh = unsafe { std::mem::zeroed() };
        raw.vertexCount = pos.len() as i32 / 3;
        raw.triangleCount = raw.vertexCount / 3;
        (raw.vertices, raw.normals, raw.tangents, raw.texcoords) = (copy(pos), copy(normal), copy(out), copy(kind));
        unsafe { ffi::UploadMesh(&mut raw, false) };
        Mesh { raw }
    }
}

impl Drop for Mesh {
    fn drop(&mut self) {
        if self.raw.vertexCount > 0 {
            unsafe { ffi::UnloadMesh(self.raw) }
        }
    }
}

pub struct Program {
    pub raw: ffi::Shader,
    places: RefCell<HashMap<&'static str, i32>>,
}

impl Program {
    pub fn new(vs: Option<&str>, fs: &str) -> Program {
        let (v, f) = (vs.map(text), text(fs));
        let raw = unsafe {
            ffi::LoadShaderFromMemory(v.as_ref().map_or(std::ptr::null(), |v| v.as_ptr()), f.as_ptr())
        };
        Program { raw, places: Default::default() }
    }
    pub fn set(&self, name: &'static str, v: &[f32]) {
        let loc = *self
            .places
            .borrow_mut()
            .entry(name)
            .or_insert_with(|| unsafe { ffi::GetShaderLocation(self.raw, text(name).as_ptr()) });
        unsafe {
            // FLOAT, VEC2, VEC3 and VEC4 are 0 to 3.
            ffi::SetShaderValue(self.raw, loc, v.as_ptr() as *const _, v.len() as i32 - 1);
        }
    }
    pub fn set_matrix(&self, name: &'static str, m: Mat4) {
        let loc = *self.places.borrow_mut().entry(name).or_insert_with(|| unsafe { ffi::GetShaderLocation(self.raw, text(name).as_ptr()) });
        unsafe { ffi::SetShaderValueMatrix(self.raw, loc, matrix(m)) };
    }
    /// A list with four numbers in each place.
    pub fn set_list(&self, name: &'static str, v: &[f32]) {
        let loc = *self.places.borrow_mut().entry(name).or_insert_with(|| unsafe { ffi::GetShaderLocation(self.raw, text(name).as_ptr()) });
        if !v.is_empty() {
            unsafe { ffi::SetShaderValueV(self.raw, loc, v.as_ptr().cast(), 3, v.len() as i32 / 4) };
        }
    }
}

pub struct Camera {
    pub at: Vec3,
    pub to: Vec3,
    pub up: Vec3,
    /// Vertical, in degrees.
    pub fov: f32,
}

#[derive(Clone, Copy)]
pub struct Air {
    pub top: Rgb,
    pub mid: Rgb,
    pub low: Rgb,
    pub far: f32,
    pub grain: f32,
    pub candle: f32,
    pub night: Night,
    pub weather: Clouds,
}

/// What a storm does to the sky and the walls.
#[derive(Clone, Copy, Default)]
pub struct Clouds {
    /// How much of the sky they cover, and how much water runs down the walls. Both from 0 to 1.
    pub cover: f32,
    pub runs: f32,
    /// Lightning far away, and where.
    pub bolt: f32,
    pub from: [f32; 2],
    pub time: f32,
}
impl Clouds {
    fn send(&self, p: &Program) {
        p.set("storm", &[self.cover, self.runs, self.bolt, self.time]);
        p.set("boltFrom", &self.from);
    }
}

/// A house you can leave through, and the light that comes out of it.
#[derive(Clone, Copy)]
pub struct Way {
    /// The doorstep, and which way the street is.
    pub at: Vec3,
    pub out: Vec3,
    /// The light on the left and on the right.
    pub left: Vec3,
    pub right: Vec3,
    /// Half the width of the door, how high its lower half still is, and how high all of it is.
    pub half: f32,
    pub low: f32,
    pub high: f32,
    /// Half the width of the room behind it.
    pub room: f32,
}

/// Everything done to the picture after the world is drawn. See data/picture.toml.
#[derive(Clone, Copy, Default)]
pub struct Finish {
    /// Half the view, top to bottom, as a slope.
    pub slope: f32,
    pub corners: f32,
    pub ink: [f32; 2],
    /// How strong, and how bright something must be to glow.
    pub glow: [f32; 2],
    pub contrast: f32,
    pub saturation: f32,
    pub wash: [f32; 3],
    pub film: [f32; 2],
    pub steps: f32,
    pub levels: f32,
    pub palette: bool,
    pub dither: f32,
    pub screen: f32,
    /// Speed lines.
    pub lines: f32,
    pub edge: [f32; 4],
    pub time: f32,
    /// How wet the ground is, and how much of it lies in puddles.
    pub water: [f32; 2],
    /// How strongly it mirrors, and how broken up.
    pub mirror: [f32; 2],
    pub rain: f32,
    /// Dust and scratches on the picture itself.
    pub dust: f32,
    /// How far it's out of focus, and how much darker it is, because something else is in front.
    pub hush: [f32; 2],
    /// Where the picture was taken from: the place, then ahead, right and up.
    pub from: [Vec3; 4],
    /// What is mirrored where nothing stands.
    pub air: Option<Air>,
    /// The inside of the mask covering the picture, 0 none to 1 open past the screen.
    pub mask: f32,
}

/// How surfaces look now.
#[derive(Clone, Copy, PartialEq)]
pub struct Surface {
    /// Dots across a pattern.
    pub dots: usize,
    pub dirt: f32,
    pub gravel: f32,
}

pub struct Gfx {
    scene: Program,
    loose: Program,
    crowd: Drawer,
    glow: Program,
    water: Program,
    print: Program,
    screen: Program,
    material: ffi::Material,
    patterns: Patterns,
    sheets: Vec<ffi::Texture2D>,
    surface: Surface,
    pub palette: Vec<f32>,
    lit: Option<ffi::Texture2D>,
    /// The world, large.
    target: ffi::RenderTexture2D,
    /// The same with several samples in each dot, where everything is really drawn.
    smooth: Option<Smooth>,
    samples: i32,
    /// What glows, blurred. The second one is only halfway there.
    halo: [ffi::RenderTexture2D; 2],
    /// What the wet ground adds, as large as the small picture.
    pool: ffi::RenderTexture2D,
    /// The finished small picture.
    small: ffi::RenderTexture2D,
    /// The picture is drawn this many times larger and then shrunk, so edges don't crawl.
    fine: i32,
    pub width: i32,
    pub height: i32,
}

/// `dots` has four bytes for each dot.
fn texture(wide: usize, high: usize, dots: &mut [u8]) -> ffi::Texture2D {
    assert_eq!(dots.len(), wide * high * 4);
    // 7 is four channels of eight bits. The dots are copied to the graphics card and stay ours.
    let img = ffi::Image { data: dots.as_mut_ptr().cast(), width: wide as i32, height: high as i32, mipmaps: 1, format: 7 };
    unsafe { ffi::LoadTextureFromImage(img) }
}

/// A picture to draw into that also remembers how far away everything is.
fn deep_target(w: i32, h: i32) -> ffi::RenderTexture2D {
    unsafe {
        let mut t: ffi::RenderTexture2D = std::mem::zeroed();
        t.id = ffi::rlLoadFramebuffer();
        let size = |id, format| ffi::Texture2D { id, width: w, height: h, mipmaps: 1, format };
        t.texture = size(ffi::rlLoadTexture(std::ptr::null(), w, h, 7, 1), 7);
        t.depth = size(crate::gl::depth(w, h).unwrap_or_else(|| ffi::rlLoadTextureDepth(w, h, false)), 19);
        // 0 is the colour, the first 100 is the depth, and the second one means both are textures.
        ffi::rlFramebufferAttach(t.id, t.texture.id, 0, 100, 0);
        ffi::rlFramebufferAttach(t.id, t.depth.id, 100, 100, 0);
        if !ffi::rlFramebufferComplete(t.id) {
            eprintln!("the graphics card can't make the picture the usual way");
        }
        t
    }
}

fn whole(t: &ffi::RenderTexture2D) -> ffi::Rectangle {
    // They are stored upside down.
    ffi::Rectangle { x: 0.0, y: 0.0, width: t.texture.width as f32, height: -t.texture.height as f32 }
}

/// Draws one picture onto all of another, and ends the program that did it.
fn pass(from: &ffi::RenderTexture2D, w: i32, h: i32) {
    unsafe {
        ffi::DrawTexturePro(
            from.texture,
            whole(from),
            ffi::Rectangle { x: 0.0, y: 0.0, width: w as f32, height: h as f32 },
            ffi::Vector2 { x: 0.0, y: 0.0 },
            0.0,
            rgba([255; 3], 1.0),
        );
        ffi::EndShaderMode();
    }
}

impl Gfx {
    /// Needs an open window.
    pub fn new() -> Gfx {
        let (vs, fs) = (include_str!("shaders/scene.vs"), include_str!("shaders/scene.fs"));
        let scene = Program::new(Some(vs), fs);
        let loose = Program::new(Some(vs), fs);
        let crowd = Drawer::new(vs, fs);
        let glow = Program::new(None, include_str!("shaders/glow.fs"));
        let water = Program::new(None, include_str!("shaders/water.fs"));
        let print = Program::new(None, include_str!("shaders/print.fs"));
        let screen = Program::new(None, include_str!("shaders/screen.fs"));
        unsafe {
            let mut material = ffi::LoadMaterialDefault();
            material.shader = scene.raw;
            // raylib finds the first three pictures by itself.
            let slot = ffi::ShaderLocationIndex::SHADER_LOC_MAP_ALBEDO as usize + 3;
            *scene.raw.locs.add(slot) = ffi::GetShaderLocation(scene.raw, c"texture3".as_ptr());
            // Triangles drawn one by one are already in the right place.
            let loc = ffi::GetShaderLocation(loose.raw, c"matModel".as_ptr());
            ffi::SetShaderValueMatrix(loose.raw, loc, matrix(Mat4::IDENTITY));
            let none = || std::mem::zeroed();
            let mut g = Gfx {
                scene,
                loose,
                crowd,
                glow,
                water,
                print,
                screen,
                material,
                patterns: Patterns::new(),
                sheets: vec![],
                surface: Surface { dots: 0, dirt: 0.0, gravel: 0.0 },
                palette: vec![0.5; 96],
                lit: None,
                target: none(),
                smooth: None,
                samples: 0,
                halo: [none(), none()],
                pool: none(),
                small: none(),
                fine: 1,
                width: 0,
                height: 0,
            };
            g.surface(Surface { dots: 256, dirt: 0.0, gravel: 0.0 });
            g
        }
    }

    /// Changes how large the dots on surfaces are, and how dirty everything is.
    pub fn surface(&mut self, s: Surface) {
        let dots = s.dots.clamp(16, crate::patterns::N);
        if dots != self.surface.dots {
            for old in self.sheets.drain(..) {
                unsafe { ffi::UnloadTexture(old) };
            }
            // Slot 1 is the light of the map.
            for (which, slot) in [(0, 0), (1, 2), (2, 3)] {
                let mut t = texture(dots, dots, &mut self.patterns.picture(which, dots));
                unsafe {
                    ffi::GenTextureMipmaps(&mut t);
                    // Sharp from the side too.
                    ffi::SetTextureFilter(t, 2);
                    ffi::SetTextureFilter(t, 3);
                    ffi::SetTextureWrap(t, 0);
                    ffi::SetMaterialTexture(&mut self.material, slot, t);
                }
                self.sheets.push(t);
            }
        }
        self.surface = Surface { dots, ..s };
    }

    /// The light of a map, from light.rs.
    pub fn set_light(&mut self, high: usize, dots: &mut [u8]) {
        let t = texture(WIDE, high, dots);
        unsafe {
            ffi::SetTextureFilter(t, 1);
            ffi::SetTextureWrap(t, 1);
            ffi::SetMaterialTexture(&mut self.material, 1, t);
            if let Some(old) = self.lit.replace(t) {
                ffi::UnloadTexture(old);
            }
        }
    }

    /// Makes the small picture everything is drawn into.
    pub fn resize(&mut self, lines: i32, fine: i32, samples: i32, window: (i32, i32)) {
        let h = if lines <= 0 { window.1 } else { lines.min(window.1.max(120)) }.max(1);
        let w = ((h as f32 * window.0 as f32 / window.1.max(1) as f32).round() as i32).max(1);
        if (w, h, fine, samples) == (self.width, self.height, self.fine, self.samples) {
            return;
        }
        unsafe {
            if self.target.id != 0 {
                for t in [self.target, self.halo[0], self.halo[1], self.pool, self.small] {
                    ffi::UnloadRenderTexture(t);
                }
            }
            self.target = deep_target(w * fine, h * fine);
            self.smooth = Smooth::new(w * fine, h * fine, samples);
            // Reading between four dots gives their average.
            ffi::SetTextureFilter(self.target.texture, 1);
            for t in &mut self.halo {
                *t = ffi::LoadRenderTexture((w / 4).max(1), (h / 4).max(1));
                ffi::SetTextureFilter(t.texture, 1);
                ffi::SetTextureWrap(t.texture, 1);
            }
            self.pool = ffi::LoadRenderTexture(w, h);
            self.small = ffi::LoadRenderTexture(w, h);
            ffi::SetTextureFilter(self.small.texture, 1);
            ffi::SetTextureWrap(self.small.texture, 1);
        }
        (self.width, self.height, self.fine, self.samples) = (w, h, fine, samples);
    }

    pub fn begin(&mut self, eye: Vec3, candle: Vec3, air: &Air) {
        let c = |c: Rgb| c.map(|c| c as f32 / 255.0);
        for p in [&self.scene, &self.loose, &self.crowd.program] {
            p.set("eye", &eye.to_array());
            p.set("skyTop", &c(air.top));
            p.set("skyMid", &c(air.mid));
            p.set("skyLow", &c(air.low));
            p.set("moonFrom", &air.night.moon_from.to_array());
            p.set("moonLight", &air.night.moon.to_array());
            p.set("fogFar", &[air.far]);
            p.set("grain", &[air.grain]);
            p.set("candle", &candle.to_array());
            p.set("candlePower", &[air.candle]);
            p.set("flash", &[0.0]);
            p.set("baked", &[0.0]);
            p.set("tint", &[0.0; 4]);
            p.set("thin", &[0.0]);
            p.set("front", &[0.0]);
            p.set("dots", &[self.surface.dots as f32]);
            p.set("tile", &[4.0]);
            p.set("ways", &[0.0]);
            air.weather.send(p);
        }
        for p in [&self.scene, &self.crowd.program] {
            p.set("dirt", &[self.surface.dirt]);
            p.set("gravel", &[self.surface.gravel]);
        }
        unsafe {
            ffi::BeginTextureMode(self.smooth.as_ref().map_or(self.target, |s| s.over(self.target)));
            ffi::ClearBackground(rgba(air.low, 1.0));
            ffi::rlDisableBackfaceCulling();
        }
    }
    pub fn end(&mut self) {
        unsafe {
            ffi::rlDrawRenderBatchActive();
            if let Some(s) = &self.smooth {
                s.settle(&self.target);
            }
            ffi::EndTextureMode();
            ffi::rlEnableBackfaceCulling();
        }
    }

    pub fn camera(&mut self, c: &Camera, near: f64, far: f64, draw: impl FnOnce(&mut Gfx)) {
        let raw = ffi::Camera3D {
            position: v3(c.at),
            target: v3(c.to),
            up: v3(c.up),
            fovy: c.fov,
            projection: 0,
        };
        unsafe {
            ffi::rlSetClipPlanes(near, far);
            ffi::BeginMode3D(raw);
            draw(self);
            ffi::EndMode3D();
        }
    }

    pub fn draw(&self, mesh: &Mesh, at: Mat4) {
        if mesh.raw.vertexCount > 0 {
            unsafe { ffi::DrawMesh(mesh.raw, self.material, matrix(at)) }
        }
    }
    /// Everybody at once.
    pub fn crowd(&self, c: &Crowd) {
        let pictures = std::array::from_fn(|i| unsafe { (*self.material.maps.add(i)).texture.id });
        self.crowd.draw(c, pictures);
    }
    /// Light from the candle, at this distance from the eye or right at it.
    pub fn candle(&self, at: Vec3, power: f32) {
        for p in [&self.scene, &self.loose, &self.crowd.program] {
            p.set("candle", &at.to_array());
            p.set("candlePower", &[power]);
        }
    }
    /// Leaves out this much of the next things, dot by dot, so you see through them. 0 is solid.
    pub fn thin(&self, k: f32) {
        self.scene.set("thin", &[k]);
    }
    pub fn tint(&self, c: Rgb, k: f32) {
        self.scene.set("tint", &[c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, k]);
    }
    /// How far the next things can be seen.
    pub fn fog(&self, far: f32) {
        for p in [&self.scene, &self.loose, &self.crowd.program] {
            p.set("fogFar", &[far]);
        }
    }
    /// For the map itself, which has its light in a picture.
    pub fn baked(&self, yes: bool) {
        self.scene.set("baked", &[yes as u8 as f32]);
    }
    /// The light on the next things that move.
    pub fn probe(&self, l: &Probe) {
        for p in [&self.scene, &self.loose, &self.crowd.program] {
            p.set("around", &l.around.to_array());
            p.set("lamps", &l.lamps.to_array());
            p.set("moonSeen", &[l.moon]);
        }
    }
    /// The doors that stand open. Four at most.
    pub fn ways(&self, all: &[Way]) {
        let all = &all[..all.len().min(4)];
        let list = |f: fn(&Way) -> (Vec3, f32)| -> Vec<f32> { all.iter().flat_map(|w| f(w).0.extend(f(w).1).to_array()).collect() };
        for p in [&self.scene, &self.loose, &self.crowd.program] {
            p.set("ways", &[all.len() as f32]);
            p.set_list("wayAt", &list(|w| (w.at, w.low)));
            p.set_list("wayOut", &list(|w| (w.out, w.room)));
            p.set_list("wayLeft", &list(|w| (w.left, w.half)));
            p.set_list("wayRight", &list(|w| (w.right, w.high)));
        }
    }
    /// What comes next is always in front of the world, and its patterns are this small.
    pub fn in_front(&self, tile: f32) {
        unsafe { ffi::rlDrawRenderBatchActive() };
        for p in [&self.scene, &self.loose, &self.crowd.program] {
            p.set("front", &[1.0]);
            p.set("tile", &[tile]);
        }
    }
    /// How much of a model one pattern covers, in metres.
    pub fn pattern(&self, tile: f32) {
        self.scene.set("tile", &[tile]);
    }
    /// Draws without writing depth, for the sky.
    pub fn behind(&self, draw: impl FnOnce()) {
        unsafe {
            ffi::rlDrawRenderBatchActive();
            ffi::rlDisableDepthMask();
            draw();
            ffi::rlEnableDepthMask();
        }
    }

    /// Triangles that change every frame.
    pub fn loose(&self, tris: &Loose) {
        if tris.0.is_empty() {
            return;
        }
        unsafe {
            ffi::BeginShaderMode(self.loose.raw);
            ffi::rlBegin(4);
            for t in &tris.0 {
                ffi::rlCheckRenderBatchLimit(3);
                ffi::rlColor4ub(t.color[0], t.color[1], t.color[2], t.alpha);
                ffi::rlTexCoord2f(t.paint as u8 as f32, 0.0);
                for p in t.p {
                    ffi::rlVertex3f(p.x, p.y, p.z);
                }
            }
            ffi::rlEnd();
            ffi::EndShaderMode();
        }
    }

    /// Fire: it shines on top of what is behind it, and where flames overlap it gets hotter.
    pub fn fire(&self, f: &Fire) {
        if f.0.is_empty() {
            return;
        }
        unsafe {
            ffi::rlDrawRenderBatchActive();
            ffi::rlDisableDepthMask();
            // The colours are already multiplied, so alpha only says how much of what is behind it disappears.
            ffi::BeginBlendMode(5);
            ffi::BeginShaderMode(self.loose.raw);
            ffi::rlBegin(4);
            for t in &f.0 {
                ffi::rlCheckRenderBatchLimit(3);
                ffi::rlTexCoord2f(Paint::Flat as u8 as f32, 0.0);
                for (p, c) in t {
                    ffi::rlColor4ub(c[0], c[1], c[2], c[3]);
                    ffi::rlVertex3f(p.x, p.y, p.z);
                }
            }
            ffi::rlEnd();
            ffi::EndShaderMode();
            ffi::EndBlendMode();
            ffi::rlDrawRenderBatchActive();
            ffi::rlEnableDepthMask();
        }
    }

    /// Makes the small picture out of the large one. Call it before drawing on the window.
    pub fn finish(&self, f: &Finish) {
        let (w, h) = (self.width, self.height);
        let (hw, hh) = (self.halo[0].texture.width, self.halo[0].texture.height);
        unsafe {
            if f.glow[0] > 0.0 {
                for (from, to, way, least) in [
                    (&self.target, self.halo[1], [1.0 / hw as f32, 0.0], f.glow[1]),
                    (&self.halo[1], self.halo[0], [0.0, 1.0 / hh as f32], -1.0),
                ] {
                    self.glow.set("way", &way);
                    self.glow.set("from", &[least]);
                    ffi::BeginTextureMode(to);
                    ffi::BeginShaderMode(self.glow.raw);
                    pass(from, hw, hh);
                    ffi::EndTextureMode();
                }
            }
            let air = f.air.filter(|_| f.water[0] + f.water[1] > 0.0);
            if let Some(air) = &air {
                let p = &self.water;
                let c = |c: Rgb| c.map(|c| c as f32 / 255.0);
                p.set("size", &[w as f32, h as f32]);
                p.set("slope", &[f.slope]);
                for (name, v) in ["eye", "ahead", "right", "up"].into_iter().zip(f.from) {
                    p.set(name, &v.to_array());
                }
                p.set("water", &f.water);
                p.set("mirror", &f.mirror);
                p.set("rain", &[f.rain]);
                p.set("skyTop", &c(air.top));
                p.set("skyMid", &c(air.mid));
                p.set("skyLow", &c(air.low));
                air.weather.send(p);
                p.set("moonFrom", &air.night.moon_from.to_array());
                p.set("fogFar", &[air.far]);
                p.set("time", &[f.time]);
                ffi::BeginTextureMode(self.pool);
                ffi::BeginShaderMode(p.raw);
                ffi::SetShaderValueTexture(p.raw, ffi::GetShaderLocation(p.raw, c"depth".as_ptr()), self.target.depth);
                // What it says about the ground is in alpha, so nothing may be blended.
                ffi::rlDisableColorBlend();
                pass(&self.target, w, h);
                ffi::rlDrawRenderBatchActive();
                ffi::rlEnableColorBlend();
                ffi::EndTextureMode();
            }
            let p = &self.print;
            p.set("wet", &[air.is_some() as u8 as f32]);
            p.set("dust", &[f.dust]);
            p.set("size", &[w as f32, h as f32]);
            p.set("slope", &[f.slope]);
            p.set("corners", &[f.corners]);
            p.set("ink", &f.ink);
            p.set("glow", &[f.glow[0]]);
            p.set("contrast", &[f.contrast]);
            p.set("saturation", &[f.saturation]);
            p.set("wash", &f.wash);
            p.set("film", &f.film);
            p.set("steps", &[f.steps]);
            p.set("levels", &[f.levels]);
            p.set("colours", &[f.palette as u8 as f32]);
            p.set("dither", &[f.dither]);
            p.set("lines", &[f.lines]);
            p.set("edge", &f.edge);
            p.set("time", &[f.time]);
            p.set("hush", &[f.hush[0], 1.0 - f.hush[1]]);
            if f.hush[0] > 0.0 {
                let mut t = self.target.texture;
                ffi::GenTextureMipmaps(&mut t);
                ffi::SetTextureFilter(t, 2);
            }
            let loc = ffi::GetShaderLocation(p.raw, c"palette".as_ptr());
            ffi::SetShaderValueV(p.raw, loc, self.palette.as_ptr().cast(), 2, 32);
            ffi::BeginTextureMode(self.small);
            ffi::BeginShaderMode(p.raw);
            for (name, t) in [(c"depth", self.target.depth), (c"halo", self.halo[0].texture), (c"pool", self.pool.texture)] {
                ffi::SetShaderValueTexture(p.raw, ffi::GetShaderLocation(p.raw, name.as_ptr()), t);
            }
            pass(&self.target, w, h);
            ffi::EndTextureMode();
            if f.hush[0] > 0.0 {
                ffi::SetTextureFilter(self.target.texture, 1);
            }
        }
    }

    /// Puts the small picture on the window.
    pub fn show(&self, window: (i32, i32), f: &Finish) {
        let p = &self.screen;
        p.set("size", &[self.width as f32, self.height as f32]);
        p.set("scale", &[window.0 as f32 / self.width as f32, window.1 as f32 / self.height as f32]);
        p.set("screen", &[f.screen]);
        p.set("time", &[f.time]);
        unsafe { ffi::BeginShaderMode(p.raw) };
        pass(&self.small, window.0, window.1);
        if f.mask > 0.0 {
            crate::view::cover(f.mask, window.0 as f32, window.1 as f32);
        }
    }
}

struct LooseTri {
    p: [Vec3; 3],
    color: Rgb,
    alpha: u8,
    paint: Paint,
}

#[derive(Default)]
pub struct Loose(Vec<LooseTri>);

impl Loose {
    pub fn tri(&mut self, p: [Vec3; 3], color: Rgb, paint: Paint) {
        self.0.push(LooseTri { p, color, alpha: 255, paint });
    }
    /// A thin line that you see through, always turned to `eye`.
    pub fn thread(&mut self, a: Vec3, b: Vec3, wide: f32, eye: Vec3, color: Rgb, alpha: f32) {
        let side = (b - a).cross(a - eye).normalize_or_zero() * wide * 0.5;
        for p in [[a - side, a + side, b + side], [a - side, b + side, b - side]] {
            self.0.push(LooseTri { p, color, alpha: (alpha.clamp(0.0, 1.0) * 255.0) as u8, paint: Paint::Flat });
        }
    }
    pub fn quad(&mut self, p: [Vec3; 4], color: Rgb, paint: Paint) {
        self.tri([p[0], p[1], p[2]], color, paint);
        self.tri([p[0], p[2], p[3]], color, paint);
    }
    /// A three-sided stick, cheap enough for ropes.
    pub fn stick(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, c: Rgb, paint: Paint) {
        let d = (b - a).normalize_or(Vec3::Y);
        let u = d.cross(if d.y.abs() > 0.9 { Vec3::X } else { Vec3::Y }).normalize();
        let v = d.cross(u);
        let k = |i: usize| {
            let t = i as f32 * std::f32::consts::TAU / 3.0;
            u * t.cos() + v * t.sin()
        };
        for i in 0..3 {
            let (m, n) = (k(i), k(i + 1));
            self.quad([a + m * ra, b + m * rb, b + n * rb, a + n * ra], shade(c, [1.0, 0.8, 0.65][i]), paint);
        }
    }
    /// Something wet in the air: a drop drawn out along the way it flies, or a lump once it's slow.
    pub fn drop(&mut self, at: Vec3, vel: Vec3, r: f32, spin: f32, c: Rgb) {
        let still = Vec3::new(spin.sin(), 0.7, spin.cos()).normalize();
        let speed = vel.length();
        let d = if speed > 0.5 { vel / speed } else { still };
        let u = d.cross(if d.y.abs() > 0.9 { Vec3::X } else { Vec3::Y }).normalize();
        let v = d.cross(u);
        let (nose, tail) = (at + d * r, at - d * r * (1.2 + (speed * 0.35).min(3.6)));
        let k = |i: usize| {
            let t = i as f32 * std::f32::consts::TAU / 4.0 + spin;
            at + (u * t.cos() + v * t.sin()) * r * if i % 2 == 0 { 0.6 } else { 0.38 }
        };
        for i in 0..4 {
            let l = shade(c, [1.0, 0.8, 0.6, 0.85][i]);
            self.tri([nose, k(i), k(i + 1)], l, Paint::Plain);
            self.tri([tail, k(i), k(i + 1)], l, Paint::Plain);
        }
    }
    /// A round one, squashed a little by how it turns.
    pub fn orb(&mut self, at: Vec3, r: f32, spin: f32, c: Rgb, paint: Paint) {
        let (n, m) = (10, 6);
        let q = |i: usize, j: usize| {
            let (a, b) = (i as f32 / n as f32 * std::f32::consts::TAU + spin, (j as f32 / m as f32 - 0.5) * std::f32::consts::PI);
            at + Vec3::new(a.cos() * b.cos(), b.sin() * (1.0 + 0.10 * (spin * 1.7).sin()), a.sin() * b.cos()) * r
        };
        for j in 0..m {
            let l = 0.62 + 0.5 * (j as f32 + 0.5) / m as f32;
            for i in 0..n {
                self.quad([q(i, j), q(i + 1, j), q(i + 1, j + 1), q(i, j + 1)], shade(c, l), paint);
            }
        }
    }
    pub fn cube(&mut self, at: Vec3, r: f32, spin: f32, c: Rgb, paint: Paint) {
        let (s, k) = spin.sin_cos();
        let x = Vec3::new(k, s * 0.6, -s).normalize() * r;
        let y = Vec3::new(-s * 0.6, 1.0, 0.0).normalize() * r;
        let z = x.cross(y).normalize() * r;
        for (a, b, n, l) in [(x, y, z, 0.8), (y, z, x, 0.65), (z, x, y, 1.0)] {
            for q in [n, -n] {
                self.quad([at + q - a - b, at + q + a - b, at + q + a + b, at + q - a + b], shade(c, l), paint);
            }
        }
    }
}

/// Flames, each a leaf that is always turned to the eye: hot at the bottom and in the middle, red at the tip.
#[derive(Default)]
pub struct Fire(Vec<[(Vec3, [u8; 4]); 3]>);

/// The colour of fire from 1, the hottest, to 0, where it ends.
fn hot(h: f32) -> Vec3 {
    const RAMP: [Vec3; 5] = [Vec3::new(90.0, 8.0, 4.0), Vec3::new(214.0, 38.0, 8.0), Vec3::new(255.0, 96.0, 14.0), Vec3::new(255.0, 168.0, 44.0), Vec3::new(255.0, 224.0, 132.0)];
    let x = h.clamp(0.0, 0.9999) * 4.0;
    RAMP[x as usize].lerp(RAMP[x as usize + 1], x.fract())
}

impl Fire {
    /// `flow` goes from the foot to the tip. `bend` is how far it waves to the side, `heat` how hot its foot is and
    /// `much` how strong all of it is.
    #[allow(clippy::too_many_arguments)]
    pub fn leaf(&mut self, foot: Vec3, flow: Vec3, eye: Vec3, wide: f32, bend: (f32, f32), heat: f32, much: f32) {
        const STEPS: usize = 5;
        const WIDE: [f32; STEPS + 1] = [0.45, 0.95, 1.0, 0.72, 0.36, 0.0];
        if much < 0.02 {
            return;
        }
        let side = flow.cross(foot - eye).normalize_or_zero();
        let row = |i: usize| {
            let t = i as f32 / STEPS as f32;
            let mid = foot + flow * t + side * bend.0 * t * (bend.1 + t * 3.4).sin();
            let w = side * wide * 0.5 * WIDE[i];
            // Cooler at the edge, and it ends softly at both ends.
            let ends = (t * 5.0 + 0.35).min(1.0) * (1.0 - t * t * 0.55);
            let color = |h: f32, k: f32| {
                let k = k * ends * much.min(1.0);
                let c = hot(h) * k;
                [c.x as u8, c.y as u8, c.z as u8, (k * 0.42 * 255.0) as u8]
            };
            let h = heat * (1.0 - t * 0.85);
            [(mid - w, color(h * 0.46, 0.85)), (mid, color(h, 1.0)), (mid + w, color(h * 0.46, 0.85))]
        };
        let mut a = row(0);
        for i in 1..=STEPS {
            let b = row(i);
            for k in 0..2 {
                self.0.push([a[k], a[k + 1], b[k + 1]]);
                if i < STEPS {
                    self.0.push([a[k], b[k + 1], b[k]]);
                }
            }
            a = b;
        }
    }
}

// ---------- flat drawing, in window pixels ----------

pub fn rect(x: f32, y: f32, w: f32, h: f32, c: Rgb, a: f32) {
    unsafe { ffi::DrawRectangleRec(ffi::Rectangle { x, y, width: w, height: h }, rgba(c, a)) }
}
/// Darker or lighter from left to right, in one piece.
pub fn fade(x: f32, y: f32, w: f32, h: f32, c: Rgb, from: f32, to: f32) {
    let (a, b) = (rgba(c, from), rgba(c, to));
    unsafe { ffi::DrawRectangleGradientEx(ffi::Rectangle { x, y, width: w, height: h }, a, a, b, b) }
}
pub fn ring(x: f32, y: f32, r: f32, thick: f32, c: Rgb, a: f32) {
    unsafe { ffi::DrawRing(ffi::Vector2 { x, y }, r - thick, r, 0.0, 360.0, 24, rgba(c, a)) }
}
pub fn disc(x: f32, y: f32, r: f32, c: Rgb, a: f32) {
    unsafe { ffi::DrawCircleSector(ffi::Vector2 { x, y }, r, 0.0, 360.0, 32, rgba(c, a)) }
}
/// Light around a point that fades out.
pub fn glow(x: f32, y: f32, r: f32, c: Rgb, a: f32) {
    unsafe { ffi::DrawCircleGradient(ffi::Vector2 { x, y }, r, rgba(c, a), rgba(c, 0.0)) }
}
/// A piece of a ring. Degrees, clockwise from the right.
pub fn arc(x: f32, y: f32, r: f32, thick: f32, from: f32, to: f32, c: Rgb, a: f32) {
    unsafe { ffi::DrawRing(ffi::Vector2 { x, y }, r - thick * 0.5, r + thick * 0.5, from, to, 16, rgba(c, a)) }
}
pub fn stroke(x0: f32, y0: f32, x1: f32, y1: f32, thick: f32, c: Rgb, a: f32) {
    unsafe { ffi::DrawLineEx(ffi::Vector2 { x: x0, y: y0 }, ffi::Vector2 { x: x1, y: y1 }, thick, rgba(c, a)) }
}
/// Three corners in any order.
pub fn triangle(p: [(f32, f32); 3], c: Rgb, a: f32) {
    let v = p.map(|p| ffi::Vector2 { x: p.0, y: p.1 });
    // raylib only draws them one way round.
    unsafe {
        ffi::DrawTriangle(v[0], v[1], v[2], rgba(c, a));
        ffi::DrawTriangle(v[0], v[2], v[1], rgba(c, a));
    }
}
