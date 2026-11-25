//! `reproduce_env`: the inherited variables a reproduced run keeps (spec s14).

use std::ffi::OsString;

/// The variables a reproduced check keeps from Tensile's environment, all others gone: orchestrate's allowlist
/// (`scripts/measurements.ts`). An allowlist rather than a list to remove, so a variable nobody thought of (a token,
/// a tool's own setting) cannot change the run or leak into it; these few are what a program needs to be found,
/// print text and know the time zone and its user. `HOME`, the `XDG_*` homes and `TMPDIR` are not on it: procio's
/// scratch home sets them to a new empty folder.
///
/// With `windows`, the list goes on with what Windows needs to start a program: `SYSTEMROOT` for the system DLLs and
/// Winsock, `SYSTEMDRIVE` and `WINDIR` for the system folders, `COMSPEC` and `PATHEXT` for a program the check starts
/// that runs `cmd.exe` (`COMSPEC` is where it finds `cmd.exe`, and `cmd.exe` uses `PATHEXT` to find and run `.cmd` and
/// `.bat` files such as `npm.cmd`), and `USERNAME`, Windows' `USER`. procio matches these names case-insensitively on
/// Windows, and its scratch home sets `USERPROFILE`, `APPDATA`, `LOCALAPPDATA`, `TEMP`, `TMP` and, for a home on a
/// drive, `HOMEDRIVE` and `HOMEPATH`, so those are not on the list either.
pub(crate) fn reproduce_env(windows: bool) -> Vec<OsString> {
    let mut names = vec!["PATH", "LANG", "LC_ALL", "LC_CTYPE", "TZ", "TERM", "USER", "LOGNAME", "SHELL"];
    if windows {
        names.extend(["SYSTEMROOT", "SYSTEMDRIVE", "WINDIR", "COMSPEC", "PATHEXT", "USERNAME"]);
    }
    names.into_iter().map(OsString::from).collect()
}
