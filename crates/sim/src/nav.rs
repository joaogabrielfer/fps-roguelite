//! How enemies find their way: a grid over the map, and how far each spot is from you.

use crate::collide::Solid;
use glam::Vec3;
use std::collections::VecDeque;

const CELL: f32 = 1.0;
/// Nobody is sent higher than this. Keeps the tops of houses out.
const TOP: f32 = 9.0;

/// Every place on a map where somebody can stand. A spot under a roof and one on top are two places.
#[derive(Debug, Default)]
pub struct Nav {
    low: Vec3,
    wide: usize,
    deep: usize,
    /// Where the places of each cell start in `y`. One longer than there are cells.
    first: Vec<u32>,
    y: Vec<f32>,
    /// The cell of each place.
    cell_of: Vec<u32>,
    /// How far up it is free above each place.
    free: Vec<f32>,
    /// Anyone gets there by walking and normal jumps.
    easy: Vec<bool>,
}

/// A normal jump, with nothing to spare.
const JUMP: f32 = 1.45;

/// Steps from each place to where you are.
#[derive(Clone, Debug, Default)]
pub struct Field {
    steps: Vec<u16>,
    pub goal: Option<usize>,
}

impl Field {
    /// A field from another map just knows no way.
    pub(crate) fn at(&self, place: usize) -> u16 {
        self.steps.get(place).copied().unwrap_or(u16::MAX)
    }
}

impl Nav {
    pub fn new(solid: &Solid) -> Nav {
        let seen = || solid.brushes.iter().filter(|b| b.visible && b.max.y < TOP);
        let low = seen().fold(Vec3::INFINITY, |a, b| a.min(b.min));
        let high = seen().fold(Vec3::NEG_INFINITY, |a, b| a.max(b.max));
        if !low.is_finite() || !high.is_finite() {
            return Nav { first: vec![0], ..Default::default() };
        }
        let (wide, deep) = (((high.x - low.x) / CELL).ceil() as usize, ((high.z - low.z) / CELL).ceil() as usize);
        let mut nav = Nav { low, wide, deep, first: vec![0], y: vec![], cell_of: vec![], free: vec![], easy: vec![] };
        for i in 0..wide * deep {
            let (x, z) = nav.middle(i);
            let mut tops: Vec<f32> = solid.brushes.iter().filter_map(|b| b.top(x, z)).filter(|y| *y < TOP).collect();
            tops.sort_by(f32::total_cmp);
            tops.dedup_by(|a, b| (*a - *b).abs() < 0.1);
            // Room for a person.
            let half = Vec3::new(0.4, 0.8, 0.4);
            for y in tops {
                let at = Vec3::new(x, y + 0.45 + half.y, z);
                // Doors count as open: then the ways out are always known.
                if solid.inside(at, half).is_none_or(|b| crate::map::is_door(&solid.brushes[b])) {
                    nav.y.push(y);
                    nav.cell_of.push(i as u32);
                    nav.free.push(solid.trace(at, Vec3::Y * TOP, half).t * TOP);
                }
            }
            nav.first.push(nav.y.len() as u32);
        }
        nav
    }

