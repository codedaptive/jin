use std::path;
use std::path::Path;

use super::SigningKeyError;

/// Whether a signing key may be kept at the key file `path`: refused when a folder above it holds `.git` (a folder,
/// or a file in a git worktree) or `.jj`, since a key there could be committed. The nearest such folder is named in
/// the refusal. No program is run: the check walks up the made-absolute path, and symlinks are not resolved.
pub fn key_path_allowed(path: &Path) -> Result<(), SigningKeyError> {
    let absolute = path::absolute(path)
        .map_err(|error| SigningKeyError::Unreadable { path: path.to_path_buf(), why: error.to_string() })?;
    let working_copy = absolute
        .parent()
        .into_iter()
        .flat_map(Path::ancestors)
        .find(|folder| folder.join(".git").exists() || folder.join(".jj").exists());
    match working_copy {
        Some(folder) => {
            Err(SigningKeyError::InsideWorkingCopy { path: path.to_path_buf(), working_copy: folder.to_path_buf() })
        }
        None => Ok(()),
    }
}
