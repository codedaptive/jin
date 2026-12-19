// codechi:test zut
use crate::stored_file::stored_file;
use cjin_cases::{RunnerConfig, TestCase};

#[test]
fn stored_file_takes_only_a_nonempty_python_node_file() {
    for (name, kind, id, expected) in [
        ("py", "pytest", "py:tests/test_a.py::test_x", Some("tests/test_a.py")),
        ("py", "pytest", "py:pkg/test_b.py::C::test[1]", Some("pkg/test_b.py")),
        ("py", "pytest", "py:::test_x", None),
        ("s", "swift", "s:Tests/A.swift::ATests.T/test()", None),
    ] {
        let config = RunnerConfig { name: name.into(), kind: kind.into(), roots: vec![], program: None };
        let case = TestCase::parse(id, &config).unwrap();
        assert_eq!(stored_file(&case).as_deref(), expected, "{id}");
    }
}
