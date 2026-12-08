use std::path::Path;

use super::{receipt_from_bytes, replaces_of, ReceiptFileError, ReceiptHead};

/// Reads one receipt from its file's bytes, checked and refused exactly as `receipt_from_bytes` does, and keeps it
/// without its covered files, with the ids its text names in `replaces` (`replaces_of`). The name, `id` field and
/// text hash are checked on the whole text before the files are taken out. `folder` is the parent of `path`.
pub(crate) fn receipt_head_from_bytes(path: &Path, bytes: &[u8]) -> Result<ReceiptHead, ReceiptFileError> {
    let mut without_files = receipt_from_bytes(path, bytes)?;
    drop(std::mem::take(&mut without_files.code.files));
    Ok(ReceiptHead {
        without_files,
        folder: path.parent().map(Path::to_path_buf).unwrap_or_default(),
        replaces: replaces_of(bytes),
    })
}
