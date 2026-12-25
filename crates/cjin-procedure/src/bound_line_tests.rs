// codechi:test zut
use crate::bound_line::bound_line;
use cjin_report::Report;

#[test]
fn bound_line_names_the_work_left_once() {
    let case = |node: &str| cjin_cases::TestCase { id: format!("py:{node}"), runner: "py".into(), kind: cjin_cases::TestKind::Pytest { node: node.into() } };
    let three = || vec![(case("a/test_three.py::test_three"), vec![]), (case("a/test_three.py::test_three"), vec![])];
    for (label, pending, roots, launched, says_none_started, reason, expected) in [
        ("tests left after a launch, no reason", three(), vec![], 1, false, "",
            "the bound passed; tests left: py:a/test_three.py::test_three (1). "),
        ("tests left and roots after launches", three(), vec!["py:b".to_string()], 2, true, "cut",
            "the bound passed; tests left: py:a/test_three.py::test_three (1); roots not listed: py:b. cut"),
        ("before any launch says none started", vec![], vec!["py:b".to_string()], 0, true, "cut",
            "the bound passed before the first test could be launched; roots not listed: py:b; 0 test runs started. cut"),
        ("before any launch on no-progress leaves the count out", vec![], vec![], 0, false, "cut",
            "the bound passed before the first test could be launched. cut"),
        ("a cut Ting wait is no tail", vec![], vec!["py:b".to_string()], 0, true,
            "the --within bound passed while Jin waited for Ting to be ready for /tmp/repo; the wait was stopped.",
            "the bound passed before the first test could be launched; roots not listed: py:b; 0 test runs started."),
    ] {
        let report = Report { pending, ..Report::default() };
        assert_eq!(bound_line(reason, &roots, launched, says_none_started, &report), expected, "{label}");
    }
}
