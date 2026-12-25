// codechi:test zut
use crate::listing_stop::listing_stop;
use cjin_report::{Report, StopKind};

const TOLD: &str = "Jin was told to stop; 1 run ended. Run the same command again to do the work. told";

#[test]
fn first_listing_failure_is_the_stop_and_later_ones_are_findings() {
    for (stop, kind, findings, line, expected_stop, expected_findings, expected_kind, exit) in [
        (None, None, vec![], "a", Some("a"), vec![], Some(StopKind::Listing), 5),
        (Some("first"), Some(StopKind::Failed), vec![], "a", Some("first"), vec!["a"], Some(StopKind::Failed), 5),
        (Some("a"), Some(StopKind::Failed), vec![], "a", Some("a"), vec![], Some(StopKind::Failed), 5),
        (Some("first"), Some(StopKind::Failed), vec!["a"], "a", Some("first"), vec!["a"], Some(StopKind::Failed), 5),
        (Some(TOLD), Some(StopKind::Told), vec![], "a", Some("a"), vec![TOLD], Some(StopKind::Listing), 1),
        (Some("the bound passed. cut"), Some(StopKind::Bound), vec!["earlier"], "a", Some("a"),
            vec!["earlier", "the bound passed. cut"], Some(StopKind::Listing), 1),
    ] {
        let mut report = Report {
            exit: 5,
            stop_line: stop.map(String::from),
            stop_kind: kind,
            findings: findings.into_iter().map(String::from).collect(),
            ..Report::default()
        };
        listing_stop(&mut report, line.to_owned());
        assert_eq!(report.stop_line.as_deref(), expected_stop, "{stop:?}");
        assert_eq!(report.findings, expected_findings, "{stop:?}");
        assert_eq!(report.stop_kind, expected_kind, "{stop:?}");
        assert_eq!(report.exit, exit, "{stop:?}");
    }
}
