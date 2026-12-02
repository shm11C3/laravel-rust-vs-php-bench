use super::signature;

#[test]
fn bodies_are_signed_with_hmac_sha256() {
    // RFC 4231, test case 2.
    assert_eq!(
        signature("Jefe", b"what do ya want for nothing?"),
        "sha256=5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
    );
}

#[test]
fn the_signature_changes_with_the_secret_and_the_body() {
    let body = br#"{"event":"task.created"}"#;

    assert_ne!(signature("one", body), signature("two", body));
    assert_ne!(signature("one", body), signature("one", br#"{"event":"task.moved"}"#));
    assert_eq!(signature("one", body), signature("one", body));
}
