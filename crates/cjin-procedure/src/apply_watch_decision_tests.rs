// codechi:test zut
use super::{apply_watch_decision, Report, WatchDecision};

#[test]
fn listing_loss_without_known_cases_still_names_the_loss_once() {
    let decision = WatchDecision { lost_listings: ["l1".into(), "l2".into()].into(), ..Default::default() };
    let mut report = Report::default();
    assert!(apply_watch_decision(&mut report, &decision, true).is_empty());
    let line = "the system lost reports of changes during the run; how many tests are left is not yet known.";
    assert_eq!(report.unkept_line.as_deref(), Some(line));
    assert_eq!(report.findings, [line]);
    assert_eq!(cjin_report::finish::exit_code(&report), 5);
}
