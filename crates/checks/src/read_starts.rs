//! Works out the repository file a check's command starts.

use crate::is_never_covered::is_never_covered;
use crate::resolve_path::resolve_path;

/// The repository-relative file `run[0]` names, when it is a path (it contains `/`), resolves inside the
/// repository from the file's folder `dir`, is a file the repository has (`in_repo`, the caller's answer from git)
/// and is not a path `is_never_covered` names (a `jin.toml`, or a file under `validation/jin` or `.jin`). A program
/// found on `PATH`, or a path that leaves the repository, is not an error: it is simply not covered.
pub(crate) fn read_starts(run: &[String], dir: &str, in_repo: &dyn Fn(&str) -> bool) -> Option<String> {
    let program = run.first().filter(|p| p.contains('/'))?;
    // The offset only places an error, and the error is dropped here.
    resolve_path(dir, program, false, 0).ok().filter(|p| in_repo(p) && !is_never_covered(p))
}

#[cfg(test)]
#[path = "read_starts_tests.rs"]
mod read_starts_tests;
