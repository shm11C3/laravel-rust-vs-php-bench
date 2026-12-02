use std::collections::{HashMap, HashSet};

/// Whether making `task_id` wait for `blocked_by_id` would close a loop: whether `task_id` is
/// already reachable from `blocked_by_id` by following blockers, or they're the same task.
/// `edges` are `(task, blocked by)` pairs.
pub fn would_create_cycle(edges: &[(i64, i64)], task_id: i64, blocked_by_id: i64) -> bool {
    let mut blockers: HashMap<i64, Vec<i64>> = HashMap::new();

    for &(task, blocker) in edges {
        blockers.entry(task).or_default().push(blocker);
    }

    let mut pending = vec![blocked_by_id];
    let mut seen = HashSet::new();

    while let Some(current) = pending.pop() {
        if current == task_id {
            return true;
        }

        if seen.insert(current) {
            pending.extend(blockers.get(&current).into_iter().flatten());
        }
    }

    false
}

#[cfg(test)]
mod tests;
