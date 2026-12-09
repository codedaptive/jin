//! `left_out_paths`: the paths the folder's sparse patterns leave out, whose content is read from the index or `@`.
//!
//! It starts git and jj, so it has no unit tests; tests/run_check/pattern_left_out_key.rs (git) and
//! tests/run_check/jj_left_out_key.rs (jj) prove it.

use std::collections::BTreeSet;
use std::path::Path;

use super::absence::Absence;
use super::absent_paths::absent_paths;

/// Each path of the folder at `repo_root` (the repository's top) that `absent_paths` reports `LeftOut`,
/// `/`-separated: the same `folder_absences` decision `read_folder_typed` keys by, so these are the paths whose entries
/// hold the index's (git) or `@`'s (jj) content, never the disk's. Its error is `absent_paths`'s.
pub(crate) fn left_out_paths(repo_root: &Path) -> Result<BTreeSet<String>, String> {
    Ok(absent_paths(repo_root)?
        .into_iter()
        .filter(|(_, absence)| *absence == Absence::LeftOut)
        .map(|(path, _)| path)
        .collect())
}
