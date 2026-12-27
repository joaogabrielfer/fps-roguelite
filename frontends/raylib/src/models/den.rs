//! What stands in the workshop behind the menu. Everything is built from planks, cloth and paper, like the floats.

use super::*;

const WOOD: &str = "#8a6040";
const DARK: &str = "#4d3021";
const IRON: &str = "#4a4654";

/// True if it knew the name.
pub(super) fn thing(s: &mut Shape, g: &mut Glow, p: &PropDef, r: &mut Rng) -> bool {
    match p.model.as_str() {
        "den_bench" => bench(s, g, p, r),
        "den_float" => float(s, g, p, r),
        "den_calendar" => calendar(s, g, p, r),
        "den_dummy" => dummy(s, g, p, r),
        "den_hammock" => hammock(s, g, p),
        "den_mirror" => mirror(s, p),
        "den_crate" => crate_(s, g, p, r),
        _ => return false,
    }
    true
}

/// A pot of paint with a brush in it.
fn pot(s: &mut Shape, at: Vec3, c: Rgb, r: &mut Rng) {
    s.lathe(at, &[[0.0, 0.07, 0.07], [0.15, 0.078, 0.078], [0.15, 0.066, 0.066], [0.13, 0.0, 0.0]], 8, &[hex("#8d8778"), hex("#8d8778"), c, c], 0.0, r);
    // What ran down the side.
    let a = r.range(0.0, TAU);
    s.block(at + v(a.cos() * 0.072, 0.05, a.sin() * 0.072), v(0.035, 0.10, 0.035), c, Paint::Plain);
    let lean = v(r.range(-0.10, 0.10), 0.30, r.range(-0.08, 0.08));
    s.tube::<4>(at + Vec3::Y * 0.08, at + lean, 0.010, 0.012, hex(WOOD), Paint::Wood);
}

