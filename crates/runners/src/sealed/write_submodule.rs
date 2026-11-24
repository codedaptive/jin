//! `write_submodule`: one clean submodule entry (a declared submodule or a nested repository) written into the
//! sealed copy as the state it was read in.
//!
//! No sibling unit tests: it makes real folders and runs git, so the zone integration tests (ZITs) in
//! `tests/run_check` prove it.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use ccvcslib::{GitVcs, Vcs};

use super::copy_submodule::copy_submodule;
use crate::cover::own_top;

/// Writes the entry read from `source` at `dest` with `commit` (its commit, or a declared one's pin) and returns
/// whether `dest` is now a checkout of `commit`. A folder that is its own top with a commit is cloned at it
/// (`copy_submodule`). A nested repository with no commit (`commit` empty, not `declared`; clean, so it holds
/// nothing) is an empty repository. A `declared` submodule that is not its own top is not checked out, and is
/// mirrored: an empty folder when `source` is one, nothing when it is absent; its pin is the caller's to record.
pub(crate) fn write_submodule(source: &Path, dest: &Path, commit: &str, declared: bool) -> Result<bool, String> {
    let present = match fs::symlink_metadata(source) {
        Ok(_) => true,
        Err(err) if err.kind() == ErrorKind::NotFound => false,
        Err(err) => return Err(format!("could not read {}: {err}", source.display())),
    };
    if present && !commit.is_empty() && own_top(source)? {
        copy_submodule(source, dest, commit)?;
        return Ok(true);
    }
    if present {
        fs::create_dir(dest).map_err(|err| format!("could not make {}: {err}", dest.display()))?;
    }
    if !declared {
        GitVcs::default().make_repository(dest).map_err(|err| format!("could not make the sealed copy: {err}"))?;
    }
    Ok(false)
}
