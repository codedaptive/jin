//! refused_notes: the notes `ccjin status` gives a check for the store copies refused when the index was built (spec
//! s8, `ccjin status`).
use receipts::{RefusedCopy, ReceiptFileError};

use super::store_copy_note::store_copy_note;

/// One note for each copy in `copies` that sits in one of `check_id`'s folders (the last part of each of
/// `receipts::check_folder_candidates`), is not a copy that could not be read (`Io`) and whose id is not in `noted`
/// (the ids `without_bad_store_copies` already noted). A copy in a folder no declared check owns matches no check and
/// gets no note. The index's receipt list holds no refused copy, so such a copy never answers and the answer is as
/// after a deleted store (SPEC-jin.md :56, :174); this only notes it, with `store_copy_note`'s words for a copy refused
/// when the index was built, which end " (as of the last index build)": the copy is not read again here.
pub(crate) fn refused_notes(copies: &[RefusedCopy], check_id: &str, noted: &[String]) -> Vec<String> {
    let folders = receipts::check_folder_candidates(check_id);
    let owned = |folder: &str| folders.iter().any(|path| path.rsplit('/').next() == Some(folder));
    copies
        .iter()
        .filter(|copy| owned(&copy.check_folder))
        .filter(|copy| !matches!(copy.error, ReceiptFileError::Io { .. }))
        .filter(|copy| !noted.contains(&copy.id))
        .map(|copy| store_copy_note(&copy.id, &copy.error, true))
        .collect()
}
