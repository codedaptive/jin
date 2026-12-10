//! `word`: whether a part of a go line is one non-empty, space-free token.

/// Whether `part` is not empty and holds no space: a path, version or token as go prints it.
pub(crate) fn word(part: &str) -> bool {
    !part.is_empty() && !part.contains(' ')
}
