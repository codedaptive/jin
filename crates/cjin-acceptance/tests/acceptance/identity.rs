// codechi:test rit
use super::*;

#[test]
fn equal_names_in_two_cargo_packages_stay_apart() {
    let repo = Repo::cargo(&["left", "right"], "");
    for package in ["left", "right"] {
        repo.write(&format!("{package}/tests/pair.rs"), "#[test] fn same() {}");
    }
    repo.record(2);
    repo.write("left/tests/pair.rs", "#[test] fn same() { assert!(true); }");
    let report = repo.prove(&["rs:left/test/pair::same"]);
    assert!(!report.to_string().contains("rs:right/test/pair::same"), "{report}");
}

#[test]
fn equal_names_in_two_python_packages_stay_apart() {
    let repo = Python.repo();
    for package in ["left", "right"] {
        repo.write(&format!("suite/{package}/__init__.py"), "");
        repo.write(&format!("suite/{package}/test_pair.py"), "def test_same(): pass");
    }
    repo.record(2);
    repo.write("suite/left/test_pair.py", "def test_same(): assert True");
    let report = repo.prove(&["py:suite/left/test_pair.py::test_same"]);
    assert!(!report.to_string().contains("py:suite/right/test_pair.py::test_same"), "{report}");
}

#[test]
fn a_unit_test_is_written_in_a_product_file_and_never_runs() {
    let repo = Rust.repo();
    repo.write("suite/src/lib.rs", "#[cfg(test)] mod checks;\npub const N: usize = 1;");
    repo.write("suite/src/checks.rs", "#[test] fn unit() { assert_eq!(super::N, 1); }");
    Rust.add(&repo, "integration", "assert_eq!(suite::N, 1);", "");
    let report = repo.record(1);
    let not_run = report["not_run"].to_string();
    assert!(not_run.contains("suite/src/checks.rs: a test written inside a product file is never run"), "{report}");
    assert!(!report.to_string().contains("rs:suite/unit/suite::checks::unit\",\"result_id"), "{report}");
}

#[test]
fn a_doctest_is_written_in_a_product_file_and_never_runs() {
    let repo = Rust.repo();
    repo.write(
        "suite/src/lib.rs",
        r#"#![doc = include_str!("../guide.md")]
pub const N: usize = 1;"#,
    );
    repo.write("suite/guide.md", "```rust\nassert_eq!(suite::N, 1);\n```\n");
    Rust.add(&repo, "integration", "assert_eq!(suite::N, 1);", "");
    let report = repo.record(1);
    let not_run: Vec<&str> = report["not_run"].as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect();
    assert_eq!(not_run.iter().filter(|l| l.contains("a test written inside a product file is never run")).count(), 1, "{report}");
}

#[test]
fn ignored_rust_test_is_a_finding_outside_the_inventory() {
    let repo = Rust.repo();
    repo.write("suite/tests/skip.rs", "#[ignore] #[test] fn test_skip() { panic!() }");
    let report = repo.record(0);
    let findings = report["findings"].as_array().unwrap();
    let finding = findings.iter().filter_map(|f| f.as_str()).find(|f| f.contains("ignored")).unwrap_or_else(|| panic!("{report}"));
    assert!(finding.contains(&Rust.id("skip")), "{report}");
}
