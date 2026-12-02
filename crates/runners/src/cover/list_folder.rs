//! `list_folder`: every path git sees in a folder.
//!
//! It starts git, so it has no unit tests; tests/run_check proves it on unix.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use ccvcslib::{GitVcs, RevisionEntryKind, TrackedEntry, Vcs};

use super::listed_paths::listed_paths;

/// The listed paths, each tracked path's index kind, and git's tracked entries.
type Listing = (Vec<String>, BTreeMap<String, RevisionEntryKind>, Vec<TrackedEntry>);

/// Every path git sees in the work tree of `repo_root`: tracked (a tracked file deleted from the folder is still
/// listed) and untracked but not ignored, each relative to the top of the repository (untracked ones are relative to
/// `repo_root`, so it must be the top), sorted, each once. A submodule is listed as its path, and an untracked
/// nested repository as its path with a trailing `/`. Beside the paths, each tracked path's index kind keyed by its
/// text (a path that is not UTF-8 is an error from the listing). Last, the tracked entries as git's index gives them,
/// with their work-tree states, which `folder_absences` reads to tell which paths are absent and why.
pub(crate) fn list_folder(repo_root: &Path) -> Result<Listing, String> {
    let vcs = GitVcs::default();
    let entries = vcs.tracked_entries(repo_root).map_err(|err| err.to_string())?;
    let tracked: Vec<PathBuf> = entries.iter().map(|entry| entry.path.clone()).collect();
    let paths = listed_paths(&tracked, &vcs.untracked_entries(repo_root).map_err(|err| err.to_string())?)?;
    let kinds = entries
        .iter()
        .filter_map(|entry| entry.path.to_str().map(|path| (path.to_owned(), entry.kind)))
        .collect();
    Ok((paths, kinds, entries))
}
