//! Small shared helpers.

/// Registry entry describing one selectable kind (shape, division, charge…).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Info {
    /// Stable id stored in files: lowercase snake_case.
    pub id: &'static str,
    /// Label for people, sentence case: "Per bend sinister".
    pub name: &'static str,
    /// Group heading in pickers.
    pub group: &'static str,
}

impl Info {
    pub const fn new(id: &'static str, name: &'static str, group: &'static str) -> Info {
        Info { id, name, group }
    }
}

/// Finds an entry by id.
pub fn find<'a>(list: &'a [Info], id: &str) -> Option<&'a Info> {
    list.iter().find(|i| i.id == id)
}

/// Small deterministic random generator (SplitMix64): same seed, same design on every platform.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed ^ 0x9e37_79b9_7f4a_7c15)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// 0.0 ≤ x < 1.0
    pub fn f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.f64()
    }

    /// 0 ≤ x < n (0 when n is 0)
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 { 0 } else { (self.next_u64() % n as u64) as usize }
    }

    pub fn chance(&mut self, p: f64) -> bool {
        self.f64() < p
    }

    /// Panics on an empty slice.
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }

    /// Picks by weight; panics on an empty slice.
    pub fn weighted<'a, T>(&mut self, items: &'a [(f64, T)]) -> &'a T {
        let total: f64 = items.iter().map(|i| i.0).sum();
        let mut x = self.f64() * total;
        for (w, t) in items {
            x -= w;
            if x < 0.0 {
                return t;
            }
        }
        &items[items.len() - 1].1
    }
}
