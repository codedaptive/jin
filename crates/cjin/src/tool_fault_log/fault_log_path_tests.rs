// codechi:test zut
use super::fault_log_path;
use std::ffi::OsStr;
use std::path::PathBuf;

#[test]
fn the_log_is_under_the_home_folder_alone() {
    for (case, home, expected) in [
        ("the call's home", Some("/home/me"), Some("/home/me/.local/state/code-chi/tool-faults.log")),
        ("no home", None, None),
        ("empty home", Some(""), None),
    ] {
        assert_eq!(fault_log_path(home.map(OsStr::new)), expected.map(PathBuf::from), "{case}");
    }
}
