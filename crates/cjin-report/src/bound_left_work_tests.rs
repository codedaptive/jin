// codechi:test zut
use super::{BoundLeft, Report};

#[test]
fn bound_left_work() {
    for (label, roots, tests, unknown, expected) in [
        ("the default holds no work", vec![], vec![], false, false),
        ("roots only", vec!["py:a".into()], vec![], false, true),
        ("tests only", vec![], vec!["py:a/test_one.py::test_one".into()], false, true),
        ("unknown with an empty fact", vec![], vec![], true, true),
    ] {
        let report = Report { bound_left: BoundLeft { roots, tests }, bound_left_unknown: unknown, ..Report::default() };
        assert_eq!(report.bound_left_work(), expected, "{label}");
    }
}
