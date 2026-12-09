use crate::key::ReceiptKey;
use crate::receipt::Verdict;

use super::counts_for_key;
use super::{fixture_key, fixture_stored};

const LINUX: &str = "linux-x86_64";

#[test]
fn a_whole_run_with_the_key_counts() {
    assert!(counts_for_key(&fixture_stored("a1", LINUX, 10, Verdict::Proven), &fixture_key()));
}

#[test]
fn a_receipt_with_another_key_does_not_count() {
    let other = ReceiptKey { code: "beef".into(), definition: "ab12".into() };
    assert!(!counts_for_key(&fixture_stored("a1", LINUX, 10, Verdict::Proven), &other));
}
