//! repo_relative: a path as a report names it, relative to the repository's top folder.
use std::path::Path;

/// `path` relative to `top`, its parts joined with `/` whatever the platform, so a report names a file the same way
/// everywhere; a path not under `top` is given as it is.
pub fn repo_relative(top: &Path, path: &Path) -> String {
    match path.strip_prefix(top) {
        Ok(relative) => {
            relative.components().map(|part| part.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
        }
        Err(_) => path.to_string_lossy().into_owned(),
    }
}
