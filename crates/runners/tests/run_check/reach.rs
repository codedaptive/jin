use super::support::{check, require_tool, TempDir};
use checks::{Check, Kind};
use receipts::Verdict;
use runners::{run_reach_or_reason, RunOptions, Watch};
use std::fs;
use std::time::Duration;

#[test]
fn pytest_reach_runs_only_selected_file_without_missing_tests() {
    require_tool("pytest");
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
        tick: Duration::from_millis(100),
        kill_grace: Duration::from_secs(1),
        alive_every: None,
        pass_through: false,
    };
    let (result, _, _) = run_reach_or_reason(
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
    let core = format!("{package}[lib]\npath = \"src/core.rs\"");
    let root = format!("{package}[lib]\npath = \"lib.rs\"");
    let dotted = format!("{package}[lib]\npath = \"./lib.rs\"");
    let parent = format!("{package}[lib]\npath = \"src/../lib.rs\"");
    let binary = format!("{package}[[bin]]\nname = \"tool\"\npath = \"tools/tool.rs\"");
    let doc = "/// ```\n/// assert!(true);\n/// ```\npub fn f() {}\n";
    let rows = [
        ("library with plain docs", package, Some(("src/lib.rs", "/// Adds.\npub fn f() {}\n")),
            "cargo test", "tests/x.rs", Ok("cargo test --lib --bins --examples --test x")),
        ("binary without library", package, Some(("src/main.rs", "fn main() {}\n")),
            "cargo test", "tests/x.rs", Ok("cargo test --bins --examples --test x")),
        ("library with doctest", package, Some(("src/lib.rs", "/// ```\n/// assert!(true);\n/// ```\npub fn f() {}\n")),
            "cargo test", "tests/x.rs", Err("the package holds a doc test")),
        ("library with text block", package, Some(("src/lib.rs", "/// ```text\n/// x\n/// ```\npub fn f() {}\n")),
            "cargo test", "tests/x.rs", Ok("cargo test --lib --bins --examples --test x")),
        ("library path in src", core.as_str(), Some(("src/core.rs", "pub fn f() {}")),
            "cargo test --lib", "src/a_tests.rs", Ok("cargo test --lib")),
        ("library at package root", root.as_str(), Some(("lib.rs", "pub fn f() {}")),
            "cargo test --lib", "src/a_tests.rs", Ok("cargo test --lib")),
        ("root library with doctest", root.as_str(), Some(("lib.rs", doc)),
            "cargo test --lib", "src/a_tests.rs", Err("the package holds a doc test")),
        ("root library with a target module", root.as_str(), Some(("lib.rs", "pub mod target;")),
            "cargo test --lib", "src/a_tests.rs", Err("the package holds a doc test")),
        ("dotted root library", dotted.as_str(), Some(("lib.rs", "pub fn f() {}")),
            "cargo test --lib", "src/a_tests.rs", Ok("cargo test --lib")),
        ("library path crosses parent", parent.as_str(), Some(("lib.rs", "pub fn f() {}")),
            "cargo test --lib", "src/a_tests.rs", Err("the library's path in Cargo.toml goes through ..")),
        ("binary path without library", binary.as_str(), Some(("src/main.rs", "fn main() {}")),
            "cargo test", "src/a_tests.rs", Ok("cargo test --bins --examples")),
        ("library with path module", package, Some(("src/lib.rs", "#[path = \"shared/c.rs\"] mod c;")),
            "cargo test --lib", "src/a_tests.rs", Err("a #[path] module may hold a doc test")),
        ("virtual workspace", "[workspace]\nmembers = [\"a\"]\n", None, "cargo test", "tests/x.rs", Err("the runner cannot run a set of tests by name")),
        ("package root that is also a workspace, -p a member", root_workspace, Some(("src/main.rs", "fn main() {}\n")),
            "cargo test -p adder", "adder/tests/x.rs", Err("the runner cannot run a set of tests by name")),
        ("single package root, -p a path dependency", root_with_path_dependency, Some(("src/lib.rs", "pub fn f() {}\n")),
            "cargo test -p adder", "adder/tests/x.rs", Err("the runner cannot run a set of tests by name")),
        ("single package root, -p its own name", root_with_path_dependency, Some(("src/lib.rs", "pub fn f() {}\n")),
            "cargo test -p root", "tests/x.rs", Ok("cargo test -p root --lib --bins --examples --test x")),
    ];
    let mut failed = Vec::new();
    for (name, manifest, source, run, file, expected) in rows {
        let result = std::panic::catch_unwind(|| {
            let dir = TempDir::new();
            fs::write(dir.path("Cargo.toml"), manifest).unwrap();
            if let Some((path, contents)) = source {
                fs::create_dir(dir.path("src")).unwrap();
                fs::write(dir.path(path), contents).unwrap();
                if path == "lib.rs" {
                    fs::create_dir(dir.path(".hidden")).unwrap();
                    fs::write(dir.path(".hidden").join("generated.rs"), doc).unwrap();
                }
                if contents.contains("mod target") {
                    fs::create_dir(dir.path("target")).unwrap();
                    fs::write(dir.path("target").join("mod.rs"), doc).unwrap();
                }
            }
            let check = check(Kind::Test, Some("cargo"), &run.split_whitespace().collect::<Vec<_>>());
            let files = [file.to_owned()];
            let actual = runners::reach_command_or_reason(&check, &files, &dir.path(""));
            match expected {
                Ok(words) => assert_eq!(
                    actual.ok(),
                    Some(words.split_whitespace().map(str::to_owned).collect()),
                    "{name}",
                ),
                Err(reason) => assert_eq!(actual.err().as_deref(), Some(reason), "{name}"),
            }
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
    assert_eq!(run_reach_or_reason(
        &check,
        &["Tests/AT/AT.swift".into()],
        &dir.path(""),
        &dir.outside("output.log"),
        &dir.outside("scratch"),
        &Watch::default(),
        &RunOptions::default(),
    ).err().as_deref(), Some("the runner cannot run a set of tests by name"));
}

#[test]
fn cargo_reach_of_one_src_test_file_runs_only_its_module() {
    let (dir, check) = cargo_fixture();
    fs::write(dir.path("src/lib.rs"), "pub mod a;\npub mod b;\n#[cfg(test)] mod a_tests;\n#[cfg(test)] mod b_tests;\n").unwrap();
    fs::write(dir.path("src/a.rs"), "pub fn value() -> u8 { let path = 1; path }\n").unwrap();
    fs::write(dir.path("src/b.rs"), "pub fn value() -> u8 { 2 }\n").unwrap();
    fs::write(dir.path("src/a_tests.rs"), "#[test] fn a_test_name() { assert_eq!(crate::a::value(), 1); }\n").unwrap();
    fs::write(dir.path("src/b_tests.rs"), "#[test] fn b_test_name() { assert_eq!(crate::b::value(), 2); }\n").unwrap();
    let (result, _, reason) = run_reach_or_reason(
        &check,
        &["src/a_tests.rs".into()],
        &dir.path(""),
        &dir.outside("output.log"),
        &dir.outside("scratch"),
        &cargo_watch(),
        &RunOptions::default(),
    ).expect("cargo can run a set of files");
    assert_eq!(reason, None);
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    assert_eq!(result.entries.iter().map(|entry| entry.name.as_str()).collect::<Vec<_>>(), ["a_tests::a_test_name"]);
}

#[test]
fn cargo_reach_whose_filters_match_no_test_runs_whole_in_the_same_call() {
    let (dir, check) = cargo_fixture();
    fs::write(dir.path("src/lib.rs"), "pub mod a;\n#[cfg(test)] mod a_tests;\n#[cfg(test)] mod b_tests;\n").unwrap();
    fs::write(dir.path("src/a.rs"), "pub fn value() -> u8 { 1 }\n").unwrap();
    fs::write(dir.path("src/a_tests.rs"), "#[allow(dead_code)] fn helper() {}\n").unwrap();
    fs::write(dir.path("src/b_tests.rs"), "#[test] fn b_test_name() { assert_eq!(crate::a::value(), 1); }\n").unwrap();
    let (result, _, reason) = run_reach_or_reason(
        &check,
        &["src/a_tests.rs".into()],
        &dir.path(""),
        &dir.outside("output.log"),
        &dir.outside("scratch"),
        &cargo_watch(),
        &RunOptions::default(),
    ).expect("cargo can run a set of files");
    assert_eq!(reason.as_deref(), Some("the narrowed run ran no test"));
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    assert_eq!(result.entries.iter().map(|entry| entry.name.as_str()).collect::<Vec<_>>(), ["b_tests::b_test_name"]);
}

#[test]
fn cargo_reach_with_a_path_module_runs_the_binary_unfiltered() {
    let (dir, check) = cargo_fixture();
    fs::create_dir(dir.path("src/shared")).unwrap();
    fs::write(dir.path("src/main.rs"), "#[path = \"shared/c.rs\"] mod c;\n#[cfg(test)] mod a_tests;\n#[cfg(test)] mod b_tests;\nfn main() {}\n").unwrap();
    fs::write(dir.path("src/shared/c.rs"), "pub fn value() -> u8 { 1 }\n").unwrap();
    fs::write(dir.path("src/a_tests.rs"), "#[test] fn a_test_name() { assert_eq!(crate::c::value(), 1); }\n").unwrap();
    fs::write(dir.path("src/b_tests.rs"), "#[test] fn b_test_name() { assert_eq!(crate::c::value(), 1); }\n").unwrap();
    let (result, _, reason) = run_reach_or_reason(
        &check,
        &["src/a_tests.rs".into()],
        &dir.path(""),
        &dir.outside("output.log"),
        &dir.outside("scratch"),
        &cargo_watch(),
        &RunOptions::default(),
    ).expect("cargo can run a set of files");
    assert_eq!(reason, None);
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    let mut entries = result.entries.iter().map(|entry| entry.name.as_str()).collect::<Vec<_>>();
    entries.sort_unstable();
    assert_eq!(entries, ["a_tests::a_test_name", "b_tests::b_test_name"]);
}

fn cargo_fixture() -> (TempDir, Check) {
    let dir = TempDir::new();
    fs::write(dir.path("Cargo.toml"), "[package]\nname = \"p\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
    fs::write(dir.path(".gitignore"), "Cargo.lock\n").unwrap();
    fs::create_dir(dir.path("src")).unwrap();
    let mut check = check(Kind::Test, Some("cargo"), &["cargo", "test"]);
    check.env.insert("CARGO_NET_OFFLINE".into(), "true".into());
    check.env.insert("CARGO_TARGET_DIR".into(), dir.outside("target").to_str().unwrap().into());
    check.idle_secs = 600;
    check.limit_secs = Some(600);
    (dir, check)
}

fn cargo_watch() -> Watch {
    Watch {
        tick: Duration::from_millis(100),
        kill_grace: Duration::from_secs(1),
        alive_every: None,
        pass_through: false,
    }
}
