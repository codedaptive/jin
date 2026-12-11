use std::ffi::OsString;

use super::reproduce_env::reproduce_env;

#[test]
fn keeps_exactly_the_allowlist() {
    let rows: [(bool, &[&str], &[&str]); 3] = [
        (
            false,
            &[],
            &["PATH", "LANG", "LC_ALL", "LC_CTYPE", "TZ", "TERM", "USER", "LOGNAME", "SHELL", "RUSTUP_HOME", "CARGO_HOME"],
        ),
        (
            true,
            &[],
            &[
                "PATH",
                "LANG",
                "LC_ALL",
                "LC_CTYPE",
                "TZ",
                "TERM",
                "USER",
                "LOGNAME",
                "SHELL",
                "RUSTUP_HOME",
                "CARGO_HOME",
                "SYSTEMROOT",
                "SYSTEMDRIVE",
                "WINDIR",
                "COMSPEC",
                "PATHEXT",
                "USERNAME",
            ],
        ),
        (
            false,
            &["MODEL_DIR", "CACHE"],
            &[
                "PATH",
                "LANG",
                "LC_ALL",
                "LC_CTYPE",
                "TZ",
                "TERM",
                "USER",
                "LOGNAME",
                "SHELL",
                "RUSTUP_HOME",
                "CARGO_HOME",
                "MODEL_DIR",
                "CACHE",
            ],
        ),
    ];
    for (windows, caller_env, names) in rows {
        let caller_env: Vec<String> = caller_env.iter().map(|name| name.to_string()).collect();
        let expected: Vec<OsString> = names.iter().map(OsString::from).collect();
        assert_eq!(reproduce_env(windows, &caller_env), expected, "windows = {windows}, caller_env = {caller_env:?}");
    }
}
