//! `submodule_content`: a submodule's commit and its changes not yet committed.
//!
//! It starts git, so it has no unit tests; tests/run_check proves it.

use std::path::Path;

use super::git_stdout::git_stdout;

/// The commit the submodule checked out at `dir` is on, and `git diff HEAD --binary` there: its changes not yet
/// committed, staged or not, empty when it is clean. A submodule with no commit is an error.
pub(crate) fn submodule_content(dir: &Path) -> Result<(String, Vec<u8>), String> {
    let commit = procio::rev_parse(dir, "HEAD")
        .map_err(|err| err.to_string())?
        .ok_or_else(|| "it has no commit at HEAD".to_owned())?;
    let uncommitted = git_stdout(dir, &["diff", "HEAD", "--binary"])?;
    Ok((commit.to_string(), uncommitted))
}
