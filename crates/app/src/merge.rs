//! Puts together what two windows, or two tabs, have made of the same list.

/// `base` is what both started from. What only one of them has added, changed or thrown away stays
/// so. Where both have changed something, `ours` counts, and nothing changed is thrown away.
pub fn lists<T: Clone + PartialEq>(base: &[T], ours: &[T], theirs: &[T], key: impl Fn(&T) -> &str) -> Vec<T> {
    // Theirs as it is, order included, or two tabs would answer each other for ever.
    if ours == base {
        return theirs.to_vec();
    }
    let find = |list: &[T], item: &T| list.iter().find(|i| key(i) == key(item)).cloned();
    let mut all: Vec<T> = ours.iter().filter_map(|o| if find(base, o).as_ref() == Some(o) { find(theirs, o) } else { Some(o.clone()) }).collect();
    all.extend(theirs.iter().filter(|t| find(ours, t).is_none() && find(base, t).as_ref() != Some(*t)).cloned());
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_sides_count() {
        let merge = |base: &[&'static str], ours: &[&'static str], theirs: &[&'static str]| lists(base, ours, theirs, |s| &s[..1]).join(" ");
        assert_eq!(merge(&["a"], &["b", "a"], &["c", "a"]), "b a c");
        // Thrown away here, and over there.
        assert_eq!(merge(&["a", "b", "c"], &["b", "c"], &["a", "b"]), "b");
        // Changed on one side, on both, and changed here but gone over there.
        assert_eq!(merge(&["a", "b", "c", "d"], &["a", "b", "c2", "d2"], &["a1", "b", "c1"]), "a1 b c2 d2");
        // Changed over there and gone here.
        assert_eq!(merge(&["a", "b"], &["b"], &["a1", "b"]), "b a1");
        assert_eq!(merge(&["a", "b"], &["a", "b"], &["b", "a"]), "b a");
    }
}
