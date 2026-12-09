//! not_checked_out_paths: the paths a folder holds whose file is not checked out, from a listing of absent paths or,
//! when that listing cannot be made, from the disk.
use ccvcslib::TrackedEntry;
use runners::Absence;
use std::path::Path;

/// Every path of `absent` (`runners::absent_paths`: the folder holds it and its file is not checked out, left out by
/// the sparse patterns or deleted), `Absence::LeftOut` and `Absence::Deleted` alike, in the given order. When the
/// listing is an error, `runners::missing_from_disk(repo_root, entries)`: the UTF-8 paths of `entries` whose file is
/// not on disk under `repo_root`, in `entries`' order.
/// A declaration does not tell left out from deleted, so when the listing cannot be made (for example jj cannot run
/// on the folder's `.jj`, or git cannot list the tracked files) the disk answers the same question; a check file it
/// then cannot tell apart is one of the declaration's `unchecked` (`read_declared`), and run and learn, which must
/// tell the paths apart, stop on it.
pub(crate) fn not_checked_out_paths(
    absent: Result<Vec<(String, Absence)>, String>,
    entries: &[TrackedEntry],
    repo_root: &Path,
) -> Vec<String> {
    match absent {
        Ok(paths) => paths.into_iter().map(|(path, _)| path).collect(),
        Err(_) => runners::missing_from_disk(repo_root, entries),
    }
}
