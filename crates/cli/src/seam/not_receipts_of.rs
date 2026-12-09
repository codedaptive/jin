//! not_receipts_of: the files under validation/jin/ that are not receipts and sit in one check's folder (spec s7).
use receipts::ReceiptFileError;
use std::path::Path;

/// Each of `refused` that is not a receipt (`NotJson`, `NameMismatch`, `BadShape`; a file that cannot be read, `Io`,
/// is not one) and whose folder's name is the last part of one of `receipts::check_folder_candidates(check_id)`, in
/// the order given. A file in a folder no candidate names belongs to another check, or to none.
pub(crate) fn not_receipts_of<'a>(refused: &'a [ReceiptFileError], check_id: &str) -> Vec<&'a ReceiptFileError> {
    let folders = receipts::check_folder_candidates(check_id);
    let owned = |folder: &str| folders.iter().any(|path| path.rsplit('/').next() == Some(folder));
    refused
        .iter()
        .filter(|error| {
            let path = match error {
                ReceiptFileError::Io { .. } => return false,
                ReceiptFileError::NotJson { path }
                | ReceiptFileError::NameMismatch { path, .. }
                | ReceiptFileError::BadShape { path, .. } => path,
            };
            path.parent().and_then(Path::file_name).and_then(|name| name.to_str()).is_some_and(owned)
        })
        .collect()
}
