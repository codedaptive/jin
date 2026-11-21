use std::path::Path;

use super::{receipt_files, receipt_id};

/// The id of the one receipt in `validation/tensile/<check>/`, or "" when there is none or more than one.
pub fn only_receipt_id(repo: &Path, check: &str) -> String {
    match receipt_files(repo, check).as_slice() {
        [file] => receipt_id(file),
        _ => String::new(),
    }
}