/// The long bench under a board with tools.
fn bench(s: &mut Shape, g: &mut Glow, p: &PropDef, r: &mut Rng) {
    let k = turned(p);
    let (w, h, d) = (p.size.x, p.size.y, p.size.z);
    for i in 0..3 {
        let z = (i as f32 - 1.0) * d / 3.0;
        slab(s, &k, [0.0, h - 0.09, z], [w, 0.09, d / 3.0 - 0.015], shade(hex(WOOD), r.range(0.82, 1.08)), Paint::Wood);
    }
    for x in [-0.46, 0.0, 0.46] {
        for z in [-0.38, 0.38] {
            slab(s, &k, [x * w, 0.0, z * d], [0.13, h - 0.09, 0.13], hex(DARK), Paint::Wood);
        }
    }
    slab(s, &k, [0.0, 0.25, 0.0], [w * 0.94, 0.06, d * 0.8], shade(hex(WOOD), 0.7), Paint::Wood);
    let ink = ["#c8372e", "#e0b040", "#2f7f78", "#d7c3a0", "#6b3379"];
    for (i, c) in ink.iter().enumerate() {
        pot(s, k(-w * 0.40 + i as f32 * 0.24, h, 0.22 - (i % 2) as f32 * 0.16), hex(c), r);
    }
    // Rolls of cloth on the shelf below.
    for i in 0..7 {
        let x = -w * 0.42 + i as f32 * 0.62;
        s.tube::<7>(k(x, 0.40, -d * 0.36), k(x, 0.40, d * 0.40), 0.10, 0.10, shade(hex(ink[i % 5]), 0.85), Paint::Cloth);
    }
    // A vice, with the last thing somebody worked on.
    let at = k(w * 0.36, h, d * 0.34);
    s.block(at, v(0.18, 0.14, 0.16), hex(IRON), Paint::Metal);
    s.block(at + Vec3::Y * 0.14, v(0.26, 0.10, 0.10), hex(IRON), Paint::Metal);
    // Shavings and scraps.
    for _ in 0..26 {
        let q = k(r.range(-0.48, 0.48) * w, h, r.range(-0.40, 0.44) * d);
        s.block(q, v(r.range(0.03, 0.10), 0.008, r.range(0.02, 0.05)), hex(ink[(r.unit() * 4.99) as usize]), Paint::Cloth);
    }
    // The board: a hammer, a saw, shears, files.
    slab(s, &k, [0.0, h + 0.45, -d * 0.62], [w * 0.92, 1.25, 0.05], shade(hex(WOOD), 0.72), Paint::Wood);
    let on = |x: f32, y: f32| k(x * w, h + 0.45 + y, -d * 0.62 + 0.06);
    let rod = |s: &mut Shape, a: (f32, f32), b: (f32, f32), t: f32, c: &str, m: Paint| s.tube::<5>(on(a.0, a.1), on(b.0, b.1), t, t, hex(c), m);
    rod(s, (-0.36, 0.25), (-0.36, 0.95), 0.020, "#a8794c", Paint::Wood);
    rod(s, (-0.385, 0.95), (-0.335, 0.95), 0.050, "#77727f", Paint::Metal);
    for i in 0..9 {
        let u = i as f32 / 9.0;
        rod(s, (-0.27 + u * 0.13, 0.86 - u * 0.10), (-0.27 + u * 0.13, 0.62 + u * 0.06), 0.022, "#8d8a94", Paint::Metal);
    }
    rod(s, (-0.29, 0.80), (-0.275, 0.55), 0.035, "#a8794c", Paint::Wood);
    for m in [-1.0, 1.0] {
        rod(s, (-0.06 + m * 0.004, 0.55), (-0.06 + m * 0.022, 1.05), 0.018, "#8d8a94", Paint::Metal);
        rod(s, (-0.06, 0.55), (-0.06 - m * 0.022, 0.25), 0.022, "#c8372e", Paint::Plain);
    }
    for i in 0..5 {
        let x = 0.05 + i as f32 * 0.035;
        rod(s, (x, 0.95), (x, 0.70), 0.020, ["#a8794c", "#7a5a3c"][i % 2], Paint::Wood);
        rod(s, (x, 0.70), (x, 0.32 + (i % 3) as f32 * 0.06), 0.010, "#8d8a94", Paint::Metal);
    }
    // Ribbons that hang from a rail.
    rod(s, (0.24, 1.08), (0.44, 1.08), 0.014, IRON, Paint::Metal);
    for i in 0..9 {
        let x = 0.25 + i as f32 * 0.0225;
        let (a, b) = (on(x, 1.08), on(x + 0.006, r.range(0.10, 0.45)));
        let out = k(0.0, 0.0, 0.03) - k(0.0, 0.0, 0.0);
        let side = (on(x + 0.016, 0.0) - on(x, 0.0)).with_y(0.0);
        s.poly(&[a + out, a + side + out, b + side + out, b + out], a - out * 9.0, hex(ink[i % 5]), Paint::Cloth);
    }
    for (x, z, size, level) in [(0.10, 0.10, 1.5, 0.8), (0.16, -0.16, 1.1, 0.4), (-0.02, -0.25, 1.2, 0.6)] {
        candle(s, k(x * w, h, z * d), size, level);
    }
    g.lamp(k(0.08 * w, h + 0.6, 0.35), FLAME, 2.2, 7.0);
}

