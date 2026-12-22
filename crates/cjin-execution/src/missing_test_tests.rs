// codechi:test zut
use super::*;

#[test]
fn missing_test_requires_an_error_and_a_missing_selection() {
    let cargo = TestKind::Cargo { root: "p".into(), kind: "unit".into(), target: "lib".into(), name: "x".into() };
    let pytest = TestKind::Pytest { node: "x".into() };
    let swift = TestKind::Swift { node: "x".into() };
    for (kind, code, output, outcome, expected) in [
        (&cargo, 0, "running 0 tests", "error", true),
        (&pytest, 4, "ERROR: not found: x", "error", true),
        (&pytest, 4, "ERROR: file or directory not found: x", "error", false),
        (&pytest, 5, "1 deselected in 0.00s", "error", true),
        (&pytest, 5, "1 skipped, 1 deselected in 0.00s", "error", false),
        (&pytest, 4, "ERROR: not found: x", "fail", false),
        (&swift, 0, "running 0 tests", "error", false),
    ] {
        let case = TestCase { id: "r:x".into(), runner: "r".into(), kind: kind.clone() };
        let run = Traced { code: Some(code), output: output.into(), ..Default::default() };
        assert_eq!(missing_test(&case, &run, outcome), expected, "{kind:?} {output} {outcome}");
    }
}
