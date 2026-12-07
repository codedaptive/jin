use std::fs::{self, File};
use std::io::{self, BufReader};
use std::path::Path;

use serde::Deserialize;

use crate::directory::directory_fingerprint;

use super::layout::INDEX_FILE;
use super::{rebuild_index, save_index, StoreIndex};

/// The version member of a saved index; an index without one is of version 0. Every other member is skipped as it
/// streams past, so reading the version of an index of any size holds none of it.
#[derive(Deserialize)]
struct IndexVersion {
    #[serde(default)]
    version: u32,
}

/// The index from `<base>/index.json` when it is of version `StoreIndex::VERSION`, reads back, and was built from the
/// directory as it stands now; otherwise (missing, unreadable, of another version, or the directory changed under it)
/// built again from disk and saved (item 5). The version is read first, streaming the file, and only an index of the
/// current version is read whole, so an index of another shape and size is never held in memory.
pub(super) fn load_index(repo_root: &Path, base: &Path) -> io::Result<StoreIndex> {
    let fingerprint = directory_fingerprint(repo_root);
    let path = base.join(INDEX_FILE);
    let current = File::open(&path)
        .ok()
        .and_then(|file| serde_json::from_reader::<_, IndexVersion>(BufReader::new(file)).ok())
        .is_some_and(|header| header.version == StoreIndex::VERSION);
    let saved = current
        .then(|| fs::read(&path).ok().and_then(|bytes| serde_json::from_slice::<StoreIndex>(&bytes).ok()))
        .flatten();
    if let Some(index) = saved.filter(|index| index.fingerprint == fingerprint) {
        return Ok(index);
    }
    let index = rebuild_index(repo_root, base, fingerprint);
    save_index(base, &index)?;
    Ok(index)
}