/// The head of a giant for the next float: laths, and half of it already has its paper.
fn float(s: &mut Shape, g: &mut Glow, p: &PropDef, r: &mut Rng) {
    let k = turned(p);
    let (w, h) = (p.size.x * 0.5, p.size.y);
    // A cart below it.
    slab(s, &k, [0.0, 0.42, 0.0], [w * 2.1, 0.16, w * 1.9], hex("#8e2f38"), Paint::Wood);
    slab(s, &k, [0.0, 0.36, 0.0], [w * 2.16, 0.07, w * 1.96], hex("#d79a35"), Paint::Wood);
    for x in [-0.8, 0.8] {
        for z in [-0.75, 0.75] {
            let q = k(x * w, 0.24, z * w);
            let axle = (k(1.0, 0.0, 0.0) - k(0.0, 0.0, 0.0)) * 0.06;
            s.tube::<10>(q - axle, q + axle, 0.24, 0.24, hex(DARK), Paint::Wood);
        }
    }
    let (mid, tall) = (0.58 + (h - 0.58) * 0.5, (h - 0.58) * 0.5);
    let (cols, rows) = (14usize, 8usize);
    let at = |i: usize, j: usize| {
        let (a, e) = (i as f32 / cols as f32 * TAU, (j as f32 / rows as f32 - 0.5) * PI * 0.96);
        let wide = e.cos() * w * 0.92;
        // A chin that comes forward, and a flat back.
        let jaw = if e < 0.0 { 1.0 + 0.12 * (a.sin()).max(0.0) } else { 1.0 };
        k(a.cos() * wide, mid + e.sin() * tall, a.sin() * wide * jaw * 0.95)
    };
    let middle = k(0.0, mid, 0.0);
    for i in 0..cols {
        for j in 0..rows {
            s.tube::<4>(at(i, j), at(i, j + 1), 0.020, 0.020, hex("#b98a56"), Paint::Wood);
            if j > 0 {
                s.tube::<4>(at(i, j), at(i + 1, j), 0.016, 0.016, hex("#a37444"), Paint::Wood);
            }
            // Paper from below up, with an edge that nobody finished.
            let done = 3.4 + (i as f32 * 1.9).sin() * 1.1 + (i as f32 * 0.7).cos() * 0.8;
            if (j as f32) < done {
                let c = if j < 2 { "#c8372e" } else if (i + j) % 5 == 0 { "#e6d9b8" } else { "#d9c79c" };
                s.poly(&[at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)], middle, shade(hex(c), r.range(0.86, 1.05)), Paint::Mask);
            }
        }
    }
    // Eyes and a mouth, painted before the rest was ready.
    let face = |x: f32, y: f32, out: f32| k(x * w, mid + y * tall, w * (0.90 + out));
    for x in [-0.34, 0.34] {
        let q = face(x, 0.16, -0.05);
        let to = (q - middle).with_y(0.0).normalize_or_zero();
        s.tube::<9>(q - to * 0.05, q + to * 0.05, 0.27, 0.27, hex("#f0dcae"), Paint::Mask);
        s.tube::<9>(q + to * 0.05, q + to * 0.09, 0.13, 0.11, hex("#1b1118"), Paint::Mask);
    }
    for i in 0..7 {
        let x = (i as f32 - 3.0) * 0.13;
        let q = face(x, -0.40 + (x * 2.6).powi(2) * 0.35, 0.04 - x.abs() * 0.35);
        s.block(q, v(0.13, 0.17, 0.13), hex(if i % 2 == 0 { "#f0dcae" } else { "#1b1118" }), Paint::Mask);
    }
    candle(s, k(w * 0.8, 0.58, w * 0.85), 1.6, 0.6);
    g.lamp(k(w * 0.4, 1.3, w * 1.5), FLAME, 1.3, 5.0);
}

