use receipts::{ReceiptFileError, StoredReceipt};

use super::store_copy_note::store_copy_note;
use crate::proof::ReceiptRead;

pub(crate) fn without_bad_store_copies(
    candidates: Vec<StoredReceipt>,
    read: &ReceiptRead<'_>,
) -> (Vec<StoredReceipt>, Vec<String>) {
    let mut notes = Vec::new();
    let kept = candidates
        .into_iter()
        .filter(|stood| {
            if stood.in_directory {
                return true;
            }
            match read(stood) {
                Ok(_) | Err(ReceiptFileError::Io { .. }) => true,
                Err(error) => {
                    notes.push(store_copy_note(&stood.receipt.id, &error, false));
                    false
                }
            }
        })
        .collect();
    (kept, notes)
}
