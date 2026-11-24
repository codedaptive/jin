use std::fs;
use std::path::{Path, PathBuf};

use receipts::{read_receipt_file, seal_receipt, seal_receipt_built};

use super::receipt_files;

/// Writes the receipt another machine on `platform` would have left: the check's one receipt in
/// `validation/tensile/<check>/` with its platform set to `platform`, sealed again so its new id names the new file
/// `validation/tensile/<check>/<id>.json`, and returns that path. The original file stays. A check with no receipt or
/// several, or a file that is not a receipt, is a fault in the case's set-up, so it panics (run_case reports harness).
pub fn other_platform_receipt(repo: &Path, check: &str, platform: &str) -> PathBuf {
    let files = receipt_files(repo, check);
    let [file] = files.as_slice() else {
        panic!("one receipt in validation/tensile/{check}/ to copy, saw {files:?}");
    };
    let mut receipt = read_receipt_file(file).unwrap_or_else(|e| panic!("read {}: {e:?}", file.display()));
    receipt.platform = platform.to_string();
    let sealed = match receipt.build.clone() {
        Some(build) => seal_receipt_built(receipt, &build),
        None => seal_receipt(receipt),
    };
    let path = repo.join("validation/tensile").join(check).join(format!("{}.json", sealed.receipt.id));
    fs::write(&path, &sealed.text).unwrap_or_else(|e| panic!("write {}: {e}", path.display()));
    path
}
