/// Lowercases `name` and joins its ASCII letters and digits with single dashes, falling back to
/// `fallback` when nothing is left.
pub fn slugify(name: &str, fallback: &str) -> String {
    let mut slug = String::with_capacity(name.len());

    for character in name.chars().flat_map(char::to_lowercase) {
        if character.is_ascii_alphanumeric() {
            slug.push(character);
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }

    let slug = slug.trim_end_matches('-');

    if slug.is_empty() {
        fallback.to_owned()
    } else {
        slug.to_owned()
    }
}

/// Returns `base`, or the first of `base-2`, `base-3`, ... that isn't already taken.
pub fn unique(base: &str, taken: &[String]) -> String {
    let is_taken = |candidate: &str| taken.iter().any(|slug| slug == candidate);

    if !is_taken(base) {
        return base.to_owned();
    }

    let mut suffix = 2;

    loop {
        let candidate = format!("{base}-{suffix}");

        if !is_taken(&candidate) {
            return candidate;
        }

        suffix += 1;
    }
}

#[cfg(test)]
mod tests;
