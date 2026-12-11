use super::rustup_homes::rustup_homes;
use std::path::{Path, PathBuf};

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
        // Compared as paths: Path::join puts the platform's separator before .rustup (`/home/u\.rustup` on Windows),
        // and Path equality compares components, so `/home/u/.rustup` names the same folder on every platform.
        let (got_rustup, got_cargo) = rustup_homes(&lookup, home.map(Path::new), &is_dir, Path::new(cargo_home));
        let actual = (got_rustup.map(PathBuf::from), PathBuf::from(got_cargo));
        assert_eq!(actual, (expected_rustup.map(PathBuf::from), PathBuf::from(expected_cargo)), "{label}");
    }
}
