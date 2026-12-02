//! `way_finding_reads`: a check's folder read from disk, and the files its runner reads only to find its way.
//!
//! It starts git and reads real files, so it has no unit tests; tests/run_check/way_finding.rs proves it.

use std::collections::BTreeSet;
use std::path::Path;

use checks::Check;

use super::{read_folder, way_finding_in};

/// `read_folder` then `way_finding_in`: one read of `repo_root`, the repository's top folder, per call. A caller
/// that already holds a `FolderRead` calls `way_finding_in`.
pub fn way_finding_reads(check: &Check, repo_root: &Path) -> Result<BTreeSet<String>, String> {
    way_finding_in(&read_folder(repo_root)?, check)
}
