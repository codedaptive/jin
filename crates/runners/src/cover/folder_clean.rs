//! `folder_clean`: whether the folder holds no edit of its own against its commit.
//!
//! It starts git and jj, so it has no unit tests; tests/run_check/sparse_clean.rs proves it. Its decision,
//! `own_edits`, and which skip-worktree paths git status does not look at, `unseen_paths`, have their own.

use std::path::Path;

use ccvcslib::{GitVcs, Vcs};
use checks::is_receipt_folder;

use super::absence::Absence;
use super::folder_absences::folder_absences;
use super::on_disk::on_disk;
use super::own_edits::own_edits;
use super::sparse_edits::sparse_edits;
use super::unseen_paths::unseen_paths;

/// Whether the folder at `repo_root` (the repository's top) is clean (spec s7): it holds no edit of its own against
/// the checked-out commit (in a jj folder git's HEAD, `@`'s parent, so an edit in `@` counts). A path that differs
/// from that commit, an untracked one included, is an edit, unless it lies in the receipt folders (below) or the
/// folder's sparse patterns leave it out (spec s8): an unstaged edit on disk to a file the patterns leave out is not
/// an edit, so a sparse folder with nothing changed inside its patterns, nothing staged and no path outside them that
/// `@` does not hold is clean. A deletion git status shows is an edit through the dirty paths. A staged change to a
/// path the patterns leave out, and an edit to the content of a file with only the skip-worktree bit set, or, where
/// core.fileMode is on, to its exec bit alone, or a deletion of such a file, which git status does not tell apart or
/// look at, are edits (`sparse_edits`). A declared submodule whose folder is absent, which git status does not show,
/// is not an edit. A path `folder_absences` lists as deleted whose file is on disk is an edit: `@` does not hold it;
/// git status shows nothing when the file matches the index, and a file that differs is already dirty. A path in the
/// receipt folders, `validation/jin` and `.jin` and under them, is never an edit, whether added, edited, deleted or
/// staged; a `jin.toml` edit is. A path whose presence on disk cannot be looked at is an error naming the path.
pub fn folder_clean(repo_root: &Path) -> Result<bool, String> {
    let vcs = GitVcs::default();
    let tracked = vcs.tracked_entries(repo_root).map_err(|err| err.to_string())?;
    let absent = folder_absences(repo_root, &tracked)?;
    let dirty: Vec<String> = vcs
        .dirty_paths(repo_root)
        .map_err(|err| err.to_string())?
        .into_iter()
        .filter(|path| !is_receipt_folder(path))
        .collect();
    let left_out_dirty: Vec<String> = dirty
        .iter()
        .filter(|path| absent.iter().any(|entry| entry.path == **path && entry.absence == Absence::LeftOut))
        .cloned()
        .collect();
    let unseen: Vec<String> =
        unseen_paths(&tracked, &absent).into_iter().filter(|path| !is_receipt_folder(path)).collect();
    let mut hidden = sparse_edits(repo_root, &left_out_dirty, &unseen)?;
    let absent: Vec<(String, Absence)> = absent
        .into_iter()
        .filter(|entry| !is_receipt_folder(&entry.path))
        .map(|entry| (entry.path, entry.absence))
        .collect();
    for (path, absence) in &absent {
        if *absence == Absence::Deleted && on_disk(repo_root, path)? {
            hidden.push(path.clone());
        }
    }
    Ok(own_edits(&dirty, &absent, &hidden).is_empty())
}
