//! slash_text: a path as '/'-separated text, for printed paths.
use std::path::Path;

/// `path`'s components joined with '/' on every platform: the text is printed, so it is the same on every
/// platform, where a Windows path's '\' would differ. An empty path gives "".
pub(crate) fn slash_text(path: &Path) -> String {
    path.components().map(|part| part.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/")
}
