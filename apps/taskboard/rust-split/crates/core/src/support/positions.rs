/// Returns `ids` in order with `id` moved to `position`, or to the end when `position` is past
/// it. Each item's new position is its index in the result.
pub fn move_to(ids: &[i64], id: i64, position: usize) -> Vec<i64> {
    let mut ordered: Vec<i64> = ids.iter().copied().filter(|&other| other != id).collect();
    let index = position.min(ordered.len());

    ordered.insert(index, id);

    ordered
}

/// Returns `ids` without `id`, closing the gap it leaves.
pub fn remove(ids: &[i64], id: i64) -> Vec<i64> {
    ids.iter().copied().filter(|&other| other != id).collect()
}

#[cfg(test)]
mod tests;
