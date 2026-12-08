//! `in_receipt_folders`: whether a path lies in the folders where runs write receipts (spec s7).

/// True for the repository-relative path `validation/jin` or `.jin` and anything under them: a run writes its
/// receipts there, so a change in them is never the folder's own edit. Unlike `checks::is_never_covered`, a
/// `jin.toml` is not in it: an edit to a check file is an edit.
pub(crate) fn in_receipt_folders(path: &str) -> bool {
    ["validation/jin", ".jin"]
        .iter()
        .any(|root| path.strip_prefix(root).is_some_and(|rest| rest.is_empty() || rest.starts_with('/')))
}
