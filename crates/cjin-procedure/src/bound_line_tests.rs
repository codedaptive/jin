// codechi:test zut
use crate::bound_line::bound_line;
use cjin_report::{BoundLeft, Report};

#[test]
fn bound_line_names_the_work_left_once() {
    let three = || vec!["py:a/test_three.py::test_three".to_string()];
    let bound = "the bound passed";
    let passed_over = "the time left did not fit the tests left";
    for (label, head, tests, roots, unknown, launched, no_progress, reason, expected) in [
        ("tests left after a launch, no reason", bound, three(), vec![], false, 1, true, "",
            "the bound passed; tests left: py:a/test_three.py::test_three (1)."),
        ("passed over with tests left after a launch, no reason", passed_over, three(), vec![], false, 1, true, "",
            "the time left did not fit the tests left; tests left: py:a/test_three.py::test_three (1)."),
        ("tests left and roots after launches", bound, three(), vec!["py:b".to_string()], false, 2, false, "cut",
            "the bound passed; tests left: py:a/test_three.py::test_three (1); roots not listed: py:b. cut"),
        ("before any launch on an exit 5 call says none started", bound, vec![], vec!["py:b".to_string()], false, 0, false, "cut",
            "the bound passed before the first test could be launched; roots not listed: py:b; 0 test runs started. cut"),
        ("before any launch on no-progress leaves the count out", bound, vec![], vec![], false, 0, true, "cut",
            "the bound passed before the first test could be launched. cut"),
        ("before git names the change", bound, vec![], vec![], true, 0, true, "cut",
            "the bound passed before the first test could be launched; how many tests are left is not yet known. cut"),
        ("not yet known beside named tests and roots", bound, three(), vec!["py:b".to_string()], true, 1, true, "cut",
            "the bound passed; how many tests are left is not yet known; tests left: py:a/test_three.py::test_three (1); roots not listed: py:b. cut"),
        ("a cut Ting wait is no tail", bound, vec![], vec!["py:b".to_string()], false, 0, false,
            "the --within bound passed while Jin waited for Ting to be ready for /tmp/repo; the wait was stopped; Ting last said no state.",
            "the bound passed before the first test could be launched; roots not listed: py:b; 0 test runs started."),
    ] {
        let report = Report { bound_left: BoundLeft { roots, tests }, bound_left_unknown: unknown, ..Report::default() };
        assert_eq!(bound_line(head, reason, launched, no_progress, &report), expected, "{label}");
    }
}
