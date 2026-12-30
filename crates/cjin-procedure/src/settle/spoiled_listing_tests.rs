// codechi:test zut
use super::{Report, StagedListing, WatchWork};
use cjin_cases::{TestCase, TestKind};
use std::time::{Instant, UNIX_EPOCH};

#[test]
fn changed_listing_names_only_its_pending_tests_without_displacing_an_earlier_loss() {
    let case = |id: &str| TestCase { id: id.into(), runner: "py".into(), kind: TestKind::Pytest { node: id.into() } };
    let work = WatchWork {
        cases: [("attempt".into(), vec![case("finished"), case("waiting")])].into(),
        ..Default::default()
    };
    let listing = StagedListing {
        id: "attempt".into(), source: "py:a".into(), started: (UNIX_EPOCH, Instant::now()),
        reads: vec![], evidence: Default::default(), unwatched_link: None,
    };
    let mut report = Report {
        pending: vec![(case("other"), vec![]), (case("waiting"), vec![])],
        unkept_line: Some("earlier".into()), ..Default::default()
    };
    work.note_listing_change(&mut report, &listing, "a", "a/input");
    assert_eq!(report.unkept_line.as_deref(), Some("earlier"));
    assert_eq!(report.findings, ["py:a: a/input changed while Listing a ran; tests left: waiting (1)."]);
}
