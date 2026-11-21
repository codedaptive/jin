use std::fs;
use std::io;
use std::path::Path;

use crate::directory::directory_fingerprint;

use super::layout::INDEX_FILE;
use super::{rebuild_index, save_index, StoreIndex};

/// The index from `<base>/index.json` when it reads back and was built from the directory as it stands now;
/// otherwise (missing, unreadable, or the directory changed under it) built again from disk and saved (item 5).
pub(super) fn load_index(repo_root: &Path, base: &Path) -> io::Result<StoreIndex> {
    let fingerprint = directory_fingerprint(repo_root);
    let saved =
        fs::read(base.join(INDEX_FILE)).ok().and_then(|bytes| serde_json::from_slice::<StoreIndex>(&bytes).ok());
    if let Some(index) = saved.filter(|index| index.fingerprint == fingerprint) {
        return Ok(index);
    }
    let index = rebuild_index(repo_root, base, fingerprint);
    save_index(base, &index)?;
    Ok(index)
}
