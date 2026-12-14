//! What a path holds now.

use cjin_rows::blob_id;
use std::path::Path;

use cjin_rows::{ABSENT, DIRECTORY};
/// The state of `path`: `-` when absent, `d` for a directory, the git blob id of a file's bytes followed by `+x`
/// when it is executable, and, when `by_stat`, a file's size and modification time instead of its bytes (for the
/// many files outside the worktree a test loads).
pub(super) fn path_state(path: &Path, by_stat: bool) -> String {
    let Ok(meta) = std::fs::metadata(path) else {
        return ABSENT.to_string();
    };
    if meta.is_dir() {
        return DIRECTORY.to_string();
    }
    if by_stat {
        let mtime = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
        return format!("s{}:{}", meta.len(), mtime.map_or(0, |d| d.as_nanos()));
    }
    file_state(path, &meta, blob_id)
}

/// Include execute permission in both worktree and installed program states.
pub(super) fn file_state(path: &Path, meta: &std::fs::Metadata, hash: fn(&[u8]) -> String) -> String {
    let Ok(bytes) = std::fs::read(path) else {
        return ABSENT.to_string();
    };
    let mut state = hash(&bytes);
    if is_executable(meta) {
        state.push_str("+x");
    }
    state
}

#[cfg(unix)]
fn is_executable(meta: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn is_executable(_meta: &std::fs::Metadata) -> bool {
    false
}
