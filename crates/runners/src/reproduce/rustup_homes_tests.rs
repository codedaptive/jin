use super::rustup_homes::rustup_homes;
use std::ffi::OsString;
use std::path::Path;

#[test]
fn rustup_homes_finds_rustup_and_never_the_real_home_cargo() {
    // (case, home, RUSTUP_HOME set, CARGO_HOME set, cargo_home given, (RUSTUP_HOME value, CARGO_HOME value))
    let rows = [
        ("unset with a cargo home", Some("/home/u"), None, None, "/jin/cargo",
            (Some("/home/u/.rustup"), "/jin/cargo")),
        ("set values win over both", Some("/home/u"), Some("/set/rustup"), Some("/set/cargo"), "/jin/cargo",
            (Some("/set/rustup"), "/set/cargo")),
        ("a real home .cargo folder is never used", Some("/home/cargo-only"), None, None, "/jin/cargo",
            (None, "/jin/cargo")),
        ("no home with a cargo home", None, None, None, "/jin/cargo", (None, "/jin/cargo")),
    ];
    let directories = ["/home/u/.rustup", "/home/u/.cargo", "/home/cargo-only/.cargo"];
    for (label, home, rustup, cargo, cargo_home, (expected_rustup, expected_cargo)) in rows {
        let lookup = |name: &str| match name {
            "RUSTUP_HOME" => rustup.map(Into::into),
            "CARGO_HOME" => cargo.map(Into::into),
            _ => None,
        };
        let is_dir = |path: &Path| directories.iter().any(|dir| path == Path::new(dir));
        let expected: (Option<OsString>, OsString) = (expected_rustup.map(Into::into), expected_cargo.into());
        assert_eq!(rustup_homes(&lookup, home.map(Path::new), &is_dir, Path::new(cargo_home)), expected, "{label}");
    }
}
