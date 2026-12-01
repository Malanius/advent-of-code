use std::collections::HashMap;
use std::hash::Hash;

/// Counts how many times each item occurs, like Python's `collections.Counter`.
///
/// Accepts anything iterable: `count_iter(&vec)` counts `&T`, `count_iter(vec)` counts `T`.
#[must_use]
pub fn count_iter<T: Eq + Hash>(items: impl IntoIterator<Item = T>) -> HashMap<T, usize> {
    let mut counts = HashMap::new();
    for item in items {
        *counts.entry(item).or_default() += 1;
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_each_item() {
        let counts = count_iter("abracadabra".chars());
        assert_eq!(counts[&'a'], 5);
        assert_eq!(counts[&'b'], 2);
        assert_eq!(counts[&'c'], 1);
        assert_eq!(counts.len(), 5);
    }

    #[test]
    fn borrows_from_a_collection() {
        let data = vec![1, 1, 2];
        let counts = count_iter(&data);
        assert_eq!(counts, HashMap::from([(&1, 2), (&2, 1)]));
    }
}
