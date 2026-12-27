// codechi:test zut
use crate::bound_line::bound_line;
use cjin_report::{BoundLeft, Report};

#[test]
fn bound_line_names_the_work_left_once() {
    let three = || vec!["py:a/test_three.py::test_three".to_string()];
    for (label, tests, roots, unknown, launched, says_none_started, reason, expected) in [
        ("tests left after a launch, no reason", three(), vec![], false, 1, false, "",
            "the bound passed; tests left: py:a/test_three.py::test_three (1). "),
        ("tests left and roots after launches", three(), vec!["py:b".to_string()], false, 2, true, "cut",
            "the bound passed; tests left: py:a/test_three.py::test_three (1); roots not listed: py:b. cut"),
        ("before any launch says none started", vec![], vec!["py:b".to_string()], false, 0, true, "cut",
            "the bound passed before the first test could be launched; roots not listed: py:b; 0 test runs started. cut"),
        ("before any launch on no-progress leaves the count out", vec![], vec![], false, 0, false, "cut",
            "the bound passed before the first test could be launched. cut"),
        ("before git names the change", vec![], vec![], true, 0, false, "cut",
            "the bound passed before the first test could be launched; how many tests are left is not yet known. cut"),
        ("not yet known beside named tests and roots", three(), vec!["py:b".to_string()], true, 1, false, "cut",
            "the bound passed; how many tests are left is not yet known; tests left: py:a/test_three.py::test_three (1); roots not listed: py:b. cut"),
        ("a cut Ting wait is no tail", vec![], vec!["py:b".to_string()], false, 0, true,
            "the --within bound passed while Jin waited for Ting to be ready for /tmp/repo; the wait was stopped; Ting last said no state.",
            "the bound passed before the first test could be launched; roots not listed: py:b; 0 test runs started."),
    ] {
        let report = Report { bound_left: BoundLeft { roots, tests }, bound_left_unknown: unknown, ..Report::default() };
        assert_eq!(bound_line(reason, launched, says_none_started, &report), expected, "{label}");
    }
}
