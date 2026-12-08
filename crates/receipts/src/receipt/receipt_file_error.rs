use std::fmt;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Why a file in a receipts folder is not a receipt. Each names the file. It is written to JSON as the store's index
/// keeps it (`IndexedFile`, `RefusedCopy`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReceiptFileError {
    Io { path: PathBuf, error: String },
    NotJson { path: PathBuf },
    /// The file's name, its `id` field and the hash of its text do not all agree; `text_id` is the id its text
    /// hashes to.
    NameMismatch { path: PathBuf, name: String, text_id: String },
    /// The text is JSON but not a receipt: a key repeated in one of its objects (the repeated key is named in
    /// `detail`), or a shape or counts the receipt type does not take.
    BadShape { path: PathBuf, detail: String },
}

impl fmt::Display for ReceiptFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReceiptFileError::Io { path, error } => write!(f, "{}: cannot read: {error}", path.display()),
            ReceiptFileError::NotJson { path } => write!(f, "{}: not JSON", path.display()),
            ReceiptFileError::NameMismatch { path, name, text_id } => write!(
                f,
                "{}: the name {name} does not match the text, whose id is {text_id}",
                path.display()
            ),
            ReceiptFileError::BadShape { path, detail } => write!(f, "{}: not a receipt: {detail}", path.display()),
        }
    }
}

impl std::error::Error for ReceiptFileError {}
