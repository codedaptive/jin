// codechi:test zut
use crate::pend_picks::pend_picks;
use cjin_cases::{TestCase, TestKind};
use cjin_report::{Answer, Report};

fn case(id: &str) -> TestCase {
    TestCase { id: id.into(), runner: "py".into(), kind: TestKind::Pytest { node: id.into() } }
}

#[test]
fn pend_picks_names_a_test_the_report_does_not_name_yet_once() {
    for (label, picks, expected) in [
        ("a new test", vec!["new"], vec!["left", "new"]),
        ("a new test picked twice", vec!["new", "new"], vec!["left", "new"]),
        ("a test already left", vec!["left"], vec!["left"]),
        ("a test already answered", vec!["answered"], vec!["left"]),
        ("a test left out", vec!["out"], vec!["left"]),
    ] {
        let mut report = Report {
            pending: vec![(case("left"), vec!["earlier".into()])],
            answered: vec![(case("answered"), Answer { outcome: "pass".into(), result_id: String::new(), message: String::new(), reason: None })],
            left_out: vec![("out".into(), "a/x.py".into())],
            ..Report::default()
        };
        pend_picks(picks.into_iter().map(|id| (case(id), vec!["picked".into()])).collect(), &mut report);
        let pending: Vec<&str> = report.pending.iter().map(|(case, _)| case.id.as_str()).collect();
        assert_eq!(pending, expected, "{label}");
    }
}
