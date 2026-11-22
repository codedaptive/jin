use std::path::PathBuf;

use super::SignatureStatus;

/// One receipt file of a check's shared folder and what its `.minisig` shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceiptSignature {
    /// The receipt file's full path.
    pub path: PathBuf,
    /// What the receipt's `<file>.minisig` shows against the trusted keys.
    pub status: SignatureStatus,
}
