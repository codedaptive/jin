use std::path::Path;

use crate::receipt::read_receipt_file;

use super::{receipt_file_paths, DirectoryListing};

/// Reads every `validation/jin/<folder>/*.json` through `read_receipt_file`, in path order, under any folder
/// name (each check's is named by `check_folder_name`; the check id is read from the receipt). Test lists,
/// dotfiles, other names and files at the top of the directory are skipped; no directory gives an empty listing.
pub fn read_directory(repo_root: &Path) -> DirectoryListing {
    let mut listing = DirectoryListing::default();
    for file in receipt_file_paths(repo_root) {
        match read_receipt_file(&file) {
            Ok(receipt) => listing.receipts.push(receipt),
            Err(refused) => listing.refused.push(refused),
        }
    }
    listing
}
