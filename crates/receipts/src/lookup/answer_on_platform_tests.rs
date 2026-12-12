use crate::key::ReceiptKey;
use crate::platform::current_platform;
use serde_json::json;

use crate::receipt::{FailingTest, Reach, RunScope, Verdict};

use super::{answer_on_platform, fixture_key, fixture_stored, fixture_stored as at, CheckRules};

const LINUX: &str = "linux-x86_64";
const MAC: &str = "macos-arm64";

#[test]
fn answer_on_platform_answers_from_the_asking_platform_and_lists_owed() {
    // Each row: name, receipts, named platforms, asking platform, fresh, answer, owed.
    let rows = [
        ("both platforms named",
            vec![fixture_stored("a1", LINUX, 20, Verdict::Proven), fixture_stored("a2", MAC, 10, Verdict::Failed)],
            vec![LINUX, MAC], LINUX, false, Some(("a1", LINUX)), vec![]),
        ("failure on an uncounted platform",
            vec![fixture_stored("a1", LINUX, 20, Verdict::Proven), fixture_stored("a2", MAC, 10, Verdict::Failed)],
            vec![LINUX], LINUX, false, Some(("a1", LINUX)), vec![]),
        ("a dispute on the asking platform beside a newest failure on another answers nothing",
            vec![fixture_stored("a1", LINUX, 10, Verdict::Proven), fixture_stored("a2", LINUX, 20, Verdict::Failed),
                fixture_stored("a3", MAC, 30, Verdict::Failed)], vec![LINUX, MAC], LINUX, false, None, vec![]),
        ("another's failure alone answers nothing", vec![fixture_stored("a2", MAC, 20, Verdict::Failed)],
            vec![LINUX, MAC], LINUX, false, None, vec![LINUX]),
        ("asking platform's failure answers",
            vec![fixture_stored("a1", LINUX, 10, Verdict::Failed), fixture_stored("a2", MAC, 20, Verdict::Proven)],
            vec![LINUX, MAC], LINUX, false, Some(("a1", LINUX)), vec![]),
        ("a dispute on another platform leaves the asking platform's proven to answer",
            vec![fixture_stored("a1", LINUX, 10, Verdict::Proven), fixture_stored("a2", MAC, 20, Verdict::Proven),
                fixture_stored("a3", MAC, 30, Verdict::Failed)], vec![LINUX, MAC], LINUX, false,
            Some(("a1", LINUX)), vec![]),
        ("a dispute on the asking platform answers nothing beside another's proven",
            vec![fixture_stored("a1", LINUX, 10, Verdict::Proven), fixture_stored("a2", LINUX, 20, Verdict::Failed),
                fixture_stored("a3", MAC, 30, Verdict::Proven)], vec![LINUX, MAC], LINUX, false, None, vec![]),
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
        ("asking platform's flaky answers and is not owed",
            vec![fixture_stored("a1", LINUX, 10, Verdict::Flaky), fixture_stored("a2", MAC, 20, Verdict::Proven)],
            vec![LINUX, MAC], LINUX, false, Some(("a1", LINUX)), vec![]),
        ("no platforms named answers latest proven regardless of asker",
            vec![fixture_stored("a1", LINUX, 10, Verdict::Proven), fixture_stored("a2", MAC, 20, Verdict::Proven)],
            vec![], "windows-x86_64", false, Some(("a2", MAC)), vec![]),
        ("owed keeps named order without duplicates", vec![], vec![MAC, LINUX, MAC], LINUX, false,
            None, vec![MAC, LINUX]),
    ];
    for (name, stored, platforms, platform, fresh, expected, owed) in rows {
        let rules = CheckRules { platforms: platforms.into_iter().map(String::from).collect(), fresh, flaky_ok: false };
        let answer = answer_on_platform(&stored, &fixture_key(), &rules, platform);
        assert_eq!(answer.answer.as_ref().map(|a| (a.receipt.id.as_str(), a.receipt.platform.as_str())), expected, "{name}");
        assert_eq!(answer.owed, owed.into_iter().map(String::from).collect::<Vec<_>>(), "{name}");
    }
}

