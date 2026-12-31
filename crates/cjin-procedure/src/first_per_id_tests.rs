// codechi:test zut
use crate::cases::{FileKind, Listed};
use crate::first_per_id::first_per_id;
use cjin_cases::{RunnerConfig, TestCase};

#[test]
fn keeps_the_first_accepted_entry_for_each_case_id() {
    let runner = RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec![], program: None };
    let listed = |id: &str, file: &str| Listed {
        case: TestCase::parse(id, &runner).unwrap(),
        file: file.into(),
        kind: FileKind::Declared,
        holder: None,
    };
    for (label, entries, only_file, expected) in [
        (
            "helper: first of duplicate id",
            vec![
                listed("py:tests/a/test_x.py::test_x", "tests/a/test_x.py"),
                listed("py:tests/a/test_x.py::test_x", "tests/b/test_x.py"),
            ],
            None,
            vec![("py:tests/a/test_x.py::test_x", "tests/a/test_x.py")],
        ),
        (
            "helper: rejected entry does not claim id",
            vec![
                listed("py:tests/a/test_x.py::test_x", "tests/a/test_x.py"),
                listed("py:tests/a/test_x.py::test_x", "tests/b/test_x.py"),
            ],
            Some("tests/b/test_x.py"),
            vec![("py:tests/a/test_x.py::test_x", "tests/b/test_x.py")],
        ),
        (
            "helper: distinct ids retain entry order",
            vec![
                listed("py:tests/a/test_x.py::test_x", "tests/a/test_x.py"),
                listed("py:tests/0/test_y.py::test_y", "tests/0/test_y.py"),
                listed("py:tests/a/test_x.py::test_x", "tests/b/test_x.py"),
            ],
            None,
            vec![
                ("py:tests/a/test_x.py::test_x", "tests/a/test_x.py"),
                ("py:tests/0/test_y.py::test_y", "tests/0/test_y.py"),
            ],
        ),
    ] {
        let kept = first_per_id(&entries, |entry| only_file.map_or(true, |file| entry.file == file));
        let pairs: Vec<_> = kept.iter().map(|entry| (entry.case.id.as_str(), entry.file.as_str())).collect();
        assert_eq!(pairs, expected, "{label}");
    }
}
