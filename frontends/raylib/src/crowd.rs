//! Many people at once. Everybody who looks the same is one order to the graphics card, however many they are, and
//! people far away are made of fewer triangles.

use crate::gfx::{Mat4, Mesh, Paint, Program, Rgb, matrix};
use crate::light::Probe;
use raylib::ffi;
use sim::Vec3;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

/// How coarse the copies are, in metres, and from how far away each is used on a picture 540 high.
pub const COPIES: [(f32, f32); 5] = [(0.0, 0.0), (0.022, 6.0), (0.045, 12.0), (0.085, 24.0), (0.16, 44.0)];

/// One mesh in several copies, each coarser than the last.
pub struct Many {
    copies: Vec<Mesh>,
}
pub struct Corner {
    pub at: Vec3,
    pub n: Vec3,
    pub color: Rgb,
    /// 1 deep in a fold.
    pub worn: f32,
    pub paint: Paint,
}

impl Many {
    /// Three corners for each triangle.
    pub fn new(all: &[Corner]) -> Many {
        Many { copies: COPIES.iter().map(|c| coarse(all, c.0)).collect() }
    }
    /// It has no need for copies.
    pub fn simple(mesh: Mesh) -> Many {
        Many { copies: vec![mesh] }
    }
    pub fn first(&self) -> &Mesh {
        &self.copies[0]
    }
    pub fn copy(far: f32) -> usize {
        COPIES.iter().rposition(|c| far >= c.1).unwrap_or(0)
    }
}

/// Pulls all corners in a small box together to one, and forgets the triangles that vanish by that.
fn coarse(all: &[Corner], size: f32) -> Mesh {
    let cell = |p: Vec3| if size > 0.0 { (p / size).floor().as_ivec3().to_array() } else { (p / 0.0008).round().as_ivec3().to_array() };
    let mut mid: HashMap<[i32; 3], (Vec3, f32)> = HashMap::new();
    for c in all {
        let m = mid.entry(cell(c.at)).or_default();
        *m = (m.0 + c.at, m.1 + 1.0);
    }
    // Sharp edges and borders between two colours stay.
    let side = |n: Vec3| if size > 0.0 { (n * 1.2).round().as_ivec3().to_array() } else { n.to_array().map(|v| v.to_bits() as i32) };
    let mut names: HashMap<([i32; 3], [i32; 3], Rgb, u8, u32), u16> = HashMap::new();
    let mut corners: Vec<(Vec3, Vec3, Rgb, f32, f32, Paint)> = vec![];
    let (mut index, mut seen) = (vec![], HashSet::new());
    for t in all.chunks_exact(3) {
        let cells = [0, 1, 2].map(|i| cell(t[i].at));
        if cells[0] == cells[1] || cells[1] == cells[2] || cells[0] == cells[2] {
            continue;
        }
        let mut same = cells;
        same.sort();
        if size > 0.0 && !seen.insert(same) {
            continue;
        }
        for (c, at) in t.iter().zip(cells) {
            let worn = if size > 0.0 { 0 } else { c.worn.to_bits() };
            let i = *names.entry((at, side(c.n), c.color, c.paint as u8, worn)).or_insert_with(|| {
                let m = mid[&at];
                corners.push((m.0 / m.1, Vec3::ZERO, c.color, 0.0, 0.0, c.paint));
                corners.len() as u16 - 1
            });
            let q = &mut corners[i as usize];
            (q.1, q.3, q.4) = (q.1 + c.n, q.3 + c.worn, q.4 + 1.0);
            index.push(i);
        }
    }
    let list = |f: &dyn Fn(&(Vec3, Vec3, Rgb, f32, f32, Paint)) -> Vec<f32>| -> Vec<f32> { corners.iter().flat_map(f).collect() };
    let color: Vec<u8> = corners.iter().flat_map(|c| [c.2[0], c.2[1], c.2[2], 255]).collect();
    Mesh::indexed(
        &list(&|c| c.0.to_array().to_vec()),
        &list(&|c| c.1.normalize_or(Vec3::Y).to_array().to_vec()),
        &color,
        &list(&|c| vec![c.5 as u8 as f32, c.3 / c.4]),
        &index,
    )
}

/// How one of them looks right now.
#[derive(Clone, Copy, Default)]
pub struct Look {
    pub light: Probe,
    /// How white, from 0 to 1, and the colour over it with its strength.
    pub flash: f32,
    pub tint: [f32; 4],
}
/// What the graphics card gets for each: three rows of its place, and its light.
const SIZE: usize = 24;

/// Everybody of one picture.
#[derive(Default)]
pub struct Crowd<'a>(Vec<(&'a Mesh, Vec<f32>)>);

