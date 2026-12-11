use std::fs::{self, File};
use std::io::BufReader;
use std::path::Path;

use serde::Deserialize;

use super::layout::INDEX_FILE;
use super::{hold_index_lock, save_index, update_index, StoreIndex};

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
/// The index is saved only when `update_index` says so, that is when there was none or an entry changed, never for
/// its build time alone (spec s7); a load that saves nothing writes nothing and takes no lock. A save is made under
/// the index lock (`hold_index_lock`): the saved file is read again there, and when it is no longer the bytes first
/// read (another writer saved meanwhile) the index is brought up to date again from that newer one, and saved only
/// when that update says so, so a load never puts back an index without the entries another writer just added. When
/// the lock cannot be taken or the save fails, `index.json` is left as it was and the index is returned unsaved: the
/// answer is the same, and a later load builds it again (spec s7). The version is read first, streaming the file, and
/// only an index of the current version is read whole, so an index of another shape and size is never held in memory.
pub(super) fn load_index(repo_root: &Path, base: &Path) -> StoreIndex {
    let path = base.join(INDEX_FILE);
    let first = current_bytes(&path);
    let (index, save) = update_index(repo_root, base, parse(first.as_deref()), false);
    if !save {
        return index;
    }
    let Ok(_held) = hold_index_lock(base) else {
        return index;
    };
    let now = current_bytes(&path);
    let (index, save) =
        if now == first { (index, true) } else { update_index(repo_root, base, parse(now.as_deref()), false) };
    if save {
        // A failed save leaves `index.json` as it was (`save_index` writes whole or not at all), and the answer
        // stands without it (spec s7).
        let _ = save_index(base, &index);
    }
    index
}

/// The saved index's bytes when the file is of version `StoreIndex::VERSION`; `None` when it is missing,
/// unreadable or of another version, which is read only as far as its version member.
fn current_bytes(path: &Path) -> Option<Vec<u8>> {
    let header = serde_json::from_reader::<_, IndexVersion>(BufReader::new(File::open(path).ok()?)).ok()?;
    (header.version == StoreIndex::VERSION).then(|| fs::read(path).ok()).flatten()
}

fn parse(bytes: Option<&[u8]>) -> Option<StoreIndex> {
    serde_json::from_slice(bytes?).ok()
}
