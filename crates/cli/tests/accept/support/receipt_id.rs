use std::path::Path;

/// A receipt's id: its file's name without `.json` (spec s7: the name is the id).
pub fn receipt_id(path: &Path) -> String {
    path.file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default()
}
