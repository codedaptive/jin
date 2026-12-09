//! `file_bytes`: a covered file's bytes, read when they are needed rather than held by the folder read.
//!
//! It reads real files and starts git, so it has no unit tests; the ZITs tests/run_check/package_cover.rs,
//! tests/run_check/way_finding.rs and tests/run_check/left_out_key.rs prove it.

use std::io::ErrorKind;
use std::path::Path;

use ccvcslib::{GitVcs, Vcs};

/// The bytes of the file at `path` (repository-relative, with `/`) under `repo_root`, read from disk. A path not on
/// disk when it is read is one the folder's sparse patterns leave out whose file is absent, or one deleted since the
/// folder was read; its bytes are the blob `id` from git's object store. Each error names the path.
pub(crate) fn file_bytes(repo_root: &Path, path: &str, id: &str) -> Result<Vec<u8>, String> {
    match std::fs::read(repo_root.join(path)) {
        Ok(bytes) => Ok(bytes),
        Err(err) if err.kind() == ErrorKind::NotFound => GitVcs::default()
            .stored_contents(repo_root, &[id.to_owned()])
            .map_err(|err| format!("could not read {path} from git's object store: {err}"))?
            .pop()
            .ok_or_else(|| format!("git's object store gave no bytes for {path}")),
        Err(err) => Err(format!("could not read {path}: {err}")),
    }
}
