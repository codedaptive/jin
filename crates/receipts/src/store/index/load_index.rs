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

pub(in crate::store) fn load_index(repo_root: &Path, base: &Path) -> StoreIndex {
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
