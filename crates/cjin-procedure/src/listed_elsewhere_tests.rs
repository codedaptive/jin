// codechi:test zut
use super::listed_elsewhere;
use crate::cases::{FileKind, Listed};
use cjin_cases::{RunnerConfig, TestCase};
use std::collections::BTreeMap;

#[test]
fn listed_elsewhere_requires_a_file_and_no_belonging_file() {
    let runner = RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec![], program: None };
    let root = |name: &str, file: &str| (name.to_string(), vec![Listed {
        case: TestCase::parse("py:test_x", &runner).unwrap(),
        file: file.into(), kind: FileKind::Declared, holder: None,
    }]);
    let local = root("b", "b/test_x.py");
    let other = root("a", "a/test_x.py");
    for (label, listed, test, expected) in [
        ("two roots", BTreeMap::from([other.clone(), local.clone()]), "py:test_x", false),
        ("outside", BTreeMap::from([other.clone()]), "py:test_x", true),
        ("belongs", BTreeMap::from([local]), "py:test_x", false),
        ("folder only", BTreeMap::from([root("a", "a/tests/")]), "py:test_x", false),
        ("absent", BTreeMap::from([other]), "py:test_y", false),
    ] {
        assert_eq!(listed_elsewhere(&listed, test, &|entry| entry.file == "b/test_x.py"), expected, "{label}");
    }
}
