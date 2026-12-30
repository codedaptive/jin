// codechi:test zut
use super::settle_tests::run;
use super::{Report, StagedListing, WatchDecision, WatchWork};
use std::time::{Instant, UNIX_EPOCH};

#[test]
fn repeated_source_only_pends_unrun_cases_of_the_lost_attempt() {
    let start = Instant::now();
    let work = WatchWork {
        cases: [
            ("early".into(), vec![run(start, "one", "r").case, run(start, "two", "r").case]),
            ("late".into(), vec![run(start, "three", "r").case]),
        ].into(),
        ..Default::default()
    };
    let listings = ["early", "late"].map(|id| StagedListing {
        id: id.into(), source: "py:a".into(), started: (UNIX_EPOCH, start), reads: vec![],
        evidence: Default::default(), unwatched_link: None,
    });
    let decision = WatchDecision { lost_listings: ["early".into()].into(), ..Default::default() };
    let mut report = Report { ran: vec![run(start, "two", "r")], ..Default::default() };
    work.pend_listings(&mut report, &decision, &listings);
    assert_eq!(report.remaining, 1);
    assert_eq!(report.pending[0].0.id, "one");
    assert_eq!(report.pending[0].1, ["py:a"]);
}
