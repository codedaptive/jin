//! `program_in_folder`: where a program a run starts from `folder` is found.

use std::ffi::{OsStr, OsString};
use std::path::{is_separator, Path};

/// `program` as a run from `folder` finds it. A relative program holding a path separator (`./scripts/lint.sh`) is
/// joined to `folder`, so it does not depend on Tensile's own folder: which of the two folders the system looks a
/// relative program up from, Tensile's or the run's, differs by platform. A bare name, which PATH looks up, and an
/// absolute path stay as written.
pub(crate) fn program_in_folder(program: &OsStr, folder: &Path) -> OsString {
    if program.to_string_lossy().chars().any(is_separator) && Path::new(program).is_relative() {
        folder.join(program).into_os_string()
    } else {
        program.to_owned()
    }
}
