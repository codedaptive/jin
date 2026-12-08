//! reproduce_scope: where a reproduce run's receipt is kept, and why when ccjin cannot tell (spec s14).
//! No sibling unit test: it runs git through folder_key. The ZIT
//! integration::left_out_check_file_tests::reproduce_with_failed_listing_says_why covers it.
use std::path::Path;

use receipts::{ReceiptKey, RunScope};

use super::folder_key::folder_key;

/// The scope of a reproduce receipt keyed `key` for the check `check_id`, and the note its reply carries. A whole run
/// (`RunScope::Whole`, so also in validation/jin/) when the key is the key of the folder's declared check of that id
/// over the folder's code now (`folder_key`); else `RunScope::Reproduce`, kept in the store only. The note is given
/// only when `folder_key` could not read the folder: the reply then says why the receipt stays in the store.
pub(super) fn reproduce_scope(folder: &Path, check_id: &str, key: &ReceiptKey) -> (RunScope, Option<String>) {
    match folder_key(folder, check_id) {
        Ok(Some(own)) if own == *key => (RunScope::Whole, None),
        Ok(_) => (RunScope::Reproduce, None),
        Err(why) => (
            RunScope::Reproduce,
            Some(format!(
                "kept in the store only: ccjin cannot tell whether the code it ran is the folder's own code now: {why}"
            )),
        ),
    }
}
