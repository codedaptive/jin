//! `is_jj_input`: whether an outside input is `.jj` or under one, by its path or by where its links lead (spec s8).
//!
//! It reads the disk (it resolves links), so it has no unit tests; tests/run_check/outside_state.rs proves it.

use std::path::Path;

use super::is_jj_path::is_jj_path;

/// Whether the input at `full`, under `repo_root`, is `.jj` or under one: by its path (below `repo_root` when it lies
/// under it, else anywhere in it), or once both are resolved (a link into a `.jj` included). Both paths are resolved
/// first, so resolving either failing is an error even when the path alone is jj's.
pub(crate) fn is_jj_input(full: &Path, repo_root: &Path) -> Result<bool, String> {
    let target = std::fs::canonicalize(full).map_err(|err| err.to_string())?;
    let root = std::fs::canonicalize(repo_root).map_err(|err| err.to_string())?;
    Ok(is_jj_path(full, repo_root) || is_jj_path(&target, &root))
}
