use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

pub const SIGNATURE_HEADER: &str = "X-Taskboard-Signature";

/// The signature header's value: `sha256=` and the hex HMAC-SHA256 of the exact body sent.
///
/// # Panics
///
/// Never in practice: HMAC accepts keys of any length.
pub fn signature(secret: &str, body: &[u8]) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC accepts keys of any length");

    mac.update(body);

    format!("sha256={}", hex::encode(mac.finalize().into_bytes()))
}

#[cfg(test)]
mod tests;