impl<'a> Crowd<'a> {
    pub fn add(&mut self, what: &'a Many, copy: usize, at: Mat4, l: &Look) {
        let mesh = &what.copies[copy.min(what.copies.len() - 1)];
        let i = self.0.iter().position(|b| std::ptr::eq(b.0, mesh)).unwrap_or_else(|| {
            self.0.push((mesh, vec![]));
            self.0.len() - 1
        });
        let m = at.transpose();
        let to = &mut self.0[i].1;
        for row in [m.x_axis, m.y_axis, m.z_axis] {
            to.extend(row.to_array());
        }
        to.extend(l.light.around.extend(l.light.moon).to_array());
        to.extend(l.light.lamps.extend(l.flash).to_array());
        to.extend(l.tint);
    }
}

/// Draws them.
pub struct Drawer {
    pub program: Program,
    /// The numbers of the last few pictures, in turns, so nobody has to wait for the card to finish reading.
    buffers: RefCell<[(u32, usize); 12]>,
    turn: Cell<usize>,
    places: [i32; 6],
    mvp: i32,
}
impl Drawer {
    pub fn new(vs: &str, fs: &str) -> Drawer {
        let with = |t: &str| t.replacen("#version 330\n", "#version 330\n#define CROWD\n", 1);
        let program = Program::new(Some(&with(vs)), &with(fs));
        let place = |n: &std::ffi::CStr| unsafe { ffi::GetShaderLocationAttrib(program.raw, n.as_ptr()) };
        let places = [place(c"rowX"), place(c"rowY"), place(c"rowZ"), place(c"oneAround"), place(c"oneLamps"), place(c"oneTint")];
        let mvp = unsafe { ffi::GetShaderLocation(program.raw, c"mvp".as_ptr()) };
        for (i, n) in [c"texture0", c"texture1", c"texture2", c"texture3"].iter().enumerate() {
            unsafe {
                let loc = ffi::GetShaderLocation(program.raw, n.as_ptr());
                ffi::SetShaderValue(program.raw, loc, (&(i as i32) as *const i32).cast(), 4);
            }
        }
        Drawer { program, buffers: Default::default(), turn: Cell::new(0), places, mvp }
    }
    /// Call it inside a camera. `pictures` are the four that every surface uses.
    pub fn draw(&self, crowd: &Crowd, pictures: [u32; 4]) {
        let count: usize = crowd.0.iter().map(|b| b.1.len()).sum();
        if count == 0 {
            return;
        }
        let bytes = count * 4;
        let turn = (self.turn.get() + 1) % 12;
        self.turn.set(turn);
        let slot = &mut self.buffers.borrow_mut()[turn];
        unsafe {
            ffi::rlDrawRenderBatchActive();
            if slot.1 < bytes {
                if slot.0 != 0 {
                    ffi::rlUnloadVertexBuffer(slot.0);
                }
                let room = bytes.next_power_of_two().max(1 << 16);
                *slot = (ffi::rlLoadVertexBuffer(std::ptr::null(), room as i32, true), room);
            }
            let all: Vec<f32> = crowd.0.iter().flat_map(|b| b.1.iter().copied()).collect();
            ffi::rlUpdateVertexBuffer(slot.0, all.as_ptr().cast(), bytes as i32, 0);
            ffi::rlEnableShader(self.program.raw.id);
            let view = glam(ffi::rlGetMatrixModelview());
            let lens = glam(ffi::rlGetMatrixProjection());
            ffi::rlSetUniformMatrix(self.mvp, matrix(lens * view));
            for (i, id) in pictures.iter().enumerate() {
                ffi::rlActiveTextureSlot(i as i32);
                ffi::rlEnableTexture(*id);
            }
            let mut from = 0;
            for (mesh, them) in &crowd.0 {
                if mesh.raw.vertexCount > 0 && ffi::rlEnableVertexArray(mesh.raw.vaoId) {
                    ffi::rlEnableVertexBuffer(slot.0);
                    for (k, loc) in self.places.iter().enumerate().filter(|p| *p.1 >= 0) {
                        ffi::rlEnableVertexAttribute(*loc as u32);
                        ffi::rlSetVertexAttribute(*loc as u32, 4, 0x1406, false, SIZE as i32 * 4, ((from + k * 4) * 4) as i32);
                        ffi::rlSetVertexAttributeDivisor(*loc as u32, 1);
                    }
                    let n = (them.len() / SIZE) as i32;
                    if mesh.raw.indices.is_null() {
                        ffi::rlDrawVertexArrayInstanced(0, mesh.raw.vertexCount, n);
                    } else {
                        ffi::rlDrawVertexArrayElementsInstanced(0, mesh.raw.triangleCount * 3, std::ptr::null(), n);
                    }
                }
                from += them.len();
            }
            ffi::rlDisableVertexArray();
            ffi::rlDisableVertexBuffer();
            for i in 0..4 {
                ffi::rlActiveTextureSlot(i);
                ffi::rlDisableTexture();
            }
            ffi::rlActiveTextureSlot(0);
            ffi::rlDisableShader();
        }
    }
}

fn glam(m: ffi::Matrix) -> Mat4 {
    Mat4::from_cols_array(&[m.m0, m.m1, m.m2, m.m3, m.m4, m.m5, m.m6, m.m7, m.m8, m.m9, m.m10, m.m11, m.m12, m.m13, m.m14, m.m15])
}
