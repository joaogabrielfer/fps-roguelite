//! Where the time of a picture goes while you really play. The benchmark plays by itself and skips half of
//! what the game does around it, so when only the game is slow, this says which half it is.

use std::time::Instant;

/// A picture that takes longer than this is one you feel.
const SLOW: f32 = 0.05;

pub struct Parts {
    last: Instant,
    /// This picture so far.
    now: Vec<(&'static str, f32)>,
    /// All of them.
    sums: Vec<(&'static str, f32)>,
    pictures: u32,
    /// The slow ones, by what took longest in them.
    slow: Vec<(&'static str, u32, f32)>,
}

impl Default for Parts {
    fn default() -> Self {
        Parts { last: Instant::now(), now: vec![], sums: vec![], pictures: 0, slow: vec![] }
    }
}

impl Parts {
    /// A picture begins. What wasn't kept is forgotten.
    pub fn begin(&mut self) {
        self.now.clear();
        self.last = Instant::now();
    }
    /// Everything since the last call was this.
    pub fn was(&mut self, name: &'static str) {
        let t = Instant::now();
        self.now.push((name, t.duration_since(self.last).as_secs_f32()));
        self.last = t;
    }
    /// The picture is done and counts.
    pub fn keep(&mut self) {
        self.pictures += 1;
        for (name, t) in &self.now {
            match self.sums.iter_mut().find(|s| s.0 == *name) {
                Some(s) => s.1 += t,
                None => self.sums.push((name, *t)),
            }
        }
        let whole: f32 = self.now.iter().map(|p| p.1).sum();
        if whole > SLOW
            && let Some((name, _)) = self.now.iter().max_by(|a, b| a.1.total_cmp(&b.1))
        {
            match self.slow.iter_mut().find(|s| s.0 == *name) {
                Some(s) => (s.1, s.2) = (s.1 + 1, s.2.max(whole)),
                None => self.slow.push((name, 1, whole)),
            }
        }
    }
    pub fn lines(&self) -> Vec<String> {
        if self.pictures == 0 {
            return vec![];
        }
        let ms = 1000.0 / self.pictures as f32;
        let whole: f32 = self.sums.iter().map(|s| s.1).sum();
        let each: Vec<String> = self.sums.iter().map(|(n, t)| format!("{n} {:.2}", t * ms)).collect();
        let mut all = vec![format!("while playing: {:.0} fps, a picture takes {:.1} ms: {}", self.pictures as f32 / whole.max(1e-6), whole * ms, each.join(", "))];
        all.extend(self.slow.iter().map(|(n, many, worst)| format!("{many} pictures of {} took over {:.0} ms because of {n}, the worst {:.0} ms", self.pictures, SLOW * 1000.0, worst * 1000.0)));
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_says_what_was_slow() {
        let mut p = Parts::default();
        p.now = vec![("rules", 0.001), ("files", 0.099)];
        p.keep();
        p.now = vec![("rules", 0.001), ("files", 0.0)];
        p.keep();
        let l = p.lines();
        assert!(l[0].contains("files 49.50") && l[0].contains("rules 1.00"), "{l:?}");
        assert!(l[1].starts_with("1 pictures of 2") && l[1].contains("files"), "{l:?}");
    }
}
