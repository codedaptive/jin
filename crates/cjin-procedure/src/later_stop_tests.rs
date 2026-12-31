// codechi:test zut
use crate::later_stop::later_stop;
use cjin_report::{Report, StopKind};
use std::collections::BTreeSet;

#[test]
fn the_first_stop_is_kept_and_later_ones_are_findings() {
    for (label, earlier, findings, kind, line, took, expected_line, expected_kinds, expected_findings) in [
        ("empty report takes it", None, vec![], StopKind::Told, "told", true, "told", vec![StopKind::Told], vec![]),
        ("failed keeps over told", Some(("ran fail t", StopKind::Failed)), vec![], StopKind::Told, "told", false, "ran fail t", vec![StopKind::Failed, StopKind::Told], vec!["told"]),
        ("listing keeps over bound", Some(("listing", StopKind::Listing)), vec![], StopKind::Bound, "bound", false, "listing", vec![StopKind::Listing, StopKind::Bound], vec!["bound"]),
        ("not proven keeps over told", Some(("not proven", StopKind::NotProven)), vec![], StopKind::Told, "told", false, "not proven", vec![StopKind::NotProven, StopKind::Told], vec!["told"]),
        ("told keeps over bound", Some(("told", StopKind::Told)), vec![], StopKind::Bound, "bound", false, "told", vec![StopKind::Told, StopKind::Bound], vec!["bound"]),
        ("bound keeps over told", Some(("bound", StopKind::Bound)), vec![], StopKind::Told, "told", false, "bound", vec![StopKind::Bound, StopKind::Told], vec!["told"]),
        ("an ending already held is not added", Some(("bound", StopKind::Bound)), vec!["told"], StopKind::Told, "told", false, "bound", vec![StopKind::Bound, StopKind::Told], vec!["told"]),
        ("the stop line itself is not added", Some(("bound", StopKind::Bound)), vec![], StopKind::Bound, "bound", false, "bound", vec![StopKind::Bound], vec![]),
    ] {
        let mut report = Report {
            stop_line: earlier.map(|(line, _)| line.to_string()),
            stop_kind: earlier.map(|(_, kind)| kind).into_iter().collect(),
            held_endings: findings.into_iter().map(|line| (0, String::from(line))).collect(),
            ..Report::default()
        };
        assert_eq!(later_stop(&mut report, kind, line.to_string()), took, "{label}");
        assert_eq!(report.stop_line.as_deref(), Some(expected_line), "{label}");
        assert_eq!(report.stop_kind, BTreeSet::from_iter(expected_kinds), "{label}");
        assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), expected_findings, "{label}");
    }
}

#[test]
fn a_matching_finding_does_not_take_the_place_of_a_later_ending() {
    let line = "Jin was told to stop; it ended 1 run and launched nothing more.";
    let mut report = Report {
        stop_line: Some("listing failed".into()), stop_kind: BTreeSet::from([StopKind::Listing]),
        findings: vec![line.into()], ..Report::default()
    };
    later_stop(&mut report, StopKind::Told, line.into());
    report.complete_ending(Some(true));
    assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), [
        line, "Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved.",
    ]);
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
        assert_eq!(report.stop_kind, BTreeSet::new(), "{kind:?}");
        assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), ["later"], "{kind:?}");
    }
}
