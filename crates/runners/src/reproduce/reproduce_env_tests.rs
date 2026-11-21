use std::ffi::OsString;

use super::reproduce_env::reproduce_env;

#[test]
fn keeps_exactly_the_allowlist() {
    let expected: Vec<OsString> = ["PATH", "LANG", "LC_ALL", "LC_CTYPE", "TZ", "TERM", "USER", "LOGNAME", "SHELL"]
        .iter()
        .map(OsString::from)
        .collect();
    assert_eq!(reproduce_env(), expected);
}
