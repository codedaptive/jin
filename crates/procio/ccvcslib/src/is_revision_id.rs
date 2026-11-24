//! `is_revision_id`: whether a string can be passed to git as an object id and nothing else.

/// A full or abbreviated git object id: 4 to 64 ASCII hex digits (SHA-1 is 40, SHA-256 is 64). Anything else
/// could reach git as an option or a revision expression.
pub(crate) fn is_revision_id(s: &str) -> bool {
    (4..=64).contains(&s.len()) && s.bytes().all(|c| c.is_ascii_hexdigit())
}
