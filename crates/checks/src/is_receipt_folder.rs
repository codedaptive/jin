//! The folders where receipts live (spec s7; the never-covered rule is spec s4): `validation/jin` and `.jin` at the
//! top of the repository.

/// True for the repository-relative path `validation/jin` or `.jin` exactly, or anything under them after a `/`.
pub fn is_receipt_folder(path: &str) -> bool {
    ["validation/jin", ".jin"]
        .iter()
        .any(|root| path.strip_prefix(root).is_some_and(|rest| rest.is_empty() || rest.starts_with('/')))
}

#[cfg(test)]
#[path = "is_receipt_folder_tests.rs"]
mod is_receipt_folder_tests;
