//! `file_bytes`: a covered file's bytes, read when they are needed rather than held by the folder read.
//!
//! It reads real files and starts git, so it has no unit tests; the ZITs tests/run_check/package_cover.rs,
//! tests/run_check/way_finding.rs, tests/run_check/left_out_key.rs and tests/run_check/pattern_left_out_key.rs prove
//! it.

use std::io::ErrorKind;
use std::path::Path;

use ccvcslib::{GitVcs, Vcs};

/// The bytes of the file at `path` (repository-relative, with `/`) under `repo_root`. A `left_out` path, one the
/// folder's sparse patterns leave out, keys by the content the index (git) or `@` (jj) holds, so its bytes are the
/// blob `id` from git's object store, never the disk copy, even when its file is on disk. Any other path is read from
/// disk; one not on disk when it is read (deleted since the folder was read) is read from the store by `id` too.
/// Each error names the path.
pub(crate) fn file_bytes(repo_root: &Path, path: &str, id: &str, left_out: bool) -> Result<Vec<u8>, String> {
    if left_out {
        return stored_bytes(repo_root, path, id);
    }
    match std::fs::read(repo_root.join(path)) {
        Ok(bytes) => Ok(bytes),
        Err(err) if err.kind() == ErrorKind::NotFound => stored_bytes(repo_root, path, id),
        Err(err) => Err(format!("could not read {path}: {err}")),
    }
}

/// The blob `id` for `path` from git's object store under `repo_root`.
fn stored_bytes(repo_root: &Path, path: &str, id: &str) -> Result<Vec<u8>, String> {
    GitVcs::default()
        .stored_contents(repo_root, &[id.to_owned()])
        .map_err(|err| format!("could not read {path} from git's object store: {err}"))?
        .pop()
        .ok_or_else(|| format!("git's object store gave no bytes for {path}"))
}
