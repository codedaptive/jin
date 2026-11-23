use crate::key::ReceiptKey;
use crate::receipt::{RunScope, Verdict};

use super::answer_for_key;
use super::{fixture_key, fixture_stored};

const LINUX: &str = "linux-x86_64";
const MAC: &str = "macos-arm64";

/// The id of the receipt that answers, or None.
fn answering_id(candidates: &[crate::receipt::StoredReceipt]) -> Option<String> {
    answer_for_key(candidates, &fixture_key()).map(|answer| answer.receipt.id)
}

#[test]
fn nothing_answers_from_no_receipts() {
    assert_eq!(answering_id(&[]), None);
}

#[test]
fn a_proven_receipt_answers() {
    assert_eq!(answering_id(&[fixture_stored("a1", LINUX, 10, Verdict::Proven)]).as_deref(), Some("a1"));
}

#[test]
fn a_failed_receipt_answers() {
    assert_eq!(answering_id(&[fixture_stored("a1", LINUX, 10, Verdict::Failed)]).as_deref(), Some("a1"));
}

#[test]
fn no_tests_hung_and_broken_never_answer() {
    for verdict in [Verdict::NoTests, Verdict::Hung, Verdict::Broken] {
        assert_eq!(answering_id(&[fixture_stored("a1", LINUX, 10, verdict)]), None, "{verdict:?}");
    }
}

#[test]
fn the_newest_on_a_platform_governs_over_an_older_one() {
    // In the store's own history, not the directory: two in the directory, one proven and one failed, dispute.
    let mut older_failed = fixture_stored("a1", LINUX, 10, Verdict::Failed);
    older_failed.in_directory = false;
    let newer_proven = fixture_stored("a2", LINUX, 20, Verdict::Proven);
    assert_eq!(answering_id(&[newer_proven, older_failed]).as_deref(), Some("a2"));
}

#[test]
fn a_newer_broken_run_hides_an_older_pass_on_its_platform() {
    let older_proven = fixture_stored("a1", LINUX, 10, Verdict::Proven);
    let newer_broken = fixture_stored("a2", LINUX, 20, Verdict::Broken);
    assert_eq!(answering_id(&[older_proven, newer_broken]), None);
}

#[test]
fn equal_start_times_are_settled_by_the_larger_id() {
    let small = fixture_stored("a1", LINUX, 10, Verdict::Proven);
    let large = fixture_stored("b2", LINUX, 10, Verdict::Broken);
    assert_eq!(answering_id(&[small.clone(), large.clone()]), None);
    assert_eq!(answering_id(&[large, small]), None, "order of the candidates does not matter");
}

#[test]
fn a_not_available_receipt_is_passed_over() {
    let older_proven = fixture_stored("a1", LINUX, 10, Verdict::Proven);
    let newer_not_available = fixture_stored("a2", LINUX, 20, Verdict::NotAvailable);
    assert_eq!(answering_id(&[older_proven, newer_not_available]).as_deref(), Some("a1"));
}

#[test]
fn a_run_of_the_failed_tests_alone_is_passed_over() {
    let older_proven = fixture_stored("a1", LINUX, 10, Verdict::Proven);
    let mut newer_failed_only = fixture_stored("a2", LINUX, 20, Verdict::Failed);
    newer_failed_only.scope = RunScope::Failed;
    assert_eq!(answering_id(&[older_proven, newer_failed_only]).as_deref(), Some("a1"));
}

#[test]
fn a_run_with_no_check_file_counts() {
    let mut no_check_file = fixture_stored("a1", LINUX, 10, Verdict::Proven);
    no_check_file.scope = RunScope::NoCheckFile;
    assert_eq!(answering_id(&[no_check_file]).as_deref(), Some("a1"));
}

#[test]
fn a_receipt_of_another_key_is_passed_over() {
    let older_proven = fixture_stored("a1", LINUX, 10, Verdict::Proven);
    let mut other_code = fixture_stored("a2", LINUX, 20, Verdict::Broken);
    other_code.receipt.code.before = "0ther".into();
    let mut other_definition = fixture_stored("a3", LINUX, 30, Verdict::Failed);
    other_definition.receipt.check.definition_hash = "cd34".into();
    assert_eq!(answering_id(&[older_proven, other_code.clone(), other_definition.clone()]).as_deref(), Some("a1"));
    let other_key = ReceiptKey { code: "0ther".into(), definition: "ab12".into() };
    assert_eq!(answer_for_key(&[other_code, other_definition], &other_key), None, "a2 is broken; a3 is not this key");
}

#[test]
fn among_platforms_that_answer_the_latest_started_wins() {
    let linux = fixture_stored("a1", LINUX, 30, Verdict::Proven);
    let mac = fixture_stored("a2", MAC, 20, Verdict::Proven);
    assert_eq!(answering_id(&[mac.clone(), linux.clone()]).as_deref(), Some("a1"));
    let later_mac = fixture_stored("a3", MAC, 40, Verdict::Proven);
    assert_eq!(answering_id(&[linux, mac, later_mac]).as_deref(), Some("a3"));
}

#[test]
fn a_platform_that_does_not_answer_leaves_the_other_to_answer() {
    let linux_proven = fixture_stored("a1", LINUX, 10, Verdict::Proven);
    let mac_hung = fixture_stored("a2", MAC, 20, Verdict::Hung);
    assert_eq!(answering_id(&[linux_proven, mac_hung]).as_deref(), Some("a1"));
}

#[test]
fn the_answer_carries_whether_it_is_in_the_directory() {
    let mut store_only = fixture_stored("a1", LINUX, 10, Verdict::Proven);
    store_only.in_directory = false;
    let answer = answer_for_key(&[store_only.clone()], &fixture_key()).unwrap();
    assert!(!answer.in_directory);
    assert_eq!(answer.receipt, store_only.receipt);
    let shared = answer_for_key(&[fixture_stored("a2", LINUX, 10, Verdict::Proven)], &fixture_key()).unwrap();
    assert!(shared.in_directory);
}

#[test]
fn a_disputed_key_answers_nothing() {
    let mut store_only_failed = fixture_stored("a2", LINUX, 20, Verdict::Failed);
    store_only_failed.in_directory = false;
    // Each row: name, receipts, expected answering (id, platform).
    let rows = [
        ("a pass and a failure on one platform",
            vec![fixture_stored("a1", LINUX, 10, Verdict::Proven), fixture_stored("a2", LINUX, 20, Verdict::Failed)],
            None),
        ("a pass on one platform and a failure on another",
            vec![fixture_stored("a1", LINUX, 20, Verdict::Proven), fixture_stored("a2", MAC, 10, Verdict::Failed)],
            Some(("a2", MAC))),
        ("a dispute on one platform silences the other",
            vec![fixture_stored("a1", LINUX, 10, Verdict::Proven), fixture_stored("a2", LINUX, 20, Verdict::Failed),
                fixture_stored("a3", MAC, 30, Verdict::Proven)], None),
        ("a failure in the store alone is not a dispute",
            vec![fixture_stored("a1", LINUX, 10, Verdict::Proven), store_only_failed], Some(("a2", LINUX))),
    ];
    for (name, stored, expected) in rows {
        let answer = answer_for_key(&stored, &fixture_key());
        assert_eq!(answer.as_ref().map(|a| (a.receipt.id.as_str(), a.receipt.platform.as_str())), expected, "{name}");
    }
}
