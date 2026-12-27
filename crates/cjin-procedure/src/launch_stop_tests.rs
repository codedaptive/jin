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
            let lines: Vec<&str> = report.stop_line.iter().chain(&report.findings).chain(&report.refusal).map(String::as_str).collect();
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
