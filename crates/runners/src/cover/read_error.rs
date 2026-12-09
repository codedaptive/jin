//! `ReadError`: a folder read's failure, the step that failed and its message.

use super::ReadErrorKind;

/// Why `read_folder_typed` could not read the folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadError {
    /// Which step failed.
    pub kind: ReadErrorKind,
    /// The whole message: what could not be read and why, the same text `read_folder` gives.
    pub text: String,
}
