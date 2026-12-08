use std::fs::{self, File};
use std::io::{self, BufReader};
use std::path::Path;

use serde::Deserialize;

use super::layout::INDEX_FILE;
use super::{save_index, update_index, StoreIndex};

/// The version member of a saved index; an index without one is of version 0. Every other member is skipped as it
/// streams past, so reading the version of an index of any size holds none of it.
#[derive(Deserialize)]
struct IndexVersion {
    #[serde(default)]
    version: u32,
}

/// The index for the directory and store as they stand: the one in `<base>/index.json` when it is of version
/// `StoreIndex::VERSION` and reads back, brought up to date by `update_index`, which reads again only the directory
/// files whose stamps changed or are racy against its `built_at_ns`, the file system's clock taken before the stamps
/// and reads of the build that wrote it; built whole from disk when it is missing, unreadable or of another version.
/// It is saved whenever it is rebuilt, even when only its build time is new; an index kept as it is is not saved. The version is read first, streaming the file, and only an index of the current
/// version is read whole, so an index of another shape and size is never held in memory.
pub(super) fn load_index(repo_root: &Path, base: &Path) -> io::Result<StoreIndex> {
    let path = base.join(INDEX_FILE);
    let current = File::open(&path)
        .ok()
        .and_then(|file| serde_json::from_reader::<_, IndexVersion>(BufReader::new(file)).ok())
        .is_some_and(|header| header.version == StoreIndex::VERSION);
    let saved = current
        .then(|| fs::read(&path).ok().and_then(|bytes| serde_json::from_slice::<StoreIndex>(&bytes).ok()))
        .flatten();
    let (index, save) = update_index(repo_root, base, saved, false);
    if save {
        save_index(base, &index)?;
    }
    Ok(index)
}
