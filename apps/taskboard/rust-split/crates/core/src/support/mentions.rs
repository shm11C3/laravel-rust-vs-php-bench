use std::collections::BTreeSet;

use crate::models::UserRef;

/// The members a comment mentions with `@name`, where a name matches a member's name with its
/// whitespace removed, ignoring case. The author is never mentioned, and each member appears once.
pub fn mentioned(body: &str, members: &[UserRef], author_id: i64) -> Vec<i64> {
    let handles: BTreeSet<String> = handles(body).map(str::to_lowercase).collect();

    if handles.is_empty() {
        return Vec::new();
    }

    let ids: BTreeSet<i64> = members
        .iter()
        .filter(|member| member.id != author_id && handles.contains(&handle_of(&member.name)))
        .map(|member| member.id)
        .collect();

    ids.into_iter().collect()
}

/// Every `@handle` in the text, matching `@([A-Za-z0-9_.\-]+)`.
pub fn handles(body: &str) -> impl Iterator<Item = &str> {
    body.split('@').skip(1).filter_map(|rest| {
        let end = rest.find(|c: char| !is_handle_char(c)).unwrap_or(rest.len());

        (end > 0).then(|| &rest[..end])
    })
}

fn handle_of(name: &str) -> String {
    name.chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_lowercase()
}

fn is_handle_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-')
}

#[cfg(test)]
mod tests;
