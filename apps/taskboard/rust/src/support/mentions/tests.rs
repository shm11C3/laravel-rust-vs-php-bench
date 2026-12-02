use super::{handles, mentioned};
use crate::models::UserRef;

fn member(id: i64, name: &str) -> UserRef {
    UserRef {
        id,
        name: name.to_owned(),
    }
}

#[test]
fn handles_are_read_after_each_at_sign() {
    let found: Vec<&str> = handles("Hi @ada, ping @grace.hopper and @bob-1!").collect();

    assert_eq!(found, ["ada", "grace.hopper", "bob-1"]);
}

#[test]
fn bare_and_doubled_at_signs_are_skipped() {
    let found: Vec<&str> = handles("@ @@ada mail@x.io @").collect();

    assert_eq!(found, ["ada", "x.io"]);
}

#[test]
fn names_match_without_spaces_and_ignoring_case() {
    let members = [member(1, "Ada Lovelace"), member(2, "Grace"), member(3, "Linus")];

    assert_eq!(mentioned("Thanks @adalovelace and @GRACE", &members, 9), [1, 2]);
}

#[test]
fn the_author_and_duplicates_are_left_out() {
    let members = [member(1, "Ada"), member(2, "Grace")];

    assert_eq!(mentioned("@grace @Grace @ada", &members, 1), [2]);
}

#[test]
fn handles_that_match_nobody_are_ignored() {
    let members = [member(1, "Ada")];

    assert_eq!(mentioned("@ada. and @nobody", &members, 5), [] as [i64; 0]);
    assert_eq!(mentioned("no mentions here", &members, 5), [] as [i64; 0]);
}

#[test]
fn every_member_sharing_a_handle_is_mentioned() {
    let members = [member(1, "Sam Lee"), member(2, "Samlee")];

    assert_eq!(mentioned("@samlee", &members, 3), [1, 2]);
}
