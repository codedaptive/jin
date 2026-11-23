use crate::receipt::Verdict;

use super::{answer_for_check, fixture_key, fixture_stored, CheckRules};

const LINUX: &str = "linux-x86_64";
const MAC: &str = "macos-arm64";

#[test]
fn answer_for_check_counts_only_named_platforms() {
    // Each row: name, receipts, named platforms, expected answering (id, platform).
    let rows = [
        ("both platforms named",
            vec![fixture_stored("a1", LINUX, 20, Verdict::Proven), fixture_stored("a2", MAC, 10, Verdict::Failed)],
            vec![LINUX, MAC], Some(("a2", MAC))),
        ("failure on an uncounted platform",
            vec![fixture_stored("a1", LINUX, 20, Verdict::Proven), fixture_stored("a2", MAC, 10, Verdict::Failed)],
            vec![LINUX], Some(("a1", LINUX))),
        ("a dispute on one platform beside a newest failure on another",
            vec![fixture_stored("a1", LINUX, 10, Verdict::Proven), fixture_stored("a2", LINUX, 20, Verdict::Failed),
                fixture_stored("a3", MAC, 30, Verdict::Failed)], vec![LINUX, MAC], None),
    ];
    for (name, stored, platforms, expected) in rows {
        let rules = CheckRules { platforms: platforms.into_iter().map(String::from).collect(), fresh: false };
        let answer = answer_for_check(&stored, &fixture_key(), &rules);
        assert_eq!(answer.as_ref().map(|a| (a.receipt.id.as_str(), a.receipt.platform.as_str())), expected, "{name}");
    }
}
