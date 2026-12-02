/// Whether a plan allowing `limit` (`None` for no limit) has room for one more after `used`.
pub fn allows(limit: Option<u64>, used: u64) -> bool {
    limit.is_none_or(|limit| used < limit)
}

/// Whether `used` goes past `limit`, as it can after an organization moves to a smaller plan.
pub fn exceeds(limit: Option<u64>, used: u64) -> bool {
    limit.is_some_and(|limit| used > limit)
}

/// `used` against `limit`, such as `4 / 3`, or `4 / unlimited`.
pub fn describe(limit: Option<u64>, used: u64) -> String {
    match limit {
        Some(limit) => format!("{used} / {limit}"),
        None => format!("{used} / unlimited"),
    }
}

#[cfg(test)]
mod tests;
