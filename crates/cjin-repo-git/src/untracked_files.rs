use crate::git_bytes::git_bytes;
use std::path::Path;

pub(crate) fn untracked_files(top: &Path) -> Result<Vec<String>, String> {
    let bytes = git_bytes(top, &["ls-files", "-z", "-o", "--exclude-standard"], "untracked files")?;
    Ok(String::from_utf8_lossy(&bytes)
        .split('\0')
        .filter(|path| !path.is_empty())
        .map(|path| path.replace('\\', "/"))
        .collect())
}
