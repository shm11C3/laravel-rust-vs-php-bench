/// How many characters an excerpt keeps on each side of the match.
pub const EXCERPT_RADIUS: usize = 40;

/// How long, in characters, a query may be and still be searched for.
pub const QUERY_LENGTH: std::ops::RangeInclusive<usize> = 2..=100;

/// The trimmed query, when it's long enough to search for and not too long. Shorter and longer
/// queries find nothing.
pub fn searchable(q: &str) -> Option<&str> {
    let q = q.trim();

    QUERY_LENGTH.contains(&q.chars().count()).then_some(q)
}

/// A task key such as `WEB-12`, read from a search query.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskKey {
    pub project_key: String,
    pub number: i32,
}

impl TaskKey {
    /// Reads a key case-insensitively: two to six letters, a dash, and up to nine digits. The
    /// project key comes back in upper case.
    pub fn parse(value: &str) -> Option<Self> {
        let (project_key, number) = value.trim().split_once('-')?;

        let key_fits = (2..=6).contains(&project_key.len()) && project_key.chars().all(|c| c.is_ascii_alphabetic());
        let number_fits = (1..=9).contains(&number.len()) && number.chars().all(|c| c.is_ascii_digit());

        if !key_fits || !number_fits {
            return None;
        }

        Some(Self {
            project_key: project_key.to_ascii_uppercase(),
            number: number.parse().ok()?,
        })
    }
}

/// Up to `radius` characters on each side of the first case-insensitive match of `term`, without
/// ellipses. When the term isn't found, the excerpt starts at the beginning of the text.
pub fn excerpt(text: &str, term: &str, radius: usize) -> String {
    let text: Vec<char> = text.chars().collect();
    let term: Vec<char> = term.chars().collect();

    let Some(position) = find_ignoring_case(&text, &term) else {
        return text.iter().take(radius * 2 + term.len()).collect();
    };

    let start = position.saturating_sub(radius);
    let end = (position + term.len() + radius).min(text.len());

    text[start..end].iter().collect()
}

/// The character index of the first case-insensitive match of `term` in `text`.
fn find_ignoring_case(text: &[char], term: &[char]) -> Option<usize> {
    if term.is_empty() || term.len() > text.len() {
        return None;
    }

    (0..=text.len() - term.len()).find(|&start| {
        text[start..start + term.len()]
            .iter()
            .zip(term)
            .all(|(a, b)| a.to_lowercase().eq(b.to_lowercase()))
    })
}

#[cfg(test)]
mod tests;
