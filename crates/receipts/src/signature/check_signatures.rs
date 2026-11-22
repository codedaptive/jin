use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::directory::{check_dir, is_json_file, sorted_entries};

use super::{verify_receipt, ReceiptSignature, SignatureStatus, TrustedKeys};

/// What the `.minisig` of each receipt file in `validation/tensile/<check_id>/` of the working folder shows against
/// `keys`, in path order. The files are the ones `read_directory` reads there: plain `*.json` files whose names do
/// not start with `.`. No folder gives none.
pub fn check_signatures(repo_root: &Path, check_id: &str, keys: &TrustedKeys) -> Vec<ReceiptSignature> {
    sorted_entries(&check_dir(repo_root, check_id))
        .into_iter()
        .filter(|path| is_json_file(path))
        .map(|path| ReceiptSignature { status: file_status(&path, keys), path })
        .collect()
}

/// The receipt file's bytes verified with its sibling `<file>.minisig`; a file that cannot be read is a bad
/// signature, and a missing `.minisig` is unsigned.
fn file_status(path: &Path, keys: &TrustedKeys) -> SignatureStatus {
    let receipt = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => return SignatureStatus::Bad(format!("the receipt cannot be read: {error}")),
    };
    let mut signature_path = PathBuf::from(path);
    signature_path.as_mut_os_string().push(".minisig");
    match fs::read(&signature_path) {
        Ok(signature) => verify_receipt(keys, &receipt, Some(&signature)),
        Err(error) if error.kind() == ErrorKind::NotFound => SignatureStatus::Unsigned,
        Err(error) => SignatureStatus::Bad(format!("the signature cannot be read: {error}")),
    }
}
