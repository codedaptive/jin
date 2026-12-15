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
fn a_unit_test_in_a_product_file_runs_with_its_feedback_line() {
    let repo = Rust.repo();
    repo.write("suite/src/lib.rs", "#[cfg(test)] mod checks;\npub const N: usize = 1;");
    repo.write("suite/src/checks.rs", "#[test] fn unit() { assert_eq!(super::N, 1); }");
    Rust.add(&repo, "integration", "assert_eq!(suite::N, 1);", "");
    let report = repo.record(2);
    assert_eq!(report::test(&report, "rs:suite/unit/suite::checks::unit")["outcome"], "pass", "{report}");
    let findings = report["findings"].to_string();
    assert!(findings.contains("suite/src/checks.rs holds 1 tests inside product code; they run as zut tests of the file"), "{report}");
    assert!(findings.contains("#[cfg(test)] mod tests;"), "{report}");
    assert_eq!(report["exit"], 0);
}

#[test]
fn a_doctest_in_a_product_file_runs_with_one_feedback_line() {
    let repo = Rust.repo();
    repo.write(
        "suite/src/lib.rs",
        r#"#![doc = include_str!("../guide.md")]
pub const N: usize = 1;"#,
    );
    repo.write("suite/guide.md", "```rust\nassert_eq!(suite::N, 1);\n```\n");
    Rust.add(&repo, "integration", "assert_eq!(suite::N, 1);", "");
    let report = repo.record(2);
    let findings: Vec<&str> = report["findings"].as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect();
    assert_eq!(findings.iter().filter(|l| l.contains("tests inside product code")).count(), 1, "{report}");
    assert!(findings.iter().any(|l| l.starts_with("suite/src/lib.rs holds 1 tests inside product code")), "{report}");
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
