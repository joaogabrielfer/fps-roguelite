//! The surface patterns, drawn by code: one pattern in each channel, and they all repeat without a seam.
//! They are made once with 512 dots and then shrunk to the size chosen in the menu.
//! 0.74 is the plain colour, so there is room for lighter dots.

use sim::Rng;

pub const N: usize = 512;
/// One pattern: how bright each dot is.
type Sheet = Vec<f32>;

/// Three pictures of four patterns each: what maps are made of, dirt, and what people and weapons are made of.
pub struct Patterns([[Sheet; 4]; 3]);

fn wrap(i: i32) -> usize {
    i.rem_euclid(N as i32) as usize
}
fn soft(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}
fn step(a: f32, b: f32, x: f32) -> f32 {
    soft(((x - a) / (b - a)).clamp(0.0, 1.0))
}

/// Soft clouds, `wide` by `high` of them across the sheet.
fn clouds(wide: usize, high: usize, seed: u64) -> Sheet {
    let mut r = Rng::new(seed);
    let v: Vec<f32> = (0..wide * high).map(|_| r.unit()).collect();
    (0..N * N)
        .map(|i| {
            let (x, y) = ((i % N) as f32 / N as f32 * wide as f32, (i / N) as f32 / N as f32 * high as f32);
            let (a, b) = (x as usize, y as usize);
            let (f, g) = (soft(x.fract()), soft(y.fract()));
            let at = |a: usize, b: usize| v[(b % high) * wide + a % wide];
            (at(a, b) * (1.0 - f) + at(a + 1, b) * f) * (1.0 - g) + (at(a, b + 1) * (1.0 - f) + at(a + 1, b + 1) * f) * g
        })
        .collect()
}

/// Clouds in clouds, from large to small, spread over 0 to 1.
fn smoke(cells: usize, seed: u64) -> Sheet {
    let l: Vec<Sheet> = (0..5).map(|k| clouds(cells << k, cells << k, seed * 17 + k as u64)).collect();
    let mut out: Sheet = (0..N * N).map(|i| l.iter().enumerate().map(|(k, s)| s[i] * 0.55f32.powi(k as i32)).sum()).collect();
    let (lo, hi) = out.iter().fold((f32::MAX, f32::MIN), |m, v| (m.0.min(*v), m.1.max(*v)));
    out.iter_mut().for_each(|v| *v = (*v - lo) / (hi - lo));
    out
}

/// A crooked line, darker or lighter than what is under it.
fn scratch(out: &mut Sheet, r: &mut Rng, long: f32, bend: f32, thick: i32, k: f32) {
    let (mut x, mut y) = (r.unit() * N as f32, r.unit() * N as f32);
    let mut dir = r.range(0.0, 6.28);
    for _ in 0..long as i32 {
        dir += r.range(-bend, bend);
        x += dir.cos();
        y += dir.sin();
        for t in 0..thick {
            out[wrap(y as i32) * N + wrap(x as i32 + t)] *= k;
        }
    }
}

/// Paving of two metre squares, some of them cut in two or four.
fn slabs() -> Sheet {
    let mut r = Rng::new(21);
    let mut out = vec![0.74; N * N];
    let big = N / 4;
    let mut put = |x0: usize, y0: usize, w: usize, h: usize, r: &mut Rng| {
        let tone = 0.74 * r.range(0.86, 1.10);
        for y in 0..h {
            for x in 0..w {
                let far = x.min(y).min(w - 1 - x).min(h - 1 - y);
                let low = x > w - 5 || y > h - 5;
                let k = match far {
                    0 | 1 => 0.52,
                    2 | 3 if low => 0.86,
                    2 | 3 => 1.10,
                    _ => 1.0,
                };
                out[(y0 + y) * N + x0 + x] = tone * k;
            }
        }
        // Chipped corners, and a slab that broke.
        for _ in 0..2 {
            if r.unit() < 0.35 {
                let (n, right, down) = (r.range(6.0, 16.0) as usize, r.unit() < 0.5, r.unit() < 0.5);
                for i in 0..n {
                    for j in 0..n - i {
                        let (x, y) = (if right { w - 1 - j } else { j }, if down { h - 1 - i } else { i });
                        out[(y0 + y) * N + x0 + x] = tone * 0.60;
                    }
                }
            }
        }
        if r.unit() < 0.4 {
            let (mut x, d) = (r.range(0.2, 0.8) * w as f32, r.range(-0.5, 0.5));
            for y in 0..h {
                x += d + r.range(-1.2, 1.2);
                for t in 0..2 {
                    let x = (x as i32 + t).clamp(0, w as i32 - 1) as usize;
                    out[(y0 + y) * N + x0 + x] = tone * 0.55;
                }
            }
        }
    };
    for j in 0..4 {
        for i in 0..4 {
            let (x, y, h) = (i * big, j * big, big / 2);
            let cut = match r.next_u32() % 5 {
                0 => vec![(x, y, big, h), (x, y + h, big, h)],
                1 => vec![(x, y, h, big), (x + h, y, h, big)],
                2 => vec![(x, y, h, h), (x + h, y, h, h), (x, y + h, h, h), (x + h, y + h, h, h)],
                _ => vec![(x, y, big, big)],
            };
            for (x, y, w, h) in cut {
                put(x, y, w, h, &mut r);
            }
        }
    }
    let s = smoke(8, 4);
    out.iter_mut().zip(&s).for_each(|(d, s)| *d *= 0.88 + s * 0.24);
    out
}

