use std::path::PathBuf;

use super::Receipt;

/// A receipt file read without its covered files: every field of its receipt, checked as `read_receipt_file` checks
/// it, with `code.files` taken out by the read (`receipt_head_from_bytes`), so a directory of large covers is not
/// held whole. `without_files` has `code.files` empty: it never goes to `changed_since` or `changed_since_digests`
/// (every covered file would read as added) nor to a write. `folder` is the folder its file was read from; the
/// files come from `receipt_files(folder, id)`. `replaces` is the ids its text names in `replaces` (spec s7), which
/// `Receipt` does not hold.
#[derive(Clone, Debug, PartialEq)]
pub struct ReceiptHead {
    pub without_files: Receipt,
    pub folder: PathBuf,
    pub replaces: Vec<String>,
}
