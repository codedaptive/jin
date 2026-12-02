//! `which_in`: where a program would be found on a given PATH and PATHEXT value. Looks at files only; runs nothing.

use std::ffi::OsStr;
use std::path::PathBuf;

use crate::is_executable::is_executable;
use crate::path_candidates::path_candidates;

/// `which` over given PATH and PATHEXT values, so tests can build their own: the first of `path_candidates` that is
/// an executable regular file. A program holding a path separator is checked as a path, without PATH; empty PATH
/// entries are skipped; with `pathext` given, its extensions are tried as `path_candidates` describes.
pub(crate) fn which_in(program: &OsStr, path_var: Option<&OsStr>, pathext: Option<&OsStr>) -> Option<PathBuf> {
    path_candidates(program, path_var, pathext).into_iter().find(|candidate| is_executable(candidate))
}
