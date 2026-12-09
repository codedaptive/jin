//! problem_from_refused: a file under the receipts directory that is not a receipt, or that cannot be read, as a
//! problem to fix.
use std::path::Path;

use checks::Problem;
use receipts::ReceiptFileError;

use super::repo_relative;

/// The fix for a file that is read but is not a receipt.
const NOT_A_RECEIPT: &str = "only ccjin writes under validation/jin/: restore the file from git, or remove it";
/// The fix for a file that cannot be read.
const UNREADABLE: &str = "make the file readable by ccjin (its permissions), then run again";

/// The problem for `error`, naming the file relative to `top` (`/`-separated), or as given when it is not under
/// `top`, at line 1, column 1.
pub fn problem_from_refused(top: &Path, error: &ReceiptFileError) -> Problem {
    let (path, what, fix) = match error {
        ReceiptFileError::Io { path, error } => (path, format!("cannot be read: {error}"), UNREADABLE),
        ReceiptFileError::NotJson { path } => (path, "is not JSON, so it is not a receipt".to_string(), NOT_A_RECEIPT),
        ReceiptFileError::NameMismatch { path, name, text_id } => (
            path,
            format!("its name {name} does not match its text, whose id is {text_id}, so it is not a receipt"),
            NOT_A_RECEIPT,
        ),
        ReceiptFileError::BadShape { path, detail } => (path, format!("is not a receipt: {detail}"), NOT_A_RECEIPT),
    };
    Problem { file: repo_relative(top, path), line: 1, col: 1, what, fix: fix.to_string() }
}
