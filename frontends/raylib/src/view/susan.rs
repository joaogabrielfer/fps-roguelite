//! The Lazy Susan: a serving table with the shells standing on it instead of a cylinder. It never swings open. Every shot
//! turns it by one place and throws the empty shell off, and a reload spins it while new ones are put on it.

use super::*;

/// How far from the middle the shells stand, and how high the top of the table is.
const OUT: f32 = 0.0415;
const TOP: f32 = 0.0020;
/// Seconds a shell that was thrown off can be seen.
const FLIES: f32 = 0.55;

#[derive(Default)]
pub(super) struct Susan {
    /// How far the table is turned, and where it is going.
    turned: f32,
    goal: f32,
    /// Extra spins, for the start and the end of a reload.
    spins: f32,
    loaded: u32,
    /// Empty shells on their way down: how long already, and which way they went.
    thrown: Vec<(f32, f32)>,
}

impl Susan {
    pub fn step(&mut self, arms: &sim::weapon::Arms, most: u32, dt: f32) {
        self.thrown.iter_mut().for_each(|t| t.0 += dt);
        self.thrown.retain(|t| t.0 < FLIES);
        let place = TAU / most.max(1) as f32;
        let loads = arms.reloading > 0.0;
        for _ in arms.loaded..self.loaded.min(arms.loaded + 3) {
            // Off to the right and a bit up, where the table is just turning to.
            self.thrown.push((0.0, self.thrown.len() as f32 * 1.7));
        }
        self.loaded = arms.loaded;
        // The shell that goes off next stands at the barrel. While you load, the next free place is right in front of you.
        self.goal = if loads { -(arms.loaded as f32) * place } else { PI - (arms.loaded as f32 - 1.0) * place } + self.spins;
        self.turned = ease(self.turned, self.goal, if loads { 15.0 } else { 13.0 }, dt);
    }
    /// Once around.
    pub fn spin(&mut self) {
        self.spins += TAU;
    }
    pub fn turned(&self) -> f32 {
        self.turned
    }

    /// Where a shell stands on the table, from the middle of it.
    fn place(i: u32, most: u32) -> Vec3 {
        let a = i as f32 / most.max(1) as f32 * TAU;
        Vec3::new(a.sin() * OUT, TOP, a.cos() * OUT)
    }

    /// Every shell on the table, on it or on its way there, as the table has it. `fed` is how long ago the last one came.
    pub fn shells(&self, arms: &sim::weapon::Arms, most: u32, by_one: f32, fed: f32) -> Vec<Mat4> {
        let mut all: Vec<Mat4> = (0..arms.loaded)
            .map(|i| {
                // One that comes back by itself in the air drops onto it.
                let k = if i + 1 == arms.loaded && arms.reloading <= 0.0 { (fed / 0.16).clamp(0.0, 1.0) } else { 1.0 };
                Mat4::from_translation(Self::place(i, most) + Vec3::Y * 0.10 * (1.0 - k * k))
            })
            .collect();
        if arms.reloading > 0.0 && by_one > 0.0 && arms.loaded < most && arms.reloading < by_one * (most - arms.loaded) as f32 {
            // The next one, from your belt, and down onto the table when it counts.
            let k = 1.0 - (arms.reloading / by_one).fract();
            let k = ((k - 0.10) / 0.90).clamp(0.0, 1.0);
            let k = k * k * (3.0 - 2.0 * k);
            let to = Self::place(arms.loaded, most);
            // The table turns below it, but it comes from where you are.
            let back = Quat::from_rotation_y(-self.turned);
            let (from, over) = (back * Vec3::new(0.10, -0.24, 0.26), to + Vec3::Y * 0.075);
            let at = from.lerp(over, (k * 1.6).min(1.0)).lerp(to, ((k - 0.62) / 0.38).clamp(0.0, 1.0));
            let lean = Quat::from_rotation_x(1.1 * (1.0 - (k * 1.6).min(1.0)));
            all.push(Mat4::from_rotation_translation(back * lean, at));
        }
        all
    }

    /// The empty ones that were thrown off: where from the middle of the table, and how they tumble.
    pub fn empties(&self) -> impl Iterator<Item = (Vec3, Quat)> + '_ {
        self.thrown.iter().map(|&(t, odd)| {
            let way = Vec3::new(0.95 + 0.15 * odd.sin(), 0.0, 0.25 * odd.cos());
            let at = Vec3::new(OUT, 0.02, -0.01) + way * t + Vec3::Y * (0.75 * t - 3.4 * t * t);
            (at, Quat::from_axis_angle(Vec3::new(odd.cos(), 0.4, 1.0).normalize(), t * (13.0 + odd)))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_shell_stands_at_the_barrel_and_the_free_place_in_front_of_you() {
        let data = sim::Data::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))).unwrap();
        let mut arms = sim::weapon::Arms::new("revolver", &data);
        let mut s = Susan::default();
        let rests = |s: &mut Susan, arms: &sim::weapon::Arms| (0..240).for_each(|_| s.step(arms, 8, 1.0 / 120.0));
        rests(&mut s, &arms);
        for left in (1..=8).rev() {
            arms.loaded = left;
            rests(&mut s, &arms);
            let at = Quat::from_rotation_y(s.turned()) * Susan::place(left - 1, 8);
            assert!(at.z < -OUT * 0.99, "{left}: {at}");
            assert_eq!(s.shells(&arms, 8, 0.16, 9.0).len(), left as usize);
        }
        (arms.loaded, arms.reloading) = (3, 0.5);
        s.spin();
        rests(&mut s, &arms);
        let at = Quat::from_rotation_y(s.turned()) * Susan::place(3, 8);
        assert!(at.z > OUT * 0.99, "{at}");
        // Three on it and one on its way.
        assert_eq!(s.shells(&arms, 8, 0.16, 9.0).len(), 4);
        assert!(s.empties().count() == 0, "they are gone after a while");
    }
}
