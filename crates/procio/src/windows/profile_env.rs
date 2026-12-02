//! `profile_env`: the Windows variables that point a program at its scratch home.

use std::ffi::OsString;
use std::path::Path;

/// The Windows names of home, pointing into `home`. USERPROFILE, APPDATA, LOCALAPPDATA, TEMP and TMP always do, so
/// a kept inherited value of those never leads a program back to the user's own profile. HOMEDRIVE and HOMEPATH are
/// set only when `home` is on a drive letter, so for a home on a share a kept HOMEDRIVE/HOMEPATH still names the
/// user's own:
/// - USERPROFILE is `home`: Windows programs, and Rust's `home_dir`, read their home from it.
/// - APPDATA is `home\AppData\Roaming` and LOCALAPPDATA `home\AppData\Local`: where Windows programs keep their
///   config and caches.
/// - TEMP and TMP are `home\tmp`, the `tmp` folder `make_scratch_home` makes: Windows takes its temp folder from
///   TMP, then TEMP, so the program's temp files go with the home when it is removed.
/// - HOMEDRIVE is the drive (`C:`) and HOMEPATH the rest of `home`: the older form of home some programs still
///   build. Set only when `home`'s text starts with an ASCII letter and `:`; a home on a share (`\\server\share`)
///   has no drive, and a home whose name is not Unicode gets neither, since it cannot be split as text.
///
/// The paths are built by appending `\`-joined text, not with `Path::join`, so they are Windows paths on every host
/// (the tests run on unix too).
pub(crate) fn profile_env(home: &Path) -> Vec<(OsString, OsString)> {
    let under = |rest: &str| {
        let mut path = home.as_os_str().to_os_string();
        path.push(rest);
        path
    };
    let mut env: Vec<(OsString, OsString)> = vec![
        ("USERPROFILE".into(), home.as_os_str().to_os_string()),
        ("APPDATA".into(), under(r"\AppData\Roaming")),
        ("LOCALAPPDATA".into(), under(r"\AppData\Local")),
        ("TEMP".into(), under(r"\tmp")),
        ("TMP".into(), under(r"\tmp")),
    ];
    let on_drive = |text: &&str| matches!(text.as_bytes(), [letter, b':', ..] if letter.is_ascii_alphabetic());
    if let Some(text) = home.to_str().filter(on_drive) {
        // The first two bytes are ASCII, so splitting the text after them is on a character boundary.
        let (drive, path) = text.split_at(2);
        env.push(("HOMEDRIVE".into(), drive.into()));
        env.push(("HOMEPATH".into(), path.into()));
    }
    env
}
