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

/// Identifies content: equal digests mean equal content for all practical purposes. The same on
/// every platform. Not a defence against somebody who looks for collisions.
#[derive(Clone)]
pub struct Digest {
    lanes: [u64; 4],
    block: [u8; 32],
    len: u64,
}

const P1: u64 = 0x9e37_79b1_85eb_ca87;
const P2: u64 = 0xc2b2_ae3d_27d4_eb4f;
const P3: u64 = 0x1656_67b1_9e37_79f9;

impl Default for Digest {
    fn default() -> Self {
        Digest { lanes: [P1.wrapping_add(P2), P2, P3, P1.wrapping_neg()], block: [0; 32], len: 0 }
    }
}

impl Digest {
    pub fn new() -> Digest {
        Digest::default()
    }

    /// Digest of some text.
    pub fn of(s: &str) -> u128 {
        let mut d = Digest::new();
        d.write(s.as_bytes());
        d.end()
    }

    #[inline]
    fn mix(lanes: &mut [u64; 4], block: &[u8; 32]) {
        for (l, w) in lanes.iter_mut().zip(block.chunks_exact(8)) {
            let w = u64::from_le_bytes([w[0], w[1], w[2], w[3], w[4], w[5], w[6], w[7]]);
            *l = l.wrapping_add(w.wrapping_mul(P2)).rotate_left(31).wrapping_mul(P1);
        }
    }

    /// Adds bytes. How they are divided over calls makes no difference.
    pub fn write(&mut self, mut b: &[u8]) {
        let held = (self.len % 32) as usize;
        self.len += b.len() as u64;
        if held > 0 {
            let n = b.len().min(32 - held);
            self.block[held..held + n].copy_from_slice(&b[..n]);
            b = &b[n..];
            if held + n < 32 {
                return;
            }
            Digest::mix(&mut self.lanes, &self.block);
        }
        let mut blocks = b.chunks_exact(32);
        for block in &mut blocks {
            Digest::mix(&mut self.lanes, block.try_into().unwrap());
        }
        let rest = blocks.remainder();
        self.block[..rest.len()].copy_from_slice(rest);
    }

    /// Adds text in such a way that neighbouring pieces of text cannot be confused.
    pub fn text(&mut self, s: &str) {
        self.number(s.len() as u64);
        self.write(s.as_bytes());
    }

    pub fn number(&mut self, n: u64) {
        self.write(&n.to_le_bytes());
    }

    pub fn float(&mut self, v: f64) {
        self.number(v.to_bits());
    }

    /// Adds anything that can be stored in a file.
    pub fn stored(&mut self, v: &impl serde::Serialize) {
        // Writing into a digest cannot fail; what cannot be stored has no content to tell apart.
        if let Err(e) = serde_json::to_writer(&mut *self, v) {
            self.text(&e.to_string());
        }
        self.number(0xff);
    }

    pub fn end(mut self) -> u128 {
        let held = (self.len % 32) as usize;
        self.block[held..].fill(0);
        Digest::mix(&mut self.lanes, &self.block);
        let settle = |mut h: u64| {
            h = (h ^ (h >> 33)).wrapping_mul(P2);
            h = (h ^ (h >> 29)).wrapping_mul(P3);
            h ^ (h >> 32)
        };
        let [a, b, c, d] = self.lanes;
        let one = settle(a.rotate_left(1).wrapping_add(b.rotate_left(7)).wrapping_add(c.rotate_left(12)).wrapping_add(d.rotate_left(18)) ^ self.len);
        let two = settle(settle(a ^ P3).wrapping_mul(P1).wrapping_add(settle(b)).wrapping_mul(P1).wrapping_add(settle(c)).wrapping_mul(P1).wrapping_add(settle(d)));
        (one as u128) << 64 | two as u128
    }
}

impl std::io::Write for Digest {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        Digest::write(self, b);
        Ok(b.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digests_tell_content_apart() {
        let text: String = (0..500).map(|i| char::from(b' ' + (i * 7 % 90) as u8)).collect();
        let mut seen = std::collections::HashSet::new();
        for n in 0..text.len() {
            // In one go and in uneven pieces.
            let whole = Digest::of(&text[..n]);
            let mut d = Digest::new();
            let mut rest = &text.as_bytes()[..n];
            while !rest.is_empty() {
                let (a, b) = rest.split_at((1 + rest.len() % 45).min(rest.len()));
                d.write(a);
                rest = b;
            }
            assert_eq!(d.end(), whole);
            assert!(seen.insert(whole) && seen.insert(Digest::of(&text[..n].replacen('A', "B", 1))) || !text[..n].contains('A'));
        }
        let pair = |a: &str, b: &str| {
            let mut d = Digest::new();
            d.text(a);
            d.text(b);
            d.end()
        };
        assert_ne!(pair("ab", "c"), pair("a", "bc"));
    }
}
