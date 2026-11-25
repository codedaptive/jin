//! The folders no check ever covers (spec s4): where receipts live, so a receipt never covers itself.

/// True for the repository-relative path `validation/jin` or `.jin`, and anything under them.
pub fn is_never_covered(path: &str) -> bool {
    ["validation/jin", ".jin"]
        .iter()
        .any(|root| path.strip_prefix(root).is_some_and(|rest| rest.is_empty() || rest.starts_with('/')))
}
