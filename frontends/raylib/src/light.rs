//! Light that doesn't move: the moon with its shadows, the sky, lamps and windows.
//! Worked out once when a map is loaded and kept in one large picture. Things that move ask for the light where they are.

use crate::gfx::Shape;
use glam::Vec4;
use sim::Vec3;
use sim::collide::Solid;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub at: Vec3,
    pub color: Vec3,
    pub reach: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Night {
    /// Towards the moon.
    pub moon_from: Vec3,
    pub moon: Vec3,
    pub above: Vec3,
    pub below: Vec3,
    /// Metres between two points of the picture.
    pub detail: f32,
}

/// Light at one point, for things that move.
#[derive(Clone, Copy, Debug, Default)]
pub struct Probe {
    pub around: Vec3,
    pub lamps: Vec3,
    pub moon: f32,
}

impl Probe {
    pub fn lerp(self, to: Probe, k: f32) -> Probe {
        Probe { around: self.around.lerp(to.around, k), lamps: self.lamps.lerp(to.lamps, k), moon: self.moon + (to.moon - self.moon) * k }
    }
}

pub struct Light {
    pub night: Night,
    solid: Solid,
    lamps: Vec<Lamp>,
    /// Directions spread evenly over a ball.
    ball: Vec<Vec3>,
}

pub const WIDE: usize = 2048;
const FAR: f32 = 14.0;

/// Where one side of something is in the picture.
struct Chart {
    first: usize,
    count: usize,
    n: Vec3,
    u: Vec3,
    v: Vec3,
    low: (f32, f32),
    size: (f32, f32),
    dots: (usize, usize),
    at: (usize, usize),
    mid: Vec3,
}

impl Light {
    pub fn new(night: Night, solid: Solid, lamps: Vec<Lamp>) -> Light {
        let n = 40;
        let ball = (0..n)
            .map(|i| {
                let y = 1.0 - (i as f32 + 0.5) / n as f32 * 2.0;
                let a = i as f32 * 2.399_963;
                let r = (1.0 - y * y).sqrt();
                Vec3::new(a.cos() * r, y, a.sin() * r)
            })
            .collect();
        Light { night, solid, lamps, ball }
    }

    fn open(&self, from: Vec3, d: Vec3) -> bool {
        self.solid.trace(from, d, Vec3::ZERO).t >= 1.0
    }

    /// Light from the sky and the ground, less in corners, and how open the place is.
    /// `n` is None for things without one side.
    fn around(&self, p: Vec3, n: Option<Vec3>) -> (Vec3, f32) {
        let (mut sum, mut all, mut shut) = (Vec3::ZERO, 0.0, 0.0);
        for d in &self.ball {
            let k = n.map_or(1.0, |n| n.dot(*d));
            if k <= 0.02 {
                continue;
            }
            let c = self.night.below.lerp(self.night.above, d.y * 0.5 + 0.5);
            let h = self.solid.trace(p, *d * FAR, Vec3::ZERO);
            // What it hit gives back some light too, more when it's far away.
            sum += c * k * if h.t < 1.0 { 0.12 + 0.6 * h.t.sqrt() } else { 1.0 };
            all += k;
            shut += k * (1.0 - h.t * FAR / 1.8).max(0.0);
        }
        (sum / f32::max(all, 0.01), 1.0 - (shut / f32::max(all, 0.01) * 1.9).min(1.0))
    }

    fn from_lamps(&self, p: Vec3, n: Option<Vec3>) -> Vec3 {
        let mut sum = Vec3::ZERO;
        for l in &self.lamps {
            let d = l.at - p;
            let far = d.length();
            if far >= l.reach {
                continue;
            }
            let side = n.map_or(0.6, |n| (n.dot(d) / far.max(0.01) * 0.85 + 0.15).max(0.0));
            // Stops short of the lamp, which hangs on something.
            if side <= 0.0 || !self.open(p, d * (1.0 - 0.25 / far.max(0.3))) {
                continue;
            }
            let edge = 1.0 - (far / l.reach).powi(2);
            sum += l.color * side * edge * edge / (0.35 + far * far * 0.22);
        }
        sum
    }

    fn moon_seen(&self, p: Vec3, points: usize) -> f32 {
        let m = self.night.moon_from;
        let u = m.cross(Vec3::Y).normalize_or(Vec3::X);
        let v = m.cross(u);
        let mut open = 0;
        for i in 0..points {
            let a = i as f32 * 2.399_963;
            let r = (i as f32 / points as f32).sqrt() * 0.022;
            open += self.open(p, (m + u * a.cos() * r + v * a.sin() * r) * 130.0) as u32;
        }
        open as f32 / points as f32
    }

    pub fn at(&self, p: Vec3) -> Probe {
        Probe { around: self.around(p, None).0, lamps: self.from_lamps(p, None), moon: self.moon_seen(p, 1) }
    }

    fn dot(&self, p: Vec3, n: Vec3) -> Vec4 {
        let moon = n.dot(self.night.moon_from).max(0.0);
        let (around, open) = self.around(p, Some(n));
        let mut c = around + self.from_lamps(p, Some(n));
        if moon > 0.0 {
            c += self.night.moon * moon * self.moon_seen(p, 7);
        }
        c.extend(open)
    }

