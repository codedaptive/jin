use super::support::{check, require_tool, TempDir};
use checks::Kind;
use receipts::Verdict;
use std::fs;

#[test]
fn cargo_test_times_and_other_load() {
    require_tool("cargo");
    let dir = TempDir::new();
    fs::create_dir(dir.path("src")).unwrap();
    fs::create_dir(dir.path("tests")).unwrap();
    fs::write(dir.path(".gitignore"), "Cargo.lock\n").unwrap();
    fs::write(dir.path("Cargo.toml"), "[package]\nname = \"timed-package\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
    fs::write(dir.path("src/lib.rs"), "#[test]\nfn lib_test() {}\n").unwrap();
    fs::write(dir.path("tests/two.rs"), "#[test]\nfn integration_test() {}\n").unwrap();
    let mut check = check(Kind::Test, Some("cargo"), &["cargo", "test", "--offline"]);
    check.env.insert("CARGO_TARGET_DIR".into(), dir.outside("target").to_str().unwrap().into());
    check.env.insert("CARGO_HOME".into(), dir.outside("cargo-home").to_str().unwrap().into());
    check.env.insert("RUSTC_WRAPPER".into(), String::new());

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    assert!(result.other_load.is_some_and(|load| (0.0..=1.0).contains(&load)));
    assert_eq!(
        result.test_times.iter().map(|time| time.name.as_str()).collect::<Vec<_>>(),
        ["unittests src/lib.rs", "tests/two.rs", "Doc-tests timed_package"]
    );
    for time in &result.test_times {
        assert!(time.seconds.is_finite() && time.seconds >= 0.0, "{}: {}", time.name, time.seconds);
    }
}

#[test]
fn pytest_test_times() {
    require_tool("pytest");
    let dir = TempDir::new();
    fs::write(
        dir.path("test_a.py"),
        "import time\ndef test_long():\n    time.sleep(0.3)\ndef test_short():\n    time.sleep(0.05)\n",
    ).unwrap();
    let mut check = check(Kind::Test, Some("pytest"), &["pytest", "-p", "no:cacheprovider"]);
    check.env.insert("PYTHONDONTWRITEBYTECODE".into(), "1".into());
    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    let mut names: Vec<_> = result.test_times.iter().map(|time| time.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["test_a.py::test_long", "test_a.py::test_short"]);
    for (name, minimum) in [("test_a.py::test_long", 0.3), ("test_a.py::test_short", 0.05)] {
        let time = result.test_times.iter().find(|time| time.name == name).unwrap();
        assert!(time.seconds >= minimum, "{}: {}", time.name, time.seconds);
    }
    assert!(result.other_load.is_some_and(|load| (0.0..=1.0).contains(&load)));
}
