//! `file`: one `TestReader` entry, for tests.

use crate::EntryKind;

/// A `File` entry at `path` holding `bytes`, as `TestReader::entries` lists it.
pub(crate) fn file(path: &str, bytes: &[u8]) -> (String, EntryKind, Vec<u8>) {
    (path.into(), EntryKind::File, bytes.to_vec())
}
