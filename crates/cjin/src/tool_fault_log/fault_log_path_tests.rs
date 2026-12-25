// codechi:test zut
use super::fault_log_path;
use std::ffi::OsString;
use std::path::PathBuf;

#[test]
fn the_log_is_under_the_home_folder_alone() {
    let home = Some("/home/me/.local/state/code-chi/tool-faults.log");
    let profile = Some("/users/me/.local/state/code-chi/tool-faults.log");
    for (case, vars, windows, expected) in [
        ("HOME", &[("HOME", "/home/me")][..], false, home),
        ("HOME before USERPROFILE", &[("HOME", "/home/me"), ("USERPROFILE", "/users/me")], true, home),
        ("USERPROFILE on Windows", &[("USERPROFILE", "/users/me")], true, profile),
        ("empty HOME on Windows", &[("HOME", ""), ("USERPROFILE", "/users/me")], true, profile),
        ("USERPROFILE elsewhere", &[("USERPROFILE", "/users/me")], false, None),
        ("XDG_STATE_HOME beside HOME", &[("HOME", "/home/me"), ("XDG_STATE_HOME", "/xdg")], false, home),
        ("XDG_STATE_HOME alone", &[("XDG_STATE_HOME", "/xdg")], false, None),
        ("LOCALAPPDATA alone", &[("LOCALAPPDATA", "/local")], true, None),
    ] {
        let var = |name: &str| -> Option<OsString> {
            vars.iter().find(|(known, _)| *known == name).map(|(_, value)| OsString::from(value))
        };
        assert_eq!(fault_log_path(&var, windows), expected.map(PathBuf::from), "{case}");
    }
}
