/// Whether a plan allowing `limit` (`None` for no limit) has room for one more after `used`.
pub fn allows(limit: Option<u64>, used: u64) -> bool {
    limit.is_none_or(|limit| used < limit)
}

#[cfg(test)]
mod tests;
