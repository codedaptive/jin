use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::receipt::StoredReceipt;

use super::{IndexedFile, RefusedCopy};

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
    pub(super) const VERSION: u32 = 4;
}
