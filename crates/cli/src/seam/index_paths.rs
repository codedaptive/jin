//! index_paths: every path in git's index, checked out or not, as the text ccjin names paths by.
//! No sibling unit test: the ZIT integration::select_by_cover_verb_tests covers it.
use super::declared::Declared;

/// The tracked paths of `d` that are checked out, `d.paths[..d.tracked]`, followed by every path
/// not checked out (`d.not_checked_out`: left out by the sparse patterns or deleted). These are
/// the paths a path selector may name (spec s6, "a path git tracks").
pub(crate) fn index_paths(d: &Declared) -> Vec<String> {
    d.paths[..d.tracked].iter().chain(&d.not_checked_out).cloned().collect()
}
