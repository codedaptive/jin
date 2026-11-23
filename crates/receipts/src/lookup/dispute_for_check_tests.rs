use crate::receipt::Verdict::{Failed, Proven};

use super::{dispute_for_check, fixture_key, fixture_stored as at, CheckRules};

const LINUX: &str = "linux-x86_64";
const MAC: &str = "macos-arm64";

/// The disputed ids under the named `platforms`, or None.
fn disputed(stored: &[crate::receipt::StoredReceipt], platforms: Vec<&str>) -> Option<Vec<String>> {
    let rules = CheckRules { platforms: platforms.into_iter().map(String::from).collect(), fresh: false };
    dispute_for_check(stored, &fixture_key(), &rules)
        .map(|dispute| dispute.receipts.into_iter().map(|receipt| receipt.id).collect())
}

#[test]
fn dispute_for_check_counts_only_named_platforms() {
    let ids = |ids: Option<Vec<&str>>| ids.map(|ids| ids.into_iter().map(String::from).collect::<Vec<_>>());
    let beside = [at("a1", LINUX, 10, Proven), at("a2", MAC, 20, Failed)];
    assert_eq!(disputed(&beside, vec![LINUX]), ids(None), "failure on an uncounted platform");
    for (name, platforms, expected) in [
        ("dispute on an uncounted platform", vec![LINUX], None),
        ("dispute on a counted platform", vec![LINUX, MAC], Some(vec!["a2", "a3"])),
    ] {
        let stored = [at("a1", LINUX, 10, Proven), at("a2", MAC, 20, Proven), at("a3", MAC, 30, Failed)];
        assert_eq!(disputed(&stored, platforms), ids(expected), "{name}");
    }
}
