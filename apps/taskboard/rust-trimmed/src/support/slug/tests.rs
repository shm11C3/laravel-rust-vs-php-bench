use super::{slugify, unique};

#[test]
fn names_are_lowercased_and_joined_with_dashes() {
    assert_eq!(slugify("Acme Inc", "org"), "acme-inc");
    assert_eq!(slugify("ACME", "org"), "acme");
}

#[test]
fn runs_of_other_characters_become_a_single_dash() {
    assert_eq!(slugify("Acme  &  Sons, Ltd.", "org"), "acme-sons-ltd");
    assert_eq!(slugify("web_team/2026", "org"), "web-team-2026");
}

#[test]
fn leading_and_trailing_dashes_are_trimmed() {
    assert_eq!(slugify("  --Acme--  ", "org"), "acme");
    assert_eq!(slugify("!Launch!", "org"), "launch");
}

#[test]
fn non_ascii_letters_are_treated_as_separators() {
    assert_eq!(slugify("Café Noir", "org"), "caf-noir");
    assert_eq!(slugify("開発チーム", "org"), "org");
}

#[test]
fn empty_names_fall_back() {
    assert_eq!(slugify("", "org"), "org");
    assert_eq!(slugify("---", "org"), "org");
}

#[test]
fn a_free_slug_is_kept() {
    assert_eq!(unique("acme", &[]), "acme");
    assert_eq!(unique("acme", &["acme-2".to_owned()]), "acme");
}

#[test]
fn a_taken_slug_gets_the_next_free_suffix() {
    let taken = ["acme".to_owned(), "acme-2".to_owned(), "acme-4".to_owned()];

    assert_eq!(unique("acme", &taken[..1]), "acme-2");
    assert_eq!(unique("acme", &taken), "acme-3");
}
