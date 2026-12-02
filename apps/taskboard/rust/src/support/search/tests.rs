use super::{EXCERPT_RADIUS, TaskKey, excerpt, searchable};

#[test]
fn keys_parse_case_insensitively() {
    assert_eq!(
        TaskKey::parse("web-12"),
        Some(TaskKey {
            project_key: "WEB".to_owned(),
            number: 12
        })
    );
    assert_eq!(TaskKey::parse("  OPS-7 ").map(|key| key.number), Some(7));
}

#[test]
fn keys_need_two_to_six_letters() {
    assert_eq!(TaskKey::parse("AB-1").map(|key| key.project_key), Some("AB".to_owned()));
    assert_eq!(
        TaskKey::parse("ABCDEF-1").map(|key| key.project_key),
        Some("ABCDEF".to_owned())
    );
    assert_eq!(TaskKey::parse("A-1"), None);
    assert_eq!(TaskKey::parse("ABCDEFG-1"), None);
    assert_eq!(TaskKey::parse("W3B-1"), None);
}

#[test]
fn keys_need_a_number() {
    assert_eq!(TaskKey::parse("WEB-"), None);
    assert_eq!(TaskKey::parse("WEB-1a"), None);
    assert_eq!(TaskKey::parse("WEB 12"), None);
    assert_eq!(TaskKey::parse("WEB-1234567890"), None);
    assert_eq!(TaskKey::parse("fix the WEB-12 bug"), None);
}

#[test]
fn excerpts_keep_forty_characters_around_the_match() {
    let text = format!("{}needle{}", "a".repeat(50), "b".repeat(50));

    assert_eq!(
        excerpt(&text, "needle", EXCERPT_RADIUS),
        format!("{}needle{}", "a".repeat(40), "b".repeat(40))
    );
}

#[test]
fn excerpts_stop_at_the_ends_of_the_text() {
    assert_eq!(
        excerpt("short needle text", "needle", EXCERPT_RADIUS),
        "short needle text"
    );
}

#[test]
fn excerpts_match_case_insensitively_and_keep_the_original_case() {
    assert_eq!(excerpt("Deploy the API today", "api", 4), "the API tod");
}

#[test]
fn excerpts_count_characters_rather_than_bytes() {
    assert_eq!(excerpt("ありがとう、検索ありがとう", "検索", 2), "う、検索あり");
}

#[test]
fn without_a_match_the_excerpt_starts_at_the_beginning() {
    let text = "x".repeat(200);

    assert_eq!(excerpt(&text, "abc", EXCERPT_RADIUS).len(), 83);
    assert_eq!(excerpt("tiny", "abc", EXCERPT_RADIUS), "tiny");
}

#[test]
fn queries_are_trimmed_before_their_length_is_checked() {
    assert_eq!(searchable("  bug  "), Some("bug"));
    assert_eq!(searchable(" a "), None);
    assert_eq!(searchable(""), None);
}

#[test]
fn queries_must_be_two_to_a_hundred_characters() {
    assert_eq!(searchable("ab"), Some("ab"));
    assert_eq!(searchable(&"x".repeat(100)).map(str::len), Some(100));
    assert_eq!(searchable(&"x".repeat(101)), None);
}

#[test]
fn query_lengths_count_characters_rather_than_bytes() {
    assert_eq!(searchable("検索"), Some("検索"));
    assert_eq!(searchable(&"検".repeat(101)), None);
}
