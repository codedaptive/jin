//! `manifest_path`: the path of a folder's `Cargo.toml`.

/// The repository-relative path of the `Cargo.toml` in `folder` (`.` is the top).
pub(crate) fn manifest_path(folder: &str) -> String {
    if folder == "." { "Cargo.toml".to_owned() } else { format!("{folder}/Cargo.toml") }
}
