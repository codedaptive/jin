//! without_bad_store_copies: a check's candidate receipts less the store copies that are not receipts (spec s8,
//! `ccjin status`).
use receipts::{ReceiptFileError, StoredReceipt};

use super::store_copy_note::store_copy_note;
use crate::proof::ReceiptFilesRead;

/// `candidates` (a check's whole store list, before any narrowing) in their order, less each store copy
/// (`in_directory` false) whose file `read` finds is not a receipt, with one note for each dropped. A store copy that
/// is not a receipt never changes the answer (spec SPEC-jin.md :56, :174): the check answers from what remains,
/// including the receipt any reason names, as after a deleted store, and status repairs nothing (:176); a store
/// copy never gives exit 2; exit 2 for a non-receipt file applies to files under validation/jin/ (s9 :314). A
/// directory candidate is kept and never read; a store copy that cannot be read (`Io`) is kept, for `check_changed`
/// to answer unproven if the check stands on it. It covers the store copies that went bad after the index was built,
/// which the index still lists; a copy refused when the index was built is not in `candidates` and is noted by
/// `refused_notes`.
pub(crate) fn without_bad_store_copies(
    candidates: Vec<StoredReceipt>,
    read: &ReceiptFilesRead<'_>,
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
