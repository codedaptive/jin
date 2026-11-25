//! `scratch_env`: the variables that point a program at its scratch home.

use std::ffi::OsString;
use std::path::Path;

/// HOME is `home`; XDG_CONFIG_HOME, XDG_DATA_HOME, XDG_CACHE_HOME and XDG_STATE_HOME are their usual places under
/// it, and TMPDIR is `home/tmp`. They are set explicitly so that a kept XDG_* or TMPDIR can never point the program
/// back at the user's own config, data, cache or temp folder, and so that its temp files go with the home when it is
/// removed (Tensile removes what it started). XDG_RUNTIME_DIR is not set: it must be a per-user runtime folder with
/// mode 0700, so the kept list decides it.
///
/// These six are set on every platform: cross-platform tools such as Git for Windows read HOME and
/// XDG_CONFIG_HOME on Windows too. On Windows the Windows names of home follow them (USERPROFILE, APPDATA,
/// LOCALAPPDATA, TEMP, TMP and, for a home on a drive, HOMEDRIVE and HOMEPATH; see `profile_env`).
pub(crate) fn scratch_env(home: &Path) -> Vec<(OsString, OsString)> {
    let env = [
        ("HOME", home.to_path_buf()),
        ("XDG_CONFIG_HOME", home.join(".config")),
        ("XDG_DATA_HOME", home.join(".local/share")),
        ("XDG_CACHE_HOME", home.join(".cache")),
        ("XDG_STATE_HOME", home.join(".local/state")),
        ("TMPDIR", home.join("tmp")),
    ]
    .into_iter()
    .map(|(name, path)| (name.into(), path.into_os_string()));
    #[cfg(windows)]
    let env = env.chain(crate::windows::profile_env::profile_env(home));
    env.collect()
}
