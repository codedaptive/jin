//! The paths no check ever covers (spec s4): the folders where receipts live, so a receipt never covers itself, and
//! every check file, since a check's own definition is already in its receipt's key.

use crate::is_receipt_folder::is_receipt_folder;

/// True for a receipt folder path (`validation/jin` or `.jin` and anything under them, see `is_receipt_folder`), and
/// for any path whose last `/`-separated component is exactly `jin.toml`, at the top or in any folder.
pub fn is_never_covered(path: &str) -> bool {
    path.rsplit('/').next() == Some("jin.toml") || is_receipt_folder(path)
}

#[cfg(test)]
#[path = "is_never_covered_tests.rs"]
mod is_never_covered_tests;
