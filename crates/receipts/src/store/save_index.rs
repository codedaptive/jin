use std::io;
use std::path::Path;

use crate::directory::write_atomic;

use super::layout::{INDEX_FILE, TMP};
use super::StoreIndex;

/// Writes the index to `<base>/index.json`, whole or not at all.
pub(super) fn save_index(base: &Path, index: &StoreIndex) -> io::Result<()> {
    write_atomic(&base.join(INDEX_FILE), &serde_json::to_vec(index)?, &base.join(TMP))
}
