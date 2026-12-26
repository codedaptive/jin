// codechi:test zut
use super::stood_in::stood_in;
use cjin_cases::{RunnerConfig, TestRoot};

#[test]
fn stood_in_covers_only_the_picks_of_a_failed_root() {
    let runner = |name: &str, kind: &str, roots: Vec<TestRoot>| RunnerConfig { name: name.into(), kind: kind.into(), roots, program: None };
    let runners = [
        runner("py", "pytest", vec!["a".into()]),
        runner("rs", "cargo", vec![TestRoot { path: "a".into(), failed: Some("1:error: bad manifest".into()) }, "a/y".into()]),
    ];
    let given: std::collections::BTreeMap<String, String> = [("rs:a".to_string(), "line".to_string())].into();
    for (name, pick, expected) in [
        ("file_of_the_failed_root", "a/tests/one.rs", true),
        ("file_of_a_package_nested_in_it", "a/y/tests/two.rs", false),
        ("file_another_runner_lists", "a/test_one.py", false),
        ("file_outside_it", "b/tests/three.rs", false),
        ("id_of_the_failed_root", "rs:a/test/one::works", true),
        ("id_of_a_package_nested_in_it", "rs:a/y/test/two::works", false),
        ("id_of_another_runner", "py:a/test_one.py::test_one", false),
    ] {
        assert_eq!(stood_in(&runners, &given, pick), expected, "{name}");
    }
}
