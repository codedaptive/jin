use crate::key::ReceiptKey;
use serde_json::json;

use crate::receipt::{Reach, RunScope, StoredReceipt, Verdict};

use super::counts_for_key;
use super::{fixture_key, fixture_stored};

const LINUX: &str = "linux-x86_64";

#[test]
fn a_whole_run_with_the_key_counts() {
    assert!(counts_for_key(&fixture_stored("a1", LINUX, 10, Verdict::Proven), &fixture_key()));
}

#[test]
fn a_run_with_no_check_file_counts() {
    let stored = StoredReceipt { scope: RunScope::NoCheckFile, ..fixture_stored("a1", LINUX, 10, Verdict::Failed) };
    assert!(counts_for_key(&stored, &fixture_key()));
}

#[test]
fn a_failed_scope_run_does_not_count() {
    let stored = StoredReceipt { scope: RunScope::Failed, ..fixture_stored("a1", LINUX, 10, Verdict::Proven) };
    assert!(!counts_for_key(&stored, &fixture_key()));
}

#[test]
fn a_reproduce_run_does_not_count() {
    let stored = StoredReceipt { scope: RunScope::Reproduce, ..fixture_stored("a1", LINUX, 10, Verdict::Proven) };
    assert!(!counts_for_key(&stored, &fixture_key()));
}

#[test]
fn a_not_available_receipt_does_not_count() {
    assert!(!counts_for_key(&fixture_stored("a1", LINUX, 10, Verdict::NotAvailable), &fixture_key()));
}

#[test]
fn a_receipt_with_another_key_does_not_count() {
    let other = ReceiptKey { code: "beef".into(), definition: "ab12".into() };
    assert!(!counts_for_key(&fixture_stored("a1", LINUX, 10, Verdict::Proven), &other));
}

#[test]
fn a_reach_receipt_does_not_count_whatever_its_scope() {
    // Each row: case, the scope it was stored under; each a proven receipt on the key with a reach member.
    for (case, scope) in [("stored as Reach", RunScope::Reach), ("stored as Whole", RunScope::Whole)] {
        let mut stored = StoredReceipt { scope, ..fixture_stored("a1", LINUX, 10, Verdict::Proven) };
        stored.receipt.selection = "reach".into();
        stored.receipt.reach = Some(Reach { base: "ba5e".into(), tests: Vec::new(), base_receipt: json!({}) });
        assert!(!counts_for_key(&stored, &fixture_key()), "{case}");
    }
}

#[test]
fn an_only_receipt_does_not_count_whatever_its_scope() {
    // Each row: case, the scope it was stored under; each a proven receipt on the key of an `--only` run.
    for (case, scope) in [
        ("stored as Only", RunScope::Only),
        ("stored as Whole", RunScope::Whole),
        ("stored as NoCheckFile", RunScope::NoCheckFile),
    ] {
        let mut stored = StoredReceipt { scope, ..fixture_stored("a1", LINUX, 10, Verdict::Proven) };
        stored.receipt.selection = "only".into();
        stored.receipt.only = Some(vec!["t::a".into()]);
        assert!(!counts_for_key(&stored, &fixture_key()), "{case}");
    }
}
