use laravel::time::Timestamp;

use super::{PREFIX, RANDOM_LENGTH, expires_at, generate, hash};

#[test]
fn hashes_are_sha256_in_lowercase_hex() {
    assert_eq!(
        hash("abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(hash("tb_secret").len(), 64);
}

#[test]
fn hashing_is_stable_and_tells_tokens_apart() {
    assert_eq!(hash("tb_one"), hash("tb_one"));
    assert_ne!(hash("tb_one"), hash("tb_two"));
}

#[test]
fn generated_tokens_carry_the_prefix_and_forty_alphanumerics() {
    let token = generate();
    let random = token.strip_prefix(PREFIX).expect("the token starts with the prefix");

    assert_eq!(random.len(), RANDOM_LENGTH);
    assert!(random.chars().all(|character| character.is_ascii_alphanumeric()));
}

#[test]
fn generated_tokens_differ() {
    assert_ne!(generate(), generate());
}

#[test]
fn tokens_expire_whole_days_after_they_are_created() {
    let now: Timestamp = "2026-12-02T09:30:15Z".parse().expect("a timestamp");

    assert_eq!(
        expires_at(now, Some(30)),
        Some("2027-01-01T09:30:15Z".parse().expect("a timestamp"))
    );
    assert_eq!(
        expires_at(now, Some(1)),
        Some("2026-12-03T09:30:15Z".parse().expect("a timestamp"))
    );
}

#[test]
fn tokens_without_a_lifetime_never_expire() {
    let now: Timestamp = "2026-12-02T09:30:15Z".parse().expect("a timestamp");

    assert_eq!(expires_at(now, None), None);
}
