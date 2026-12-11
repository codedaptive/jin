use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::receipt::StoredReceipt;

use super::{IndexedFile, RefusedCopy};

/// The index, kept as `.jin/index.json`: the version of its shape; every receipt file of the shared directory with
/// its stamp and what it read as, in path order; every receipt the store knows of, each without its covered files
/// (`code.files` empty), the directory's (one per file that read as a receipt, in the same order) and then the
/// store's own not among them; each store copy that is not a receipt; and for each directory receipt that names
/// others in its `replaces`, its id and those ids (`StoredReceipt` does not hold them). A directory file that is not
/// a receipt is named by its entry in `files`; and the time it was built. An index of another version is built again
/// (`update_index`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(super) struct StoreIndex {
    pub(super) version: u32,
    pub(super) files: Vec<IndexedFile>,
    pub(super) receipts: Vec<StoredReceipt>,
    pub(super) refused_copies: Vec<RefusedCopy>,
    pub(super) replaces: BTreeMap<String, Vec<String>>,
    /// The file system's clock, in nanoseconds since the Unix epoch, taken by the update that saved it (`clock_now`)
    /// before the directory files' stamps and reads it holds (a file kept from an earlier build keeps that build's
    /// stamp and read); the store's own copies are unstamped and may have been read before it. A directory file
    /// stamped at or after it is read again (`is_racy`). `None`, or missing from the file: unknown, so every directory
    /// file is read again.
    pub(super) built_at_ns: Option<i128>,
}

impl StoreIndex {
    /// The version `update_index` writes and `load_index` uses. An index without a version member is of version 0.
    /// An index of version 2 or older keeps no stamp for each directory file, so it is built again rather than
    /// read as naming no files.
    pub(super) const VERSION: u32 = 3;
}
