use std::collections::BTreeMap;
use std::path::Path;

use super::{read_receipt_file, ReceiptFileError};

/// One receipt's covered files and their entry digests, for the one receipt a check stands on, read from
/// `<folder>/<id>.json` and checked as `read_receipt_file` checks it. `folder` is the receipt's folder (a
/// `ReceiptHead`'s `folder`, or `Store::receipt_folder`). The file's stem is checked against its text by the read;
/// the id is checked against `id` as well, so an `id` that names a file in another folder is refused as
/// `NameMismatch`.
pub fn receipt_files(folder: &Path, id: &str) -> Result<BTreeMap<String, String>, ReceiptFileError> {
    let path = folder.join(format!("{id}.json"));
    let receipt = read_receipt_file(&path)?;
    if receipt.id != id {
        return Err(ReceiptFileError::NameMismatch { path, name: id.to_owned(), text_id: receipt.id });
    }
    Ok(receipt.code.files)
}
