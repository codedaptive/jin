use super::*;

#[test]
fn equal_names_in_two_cargo_packages_stay_apart() {
    let repo = Repo::cargo(&["left", "right"], "");
    for package in ["left", "right"] {
        repo.write(&format!("{package}/tests/pair.rs"), "#[test] fn same() {}");
    }
    repo.record(2);
    repo.write("left/tests/pair.rs", "#[test] fn same() { assert!(true); }");
    let report = repo.prove(2, &["rs:left/test/pair::same"]);
    assert_eq!(report::test(&report, "rs:right/test/pair::same")["answered"], true);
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
    let report = repo.prove(2, &["py:suite/left/test_pair.py::test_same"]);
    assert_eq!(
        report::test(&report, "py:suite/right/test_pair.py::test_same")["answered"],
        true
    );
}

#[test]
fn a_unit_test_registers_its_test_only_module() {
    let repo = Rust.repo();
    repo.write("suite/src/lib.rs", "#[cfg(test)] mod checks;\npub const N: usize = 1;");
    repo.write("suite/src/checks.rs", "#[test] fn unit() { assert_eq!(super::N, 1); }");
    Rust.add(&repo, "integration", "assert_eq!(suite::N, 1);", "");
    repo.record(2);
    repo.write("suite/src/checks.rs", "#[test] fn unit() { assert!(super::N > 0); }");
    repo.prove(2, &["rs:suite/unit/suite::checks::unit"]);
}

#[test]
fn doctests_run_alone_and_register_included_examples() {
    let repo = Rust.repo();
    repo.write(
        "suite/src/lib.rs",
        r#"#![doc = include_str!("../guide.md")]
pub const N: usize = 1;"#,
    );
    let guide = "```rust\nassert_eq!(suite::N, 1);\n```\n\n```rust\nassert!(suite::N > 0);\n```\n";
    repo.write("suite/guide.md", guide);
    let first = repo.record(2);
    let ids: Vec<_> = first["tests"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["test"].as_str().unwrap())
        .collect();
    assert_ne!(ids[0], ids[1]);
    assert!(ids.iter().all(|id| id.starts_with("rs:suite/doc/lib::")), "{first}");
    repo.prove(2, &[]);
    repo.write("suite/guide.md", &guide.replace("> 0", ">= 1"));
    repo.prove(2, &ids);
}
