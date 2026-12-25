// codechi:test zut
use crate::later_stop::later_stop;
use cjin_report::{Report, StopKind};

#[test]
fn the_first_stop_is_kept_and_later_ones_are_findings() {
    for (label, earlier, findings, kind, line, took, expected_line, expected_kind, expected_findings) in [
        ("empty report takes it", None, vec![], StopKind::Told, "told", true, "told", StopKind::Told, vec![]),
        ("failed keeps over told", Some(("ran fail t", StopKind::Failed)), vec![], StopKind::Told, "told", false, "ran fail t", StopKind::Failed, vec!["told"]),
        ("listing keeps over bound", Some(("listing", StopKind::Listing)), vec![], StopKind::Bound, "bound", false, "listing", StopKind::Listing, vec!["bound"]),
        ("not proven keeps over told", Some(("not proven", StopKind::NotProven)), vec![], StopKind::Told, "told", false, "not proven", StopKind::NotProven, vec!["told"]),
        ("told keeps over bound", Some(("told", StopKind::Told)), vec![], StopKind::Bound, "bound", false, "told", StopKind::Told, vec!["bound"]),
        ("bound keeps over told", Some(("bound", StopKind::Bound)), vec![], StopKind::Told, "told", false, "bound", StopKind::Bound, vec!["told"]),
        ("a line already in findings is not added", Some(("bound", StopKind::Bound)), vec!["told"], StopKind::Told, "told", false, "bound", StopKind::Bound, vec!["told"]),
        ("the stop line itself is not added", Some(("bound", StopKind::Bound)), vec![], StopKind::Bound, "bound", false, "bound", StopKind::Bound, vec![]),
    ] {
        let mut report = Report {
            stop_line: earlier.map(|(line, _)| line.to_string()),
            stop_kind: earlier.map(|(_, kind)| kind),
            findings: findings.into_iter().map(String::from).collect(),
            ..Report::default()
        };
        assert_eq!(later_stop(&mut report, kind, line.to_string()), took, "{label}");
        assert_eq!(report.stop_line.as_deref(), Some(expected_line), "{label}");
        assert_eq!(report.stop_kind, Some(expected_kind), "{label}");
        assert_eq!(report.findings, expected_findings, "{label}");
    }
}

#[test]
fn an_earlier_no_progress_keeps_a_later_stop_out_of_the_stop_line() {
    for kind in [StopKind::Told, StopKind::Bound] {
        let mut report = Report {
            faults: vec![cjin_cases::ToolFault::new("no-progress", "a longer --within, or none")],
            ..Report::default()
        };
        assert!(!later_stop(&mut report, kind, "later".to_string()), "{kind:?}");
        assert_eq!(report.stop_line, None, "{kind:?}");
        assert_eq!(report.stop_kind, None, "{kind:?}");
        assert_eq!(report.findings, ["later"], "{kind:?}");
    }
}
