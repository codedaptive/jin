//! slash_text: a path as '/'-separated text, for printed paths and git tree paths.
use std::path::Path;

/// `path`'s components joined with '/' on every platform: the text is printed and read as a git tree path, where a
/// Windows path's '\' would not do. An empty path gives "".
pub(crate) fn slash_text(path: &Path) -> String {
    path.components().map(|part| part.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/")
}
