//! check_folder: a check's mapped shared folder as repo-relative text, for reading its files at a commit.
use std::path::Path;

use crate::slash_text;

/// The folder of `check_id`'s receipts and test lists, relative to the repository root and '/'-separated on every
/// platform (`validation/tensile/<folder>`), as `wired_proven` reads it from git at a commit. The folder's name is
/// receipts' (`receipts::check_dir`), never worked out here. Where a stored receipt's file is now is receipts'
/// `Store::receipt_folder`, not this.
pub(crate) fn check_folder(check_id: &str) -> String {
    slash_text(&receipts::check_dir(Path::new(""), check_id))
}
