// codechi:test zut
use super::stood_in::stood_in;
use cjin_cases::{FileRole, FileRoles, RunnerConfig, TestRoot};
use std::collections::BTreeMap;

#[test]
fn stood_in_covers_only_the_picks_of_a_failed_root() {
    let runner = |name: &str, kind: &str, roots: Vec<TestRoot>| RunnerConfig { name: name.into(), kind: kind.into(), roots, program: None };
    let runners = [
        runner("py", "pytest", vec!["a".into()]),
        runner("rs", "cargo", vec![TestRoot { path: "a".into(), failed: Some("1:error: bad manifest".into()) }, "a/y".into()]),
        runner("lib", "cargo", vec!["".into()]),
    ];
    let given = BTreeMap::from([("rs:a".into(), "line".into())]);
    let roles = BTreeMap::from([
        ("py:a".into(), FileRoles([("a/test_one.py".into(), FileRole::TestFile)].into())),
        ("rs:a/y".into(), FileRoles([("a/y/tests/two.rs".into(), FileRole::TestFile)].into())),
        ("lib:.".into(), FileRoles([("a/src/lib.rs".into(), FileRole::ProductWithTests)].into())),
    ]);
    let none = BTreeMap::new();
    for (name, pick, answers, expected) in [
        ("file_of_the_failed_root", "a/tests/one.rs", &roles, true),
        ("file_of_a_package_nested_in_it", "a/y/tests/two.rs", &roles, false),
        ("file_another_runner_lists", "a/test_one.py", &roles, false),
        ("product_another_runner_lists", "a/src/lib.rs", &roles, false),
        ("other_runner_has_no_answer", "a/test_one.py", &none, true),
        ("file_outside_it", "b/tests/three.rs", &roles, false),
        ("id_of_the_failed_root", "rs:a/test/one::works", &roles, true),
        ("id_of_a_package_nested_in_it", "rs:a/y/test/two::works", &roles, false),
        ("id_of_another_runner", "py:a/test_one.py::test_one", &roles, false),
    ] {
        assert_eq!(stood_in(&runners, &given, answers, pick), expected, "{name}");
    }
}
