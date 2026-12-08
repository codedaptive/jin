//! index_paths: the paths a path selector may name, as the text ccjin names paths by: the checked-out ones from git's
//! index (spec s8), then the ones not checked out.
//! No sibling unit test: the ZIT integration::select_by_cover_verb_tests covers it.
use super::declared::Declared;

/// The tracked paths of `d` that are checked out, `d.paths[..d.tracked]`, from git's index (spec s8), followed by every
/// path not checked out (`d.not_checked_out`, from `runners::absent_paths`: left out by the sparse patterns or deleted;
/// in a jj folder the left-out ones are the paths `@` holds outside the patterns and not on disk; when that listing
/// fails, the tracked paths missing from the disk, `declared_checks`). These are the paths a path selector may name
/// (spec s6, "a path git tracks").
pub(crate) fn index_paths(d: &Declared) -> Vec<String> {
    d.paths[..d.tracked].iter().chain(&d.not_checked_out).cloned().collect()
}