    /// Finds out where you get to from here without any tricks: on foot, over stairs, and up a block at a time.
    pub fn learn(&mut self, from: Vec3) {
        self.easy = vec![false; self.y.len()];
        let mut todo: Vec<usize> = self.under(from).into_iter().collect();
        todo.iter().for_each(|p| self.easy[*p] = true);
        while let Some(p) = todo.pop() {
            for n in self.around(self.cell_of[p] as usize).into_iter().take(4).flatten() {
                for q in self.places(n) {
                    if !self.easy[q] && self.links(p, q, JUMP) {
                        self.easy[q] = true;
                        todo.push(q);
                    }
                }
            }
        }
    }
    /// Whether anyone gets there without tricks. Unknown places count as easy.
    pub fn easy(&self, at: Vec3) -> bool {
        self.under(at).is_none_or(|p| self.easy.get(p).copied().unwrap_or(true))
    }
    /// The middle of every place somebody can stand on.
    pub fn everywhere(&self) -> impl Iterator<Item = Vec3> + '_ {
        (0..self.y.len()).map(|p| {
            let (x, z) = self.middle(self.cell_of[p] as usize);
            Vec3::new(x, self.y[p], z)
        })
    }
    /// Somebody stands well above you, where only a big jump would get you.
    pub fn out_of_reach(&self, them: Vec3, you: Vec3) -> bool {
        them.y > you.y + 1.6 && !self.easy(them)
    }

    fn middle(&self, cell: usize) -> (f32, f32) {
        let (i, j) = (cell % self.wide, cell / self.wide);
        (self.low.x + (i as f32 + 0.5) * CELL, self.low.z + (j as f32 + 0.5) * CELL)
    }
    fn cell(&self, at: Vec3) -> Option<usize> {
        let (x, z) = ((at.x - self.low.x) / CELL, (at.z - self.low.z) / CELL);
        (x >= 0.0 && z >= 0.0 && (x as usize) < self.wide && (z as usize) < self.deep)
            .then(|| z as usize * self.wide + x as usize)
    }
    fn places(&self, cell: usize) -> std::ops::Range<usize> {
        self.first[cell] as usize..self.first[cell + 1] as usize
    }
    /// The highest place at or below somebody's feet. Next to something, that can be in the cell beside.
    pub fn under(&self, at: Vec3) -> Option<usize> {
        let c = self.cell(at)?;
        self.places(c).rev().find(|p| self.y[*p] <= at.y + 0.6).or_else(|| {
            let near = |c: usize| {
                let (x, z) = self.middle(c);
                (x - at.x).powi(2) + (z - at.z).powi(2)
            };
            let fits = |p: &usize| self.y[*p] <= at.y + 0.6 && self.y[*p] > at.y - 2.5;
            let around = self.around(c).into_iter().flatten();
            around.filter_map(|n| self.places(n).rev().find(fits).map(|p| (near(n), p))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|n| n.1)
        })
    }
    /// Someone at `low` can jump to `high`, or drop to it, without a roof in the way.
    fn links(&self, low: usize, high: usize, up: f32) -> bool {
        let rise = self.y[high] - self.y[low];
        rise <= up && if rise < -1.6 { self.free[high] >= -rise } else { rise < 0.55 || self.free[low] >= rise }
    }
    /// The middle of the spot somebody stands on.
    pub fn centre(&self, at: Vec3) -> Option<Vec3> {
        let p = self.under(at)?;
        let (x, z) = self.middle(self.cell_of[p] as usize);
        Some(Vec3::new(x, self.y[p], z))
    }

    /// `up` is how high the ones walking can jump.
    pub fn field(&self, goal: Option<usize>, up: f32) -> Field {
        let mut f = Field { steps: vec![u16::MAX; self.y.len()], goal };
        let Some(goal) = goal else { return f };
        f.steps[goal] = 0;
        let mut todo = VecDeque::from([goal]);
        while let Some(p) = todo.pop_front() {
            let c = self.cell_of[p] as usize;
            for n in self.around(c).into_iter().take(4).flatten() {
                for q in self.places(n) {
                    if f.steps[q] == u16::MAX && self.links(q, p, up) {
                        f.steps[q] = f.steps[p] + 1;
                        todo.push_back(q);
                    }
                }
            }
        }
        f
    }

    /// The eight cells around one, straight ones first.
    fn around(&self, c: usize) -> [Option<usize>; 8] {
        let (i, j) = ((c % self.wide) as i32, (c / self.wide) as i32);
        [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)].map(|(a, b)| {
            let (x, z) = (i + a, j + b);
            (x >= 0 && z >= 0 && x < self.wide as i32 && z < self.deep as i32).then(|| z as usize * self.wide + x as usize)
        })
    }

    /// Where to walk next, or nothing if there is no way.
    pub fn next(&self, f: &Field, at: Vec3, up: f32) -> Option<Vec3> {
        let here = self.under(at)?;
        let c = self.cell_of[here] as usize;
        let mut best = (f.at(here), None);
        let around = self.around(c);
        for (k, n) in around.into_iter().enumerate() {
            let Some(n) = n else { continue };
            for q in self.places(n) {
                let climb = self.y[q] - self.y[here];
                // Corners are only cut on flat ground.
                if f.at(q) < best.0 && self.links(here, q, up) && (k < 4 || climb.abs() < 0.3 && self.open(c, n, self.y[here])) {
                    let (x, z) = self.middle(n);
                    best = (f.at(q), Some(Vec3::new(x, self.y[q], z)));
                }
            }
        }
        best.1
    }

    /// There is ground all along the straight way from one to the other, without a hole or an edge.
    pub fn floor(&self, from: Vec3, to: Vec3) -> bool {
        let n = (from.distance(to) / (CELL * 0.5)).ceil().max(1.0);
        (1..n as usize).all(|i| {
            let at = from.lerp(to, i as f32 / n);
            self.cell(at).is_some_and(|c| self.places(c).any(|p| (self.y[p] - at.y).abs() < 0.9))
        })
    }

    /// Both cells next to a diagonal step are as flat as the way itself.
    fn open(&self, a: usize, b: usize, y: f32) -> bool {
        let (ai, aj, bi, bj) = (a % self.wide, a / self.wide, b % self.wide, b / self.wide);
        [aj * self.wide + bi, bj * self.wide + ai].iter().all(|c| self.places(*c).any(|p| (self.y[p] - y).abs() < 0.3))
    }

    /// How many steps away a spot is.
    pub fn far(&self, f: &Field, at: Vec3) -> Option<u16> {
        self.under(at).map(|p| f.at(p)).filter(|s| *s != u16::MAX)
    }
}