/// Round stones, laid in bent rows.
fn cobbles() -> Sheet {
    let mut r = Rng::new(8);
    let (nx, ny) = (20i32, 26i32);
    let mut stones = vec![];
    for j in 0..ny {
        for i in 0..nx {
            let x = (i as f32 + 0.5 * (j % 2) as f32 + r.range(-0.18, 0.18)) / nx as f32 * N as f32;
            let y = (j as f32 + 0.5 + r.range(-0.15, 0.15)) / ny as f32 * N as f32;
            stones.push((x, y, r.range(0.78, 1.16)));
        }
    }
    let half = N as f32 / 2.0;
    let s = smoke(16, 6);
    (0..N * N)
        .map(|i| {
            let (x, y) = ((i % N) as f32 + 0.5, (i / N) as f32 + 0.5);
            let mut near = [(f32::MAX, 0.0, 0.0); 2];
            // Only the stones around this dot.
            let (cx, cy) = ((x / N as f32 * nx as f32) as i32, (y / N as f32 * ny as f32) as i32);
            for q in -2..=2 {
                for p in -2..=2 {
                    let s = &stones[((cy + q).rem_euclid(ny) * nx + (cx + p).rem_euclid(nx)) as usize];
                    let d = |a: f32, b: f32| (a - b + half).rem_euclid(N as f32) - half;
                    let (dx, dy) = (d(x, s.0), d(y, s.1) * 1.25);
                    let q = (dx * dx + dy * dy).sqrt();
                    if q < near[0].0 {
                        near = [(q, s.2, dx + dy), near[0]];
                    } else if q < near[1].0 {
                        near[1] = (q, s.2, 0.0);
                    }
                }
            }
            let gap = near[1].0 - near[0].0 + (s[i] - 0.5) * 3.0;
            // Lit from the top left, dark between the stones.
            if gap < 2.6 { 0.30 + s[i] * 0.1 } else { 0.74 * near[0].1 * (1.03 - near[0].2 * 0.011) * (0.86 + 0.28 * s[i]) * (0.78 + 0.22 * step(2.6, 8.0, gap)) }
        })
        .collect()
}

/// Old plaster: stains, cracks, and places where it fell off and the bricks show.
fn plaster() -> Sheet {
    let (a, b) = (smoke(4, 1), smoke(7, 2));
    let mut r = Rng::new(5);
    let mut out: Sheet = (0..N * N)
        .map(|i| {
            // A few flat tones look painted. A smooth change looks like fog.
            0.74 * (0.84 + (a[i] * 8.0).round() / 8.0 * 0.32)
        })
        .collect();
    for _ in 0..12 {
        scratch(&mut out, &mut r, 90.0, 0.55, 1, 0.70);
    }
    for i in 0..N * N {
        let (x, y) = (i % N, i / N);
        // Bricks, 25 by 8 centimetres.
        let hole = b[i];
        if hole > 0.80 {
            let row = y / 6;
            let bx = (x + (row % 2) * 8) % N;
            let tone = 0.62 + ((bx / 16 * 7 + row * 13) % 5) as f32 * 0.05;
            out[i] = if y % 6 == 0 || bx % 16 == 0 { 0.36 } else { tone * 0.86 };
        } else if hole > 0.775 {
            // The broken edge casts a shadow.
            out[i] *= 0.56;
        } else if hole > 0.75 {
            out[i] *= 1.12;
        }
    }
    out
}