/// Every day on it is a Tuesday, and every one is crossed out.
fn calendar(s: &mut Shape, g: &mut Glow, p: &PropDef, r: &mut Rng) {
    let k = turned(p);
    let (w, h) = (p.size.x, p.size.y);
    let flat = |s: &mut Shape, x: [f32; 2], y: [f32; 2], z: f32, c: Rgb| {
        s.poly(&[k(x[0] * w, y[0] * h, z), k(x[1] * w, y[0] * h, z), k(x[1] * w, y[1] * h, z), k(x[0] * w, y[1] * h, z)], k(0.0, h * 0.5, -1.0), c, Paint::Cloth);
    };
    slab(s, &k, [0.0, -0.05, 0.0], [w + 0.16, h + 0.14, 0.05], hex(DARK), Paint::Wood);
    // Old leaves under the new one.
    for i in 0..3 {
        let o = 0.02 * (3 - i) as f32;
        flat(s, [-0.5 + o * 0.3, 0.5 - o * 0.2], [-o, 1.0], 0.03 + i as f32 * 0.006, shade(hex("#d9c79c"), 0.72 + 0.1 * i as f32));
    }
    flat(s, [-0.5, 0.5], [0.0, 1.0], 0.052, hex("#e2d3ac"));
    flat(s, [-0.5, 0.5], [0.80, 1.0], 0.056, hex("#a8322c"));
    for (x0, x1) in [(-0.36, -0.02), (0.04, 0.36)] {
        flat(s, [x0, x1], [0.87, 0.93], 0.060, hex("#e2d3ac"));
    }
    for row in 0..5 {
        for col in 0..7 {
            let (x, y) = (-0.44 + col as f32 * 0.128, 0.62 - row as f32 * 0.142);
            let last = row == 4 && col >= 4;
            flat(s, [x, x + 0.105], [y, y + 0.115], 0.058, hex(if last { "#cdbb90" } else { "#c3b085" }));
            if last && col > 4 {
                continue;
            }
            if last {
                // Today.
                flat(s, [x - 0.008, x + 0.113], [y - 0.008, y + 0.123], 0.060, hex("#a8322c"));
                continue;
            }
            for m in [-1.0f32, 1.0] {
                let j = r.range(-0.012, 0.012);
                let (a, b) = ((x + 0.0525 - 0.046 * m + j, y + 0.012), (x + 0.0525 + 0.046 * m, y + 0.103 + j));
                let t = 0.011;
                s.poly(&[k((a.0 - t) * w, a.1 * h, 0.064), k((a.0 + t) * w, a.1 * h, 0.064), k((b.0 + t) * w, b.1 * h, 0.064), k((b.0 - t) * w, b.1 * h, 0.064)], k(0.0, h * 0.5, -1.0), hex("#2a1a20"), Paint::Cloth);
            }
        }
    }
    // A knife holds it.
    s.tube::<5>(k(0.0, h * 0.97, 0.02), k(0.02, h * 0.985, 0.17), 0.012, 0.016, hex("#8d8a94"), Paint::Metal);
    s.tube::<6>(k(0.02, h * 0.985, 0.17), k(0.035, h * 0.995, 0.30), 0.024, 0.020, hex("#5b3a26"), Paint::Wood);
    // A shelf below with what's left of the other nights.
    slab(s, &k, [0.0, -0.24, 0.14], [w + 0.5, 0.05, 0.30], hex(WOOD), Paint::Wood);
    for (x, size, level) in [(-0.52, 1.5, 0.9), (-0.30, 1.2, 0.15), (0.02, 1.3, 0.05), (0.30, 1.1, 0.35), (0.50, 1.4, 0.6)] {
        candle(s, k(x * w, -0.19, 0.16), size, level);
    }
    g.lamp(k(-0.3, 0.55, 0.75), FLAME, 1.3, 5.5);
}

