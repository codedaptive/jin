use super::support::{check, TempDir};
use checks::Kind;
use receipts::Verdict;
use runners::{run_reach_and_versions, RunOptions, Watch};
use std::fs;
use std::process::Command;
use std::time::Duration;

#[test]
fn pytest_reach_runs_only_selected_file_without_missing_tests() {
    if !Command::new("pytest").arg("--version").output().is_ok_and(|out| out.status.success()) {
        eprintln!("pytest --version cannot be run; skipping pytest zone test");
        return;
    }
    let dir = TempDir::new();
    fs::write(dir.path("test_a.py"), "def test_x():\n    assert True\n").unwrap();
    fs::write(dir.path("test_b.py"), "def test_y():\n    assert True\n").unwrap();
    let mut check = check(Kind::Test, Some("pytest"), &["pytest", "-p", "no:cacheprovider"]);
    check.env.insert("PYTHONDONTWRITEBYTECODE".into(), "1".into());
    let options = RunOptions {
        last_tests: Some(vec!["test_a.py::test_x".into(), "test_b.py::test_y".into()]),
        ..RunOptions::default()
    };
    let watch = Watch {
        hang_window: Watch::default().hang_window,
        tick: Duration::from_millis(100),
        kill_grace: Duration::from_secs(1),
        alive_every: None,
        pass_through: false,
    };
    let (result, _) = run_reach_and_versions(
        &check,
        &["test_a.py".into()],
        &dir.path(""),
        &dir.outside("output.log"),
        &dir.outside("scratch"),
        &watch,
        &options,
    ).expect("pytest can run a set of files");
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    assert_eq!(result.entries.iter().map(|entry| entry.name.as_str()).collect::<Vec<_>>(), ["test_a.py::test_x"]);
    assert!(result.missing.is_empty(), "{:?}", result.missing);
}

#[test]
fn cargo_reach_selects_targets_when_package_has_no_doctests() {
    let package = "[package]\nname = \"p\"\nversion = \"0.1.0\"\n";
    let root_workspace = "[package]\nname = \"root\"\nversion = \"0.1.0\"\n\n[workspace]\nmembers = [\"adder\"]\n";
    let root_with_path_dependency =
        "[package]\nname = \"root\"\nversion = \"0.1.0\"\n\n[dependencies]\nadder = { path = \"adder\" }\n";
    let rows = [
        ("library with plain docs", package, Some(("src/lib.rs", "/// Adds.\npub fn f() {}\n")),
            "cargo test", "tests/x.rs", Some("cargo test --lib --bins --examples --test x")),
        ("binary without library", package, Some(("src/main.rs", "fn main() {}\n")),
            "cargo test", "tests/x.rs", Some("cargo test --bins --examples --test x")),
        ("library with doctest", package, Some(("src/lib.rs", "/// ```\n/// assert!(true);\n/// ```\npub fn f() {}\n")),
            "cargo test", "tests/x.rs", None),
        ("library with text block", package, Some(("src/lib.rs", "/// ```text\n/// x\n/// ```\npub fn f() {}\n")),
            "cargo test", "tests/x.rs", Some("cargo test --lib --bins --examples --test x")),
        ("virtual workspace", "[workspace]\nmembers = [\"a\"]\n", None, "cargo test", "tests/x.rs", None),
        ("package root that is also a workspace, -p a member", root_workspace, Some(("src/main.rs", "fn main() {}\n")),
            "cargo test -p adder", "adder/tests/x.rs", None),
        ("single package root, -p a path dependency", root_with_path_dependency, Some(("src/lib.rs", "pub fn f() {}\n")),
            "cargo test -p adder", "adder/tests/x.rs", None),
        ("single package root, -p its own name", root_with_path_dependency, Some(("src/lib.rs", "pub fn f() {}\n")),
            "cargo test -p root", "tests/x.rs", Some("cargo test -p root --lib --bins --examples --test x")),
    ];
    let mut failed = Vec::new();
    for (name, manifest, source, run, file, expected) in rows {
        let result = std::panic::catch_unwind(|| {
            let dir = TempDir::new();
            fs::write(dir.path("Cargo.toml"), manifest).unwrap();
            if let Some((path, contents)) = source {
                fs::create_dir(dir.path("src")).unwrap();
                fs::write(dir.path(path), contents).unwrap();
            }
            let check = check(Kind::Test, Some("cargo"), &run.split_whitespace().collect::<Vec<_>>());
            let files = [file.to_owned()];
            assert_eq!(
                runners::reach_command(&check, &files, &dir.path("")),
                expected.map(|words| words.split_whitespace().map(str::to_owned).collect()),
                "{name}",
            );
        });
        if result.is_err() {
            eprintln!("FAIL: {name}");
            failed.push(name);
        } else {
            eprintln!("PASS: {name}");
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

#[test]
fn swift_reach_cannot_run_a_set_of_files() {
    let dir = TempDir::new();
    let check = check(Kind::Test, Some("swift"), &["swift", "test"]);
    assert!(run_reach_and_versions(
        &check,
        &["Tests/AT/AT.swift".into()],
        &dir.path(""),
        &dir.outside("output.log"),
        &dir.outside("scratch"),
        &Watch::default(),
        &RunOptions::default(),
    ).is_none());
}
