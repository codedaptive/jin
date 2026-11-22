use crate::key::ReceiptKey;
use crate::receipt::{RunScope, StoredReceipt, Verdict};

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
