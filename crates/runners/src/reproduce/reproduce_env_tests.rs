use std::ffi::OsString;

use super::reproduce_env::reproduce_env;

#[test]
fn keeps_exactly_the_allowlist() {
    let rows: [(bool, &[&str]); 2] = [
        (false, &["PATH", "LANG", "LC_ALL", "LC_CTYPE", "TZ", "TERM", "USER", "LOGNAME", "SHELL", "RUSTUP_HOME", "CARGO_HOME"]),
        (
            true,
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
    ];
    for (windows, names) in rows {
        let expected: Vec<OsString> = names.iter().map(OsString::from).collect();
        assert_eq!(reproduce_env(windows), expected, "windows = {windows}");
    }
}
