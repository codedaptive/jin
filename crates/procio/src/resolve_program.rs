//! `resolve_program`: the file a command's program names on Windows, found on the PATH and PATHEXT the command
//! itself will see. Pure: the inherited environment and the "is a program" check are given.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use crate::path_candidates::path_candidates;
use crate::Cmd;

/// Windows' PATHEXT when none is set.
const DEFAULT_PATHEXT: &str = ".COM;.EXE;.BAT;.CMD";

/// The first of `path_candidates(cmd.program, PATH, PATHEXT)` for which `is_program` holds; `None` when none does.
///
/// PATH is the value the command will see, built in `command_for`'s order (see `seen`). PATHEXT is the value the
/// command will see, else `inherited`'s, else Windows' default: PATHEXT says which kinds of file this machine can
/// run, not where the run may look, so a clean run whose kept list leaves PATHEXT out still finds `npm.cmd`.
pub(crate) fn resolve_program(
    cmd: &Cmd,
    kept: Option<&[(OsString, OsString)]>,
    extra: &[(OsString, OsString)],
    inherited: impl Fn(&OsStr) -> Option<OsString>,
    is_program: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    let pathext = seen("PATHEXT", cmd, kept, extra, &inherited)
        .or_else(|| inherited(OsStr::new("PATHEXT")))
        .unwrap_or_else(|| OsString::from(DEFAULT_PATHEXT));
    let path = seen("PATH", cmd, kept, extra, &inherited);
    path_candidates(&cmd.program, path.as_deref(), Some(&pathext)).into_iter().find(|candidate| is_program(candidate))
}

/// The value of `name` in the command's environment, in `command_for`'s order with a later step winning: the base
/// (`kept` when given, else `inherited`), then `extra`, then `cmd.env_remove`, then `cmd.env`; within a list the
/// last entry wins. Names compare ignoring ASCII case, as Windows' do. Read from the last step back, the first step
/// that mentions the name decides.
fn seen(
    name: &str,
    cmd: &Cmd,
    kept: Option<&[(OsString, OsString)]>,
    extra: &[(OsString, OsString)],
    inherited: &impl Fn(&OsStr) -> Option<OsString>,
) -> Option<OsString> {
    let last = |list: &[(OsString, OsString)]| {
        list.iter().rev().find(|(key, _)| key.eq_ignore_ascii_case(name)).map(|(_, value)| value.clone())
    };
    if let Some(value) = last(&cmd.env) {
        return Some(value);
    }
    if cmd.env_remove.iter().any(|key| key.eq_ignore_ascii_case(name)) {
        return None;
    }
    last(extra).or_else(|| match kept {
        Some(kept) => last(kept),
        None => inherited(OsStr::new(name)),
    })
}
