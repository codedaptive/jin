// codechi:test zut
use super::caller_home;
use std::ffi::OsString;

#[test]
fn the_home_is_home_or_userprofile_on_windows() {
    for (case, vars, windows, expected) in [
        ("HOME set", &[("HOME", "/home/me")][..], false, Some("/home/me")),
        ("no HOME", &[("USERPROFILE", "/users/me")], false, None),
        ("USERPROFILE on Windows", &[("HOME", "/home/me"), ("USERPROFILE", "/users/me")], true, Some("/users/me")),
        ("HOME alone on Windows", &[("HOME", "/home/me")], true, None),
    ] {
        let var = |name: &str| -> Option<OsString> {
            vars.iter().find(|(known, _)| *known == name).map(|(_, value)| OsString::from(value))
        };
        assert_eq!(caller_home(&var, windows), expected.map(OsString::from), "{case}");
    }
}
