//! `hash_after`: a run's after-read of its folder, hashed over the package paths the run had before it started.
//!
//! It starts git and reads real files, so it has no unit tests; tests/run_check proves it.

use std::path::Path;

use checks::Check;
use receipts::CoverEntry;

use crate::cover::{covered_hash_over, read_folder};

/// A fresh `read_folder` of `root` (untracked files included), hashed by `covered_hash_over` over `package`, the paths
/// the run had before it started, given by the caller with its before read or resolved from it (the package folders
/// and the top-of-repository files as listed then): a new file inside a package folder, or an edit to a listed
/// manifest, changes the hash; a new `jin.toml`, the check's results file or an ignored file does not, nor does a new
/// top-of-repository file outside every package folder (spec s8 item 3). Gives the hash and every entry the read
/// found, so the caller can name what changed. The error is the folder read's.
pub(crate) fn hash_after(root: &Path, check: &Check, package: &[String]) -> Result<(String, Vec<CoverEntry>), String> {
    let folder = read_folder(root)?;
    Ok((covered_hash_over(&folder.entries, check, package), folder.entries))
}
