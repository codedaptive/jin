use std::path::Path;

use crate::receipt::read_receipt_file;

use super::{directory_root, is_json_file, sorted_entries, DirectoryListing};

/// Reads every `validation/tensile/<folder>/*.json` through `read_receipt_file`, in path order, under any folder
/// name (each check's is named by `check_folder_name`; the check id is read from the receipt). Test lists,
/// dotfiles, other names and files at the top of the directory are skipped; no directory gives an empty listing.
pub fn read_directory(repo_root: &Path) -> DirectoryListing {
    let mut listing = DirectoryListing::default();
    let checks = sorted_entries(&directory_root(repo_root));
    for check in checks.iter().filter(|path| path.symlink_metadata().is_ok_and(|meta| meta.is_dir())) {
        for file in sorted_entries(check).iter().filter(|path| is_json_file(path)) {
            match read_receipt_file(file) {
                Ok(receipt) => listing.receipts.push(receipt),
                Err(refused) => listing.refused.push(refused),
            }
        }
    }
    listing
}