/// Rows of round clay tiles.
fn tiles() -> Sheet {
    let mut r = Rng::new(9);
    let (w, h) = (16, 32);
    let tone: Vec<f32> = (0..N / w * (N / h)).map(|_| r.range(0.74, 1.14)).collect();
    let s = smoke(16, 12);
    (0..N * N)
        .map(|i| {
            let (x, y) = (i % N, i / N);
            let round = (((x % w) as f32 + 0.5) / w as f32 * std::f32::consts::PI).sin();
            let lap = if y % h < 2 { 0.5 } else if y % h < 6 { 0.8 } else { 1.0 };
            0.74 * tone[y / h * (N / w) + x / w] * (0.5 + 0.55 * round) * lap * (0.82 + s[i] * 0.36)
        })
        .collect()
}

// ---------- dirt ----------

/// Large stains with hard edges, like something that dried.
fn stains() -> Sheet {
    let (a, b) = (smoke(3, 31), smoke(12, 32));
    (0..N * N).map(|i| step(0.42, 0.72, a[i] * 0.72 + b[i] * 0.28)).collect()
}

/// Rain running down a wall. Down is towards the bottom of the sheet.
fn streaks() -> Sheet {
    let (thin, wide) = (clouds(128, 5, 41), clouds(34, 3, 42));
    (0..N * N).map(|i| step(0.45, 0.95, thin[i] * 0.55 + wide[i] * 0.5)).collect()
}

/// A different brightness for each dot, with some small stones.
fn gravel() -> Sheet {
    let mut r = Rng::new(51);
    let s = smoke(32, 53);
    let mut out: Sheet = (0..N * N).map(|i| (0.25 + 0.5 * r.unit()) * 0.6 + s[i] * 0.4).collect();
    for _ in 0..2600 {
        let (x, y, k) = (r.next_u32() as i32, r.next_u32() as i32, if r.unit() < 0.6 { 0.05 } else { 0.95 });
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            out[wrap(y + dy) * N + wrap(x + dx)] = k;
        }
    }
    out
}

/// Scratches and scrapes.
fn scuffs() -> Sheet {
    let mut r = Rng::new(61);
    let mut out = vec![1.0; N * N];
    for _ in 0..150 {
        let (long, k) = (r.range(12.0, 110.0), r.range(0.45, 0.8));
        scratch(&mut out, &mut r, long, 0.06, 1, k);
    }
    for _ in 0..24 {
        let (long, k) = (r.range(30.0, 90.0), r.range(0.7, 0.86));
        scratch(&mut out, &mut r, long, 0.04, 5, k);
    }
    out
}

// ---------- people and weapons ----------

/// Rough cloth, with patches sewn on.
fn cloth() -> Sheet {
    let mut r = Rng::new(71);
    let s = smoke(8, 72);
    let mut out: Sheet = (0..N * N)
        .map(|i| {
            let (x, y) = (i % N, i / N);
            let over = (x / 3 + y / 3) % 2 == 0;
            let thread = if over { x % 3 } else { y % 3 };
            0.74 * (0.80 + s[i] * 0.40) * if thread == 1 { 1.10 } else if over { 0.94 } else { 0.86 }
        })
        .collect();
    for _ in 0..9 {
        let (x0, y0) = (r.next_u32() as i32 % N as i32, r.next_u32() as i32 % N as i32);
        let (w, h, tone) = (r.range(36.0, 80.0) as i32, r.range(36.0, 80.0) as i32, r.range(0.72, 1.28));
        for y in 0..h {
            for x in 0..w {
                let d = &mut out[wrap(y0 + y) * N + wrap(x0 + x)];
                let edge = x.min(y).min(w - 1 - x).min(h - 1 - y);
                // Big stitches around it.
                let stitch = edge == 4 && (x + y) % 9 < 5;
                *d = (*d * tone * if edge == 0 { 0.55 } else { 1.0 }).min(1.0);
                if stitch {
                    *d = if tone > 1.0 { 0.30 } else { 0.98 };
                }
            }
        }
    }
    out
}

