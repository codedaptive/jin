/// Tensile's own folders: the shared directory and the store. They are left out of every cover, so adding a
/// receipt never changes what any check covers.
const TENSILE_FOLDERS: [&str; 2] = ["validation/tensile", ".tensile"];

/// True for `validation/tensile`, `.tensile` and anything under either.
pub fn is_tensile_path(path: &str) -> bool {
    TENSILE_FOLDERS
        .iter()
        .any(|folder| path.strip_prefix(folder).is_some_and(|rest| rest.is_empty() || rest.starts_with('/')))
}
