use std::io;
use std::path::Path;

use crate::directory::write_atomic;

use super::layout::{INDEX_FILE, TMP};
use super::StoreIndex;

/// Writes the index to `<base>/index.json`, whole or not at all, its `built_at_ns` (set by `update_index`) included.
pub(super) fn save_index(base: &Path, index: &StoreIndex) -> io::Result<()> {
    let bytes = serde_json::to_vec(index)?;
    write_atomic(&base.join(INDEX_FILE), &bytes, &base.join(TMP))
}
