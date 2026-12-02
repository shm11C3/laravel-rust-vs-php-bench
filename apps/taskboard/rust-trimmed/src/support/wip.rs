/// Whether a column with `wip_limit` can take another task while it already holds `open_tasks`
/// unfinished ones. A column without a limit always can.
pub fn admits(wip_limit: Option<i32>, open_tasks: u64) -> bool {
    match wip_limit {
        None => true,
        Some(limit) => u64::try_from(limit).is_ok_and(|limit| open_tasks < limit),
    }
}

#[cfg(test)]
mod tests;
