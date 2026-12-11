use std::ffi::OsString;

pub(crate) fn reproduce_env(windows: bool, caller_env: &[String]) -> Vec<OsString> {
    let mut names = vec![
        "PATH", "LANG", "LC_ALL", "LC_CTYPE", "TZ", "TERM", "USER", "LOGNAME", "SHELL", "RUSTUP_HOME", "CARGO_HOME",
    ];
    if windows {
        names.extend(["SYSTEMROOT", "SYSTEMDRIVE", "WINDIR", "COMSPEC", "PATHEXT", "USERNAME"]);
    }
    names.into_iter().chain(caller_env.iter().map(String::as_str)).map(OsString::from).collect()
}
