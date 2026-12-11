//! `workspace_member`: whether a folder under a yarn 1 workspace root is one of its workspaces.

/// Whether the folder at `relative` (forward slashes, no leading `./`) under a workspace root matches the root's
/// `patterns`, as yarn 1's micromatch call reads ordinary patterns: `**` as a whole segment matches zero or more
/// segments; within a segment `*` matches any run of characters and `?` one character; any other character is
/// literal. `*`, `?` and `**` never match a segment that starts with `.` (micromatch's dot rule). A pattern starting
/// `!` excludes what the rest matches. True when some other pattern matches and no `!` pattern does.
///
/// Braces, classes and extended globs are not read: a pattern holding `{`, `[` or `(` matches nothing.
pub(crate) fn workspace_member(patterns: &[String], relative: &str) -> bool {
    let path: Vec<&str> = relative.split('/').collect();
    let matches = |pattern: &str| {
        !pattern.contains(['{', '[', '(']) && segments_match(&pattern.split('/').collect::<Vec<_>>(), &path)
    };
    let excluded = patterns.iter().filter_map(|p| p.strip_prefix('!')).any(matches);
    !excluded && patterns.iter().filter(|p| !p.starts_with('!')).any(|p| matches(p))
}

/// Whether the pattern's segments match the path's, `**` standing for zero or more segments not starting with `.`.
fn segments_match(pattern: &[&str], path: &[&str]) -> bool {
    match (pattern.split_first(), path.split_first()) {
        (Some((&"**", rest)), _) => {
            segments_match(rest, path)
                || path.split_first().is_some_and(|(first, tail)| !first.starts_with('.') && segments_match(pattern, tail))
        }
        (Some((segment_pattern, rest)), Some((segment, tail))) => {
            segment_matches(segment_pattern, segment) && segments_match(rest, tail)
        }
        (None, None) => true,
        _ => false,
    }
}

/// Whether one segment matches: a segment starting with `.` matches only a pattern that starts with `.` too, since a
/// wildcard never stands for that dot.
fn segment_matches(pattern: &str, segment: &str) -> bool {
    if segment.starts_with('.') && !pattern.starts_with('.') {
        return false;
    }
    glob(&pattern.chars().collect::<Vec<_>>(), &segment.chars().collect::<Vec<_>>())
}

fn glob(pattern: &[char], text: &[char]) -> bool {
    match pattern.split_first() {
        None => text.is_empty(),
        Some(('*', rest)) => (0..=text.len()).any(|skip| glob(rest, &text[skip..])),
        Some(('?', rest)) => !text.is_empty() && glob(rest, &text[1..]),
        Some((c, rest)) => text.first() == Some(c) && glob(rest, &text[1..]),
    }
}
