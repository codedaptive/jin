// codechi:test zut
use crate::failed_listing_stop::failed_listing_stop;
use cjin_report::{Report, StopKind};
use std::collections::BTreeSet;

#[test]
fn the_failed_root_is_said_once_as_the_stop_line() {
    for (label, findings, failure, expected, shown) in [
        ("its own finding becomes the stop line", vec!["earlier", "py:b: b does not compile"], "b does not compile", vec!["earlier"],
            vec!["earlier", "ending"]),
        ("a finding with the exit tag", vec!["py:b: 1:b does not compile"], "b does not compile", vec![], vec!["ending"]),
        ("another failed root keeps its finding", vec!["py:b: b does not compile", "py:c: c does not compile"], "b does not compile",
            vec!["py:c: c does not compile"], vec!["py:c: c does not compile", "ending"]),
        ("two roots with one text lose only the first", vec!["py:b: broken", "py:c: broken"], "broken", vec!["py:c: broken"],
            vec!["py:c: broken", "ending"]),
        ("earlier lines of the failure are findings", vec!["py:b: line 1\nb does not compile"], "line 1\nb does not compile", vec!["line 1"],
            vec!["ending", "line 1"]),
    ] {
        let held_endings = vec![(findings.len(), "ending".to_string())];
        let mut report = Report {
            findings: findings.into_iter().map(String::from).collect(), held_endings, ..Report::default()
        };
        failed_listing_stop(&mut report, failure);
        assert_eq!(report.findings, expected, "{label}");
        assert_eq!(report.shown_findings().collect::<Vec<_>>(), shown, "{label}");
        assert_eq!(report.stop_line.as_deref(), failure.lines().last(), "{label}");
        assert_eq!(report.stop_kind, BTreeSet::from([StopKind::Listing]), "{label}");
    }
}

#[test]
fn an_ending_held_between_findings_stays_there_when_the_root_finding_is_taken() {
    let mut report = Report {
        findings: ["earlier", "py:b: broken", "later"].map(String::from).to_vec(),
        held_endings: vec![(2, "ending".to_string())],
        ..Report::default()
    };
    failed_listing_stop(&mut report, "broken");
    assert_eq!(report.shown_findings().collect::<Vec<_>>(), ["earlier", "ending", "later"]);
}
