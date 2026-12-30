// codechi:test zut
use super::{Report, StagedListing, WatchDecision, WatchWork};
use cjin_cases::{TestCase, TestKind};
use std::time::{Instant, UNIX_EPOCH};

#[test]
fn pending_names_come_from_the_withdrawn_listing_only_and_are_not_duplicated() {
    let case = |id: &str| TestCase { id: id.into(), runner: "py".into(), kind: TestKind::Pytest { node: id.into() } };
    let work = WatchWork {
        cases: [("py:a".into(), vec![case("a1"), case("a2")]), ("py:b".into(), vec![case("b")])].into(),
        ..Default::default()
    };
    let listings = [("l1", "py:a"), ("l2", "py:b")].map(|(id, source)| StagedListing {
        id: id.into(), source: source.into(), started: (UNIX_EPOCH, Instant::now()), reads: vec![],
    });
    let decision = WatchDecision { listings: [("l1".into(), "input".into())].into(), ..Default::default() };
    let mut report = Report { pending: vec![(case("a1"), vec!["earlier".into()])], ..Default::default() };
    work.pend_listings(&mut report, &decision, &listings);
    assert_eq!(report.remaining, 2);
    assert_eq!(report.pending.iter().map(|(case, _)| case.id.as_str()).collect::<Vec<_>>(), ["a1", "a2"]);
    assert_eq!(report.pending[0].1, ["earlier"]);
}
