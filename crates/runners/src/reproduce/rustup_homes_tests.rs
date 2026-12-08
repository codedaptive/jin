use super::rustup_homes::rustup_homes;
use std::path::Path;

#[test]
fn rustup_homes_keeps_set_values_and_finds_the_real_home_folders() {
    let rows = [
        ("unset with folders", Some("/home/u"), None, None,
            vec![("RUSTUP_HOME", "/home/u/.rustup"), ("CARGO_HOME", "/home/u/.cargo")]),
        ("set values win", Some("/home/u"), Some("/set/rustup"), Some("/set/cargo"),
            vec![("RUSTUP_HOME", "/set/rustup"), ("CARGO_HOME", "/set/cargo")]),
        ("mixed", Some("/home/u"), Some("/set/rustup"), None,
            vec![("RUSTUP_HOME", "/set/rustup"), ("CARGO_HOME", "/home/u/.cargo")]),
        ("no folders", Some("/home/empty"), None, None, vec![]),
        ("no home", None, None, None, vec![]),
        ("no home with set values", None, Some("/set/rustup"), Some("/set/cargo"),
            vec![("RUSTUP_HOME", "/set/rustup"), ("CARGO_HOME", "/set/cargo")]),
        ("rustup is a file", Some("/home/file"), None, None, vec![("CARGO_HOME", "/home/file/.cargo")]),
    ];
    let directories = ["/home/u/.rustup", "/home/u/.cargo", "/home/file/.cargo"];
    for (label, home, rustup, cargo, expected) in rows {
        let lookup = |name: &str| match name {
            "RUSTUP_HOME" => rustup.map(Into::into),
            "CARGO_HOME" => cargo.map(Into::into),
            _ => None,
        };
        let is_dir = |path: &Path| directories.iter().any(|dir| path == Path::new(dir));
        let expected: Vec<(std::ffi::OsString, std::ffi::OsString)> =
            expected.into_iter().map(|(name, value)| (name.into(), value.into())).collect();
        assert_eq!(rustup_homes(&lookup, home.map(Path::new), &is_dir), expected, "{label}");
    }
}
