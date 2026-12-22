//! The only file that talks to raylib's drawing functions without a safety net.
//! Everything else uses the small safe interface below.

use raylib::ffi;
use sim::Vec3;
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
        let mut n = 0;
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
fn matrix(m: Mat4) -> ffi::Matrix {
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
    Grid = 1,
    Cobble = 2,
    Glow = 3,
    Sky = 4,
}

/// Collects triangles with one flat colour each.
#[derive(Default)]
pub struct Shape {
    pos: Vec<f32>,
    normal: Vec<f32>,
    color: Vec<u8>,
    kind: Vec<f32>,
}

impl Shape {
    /// `out` is a point inside the thing, so the surface knows which way is outside.
    pub fn tri(&mut self, p: [Vec3; 3], out: Vec3, c: Rgb, paint: Paint) {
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
    /// A flat shape with any number of corners.
    pub fn poly(&mut self, p: &[Vec3], out: Vec3, c: Rgb, paint: Paint) {
        for i in 1..p.len().saturating_sub(1) {
            self.tri([p[0], p[i], p[i + 1]], out, c, paint);
        }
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
        let d = (b - a).normalize_or(Vec3::Y);
        let u = d.cross(if d.y.abs() > 0.9 { Vec3::X } else { Vec3::Y }).normalize();
        let v = d.cross(u);
        let ring = |p: Vec3, r: f32| -> [Vec3; 5] {
            std::array::from_fn(|i| {
                let t = i as f32 / 5.0 * std::f32::consts::TAU;
                p + (u * t.cos() + v * t.sin()) * r
            })
        };
        let (p, q) = (ring(a, ra), ring(b, rb));
        let mid = (a + b) * 0.5;
        for i in 0..5 {
            let j = (i + 1) % 5;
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
    raw: ffi::Mesh,
}

impl Drop for Mesh {
    fn drop(&mut self) {
        if self.raw.vertexCount > 0 {
            unsafe { ffi::UnloadMesh(self.raw) }
        }
    }
}

struct Program {
    raw: ffi::Shader,
}

impl Program {
    fn new(vs: Option<&str>, fs: &str) -> Program {
        let (v, f) = (vs.map(text), text(fs));
        let raw = unsafe {
            ffi::LoadShaderFromMemory(v.as_ref().map_or(std::ptr::null(), |v| v.as_ptr()), f.as_ptr())
        };
        Program { raw }
    }
    fn set(&self, name: &str, v: &[f32]) {
        let n = text(name);
        unsafe {
            let loc = ffi::GetShaderLocation(self.raw, n.as_ptr());
            // FLOAT, VEC2, VEC3 and VEC4 are 0 to 3.
            ffi::SetShaderValue(self.raw, loc, v.as_ptr() as *const _, v.len() as i32 - 1);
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
    pub fog: Rgb,
    pub far: f32,
    pub grain: f32,
    pub candle: f32,
}

/// What is painted over the picture at the end.
#[derive(Clone, Copy, Default)]
pub struct Finish {
    pub step: f32,
    pub lines: f32,
    pub edge: [f32; 4],
    pub time: f32,
}

pub struct Gfx {
    scene: Program,
    loose: Program,
    screen: Program,
    material: ffi::Material,
    target: ffi::RenderTexture2D,
    pub width: i32,
    pub height: i32,
}

impl Gfx {
    /// Needs an open window.
    pub fn new() -> Gfx {
        let (vs, fs) = (include_str!("shaders/scene.vs"), include_str!("shaders/scene.fs"));
        let scene = Program::new(Some(vs), fs);
        let loose = Program::new(Some(vs), fs);
        let screen = Program::new(None, include_str!("shaders/screen.fs"));
        unsafe {
            let mut material = ffi::LoadMaterialDefault();
            material.shader = scene.raw;
            // Triangles drawn one by one are already in the right place.
            let loc = ffi::GetShaderLocation(loose.raw, c"matModel".as_ptr());
            ffi::SetShaderValueMatrix(loose.raw, loc, matrix(Mat4::IDENTITY));
            Gfx { scene, loose, screen, material, target: std::mem::zeroed(), width: 0, height: 0 }
        }
    }

    /// Makes the small picture everything is drawn into.
    pub fn resize(&mut self, lines: i32, window: (i32, i32)) {
        let h = if lines <= 0 { window.1 } else { lines.min(window.1.max(120)) }.max(1);
        let w = ((h as f32 * window.0 as f32 / window.1.max(1) as f32).round() as i32).max(1);
        if (w, h) == (self.width, self.height) {
            return;
        }
        unsafe {
            if self.target.id != 0 {
                ffi::UnloadRenderTexture(self.target);
            }
            self.target = ffi::LoadRenderTexture(w, h);
            ffi::SetTextureFilter(self.target.texture, 0);
        }
        (self.width, self.height) = (w, h);
    }

    /// `wobble` is in lines of a 180 line picture, so it looks the same at any size.
    pub fn begin(&mut self, eye: Vec3, air: &Air, wobble: f32) {
        let px = wobble * self.height as f32 / 180.0;
        let grid = if px > 0.0 { [self.width as f32 / 2.0 / px, self.height as f32 / 2.0 / px] } else { [0.0; 2] };
        for p in [&self.scene, &self.loose] {
            p.set("grid", &grid);
            p.set("eye", &eye.to_array());
            p.set("fogColor", &air.fog.map(|c| c as f32 / 255.0));
            p.set("fogFar", &[air.far]);
            p.set("grain", &[air.grain]);
            p.set("candle", &eye.to_array());
            p.set("candlePower", &[air.candle]);
            p.set("flash", &[0.0]);
            p.set("onBody", &[0.0]);
            p.set("tint", &[0.0; 4]);
        }
        unsafe {
            ffi::BeginTextureMode(self.target);
            ffi::ClearBackground(rgba(air.fog, 1.0));
            ffi::rlDisableBackfaceCulling();
        }
    }
    pub fn end(&mut self) {
        unsafe {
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
    /// Light from the candle, at this distance from the eye or right at it.
    pub fn candle(&self, at: Vec3, power: f32) {
        for p in [&self.scene, &self.loose] {
            p.set("candle", &at.to_array());
            p.set("candlePower", &[power]);
        }
    }
    /// 0 to 1, how white the next things are.
    pub fn flash(&self, k: f32) {
        self.scene.set("flash", &[k]);
    }
    pub fn tint(&self, c: Rgb, k: f32) {
        self.scene.set("tint", &[c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, k]);
    }
    /// The texture sticks to the thing and not to the world.
    pub fn on_body(&self, yes: bool) {
        self.scene.set("onBody", &[yes as u8 as f32]);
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

    /// Puts the small picture on the screen, with few colours.
    pub fn show(&self, window: (i32, i32), f: &Finish) {
        self.screen.set("size", &[self.width as f32, self.height as f32]);
        self.screen.set("step_", &[f.step]);
        self.screen.set("lines", &[f.lines]);
        self.screen.set("edge", &f.edge);
        self.screen.set("time", &[f.time]);
        unsafe {
            ffi::BeginShaderMode(self.screen.raw);
            ffi::DrawTexturePro(
                self.target.texture,
                ffi::Rectangle { x: 0.0, y: 0.0, width: self.width as f32, height: -self.height as f32 },
                ffi::Rectangle { x: 0.0, y: 0.0, width: window.0 as f32, height: window.1 as f32 },
                ffi::Vector2 { x: 0.0, y: 0.0 },
                0.0,
                rgba([255; 3], 1.0),
            );
            ffi::EndShaderMode();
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
    pub fn cube(&mut self, at: Vec3, r: f32, spin: f32, c: Rgb) {
        let (s, k) = spin.sin_cos();
        let x = Vec3::new(k, s * 0.6, -s).normalize() * r;
        let y = Vec3::new(-s * 0.6, 1.0, 0.0).normalize() * r;
        let z = x.cross(y).normalize() * r;
        for (a, b, n, l) in [(x, y, z, 0.8), (y, z, x, 0.65), (z, x, y, 1.0)] {
            for q in [n, -n] {
                self.quad([at + q - a - b, at + q + a - b, at + q + a + b, at + q - a + b], shade(c, l), Paint::Plain);
            }
        }
    }
}

// ---------- flat drawing, in window pixels ----------

pub fn rect(x: f32, y: f32, w: f32, h: f32, c: Rgb, a: f32) {
    unsafe { ffi::DrawRectangleRec(ffi::Rectangle { x, y, width: w, height: h }, rgba(c, a)) }
}
/// The built-in pixel font. Sizes are multiples of 10 so it stays sharp.
pub fn write(s: &str, x: f32, y: f32, size: i32, c: Rgb, a: f32) {
    unsafe { ffi::DrawText(text(s).as_ptr(), x.round() as i32, y.round() as i32, size, rgba(c, a)) }
}
pub fn text_width(s: &str, size: i32) -> f32 {
    unsafe { ffi::MeasureText(text(s).as_ptr(), size) as f32 }
}
pub fn ring(x: f32, y: f32, r: f32, thick: f32, c: Rgb, a: f32) {
    unsafe { ffi::DrawRing(ffi::Vector2 { x, y }, r - thick, r, 0.0, 360.0, 24, rgba(c, a)) }
}
pub fn stroke(x0: f32, y0: f32, x1: f32, y1: f32, thick: f32, c: Rgb, a: f32) {
    unsafe { ffi::DrawLineEx(ffi::Vector2 { x: x0, y: y0 }, ffi::Vector2 { x: x1, y: y1 }, thick, rgba(c, a)) }
}
