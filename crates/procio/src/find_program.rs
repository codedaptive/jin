//! `find_program`: the file a command's program names, found on the PATH (and on Windows the PATHEXT) the command
//! itself will see, under the platform's rules. Pure: the inherited environment and the "is a program" check are
//! given, and it reads nothing else except the process's current folder, to make a relative cwd absolute and, on
//! Windows with a cwd set, a relative PATH entry.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use crate::path_candidates::path_candidates;
use crate::Cmd;

/// Windows' PATHEXT when none is set.
const DEFAULT_PATHEXT: &str = ".COM;.EXE;.BAT;.CMD";

/// The first of `path_candidates(cmd.program, PATH, PATHEXT)`, placed under `cmd.cwd` when one applies (below), for
/// which `is_program` holds; `None` when none does.
///
/// `windows` selects the platform's rules. PATH is the value the command will see, built in `command_for`'s order
/// (see `seen`); on Windows its names compare ignoring ASCII case, elsewhere exactly. On Windows PATHEXT is the value
/// the command will see, else `inherited`'s, else Windows' default: PATHEXT says which kinds of file this machine can
/// run, not where the run may look, so a clean run whose kept list leaves PATHEXT out still finds `npm.cmd`.
/// Elsewhere PATHEXT is never read and the name is tried as given.
///
/// With `cmd.cwd` set, a relative candidate is placed (see `placement`; an absolute one keeps its own path), and
/// `is_program` is asked about the placed path, which the function returns. A program holding a path separator is
/// joined onto that cwd: the child runs there, so it names a file under it, as the OS does on unix after the chdir.
/// A bare name found through a relative PATH entry is joined onto the cwd under unix rules, since std's unix spawn
/// changes to the cwd before it searches PATH (proved by `a_relative_path_entry_is_searched_under_the_cwd` in
/// tests/run.rs); under Windows rules it is made absolute against this process's folder, where CreateProcess
/// resolves it. Without a cwd every candidate is returned as found.
pub(crate) fn find_program(
    cmd: &Cmd,
    kept: Option<&[(OsString, OsString)]>,
    extra: &[(OsString, OsString)],
    inherited: impl Fn(&OsStr) -> Option<OsString>,
    is_program: impl Fn(&Path) -> bool,
    windows: bool,
) -> Option<PathBuf> {
    let pathext = windows.then(|| {
        seen("PATHEXT", cmd, kept, extra, &inherited, windows)
            .or_else(|| inherited(OsStr::new("PATHEXT")))
            .unwrap_or_else(|| OsString::from(DEFAULT_PATHEXT))
    });
    let path = seen("PATH", cmd, kept, extra, &inherited, windows);
    let separator = cmd.program.as_encoded_bytes().iter().any(|&b| std::path::is_separator(char::from(b)));
    path_candidates(&cmd.program, path.as_deref(), pathext.as_deref())
        .into_iter()
        .map(|candidate| placement(cmd.cwd.as_deref(), separator, windows, candidate))
        .find(|candidate| is_program(candidate))
}

/// Where the spawn will look for `candidate` when the child runs in `cwd`. Under `cwd` (see `placed`) for a program
/// holding a separator, and under unix rules for a bare one too. A bare name under Windows rules: absolute against
/// this process's folder (kept as is if that fails), because `command_for` starts the returned path, and one
/// absolute path keeps cmd.exe, which would read a relative .cmd against the child's cwd, on the file checked here.
fn placement(cwd: Option<&Path>, separator: bool, windows: bool, candidate: PathBuf) -> PathBuf {
    match cwd {
        None => candidate,
        Some(_) if candidate.is_absolute() => candidate,
        Some(cwd) if separator || !windows => placed(cwd, &candidate),
        Some(_) => std::path::absolute(&candidate).unwrap_or(candidate),
    }
}

/// `candidate` under `cwd`, made absolute when a relative cwd leaves it relative (kept as joined if that fails).
/// Absolute because std starts a .bat or .cmd through cmd.exe, which runs in the child's cwd and would apply a
/// relative cwd a second time. `Path::join` keeps an absolute candidate as it is.
fn placed(cwd: &Path, candidate: &Path) -> PathBuf {
    let joined = cwd.join(candidate);
    if joined.is_absolute() {
        return joined;
    }
    std::path::absolute(&joined).unwrap_or(joined)
}

/// The value of `name` in the command's environment, in `command_for`'s order with a later step winning: the base
/// (`kept` when given, else `inherited`), then `extra`, then `cmd.env_remove`, then `cmd.env`; within a list the
/// last entry wins. Names compare ignoring ASCII case when `windows`, as Windows' do, and exactly otherwise. Read
/// from the last step back, the first step that mentions the name decides.
pub(crate) fn seen(
    name: &str,
    cmd: &Cmd,
    kept: Option<&[(OsString, OsString)]>,
    extra: &[(OsString, OsString)],
    inherited: &impl Fn(&OsStr) -> Option<OsString>,
    windows: bool,
) -> Option<OsString> {
    let same = |key: &OsStr| if windows { key.eq_ignore_ascii_case(name) } else { key == name };
    let last = |list: &[(OsString, OsString)]| {
        list.iter().rev().find(|(key, _)| same(key)).map(|(_, value)| value.clone())
    };
    if let Some(value) = last(&cmd.env) {
        return Some(value);
    }
    if cmd.env_remove.iter().any(|key| same(key)) {
        return None;
    }
    last(extra).or_else(|| match kept {
        Some(kept) => last(kept),
        None => inherited(OsStr::new(name)),
    })
}
