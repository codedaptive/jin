use crate::key::ReceiptKey;
use crate::receipt::{RunScope, Verdict};

use super::{answer_for_check, fixture_key, fixture_stored as at, CheckRules};

const LINUX: &str = "linux-x86_64";
const MAC: &str = "macos-arm64";

#[test]
fn answer_for_check_selects_an_answer_under_the_check_rules() {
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
    let host = crate::platform::current_platform();
    let other = if host == LINUX { MAC } else { LINUX };
    let named = CheckRules { platforms: vec![host.clone(), other.into()], fresh: false };
    // Each row: name, receipts, key, rules, expected (id, platform, in_directory).
    let rows = [
        ("nothing answers from no receipts", vec![], fixture_key(), CheckRules::default(), None),
        ("proven answers", vec![at("a1", LINUX, 10, Verdict::Proven)], fixture_key(), CheckRules::default(), Some(("a1", LINUX, true))),
        ("failed answers", vec![at("a1", LINUX, 10, Verdict::Failed)], fixture_key(), CheckRules::default(), Some(("a1", LINUX, true))),
        ("no tests never answers", vec![at("a1", LINUX, 10, Verdict::NoTests)], fixture_key(), CheckRules::default(), None),
        ("hung never answers", vec![at("a1", LINUX, 10, Verdict::Hung)], fixture_key(), CheckRules::default(), None),
        ("broken never answers", vec![at("a1", LINUX, 10, Verdict::Broken)], fixture_key(), CheckRules::default(), None),
        ("newest on a platform governs", vec![at("a2", LINUX, 20, Verdict::Proven), older_failed], fixture_key(), CheckRules::default(), Some(("a2", LINUX, true))),
        ("newer broken hides a pass", vec![at("a1", LINUX, 10, Verdict::Proven), at("a2", LINUX, 20, Verdict::Broken)], fixture_key(), CheckRules::default(), None),
        ("tie uses larger id", vec![at("a1", LINUX, 10, Verdict::Proven), at("b2", LINUX, 10, Verdict::Broken)], fixture_key(), CheckRules::default(), None),
        ("tie uses larger id in reverse order", vec![at("b2", LINUX, 10, Verdict::Broken), at("a1", LINUX, 10, Verdict::Proven)], fixture_key(), CheckRules::default(), None),
        ("not available is passed over", vec![at("a1", LINUX, 10, Verdict::Proven), at("a2", LINUX, 20, Verdict::NotAvailable)], fixture_key(), CheckRules::default(), Some(("a1", LINUX, true))),
        ("failed-tests-only is passed over", vec![at("a1", LINUX, 10, Verdict::Proven), failed_only], fixture_key(), CheckRules::default(), Some(("a1", LINUX, true))),
        ("no check file counts", vec![no_check_file], fixture_key(), CheckRules::default(), Some(("a1", LINUX, true))),
        ("other keys are passed over", vec![at("a1", LINUX, 10, Verdict::Proven), other_code.clone(), other_definition.clone()], fixture_key(), CheckRules::default(), Some(("a1", LINUX, true))),
        ("other definition does not answer another key", vec![other_code, other_definition], ReceiptKey { code: "0ther".into(), definition: "ab12".into() }, CheckRules::default(), None),
        ("latest started among platforms", vec![at("a2", MAC, 20, Verdict::Proven), at("a1", LINUX, 30, Verdict::Proven)], fixture_key(), CheckRules::default(), Some(("a1", LINUX, true))),
        ("later platform wins", vec![at("a1", LINUX, 30, Verdict::Proven), at("a2", MAC, 20, Verdict::Proven), at("a3", MAC, 40, Verdict::Proven)], fixture_key(), CheckRules::default(), Some(("a3", MAC, true))),
        ("non-answering platform leaves another to answer", vec![at("a1", LINUX, 10, Verdict::Proven), at("a2", MAC, 20, Verdict::Hung)], fixture_key(), CheckRules::default(), Some(("a1", LINUX, true))),
        ("store-only answer carries directory status", vec![store_only], fixture_key(), CheckRules::default(), Some(("a1", LINUX, false))),
        ("directory answer carries directory status", vec![at("a2", LINUX, 10, Verdict::Proven)], fixture_key(), CheckRules::default(), Some(("a2", LINUX, true))),
        ("a pass and a failure on one platform", vec![at("a1", LINUX, 10, Verdict::Proven), at("a2", LINUX, 20, Verdict::Failed)], fixture_key(), CheckRules::default(), None),
        ("a dispute on one platform silences the other", vec![at("a1", LINUX, 10, Verdict::Proven), at("a2", LINUX, 20, Verdict::Failed), at("a3", MAC, 30, Verdict::Proven)], fixture_key(), CheckRules::default(), None),
        ("a pass on one platform and a failure on another", vec![at("a1", LINUX, 20, Verdict::Proven), at("a2", MAC, 10, Verdict::Failed)], fixture_key(), CheckRules::default(), Some(("a2", MAC, true))),
        ("a dispute on one platform beside a failure on another", vec![at("a1", LINUX, 10, Verdict::Proven), at("a2", LINUX, 20, Verdict::Failed), at("a3", MAC, 30, Verdict::Failed)], fixture_key(), CheckRules::default(), Some(("a3", MAC, true))),
        ("a failure in the store alone is not a dispute", vec![at("a1", LINUX, 10, Verdict::Proven), store_only_failed], fixture_key(), CheckRules::default(), Some(("a2", LINUX, false))),
        ("host proven and other absent", vec![at("a1", &host, 10, Verdict::Proven)], fixture_key(), named.clone(), Some(("a1", host.as_str(), true))),
        ("other proven and host absent", vec![at("a2", other, 20, Verdict::Proven)], fixture_key(), named, None),
    ];
    for (name, stored, key, rules, expected) in rows {
        let answer = answer_for_check(&stored, &key, &rules);
        assert_eq!(answer.as_ref().map(|a| (a.receipt.id.as_str(), a.receipt.platform.as_str(), a.in_directory)), expected, "{name}");
    }
}
