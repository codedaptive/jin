//! problem_from_refused: a file under the receipts directory that is not a receipt, or that cannot be read, as a
//! problem to fix.
use std::path::Path;

use checks::Problem;
use receipts::ReceiptFileError;

use super::{not_receipt_fix, repo_relative};

/// The fix for a file that cannot be read.
const UNREADABLE: &str = "make the file readable by ccjin (its permissions), then run again";

/// The problem for `error`, naming the file relative to `top` (`/`-separated), or as given when it is not under
/// `top`, at line 1, column 1. A file that is not a receipt has `not_receipt_fix` of that file as its fix.
pub fn problem_from_refused(top: &Path, error: &ReceiptFileError) -> Problem {
    let (path, what) = match error {
        ReceiptFileError::Io { path, error } => (path, format!("cannot be read: {error}")),
        ReceiptFileError::NotJson { path } => (path, "is not JSON, so it is not a receipt".to_string()),
        ReceiptFileError::NameMismatch { path, name, text_id } => {
            (path, format!("its name {name} does not match its text, whose id is {text_id}, so it is not a receipt"))
        }
        ReceiptFileError::BadShape { path, detail } => (path, format!("is not a receipt: {detail}")),
    };
    let file = repo_relative(top, path);
    let fix = match error {
        ReceiptFileError::Io { .. } => UNREADABLE.to_string(),
        _ => not_receipt_fix(std::slice::from_ref(&file)),
    };
    Problem { file, line: 1, col: 1, what, fix }
}