/// Somebody to hit: a sack on a post that has seen a lot.
fn dummy(s: &mut Shape, g: &mut Glow, p: &PropDef, r: &mut Rng) {
    let k = turned(p);
    let sack = hex("#b59a6c");
    s.tube::<6>(k(0.0, 0.0, 0.0), k(0.0, 1.95, 0.0), 0.06, 0.05, hex(DARK), Paint::Wood);
    for a in 0..4 {
        let (sn, c) = (a as f32 * PI * 0.5 + 0.6).sin_cos();
        s.tube::<4>(k(c * 0.5, 0.02, sn * 0.5), k(0.0, 0.45, 0.0), 0.04, 0.04, hex(DARK), Paint::Wood);
    }
    s.tube::<5>(k(-0.62, 1.42, 0.0), k(0.62, 1.36, 0.0), 0.045, 0.045, hex(WOOD), Paint::Wood);
    s.lathe(k(0.0, 0.62, 0.0), &[[0.0, 0.20, 0.17], [0.12, 0.31, 0.26], [0.50, 0.34, 0.28], [0.80, 0.27, 0.22], [0.90, 0.09, 0.09]], 9, &[shade(sack, 0.8), sack, shade(sack, 0.92), sack], 0.03, r);
    s.lathe(k(0.0, 1.55, 0.0), &[[0.0, 0.10, 0.10], [0.10, 0.20, 0.19], [0.30, 0.21, 0.20], [0.44, 0.10, 0.10], [0.52, 0.05, 0.05]], 8, &[sack, shade(sack, 1.06), sack, shade(sack, 0.8)], 0.02, r);
    // Rope at the neck and the waist, red paint where it counts.
    for (y, w) in [(1.52, 0.12), (0.92, 0.335)] {
        s.lathe(k(0.0, y, 0.0), &[[0.0, w, w], [0.05, w + 0.02, w + 0.02], [0.09, w, w]], 9, &[hex("#6d4a30")], 0.0, r);
    }
    let red = hex("#a8322c");
    for (w, y) in [(0.20, 1.15), (0.13, 1.15), (0.06, 1.15)] {
        let c = if (0.10..0.16).contains(&w) { hex("#e2d3ac") } else { red };
        let z = 0.27 + (0.20 - w) * 0.12;
        s.tube::<10>(k(0.0, y, z), k(0.0, y, z + 0.02), w, w, c, Paint::Cloth);
    }
    for x in [-0.085, 0.085] {
        for m in [-1.0, 1.0] {
            s.tube::<4>(k(x - 0.045, 1.76 - 0.045 * m, 0.205), k(x + 0.045, 1.76 + 0.045 * m, 0.205), 0.012, 0.012, hex("#1b1118"), Paint::Cloth);
        }
    }
    // Straw that came out of it.
    for _ in 0..46 {
        let (a, d) = (r.range(0.0, TAU), r.range(0.15, 0.95));
        let q = k(a.cos() * d, 0.012, a.sin() * d);
        let o = v(r.range(-0.14, 0.14), 0.01, r.range(-0.14, 0.14));
        s.tube::<3>(q, q + o, 0.008, 0.005, hex("#d9b25a"), Paint::Plain);
    }
    // A ring of chalk on the floor.
    let n = 40;
    for i in 0..n {
        if i % 9 == 4 {
            continue;
        }
        let q = |i: usize, d: f32| { let a = i as f32 / n as f32 * TAU; k(a.cos() * d, 0.008, a.sin() * d) };
        s.poly(&[q(i, 1.45), q(i + 1, 1.45), q(i + 1, 1.52), q(i, 1.52)], k(0.0, -1.0, 0.0), hex("#d8d2c4"), Paint::Plain);
    }
    for (x, z, level) in [(-1.35, 0.7, 0.8), (1.2, 1.0, 0.4), (1.45, -0.3, 0.9)] {
        candle(s, k(x, 0.0, z), 1.5, level);
    }
    g.lamp(k(0.2, 1.5, 1.6), FLAME, 2.6, 7.0);
}

