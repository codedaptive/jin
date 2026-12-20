use super::target;
use cjin_cases::{RunnerConfig, TestCase};

#[test]
fn target_keys() {
    for (kind, id, expected) in [
        ("cargo", "rust:crates/app/unit/app::first", "crates/app/unit/app"),
        ("cargo", "rust:crates/app/unit/app::second", "crates/app/unit/app"),
        ("cargo", "rust:crates/app/bin/app::first", "crates/app/bin/app"),
        ("cargo", "rust:crates/app/test/app::first", "crates/app/test/app"),
        ("cargo", "rust:crates/app/doc/app::first", "crates/app/doc/app"),
        ("swift", "mac:Tests/App.swift::App.first()", "Tests/App.swift"),
        ("swift", "mac:Tests/App.swift::App.second()", "Tests/App.swift"),
        ("pytest", "py:test_a.py::test_one", "test_a.py"),
        ("pytest", "py:test_b.py::test_one", "test_b.py"),
    ] {
        let runner = RunnerConfig {
            name: id.split_once(':').unwrap().0.into(),
            kind: kind.into(),
            roots: Vec::new(),
            program: None,
        };
        assert_eq!(target(&TestCase::parse(id, &runner).unwrap()), expected, "{id}");
    }
}
