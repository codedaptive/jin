//! Matches a cover glob against a repository-relative path.

/// True when `pattern` matches the whole of `text`. `*` matches any run of characters except `/`, `?` one character
/// except `/`; every other character matches itself, so a wildcard never reaches across a folder boundary.
pub fn glob_matches(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    glob_chars(&pattern, &text)
}

fn glob_chars(pattern: &[char], text: &[char]) -> bool {
    match pattern.split_first() {
        None => text.is_empty(),
        Some(('*', rest)) => {
            let run = text.iter().take_while(|c| **c != '/').count();
            (0..=run).any(|skip| glob_chars(rest, &text[skip..]))
        }
        Some(('?', rest)) => text.first().is_some_and(|c| *c != '/') && glob_chars(rest, &text[1..]),
        Some((c, rest)) => text.first() == Some(c) && glob_chars(rest, &text[1..]),
    }
}

#[cfg(test)]
#[path = "glob_matches_tests.rs"]
mod glob_matches_tests;
