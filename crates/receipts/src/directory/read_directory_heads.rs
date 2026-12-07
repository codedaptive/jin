use std::fs;
use std::path::Path;

use crate::receipt::{receipt_head_from_bytes, ReceiptFileError};

use super::{receipt_file_paths, DirectoryHeads};

/// Reads the same files as `read_directory`, in the same order and with the same refusals, keeping each receipt
/// without its covered files. Each receipt is checked exactly as `read_receipt_file` checks it (its name, `id` field
/// and text hash) before `code.files` is taken out; the build signature covers the id, so `signature_valid` works on
/// a head's `without_files`. One file at a time: a file's bytes and its whole receipt are dropped before the next is
/// read, so the read holds the heads and one file. A reach member (`reach.base_receipt`) is kept whole, its base's
/// files included.
pub fn read_directory_heads(repo_root: &Path) -> DirectoryHeads {
    let mut listing = DirectoryHeads::default();
    for file in receipt_file_paths(repo_root) {
        let head = fs::read(&file)
            .map_err(|error| ReceiptFileError::Io { path: file.clone(), error: error.to_string() })
            .and_then(|bytes| receipt_head_from_bytes(&file, &bytes));
        match head {
            Ok(head) => listing.heads.push(head),
            Err(refused) => listing.refused.push(refused),
        }
    }
    listing
}