/// Where you sleep between two Tuesdays.
fn hammock(s: &mut Shape, g: &mut Glow, p: &PropDef) {
    let k = turned(p);
    let (w, h, d) = (p.size.x, p.size.y, p.size.z);
    for x in [-1.0, 1.0] {
        s.tube::<6>(k(x * (w * 0.5 + 0.35), 0.0, 0.0), k(x * (w * 0.5 + 0.35), 2.6, 0.0), 0.09, 0.07, hex(DARK), Paint::Wood);
        for z in [-0.5, -0.25, 0.0, 0.25, 0.5] {
            s.tube::<3>(k(x * (w * 0.5 + 0.35), h + 0.75, 0.0), k(x * w * 0.46, h + 0.30, z * d * 0.6), 0.012, 0.010, hex("#d7c3a0"), Paint::Cloth);
        }
    }
    let (n, m) = (22usize, 6usize);
    let at = |i: usize, j: usize| {
        let (x, z) = (i as f32 / n as f32 * 2.0 - 1.0, j as f32 / m as f32 * 2.0 - 1.0);
        let open = 0.45 + 0.55 * (1.0 - x * x);
        k(x * w * 0.46, h - 0.62 * (1.0 - x * x) + 0.30 * x * x + z * z * 0.24 * open, z * d * 0.5 * open)
    };
    let ink = ["#c8372e", "#e6d9b8", "#2f7f78", "#e6d9b8", "#e0b040", "#e6d9b8", "#6b3379"];
    for i in 0..n {
        for j in 0..m {
            let c = hex(ink[(i / 2) % 7]);
            let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            let mid = (q[0] + q[2]) * 0.5;
            s.poly(&q, mid - Vec3::Y, c, Paint::Cloth);
            s.poly(&q.map(|q| q - Vec3::Y * 0.012), mid + Vec3::Y, shade(c, 0.6), Paint::Cloth);
        }
    }
    // Fringes along the side you see.
    for j in [0, m] {
        for i in 1..n {
            let a = at(i, j);
            s.tube::<3>(a, a - Vec3::Y * (0.16 + 0.04 * (i % 3) as f32), 0.012, 0.004, hex("#e6d9b8"), Paint::Cloth);
        }
    }
    g.lamp(k(-w * 0.3, 1.5, -1.3), FLAME, 1.7, 6.0);
}

/// The mirror somebody covered. You'll find out why.
fn mirror(s: &mut Shape, p: &PropDef) {
    let k = turned(p);
    let (w, h, d) = (p.size.x, p.size.y, p.size.z);
    let n = 26;
    let at = |i: usize, u: f32| {
        let a = i as f32 / n as f32 * TAU;
        let fold = 1.0 + 0.16 * u * (a * 7.0).sin() + 0.07 * u * (a * 11.0 + 1.0).sin();
        let top = 1.0 - (1.0 - u).powi(3);
        k(a.cos() * w * 0.5 * fold * (0.35 + 0.65 * top), h * (1.0 - u) + 0.02, a.sin() * d * 0.5 * fold * (0.35 + 0.65 * top))
    };
    let us = [0.0, 0.06, 0.16, 0.40, 0.70, 1.0];
    for i in 0..n {
        for j in us.windows(2) {
            let dark = if (i as f32 / n as f32 * TAU * 7.0).sin() < 0.0 { 0.74 } else { 1.0 };
            s.poly(&[at(i, j[0]), at(i + 1, j[0]), at(i + 1, j[1]), at(i, j[1])], k(0.0, h * 0.4, 0.0), shade(hex("#8d7f9c"), dark), Paint::Cloth);
        }
    }
    s.tube::<5>(k(-0.62 * w, h * 0.62, 0.0), k(0.62 * w, h * 0.60, 0.0), 0.025, 0.025, hex("#b9803c"), Paint::Cloth);
}

fn crate_(s: &mut Shape, g: &mut Glow, p: &PropDef, r: &mut Rng) {
    let k = turned(p);
    let (w, h, d) = (p.size.x, p.size.y, p.size.z);
    slab(s, &k, [0.0, 0.0, 0.0], [w * 0.94, h * 0.98, d * 0.94], shade(hex(WOOD), 0.6), Paint::Wood);
    let n = 3;
    for i in 0..n {
        let y = h * i as f32 / n as f32 + 0.01;
        let c = shade(hex(WOOD), r.range(0.85, 1.15));
        slab(s, &k, [0.0, y, 0.0], [w, h / n as f32 - 0.03, d], c, Paint::Wood);
    }
    for x in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            slab(s, &k, [x * w * 0.47, 0.0, z * d * 0.47], [0.09, h + 0.01, 0.09], hex(DARK), Paint::Wood);
        }
    }
    candle(s, k(-w * 0.18, h + 0.01, 0.05), 1.7, 0.7);
    candle(s, k(w * 0.16, h + 0.01, -0.08), 1.2, 0.3);
    g.lamp(k(0.0, h + 0.65, 0.0), FLAME, 1.3, 5.0);
}
