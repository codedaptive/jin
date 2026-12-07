//! `hash_after`: a run's after-read of its folder, hashed with its package cover resolved over the manifests read
//! before the run.
//!
//! It starts git and reads real files, so it has no unit tests; tests/run_check proves it.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;

use checks::Check;

use crate::cover::{covered_hash_over, package_paths, read_folder, EntriesReader, HoldingReader};

/// A fresh `read_folder` of `root` (untracked files included), hashed by `covered_hash_over` with the package cover
/// resolved again over that read through `held`, the manifests the resolution before the run read: the package
/// folders follow the manifests as they were before the run, so a run that edits its own manifest changes the hash,
/// not the folders it covers; the top-level files and every entry come from the read after it, so a top-level file
/// the run makes is covered (spec s8). The error is the folder read's, or the resolution's when it fails after the
/// run.
pub(crate) fn hash_after(
    root: &Path,
    check: &Check,
    held: &RefCell<BTreeMap<String, Vec<u8>>>,
) -> Result<String, String> {
    let folder = read_folder(root)?;
    let package = package_paths(&HoldingReader { inner: &EntriesReader::at(root, &folder.entries), held }, check)?;
    Ok(covered_hash_over(&folder.entries, check, &package))
}
