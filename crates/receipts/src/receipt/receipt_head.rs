use std::path::PathBuf;

use super::Receipt;

/// A receipt as the lean read keeps it: every field of its file's receipt, checked as `read_receipt_file` checks it,
/// with `code.files` taken out by the read (`receipt_head_from_bytes`) before the receipt is kept, so a directory of
/// large covers is not held whole. `folder` is the folder its file was read from, so `receipt_files(folder, id)` reads its files
/// back. A `ReceiptHead` is not a `Receipt`, so it cannot be passed where a whole receipt is meant; reaching the inner
/// receipt names `without_files`.
#[derive(Clone, Debug, PartialEq)]
pub struct ReceiptHead {
    pub without_files: Receipt,
    pub folder: PathBuf,
}
