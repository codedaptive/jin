//! `resolve_program`: the file a command's program names under Windows' rules, found on the PATH and PATHEXT the
//! command itself will see. Pure apart from the process's current folder; the details are in `find_program`.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use crate::find_program::find_program;
use crate::Cmd;

/// The program `cmd` starts under Windows' rules (names ignoring case, PATHEXT tried): the one lookup `command_for`
/// uses for the spawn and `run` uses for its NotFound and Spawn errors there. See `find_program`.
pub(crate) fn resolve_program(
    cmd: &Cmd,
    kept: Option<&[(OsString, OsString)]>,
    extra: &[(OsString, OsString)],
    inherited: impl Fn(&OsStr) -> Option<OsString>,
    is_program: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    find_program(cmd, kept, extra, inherited, is_program, true)
}
