// codechi:test zut
use crate::listing_stop::listing_stop;
use cjin_report::Report;

#[test]
fn first_listing_failure_is_the_stop_and_later_ones_are_findings() {
    for (stop, findings, line, expected_stop, expected_findings) in [
        (None, vec![], "a", Some("a"), vec![]),
        (Some("first"), vec![], "a", Some("first"), vec!["a"]),
        (Some("a"), vec![], "a", Some("a"), vec![]),
        (Some("first"), vec!["a"], "a", Some("first"), vec!["a"]),
    ] {
        let mut report = Report {
            stop_line: stop.map(String::from),
            findings: findings.into_iter().map(String::from).collect(),
            ..Report::default()
        };
        listing_stop(&mut report, line.to_owned());
        assert_eq!(report.stop_line.as_deref(), expected_stop, "{stop:?}");
        assert_eq!(report.findings, expected_findings, "{stop:?}");
    }
}
