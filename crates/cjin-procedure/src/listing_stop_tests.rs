// codechi:test zut
use crate::listing_stop::listing_stop;
use cjin_report::{Report, StopKind};
use std::collections::BTreeSet;

const TOLD: &str = "Jin was told to stop; it ended 1 run and launched nothing more.";

#[test]
fn first_listing_failure_is_the_stop_and_later_ones_are_findings() {
    for (stop, kind, findings, line, expected_stop, expected_findings, expected_kinds, exit) in [
        (None, None, vec![], "a", Some("a"), vec![], vec![StopKind::Listing], 5),
        (Some("first"), Some(StopKind::Failed), vec![], "a", Some("first"), vec!["a"], vec![StopKind::Failed], 5),
        (Some("a"), Some(StopKind::Failed), vec![], "a", Some("a"), vec![], vec![StopKind::Failed], 5),
        (Some("first"), Some(StopKind::Failed), vec!["a"], "a", Some("first"), vec!["a"], vec![StopKind::Failed], 5),
        (Some(TOLD), Some(StopKind::Told), vec![], "a", Some("a"), vec![TOLD], vec![StopKind::Told, StopKind::Listing], 1),
        (Some("the bound passed. cut"), Some(StopKind::Bound), vec!["earlier"], "a", Some("a"),
            vec!["earlier", "the bound passed. cut"], vec![StopKind::Bound, StopKind::Listing], 1),
    ] {
        let mut report = Report {
            exit: 5,
            stop_line: stop.map(String::from),
            stop_kind: kind.into_iter().collect(),
            findings: findings.into_iter().map(String::from).collect(),
            ..Report::default()
        };
        listing_stop(&mut report, line.to_owned());
        assert_eq!(report.stop_line.as_deref(), expected_stop, "{stop:?}");
        assert_eq!(report.shown_findings().collect::<Vec<_>>(), expected_findings, "{stop:?}");
        assert_eq!(report.stop_kind, BTreeSet::from_iter(expected_kinds), "{stop:?}");
        assert_eq!(report.exit, exit, "{stop:?}");
    }
}
