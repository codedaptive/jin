// codechi:test zut
use crate::failed_listing_stop::failed_listing_stop;
use cjin_report::{Report, StopKind};
use std::collections::BTreeSet;

#[test]
fn the_failed_root_is_said_once_as_the_stop_line() {
    for (label, findings, failure, expected) in [
        ("its own finding becomes the stop line", vec!["earlier", "py:b: b does not compile"], "b does not compile", vec!["earlier"]),
        ("a finding with the exit tag", vec!["py:b: 1:b does not compile"], "b does not compile", vec![]),
        ("another failed root keeps its finding", vec!["py:b: b does not compile", "py:c: c does not compile"], "b does not compile",
            vec!["py:c: c does not compile"]),
        ("two roots with one text lose only the first", vec!["py:b: broken", "py:c: broken"], "broken", vec!["py:c: broken"]),
        ("earlier lines of the failure are findings", vec!["py:b: line 1\nb does not compile"], "line 1\nb does not compile", vec!["line 1"]),
    ] {
        let mut report = Report { findings: findings.into_iter().map(String::from).collect(), ..Report::default() };
        failed_listing_stop(&mut report, failure);
        assert_eq!(report.findings, expected, "{label}");
        assert_eq!(report.stop_line.as_deref(), failure.lines().last(), "{label}");
        assert_eq!(report.stop_kind, BTreeSet::from([StopKind::Listing]), "{label}");
    }
}
