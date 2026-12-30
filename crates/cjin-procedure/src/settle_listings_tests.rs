// codechi:test zut
use super::{BTreeSet, Report, StagedListing, WatchDecision, WatchWork};
use crate::queued_receipt::QueuedReceipt;
use cjin_cases::{TestCase, TestKind};
use cjin_store::Receipt;
use std::time::{Instant, UNIX_EPOCH};

#[test]
fn only_a_listing_with_unknown_dependents_releases_no_receipt() {
    for (name, entry, receipts, expected) in [
        ("unknown", None, 0, &[][..]),
        ("known none", Some(&[][..]), 1, &[][..]),
        ("known one", Some(&["zone:a"][..]), 1, &["zone:a"][..]),
    ] {
        let mut work = WatchWork::default();
        if let Some(nodes) = entry {
            work.dependent_nodes.insert("l1".into(), nodes.iter().map(|&node| node.into()).collect());
        }
        work.receipts.push(QueuedReceipt {
            receipt: Receipt {
                node: "zone:b".into(), level: "zut".into(), code: "tree".into(), files: Default::default(),
                outside: Default::default(), tests: vec![], children: vec![], complete: true,
            },
            kept: vec![], previous: None, runs: 0..0, left_out: 0, left_files: 0,
        });
        let mut blocked = BTreeSet::new();
        work.block_dependents("l1", &mut blocked);
        assert_eq!(work.receipts.len(), receipts, "{name}");
        assert_eq!(blocked.iter().map(String::as_str).collect::<Vec<_>>(), expected, "{name}");
    }
}

#[test]
fn pending_names_come_from_the_withdrawn_listing_only_and_are_not_duplicated() {
    let case = |id: &str| TestCase { id: id.into(), runner: "py".into(), kind: TestKind::Pytest { node: id.into() } };
    let work = WatchWork {
        cases: [("l1".into(), vec![case("a1"), case("a2")]), ("l2".into(), vec![case("b")])].into(),
        ..Default::default()
    };
    let listings = [("l1", "py:a"), ("l2", "py:b")].map(|(id, source)| StagedListing {
        id: id.into(), source: source.into(), started: (UNIX_EPOCH, Instant::now()), reads: vec![],
        evidence: Default::default(), unwatched_link: None,
    });
    let decision = WatchDecision { listings: [("l1".into(), "input".into())].into(), ..Default::default() };
    let mut report = Report { pending: vec![(case("a1"), vec!["earlier".into()])], ..Default::default() };
    work.pend_listings(&mut report, &decision, &listings);
    assert_eq!(report.remaining, 2);
    assert_eq!(report.pending.iter().map(|(case, _)| case.id.as_str()).collect::<Vec<_>>(), ["a1", "a2"]);
    assert_eq!(report.pending[0].1, ["earlier"]);
}
