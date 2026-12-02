//! index_paths: every path in git's index, checked out or not, as the text ccjin names paths by.
//! No sibling unit test: it runs git. The ZIT integration::select_by_cover_verb_tests covers it.
use super::not_checked_out_paths::not_checked_out_paths;
use super::{declared::Declared, SeamError};

/// The tracked paths of `d` that are checked out, `d.paths[..d.tracked]`, followed by every path in git's index that
/// is not (`not_checked_out_paths`): skip-worktree, outside a sparse folder's cone, or deleted from the disk. These are
/// the paths a path selector may name (spec s6, "a path git tracks").
pub(crate) fn index_paths(d: &Declared) -> Result<Vec<String>, SeamError> {
    let mut paths = d.paths[..d.tracked].to_vec();
    paths.extend(not_checked_out_paths(&d.top)?);
    Ok(paths)
}