    /// Lights every side of `shape`, tells it where each corner is in the picture, and returns the picture's
    /// height and dots.
    pub fn bake(&self, shape: &mut Shape, quietly: bool) -> (usize, Vec<u8>) {
        let mut charts = self.charts(shape);
        // Tall ones first, in rows.
        let mut order: Vec<usize> = (0..charts.len()).collect();
        order.sort_by_key(|&i| std::cmp::Reverse(charts[i].dots.1));
        let (mut x, mut y, mut row) = (0, 0, 0);
        for i in order {
            let (w, h) = charts[i].dots;
            if x + w > WIDE {
                (x, y, row) = (0, y + row, 0);
            }
            charts[i].at = (x, y);
            x += w;
            row = row.max(h);
        }
        let high = (y + row).max(1).next_multiple_of(4);

        for c in &charts {
            for k in c.first..c.first + c.count {
                let p = shape.corner(k);
                let (a, b) = (p.dot(c.u) - c.low.0, p.dot(c.v) - c.low.1);
                let to = |a: f32, size: f32, dots: usize, at: usize| at as f32 + 0.5 + a / size.max(1e-4) * (dots - 1) as f32;
                shape.set_spot(
                    k,
                    to(a, c.size.0, c.dots.0, c.at.0) / WIDE as f32,
                    to(b, c.size.1, c.dots.1, c.at.1) / high as f32,
                );
            }
        }

        // Every row of every side is one piece of work.
        let work: Vec<(usize, usize)> = charts.iter().enumerate().flat_map(|(i, c)| (0..c.dots.1).map(move |r| (i, r))).collect();
        let next = AtomicUsize::new(0);
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
        // While you play, most of the computer stays free for the game.
        let threads = if quietly { (threads / 3).max(1) } else { threads };
        let charts = &charts;
        let done: Vec<(usize, Vec<Option<Vec4>>)> = std::thread::scope(|s| {
            let hands: Vec<_> = (0..threads)
                .map(|_| {
                    s.spawn(|| {
                        let mut out = vec![];
                        loop {
                            let i = next.fetch_add(1, Ordering::Relaxed);
                            let Some(&(c, r)) = work.get(i) else { return out };
                            out.push((i, self.row(&charts[c], r)));
                        }
                    })
                })
                .collect();
            hands.into_iter().flat_map(|h| h.join().expect("the light stopped halfway")).collect()
        });
        let mut rows: Vec<Vec<Option<Vec4>>> = vec![vec![]; work.len()];
        for (i, r) in done {
            rows[i] = r;
        }

        let mut out = vec![0u8; WIDE * high * 4];
        let mut from = 0;
        for c in charts {
            let mut grid: Vec<Option<Vec4>> = rows[from..from + c.dots.1].concat();
            from += c.dots.1;
            fill(&mut grid, c.dots.0, c.dots.1);
            for (i, d) in grid.iter().enumerate() {
                let o = ((c.at.1 + i / c.dots.0) * WIDE + c.at.0 + i % c.dots.0) * 4;
                let d = d.unwrap_or((self.night.below * 0.3).extend(0.0));
                for (k, v) in d.truncate().to_array().into_iter().enumerate() {
                    // Square roots keep the dark steps small. The shader squares them again.
                    out[o + k] = ((v / 4.0).clamp(0.0, 1.0).sqrt() * 255.0).round() as u8;
                }
                out[o + 3] = (d.w.clamp(0.0, 1.0) * 255.0) as u8;
            }
        }
        (high, out)
    }

    fn charts(&self, shape: &Shape) -> Vec<Chart> {
        let mut out = vec![];
        for &(first, count) in shape.sides() {
            let n = shape.normal_of(first);
            let u = if n.y.abs() > 0.99 { Vec3::X } else { Vec3::Y.cross(n).normalize_or(Vec3::X) };
            let v = n.cross(u);
            let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
            let mut mid = Vec3::ZERO;
            for k in first..first + count {
                let p = shape.corner(k);
                mid += p / count as f32;
                let (a, b) = (p.dot(u), p.dot(v));
                lo = (lo.0.min(a), lo.1.min(b));
                hi = (hi.0.max(a), hi.1.max(b));
            }
            let size = (hi.0 - lo.0, hi.1 - lo.1);
            let dots = |s: f32| ((s / self.night.detail).ceil() as usize + 1).clamp(2, WIDE);
            out.push(Chart { first, count, n, u, v, low: lo, size, dots: (dots(size.0), dots(size.1)), at: (0, 0), mid });
        }
        out
    }

    fn row(&self, c: &Chart, r: usize) -> Vec<Option<Vec4>> {
        let flat = c.mid.dot(c.n);
        // Points right on an edge would be inside whatever touches it.
        let on = |i: usize, dots: usize, low: f32, size: f32| {
            let e = (size * 0.25).min(0.05);
            low + (size * i as f32 / (dots - 1) as f32).clamp(e, size - e)
        };
        let b = on(r, c.dots.1, c.low.1, c.size.1);
        (0..c.dots.0)
            .map(|i| {
                let a = on(i, c.dots.0, c.low.0, c.size.0);
                let p = c.u * a + c.v * b + c.n * (flat + 0.03);
                self.solid.inside(p, Vec3::ZERO).is_none().then(|| self.dot(p, c.n))
            })
            .collect()
    }
}

/// Points inside other things take the light of their neighbours, so no dark lines appear where things touch.
fn fill(grid: &mut [Option<Vec4>], w: usize, h: usize) {
    for _ in 0..3 {
        let old = grid.to_vec();
        if old.iter().all(|d| d.is_some()) {
            return;
        }
        for i in 0..grid.len() {
            if old[i].is_some() {
                continue;
            }
            let (x, y) = ((i % w) as i32, (i / w) as i32);
            let (mut sum, mut n) = (Vec4::ZERO, 0.0);
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, 1), (-1, 1), (1, -1)] {
                let (x, y) = (x + dx, y + dy);
                if x >= 0 && y >= 0 && x < w as i32 && y < h as i32
                    && let Some(d) = old[y as usize * w + x as usize]
                {
                    sum += d;
                    n += 1.0;
                }
            }
            if n > 0.0 {
                grid[i] = Some(sum / n);
            }
        }
    }
}
