use super::rustup_homes::rustup_homes;
use std::ffi::OsString;
use std::path::Path;

#[test]
fn rustup_homes_finds_rustup_and_never_the_real_home_cargo() {
    // (case, home, RUSTUP_HOME set, CARGO_HOME set, cargo_home given, the pairs)
    let rows = [
        ("unset with folders, no cargo home", Some("/home/u"), None, None, None,
            vec![("RUSTUP_HOME", "/home/u/.rustup")]),
        ("unset with a cargo home", Some("/home/u"), None, None, Some("/jin/cargo"),
            vec![("RUSTUP_HOME", "/home/u/.rustup"), ("CARGO_HOME", "/jin/cargo")]),
        ("set values win over both", Some("/home/u"), Some("/set/rustup"), Some("/set/cargo"), Some("/jin/cargo"),
            vec![("RUSTUP_HOME", "/set/rustup"), ("CARGO_HOME", "/set/cargo")]),
        ("a real home .cargo folder is never used", Some("/home/cargo-only"), None, None, None, vec![]),
        ("no home", None, None, None, None, vec![]),
        ("no home with a cargo home", None, None, None, Some("/jin/cargo"), vec![("CARGO_HOME", "/jin/cargo")]),
        ("rustup is a file", Some("/home/file"), None, None, None, vec![]),
    ];
    let directories = ["/home/u/.rustup", "/home/u/.cargo", "/home/cargo-only/.cargo", "/home/file/.cargo"];
    for (label, home, rustup, cargo, cargo_home, expected) in rows {
        let lookup = |name: &str| match name {
            "RUSTUP_HOME" => rustup.map(Into::into),
            "CARGO_HOME" => cargo.map(Into::into),
            _ => None,
        };
        let is_dir = |path: &Path| directories.iter().any(|dir| path == Path::new(dir));
        let expected: Vec<(OsString, OsString)> =
            expected.into_iter().map(|(name, value)| (name.into(), value.into())).collect();
        assert_eq!(
            rustup_homes(&lookup, home.map(Path::new), &is_dir, cargo_home.map(Path::new)),
            expected,
            "{label}"
        );
    }
}
