use crate::receipt::Verdict;

use super::{answer_on_platform, fixture_key, fixture_stored, CheckRules};

const LINUX: &str = "linux-x86_64";
const MAC: &str = "macos-arm64";

#[test]
fn answer_on_platform_answers_from_the_asking_platform_and_lists_owed() {
    // Each row: name, receipts, named platforms, asking platform, fresh, answer, owed.
    let rows = [
        ("both platforms named",
            vec![fixture_stored("a1", LINUX, 20, Verdict::Proven), fixture_stored("a2", MAC, 10, Verdict::Failed)],
            vec![LINUX, MAC], LINUX, false, Some(("a2", MAC)), vec![]),
        ("failure on an uncounted platform",
            vec![fixture_stored("a1", LINUX, 20, Verdict::Proven), fixture_stored("a2", MAC, 10, Verdict::Failed)],
            vec![LINUX], LINUX, false, Some(("a1", LINUX)), vec![]),
        ("a dispute on one platform beside a newest failure on another",
            vec![fixture_stored("a1", LINUX, 10, Verdict::Proven), fixture_stored("a2", LINUX, 20, Verdict::Failed),
                fixture_stored("a3", MAC, 30, Verdict::Failed)], vec![LINUX, MAC], LINUX, false,
            Some(("a3", MAC)), vec![]),
        ("a newer disputed failure does not hide another platform's failure",
            vec![fixture_stored("a1", LINUX, 10, Verdict::Proven), fixture_stored("a2", LINUX, 40, Verdict::Failed),
                fixture_stored("a3", MAC, 30, Verdict::Failed)], vec![LINUX, MAC], LINUX, false,
            Some(("a3", MAC)), vec![]),
        ("asking platform proven, another missing", vec![fixture_stored("a1", LINUX, 10, Verdict::Proven)],
            vec![LINUX, MAC], LINUX, false, Some(("a1", LINUX)), vec![MAC]),
        ("asking platform absent, another proven", vec![fixture_stored("a2", MAC, 20, Verdict::Proven)],
            vec![LINUX, MAC], LINUX, false, None, vec![LINUX]),
        ("all named proven answers the asking platform",
            vec![fixture_stored("a1", LINUX, 10, Verdict::Proven), fixture_stored("a2", MAC, 20, Verdict::Proven)],
            vec![LINUX, MAC], LINUX, false, Some(("a1", LINUX)), vec![]),
        ("asking platform's newest is broken",
            vec![fixture_stored("a1", LINUX, 10, Verdict::Proven), fixture_stored("a2", LINUX, 20, Verdict::Broken),
                fixture_stored("a3", MAC, 30, Verdict::Proven)], vec![LINUX, MAC], LINUX, false, None, vec![LINUX]),
        ("fresh is left to the caller", vec![fixture_stored("a1", LINUX, 10, Verdict::Proven)],
            vec![LINUX], LINUX, true, Some(("a1", LINUX)), vec![]),
        ("no platforms named answers latest proven regardless of asker",
            vec![fixture_stored("a1", LINUX, 10, Verdict::Proven), fixture_stored("a2", MAC, 20, Verdict::Proven)],
            vec![], "windows-x86_64", false, Some(("a2", MAC)), vec![]),
        ("owed keeps named order without duplicates", vec![], vec![MAC, LINUX, MAC], LINUX, false,
            None, vec![MAC, LINUX]),
    ];
    for (name, stored, platforms, platform, fresh, expected, owed) in rows {
        let rules = CheckRules { platforms: platforms.into_iter().map(String::from).collect(), fresh };
        let answer = answer_on_platform(&stored, &fixture_key(), &rules, platform);
        assert_eq!(answer.answer.as_ref().map(|a| (a.receipt.id.as_str(), a.receipt.platform.as_str())), expected, "{name}");
        assert_eq!(answer.owed, owed.into_iter().map(String::from).collect::<Vec<_>>(), "{name}");
    }
}
