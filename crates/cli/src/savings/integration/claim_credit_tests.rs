use std::fs;
use std::sync::Barrier;

use super::ScratchHome;
use crate::savings::{claim_credit, RunCount};

#[test]
fn claim_credit_distinguishes_session_check_and_receipt() {
    let top = ScratchHome::new();
    let cases = [
        ("s1", "check-a", "receipt-1", true),
        ("s1", "check-a", "receipt-1", false),
        ("s1", "check-a", "receipt-2", true),
        ("s2", "check-a", "receipt-1", true),
        ("s1", "check-b", "receipt-1", true),
    ];
    for (session, check, receipt, expected) in cases {
        let count = RunCount { check: check.into(), receipt: receipt.into(), ..Default::default() };
        assert_eq!(claim_credit(&top.0, session, &count), expected, "{session} {check} {receipt}");
    }
    assert_eq!(fs::read_dir(top.0.join(".jin/credits")).unwrap().count(), 4);
}

macro_rules! path_session_case {
    ($name:ident, $session:literal) => {
        #[test]
        fn $name() {
            let top = ScratchHome::new();
            let count = RunCount { check: "demo".into(), receipt: "receipt-1".into(), ..Default::default() };
            assert!(claim_credit(&top.0, $session, &count));
            let root_entries: Vec<_> = fs::read_dir(&top.0).unwrap().map(|e| e.unwrap().file_name()).collect();
            assert_eq!(root_entries, [".jin"]);
            let jin_entries: Vec<_> = fs::read_dir(top.0.join(".jin")).unwrap().map(|e| e.unwrap().file_name()).collect();
            assert_eq!(jin_entries, ["credits"]);
            let entries: Vec<_> = fs::read_dir(top.0.join(".jin/credits")).unwrap().map(|e| e.unwrap()).collect();
            assert_eq!(entries.len(), 1);
            let marker = entries[0].path();
            let name = entries[0].file_name().into_string().unwrap();
            assert_eq!(name.len(), 64);
            assert!(name.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
            assert!(marker.is_file());
            assert_eq!(fs::metadata(marker).unwrap().len(), 0);
        }
    };
}

path_session_case!(claim_credit_parent_components_stay_in_ledger, "../../x/y");
path_session_case!(claim_credit_slash_stays_in_ledger, "team/session");

#[test]
fn claim_credit_concurrent_claims_credit_once() {
    let top = ScratchHome::new();
    let count = RunCount { check: "demo".into(), receipt: "receipt-1".into(), ..Default::default() };
    let barrier = Barrier::new(2);
    let results = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..2).map(|_| {
            scope.spawn(|| {
                barrier.wait();
                claim_credit(&top.0, "s1", &count)
            })
        }).collect();
        workers.into_iter().map(|worker| worker.join().unwrap()).collect::<Vec<_>>()
    });
    assert_eq!(results.iter().filter(|credited| **credited).count(), 1);
    assert_eq!(fs::read_dir(top.0.join(".jin/credits")).unwrap().count(), 1);
}

#[test]
fn claim_credit_unavailable_ledger_counts_as_empty() {
    let top = ScratchHome::new();
    fs::create_dir(top.0.join(".jin")).unwrap();
    fs::write(top.0.join(".jin/credits"), b"not a directory").unwrap();
    let count = RunCount { check: "demo".into(), receipt: "receipt-1".into(), ..Default::default() };
    assert!(claim_credit(&top.0, "s1", &count));
    assert!(claim_credit(&top.0, "s1", &count));
}
