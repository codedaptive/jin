//! problem_from_refused: a file under the receipts directory that is not a receipt, as a problem to fix.
use std::path::Path;

use checks::Problem;
use receipts::ReceiptFileError;

/// The problem for `error`, naming the file relative to `top` (`/`-separated), or as given when it is not under
/// `top`, at line 1, column 1.
pub fn problem_from_refused(top: &Path, error: &ReceiptFileError) -> Problem {
    let (path, what) = match error {
        ReceiptFileError::Io { path, error } => (path, format!("cannot be read: {error}")),
        ReceiptFileError::NotJson { path } => (path, "is not JSON, so it is not a receipt".to_string()),
        ReceiptFileError::NameMismatch { path, name, text_id } => (
            path,
            format!("its name {name} does not match its text, whose id is {text_id}, so it is not a receipt"),
        ),
        ReceiptFileError::BadShape { path, detail } => (path, format!("is not a receipt: {detail}")),
    };
    let file = match path.strip_prefix(top) {
        Ok(relative) => {
            relative.components().map(|part| part.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
        }
        Err(_) => path.to_string_lossy().into_owned(),
    };
    Problem {
        file,
        line: 1,
        col: 1,
        what,
        fix: "only tn writes under validation/tensile/: restore the file from git, or remove it".to_string(),
    }
}
