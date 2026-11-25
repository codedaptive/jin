//! `link_target_bytes`: a link's target, read from disk, as the bytes it keys by.

use std::path::Path;

/// The bytes a link with `target` keys by, the same bytes the commit tree holds for it. On unix its raw bytes, kept
/// as they are. Off unix its UTF-8 text with every `\` turned to `/` (Git for Windows writes a link's target with
/// backslashes, the commit tree with slashes); `None` when it is not UTF-8.
pub(crate) fn link_target_bytes(target: &Path) -> Option<Vec<u8>> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        Some(target.as_os_str().as_bytes().to_vec())
    }
    #[cfg(not(unix))]
    {
        target.to_str().map(|text| text.replace('\\', "/").into_bytes())
    }
}