#[test]
fn answer_on_platform_selects_an_answer_with_no_platforms_named() {
    let mut flaky = at("a1", LINUX, 10, Verdict::Proven);
    flaky.receipt.flaky = vec![FailingTest {
        name: "t::flaky".into(), place: "src/a.rs:7".into(), message: "first failure".into(),
    }];
    assert_eq!(
        answer_on_platform(&[flaky.clone()], &fixture_key(), &CheckRules::default(), &current_platform())
            .answer.map(|answer| answer.receipt.outcome.verdict),
        Some(Verdict::Proven),
    );
    let mut older_failed = at("a1", LINUX, 10, Verdict::Failed);
    older_failed.in_directory = false;
    let mut failed_only = at("a2", LINUX, 20, Verdict::Failed);
    failed_only.scope = RunScope::Failed;
    let mut no_check_file = at("a1", LINUX, 10, Verdict::Proven);
    no_check_file.scope = RunScope::NoCheckFile;
    let mut other_code = at("a2", LINUX, 20, Verdict::Broken);
    other_code.receipt.code.before = "0ther".into();
    let mut other_definition = at("a3", LINUX, 30, Verdict::Failed);
    other_definition.receipt.check.definition_hash = "cd34".into();
    let mut store_only = at("a1", LINUX, 10, Verdict::Proven);
    store_only.in_directory = false;
    let mut store_only_failed = at("a2", LINUX, 20, Verdict::Failed);
    store_only_failed.in_directory = false;
    // A proven reach receipt on the key, stored with scope `Whole`: the reach member alone keeps it from answering.
    let mut reach = at("a1", LINUX, 10, Verdict::Proven);
    reach.receipt.selection = "reach".into();
    reach.receipt.reach = Some(Reach {
        base: "ba5e".into(),
        tests: Vec::new(),
        base_receipt: json!({}),
        completeness: Vec::new(),
    });
    // Each row: name, receipts, key, expected (id, platform, in_directory); every row runs under
    // CheckRules::default(), so no platforms are named.
    let rows = [
        ("proven with flaky answers", vec![flaky], fixture_key(), Some(("a1", LINUX, true))),
        ("failed answers", vec![at("a1", LINUX, 10, Verdict::Failed)], fixture_key(), Some(("a1", LINUX, true))),
        ("no tests never answers", vec![at("a1", LINUX, 10, Verdict::NoTests)], fixture_key(), None),
        ("hung never answers", vec![at("a1", LINUX, 10, Verdict::Hung)], fixture_key(), None),
        ("broken never answers", vec![at("a1", LINUX, 10, Verdict::Broken)], fixture_key(), None),
        ("newest on a platform governs", vec![at("a2", LINUX, 20, Verdict::Proven), older_failed], fixture_key(), Some(("a2", LINUX, true))),
        ("newer broken hides a pass", vec![at("a1", LINUX, 10, Verdict::Proven), at("a2", LINUX, 20, Verdict::Broken)], fixture_key(), None),
        ("tie uses larger id", vec![at("a1", LINUX, 10, Verdict::Proven), at("b2", LINUX, 10, Verdict::Broken)], fixture_key(), None),
        ("tie uses larger id in reverse order", vec![at("b2", LINUX, 10, Verdict::Broken), at("a1", LINUX, 10, Verdict::Proven)], fixture_key(), None),
        ("not available is passed over", vec![at("a1", LINUX, 10, Verdict::Proven), at("a2", LINUX, 20, Verdict::NotAvailable)], fixture_key(), Some(("a1", LINUX, true))),
        ("failed-tests-only is passed over", vec![at("a1", LINUX, 10, Verdict::Proven), failed_only], fixture_key(), Some(("a1", LINUX, true))),
        ("no check file counts", vec![no_check_file], fixture_key(), Some(("a1", LINUX, true))),
        ("other keys are passed over", vec![at("a1", LINUX, 10, Verdict::Proven), other_code.clone(), other_definition.clone()], fixture_key(), Some(("a1", LINUX, true))),
        ("other definition does not answer another key", vec![other_code, other_definition], ReceiptKey { code: "0ther".into(), definition: "ab12".into() }, None),
        ("latest started among platforms", vec![at("a2", MAC, 20, Verdict::Proven), at("a1", LINUX, 30, Verdict::Proven)], fixture_key(), Some(("a1", LINUX, true))),
        ("later platform wins", vec![at("a1", LINUX, 30, Verdict::Proven), at("a2", MAC, 20, Verdict::Proven), at("a3", MAC, 40, Verdict::Proven)], fixture_key(), Some(("a3", MAC, true))),
        ("non-answering platform leaves another to answer", vec![at("a1", LINUX, 10, Verdict::Proven), at("a2", MAC, 20, Verdict::Hung)], fixture_key(), Some(("a1", LINUX, true))),
        ("store-only answer carries directory status", vec![store_only], fixture_key(), Some(("a1", LINUX, false))),
        ("directory answer carries directory status", vec![at("a2", LINUX, 10, Verdict::Proven)], fixture_key(), Some(("a2", LINUX, true))),
        ("a dispute on one platform silences the other", vec![at("a1", LINUX, 10, Verdict::Proven), at("a2", LINUX, 20, Verdict::Failed), at("a3", MAC, 30, Verdict::Proven)], fixture_key(), None),
        ("a failure in the store alone is not a dispute", vec![at("a1", LINUX, 10, Verdict::Proven), store_only_failed], fixture_key(), Some(("a2", LINUX, false))),
        ("a reach receipt alone never answers", vec![reach], fixture_key(), None),
        ("an older flaky answers before a newer proven on another platform", vec![at("a1", MAC, 20, Verdict::Proven), at("a2", LINUX, 10, Verdict::Flaky)], fixture_key(), Some(("a2", LINUX, true))),
        ("a failure answers before a flaky on another platform", vec![at("a1", LINUX, 10, Verdict::Failed), at("a2", MAC, 20, Verdict::Flaky)], fixture_key(), Some(("a1", LINUX, true))),
    ];
    for (name, stored, key, expected) in rows {
        let answer = answer_on_platform(&stored, &key, &CheckRules::default(), &current_platform()).answer;
        assert_eq!(answer.as_ref().map(|a| (a.receipt.id.as_str(), a.receipt.platform.as_str(), a.in_directory)), expected, "{name}");
    }
}
