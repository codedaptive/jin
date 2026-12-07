//! The paths no check ever covers (spec s4): the folders where receipts live, so a receipt never covers itself, and
//! every check file, since a check's own definition is already in its receipt's key.

/// True for the repository-relative path `validation/jin` or `.jin` and anything under them, and for any path whose
/// last `/`-separated component is exactly `jin.toml`, at the top or in any folder.
pub fn is_never_covered(path: &str) -> bool {
    path.rsplit('/').next() == Some("jin.toml")
        || ["validation/jin", ".jin"]
            .iter()
            .any(|root| path.strip_prefix(root).is_some_and(|rest| rest.is_empty() || rest.starts_with('/')))
}

#[cfg(test)]
#[path = "is_never_covered_tests.rs"]
mod is_never_covered_tests;
