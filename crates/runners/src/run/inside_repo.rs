//! `inside_repo`: whether a program a run names is a file of the repository rather than an installed tool.

use std::path::{is_separator, Component, Path, PathBuf};

/// Whether `program` names a file in the repository whose top folder is one of `roots`. A bare name (no path
/// separator) is looked up on PATH, so it is never the repository's. Any other is taken from `cwd`, the folder the
/// run starts in (an absolute path stays itself), lexically normalised (a `.` dropped, a `..` removing the component
/// before it), and is the repository's when it starts with one of `roots`, whole component by whole component
/// (`/repository/x` is not under `/repo`), so a relative path that climbs out of the repository (`../shared/x` from
/// its top folder) is not.
pub(crate) fn inside_repo(program: &str, cwd: &Path, roots: &[&Path]) -> bool {
    if !program.chars().any(is_separator) {
        return false;
    }
    let mut normal = PathBuf::new();
    for component in cwd.join(program).components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                normal.pop();
            }
            other => normal.push(other),
        }
    }
    roots.iter().any(|root| normal.starts_with(root))
}
