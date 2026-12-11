use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::receipt::ReceiptFileError;

use super::FileStamp;

/// One receipt file of the shared directory as the index keeps it: its full path, as `read_directory_heads` names
/// it; its stamp when it was read, or `None` where `stamp_of` gives none (every file off unix; on unix, a file whose
/// metadata could not be read), so it is always read again;
/// and what it read as, the receipt id or why it is not a receipt.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct IndexedFile {
    pub(super) path: PathBuf,
    pub(super) stamp: Option<FileStamp>,
    pub(super) outcome: Result<String, ReceiptFileError>,
}
