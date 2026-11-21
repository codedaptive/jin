//! `join_path`: a manifest's relative path made repository-relative.

/// `relative` taken from the repository-relative `folder` (`""` is the top), with `.` and `..` resolved and no
/// trailing slash; `""` for the top. `None` when it climbs above the top or is absolute, so is outside the
/// repository.
pub(crate) fn join_path(folder: &str, relative: &str) -> Option<String> {
    if relative.starts_with('/') {
        return None;
    }
    let mut parts: Vec<&str> = folder.split('/').filter(|part| !part.is_empty()).collect();
    for part in relative.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            name => parts.push(name),
        }
    }
    Some(parts.join("/"))
}
