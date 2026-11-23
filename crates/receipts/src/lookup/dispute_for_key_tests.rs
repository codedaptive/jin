use crate::receipt::RunScope;
use crate::receipt::Verdict::{Failed, NotAvailable, Proven};

use super::{dispute_for_key, fixture_key, fixture_stored as at};

const LINUX: &str = "linux-x86_64";

#[test]
fn dispute_for_key_counts_only_receipts_that_may_answer_the_key() {
    let mut other_key = at("a2", LINUX, 20, Failed);
    other_key.receipt.code.before = "0ther".into();
    let mut failed_only = at("a2", LINUX, 20, Failed);
    failed_only.scope = RunScope::Failed;
    let mut no_check_file = at("a2", LINUX, 20, Failed);
    no_check_file.scope = RunScope::NoCheckFile;
    let mut reproduce = at("a2", LINUX, 20, Failed);
    reproduce.scope = RunScope::Reproduce;
    // Each row: name, the receipt beside a proven a1, expected disputed ids.
    let rows = [
        ("a failure of this key", at("a2", LINUX, 20, Failed), Some(vec!["a1", "a2"])),
        ("a run with no check file", no_check_file, Some(vec!["a1", "a2"])),
        ("a failure of another key", other_key, None),
        ("a run of the failed tests alone", failed_only, None),
        ("a reproduce run of other code", reproduce, None),
        ("not available", at("a2", LINUX, 20, NotAvailable), None),
        ("failure on another platform", at("a2", "macos-arm64", 20, Failed), None),
    ];
    for (name, beside, expected) in rows {
        let got = dispute_for_key(&[at("a1", LINUX, 10, Proven), beside], &fixture_key())
            .map(|dispute| dispute.receipts.into_iter().map(|receipt| receipt.id).collect::<Vec<_>>());
        assert_eq!(got, expected.map(|ids| ids.into_iter().map(String::from).collect()), "{name}");
    }
}
