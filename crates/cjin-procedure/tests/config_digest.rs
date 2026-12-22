// codechi:test zit
mod stand_ins;

use cjin_cases::Limits;
use cjin_store::Receipts;
use stand_ins::{id, ran, Repo};
use std::time::Duration;

#[test]
fn roots_change_lists_and_runs_new_tests() {
    let mut repo = Repo::new();
    repo.base.insert("a/src.py".into(), "0".into());
    repo.roots = vec!["b".into(), "top".into()];
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    assert!(result.is_ok(), "{}", first.text());
    assert_eq!(first.exit, 0, "{}", first.text());
    assert!(ran(&first).is_empty(), "{}", first.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_some(), "{}", first.text());
    repo.roots.push("a".into());
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert!(result.is_ok(), "{}", report.text());
    assert_eq!(ran(&report), [id("a/test_one.py"), id("a/test_three.py")], "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
}

macro_rules! still_answers {
    ($name:ident, $change:expr) => {
        #[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.base.insert("a/src.py".into(), "0".into());
            let (first, result) = repo.prove("zut", Some("a"), false, true);
            assert!(result.is_ok(), "{}", first.text());
            assert_eq!(first.exit, 0, "{}", first.text());
            ($change)(&mut repo);
            let (report, result) = repo.prove("zut", Some("a"), false, false);
            assert!(result.is_ok(), "{}", report.text());
            assert!(ran(&report).is_empty(), "{}", report.text());
            assert_eq!(report.exit, 0, "{}", report.text());
            assert!(report.text().contains("receipt") && report.text().contains("holds"), "{}", report.text());
        }
    };
}

still_answers!(unchanged_settings_still_answer, |_: &mut Repo| {});
still_answers!(limits_change_still_answers, |repo: &mut Repo| {
    repo.limits = Some(Limits { test: Duration::from_secs(45), build: Duration::from_secs(360) });
});

macro_rules! relists_holding_results {
    ($name:ident, $change:expr) => {
        #[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.base.insert("a/src.py".into(), "0".into());
            let (first, result) = repo.prove("zut", Some("a"), false, true);
            assert!(result.is_ok(), "{}", first.text());
            assert_eq!(first.exit, 0, "{}", first.text());
            assert_eq!(ran(&first), [id("a/test_one.py"), id("a/test_three.py")], "{}", first.text());
            let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
            ($change)(&mut repo, &receipt);
            let (proven_report, proven_result) = repo.proven("zut", Some("a"));
            let (report, result) = repo.prove("zut", Some("a"), false, false);
            assert!(result.is_ok(), "{}", report.text());
            assert!(report.text().contains(&format!("receipt {} no longer holds: the stored digest is missing or differs.", &receipt.id()[..12])), "{}", report.text());
            assert!(ran(&report).is_empty(), "{}", report.text());
            assert_eq!(report.exit, 0, "{}", report.text());
            let saved = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
            assert!(repo.store.config_digest_of_receipt(&saved.id()).unwrap().is_some_and(|digest| !digest.is_empty()), "{}", report.text());
            assert!(proven_result.is_ok(), "{}", proven_report.text());
            assert_eq!(proven_report.exit, 1, "{}", proven_report.text());
            assert!(proven_report.text().contains("its receipt no longer holds (the stored digest is missing or differs)"), "{}", proven_report.text());
        }
    };
}

relists_holding_results!(absent_digest_relists_holding_results, |repo: &mut Repo, receipt: &cjin_store::Receipt| {
    repo.store.save_receipt(receipt).unwrap();
});
relists_holding_results!(differing_digest_relists_holding_results, |repo: &mut Repo, _: &cjin_store::Receipt| {
    repo.roots.push("empty".into());
});

#[test]
fn saved_receipt_reads_back_its_digest() {
    let mut repo = Repo::new();
    repo.base.insert("a/src.py".into(), "0".into());
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    assert!(result.is_ok(), "{}", first.text());
    assert_eq!(first.exit, 0, "{}", first.text());
    let first_receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    let first_digest = repo.store.config_digest_of_receipt(&first_receipt.id()).unwrap();
    assert!(first_digest.as_ref().is_some_and(|digest| !digest.is_empty()), "{}", first.text());
    repo.roots.push("empty".into());
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert!(result.is_ok(), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    let latest = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    let digest = repo.store.config_digest_of_receipt(&latest.id()).unwrap();
    assert!(digest.as_ref().is_some_and(|digest| !digest.is_empty()), "{}", report.text());
    assert_ne!(digest, first_digest, "{}", report.text());
}

#[test]
fn read_only_answer_never_resaves() {
    let mut repo = Repo::new();
    repo.base.insert("a/src.py".into(), "0".into());
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    assert!(result.is_ok(), "{}", first.text());
    assert_eq!(first.exit, 0, "{}", first.text());
    repo.save_fails = Some("unexpected save".into());
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert!(result.is_ok(), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert!(ran(&report).is_empty(), "{}", report.text());
    assert!(report.text().contains("receipt") && report.text().contains("holds"), "{}", report.text());
    assert!(!report.text().contains("unexpected save"), "{}", report.text());
    let (report, result) = repo.proven("zut", Some("a"));
    assert!(result.is_ok(), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert!(report.text().contains("receipt") && report.text().contains("holds"), "{}", report.text());
    assert!(!report.text().contains("unexpected save"), "{}", report.text());
}
