/// Whether an `ignore` pattern matches a repo-relative path.
///
/// A pattern with no `/` matches the last path component; a pattern with `/` matches the whole path. A pattern
/// ending in `/` names a folder and matches it and everything under it: its folder part, read by the same two
/// rules, matches any one component (no `/`) or the path from its top down to a component boundary (with `/`).
/// `*` matches any run of characters except `/`, `?` one character except `/`.
pub fn ignore_matches(pattern: &str, path: &str) -> bool {
    match pattern.strip_suffix('/') {
        Some(folder) if folder.contains('/') => folder_prefixes(path).any(|prefix| glob(folder, prefix)),
        Some(folder) => path.split('/').any(|component| glob(folder, component)),
        None if pattern.contains('/') => glob(pattern, path),
        None => path.rsplit('/').next().is_some_and(|last| glob(pattern, last)),
    }
}

/// The path cut after each of its components: `a`, `a/b`, `a/b/c` for `a/b/c`.
fn folder_prefixes(path: &str) -> impl Iterator<Item = &str> {
    path.match_indices('/').map(|(at, _)| &path[..at]).chain(std::iter::once(path))
}

fn glob(pattern: &str, text: &str) -> bool {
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
