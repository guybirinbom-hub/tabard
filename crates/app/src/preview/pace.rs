//! Learns what drawing costs, to choose pictures that are there in time.

/// Pictures with more pixels than this count as large.
const LARGE: f64 = 400_000.0;
/// Sizes to choose from: each this much shorter than the one before.
const STEP: f64 = 0.84;
/// Pictures are not made smaller than this, in pixels of the longer side.
const LEAST: u32 = 420;

/// Pixels and milliseconds of the last pictures of one kind.
#[derive(Default)]
struct Last(Vec<(f64, f64)>);

impl Last {
    fn add(&mut self, px: f64, ms: f64) {
        if self.0.len() == 3 {
            self.0.remove(0);
        }
        self.0.push((px, ms));
    }

    /// The middle one, so that a single hiccup changes nothing.
    fn usual(&self) -> Option<(f64, f64)> {
        let mut v = self.0.clone();
        v.sort_by(|a, b| (a.1 / a.0).total_cmp(&(b.1 / b.0)));
        v.get(v.len() / 2).copied()
    }
}

/// The cost of pictures of one kind, and the size at which they are drawn in a hurry.
#[derive(Default)]
pub struct Pace {
    small: Last,
    large: Last,
    /// Pictures in a row that took far more or less than was thought.
    surprises: u32,
    /// Steps below the full size, kept as long as it serves: whoever draws remembers pictures of
    /// one size.
    steps: i32,
}

impl Pace {
    pub fn learn(&mut self, px: f64, ms: f64) {
        let px = px.max(1.0);
        let off = ms.max(1.0) / self.guess(px).max(1.0);
        self.surprises = if (0.3..3.0).contains(&off) { 0 } else { self.surprises + 1 };
        if self.surprises == 2 {
            // Another design, or another style: what was learnt before is of no use.
            (self.small, self.large, self.surprises) = (Last::default(), Last::default(), 0);
        }
        if px > LARGE { self.large.add(px, ms) } else { self.small.add(px, ms) }
    }

    /// Milliseconds that a picture will take: something for the design, and something per pixel.
    pub fn guess(&self, px: f64) -> f64 {
        match (self.small.usual(), self.large.usual()) {
            (Some(a), Some(b)) => {
                let per = ((b.1 - a.1) / (b.0 - a.0)).max(0.0);
                let near = if px > LARGE { b } else { a };
                (near.1 + per * (px - near.0)).max(near.1 * (px / near.0).min(1.0) * 0.5)
            }
            (Some(a), None) | (None, Some(a)) => a.1 * (0.25 + 0.75 * px / a.0),
            (None, None) => 40.0 + px * if cfg!(target_arch = "wasm32") { 6e-4 } else { 2e-4 },
        }
    }

    /// Longer side of a picture that takes about `budget` milliseconds, at most `full`. `area`
    /// gives the pixels of a picture by its longer side.
    pub fn hurried(&mut self, budget: f64, full: u32, area: impl Fn(u32) -> f64) -> u32 {
        let least = LEAST.min(full);
        let size = |steps: i32| ((f64::from(full) * STEP.powi(steps)) as u32).max(least);
        let cost = |steps: i32| self.guess(area(size(steps)));
        let mut n = self.steps;
        if cost(n) > budget * 1.5 {
            while size(n) > least && cost(n) > budget {
                n += 1;
            }
        } else if n > 0 && cost(n) < budget * 0.5 {
            while n > 0 && cost(n - 1) < budget * 0.9 {
                n -= 1;
            }
        }
        self.steps = n;
        size(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Draws at the size it is told to and learns from it.
    fn settle(p: &mut Pace, cost: impl Fn(f64) -> f64) -> (u32, f64) {
        let area = |n: u32| f64::from(n) * f64::from(n);
        let mut long = 0;
        for _ in 0..12 {
            long = p.hurried(50.0, 1800, area);
            p.learn(area(long), cost(area(long)));
        }
        (long, cost(area(long)))
    }

    #[test]
    fn sizes_follow_the_budget() {
        let mut p = Pace::default();
        assert_eq!(settle(&mut p, |px| 2.0 + px * 5e-6).0, 1800);
        let (long, ms) = settle(&mut p, |px| 10.0 + px * 2e-4);
        assert!(long < 700 && (20.0..80.0).contains(&ms), "{long} px in {ms} ms");
        // Too much at any size: as small as pictures get.
        assert_eq!(settle(&mut p, |_| 300.0).0, LEAST);
        assert_eq!(settle(&mut p, |px| 2.0 + px * 5e-6).0, 1800);
    }

    #[test]
    fn one_hiccup_changes_nothing() {
        let mut p = Pace::default();
        let area = |n: u32| f64::from(n) * f64::from(n);
        settle(&mut p, |px| 10.0 + px * 5e-5);
        let usual = p.hurried(50.0, 1800, area);
        p.learn(area(usual), 900.0);
        assert_eq!(p.hurried(50.0, 1800, area), usual);
    }
}
