use laravel::time::{Timestamp, ToSpan};
use sha2::{Digest, Sha256};

/// Every plain-text token starts with this, so a leaked one is easy to recognize.
pub const PREFIX: &str = "tb_";

/// How many random characters follow the prefix.
pub const RANDOM_LENGTH: usize = 40;

/// A new plain-text token: the prefix and 40 random letters and digits.
pub fn generate() -> String {
    format!("{PREFIX}{}", laravel::str::random(RANDOM_LENGTH))
}

/// The SHA-256 of a plain-text token in lowercase hex, which is all the database keeps.
pub fn hash(plain_text: &str) -> String {
    hex::encode(Sha256::digest(plain_text.as_bytes()))
}

/// When a token created at `now` to last `days` days runs out, to the second; `None` lasts forever.
/// Days are 24 hours, as the app keeps time in UTC.
pub fn expires_at(now: Timestamp, days: Option<i64>) -> Option<Timestamp> {
    days.and_then(|days| now.checked_add((days * 24).hours()).ok())
}

#[cfg(test)]
mod tests;
