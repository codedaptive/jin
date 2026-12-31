// codechi:test zut
use cjin_cases::{RunnerConfig, TestCase, TestKind};
fn config(kind: &str) -> RunnerConfig {
    RunnerConfig { name: "r".into(), kind: kind.into(), roots: vec![], program: None }
}
#[test]
fn cargo_id_keeps_nested_root_kind_target_and_name() {
    let config = config("cargo");
    let case = TestCase::parse("r:c/a/test/check::m::one", &config).unwrap();
    assert_eq!(case.file(), "c/a/tests/check.rs");
    assert!(matches!(case.kind,TestKind::Cargo{name,..} if name=="m::one"));
    assert_eq!(TestCase::parse("r:c/a/unit/a::one", &config).unwrap().file(), "c/a/src");
    assert!(TestCase::parse("r:bad", &config).is_none());
    assert!(TestCase::parse("x:a/unit/a::one", &config).is_none());
}
#[test]
fn pytest_keeps_parameterized_node() {
    let case = TestCase::parse("r:a.py::one[b]", &config("pytest")).unwrap();
    assert_eq!(case.file(), "a.py");
    assert!(matches!(case.kind,TestKind::Pytest{node} if node=="a.py::one[b]"));
}
/// Ruling 81: a Swift test Ting cannot place is written in its test target's folder, with a trailing `/`.
#[test]
fn swift_test_of_a_whole_target_keeps_its_folder_with_a_trailing_slash() {
    let case = TestCase::parse("r:Tests/CoreTests/::CoreTests.PriceTests/testMore", &config("swift")).unwrap();
    assert_eq!(case.file(), "Tests/CoreTests/");
    assert!(matches!(case.kind, TestKind::Swift { node } if node == "Tests/CoreTests/::CoreTests.PriceTests/testMore"));
}

#[test]
fn runner_lists_test() {
    for (kind, root, test, expected) in [
        ("pytest", "a", "r:a/test_x.py::one", true),
        ("pytest", "a", "r:b/test_x.py::one", false),
        ("pytest", "a", "other:a/test_x.py::one", false),
        ("pytest", "a", "a/test_x.py", true),
        ("pytest", "a", "a/test_x.rs", false),
        ("pytest", "a", "b/test_x.py", false),
        ("cargo", "c/a", "r:c/a/test/check::one", true),
        ("cargo", "c/a", "c/a/tests/x.rs", true),
        ("swift", "s", "s/Tests/X.swift", true),
    ] {
        let mut runner = config(kind);
        runner.roots.push(root.into());
        assert_eq!(runner.lists(test), expected, "{kind} {root} {test}");
    }
}

#[test]
fn jin_config_default_limits() {
    let expected = cjin_cases::Limits {
        test: std::time::Duration::from_secs(30),
        build: std::time::Duration::from_secs(360),
    };
    assert_eq!(cjin_cases::JinConfig::default().limits, expected);
    assert_eq!(serde_json::from_str::<cjin_cases::JinConfig>("{}").unwrap().limits, expected);
}
