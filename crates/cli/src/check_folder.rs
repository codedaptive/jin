//! check_folder: a check's shared folder as repo-relative text, for printed paths and git tree paths.
use std::path::Path;

/// The folder of `check_id`'s receipts and test lists, relative to the repository root and '/'-separated on every
/// platform (`validation/tensile/<folder>`). The folder's name is receipts' (`receipts::check_dir`), never worked
/// out here; the components are joined with '/' because the text is printed and read as a git tree path, where a
/// Windows path's '\' would not do.
pub(crate) fn check_folder(check_id: &str) -> String {
    receipts::check_dir(Path::new(""), check_id)
        .components()
        .map(|part| part.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}
