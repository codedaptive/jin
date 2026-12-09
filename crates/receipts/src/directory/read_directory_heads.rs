use std::path::Path;

use super::{read_receipt_head, receipt_file_paths, DirectoryHeads};

/// Reads the same files as `read_directory`, in the same order and with the same refusals, keeping each receipt
/// without its covered files and with the ids its text names in `replaces`. A receipt another one replaces is kept
/// like any other: the reads that answer drop it (`replaced_ids`). Each receipt is checked exactly as
/// `read_receipt_file` checks it (its name, `id` field and text hash) before `code.files` is taken out
/// (`read_receipt_head`); the build signature covers the id, so `signature_valid` works on a head's `without_files`.
/// One file at a time: a file's bytes and its whole receipt are dropped before the next is read, so the read holds
/// the heads and one file. A reach member (`reach.base_receipt`) is kept whole, its base's files included.
pub fn read_directory_heads(repo_root: &Path) -> DirectoryHeads {
    let mut listing = DirectoryHeads::default();
    for file in receipt_file_paths(repo_root) {
        match read_receipt_head(&file) {
            Ok(head) => listing.heads.push(head),
            Err(refused) => listing.refused.push(refused),
        }
    }
    listing
}
