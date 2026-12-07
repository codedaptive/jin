//! `stored_files`: the stored blobs of the files a sealed copy cannot copy from disk.
//!
//! No sibling unit tests: it starts git, so the zone integration tests in `tests/run_check` (sealed_versions.rs,
//! sealed_submodule.rs) prove it on unix.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use ccvcslib::{GitVcs, Vcs};
use receipts::{CoverEntry, EntryContent};

/// The bytes of each File entry in `entries` that holds only its id (empty bytes, `id: Some`) and is not a regular
/// file under `repo_root` (a path the folder's sparse patterns leave out), keyed by path. All of them are read in one
/// `stored_contents` call; with none, git is not started and the map is empty. A failed git read is an error.
pub(crate) fn stored_files(entries: &[CoverEntry], repo_root: &Path) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let (paths, ids): (Vec<String>, Vec<String>) = entries
        .iter()
        .filter_map(|entry| match &entry.content {
            EntryContent::File { bytes, id: Some(id), .. } if bytes.is_empty() && !on_disk(repo_root, &entry.path) => {
                Some((entry.path.clone(), id.clone()))
            }
            _ => None,
        })
        .unzip();
    if ids.is_empty() {
        return Ok(BTreeMap::new());
    }
    let blobs = GitVcs::default()
        .stored_contents(repo_root, &ids)
        .map_err(|err| format!("could not read the stored blobs for the sealed copy: {err}"))?;
    Ok(paths.into_iter().zip(blobs).collect())
}

/// Whether `path` under `repo_root` is a regular file, not following a link.
fn on_disk(repo_root: &Path, path: &str) -> bool {
    fs::symlink_metadata(repo_root.join(path)).is_ok_and(|meta| meta.is_file())
}
