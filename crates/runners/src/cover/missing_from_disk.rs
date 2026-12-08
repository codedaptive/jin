//! `missing_from_disk`: every tracked path whose file is not on disk, in the order given.
//!
//! It reads the disk, so it has no unit tests; tests/run_check/missing_from_disk.rs proves it.

use std::io::ErrorKind;
use std::path::Path;

use ccvcslib::TrackedEntry;

/// The path of each entry of `tracked` whose path is UTF-8 and whose file is not on disk under `repo_root` (the
/// repository's top), `/`-separated as git lists it, in `tracked`'s order, whatever the entry's skip-worktree bit or
/// state. A path that is not UTF-8 is dropped. Git only: the caller passes the entries, and nothing here runs git or jj.
///
/// A file is not on disk only when looking at it fails with `NotFound`; a path whose presence cannot be looked at
/// (unreadable) counts as present, so reading it later names the error, and this never fails.
///
/// It is the answer when `absent_paths` cannot be made: it never tells a path the sparse patterns leave out from a
/// deleted one, so `absent_paths` still errors there and run and learn, which must tell them apart, refuse.
pub fn missing_from_disk(repo_root: &Path, tracked: &[TrackedEntry]) -> Vec<String> {
    let not_on_disk =
        |path: &Path| matches!(repo_root.join(path).symlink_metadata(), Err(e) if e.kind() == ErrorKind::NotFound);
    tracked
        .iter()
        .filter(|entry| not_on_disk(&entry.path))
        .filter_map(|entry| entry.path.to_str().map(str::to_string))
        .collect()
}
