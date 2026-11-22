use std::fs;
use std::io::ErrorKind;

use crate::signature::{verify_receipt, SignatureStatus, TrustedKeys};

use super::Store;

impl Store {
    /// What the `.minisig` of the receipt with id `id` shows against `keys`. The receipt is found as `full_receipt`
    /// finds it, and its `<id>.json` and `<id>.json.minisig` are read from the folder it is indexed in: the shared
    /// directory's when it is there, else the store's. An unknown or malformed id gives `None`; a receipt file or a
    /// `.minisig` that cannot be read is a bad signature, and no `.minisig` is unsigned.
    pub fn signature_status(&self, id: &str, keys: &TrustedKeys) -> Option<SignatureStatus> {
        let stored = self.receipt(id)?;
        let folder = self.receipt_folder(&stored);
        let receipt = match fs::read(folder.join(format!("{id}.json"))) {
            Ok(bytes) => bytes,
            Err(error) => return Some(SignatureStatus::Bad(format!("the receipt cannot be read: {error}"))),
        };
        let signature = match fs::read(folder.join(format!("{id}.json.minisig"))) {
            Ok(bytes) => Some(bytes),
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(error) => return Some(SignatureStatus::Bad(format!("the signature cannot be read: {error}"))),
        };
        Some(verify_receipt(keys, &receipt, signature.as_deref()))
    }
}
