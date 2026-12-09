use crate::receipt::RunScope;
use crate::receipt::Verdict::{Failed, NotAvailable, Proven};

use super::{dispute_for_check, fixture_key, fixture_stored as at, CheckRules};

const LINUX: &str = "linux-x86_64";
const MAC: &str = "macos-arm64";

#[test]
fn dispute_for_check_counts_receipts_under_the_check_rules() {
    let mut other_key = at("a2", LINUX, 20, Failed);
    other_key.receipt.code.before = "0ther".into();
    let mut failed_only = at("a2", LINUX, 20, Failed);
    failed_only.scope = RunScope::Failed;
    let mut no_check_file = at("a2", LINUX, 20, Failed);
    no_check_file.scope = RunScope::NoCheckFile;
    let mut reproduce = at("a2", LINUX, 20, Failed);
    reproduce.scope = RunScope::Reproduce;
    let named = |platforms: &[&str]| CheckRules {
        platforms: platforms.iter().map(|p| (*p).into()).collect(), fresh: false, flaky_ok: false,
    };
    // Each row: name, receipts, rules, expected disputed ids.
    let rows = [
        ("failure on an uncounted platform", vec![at("a1", LINUX, 10, Proven), at("a2", MAC, 20, Failed)], named(&[LINUX]), None),
        ("dispute on an uncounted platform", vec![at("a1", LINUX, 10, Proven), at("a2", MAC, 20, Proven), at("a3", MAC, 30, Failed)], named(&[LINUX]), None),
        ("dispute on a counted platform", vec![at("a1", LINUX, 10, Proven), at("a2", MAC, 20, Proven), at("a3", MAC, 30, Failed)], named(&[LINUX, MAC]), Some(vec!["a2", "a3"])),
        ("linux dispute beside a mac failure", vec![at("a1", LINUX, 10, Proven), at("a2", LINUX, 20, Failed), at("a3", MAC, 30, Failed)], named(&[LINUX, MAC]), Some(vec!["a1", "a2"])),
        ("a failure of this key", vec![at("a1", LINUX, 10, Proven), at("a2", LINUX, 20, Failed)], CheckRules::default(), Some(vec!["a1", "a2"])),
        ("a run with no check file", vec![at("a1", LINUX, 10, Proven), no_check_file], CheckRules::default(), Some(vec!["a1", "a2"])),
        ("a failure of another key", vec![at("a1", LINUX, 10, Proven), other_key], CheckRules::default(), None),
        ("a run of the failed tests alone", vec![at("a1", LINUX, 10, Proven), failed_only], CheckRules::default(), None),
        ("a reproduce run of other code", vec![at("a1", LINUX, 10, Proven), reproduce], CheckRules::default(), None),
        ("not available", vec![at("a1", LINUX, 10, Proven), at("a2", LINUX, 20, NotAvailable)], CheckRules::default(), None),
    ];
    for (name, stored, rules, expected) in rows {
        let got = dispute_for_check(&stored, &fixture_key(), &rules)
            .map(|dispute| dispute.receipts.into_iter().map(|receipt| receipt.id).collect::<Vec<_>>());
        assert_eq!(got, expected.map(|ids| ids.into_iter().map(String::from).collect()), "{name}");
    }
}
