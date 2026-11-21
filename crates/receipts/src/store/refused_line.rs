use std::path::Path;

use crate::receipt::ReceiptFileError;

/// One line naming a directory file that is not a receipt, repo-relative, and why (item 16):
/// `validation/tensile/unit/x.json: not JSON`.
pub(super) fn refused_line(repo_root: &Path, error: &ReceiptFileError) -> String {
    let path = match error {
        ReceiptFileError::Io { path, .. }
        | ReceiptFileError::NotJson { path }
        | ReceiptFileError::NameMismatch { path, .. }
        | ReceiptFileError::BadShape { path, .. } => path,
    };
    // The error's text starts with the full path; the line keeps the reason and names the file from the top.
    let full = error.to_string();
    let reason = full.strip_prefix(&path.display().to_string()).unwrap_or(&full);
    let relative: Vec<String> = path
        .strip_prefix(repo_root)
        .unwrap_or(path)
        .components()
        .map(|part| part.as_os_str().to_string_lossy().into_owned())
        .collect();
    format!("{}{reason}", relative.join("/"))
}
