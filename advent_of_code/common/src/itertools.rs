use std::collections::HashMap;

pub fn count_iter<T: Eq + std::hash::Hash + Clone>(
    iter: impl Iterator<Item = T>,
) -> HashMap<T, usize> {
    let mut counts = HashMap::new();
    for item in iter {
        *counts.entry(item).or_insert(0) += 1;
    }
    counts
}
