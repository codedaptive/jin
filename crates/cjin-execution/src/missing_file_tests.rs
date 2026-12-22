// codechi:test zut
use super::*;

#[test]
fn missing_file_requires_a_pytest_file_error() {
    let pytest = TestKind::Pytest { node: "tests/test_a.py::test_x".into() };
    let cargo = TestKind::Cargo { root: "p".into(), kind: "unit".into(), target: "lib".into(), name: "x".into() };
    let missing = "ERROR: file or directory not found: tests/test_a.py::test_x";
    for (kind, code, output, outcome, expected) in [
        (&pytest, 4, missing, "error", Some("tests/test_a.py")),
        (&pytest, 4, "ERROR: not found: tests/test_a.py::test_x", "error", None),
        (&pytest, 4, missing, "fail", None),
        (&cargo, 4, missing, "error", None),
        (&pytest, 5, missing, "error", None),
    ] {
        let case = TestCase { id: "r:x".into(), runner: "r".into(), kind: kind.clone() };
        let run = Traced { code: Some(code), output: output.into(), ..Default::default() };
        assert_eq!(missing_file(&case, &run, outcome).as_deref(), expected, "{kind:?} {code} {output} {outcome}");
    }
}
