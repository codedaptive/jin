// codechi:test zut
use super::launch_stop;
use cjin_cases::{TestCase, TestKind};
use cjin_report::{Report, StopKind};
use cjin_runner::{RunFault, StopKind as RunStop};

macro_rules! launch_stop_rows {
    ($($name:ident: $kind:expr, $head:literal, $passed_over:literal),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let case = |node: &str| TestCase {
                id: format!("py:{node}"), runner: "py".into(), kind: TestKind::Pytest { node: node.into() },
            };
            let mut report = Report { pending: vec![
                (case("a/test_one.py::test_one"), vec![]),
                (case("a/test_two.py::test_two"), vec![]),
            ], ..Report::default() };
            let result = Err(RunFault::Stopped($kind, "the time left did not fit the tests left".into()));
            launch_stop(&mut report, &result, 1, &[], true);
            let text = report.text();
            let line = report.stop_line.as_deref().unwrap_or("");
            assert!(line.starts_with($head), "{text}");
            assert!(line.contains("tests left: py:a/test_one.py::test_one, py:a/test_two.py::test_two (2)"), "{text}");
            let lines: Vec<&str> = report.stop_line.iter().chain(report.shown_findings()).chain(&report.refusal).map(String::as_str).collect();
            if $passed_over {
                assert!(!lines.iter().any(|said| said.contains("the bound passed")), "{lines:?}");
                assert!(!report.stop_kind.contains(&StopKind::Told), "{text}");
                assert!(!report.stop_kind.contains(&StopKind::Bound), "{text}");
            }
        })+
    };
}

launch_stop_rows! {
    passed_over_names_tests_left: RunStop::PassedOver, "the time left did not fit the tests left", true,
    bound_names_tests_left: RunStop::Bound, "the bound passed", false,
}

#[test]
fn passed_over_report_with_ok_result_names_tests_left() {
    let case = |node: &str| TestCase {
        id: format!("py:{node}"), runner: "py".into(), kind: TestKind::Pytest { node: node.into() },
    };
    let mut report = Report { pending: vec![
        (case("a/test_one.py::test_one"), vec![]),
        (case("a/test_two.py::test_two"), vec![]),
    ], ..Report::default() };
    report.passed_over = true;
    launch_stop(&mut report, &Ok(()), 1, &[], true);
    let text = report.text();
    let line = report.stop_line.as_deref().unwrap_or("");
    assert!(line.starts_with("the time left did not fit the tests left"), "{text}");
    assert!(line.contains("tests left: py:a/test_one.py::test_one, py:a/test_two.py::test_two (2)"), "{text}");
    assert!(!text.contains("the bound passed"), "{text}");
    assert!(!report.stop_kind.contains(&StopKind::Told), "{text}");
    assert!(!report.stop_kind.contains(&StopKind::Bound), "{text}");
}

#[test]
fn bound_after_launch_with_nothing_saved() {
    for (exit, listing, launched, bound) in [
        (1, true, 1, false), (1, false, 1, false), (0, true, 1, false), (0, false, 1, true),
        (1, false, 0, false), (0, true, 0, false), (0, false, 0, true),
    ] {
        let case = TestCase { id: "py:a".into(), runner: "py".into(), kind: TestKind::Pytest { node: "a".into() } };
        let mut report = Report { exit, pending: vec![(case, vec![])], ..Report::default() };
        if listing {
            report.stop_kind.insert(StopKind::Listing);
        }
        if listing || exit == 1 {
            report.stop_line = Some("listing failed".into());
        }
        launch_stop(&mut report, &Err(RunFault::Stopped(RunStop::Bound, String::new())), launched, &[], false);
        assert_eq!(report.stop_kind.contains(&StopKind::Bound), bound, "exit {exit}, listing {listing}, launched {launched}");
        assert_eq!(report.exit, exit);
        if !bound {
            assert_eq!(report.stop_line.as_deref(), Some("listing failed"));
            let expected = if launched == 0 {
                "the bound passed before the first test could be launched; tests left: py:a (1); 0 test runs started."
            } else {
                "the bound passed; tests left: py:a (1)."
            };
            assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), [expected],
                "exit {exit}, listing {listing}, launched {launched}");
        } else if launched == 0 {
            assert_eq!(report.stop_line.as_deref(), Some("the bound passed before the first test could be launched; tests left: py:a (1); 0 test runs started."));
            assert!(report.shown_findings().next().is_none());
        }
    }
}