fn wood() -> Sheet {
    let (long, fine) = (clouds(40, 4, 81), clouds(170, 9, 82));
    let bend = clouds(5, 5, 83);
    let mut r = Rng::new(84);
    let mut out: Sheet = (0..N * N)
        .map(|i| {
            let (x, y) = (i % N, i / N);
            let x = wrap(x as i32 + (bend[i] * 40.0) as i32);
            let j = y * N + x;
            let ring = ((long[j] * 9.0).fract() - 0.5).abs() * 2.0;
            0.74 * (0.72 + 0.34 * ring) * (0.80 + 0.36 * fine[j])
        })
        .collect();
    for _ in 0..40 {
        scratch(&mut out, &mut r, 40.0, 0.1, 1, 0.62);
    }
    out
}

/// Metal that was painted, polished and dropped.
fn metal() -> Sheet {
    let (s, rust) = (smoke(6, 91), smoke(14, 92));
    let mut r = Rng::new(93);
    let mut out: Sheet = (0..N * N).map(|i| 0.74 * (0.82 + s[i] * 0.36) * if rust[i] > 0.70 { 0.62 } else { 1.0 }).collect();
    for i in 0..170 {
        let long = r.range(8.0, 70.0);
        scratch(&mut out, &mut r, long, 0.03, 1, if i % 3 == 0 { 0.68 } else { 1.30 });
    }
    out
}

/// Painted papier-mache: strips of paper, cracks, and paint that came off.
fn crackle() -> Sheet {
    let mut r = Rng::new(101);
    let points: Vec<(f32, f32)> = (0..256).map(|i| (((i % 16) as f32 + r.unit()) / 16.0 * N as f32, ((i / 16) as f32 + r.unit()) / 16.0 * N as f32)).collect();
    let (s, off) = (smoke(6, 102), smoke(10, 103));
    let half = N as f32 / 2.0;
    (0..N * N)
        .map(|i| {
            let (x, y) = ((i % N) as f32, (i / N) as f32);
            let (cx, cy) = ((x / 32.0) as i32, (y / 32.0) as i32);
            let (mut a, mut b) = (f32::MAX, f32::MAX);
            for q in -2..=2 {
                for p in -2..=2 {
                    let t = points[((cy + q).rem_euclid(16) * 16 + (cx + p).rem_euclid(16)) as usize];
                    let d = |a: f32, b: f32| (a - b + half).rem_euclid(N as f32) - half;
                    let k = d(x, t.0).hypot(d(y, t.1));
                    if k < a {
                        (a, b) = (k, a);
                    } else if k < b {
                        b = k;
                    }
                }
            }
            let line = b - a < 1.6 && s[i] > 0.42;
            let base = 0.74 * (0.84 + 0.32 * s[i]);
            if off[i] > 0.76 { 0.44 + 0.1 * s[i] } else if off[i] > 0.74 { 0.95 } else if line { base * 0.60 } else { base }
        })
        .collect()
}

impl Patterns {
    pub fn new() -> Patterns {
        // One thread each, or the game would open noticeably later.
        let make: [fn() -> Sheet; 12] = [slabs, cobbles, plaster, tiles, stains, streaks, gravel, scuffs, cloth, wood, metal, crackle];
        let mut all = std::thread::scope(|s| {
            let hands: Vec<_> = make.into_iter().map(|f| s.spawn(f)).collect();
            hands.into_iter().map(|h| h.join().expect("a pattern couldn't be drawn")).collect::<Vec<_>>().into_iter()
        });
        Patterns(std::array::from_fn(|_| std::array::from_fn(|_| all.next().unwrap())))
    }

    /// One of the three pictures, `size` dots wide. Smaller ones keep hard edges: they take a dot more than an average.
    pub fn picture(&self, which: usize, size: usize) -> Vec<u8> {
        let k = (N / size).max(1);
        let mut out = Vec::with_capacity(size * size * 4);
        for y in 0..size {
            for x in 0..size {
                for s in &self.0[which] {
                    let mut sum = 0.0;
                    for q in 0..k {
                        sum += s[(y * k + q) * N + x * k..][..k].iter().sum::<f32>();
                    }
                    let mean = sum / (k * k) as f32;
                    let one = s[(y * k + k / 2) * N + x * k + k / 2];
                    out.push(((mean * 0.6 + one * 0.4).clamp(0.0, 1.0) * 255.0) as u8);
                }
            }
        }
        out
    }
}
