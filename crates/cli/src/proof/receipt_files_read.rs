//! receipt_files_read: the read `StatusReads::files` lends `check_status`: the covered files a receipt's file records.
//! No sibling test: it only declares a type alias.
use std::collections::BTreeMap;

use receipts::{ReceiptFileError, StoredReceipt};

/// The covered files a stored receipt's file records (`receipts::receipt_files` in its folder, or the same answer from
/// a full read of the file, `stood_files`), or why not: an `Io` error is a file that cannot be read; any other is a
/// file that is not a receipt, which the caller refuses before any answer under validation/jin/ and drops as a store
/// copy. `'a` bounds what the read borrows, as `&'a dyn Fn` does; an alias without it would ask for `'static`.
pub type ReceiptFilesRead<'a> = dyn Fn(&StoredReceipt) -> Result<BTreeMap<String, String>, ReceiptFileError> + 'a;
